use changenote::Bump;
use changenote_core as changenote;
use semver::Version;
use serde_json::Map;
use std::fs;
use std::path::Path;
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

#[test]
fn json_replaces_only_the_top_level_version_token() {
    for (before, old_token) in [
        (
            "{\"version\":\"1.2.3\",\"nested\":{\"version\":\"1.2.3\"}}",
            "\"1.2.3\"",
        ),
        (
            "{\r\n\t\"version\" : \"1.2.3\",\r\n\t\"text\":\"escaped \\\"version\\\"\"\r\n}",
            "\"1.2.3\"",
        ),
        (
            "{\n    \"version\": \"1.2.3\",\n    \"n\": 1.000e+400\n}\n",
            "\"1.2.3\"",
        ),
        (
            r#"{"ver\u0073ion": "1.2.\u0033", "nested": {"version": "1.2.3"}}"#,
            r#""1.2.\u0033""#,
        ),
    ] {
        let dir = project("package.json", before);
        note(dir.path());
        changenote::version(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("package.json")).unwrap(),
            before.replacen(old_token, "\"1.3.0\"", 1)
        );
    }
}

#[test]
fn rejects_duplicate_version_and_non_json_without_writes() {
    for before in [
        r#"{"version":"1.2.3","version":"2.0.0"}"#,
        r#"{"version":"1.2.3","ver\u0073ion":"1.2.3"}"#,
        "{\"version\":\"1.2.3\",}",
        "{\"version\":\"1.2.3\" /* comment */}",
    ] {
        let dir = project("package.json", before);
        fs::write(
            dir.path().join(".changenote/fix.md"),
            "---\npkg: patch\n---\n\nFix",
        )
        .unwrap();
        assert!(changenote::status(dir.path()).is_err());
        assert!(changenote::version(dir.path()).is_err());
        assert_eq!(
            fs::read_to_string(dir.path().join("package.json")).unwrap(),
            before
        );
        assert!(dir.path().join(".changenote/fix.md").exists());
        assert!(!dir.path().join("CHANGELOG.md").exists());
    }
}

#[test]
fn reads_and_updates_manifest_versions() {
    for (filename, before, after) in [
        ("other.blood", "1.2.3\n", "1.3.0\n"),
        ("other.lean", "1.2.3\n", "1.3.0\n"),
        (
            "lakefile.lean",
            "package \"my-pkg\" where\r\n  version := v!\"1.2.3\" -- keep 1.2.3\r\n",
            "package \"my-pkg\" where\r\n  version := v!\"1.3.0\" -- keep 1.2.3\r\n",
        ),
        (
            "package.blood",
            ".Package { name: \"pkg\", version: (\"\"\"\r\n    1.2.\\x33\r\n    \"\"\") }",
            ".Package { name: \"pkg\", version: (\"\"\"\r\n    1.3.0\r\n    \"\"\") }",
        ),
        (
            "package.blood",
            r#"Package { name: "pkg", version: "1.2.3", toolchain: "1.2.3" }"#,
            r#"Package { name: "pkg", version: "1.3.0", toolchain: "1.2.3" }"#,
        ),
        (
            "lakefile.toml",
            "# Lake\nname = 'pkg'\nversion = \"1.2.3\" # release\n\n[[require]]\nname = 'other'\nversion = '1.2.3'\n",
            "# Lake\nname = 'pkg'\nversion = \"1.3.0\" # release\n\n[[require]]\nname = 'other'\nversion = '1.2.3'\n",
        ),
        (
            "Cargo.toml",
            "# Package\n[package]\nname = 'pkg'\nversion = \"1.2.3\" # release\n\n[dependencies]\nother = '1.2.3'\n",
            "# Package\n[package]\nname = 'pkg'\nversion = \"1.3.0\" # release\n\n[dependencies]\nother = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "[project]\nname = 'pkg'\nversion = \"1.2.3\" # release\ndependencies = ['other==1.2.3']\n\n[tool.example]\nversion = '1.2.3'\n",
            "[project]\nname = 'pkg'\nversion = \"1.3.0\" # release\ndependencies = ['other==1.2.3']\n\n[tool.example]\nversion = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "# Poetry\n[tool.poetry]\nname = 'pkg'\nversion = \"1.2.3\" # release\n\n[tool.poetry.dependencies]\nother = '1.2.3'\n\n[tool.example]\nversion = '1.2.3'\n",
            "# Poetry\n[tool.poetry]\nname = 'pkg'\nversion = \"1.3.0\" # release\n\n[tool.poetry.dependencies]\nother = '1.2.3'\n\n[tool.example]\nversion = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "[project]\nname = 'pkg'\ndynamic = ['dependencies']\n\n[tool.poetry]\nversion = \"1.2.3\" # release\n",
            "[project]\nname = 'pkg'\ndynamic = ['dependencies']\n\n[tool.poetry]\nversion = \"1.3.0\" # release\n",
        ),
        (
            "pyproject.toml",
            "[project]\nversion = \"1.2.3\" # release\n\n[tool.poetry]\nversion = '0.9.0' # ignored\n",
            "[project]\nversion = \"1.3.0\" # release\n\n[tool.poetry]\nversion = '0.9.0' # ignored\n",
        ),
        (
            "package.json",
            "{\n  \"name\": \"pkg\",\n  \"version\": \"1.2.3\",\n  \"dependencies\": {\n    \"other\": \"1.2.3\"\n  }\n}\n",
            "{\n  \"name\": \"pkg\",\n  \"version\": \"1.3.0\",\n  \"dependencies\": {\n    \"other\": \"1.2.3\"\n  }\n}\n",
        ),
    ] {
        let dir = project(filename, before);
        note(dir.path());
        let releases = changenote::status(dir.path()).unwrap();
        assert_eq!(releases[0].old_version, Version::new(1, 2, 3));
        assert_eq!(releases[0].version, Version::new(1, 3, 0));
        assert_eq!(
            fs::read_to_string(dir.path().join(filename)).unwrap(),
            before
        );
        fs::write(dir.path().join("untouched.lock"), "unchanged").unwrap();
        let releases = changenote::version(dir.path()).unwrap();
        assert_eq!(releases[0].tag, "v1.3.0");
        assert_eq!(
            fs::read_to_string(dir.path().join(filename)).unwrap(),
            after
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("untouched.lock")).unwrap(),
            "unchanged"
        );
        assert!(!dir.path().join(".changenote/change.md").exists());
        assert!(changenote::version(dir.path()).unwrap().is_empty());
    }
}

#[test]
fn lake_preserves_bytes_outside_the_package_version() {
    for (filename, source) in [
        (
            "lakefile.toml",
            "# 版本 1.2.3\nname = 'pkg'\nversion = \"TARGET\" # keep\n\n[[require]]\nname = 'other'\nversion = '1.2.3'",
        ),
        (
            "lakefile.lean",
            "package «測試» where\n  -- 版本 1.2.3\n  version := v!\"TARGET\" -- keep\n\nrequire other from git \"https://example.org/other\" @ \"1.2.3\"",
        ),
    ] {
        for newline in ["\n", "\r\n"] {
            let source = source.replace('\n', newline);
            let dir = project(filename, &source.replace("TARGET", "1.2.3"));
            note(dir.path());
            changenote::version(dir.path()).unwrap();
            assert_eq!(
                fs::read(dir.path().join(filename)).unwrap(),
                source.replace("TARGET", "1.3.0").as_bytes(),
                "{filename} with {newline:?}"
            );
        }
    }
}

#[test]
fn blood_replaces_only_the_root_version_bytes() {
    let manifest = r##"Package {
    name: "pkg" // 版本: "1.9.9"
    deps: [Dep { name: "lib", source: .Git { url: "https://example.org/lib", tag: "v1.9.9", version: "1.9.9" } }]
    version: (r#"TARGET"#), // version: "1.9.9"
    test_deps: [Dep { name: "test", source: .Git { url: "https://example.org/test", tag: "quoted \"//}\"", version: "1.9.9" } }]
}
"##;
    for newline in ["\n", "\r\n"] {
        let manifest = manifest.replace('\n', newline);
        let before = manifest.replace("TARGET", "1.9.9");
        let after = manifest.replace("TARGET", "1.10.0");
        let dir = project("package.blood", &before);
        let root = dir.path();
        fs::write(root.join("package.lock"), "pinned\n").unwrap();
        note(root);
        changenote::version(root).unwrap();
        assert_eq!(
            fs::read(root.join("package.blood")).unwrap(),
            after.as_bytes()
        );
        assert_eq!(fs::read(root.join("package.lock")).unwrap(), b"pinned\n");
    }
}

#[test]
fn preserves_exact_json_numbers_when_updating_version() {
    for number in [
        "0.0100000000000000000001",
        "18446744073709551616001",
        "-18446744073709551616001",
        "1.234567890123456789e+400",
    ] {
        let before = format!(
            "{{\n  \"name\": \"pkg\",\n  \"version\": \"1.2.3\",\n  \"custom\": {{\n    \"number\": {number},\n    \"values\": [\n      {number}\n    ]\n  }}\n}}\n"
        );
        let dir = project("package.json", &before);
        note(dir.path());
        assert_eq!(
            changenote::status(dir.path()).unwrap()[0].version,
            Version::new(1, 3, 0)
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("package.json")).unwrap(),
            before
        );
        changenote::version(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("package.json")).unwrap(),
            before.replace("\"1.2.3\"", "\"1.3.0\"")
        );
    }
}

#[test]
fn preserves_json_objects_with_number_sentinel_keys() {
    for value in ["1.0", "not a number"] {
        let before = format!(
            "{{\n  \"version\": \"1.2.3\",\n  \"custom\": {{\n    \"$serde_json::private::Number\": \"{value}\"\n  }},\n  \"values\": [\n    {{\n      \"$serde_json::private::Number\": \"{value}\"\n    }}\n  ]\n}}\n"
        );
        let dir = project("package.json", &before);
        note(dir.path());
        assert_eq!(
            changenote::status(dir.path()).unwrap()[0].version,
            Version::new(1, 3, 0)
        );
        changenote::version(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join("package.json")).unwrap(),
            before.replace("\"1.2.3\"", "\"1.3.0\"")
        );
    }
}

#[test]
fn rejects_deeply_nested_json_without_writes() {
    let content = format!(
        "{{\"version\":\"1.2.3\",\"custom\":{}null{}}}",
        "[".repeat(128),
        "]".repeat(128)
    );
    let dir = project("package.json", &content);
    fs::write(
        dir.path().join(".changenote/change.md"),
        "---\npkg: minor\n---\nChange\n",
    )
    .unwrap();
    assert!(changenote::status(dir.path()).is_err());
    assert!(changenote::version(dir.path()).is_err());
    assert_eq!(
        fs::read_to_string(dir.path().join("package.json")).unwrap(),
        content
    );
    assert!(dir.path().join(".changenote/change.md").exists());
    assert!(!dir.path().join("CHANGELOG.md").exists());
    assert!(!dir.path().join(".changenote/releases.json").exists());
}

#[test]
fn rejects_invalid_or_indirect_manifest_versions_without_writes() {
    for (filename, content) in [
        ("workspace.blood", "1.2.3"),
        ("package.blood", "1.2.3"),
        ("package.blood", r#"Package { name: "pkg" }"#),
        ("package.blood", r#"Package { toolchain: "1.2.3" }"#),
        (
            "package.blood",
            r#"Package { deps: [Dep { source: .Git { version: "1.2.3" } }] }"#,
        ),
        (
            "package.blood",
            r#"Package { version: "1.2.3", version: "1.2.3" }"#,
        ),
        (
            "package.blood",
            r#"Package { version: "1.2.3", version: "2.0.0" }"#,
        ),
        ("package.blood", r#"Package { version "1.2.3" }"#),
        ("package.blood", "Package { version: 123 }"),
        ("package.blood", r#"Package { version: "$release" }"#),
        ("package.blood", r#"Package { version: "1.2.3" + suffix }"#),
        ("package.blood", r#"Package { version: "1.2.3", deps: [} }"#),
        ("package.blood", r#"Package { version: "1.2.3 }"#),
        ("package.blood", r#"Package { version: "1.2" }"#),
        ("package.blood", r#"Package { version: "v1.2.3" }"#),
        ("package.blood", r#"Package { version: "01.2.3" }"#),
        ("package.blood", r#"Package { version: "1.2.3-rc.1" }"#),
        ("package.blood", r#"Package { version: "1.2.3+build" }"#),
        ("lakefile.lean", "1.2.3\n"),
        (
            "lakefile.lean",
            "package pkg where\n  testDriver := \"test\"\n",
        ),
        ("lakefile.lean", "package pkg where\n  version := computed"),
        ("lakefile.lean", "package pkg where\n  version := \"1.2.3\""),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"01.2.3\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3-rc.1\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3+build\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3\"\n  version := v!\"1.2.3\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3\" |>.toString",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  description := toString (version : StdVer) where\n  version := v!\"1.2.3\"",
        ),
        (
            "lakefile.lean",
            "meta if false then do\n#check Nat\npackage pkg where\n  version := v!\"1.2.3\"",
        ),
        (
            "lakefile.lean",
            "meta if true then\n@[deprecated \"old\"]\npackage pkg where version := v!\"1.2.3\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"{major}.2.3\"",
        ),
        (
            "lakefile.lean",
            "package pkg {\n  description := toString (version : StdVer) where\n  version := v!\"1.2.3\"\n}",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3\"\n  description := \"pkg\"\n    version := v!\"2.0.0\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3\"\n  description := toString `where\n  version := v!\"2.0.0\"",
        ),
        (
            "lakefile.lean",
            "package pkg where\n  version := v!\"1.2.3\"\n  description := xs[0]'h\n  version := v!\"2.0.0\"\n  homepage := xs[0]'h",
        ),
        (
            "lakefile.lean",
            "meta if false then do\n/-- Helper. -/ def helper := 1\npackage pkg where\n  version := v!\"1.2.3\"",
        ),
        ("lakefile.toml", "name = 'pkg'\n"),
        ("lakefile.toml", "[package]\nversion = '1.2.3'\n"),
        ("lakefile.toml", "[[require]]\nversion = '1.2.3'\n"),
        ("lakefile.toml", "version = 123\n"),
        (
            "lakefile.toml",
            "version = { major = 1, minor = 2, patch = 3 }\n",
        ),
        ("lakefile.toml", "version = '1.2'\n"),
        ("lakefile.toml", "version = 'v1.2.3'\n"),
        ("lakefile.toml", "version = '01.2.3'\n"),
        ("lakefile.toml", "version = '1.2.3-beta.1'\n"),
        ("lakefile.toml", "version = '1.2.3+build'\n"),
        ("lakefile.toml", "version = '1.2.3'\nversion = '1.2.3'\n"),
        ("lakefile.toml", "version = [\n"),
        ("Cargo.toml", "[package]\nname = 'pkg'\n"),
        (
            "Cargo.toml",
            "[package]\nversion.workspace = true\n[workspace.package]\nversion = '1.2.3'\n",
        ),
        ("Cargo.toml", "[package]\nversion = 123\n"),
        ("Cargo.toml", "[package]\nversion = '1.2.3-beta.1'\n"),
        ("Cargo.toml", "[package"),
        ("pyproject.toml", "[project]\ndynamic = ['version']\n"),
        (
            "pyproject.toml",
            "[project]\nversion = '1.2.3'\ndynamic = ['version']\n",
        ),
        ("pyproject.toml", "[tool.poetry]\nname = 'pkg'\n"),
        ("pyproject.toml", "[tool.poetry]\nversion = 123\n"),
        ("pyproject.toml", "[tool.poetry]\nversion = 'banana'\n"),
        (
            "pyproject.toml",
            "[tool.poetry]\nversion = '1.2.3-beta.1'\n",
        ),
        ("pyproject.toml", "[tool.poetry]\nversion = '1.2.3+build'\n"),
        (
            "pyproject.toml",
            "[project]\ndynamic = ['version']\n[tool.poetry]\nversion = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "[project]\nversion = 123\n[tool.poetry]\nversion = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "[project]\nversion = 'banana'\n[tool.poetry]\nversion = '1.2.3'\n",
        ),
        (
            "pyproject.toml",
            "[project]\nversion = '1.2.3'\ndynamic = ['version']\n[tool.poetry]\nversion = '1.2.3'\n",
        ),
        ("pyproject.toml", "[project]\nversion = '1.2.3+build'\n"),
        ("package.json", "{\"name\":\"pkg\"}"),
        ("package.json", "{\"version\":123}"),
        ("package.json", "{\"version\":\"banana\"}"),
        ("package.json", "{\"version\":\"1.2.3-beta.1\"}"),
        ("package.json", "{"),
    ] {
        let uninitialized = tempfile::tempdir().expect("create init rejection directory");
        fs::write(uninitialized.path().join(filename), content).expect("write invalid manifest");
        assert!(
            changenote::init_with_version_file(uninitialized.path(), "pkg", Path::new(filename))
                .is_err(),
            "init accepted {filename}: {content}"
        );
        assert!(!uninitialized.path().join("VERSION").exists());
        assert!(!uninitialized.path().join(".changenote").exists());
        assert_eq!(
            fs::read_to_string(uninitialized.path().join(filename)).expect("read invalid manifest"),
            content
        );
        let dir = project(filename, content);
        let root = dir.path();
        let config = fs::read(root.join(".changenote/config.json")).unwrap();
        let change = "---\npkg: minor\n---\nChange\n";
        fs::write(root.join(".changenote/change.md"), change).unwrap();
        assert!(changenote::status(root).is_err(), "accepted {content}");
        assert!(changenote::version(root).is_err(), "accepted {content}");
        assert_eq!(fs::read_to_string(root.join(filename)).unwrap(), content);
        assert_eq!(
            fs::read(root.join(".changenote/config.json")).unwrap(),
            config
        );
        assert_eq!(
            fs::read_to_string(root.join(".changenote/change.md")).unwrap(),
            change
        );
        assert!(!root.join("CHANGELOG.md").exists());
        assert!(!root.join(".changenote/releases.json").exists());
    }
}

fn blood(root: &Path, args: &[&str]) -> std::io::Result<Vec<u8>> {
    let output = std::process::Command::new("blood")
        .current_dir(root)
        .env("BLOOD_OFFLINE", "1")
        .env("BLOOD_TOOLCHAIN_AUTO", "0")
        .args(args)
        .output()?;
    assert!(
        output.status.success(),
        "blood {args:?} failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(output.stdout)
}

fn check_blood(root: &Path, packages: &[(&str, &str)]) {
    for &(name, version) in packages {
        let info = blood(root, &["--json", "pkg", "info", name]).unwrap();
        let info: serde_json::Value = serde_json::from_slice(&info).unwrap();
        assert_eq!(info["version"], version, "{name}");
    }
    blood(root, &["check"]).unwrap();
}

#[test]
fn real_blood_accepts_updated_single_package_and_workspace_versions() {
    let library = |name: &str| {
        format!(
            "namespace {name}\n\npub fn value() -> i32 {{ 42 }}\n\ntest \"returns 42\" {{ assert value() == 42 }}\n"
        )
    };
    let single = || {
        let dir = project(
            "package.blood",
            r#"Package { name: "pkg", version: "1.2.3" }"#,
        );
        fs::create_dir(dir.path().join("src")).unwrap();
        fs::write(dir.path().join("src/lib.blood"), library("pkg")).unwrap();
        dir
    };

    let dir = single();
    let root = dir.path();
    if let Err(error) = blood(root, &["--version"]) {
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
        eprintln!("Skipping real Blood test: {error}");
        return;
    }
    check_blood(root, &[("pkg", "1.2.3")]);
    note(root);
    changenote::version(root).unwrap();
    check_blood(root, &[("pkg", "1.3.0")]);

    let workspace = single();
    let root = workspace.path();
    let members = r#"Workspace { members: [".", "apps/*", "pkg/*"] }"#;
    fs::write(root.join("workspace.blood"), members).unwrap();
    fs::create_dir_all(root.join("apps/cli")).unwrap();
    let cli = r#"Package { name: "cli", version: "1.2.3", entry: "cli.main", deps: [Dep { name: "helper" }] }"#;
    fs::write(root.join("apps/cli/package.blood"), cli).unwrap();
    fs::write(
        root.join("apps/cli/main.blood"),
        "namespace cli\n\npub fn main() { assert helper.value() == 42 }\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("pkg/helper")).unwrap();
    fs::write(
        root.join("pkg/helper/package.blood"),
        r#"Package { name: "helper", version: "1.2.3" }"#,
    )
    .unwrap();
    fs::write(root.join("pkg/helper/lib.blood"), library("helper")).unwrap();
    fs::write(
        root.join(".changenote/config.json"),
        serde_json::json!({"packages": {
            "pkg": {"path": ".", "version_file": "package.blood"},
            "cli": {"path": "apps/cli", "version_file": "package.blood"},
            "helper": {"path": "pkg/helper", "version_file": "package.blood"}
        }})
        .to_string(),
    )
    .unwrap();
    check_blood(
        root,
        &[("pkg", "1.2.3"), ("cli", "1.2.3"), ("helper", "1.2.3")],
    );
    changenote::add(root, "fix", vec!["helper".into()], Bump::Patch, "Fix").unwrap();
    changenote::version(root).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("workspace.blood")).unwrap(),
        members
    );
    assert_eq!(
        fs::read_to_string(root.join("apps/cli/package.blood")).unwrap(),
        cli
    );
    check_blood(
        root,
        &[("pkg", "1.2.3"), ("cli", "1.2.3"), ("helper", "1.2.4")],
    );
}

#[test]
fn real_lake_accepts_updated_package_version() {
    if !std::process::Command::new("lake")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        eprintln!("Skipping real Lake test: tool not installed");
        return;
    }
    check_lake_version("lakefile.toml", "name = 'pkg'\nversion = '1.2.3'\n");
    check_lake_version(
        "lakefile.lean",
        r#"import Lake
open Lake DSL

package "my-pkg" where
  versionTags := #["v1.2.3"]
  version := v!"1.2.3"
  description := toString (version : StdVer) where
  version := v!"0.0.1"
"#,
    );
    check_lake_version(
        "lakefile.lean",
        "import Lake\nopen Lake DSL\npackage Acme.«my-pkg» { version := v!\"1.2.3\" }\n",
    );
    check_lake_version(
        "lakefile.lean",
        r#"import Lake
open Lake DSL

def xs := ["x"]
theorem h : 0 < xs.length := by decide

meta if false then
  #check Nat
open Lean in
package pkg where
  description := toString `where
  homepage := xs[0]'h
  version := v!"1.2.3"
"#,
    );
}

fn check_lake_version(filename: &str, content: &str) {
    let dir = project(filename, content);
    note(dir.path());
    changenote::version(dir.path()).expect("update Lake package version");
    let output = std::process::Command::new("lake")
        .current_dir(dir.path())
        .args(["translate-config", "toml", "normalized.toml"])
        .output()
        .expect("load updated configuration with Lake");
    assert!(
        output.status.success(),
        "Lake rejected the updated configuration: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let normalized = fs::read_to_string(dir.path().join("normalized.toml"))
        .expect("read normalized Lake configuration")
        .parse::<toml_edit::DocumentMut>()
        .expect("parse normalized Lake configuration");
    assert_eq!(normalized["version"].as_str(), Some("1.3.0"));
}

#[test]
fn mixed_language_monorepo_updates_only_noted_packages() {
    let native = "package native where\n  version := v!\"1.2.3\" -- keep\n";
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".changenote")).unwrap();
    let mut packages = Map::new();
    for (name, filename, content) in [
        ("python", "pyproject.toml", "[project]\nversion = '0.1.0'\n"),
        ("rust", "Cargo.toml", "[package]\nversion = '0.1.0'\n"),
        ("node", "package.json", "{\"version\":\"0.1.0\"}\n"),
        ("lean", "lakefile.toml", "name = 'pkg'\nversion = '0.1.0'\n"),
        ("native", "lakefile.lean", native),
        (
            "blood",
            "package.blood",
            r#"Package { name: "blood", version: "0.1.0" }"#,
        ),
        ("go", "VERSION", "0.1.0\n"),
    ] {
        fs::create_dir(dir.path().join(name)).unwrap();
        fs::write(dir.path().join(name).join(filename), content).unwrap();
        packages.insert(
            name.into(),
            serde_json::json!({"path": name, "version_file": filename}),
        );
    }
    fs::write(
        dir.path().join(".changenote/config.json"),
        serde_json::json!({"packages": packages}).to_string(),
    )
    .unwrap();
    changenote::add(
        dir.path(),
        "change",
        vec!["python".into(), "go".into(), "lean".into(), "blood".into()],
        Bump::Patch,
        "Fix",
    )
    .unwrap();
    let releases = changenote::version(dir.path()).unwrap();
    assert_eq!(releases.len(), 4);
    assert_eq!(releases[0].tag, "changenote/blood@v0.1.1");
    assert_eq!(releases[1].tag, "changenote/go@v0.1.1");
    assert_eq!(releases[2].tag, "changenote/lean@v0.1.1");
    assert_eq!(releases[3].tag, "changenote/python@v0.1.1");
    assert_eq!(
        fs::read_to_string(dir.path().join("blood/package.blood")).unwrap(),
        r#"Package { name: "blood", version: "0.1.1" }"#
    );
    assert!(!dir.path().join("blood/package.lock").exists());
    assert_eq!(
        fs::read_to_string(dir.path().join("lean/lakefile.toml")).expect("read Lake manifest"),
        "name = 'pkg'\nversion = \"0.1.1\"\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("go/VERSION")).unwrap(),
        "0.1.1\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("rust/Cargo.toml")).unwrap(),
        "[package]\nversion = '0.1.0'\n"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("node/package.json")).unwrap(),
        "{\"version\":\"0.1.0\"}\n"
    );
    assert!(!dir.path().join("rust/CHANGELOG.md").exists());
    let lean = dir.path().join("native/lakefile.lean");
    assert_eq!(fs::read(&lean).unwrap(), native.as_bytes());
    assert!(!dir.path().join("native/CHANGELOG.md").exists());

    let toml = dir.path().join("lean/lakefile.toml");
    let before = fs::read(&toml).unwrap();
    changenote::add(
        dir.path(),
        "feature",
        vec!["native".into()],
        Bump::Minor,
        "Add API",
    )
    .unwrap();
    let releases = changenote::version(dir.path()).unwrap();
    assert_eq!(releases.len(), 1);
    assert_eq!(releases[0].tag, "changenote/native@v1.3.0");
    assert_eq!(
        fs::read_to_string(lean).unwrap(),
        native.replace("1.2.3", "1.3.0")
    );
    assert_eq!(fs::read(toml).unwrap(), before);
}
