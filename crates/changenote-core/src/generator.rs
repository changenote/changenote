//! Version-body generation. The CLI owns all external I/O; replay never gets a runner.
use crate::planning::GroupedRelease;
use crate::sections::{self, ChangelogConfig};
use crate::{changelog, history, sources};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Deserializer};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq)]
pub(crate) enum Generator {
    #[default]
    Native,
    Github,
    Script(Vec<String>),
}

impl<'de> Deserialize<'de> for Generator {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;

        #[derive(Deserialize)]
        #[serde(
            untagged,
            deny_unknown_fields,
            expecting = "a changelog.generator object, built-in name or command array"
        )]
        enum Input {
            Typed {
                #[serde(rename = "type")]
                kind: String,
                #[serde(
                    default,
                    deserialize_with = "crate::config::deserialize_optional_value"
                )]
                command: Option<Vec<String>>,
            },
            Name(String),
            Command(Vec<String>),
        }

        let (kind, command) = match Input::deserialize(deserializer)? {
            Input::Typed { kind, command } => (kind, command),
            Input::Name(name) => (name, None),
            Input::Command(command) => ("script".into(), Some(command)),
        };
        match (kind.as_str(), command) {
            ("native", None) => Ok(Self::Native),
            ("github", None) => Ok(Self::Github),
            ("script", Some(command))
                if command.first().is_some_and(|s| !s.trim().is_empty())
                    && command.iter().all(|s| !s.contains('\0')) =>
            {
                Ok(Self::Script(command))
            }
            ("script", _) => Err(D::Error::custom(
                "changelog.generator script requires a nonempty command without NUL characters",
            )),
            ("native" | "github", _) => Err(D::Error::custom(
                "only the script generator accepts command",
            )),
            _ => Err(D::Error::custom("unknown changelog.generator type")),
        }
    }
}

pub struct PullRequest {
    pub number: u64,
    pub authors: Vec<String>,
}

pub trait GeneratorRunner {
    fn github(&self, repository: &str, commits: &BTreeSet<String>)
    -> BTreeMap<String, PullRequest>;
    fn script(&self, argv: &[String], input: Vec<u8>) -> Result<Vec<u8>>;
}

pub enum Generation<'a> {
    Native,
    Generate(&'a dyn GeneratorRunner),
    Replay(&'a str),
}

pub(crate) enum Bodies<'a> {
    Native,
    Generated(BTreeMap<String, String>),
    Reviewed(&'a str),
}

type Sources = BTreeMap<PathBuf, Vec<String>>;

pub(crate) fn prepare<'a>(
    root: &Path,
    config: Option<&ChangelogConfig>,
    details: &[GroupedRelease],
    mode: Generation<'a>,
) -> Result<Bodies<'a>> {
    let Some(config) = config.filter(|c| c.enabled && c.generator != Generator::Native) else {
        ensure!(
            !matches!(mode, Generation::Replay(_)),
            "cannot replay external bodies for native or disabled changelogs"
        );
        return Ok(Bodies::Native);
    };
    let mut sources = Sources::new();
    for path in details.iter().flat_map(|d| &d.detail.note_paths) {
        if !sources.contains_key(path) {
            let commits = if config.source_repository.is_some() {
                sources::collect(root, path, true)?
            } else {
                Vec::new()
            };
            sources.insert(path.clone(), commits);
        }
    }
    let runner = match mode {
        Generation::Replay(commit) => {
            history::require_parent(root, commit)?;
            return Ok(Bodies::Reviewed(commit));
        }
        Generation::Native => anyhow::bail!("external changelog generation requires the CLI"),
        Generation::Generate(runner) => runner,
    };
    let bodies = match &config.generator {
        Generator::Native => unreachable!(),
        Generator::Github => {
            let repository = config.source_repository.as_deref().unwrap();
            let commits = sources.values().flatten().cloned().collect();
            let pulls = runner.github(repository, &commits);
            details
                .iter()
                .map(|detail| {
                    let mut release = detail.detail.release.clone();
                    for (note, path) in release.notes.iter_mut().zip(&detail.detail.note_paths) {
                        let prs = sources[path].iter().filter_map(|sha| pulls.get(sha));
                        *note = attribute(note, repository, prs);
                    }
                    let sections = sections::group(&release, &detail.note_types, Some(config));
                    let body = changelog::section_body(&release, &sections);
                    (release.package, body)
                })
                .collect()
        }
        Generator::Script(argv) => {
            let input = script_input(config, details, &sources)?;
            let output = runner.script(argv, input)?;
            script_bodies(&output, details)?
        }
    };
    Ok(Bodies::Generated(bodies))
}

fn attribute<'a>(
    summary: &str,
    repository: &str,
    pulls: impl Iterator<Item = &'a PullRequest>,
) -> String {
    let mut groups = BTreeMap::<Vec<String>, BTreeSet<u64>>::new();
    for pull in pulls {
        // The resolver returns sorted, distinct logins, so equal vectors identify a group.
        groups
            .entry(pull.authors.clone())
            .or_default()
            .insert(pull.number);
    }
    if groups.is_empty() {
        return summary.into();
    }
    let mut groups = groups.into_iter().collect::<Vec<_>>();
    groups.sort_by_key(|(_, numbers)| *numbers.first().unwrap());
    let credits = groups
        .into_iter()
        .map(|(authors, numbers)| {
            let mut links = numbers
                .iter()
                .map(|n| format!("[#{n}]({repository}/pull/{n})"))
                .collect::<Vec<_>>()
                .join(", ");
            if !authors.is_empty() {
                links.push_str(" by ");
                links.push_str(
                    &authors
                        .iter()
                        .map(|name| format!("[@{name}](https://github.com/{name})"))
                        .collect::<Vec<_>>()
                        .join(" & "),
                );
            }
            links
        })
        .collect::<Vec<_>>()
        .join("; ");
    let first = summary.lines().next().unwrap_or_default();
    if first.starts_with(['#', '>', '<', '|', '['])
        || first.starts_with("```")
        || first.starts_with("~~~")
        || first.ends_with("  ")
        || first.ends_with('\\')
    {
        return format!("({credits})\n\n{summary}");
    }
    format!("{first} ({credits}){}", &summary[first.len()..])
}

fn script_input(
    config: &ChangelogConfig,
    details: &[GroupedRelease],
    sources: &Sources,
) -> Result<Vec<u8>> {
    let mut releases = Vec::new();
    for detail in details {
        let release = &detail.detail.release;
        let mut notes = Vec::new();
        for (i, path) in detail.detail.note_paths.iter().enumerate() {
            let name = path.to_str().context("script requires UTF-8 note paths")?;
            #[cfg(windows)]
            let name = name.replace('\\', "/");
            notes.push(json!({
                "path": name,
                "bump": release.note_bumps[i],
                "type": detail.note_types[i],
                "summary": release.notes[i],
                "commits": sources[path],
            }));
        }
        releases.push(json!({
            "package": release.package,
            "old_version": release.old_version,
            "version": release.version,
            "bump": release.bump,
            "notes": notes,
        }));
    }
    Ok(serde_json::to_vec(&json!({
        "schema_version": 1, "repository": config.source_repository, "releases": releases
    }))?)
}

fn script_bodies(output: &[u8], details: &[GroupedRelease]) -> Result<BTreeMap<String, String>> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Batch {
        releases: Vec<Body>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Body {
        package: String,
        body: String,
    }

    let batch: Batch =
        serde_json::from_slice(output).context("invalid changelog script response")?;
    let mut bodies = BTreeMap::new();
    for entry in batch.releases {
        ensure!(
            bodies.insert(entry.package, entry.body).is_none(),
            "duplicate changelog package"
        );
    }
    ensure!(
        bodies.len() == details.len()
            && details
                .iter()
                .all(|d| bodies.contains_key(&d.detail.release.package)),
        "expected one changelog body for each release package"
    );
    Ok(bodies)
}
