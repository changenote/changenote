use changenote_core as changenote;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn fixture(outputs: Value) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".changenote")).unwrap();
    fs::write(dir.path().join("VERSION"), "1.2.3\n").unwrap();
    fs::write(dir.path().join("extra"), "1.2.3\n").unwrap();
    fs::write(
        dir.path().join(".changenote/config.json"),
        json!({"packages": {
            "pkg": {"path": ".", "version_file": "VERSION", "additional_version_files": outputs}
        }})
        .to_string(),
    )
    .unwrap();
    fs::write(
        dir.path().join(".changenote/change.md"),
        "---\npkg: patch\n---\nFix\n",
    )
    .unwrap();
    dir
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn updates_all_formats_without_a_saved_batch() {
    let dir = fixture(json!([
        "extra",
        "Cargo.toml",
        "pyproject.toml",
        "package.json",
        "lakefile.toml",
        "lib/lakefile.lean"
    ]));
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nversion = '1.2.3' # keep\n",
    )
    .unwrap();
    fs::write(
        root.join("pyproject.toml"),
        "[project]\nversion = '1.2.3'\n",
    )
    .unwrap();
    fs::write(
        root.join("package.json"),
        "{\"version\": \"1.2.3\", \"keep\": 1e2}\r\n",
    )
    .unwrap();
    fs::write(root.join("lakefile.toml"), "version = '1.2.3' # keep\n")
        .expect("write Lake version output");
    fs::create_dir(root.join("lib")).unwrap();
    let lean = "package «my-lib» where\n  version := v!\"1.2.3\" -- keep\n";
    fs::write(root.join("lib/lakefile.lean"), lean).unwrap();
    let before = read(root, "package.json");
    let plan = changenote::status(root).unwrap();
    assert_eq!(plan[0].tag, "v1.2.4");
    assert_eq!(read(root, "package.json"), before);
    changenote::version(root).unwrap();
    assert_eq!(read(root, "VERSION"), "1.2.4\n");
    assert_eq!(read(root, "extra"), "1.2.4\n");
    assert_eq!(read(root, "lakefile.toml"), "version = \"1.2.4\" # keep\n");
    assert_eq!(
        read(root, "lib/lakefile.lean"),
        lean.replace("1.2.3", "1.2.4")
    );
    assert_eq!(
        read(root, "Cargo.toml"),
        "[package]\nversion = \"1.2.4\" # keep\n"
    );
    assert_eq!(
        read(root, "pyproject.toml"),
        "[project]\nversion = \"1.2.4\"\n"
    );
    assert_eq!(read(root, "package.json"), before.replace("1.2.3", "1.2.4"));
    assert!(!root.join(".changenote/releases.json").exists());
    assert!(changenote::version(root).unwrap().is_empty());
    assert!(!root.join(".changenote/releases.json").exists());
}

#[test]
fn invalid_lake_output_leaves_the_entire_release_unchanged() {
    for (toml, lean, invalid) in [
        ("9.0.0", r#"v!"1.2.3""#, "lakefile.toml"),
        ("1.2.3", r#"v!"9.0.0""#, "lakefile.lean"),
        ("1.2.3", "computed", "lakefile.lean"),
    ] {
        let dir = fixture(json!(["extra", "lakefile.toml", "lib/lakefile.lean"]));
        let root = dir.path();
        fs::create_dir(root.join("lib")).unwrap();
        fs::write(root.join("lakefile.toml"), format!("version = '{toml}'\n")).unwrap();
        fs::write(
            root.join("lib/lakefile.lean"),
            format!("package pkg where\n  version := {lean}\n"),
        )
        .unwrap();
        let snapshot = || {
            [
                "VERSION",
                "extra",
                "lakefile.toml",
                "lib/lakefile.lean",
                ".changenote/change.md",
                ".changenote/config.json",
            ]
            .map(|path| read(root, path))
        };
        let before = snapshot();
        for action in [changenote::status, changenote::version] {
            let error = action(root).unwrap_err();
            assert!(error.to_string().contains(invalid), "{error:#}");
            assert_eq!(snapshot(), before);
            assert!(!root.join("CHANGELOG.md").exists());
        }
    }
}

fn blood_outputs(outputs: Value, manifest: &str) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join(".changenote")).unwrap();
    fs::create_dir(root.join("other")).unwrap();
    let config = json!({"packages": {
        "app": {"path": ".", "version_file": "package.blood", "version_outputs": ["VERSION"]},
        "other": {"path": "other", "version_file": "VERSION", "version_outputs": outputs}
    }});
    fs::write(root.join(".changenote/config.json"), config.to_string()).unwrap();
    fs::write(
        root.join(".changenote/change.md"),
        "---\napp: minor\nother: patch\n---\nFix\n",
    )
    .unwrap();
    fs::write(
        root.join("package.blood"),
        r#"Package { name: "app", version: "1.2.3" }"#,
    )
    .unwrap();
    fs::write(root.join("VERSION"), "1.2.3\n").unwrap();
    fs::write(root.join("other/VERSION"), "1.2.3\n").unwrap();
    fs::write(root.join("other/package.blood"), manifest).unwrap();
    dir
}

const OTHER_MANIFEST: &str = "Package { name: \"other\", version: \"1.2.3\" } // keep\r\n";

#[test]
fn synchronizes_blood_as_both_primary_and_additional_output() {
    let dir = blood_outputs(json!(["package.blood"]), OTHER_MANIFEST);
    let root = dir.path();
    assert_eq!(changenote::status(root).unwrap().len(), 2);
    assert_eq!(read(root, "other/package.blood"), OTHER_MANIFEST);
    changenote::version(root).unwrap();
    assert_eq!(read(root, "VERSION"), "1.3.0\n");
    assert_eq!(
        read(root, "package.blood"),
        r#"Package { name: "app", version: "1.3.0" }"#
    );
    assert_eq!(read(root, "other/VERSION"), "1.2.4\n");
    assert_eq!(
        read(root, "other/package.blood"),
        OTHER_MANIFEST.replace("1.2.3", "1.2.4")
    );
    assert!(!root.join("package.lock").exists());
    assert!(!root.join("other/package.lock").exists());
}

#[test]
fn invalid_blood_output_leaves_all_packages_untouched() {
    for (outputs, manifest) in [
        (json!(["package.blood"]), r#"Package { name: "other" }"#),
        (
            json!(["package.blood"]),
            r#"Package { name: "other", version: "9.0.0" }"#,
        ),
        (json!(["missing/package.blood"]), OTHER_MANIFEST),
        (json!(["package.blood", "./package.blood"]), OTHER_MANIFEST),
        (json!(["../package.blood"]), OTHER_MANIFEST),
        (json!(["workspace.blood"]), OTHER_MANIFEST),
    ] {
        let dir = blood_outputs(outputs.clone(), manifest);
        let root = dir.path();
        fs::create_dir(root.join("other/missing")).unwrap();
        fs::write(root.join("other/workspace.blood"), "1.2.3\n").unwrap();
        fs::write(root.join("CHANGELOG.md"), "# App\n").unwrap();
        fs::write(root.join("other/CHANGELOG.md"), "# Other\n").unwrap();
        let snapshot = || {
            [
                ".changenote/config.json",
                ".changenote/change.md",
                "package.blood",
                "VERSION",
                "CHANGELOG.md",
                "other/package.blood",
                "other/VERSION",
                "other/CHANGELOG.md",
                "other/workspace.blood",
            ]
            .map(|path| read(root, path))
        };
        let before = snapshot();
        assert!(changenote::status(root).is_err(), "{outputs}: {manifest}");
        assert_eq!(snapshot(), before);
        assert!(changenote::version(root).is_err(), "{outputs}: {manifest}");
        assert_eq!(snapshot(), before);
        assert!(!root.join("other/missing/package.blood").exists());
        assert!(!root.join(".changenote/releases.json").exists());
    }
}

#[test]
fn updates_poetry_as_an_additional_version_output() {
    let dir = fixture(json!(["pyproject.toml"]));
    let before = "[tool.poetry]\nversion = \"1.2.3\" # release\n";
    fs::write(dir.path().join("pyproject.toml"), before).expect("write Poetry version output");
    fs::write(dir.path().join("poetry.lock"), "unchanged lock\n")
        .expect("write Poetry lockfile sentinel");
    assert_eq!(
        changenote::status(dir.path()).expect("plan release with Poetry version output")[0]
            .version
            .to_string(),
        "1.2.4"
    );
    assert_eq!(read(dir.path(), "pyproject.toml"), before);
    changenote::version(dir.path()).expect("update primary and Poetry version output");
    assert_eq!(read(dir.path(), "VERSION"), "1.2.4\n");
    assert_eq!(
        read(dir.path(), "pyproject.toml"),
        before.replace("1.2.3", "1.2.4")
    );
    assert_eq!(read(dir.path(), "poetry.lock"), "unchanged lock\n");
}

#[test]
fn rejects_unsafe_overlapping_missing_and_mismatched_outputs_without_writes() {
    for outputs in [
        json!(null),
        json!([null]),
        json!([""]),
        json!(["../extra"]),
        json!(["/tmp/extra"]),
        json!(["missing"]),
        json!(["VERSION"]),
        json!(["extra", "./extra"]),
        json!(["CHANGELOG.md"]),
        json!([".changenote/value"]),
    ] {
        let dir = fixture(outputs.clone());
        fs::write(dir.path().join("CHANGELOG.md"), "1.2.3\n").unwrap();
        fs::write(dir.path().join(".changenote/value"), "1.2.3\n").unwrap();
        assert!(changenote::status(dir.path()).is_err(), "{outputs}");
        assert!(changenote::version(dir.path()).is_err(), "{outputs}");
        assert_eq!(read(dir.path(), "VERSION"), "1.2.3\n");
        assert!(dir.path().join(".changenote/change.md").exists());
    }
    let dir = fixture(json!(["extra"]));
    fs::write(dir.path().join("extra"), "9.0.0\n").unwrap();
    assert!(
        changenote::status(dir.path())
            .unwrap_err()
            .to_string()
            .contains("does not match")
    );
    assert!(changenote::version(dir.path()).is_err());
    assert_eq!(read(dir.path(), "VERSION"), "1.2.3\n");
}

#[test]
#[cfg(unix)]
fn rejects_output_and_parent_symlinks() {
    use std::os::unix::fs::symlink;
    for parent in [false, true] {
        let dir = fixture(if parent {
            json!(["linked/extra"])
        } else {
            json!(["linked"])
        });
        if parent {
            fs::create_dir(dir.path().join("real")).unwrap();
            fs::write(dir.path().join("real/extra"), "1.2.3\n").unwrap();
            symlink("real", dir.path().join("linked")).unwrap();
        } else {
            symlink("extra", dir.path().join("linked")).unwrap();
        }
        assert!(
            changenote::status(dir.path())
                .unwrap_err()
                .to_string()
                .contains("symlink")
        );
    }
}

#[test]
fn fixed_group_propagation_updates_extra_outputs_and_rejects_cross_package_overlap() {
    let dir = fixture(json!([]));
    let root = dir.path();
    for (name, version) in [("a", "1.0.0"), ("b", "2.0.0")] {
        fs::create_dir(root.join(name)).unwrap();
        fs::write(root.join(name).join("VERSION"), format!("{version}\n")).unwrap();
        fs::write(root.join(name).join("extra"), format!("{version}\n")).unwrap();
    }
    let config = json!({"packages": {
        "a": {"path": "a", "version_file": "VERSION", "version_outputs": ["extra"]},
        "b": {"path": "b", "version_file": "VERSION", "version_outputs": ["extra"]}
    }, "fixed": [["a", "b"]]});
    fs::write(root.join(".changenote/config.json"), config.to_string()).unwrap();
    fs::write(
        root.join(".changenote/change.md"),
        "---\na: patch\n---\nFix\n",
    )
    .unwrap();
    let releases = changenote::version(root).unwrap();
    assert!(releases[1].notes.is_empty());
    for path in ["a/VERSION", "a/extra", "b/VERSION", "b/extra"] {
        assert_eq!(read(root, path), "2.0.1\n");
    }
    let config = json!({"packages": {
        "a": {"path": ".", "version_file": "a/VERSION", "version_outputs": ["b/VERSION"]},
        "b": {"path": "b", "version_file": "VERSION"}
    }});
    fs::write(root.join(".changenote/config.json"), config.to_string()).unwrap();
    assert!(changenote::status(root).is_err());
}
