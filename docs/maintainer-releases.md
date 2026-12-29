# Maintainer releases

These instructions apply only to releases of changenote itself.
For release automation in a consumer repository, use the [GitHub Actions guide](https://github.com/changenote/action/blob/main/docs/github-actions.md).
Run release actions only after separate approval; this guide does not authorize publication.
For local tests and package assembly, see [Development](development.md).

## Release artifacts

Keep the package path at `.` for a root changelog and repository-wide note coverage.
Use the same release version for the Rust CLI and Python distribution.
For manual publication, update the Cargo version and lockfile first.

## Repository release workflow

Pin external Actions to reviewed full commit SHAs. Select the CLI version separately.
Do not use an unpinned branch or reuse the old repository SHA with the new Action path.
See the [migration procedure](https://github.com/changenote/action/blob/main/docs/migration.md).

Store a fine-grained personal access token in the `PAT_TOKEN` repository secret.
Grant it **Read and write** access to **Contents** and **Pull requests** for this repository only.
Pass it only to `changenote/action/manage-pr` as `github-token` so CI can start without manual approval when the Action opens or updates a Release PR.

### Routing and verification

Keep PR updates and publication in separate concurrency groups so an ordinary push cannot replace a pending publication.
If a newer release supersedes the selected commit, review it before an explicit retry.
See the [routing rules](https://github.com/changenote/changenote/blob/main/scripts/route-release.py) and the [Release workflow](https://github.com/changenote/changenote/blob/main/.github/workflows/release.yml) for the managed PR and release commit checks.
Keep required publication steps in this workflow: tags pushed with `GITHUB_TOKEN` do not trigger other push workflows.

### Retry a partial publication

Run **Release** manually on `main` with `operation=retry-publication` to retry a partial failure.
Do not merge another Release PR until the current batch is fully published: discovery covers only the latest batch.
History rewrites or manual batch edits require manual inspection.
Never move tags automatically.

Retry builds can differ from files already on PyPI: `uv publish --check-url` skips matching files but rejects different contents for the same filename.
Inspect registry state and resolve conflicts separately; never replace published files automatically.

### Registry publication

Keep registry publication in this repository, not in the shared Action.
Configure Trusted Publishing for [crates.io](#cratesio) and [PyPI](#pypi) before enabling uploads.
See the [Python distribution guide](https://github.com/changenote/changenote/blob/main/python/README.md) for wheel targets and PyPI settings.

## File-free release rollout

For the compatibility change, see [Action PR #17](https://github.com/changenote/action/pull/17).
The implementation PR does not authorize a release workflow dispatch, version tag, registry upload, or external consumer pin update.

1. The Action maintainer must confirm the compatible Action's complete CI results with the published CLI.
2. The CLI maintainer must confirm the pinned Action's complete tests against the wheel built from this CLI revision.
3. The repository release owner must review the exact Action SHA and the `/manage-pr`, `/inspect`, `/publish`, and trusted `cli-path` wiring before activation.
4. Consumer maintainers, including `changenote/example`, must migrate batch-file readers to verified metadata and update their reviewed pins separately.

After a file-free release is committed, keep compatible new tooling to inspect and retry the exact release SHA.
Do not downgrade the Action alone, invent a batch file, rewrite release commits, move tags, or replace published Release text.
Do not merge another release until partial publication of the selected release is resolved.

The repository administrator and registry owner must separately authorize hosted verification in a disposable repository with the required token, branch rules, environments, and registry setup.
Verify one managed merge and a retry with no duplicate publication.
Local tests do not verify credentials, OIDC, native macOS/Windows builds, real registry access, or remote race recovery.
Do not activate production publication based only on mocks.

## Source-link rollout

Local checks do not verify hosted event delivery, permissions, branch rules, registry access, or end-to-end publication.
They do not measure agent task success for the updated skill.

1. The CLI release maintainer must publish compatible artifacts, including PyPI wheels, after a separate release authorization.
    - The expected result is an installable CLI that accepts `changelog.source_repository`.
    - Do not enable the setting in production before those artifacts exist.
2.
The repository maintainer must select the same exact compatible CLI version for generation, preview, and publication before an authorized rollout.
    - If Action implementation changes are needed, review its published commit SHA separately.
    - Test hosted event delivery, permissions, branch rules, and publication in an authorized disposable repository before production use.
    - Local validation does not authorize a production configuration change, workflow dispatch, or publication.

Before downgrading to tools that support only `changelog.source_repository`, [restore the legacy field](configuration.md#migrate-to-structured-settings).
If the target CLI predates source links, remove the source repository setting before downgrading.
For a committed batch, retain compatible tooling and its historical configuration until publication completes.
Do not remove links from its generated tree, bypass replay, edit saved batches, move tags, or rewrite published Releases.

## Registry setup

### crates.io

The `changenote` crate is already published. Configure Trusted Publishing before enabling automated uploads:

1. Create the GitHub environment `crates-io`. Restrict deployments to `main`; add required reviewers if approval is needed.
2.
Configure the `changenote` crate's [Trusted Publisher](https://crates.io/docs/trusted-publishing) for the GitHub repository `changenote/changenote`.
    - Set the workflow filename to `release.yml`.
    - Set the environment to `crates-io`.

Trusted Publishing requires an existing crate; it cannot perform a crate's first upload.
For a new crate, an owner must first publish an approved initial version with an API token, then configure Trusted Publishing.
Use [Cargo archive assembly](development.md#cargo-archive-assembly) for this workspace; do not publish the virtual workspace directly.
No initial upload is needed to configure the existing `changenote` crate.

### PyPI

The existing [changenote PyPI project](https://pypi.org/project/changenote/) is the publication target.
Before enabling uploads, the PyPI project owner must configure a GitHub Trusted Publisher for owner `changenote`, repository `changenote`, workflow filename `release.yml`, and environment `pypi`.
Uploads fail if this trust is absent or does not match.
After a successful publication, users on supported platforms can run `uvx changenote status`.
See the [Python distribution guide](https://github.com/changenote/changenote/blob/main/python/README.md).
