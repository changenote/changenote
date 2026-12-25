#![cfg(unix)]

use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};
use tempfile::TempDir;

const VERSION: &[&str] = &["version", "--allow-changelog-script"];
const SUMMARY: &str = "Fix $(touch evaluated)\n\nMore details.";
const OLD: &str = "# Changes\n\nIntro\n\n## 1.0.0\n\nOld body\n";
const RESPONSE: &str = r####"{"releases":[
    {"package":"b","body":"Together"},
    {"package":"a","body":"### Highlights\n\nNew body"}
]}"####;

struct Project {
    tools: TempDir,
    root: PathBuf,
}

fn success(output: Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

impl Project {
    fn new(enabled: bool) -> Self {
        let tools = tempfile::tempdir().unwrap();
        let root = tools.path().join("project");
        let runner = tools.path().join("test runner");
        fs::write(
            &runner,
            r#"#!/bin/sh
set -eu
dir=${0%/*}
echo called >> "$dir/calls"
[ "$PWD" -ef "$dir/project" ]
[ "$#" = 1 ] && [ "$1" = 'literal $(touch evaluated)' ] || exit 2
[ -z "${GH_TOKEN-}${GITHUB_TOKEN-}${NPM_TOKEN-}${PRIVATE_SECRET-}" ]
cat > "$dir/input"
cat "$dir/response"
if [ -f "$dir/fail" ]; then exit 42; fi
"#,
        )
        .unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(tools.path().join("response"), RESPONSE).unwrap();
        fs::create_dir_all(root.join(".changenote")).unwrap();
        for package in ["a", "b"] {
            fs::create_dir(root.join(package)).unwrap();
            fs::write(root.join(package).join("VERSION"), "1.0.0\n").unwrap();
        }
        fs::write(root.join("a/CHANGELOG.md"), OLD).unwrap();
        let config = json!({
            "packages": {
                "a": {"path":"a", "version_file":"VERSION"},
                "b": {"path":"b", "version_file":"VERSION"}
            },
            "fixed": [["a", "b"]],
            "changelog": {
                "enabled": enabled,
                "generator": [runner, "literal $(touch evaluated)"],
                "note_template": "[{bump}]\n\n{summary}"
            }
        });
        fs::write(root.join(".changenote/config.json"), config.to_string()).unwrap();
        let p = Self { tools, root };
        p.git(&["init", "-qb", "main"]);
        p.commit();
        p
    }

    fn git(&self, args: &[&str]) -> String {
        success(
            Command::new("git")
                .current_dir(&self.root)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_AUTHOR_NAME", "Fixture")
                .env("GIT_COMMITTER_NAME", "Fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .args(args)
                .output()
                .unwrap(),
        )
        .trim_end()
        .to_owned()
    }

    fn commit(&self) -> String {
        self.git(&["add", "--", "."]);
        self.git(&["commit", "-qm", "fixture"]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_changenote"))
            .current_dir(self.tools.path())
            .args(["--root", "project"])
            .args(args)
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(self.tools.path().to_owned())
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .env("GH_TOKEN", "fake")
            .env("GITHUB_TOKEN", "fake")
            .env("NPM_TOKEN", "fake")
            .env("PRIVATE_SECRET", "fake")
            .output()
            .unwrap()
    }

    fn configure(&self, settings: Value) {
        let path = self.root.join(".changenote/config.json");
        let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        cfg["changelog"]
            .as_object_mut()
            .unwrap()
            .extend(settings.as_object().unwrap().clone());
        fs::write(path, cfg.to_string()).unwrap();
    }

    fn github(&self, settings: Value) {
        self.configure(settings);
        let gh = self.tools.path().join("gh");
        fs::write(
            &gh,
            r#"#!/bin/sh
set -eu
[ "$*" = 'api graphql --hostname github.com --input -' ]
dir=${0%/*}
i=1
while [ -f "$dir/request$i" ]; do i=$((i + 1)); done
cat > "$dir/request$i"
echo "diagnostic: $GH_TOKEN" >&2
cat "$dir/response$i"
if [ -f "$dir/error$i" ]; then exit 1; fi
"#,
        )
        .unwrap();
        fs::set_permissions(gh, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn add(&self) {
        success(self.cli(&["add", "fix", "--patch", "a", "--type", "fix", "-m", SUMMARY]));
        self.commit();
    }

    fn changes(&self) -> String {
        self.git(&[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--ignored",
        ])
    }

    fn replay(&self, sha: &str) -> Output {
        self.git(&["checkout", "-qf", "--detach", &format!("{sha}^1")]);
        self.cli(&["version", "--replay-changelog-from", sha])
    }

    fn rejected(&self, output: Output) -> String {
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty());
        assert_eq!(self.changes(), "");
        String::from_utf8(output.stderr).unwrap()
    }
}

const REPO: &str = "https://github.com/test/repo";

#[test]
fn github_groups_per_path_deduplicates_requests_and_replays_offline() {
    let p = Project::new(true);
    p.github(json!({"generator":{"type":"github"}, "source_repository_url":REPO}));
    let dir = p.tools.path();
    let summary = "Fix by @alice (#101).\n\nMore details.";
    let note = |path, text| {
        fs::write(
            p.root.join(format!(".changenote/{path}.md")),
            format!("---\na: patch\nb: patch\n---\n\n{text}\n"),
        )
        .unwrap();
    };
    let mut commits = Vec::new();
    note("fence", "```md\n## 9.0.0\n```");
    for (number, text) in [(101, "First"), (103, "Second"), (102, summary)] {
        note("first", text);
        commits.push((p.commit(), number));
    }
    note("second", summary);
    commits.push((p.commit(), 104));
    note("third", "No PR");
    commits.push((p.commit(), 0));
    commits.sort();
    let end = json!({"hasNextPage":false});
    let mut repo = json!({});
    let mut errors = vec![];
    for (i, (_, number)) in commits.iter().enumerate() {
        let alias = format!("c{i}");
        if *number == 0 {
            errors.push(json!({"path":["repository",alias]}));
            repo[alias] = Value::Null;
        } else {
            let pr = json!({"number": number, "merged": true, "baseRefName": "stable",
                            "repository": {"nameWithOwner":"test/repo"}});
            repo[alias] = json!({"associatedPullRequests": {"nodes": [pr], "pageInfo": end}});
        }
    }
    fs::write(
        dir.join("response1"),
        json!({"data":{"repository":repo},"errors":errors}).to_string(),
    )
    .unwrap();
    fs::write(dir.join("error1"), "").unwrap();
    let mut repo = json!({});
    for (i, logins) in [
        vec!["Alice"],
        vec!["alice"],
        vec!["Carol", "Bob"],
        vec!["ci[bot]"],
    ]
    .iter()
    .enumerate()
    {
        let authors: Vec<_> = logins
            .iter()
            .map(|name| json!({"user":{"login":name}}))
            .collect();
        let commit = json!({"oid": format!("abc{i}"), "parents": {"totalCount":1},
                            "authors": {"nodes": authors, "pageInfo": end}});
        repo[format!("p{i}")] = json!({"commits": {"nodes": [{"commit":commit}], "pageInfo": end}});
    }
    fs::write(
        dir.join("response2"),
        json!({"data":{"repository":repo}}).to_string(),
    )
    .unwrap();
    let plan = success(p.cli(&["status"]));
    assert!(success(p.cli(&["status", "--include-note-sections"])).contains("Sources:"));
    success(p.cli(&["doctor"]));
    success(p.cli(&["check", "--since", "HEAD^1"]));
    assert!(!dir.join("request1").exists());
    let output = p.cli(&["version", "--github-base", "stable"]);
    let warnings = String::from_utf8_lossy(&output.stderr);
    assert!(warnings.contains("incomplete") && !warnings.contains("fake"));
    assert_eq!(success(output), plan);
    let query = |i| {
        let request: Value =
            serde_json::from_slice(&fs::read(dir.join(format!("request{i}"))).unwrap()).unwrap();
        assert_eq!(request["variables"], json!({"owner":"test", "name":"repo"}));
        request["query"].as_str().unwrap().to_owned()
    };
    let sources = query(1);
    assert!(!sources.contains("defaultBranchRef"));
    for (sha, _) in commits {
        assert_eq!(sources.matches(&sha).count(), 1);
    }
    let pulls = query(2);
    for i in 101..=104 {
        assert_eq!(
            pulls.matches(&format!("pullRequest(number: {i})")).count(),
            1
        );
    }
    let expected = format!(
        concat!(
            "### Patch Changes",
            "\n\n- [patch]\n  \n  ([#101]({REPO}/pull/101) by [@alice](https://github.com/alice))\n  \n  ```md\n  ## 9.0.0\n  ```",
            "\n\n- [patch]\n  \n",
            "  Fix by @alice (#101). ([#101]({REPO}/pull/101), [#102]({REPO}/pull/102) by [@alice](https://github.com/alice); ",
            "[#103]({REPO}/pull/103) by [@bob](https://github.com/bob) & [@carol](https://github.com/carol))",
            "\n  \n  More details.",
            "\n\n- [patch]\n  \n",
            "  Fix by @alice (#101). ([#104]({REPO}/pull/104))",
            "\n  \n  More details.",
            "\n\n- [patch]\n  \n  No PR\n",
        ),
        REPO = REPO
    );
    for name in ["a", "b"] {
        assert_eq!(
            success(p.cli(&["release-notes", "--package", name, "--version", "1.0.1"])),
            expected
        );
    }
    let release = p.commit();
    assert_eq!(success(p.replay(&release)), plan);
    assert!(!dir.join("request3").exists());
}

#[test]
fn github_lookup_failure_keeps_notes_but_unproven_local_history_is_fatal() {
    let p = Project::new(true);
    p.github(json!({"generator":"github", "source_repository":REPO}));
    p.add();
    let note = p.root.join(".changenote/fix.md");
    let original = fs::read(&note).unwrap();
    fs::write(&note, "---\na: patch\n---\n\nDirty\n").unwrap();
    let failure = p.cli(&["version"]);
    assert!(!failure.status.success());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("cannot prove note sources"));
    assert!(!p.tools.path().join("request1").exists());
    fs::write(note, original).unwrap();
    assert_eq!(p.changes(), "");
    let output = p.cli(&["version"]);
    let warnings = String::from_utf8_lossy(&output.stderr);
    assert!(warnings.contains("incomplete") && !warnings.contains("fake"));
    success(output);
    assert_eq!(
        success(p.cli(&["release-notes", "--package", "a", "--version", "1.0.1"])),
        "### Patch Changes\n\n- [patch]\n  \n  Fix $(touch evaluated)\n  \n  More details.\n"
    );
}

#[test]
fn script_gets_only_active_notes_with_full_local_shas() {
    let p = Project::new(true);
    p.configure(json!({"source_repository":REPO}));
    let path = p.root.join(".changenote/config.json");
    let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    cfg["packages"]["paused"] = json!({"path":"paused","version_file":"VERSION"});
    cfg["ignore"] = json!(["paused"]);
    fs::create_dir(p.root.join("paused")).unwrap();
    fs::write(p.root.join("paused/VERSION"), "1.0.0\n").unwrap();
    fs::write(path, cfg.to_string()).unwrap();
    p.add();
    let paused = p.root.join(".changenote/later.md");
    let pending = "---\npaused: minor\n---\n\nPostponed\n";
    fs::write(&paused, pending).unwrap();
    let sha = p.git(&["rev-parse", "HEAD"]);
    let plan = success(p.cli(&["status"]));
    assert_eq!(success(p.cli(VERSION)), plan);
    assert_eq!(fs::read_to_string(&paused).unwrap(), pending);
    let input: Value =
        serde_json::from_slice(&fs::read(p.tools.path().join("input")).unwrap()).unwrap();
    assert_eq!(input["releases"].as_array().unwrap().len(), 2);
    assert_eq!(input["repository"], REPO);
    assert_eq!(input["releases"][0]["notes"][0]["commits"], json!([sha]));
}

#[test]
fn script_receives_one_raw_batch_and_only_controls_bodies() {
    let p = Project::new(true);
    p.add();
    let status = success(p.cli(&["status"]));
    assert!(!p.tools.path().join("calls").exists());
    let plan: Value = serde_json::from_str(&status).unwrap();
    assert_eq!(plan[0]["notes"], json!([SUMMARY]));
    assert_eq!(plan[1]["notes"], json!([]));
    assert_eq!(
        serde_json::from_str::<Value>(&success(p.cli(VERSION))).unwrap(),
        plan
    );
    assert_eq!(
        fs::read_to_string(p.tools.path().join("calls")).unwrap(),
        "called\n"
    );
    let input: Value =
        serde_json::from_slice(&fs::read(p.tools.path().join("input")).unwrap()).unwrap();
    assert_eq!(
        input,
        json!({
            "schema_version": 1, "repository": null,
            "releases": [
                {"package":"a", "old_version":"1.0.0", "version":"1.0.1", "bump":"patch",
                 "notes":[{"path":".changenote/fix.md", "bump":"patch", "type":"fix", "summary":SUMMARY, "commits":[]}]},
                {"package":"b", "old_version":"1.0.0", "version":"1.0.1", "bump":"patch", "notes":[]}
            ]
        })
    );
    assert_eq!(
        fs::read_to_string(p.root.join("a/CHANGELOG.md")).unwrap(),
        OLD.replace(
            "## 1.0.0",
            "## 1.0.1\n\n### Highlights\n\nNew body\n\n## 1.0.0"
        )
    );
    assert_eq!(
        fs::read_to_string(p.root.join("b/CHANGELOG.md")).unwrap(),
        "## 1.0.1\n\nTogether\n\n"
    );
    assert_eq!(
        p.changes(),
        " D .changenote/fix.md\n M a/CHANGELOG.md\n M a/VERSION\n M b/VERSION\n?? b/CHANGELOG.md"
    );
    assert!(!p.tools.path().join("evaluated").exists());
    assert_eq!(success(p.cli(&["status"])).trim(), "[]");
}

#[test]
fn structured_script_requires_permission_and_preserves_arguments() {
    let p = Project::new(true);
    p.configure(json!({"generator":{
        "type": "script",
        "command": [p.tools.path().join("test runner"), "literal $(touch evaluated)"]
    }}));
    p.add();
    let plan = success(p.cli(&["status"]));
    assert!(
        p.rejected(p.cli(&["version"]))
            .contains("--allow-changelog-script")
    );
    assert!(!p.tools.path().join("calls").exists());
    assert_eq!(success(p.cli(VERSION)), plan);
    assert_eq!(
        fs::read_to_string(p.tools.path().join("calls")).unwrap(),
        "called\n"
    );
}

#[test]
fn only_authorized_nonempty_version_runs_the_script() {
    let p = Project::new(true);
    assert_eq!(success(p.cli(VERSION)).trim(), "[]");
    p.add();
    success(p.cli(&["doctor"]));
    success(p.cli(&["check", "--since", "HEAD^1"]));
    let preview = success(p.cli(&["status", "--include-note-sections"]));
    let preview: Value = serde_json::from_str(&preview).unwrap();
    assert_eq!(
        preview[0]["note_sections"][0]["notes"],
        json!([format!("[patch]\n\n{SUMMARY}")])
    );
    assert!(
        p.rejected(p.cli(&["version"]))
            .contains("--allow-changelog-script")
    );
    assert!(!p.tools.path().join("calls").exists());

    let p = Project::new(false);
    p.add();
    success(p.cli(VERSION));
    assert_eq!(
        p.changes(),
        " D .changenote/fix.md\n M a/VERSION\n M b/VERSION"
    );
    assert!(!p.tools.path().join("calls").exists());
}

#[test]
fn script_errors_leave_the_entire_batch_untouched() {
    let p = Project::new(true);
    p.add();
    let dir = p.tools.path();
    let a = json!({"package":"a", "body":"Good"});
    let b = json!({"package":"b", "body":"Good"});
    for releases in [
        json!([a]),
        json!([a, b, b]),
        json!([a,b,{"package":"c","body":"Extra"}]),
        json!([a,{"package":"b","body":" \n "}]),
        json!([a,{"package":"b","body":"Good\n\n## 9.0.0\n\nBad"}]),
    ] {
        fs::write(
            dir.join("response"),
            json!({"releases":releases}).to_string(),
        )
        .unwrap();
        p.rejected(p.cli(VERSION));
    }
    for invalid in [
        b"not json".to_vec(),
        vec![0xff],
        vec![b'x'; 8 * 1024 * 1024 + 1],
    ] {
        fs::write(dir.join("response"), invalid).unwrap();
        p.rejected(p.cli(VERSION));
    }
    fs::write(dir.join("response"), RESPONSE).unwrap();
    fs::write(dir.join("fail"), "").unwrap();
    p.rejected(p.cli(VERSION));
    assert_eq!(
        fs::read_to_string(dir.join("calls")).unwrap(),
        "called\n".repeat(9)
    );
}

#[test]
fn replay_accepts_only_edits_inside_the_new_body_without_running_the_script() {
    let p = Project::new(true);
    p.add();
    let plan = success(p.cli(VERSION));
    let path = p.root.join("a/CHANGELOG.md");
    let edited = fs::read_to_string(&path)
        .unwrap()
        .replace("New body", "Reviewed");
    fs::write(&path, &edited).unwrap();
    let release = p.commit();
    let dir = p.tools.path();
    fs::remove_file(dir.join("calls")).unwrap();
    fs::write(dir.join("fail"), "").unwrap();
    assert_eq!(
        success(p.cli(&["release-notes", "--package", "a", "--version", "1.0.1"])),
        "### Highlights\n\nReviewed\n"
    );
    for (from, to) in [
        ("Intro", "Changed"),
        ("Old body", "Changed"),
        ("## 1.0.1", "## 1.0.2"),
    ] {
        p.git(&["checkout", "-q", "--detach", &release]);
        fs::write(&path, edited.replace(from, to)).unwrap();
        p.git(&["commit", "-qam", "altered", "--amend"]);
        let bad = p.git(&["rev-parse", "HEAD"]);
        p.rejected(p.replay(&bad));
    }
    let tree = p.git(&["rev-parse", &format!("{release}^{{tree}}")]);
    for missing in [false, true] {
        if missing {
            fs::remove_file(dir.join("test runner")).unwrap();
        }
        assert_eq!(success(p.replay(&release)), plan);
        p.git(&["add", "--", "."]);
        assert_eq!(p.git(&["write-tree"]), tree);
    }
    assert!(!dir.join("calls").exists());
}
