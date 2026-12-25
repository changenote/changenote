## Set up, review or upgrade GitHub Actions

Keep reviews read-only and limit setup or upgrades to the requested local edits.
Do not run workflows, change settings or ask for secrets in chat.
Require separate approval before enabling each generator script, post-merge hook or publication target.

1. Trace each event in `.github/workflows/` through the jobs, scripts, permissions and remote writes.
   Check the base branch, committed configuration, version files, lockfiles, managed PRs and release history.
   Verify inputs and outputs against `action.yml` and `docs/` at the selected `changenote/action` SHA, not a CLI commit.
   Pin each external Action to a reviewed full commit SHA from its own repository or mark the proposal as incomplete.
   Select a compatible stable CLI separately and match exact CLI and project tool versions across jobs.
2. For upgrades, compare both revisions and follow `docs/migration.md` at the target SHA.
   Update pins, paths, inputs, preparation scopes, managed branch filters, routing and contract tests together.
   Plan how to resolve outstanding Release PRs and update branch rules before switching reserved branches.
   Keep legacy configuration until both tools support the new syntax.
   Upgrade the Action before file-free releases and replace `.changenote/releases.json` readers with verified commit and package outputs.
3. Start with the root `changenote/action` for Release PRs, CLI installation and supported tool and cache preparation.
   Allow only manual runs and pushes on the selected trusted base branch, excluding forced pushes and branch deletions.
   For contributor PRs, use read-only `/check` instead, as described in `changenote skill check`.
   Use Linux, a clean checkout with `persist-credentials: false` and caller concurrency with `cancel-in-progress: false`.
   Give root and `/manage-pr` `contents: write` and `pull-requests: write`.
   Check that Actions can create PRs and the bot can push the reserved branch.
   If generated PRs must trigger CI, use an approved GitHub App token or PAT instead of `GITHUB_TOKEN`.
4. Keep new root workflows PR-only unless the user requests hooks or publication.
   Manual root calls only manage PRs, but PR generation can run an approved changelog script.
   Review the script and its dependencies separately from publication hooks.
   Built-in publication excludes registries and requires both tag pushes and changelog output for GitHub Releases.
   Without hooks, later pushes can complete earlier GitHub publication work.

### Review post-merge hooks

- Either hook limits root publication to a new first-parent release candidate in the triggering push.
  Require exactly one merged managed PR with the same repository, reserved head, selected base, body marker and matching merge SHA.
  Verify the complete release tree rather than trusting a PR title or commit message.
  Verification neither proves CI passed nor authorizes publication.
  Require safe retries and a recovery plan because a later push can replace a pending merge run.
- Check the order: publication hook, selected built-in tags and Releases, then final hook.
  Disable both built-ins if a hook owns tags or Releases.
  Never interpolate contributor data into Bash hooks because they run with job permissions, not in a sandbox.
  Supply required credentials explicitly because hooks do not automatically inherit the management token.
  Grant `id-token: write` only when publication requires OIDC.
- Build in the shared temporary worktree at the verified commit without changing `HEAD`.
  Select packages explicitly and require tests, artifact checks and a package dry run before upload.

### Split only when root cannot meet a requirement

- Identify the need for read-only inspection, separate permissions, external CI, intermediate approval or independent full publication retries.
  Use `/setup` for trusted same-job CLI reuse, never contributor builds or paths from another job.
  Add `/prepare` only for missing project tools and caches.
- Give `/prepare` and `/inspect` `contents: read` and `/publish` `contents: write`.
  Both `/inspect` and `/publish` require changelog output and cover tags and Releases together.
  Gate automatic GitHub publication on a successful inspection showing missing work, not a commit SHA alone.
  Test the inspected commit and guard `/publish` and the publication scope of `/prepare` with its full lowercase 40-character SHA.

Run available local workflow checks, including `actionlint`, and report pins, permissions, publication behavior and unverified hosted requirements.
