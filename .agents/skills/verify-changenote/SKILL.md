---
name: verify-changenote
description: Verify changes in the changenote source repository before a PR, investigate a failed check, reproduce real CLI behavior in an isolated project, check the Zensical site in a browser, or audit the bundled agent skill against the implementation. Not for using changenote in another project, deploying the site, or running a release.
---

# Verify changenote

Read `AGENTS.md` and `README.md` at the repository root.
Check `git status --short`, staged and unstaged changes, and relevant untracked files.
For a branch or PR, also inspect the changes from the merge base with the intended base ref.

## Boundaries

- Treat verification as read-only for source files, including the bundled skill.
  Report defects with evidence.
  Make corrections only when the user requested fixes or the current implementation task authorizes them.
  Honor explicit read-only limits even during implementation.
  After an authorized fix, rerun affected checks.
- Run commands from the repository root and run Python through `uv`.
  Preserve unrelated work and lockfiles.
  Do not install global tools or change dependencies to make checks pass.
- Use disposable fixtures for CLI writes and keep verification evidence out of commits.
  Do not stage or commit changes in the source checkout, push, publish, deploy or dispatch workflows as part of verification.
  Never use `changenote version`, `changenote tag` or the GitHub Release workflow as a check.

## Choose checks

Read only the guides that match the request and affected behavior.
For full local verification, read both Project and Site and run all their check groups.
Add focused CLI scenarios or a bundled skill audit when relevant.

- [Project](references/project.md): select Rust, CI, package, Python, documentation and release-note checks.
- [CLI](references/cli.md): reproduce a user action with the [isolated driver](scripts/control.py).
  Use `uv run --script .agents/skills/verify-changenote/scripts/control.py --help` for syntax.
  Read the matching scenario before launch:
  - [Write notes](references/cli/add-notes.md), including file and stdin messages.
  - [Preview a release plan](references/cli/planning.md).
  - [Check PR coverage](references/cli/pr-checks.md).
  - [Diagnose invalid input](references/cli/doctor.md).
  - [Check skill output, completions or release notes](references/cli/text-outputs.md).
- [Site](references/site.md): build and inspect the documentation on desktop and mobile.
- [Bundled skill](references/bundled-skill.md): check the instructions printed by `changenote skill` against the source.

## Report and stop

Recheck the working tree.
Report the scope, exact commands, results, evidence paths and any changed files.
Separate failures, missing prerequisites, skipped checks and checks outside the requested scope.
Do not claim coverage for a check that did not run.
