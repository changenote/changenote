# Project checks

Use the named sections of `docs/development.md` for commands.
Check them against the current manifests, test targets and `.github/workflows/ci.yml`.
Inspect any other affected workflows.
Run focused regression tests first and select the groups below by impact.

## Select checks

- Rust changes: follow **Rust checks**, including formatting, Clippy, workspace tests and the release build.
  - For configuration changes, include the schema comparison.
  - For affected package managers and languages, run the documented real-tool tests with `--show-output`.
    Report each `Skipping real ... test` message as missing coverage even when Cargo succeeds.
    Use the isolated Poetry command, not a new project dependency.
- Workflow or release-helper changes: run **Workflow and publication checks**.
  Local mocks do not establish hosted permissions or publication success.
- Distribution changes: run the Rust, publication, archive and Python checks.
  For resource-only changes, run the publication tests and check the affected copies under **Package resources**.
  Report mismatches instead of copying files unless corrections are authorized.
- Documentation or skill changes: check examples, paths, links and commands against the implementation.
  - For `.agents/skills/`, verify frontmatter, name and directory agreement, activation, links and affected helpers.
    These files are not the bundled skill.
  - For bundled guidance, use the [bundled skill audit](bundled-skill.md).
  - For site content, navigation or `zensical.toml`, include the [site checks](site.md).

## Verify distribution artifacts

1. Follow **Cargo archive assembly**.
   Use the assembly helper, not direct `cargo package` or publication.
   Select the new archive for the version in `crates/changenote/Cargo.toml`, not a stale match.
2. Extract the archive into a new temporary directory outside the checkout.
   Verify that it contains `SKILL.md` and every registered `references/*.md` guide.
   Run `cargo test --locked --manifest-path <extracted-package>/Cargo.toml` with `CARGO_TARGET_DIR` set to the checkout's absolute `target/` path.
   Remove only the temporary directory you created, including on failure.
3. Follow **Python distribution** with the Python version from CI when available.
   Report any difference.
   Check that the isolated invocation selects the wheel just built from this checkout.
   Use a fresh output directory if needed instead of deleting unrelated wheels.
   A local build does not verify wheels on other platforms.

## Check release notes

Apply the note policy in `AGENTS.md` to user and release artifact impact.
Verify affected package names, bumps and nonempty summaries.
If no release is needed, explain why without creating a marker note.

Use `cargo run --locked -p changenote -- status` to validate the plan, not to prove PR coverage.
For coverage, run `cargo run --locked -p changenote -- check --since <base-ref>` only with a clean tree, committed changes and a verified local base ref.
It excludes uncommitted and untracked changes.
Do not stash, commit, fetch or claim an exemption just to make the check pass.
