//! Configuration models, validation, and release output paths.
use crate::paths;
use crate::patterns;
use crate::patterns::{FilePatternLists, FilePatterns};
use crate::release;
use crate::release::Release;
use crate::sections;
use crate::sections::ChangelogConfig;
use crate::version_file;
use anyhow::{Result, ensure};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub path: PathBuf,
    pub version_file: PathBuf,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub packages: BTreeMap<String, Package>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigFile {
    #[serde(rename = "$schema")]
    schema: Option<String>,
    packages: BTreeMap<String, Object<PackageFile>>,
    #[serde(default)]
    check: Object<CheckSettings>,
    #[serde(default)]
    release: Object<ReleaseSettings>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    changelog: Option<Object<ChangelogConfig>>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    base_branch: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    changed_file_patterns: Option<Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    fixed: Option<Vec<Vec<String>>>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    linked: Option<Vec<Vec<String>>>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    ignore: Option<Vec<String>>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckSettings {
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    base_ref: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    file_patterns: Option<Object<FilePatternLists>>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReleaseSettings {
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    paused_packages: Option<Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    version_groups: Option<Vec<Object<VersionGroup>>>,
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase", deny_unknown_fields)]
enum VersionGroup {
    Fixed { packages: Vec<String> },
    Linked { packages: Vec<String> },
}

// Serde also accepts positional arrays for structs. Config sections must be JSON objects.
#[derive(Default)]
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
        struct ObjectVisitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a configuration object")
            }

            fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PackageFile {
    path: PathBuf,
    version_file: PathBuf,
    #[serde(default, alias = "version_outputs")]
    additional_version_files: Vec<PathBuf>,
    #[serde(default, deserialize_with = "deserialize_optional_value")]
    tag_prefix: Option<String>,
}

pub(crate) fn deserialize_optional_value<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

pub(crate) struct PackageOptions {
    pub(crate) version_outputs: Vec<PathBuf>,
    pub(crate) tag_prefix: Option<String>,
}

pub(crate) struct ReleaseConfig {
    pub(crate) config: Config,
    pub(crate) base_branch: Option<String>,
    pub(crate) changed_file_patterns: FilePatterns,
    pub(crate) fixed: Vec<Vec<String>>,
    pub(crate) linked: Vec<Vec<String>>,
    pub(crate) ignore: BTreeSet<String>,
    pub(crate) changelog: Option<ChangelogConfig>,
    pub(crate) package_options: BTreeMap<String, PackageOptions>,
}

/// Validate all configuration and return only the primary package settings.
/// Extended settings, including the check base ref, are not retained in this view.
pub fn load_config(root: &Path) -> Result<Config> {
    Ok(load_release_config(root)?.config)
}

impl ConfigFile {
    pub(crate) fn read(root: &Path) -> Result<Self> {
        let path = paths::checked_path(root, Path::new(".changenote/config.json"))?;
        let Object(file) = serde_json::from_str(&fs::read_to_string(path)?)?;
        Ok(file)
    }

    pub(crate) fn version_sources(&self) -> impl Iterator<Item = (&Path, &Path)> {
        self.packages.values().flat_map(|Object(package)| {
            std::iter::once(&package.version_file)
                .chain(&package.additional_version_files)
                .map(|file| (package.path.as_path(), file.as_path()))
        })
    }
}

pub(crate) fn load_release_config(root: &Path) -> Result<ReleaseConfig> {
    validate(root, ConfigFile::read(root)?)
}

fn resolve_settings(file: ConfigFile) -> Result<ReleaseConfig> {
    let Object(check) = file.check;
    ensure!(
        check.base_ref.is_none() || file.base_branch.is_none(),
        "use either check.base_ref or base_branch, not both"
    );
    let base_branch = check.base_ref.or(file.base_branch);
    ensure!(
        check.file_patterns.is_none() || file.changed_file_patterns.is_none(),
        "use either check.file_patterns or changed_file_patterns, not both"
    );
    let changed_file_patterns = if let Some(Object(patterns)) = check.file_patterns {
        patterns.compile()?
    } else if let Some(legacy) = file.changed_file_patterns {
        FilePatternLists::from_legacy(legacy).compile()?
    } else {
        FilePatterns::default()
    };

    let Object(release) = file.release;
    ensure!(
        release.paused_packages.is_none() || file.ignore.is_none(),
        "use either release.paused_packages or ignore, not both"
    );
    let paused_packages = release.paused_packages.or(file.ignore).unwrap_or_default();
    ensure!(
        release.version_groups.is_none() || (file.fixed.is_none() && file.linked.is_none()),
        "release.version_groups cannot be combined with fixed or linked"
    );
    let mut fixed = file.fixed.unwrap_or_default();
    let mut linked = file.linked.unwrap_or_default();
    for Object(group) in release.version_groups.unwrap_or_default() {
        match group {
            VersionGroup::Fixed { packages } => fixed.push(packages),
            VersionGroup::Linked { packages } => linked.push(packages),
        }
    }
    let changelog = file.changelog.map(|Object(config)| config);
    if let Some(changelog) = &changelog {
        changelog.validate()?;
    }
    if let Some(reference) = &base_branch {
        ensure!(
            !reference.is_empty()
                && reference.trim() == reference
                && !reference.chars().any(char::is_control),
            "check.base_ref (base_branch) must be nonempty, trimmed, and contain no control characters"
        );
    }
    let mut packages = BTreeMap::new();
    let mut package_options = BTreeMap::new();
    for (name, Object(package)) in file.packages {
        packages.insert(
            name.clone(),
            Package {
                path: package.path,
                version_file: package.version_file,
            },
        );
        package_options.insert(
            name,
            PackageOptions {
                version_outputs: package.additional_version_files,
                tag_prefix: package.tag_prefix,
            },
        );
    }
    let config = Config {
        schema: file.schema,
        packages,
    };
    let fixed = patterns::expand_fixed(
        &fixed,
        &config
            .packages
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
    )?;
    let mut ignore = BTreeSet::new();
    for name in paused_packages {
        ensure!(
            config.packages.contains_key(&name),
            "unknown package in release.paused_packages (ignore): {name}"
        );
        ensure!(
            ignore.insert(name.clone()),
            "duplicate package in release.paused_packages (ignore): {name}"
        );
    }
    for group in &fixed {
        let paused = group.iter().filter(|name| ignore.contains(*name)).count();
        ensure!(
            paused == 0 || paused == group.len(),
            "release.paused_packages (ignore) cannot pause part of a fixed group"
        );
    }
    let mut members = BTreeSet::new();
    for group in &fixed {
        ensure!(
            group.len() >= 2,
            "fixed groups require at least two packages"
        );
        for name in group {
            ensure!(
                config.packages.contains_key(name),
                "unknown fixed package {name}"
            );
            ensure!(
                members.insert(name),
                "duplicate or overlapping fixed package {name}"
            );
        }
    }
    for group in &linked {
        ensure!(
            group.len() >= 2,
            "linked groups require at least two packages"
        );
        for name in group {
            ensure!(
                config.packages.contains_key(name),
                "unknown linked package {name}"
            );
            ensure!(
                members.insert(name),
                "duplicate linked or fixed membership: {name}"
            );
        }
    }
    ensure!(
        !config.packages.is_empty(),
        "config must contain at least one package"
    );
    Ok(ReleaseConfig {
        config,
        base_branch,
        changed_file_patterns,
        fixed,
        linked,
        ignore,
        changelog,
        package_options,
    })
}

pub(crate) fn validate(root: &Path, file: ConfigFile) -> Result<ReleaseConfig> {
    use anyhow::Context;

    let settings = resolve_settings(file)?;
    let write_changelogs = sections::enabled(settings.changelog.as_ref());
    let mut files = BTreeSet::new();
    for (name, pkg) in &settings.config.packages {
        paths::safe_name(name)?;
        paths::relative(&pkg.path)?;
        paths::relative(&pkg.version_file)?;
        let directory = paths::checked_path(root, &pkg.path)?;
        ensure!(
            directory.is_dir(),
            "package directory does not exist: {}",
            directory.display()
        );
        let file = paths::checked_path(root, &pkg.path.join(&pkg.version_file))?;
        ensure!(
            file.is_file(),
            "version file does not exist: {}",
            file.display()
        );
        ensure!(
            !file
                .canonicalize()?
                .starts_with(root.canonicalize()?.join(".changenote")),
            "version files cannot be in .changenote"
        );
        ensure!(
            files.insert(file.canonicalize()?),
            "packages cannot share a version file"
        );
        if write_changelogs {
            let changelog = paths::checked_path(root, &pkg.path.join("CHANGELOG.md"))?;
            let changelog_target = if changelog.exists() {
                ensure!(changelog.is_file(), "changelog must be a file");
                changelog.canonicalize()?
            } else {
                changelog
                    .parent()
                    .context("missing parent")?
                    .canonicalize()?
                    .join("CHANGELOG.md")
            };
            ensure!(
                files.insert(changelog_target),
                "package output paths must not overlap"
            );
        }
        let version = version_file::read_version(&file)?;
        let options = &settings.package_options[name];
        if let Some(prefix) = &options.tag_prefix {
            release::validate_tag(&format!("{prefix}{version}"))?;
        }
        for output in &options.version_outputs {
            paths::relative(output)?;
            let output = paths::checked_path(root, &pkg.path.join(output))?;
            paths::reject_output_symlinks(root, &output)?;
            ensure!(
                output.is_file(),
                "version output must be a file: {}",
                output.display()
            );
            let target = output.canonicalize()?;
            ensure!(
                !target.starts_with(root.canonicalize()?.join(".changenote")),
                "version outputs cannot be in .changenote"
            );
            ensure!(
                files.insert(target),
                "package output paths must not overlap"
            );
            ensure!(
                version_file::read_version(&output)? == version,
                "version output does not match primary version: {}",
                output.display()
            );
        }
    }
    Ok(settings)
}

/// Return checked absolute paths for every primary and additional release version file.
pub(crate) fn release_version_paths(
    root: &Path,
    config: &ReleaseConfig,
    releases: &[Release],
) -> Result<Vec<PathBuf>> {
    use anyhow::Context;

    let mut paths = Vec::new();
    for release in releases {
        let package = config
            .config
            .packages
            .get(&release.package)
            .context("unknown release package")?;
        for path in std::iter::once(&package.version_file)
            .chain(&config.package_options[&release.package].version_outputs)
        {
            paths.push(paths::checked_path(root, &package.path.join(path))?);
        }
    }
    Ok(paths)
}
