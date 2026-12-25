use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod changelog_controls;
mod cli_inputs;
mod completion;
mod config_policies;
mod doctor;
mod generators;
mod go_modules;
mod gradle_properties;
mod lockfiles;
mod manifest_versions;
mod mixed_bumps;
mod multilanguage_config;
mod planning;
mod planning_examples;
mod pr_check;
mod release_history;
mod release_notes;
mod releases;
mod sections;
mod skill;
mod sources;
mod tag_prefix;
mod version_outputs;
mod xcconfig_versions;

fn write(root: &Path, path: &str, content: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                files.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

fn cli(root: &Path, path: Option<&Path>, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_changenote"));
    command.current_dir(root).args(args);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    command.output().expect("run changenote")
}

fn stdout(output: Output) -> String {
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("read CLI output")
}

fn success(output: Output) -> Value {
    serde_json::from_str(&stdout(output)).expect("parse CLI JSON")
}
