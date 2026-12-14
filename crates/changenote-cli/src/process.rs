//! External programs are available only during fresh version generation.
use super::{changenote, github};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub(super) struct Runner<'a> {
    pub root: &'a Path,
    pub allow_changelog_script: bool,
    pub github_base: Option<&'a str>,
}

impl changenote::GeneratorRunner for Runner<'_> {
    fn github(
        &self,
        repository: &str,
        commits: &BTreeSet<String>,
    ) -> BTreeMap<String, changenote::PullRequest> {
        github::resolve(repository, self.github_base, commits)
    }

    fn script(&self, argv: &[String], input: Vec<u8>) -> Result<Vec<u8>> {
        const LIMIT: usize = 8 * 1024 * 1024;
        ensure!(
            self.allow_changelog_script,
            "review the configured changelog command and pass --allow-changelog-script to run it"
        );
        ensure!(input.len() <= LIMIT, "changelog script input exceeds 8 MiB");
        let mut command = Command::new(&argv[0]);
        command.args(&argv[1..]).current_dir(self.root).env_clear();
        for name in ["PATH", "TMPDIR", "TEMP", "TMP", "SystemRoot"] {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let (status, output) = capture(&mut command, input, Duration::from_secs(30), LIMIT)
            .context("changelog script failed")?;
        ensure!(status.success(), "changelog script exited with {status}");
        Ok(output)
    }
}

pub(super) fn capture(
    command: &mut Command,
    input: Vec<u8>,
    timeout: Duration,
    max_bytes: usize,
) -> Result<(ExitStatus, Vec<u8>)> {
    let start = Instant::now();
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    // A child may write before it reads, or never read at all. Bound both pipes by the same deadline.
    let writer = thread::spawn(move || stdin.write_all(&input));
    let reader = thread::spawn(move || -> Result<Vec<u8>> {
        let mut data = Vec::new();
        stdout.take(max_bytes as u64 + 1).read_to_end(&mut data)?;
        ensure!(
            data.len() <= max_bytes,
            "command output exceeds {max_bytes} bytes"
        );
        Ok(data)
    });
    let result = (|| {
        while !reader.is_finished() {
            ensure!(start.elapsed() < timeout, "command timed out");
            thread::sleep(Duration::from_millis(10));
        }
        let output = reader
            .join()
            .map_err(|_| anyhow::anyhow!("output reader failed"))??;
        while !writer.is_finished() {
            ensure!(start.elapsed() < timeout, "command timed out");
            thread::sleep(Duration::from_millis(10));
        }
        writer
            .join()
            .map_err(|_| anyhow::anyhow!("input writer failed"))??;
        loop {
            ensure!(start.elapsed() < timeout, "command timed out");
            if let Some(status) = child.try_wait()? {
                return Ok((status, output));
            }
            thread::sleep(Duration::from_millis(10));
        }
    })();
    if result.is_err() {
        // A runtime may leave another process holding either pipe open.
        #[cfg(unix)]
        if let Some(group) = rustix::process::Pid::from_raw(child.id() as i32) {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn oversized_input_is_rejected_before_starting_a_command() {
        use changenote::GeneratorRunner;
        let runner = Runner {
            root: Path::new("."),
            allow_changelog_script: true,
            github_base: None,
        };
        let error = runner
            .script(&["does-not-exist".into()], vec![0; 8 * 1024 * 1024 + 1])
            .unwrap_err();
        assert!(error.to_string().contains("input exceeds"));
    }

    #[test]
    fn timeout_and_output_limit_apply_even_when_input_is_blocked() {
        for (script, error) in [
            ("sleep 10 & wait", "timed out"),
            ("printf 'oversized'; exec sleep 10", "exceeds"),
        ] {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            let result = capture(
                &mut command,
                vec![0; 1024 * 1024],
                Duration::from_millis(500),
                4,
            );
            assert!(result.unwrap_err().to_string().contains(error));
        }
    }
}
