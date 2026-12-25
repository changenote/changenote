## Diagnose a failed release or publication

Investigate without restoring files, dispatching workflows or retrying writes.
Record the failed command or run, its inputs, the last successful step and any writes that may have completed.
Do not merge another Release PR until the current release and its downstream artifacts are complete.

### Check local failures

- After a failed `version`, compare the reported paths with `git status`, staged and unstaged diffs, and untracked files.
  - Recovery covers only known release files and is not atomic.
  - Check notes, version files, lockfiles, changelogs, legacy batch data and any other files changed by external tools.
  - Ask before restoring confirmed partial writes and never discard unrelated work.
  - Before an approved retry, require a clean tree, no concurrent writer and a `status` plan matching the approved release.
- Use `doctor` to diagnose local inputs and tools, not to verify write access, caches or remote credentials.
- After a failed `tag`, use complete Git history to check each planned tag against the intended release commit.
  - Retry only from a clean tree if the same release is still selected and existing tag targets match.
  - Local tags do not prove that anything was pushed.

### Establish what happened on GitHub

1. Read the original event, workflow, logs and tool versions.
   - Check `action.yml` and the docs in `changenote/action` at the full SHA used by that run.
   - For PR failures, inspect the branch tip, PR marker, head, base and history before proposing cleanup.
   - PR management can fail even when publication succeeds.
   - For hooks, confirm that exactly one merged managed PR matches the release commit in the original push range.
2. Compare the intended release SHA with the newest candidate on the base branch's first-parent history.
   - Check the first parent's configuration and consumed notes against the released packages, versions and tags.
   - For replay failures, compare the complete tree, including lockfiles and retained notes, using compatible tools and caches.
   - Use the reviewed GitHub or custom changelog bodies at the release SHA without running the generator again.
   - Do not infer the release from the branch tip, missing tags or current pending notes.
   - If a newer release replaced the target or verification fails, stop rather than switching releases.
3. Check each package's remote tags, GitHub Release, registry version and artifacts against the intended commit.
   - Stop on conflicting tag targets or names, draft Releases, Releases without tags, or conflicting uploads.
   - Stop on unavailable evidence or API errors instead of assuming work is missing.
   - Use only successful step outputs except for documented failure diagnostics from `/inspect`.

### Assess a retry

- If root Action work remains, prefer the original eligible run with unchanged inputs and the same release SHA.
  - A rerun can also update the next PR and run its changelog generator.
  - A new manual root call only manages PRs and cannot recover skipped post-merge hooks.
  - Hooks restart from the beginning even after successful GitHub publication.
  - Stop unless every hook can safely handle partial and completed uploads.
- For an independent full GitHub retry, require a successful read-only `/inspect` result showing missing work at the intended SHA.
  - Inspection includes completed releases and does not reserve the target or prove CI or registry success.
  - Guard `/publish` and the publication scope of `/prepare` with the same full lowercase 40-character SHA from inspection.
  - Both standalone operations require changelog output and cover tags and Releases, not tags-only or hook-only retries.
- For saved batches containing notes, use matching old tooling for missing publication.
  - The current Action accepts these batches only with complete GitHub publication and cannot run hooks for them.
- Never fabricate or edit a saved batch, rewrite a release commit or Release text, move tags or replace published artifacts.
  - Correct a faulty published package with a new version.

Report completed, missing, conflicting and unknown work by package and recommend the safest next step.
Stop for explicit approval of each repair, rerun or publication.
After any authorized retry, verify the target and check each affected destination again.
