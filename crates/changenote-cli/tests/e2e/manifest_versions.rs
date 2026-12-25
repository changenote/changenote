use super::{cli, snapshot, stdout, success, write};
use changenote::Bump;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn project(filename: &str, content: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".changenote")).unwrap();
    fs::write(dir.path().join(filename), content).unwrap();
    fs::write(
        dir.path().join(".changenote/config.json"),
        serde_json::json!({"packages": {"pkg": {"path": ".", "version_file": filename}}})
            .to_string(),
    )
    .unwrap();
    dir
}

fn note(root: &Path) {
    changenote::add(
        root,
        "change",
        vec!["pkg".into()],
        Bump::Minor,
        "New feature",
    )
    .unwrap();
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn init_adopts_poetry_and_releases_without_a_package_manager() {
    let dir = tempfile::tempdir().expect("create Poetry test directory");
    let before = "# Package\n[tool.poetry]\nname = 'pkg'\nversion = \"1.2.3\" # release\n";
    fs::write(dir.path().join("pyproject.toml"), before).expect("write Poetry manifest");
    fs::write(dir.path().join("poetry.lock"), "unchanged lock\n")
        .expect("write Poetry lockfile sentinel");
    let empty_path = dir.path().join("bin");
    fs::create_dir(&empty_path).expect("create empty PATH directory");
    for args in [
        vec!["init", "--name", "pkg", "--version-file", "pyproject.toml"],
        vec![
            "add",
            "change",
            "--package",
            "pkg",
            "--bump",
            "minor",
            "--message",
            "New feature",
        ],
        vec!["status"],
        vec!["doctor"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_changenote"))
            .current_dir(dir.path())
            .env("PATH", &empty_path)
            .args(&args)
            .output()
            .expect("run changenote without a package manager");
        assert!(
            output.status.success(),
            "changenote {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("pyproject.toml")).expect("read Poetry manifest"),
            before
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("poetry.lock"))
                .expect("read Poetry lockfile sentinel"),
            "unchanged lock\n"
        );
    }
    let output = Command::new(env!("CARGO_BIN_EXE_changenote"))
        .current_dir(dir.path())
        .env("PATH", &empty_path)
        .arg("version")
        .output()
        .expect("run changenote version without a package manager");
    assert!(
        output.status.success(),
        "changenote version failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("pyproject.toml"))
            .expect("read updated Poetry manifest"),
        before.replace("1.2.3", "1.3.0")
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("poetry.lock")).expect("read Poetry lockfile sentinel"),
        "unchanged lock\n"
    );
    assert!(!dir.path().join("VERSION").exists());
    assert!(!dir.path().join(".changenote/change.md").exists());
}

#[test]
fn lake_release_needs_no_runtime_and_preserves_toolchain_and_dependencies() {
    let dir = tempfile::tempdir().expect("create Lake test directory");
    let before = "# Lake\nname = 'pkg'\nversion = \"1.2.3\" # release\n\n[[require]]\nname = 'other'\nversion = '1.2.3'\n";
    fs::write(dir.path().join("lakefile.toml"), before).expect("write Lake configuration");
    let sentinels = [
        ("lean-toolchain", "leanprover/lean4:v4.35.0\n"),
        (
            "lake-manifest.json",
            "{\"version\":\"1.3.0\",\"packages\":[]}\n",
        ),
    ];
    for (path, content) in sentinels {
        fs::write(dir.path().join(path), content).expect("write Lake sentinel");
    }
    let empty_path = dir.path().join("bin");
    fs::create_dir(&empty_path).expect("create empty PATH directory");
    for args in [
        vec!["init", "--name", "pkg", "--version-file", "lakefile.toml"],
        vec![
            "add",
            "change",
            "--package",
            "pkg",
            "--bump",
            "minor",
            "--message",
            "New feature",
        ],
        vec!["status"],
        vec!["doctor"],
        vec!["version"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_changenote"))
            .current_dir(dir.path())
            .env("PATH", &empty_path)
            .args(&args)
            .output()
            .expect("run changenote without Lean or Lake");
        assert!(
            output.status.success(),
            "changenote {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("lakefile.toml")).expect("read Lake configuration"),
            if args == ["version"] {
                before.replacen("\"1.2.3\"", "\"1.3.0\"", 1)
            } else {
                before.to_owned()
            }
        );
        for (path, content) in sentinels {
            assert_eq!(
                fs::read_to_string(dir.path().join(path)).expect("read Lake sentinel"),
                content
            );
        }
    }
    assert!(!dir.path().join("VERSION").exists());
    assert!(!dir.path().join(".changenote/change.md").exists());
}

fn release_without_tools(root: &Path, package: &str, bump: &str, version: &str, tag: &str) {
    let empty = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| cli(root, Some(empty.path()), args);
    stdout(run(&[
        "add",
        "change",
        "--package",
        package,
        "--bump",
        bump,
        "--message",
        "Update command.",
    ]));
    let before = snapshot(root);
    assert!(root.join(".changenote/change.md").is_file());
    let plan = success(run(&["status"]));
    assert_eq!(
        plan,
        json!([{
            "package": package, "old_version": "0.1.0", "version": version,
            "bump": bump, "tag": tag, "notes": ["Update command."]
        }])
    );
    assert_eq!(snapshot(root), before);
    assert_eq!(success(run(&["doctor"]))["passed"], true);
    assert_eq!(snapshot(root), before);
    assert_eq!(success(run(&["version"])), plan);
    assert!(!root.join(".changenote/change.md").exists());
    let released = snapshot(root);
    assert_eq!(success(run(&["version"])), json!([]));
    assert_eq!(snapshot(root), released);
}

#[test]
fn blood_release_needs_no_runtime_and_changes_only_the_package_version() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let manifest =
        "Package {\n    name: \"my_app\"\n    version: \"0.1.0\"\n    toolchain: \"0.1.0\"\n}\n";
    write(root, "package.blood", manifest);
    write(root, "package.lock", "original lock\n");
    let mut expected = snapshot(root);
    let empty = tempfile::tempdir().unwrap();
    let init = [
        "init",
        "--name",
        "my-app",
        "--version-file",
        "package.blood",
    ];
    stdout(cli(root, Some(empty.path()), &init));
    let config = ".changenote/config.json";
    expected.insert(config.into(), fs::read(root.join(config)).unwrap());
    assert_eq!(snapshot(root), expected);

    release_without_tools(root, "my-app", "minor", "0.2.0", "v0.2.0");
    expected.insert(
        "package.blood".into(),
        manifest.replacen("0.1.0", "0.2.0", 1).into_bytes(),
    );
    expected.insert(
        "CHANGELOG.md".into(),
        b"## 0.2.0\n\n### Minor Changes\n\n- Update command.\n\n".to_vec(),
    );
    assert_eq!(snapshot(root), expected);
}

fn blood_workspace() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        root,
        ".changenote/config.json",
        &json!({"packages": {
            "blood_template": {"path": ".", "version_file": "package.blood"},
            "cli": {"path": "apps/cli", "version_file": "package.blood"},
            "helper": {"path": "pkg/helper", "version_file": "package.blood"}
        }})
        .to_string(),
    );
    for (path, source) in [
        (
            "workspace.blood",
            r#"Workspace { members: [".", "apps/*", "pkg/*"] }"#,
        ),
        (
            "package.blood",
            r#"Package { name: "blood_template", version: "0.1.0", entry: "blood_template.main" }"#,
        ),
        (
            "apps/cli/package.blood",
            r#"Package { name: "cli", version: "0.1.0", deps: [Dep { name: "helper" }] }"#,
        ),
        (
            "pkg/helper/package.blood",
            r#"Package { name: "helper", version: "0.1.0" }"#,
        ),
        (
            "pkg/other/package.blood",
            r#"Package { name: "other", version: "9.9.9" }"#,
        ),
        ("src/main.blood", "// Keep source\n"),
        ("apps/cli/main.blood", "// Keep source\n"),
        ("pkg/helper/lib.blood", "// Keep source\n"),
    ] {
        write(root, path, source);
    }
    dir
}

#[test]
fn blood_workspace_releases_only_the_noted_member() {
    let dir = blood_workspace();
    let root = dir.path();
    let before = snapshot(root);
    let output = cli(
        root,
        None,
        &[
            "add",
            "change",
            "--patch",
            "other",
            "--message",
            "Not configured.",
        ],
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown package other"));
    assert_eq!(snapshot(root), before);

    for (package, folder) in [
        ("helper", "pkg/helper"),
        ("blood_template", ""),
        ("cli", "apps/cli"),
    ] {
        let mut expected = snapshot(root);
        let manifest = Path::new(folder).join("package.blood");
        let source = fs::read_to_string(root.join(&manifest)).unwrap();
        let tag = format!("changenote/{package}@v0.1.1");
        release_without_tools(root, package, "patch", "0.1.1", &tag);
        expected.insert(manifest, source.replace("0.1.0", "0.1.1").into_bytes());
        expected.insert(
            Path::new(folder).join("CHANGELOG.md"),
            b"## 0.1.1\n\n### Patch Changes\n\n- Update command.\n\n".to_vec(),
        );
        assert_eq!(snapshot(root), expected, "release {package}");
    }
}

#[test]
fn blood_version_outputs_sync_in_both_directions_or_write_nothing() {
    let dir = blood_workspace();
    let root = dir.path();
    write(root, ".changenote/config.json", &json!({"packages": {
        "cli": {"path": "apps/cli", "version_file": "package.blood", "version_outputs": ["VERSION"]},
        "helper": {"path": "pkg/helper", "version_file": "VERSION", "version_outputs": ["package.blood"]}
    }}).to_string());
    write(root, "apps/cli/VERSION", "0.1.0\n");
    write(root, "pkg/helper/VERSION", "0.1.0\n");
    write(
        root,
        ".changenote/change.md",
        "---\ncli: patch\nhelper: patch\n---\nUpdate both.\n",
    );
    write(root, "apps/cli/CHANGELOG.md", "# Existing releases\n");
    let helper = "pkg/helper/package.blood";
    let valid = fs::read_to_string(root.join(helper)).unwrap();
    write(
        root,
        helper,
        r#"Package { name: "helper", version: "0.1.0", version: "0.1.1" }"#,
    );
    let before = snapshot(root);
    for command in ["status", "version"] {
        let output = cli(root, None, &[command]);
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        for detail in ["package.blood", "Package.version", "duplicate"] {
            assert!(error.contains(detail), "{error}");
        }
        assert_eq!(snapshot(root), before);
    }

    write(root, helper, &valid);
    let plan = success(cli(root, None, &["status"]));
    assert_eq!(success(cli(root, None, &["version"])), plan);
    for folder in ["apps/cli", "pkg/helper"] {
        let member = root.join(folder);
        assert_eq!(
            fs::read_to_string(member.join("VERSION")).unwrap(),
            "0.1.1\n"
        );
        assert!(
            fs::read_to_string(member.join("package.blood"))
                .unwrap()
                .contains(r#"version: "0.1.1""#)
        );
    }
}

fn grouped_blood_workspace(group: &str) -> TempDir {
    let dir = blood_workspace();
    let root = dir.path();
    let config = root.join(".changenote/config.json");
    let mut settings: serde_json::Value =
        serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    settings[group] = json!([["cli", "helper"]]);
    settings["packages"]["cli"]["tag_prefix"] = json!("cli/v");
    fs::write(config, settings.to_string()).unwrap();
    for (folder, version) in [("apps/cli", "1.0.0"), ("pkg/helper", "1.2.0")] {
        let path = root.join(folder).join("package.blood");
        let source = fs::read_to_string(&path).unwrap();
        fs::write(path, source.replace("0.1.0", version)).unwrap();
    }
    write(
        root,
        ".changenote/change.md",
        "---\ncli: patch\n---\nFix command.\n",
    );
    dir
}

#[test]
fn blood_fixed_and_linked_groups_use_the_highest_baseline() {
    for group in ["fixed", "linked"] {
        let dir = grouped_blood_workspace(group);
        let root = dir.path();
        let mut expected = snapshot(root);
        let plan = success(cli(root, None, &["status"]));
        assert_eq!(snapshot(root), expected);
        assert_eq!(plan[0]["tag"], "cli/v1.2.1");
        assert_eq!(
            plan.as_array().unwrap().len(),
            if group == "fixed" { 2 } else { 1 }
        );
        assert_eq!(success(cli(root, None, &["version"])), plan);
        expected.remove(Path::new(".changenote/change.md"));
        for release in plan.as_array().unwrap() {
            assert_eq!(release["version"], "1.2.1");
            let (folder, old, message) = match release["package"].as_str().unwrap() {
                "cli" => ("apps/cli", "1.0.0", "### Patch Changes\n\n- Fix command."),
                "helper" if group == "fixed" => (
                    "pkg/helper",
                    "1.2.0",
                    "Released with its fixed version group; no direct changes.",
                ),
                other => panic!("unexpected release of {other}"),
            };
            let path = Path::new(folder).join("package.blood");
            let before = std::str::from_utf8(&expected[&path]).unwrap();
            let updated = before.replace(old, "1.2.1");
            expected.insert(path, updated.into_bytes());
            expected.insert(
                Path::new(folder).join("CHANGELOG.md"),
                format!("## 1.2.1\n\n{message}\n\n").into_bytes(),
            );
        }
        assert_eq!(snapshot(root), expected, "{group}");
    }
}

#[test]
fn blood_tag_replays_only_the_released_member_with_its_custom_prefix() {
    let dir = grouped_blood_workspace("linked");
    let root = dir.path();
    git(root, &["init", "--initial-branch=main"]);
    git(root, &["add", "--", "."]);
    git(root, &["commit", "-m", "parent"]);
    let release = success(cli(root, None, &["version"]));
    assert_eq!(release[0]["tag"], "cli/v1.2.1");
    git(root, &["add", "--", ".changenote", "apps/cli"]);
    git(root, &["commit", "-m", "release"]);
    assert_eq!(tag(root).trim(), "cli/v1.2.1");
    assert!(tag(root).is_empty());
    assert_eq!(git(root, &["tag", "--list"]), "cli/v1.2.1");
    assert_eq!(
        git(root, &["rev-parse", "cli/v1.2.1^{commit}"]),
        git(root, &["rev-parse", "HEAD"])
    );
}

fn tag(root: &Path) -> String {
    stdout(
        Command::new(env!("CARGO_BIN_EXE_changenote"))
            .current_dir(root)
            .arg("tag")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .output()
            .unwrap(),
    )
}

#[test]
fn tag_validates_manifest_version() {
    let dir = project("Cargo.toml", "[package]\nversion = '1.2.3'\n");
    git(dir.path(), &["init", "--initial-branch=main"]);
    note(dir.path());
    git(dir.path(), &["add", "--", "."]);
    git(dir.path(), &["commit", "-m", "parent"]);
    changenote::version(dir.path()).unwrap();
    git(
        dir.path(),
        &["add", ".changenote", "Cargo.toml", "CHANGELOG.md"],
    );
    git(dir.path(), &["commit", "-m", "chore: release"]);
    assert_eq!(tag(dir.path()).trim(), "v1.3.0");
    assert!(changenote::tag(dir.path()).unwrap().is_empty());
    fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nversion = '1.4.0'\n",
    )
    .unwrap();
    git(dir.path(), &["add", "Cargo.toml"]);
    git(dir.path(), &["commit", "-m", "chore: change version"]);
    assert!(changenote::tag(dir.path()).unwrap().is_empty());
    assert_eq!(
        git(dir.path(), &["rev-parse", "v1.3.0^{commit}"]),
        git(dir.path(), &["rev-parse", "HEAD^"])
    );
}
