# Audit the bundled skill

Check the accuracy of the instructions, not just whether the CLI prints Markdown.
Use this checkout's CLI, not an installed binary or `uvx changenote`.
Read **Package resources** in `docs/development.md` and the index in `crates/changenote-skill/SKILL.md`.
Read the requested guides in `crates/changenote-skill/references/` and any shared rules they depend on.
For a complete audit, check every guide, not only the diff.

## Trace instructions to behavior

Check each command, default, example, restriction and recovery step against its implementation and relevant tests.
Use documentation for context, not as sole evidence.
If tests and code disagree, trace the execution path and report the conflict.
Do not change code or tests to match a guide.

Start with these sources and follow the relevant calls.
Core module names refer to `crates/changenote-core/src/`.
Check core tests under `crates/changenote-core/tests/` and CLI scenarios under `crates/changenote-cli/tests/e2e/`.

| Claim | Start here |
| --- | --- |
| CLI flags, conflicts, defaults, output and dispatch | `crates/changenote-cli/src/lib.rs` |
| Setup, paths and version sources | `init`, `config`, `paths`, `version_file`, `gradle_properties`, `schema.json` |
| Note names, bumps, validation and types | `note`, `generated`, `sections` |
| Groups, paused packages, plans and changelogs | `planning`, `changelog`, `sources`, `template` |
| PR coverage, exemptions and Git comparisons | `check` and CLI `pr_check.rs` |
| Writes, recovery, saved batches, tags and lockfiles | `release`, `transaction`, `lockfile` |
| Topic registration and packaging | `crates/changenote-skill/src/lib.rs`, `crates/changenote/src/main.rs`, `scripts/package_crate.py`, `tests/publication/` |

## Verify Action claims at the right revision

- For a selected Action revision, inspect that exact commit.
  Otherwise prefer the sibling `../action` checkout.
  Read its instructions and record its revision, status and relevant local differences.
  Do not switch branches, reset or modify it.
- If needed, inspect the authoritative `changenote/action` GitHub source at a recorded commit.
  Do not infer the Action API from a CLI release or apply a newer contract to an older pin.
- Trace root and standalone `action.yml` inputs, outputs, permissions and defaults through the scripts and tests.
  Check execution order, routing, release guards, publication controls and retries.
  Source does not prove live permissions, concurrency or publication success.
- If the required revision is unavailable, identify the unverified claims and continue independent CLI checks.
  Do not edit unsupported claims or report a complete match.

## Report or correct mismatches

Report each confirmed mismatch with the guide path, source symbol and evidence.
A verification request alone does not authorize edits.
Repository policy, writing rules and approval requirements can be stricter than CLI behavior.

For authorized corrections only:

1. Make the smallest change to the affected guide or shared index.
   Preserve authorization rules, the skill name, valid frontmatter and the trigger description.
   Do not add a second API reference or maintain a complete export by hand.
2. Recheck the command, example or claim against its source and focused tests.
   Review the affected guides and shared rules again for contradictions.
3. Follow `AGENTS.md` for release notes when operating instructions change.
   Explain why wording-only changes need none.

## Verify the output

Run the assembled-output test in **Package resources** and these focused checks:

```sh
cargo run --locked -p changenote -- skill --help
cargo test --locked -p changenote-cli skill_
uv run --no-project python -m unittest discover -s tests/publication -p 'test_crate_resources.py' -v
```

Confirm that test filters actually select the intended cases.
Compare registered topics with the index and help.
Check that direct topics retain shared rules and that `skill --full` includes all guides once.
Use `cargo run --locked -p changenote -- <command> --help` to check syntax.
For `version` and `tag`, inspect help only.
Report the sections and source revisions checked, any authorized fixes and all unresolved claims.
