use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_changenote"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn skill_prints_the_exact_bundled_markdown_without_configuration() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli(dir.path(), &["skill"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, crate::SKILL.as_bytes());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn skill_topics_include_the_shared_rules_and_compose_the_full_export() {
    let dir = tempfile::tempdir().unwrap();
    let help = cli(dir.path(), &["skill", "--help"]);
    let help = String::from_utf8(help.stdout).unwrap();
    let mut expected = crate::SKILL.to_owned();
    let skill_name = "name: changenote";
    assert!(expected.lines().take(2).eq(["---", skill_name]));
    assert!(expected.contains("Require an explicit request for each release action"));
    assert!(help.contains("--full"));
    for name in [
        "config", "notes", "planning", "check", "version", "tag", "action", "recovery",
    ] {
        assert!(crate::SKILL.contains(&format!("- `{name}`:")));
        assert!(help.contains(name));
        let output = cli(dir.path(), &["skill", name]);
        assert!(output.status.success(), "{name}");
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        let guide = text.strip_prefix(crate::SKILL).unwrap();
        assert!(guide.starts_with("\n## "), "{name}");
        assert_eq!(guide.matches("\n## ").count(), 1, "{name}");
        assert!(!expected.contains(guide), "{name}");
        expected.push_str(guide);
    }

    let full = cli(dir.path(), &["skill", "--full"]);
    assert!(full.status.success());
    assert!(full.stderr.is_empty());
    assert_eq!(full.stdout, expected.as_bytes());
    assert_eq!(
        expected.lines().filter(|&line| line == skill_name).count(),
        1
    );
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn skill_rejects_invalid_requests_without_partial_markdown() {
    let dir = tempfile::tempdir().unwrap();
    for args in [
        vec!["skill", "../notes"],
        vec!["skill", "unknown"],
        vec!["skill", "--full", "notes"],
        vec!["skill", "tag", "version"],
    ] {
        let output = cli(dir.path(), &args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn skill_ignores_root_configuration_and_local_skill_files() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join(".changenote/config.json");
    let local_skill = dir.path().join("SKILL.md");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, "invalid configuration").unwrap();
    fs::write(&local_skill, "local skill must not be read\n").unwrap();

    let clean = tempfile::tempdir().unwrap();
    for mode in [None, Some("notes"), Some("--full")] {
        let mut args = vec!["skill"];
        args.extend(mode);
        let expected = cli(clean.path(), &args);
        assert!(expected.status.success());
        for command in [
            args.clone(),
            [vec!["--root", "missing"], args.clone()].concat(),
            [args, vec!["--root", "missing"]].concat(),
        ] {
            let output = cli(dir.path(), &command);
            assert!(output.status.success(), "{command:?}");
            assert!(output.stderr.is_empty());
            assert_eq!(output.stdout, expected.stdout);
        }
    }

    assert_eq!(fs::read_to_string(config).unwrap(), "invalid configuration");
    assert_eq!(
        fs::read_to_string(local_skill).unwrap(),
        "local skill must not be read\n"
    );
    assert!(!dir.path().join("missing").exists());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn skill_help_is_available_without_configuration() {
    let dir = tempfile::tempdir().unwrap();
    for args in [vec!["--help"], vec!["skill", "--help"]] {
        let output = cli(dir.path(), &args);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        let help = String::from_utf8(output.stdout).unwrap();
        assert!(help.contains("skill"));
        assert!(help.contains("Print the bundled agent skill"));
    }
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}
