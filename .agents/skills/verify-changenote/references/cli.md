# Reproduce a CLI scenario

Read the matching scenario from the skill index before launch.
Run the public CLI in a fresh helper-owned project for each scenario unless its preconditions say otherwise.
Keep the fixture free of external credentials.
Use one Bash session so the variables and cleanup trap stay active.

## Launch

Run from the repository root on Linux with Bash, Git, uv with Python 3.11 or later, stable Rust with edition 2024 support, and util-linux `script`.
The helper runs each command in a fresh PTY and keeps proof outside the disposable project.

```bash
set -euo pipefail
CONTROL=.agents/skills/verify-changenote/scripts/control.py
RUN=$(uv run --script "$CONTROL" launch)
trap 'uv run --script "$CONTROL" cleanup "$RUN"' EXIT
FIXTURE=$(uv run --no-project python -c \
  'import json, sys; print(json.load(open(sys.argv[1]))["scratch"] + "/project")' \
  "$RUN/run.json")
```

A successful launch gives you a ready project with `verify-pkg` at `1.2.3`.
On failure, inspect the evidence path printed to stderr.

Use one driver per run.
Do not change source files while another run is collecting proof of that build.
Never drive the user's repository release state or attach to a shared instance.

## Doctor

Run this read-only check first when a command gives an unexpected result:

```bash
uv run --script "$CONTROL" doctor "$RUN"
```

Stop if the helper reports a failure.
An `unknown` Git, cache, or credentials check is not a failure for the plain-text fixture.
A passing local doctor does not prove registry access, remote permissions, or a successful release.

## Drive

Run each CLI action through the driver.
Use only `$FIXTURE` for setup files and fixture Git commands.
For example, read the initial empty release plan with:

```bash
uv run --script "$CONTROL" drive "$RUN" plan-empty status
```

Use a lowercase kebab-case label that identifies the feature and entry point.
The helper supplies `--root` and returns the CLI exit code.
Expected failures need explicit exit-code checks in the journey; do not hide unexpected failures with `|| true`.
For commands that use stdin, pipe the message and keep `--message-file -` as the final arguments.

Release commands and hidden release options are out of scope even in a fixture.
Only the PR coverage scenario makes local commits, in its own scratch repository.
It needs an existing Git identity; do not set or change `user.name` or `user.email`.

## Evidence

Evidence is stored under `.verifications/YYYY_MM_DD_HH_MM_cli-changenote-<unique-suffix>/` at the repository root.
Do not commit these ignored artifacts.

- `run.json`, `source.txt`, and `build.txt` identify the project, source revision, working-tree diff, and build.
- Each numbered step contains `command.json` with the argument list, exact shell command, working directory, and exit code.
  - For piped messages, `stdin_file` identifies the saved input used by the shell redirection.
  - `terminal.txt` is the PTY transcript with session metadata.
  - `output.txt` is the terminal output with CRLF changed to LF.
  - CLI stdout and stderr share the PTY.
    On a failed `doctor` or `check`, check the JSON report and trailing diagnostic separately.
  - `script-stderr.txt` contains diagnostics from the PTY launcher, not a separate CLI stderr stream.
  - `stdin.txt` records a piped Markdown message when used.
- `before/` and `after/` contain full fixture files and SHA-256 inventories.
  - Read-only commands must have identical inventories, including Git refs and metadata.
  - For mutations, inspect the saved note bytes as well as a second public `status` view.
- Record setup actions, assertions, expected failures and entry points covered in `$RUN/proof.md`.
  - Report missing prerequisites and untested paths; do not replace an unavailable path with a convenient one.
  - One successful entry point does not prove other entry points or untested project configurations.

Exercise public commands, not internal library setters or test-only endpoints.
Fixture setup can write prerequisite data, but must not write the result that the journey claims to prove.
Verify the action and resulting state, not only a success message.
Do not use mocks for these local CLI paths.
Mocks for external systems are acceptable only at an existing production boundary, and do not prove hosted behavior.

`status` is the safe release preview; there is no mapped release dry-run.
Its before/after inventories must show no changed, added, or removed files or Git refs.
Do not infer that a command is safe from its name.
Cargo can access dependency registries during builds and runs; this recipe does not measure network traffic.
It does not prove network isolation, package-manager synchronization, Python installation, shell integration, or hosted publication.

## Cleanup

Run cleanup after success and after every failed journey.
Keep the EXIT trap active until cleanup succeeds:

```bash
uv run --script "$CONTROL" cleanup "$RUN"
trap - EXIT
test -s "$RUN/cleanup.json"
test -s "$RUN/build.txt"
test -d "$RUN/final/files"
test ! -e "$FIXTURE"
```

You can retry cleanup after a failure.
After cleanup, launch a new run for more verification.
Never kill by process name.
After cleanup, inspect the saved transcript, command record, snapshots, and `proof.md` to confirm they still exist.

## Helpers

Always run [control.py](../scripts/control.py) with `uv run --script`; do not execute its path directly.
Use `uv run --script "$CONTROL" --help` for the command syntax.

Run [the helper regression tests](../scripts/test_control.py) after moving or changing the driver:

```bash
uv run --script .agents/skills/verify-changenote/scripts/test_control.py
```

The stdin tests require GNU `timeout` and use the real CLI.
Find setup-failure proof under `.verifications/*_launch-failure-*/`.

If a prerequisite is missing or the checkout does not build, keep any failed-run evidence and report the blocker.
