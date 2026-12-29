## 0.20.0

### Minor Changes

- Sources: [b8f6e31952c4](https://github.com/changenote/changenote/commit/b8f6e31952c46e9e587441ea0d21036f9ffe112f)
  
  Use a literal package version such as `version := v!"1.2.3"` in `lakefile.lean` as the release version source or an additional output. Changenote does not run Lean or Lake. Updates to `lakefile.toml` now keep the original line endings.
  
  If you stored a plain-text version in a file named `lakefile.lean`, rename it to `VERSION` and update the path in your configuration.

## 0.19.0

### Minor Changes

- Sources: [50bf92ad097c](https://github.com/changenote/changenote/commit/50bf92ad097c0d713c52ff82ffc82594509ac0b3)
  
  Read the changenote agent skill by task with `changenote skill <topic>`.
  `changenote skill` now prints shared rules and a topic index instead of the full guide.
  To keep a standalone copy, change your export command to `changenote skill --full` and verify the output before replacing `SKILL.md`.

## 0.18.0

### Minor Changes

- Sources: [792c92faa588](https://github.com/changenote/changenote/commit/792c92faa588facec34b0470eec3837f48e4b2db)
  
  Configure note checks, release groups and changelog generators with structured settings. Existing configurations still work. Keep legacy settings until your CLI and GitHub Actions support the new format.

## 0.17.0

### Minor Changes

- Sources: [c8f5fa79ef71](https://github.com/changenote/changenote/commit/c8f5fa79ef715f523daa854f5ab1ec8fcd1931f2)
  
  Use `package.blood` as a version source or additional output. If you store a plain-text version in `package.blood` or `workspace.blood`, rename the file to `VERSION` and update the configuration.

### Patch Changes

- Sources: [1857d47fe15e](https://github.com/changenote/changenote/commit/1857d47fe15e0bc0edd2d7062ca5bfe86a556532)
  
  Keep CLI sources in a separate directory in the Cargo archive so nested modules are included and CLI files cannot replace core files with the same name.

## 0.16.0

### Minor Changes

- Sources: [00d9324d9fdb](https://github.com/changenote/changenote/commit/00d9324d9fdbb616001e9608df52ec8624342dea)
  
  Use `changelog.generator` to add GitHub PR and contributor links or to generate version text with a trusted script.
  Native output remains the default.
  The bundled skill now checks script permission and explains which changelog edits reviewers can make.

## 0.15.0

### Minor Changes

- Sources: [a8bb62642de3](https://github.com/changenote/changenote/commit/a8bb62642de3c39c0f07e563ea1ec8915d13b3d4)
  
  Remove `.changenote/releases.json` from new releases.
  Breaking change: file readers must use verified Action `release-commit` and `releases` outputs.
  Upgrade the Action before enabling this CLI.
  The first nonempty `version` run removes the legacy file; failed writes use the existing best-effort recovery.
  Local `tag` requires complete history and targets the release commit, not a later `HEAD`.
  Later note-only retractions and renames do not replace that release candidate.
  Keep compatible new tooling for file-free publication retries.

## 0.14.1

### Patch Changes

- Sources: [ebb0fbc2ab01](https://github.com/changenote/changenote/commit/ebb0fbc2ab01f7c96bf13547266ab37b9410e51b)
  
  Include the root license in Python source archives so PyPI accepts the upload.

## 0.14.0

### Minor Changes

- Sources: [5c31ad8d59b9](https://github.com/changenote/changenote/commit/5c31ad8d59b9d2e5c74329db634291aea9cce76d)
  
  Support native Android versions in `gradle.properties` using `appVersionName` and `appVersionCode`.
  Increment the build code once per release and preserve unrelated properties.

- Sources: [b9be2fc9f61f](https://github.com/changenote/changenote/commit/b9be2fc9f61f3820c85bb3e0e0cf4bdc7e92d26a)
  
  Support explicit package versions in Lean 4 `lakefile.toml` files, including
  initialization and additional version outputs.
  Keep toolchain pins and dependency resolutions unchanged.

- Sources: [9d06b5823244](https://github.com/changenote/changenote/commit/9d06b5823244e34e220b372d20883bd2107f2971)
  
  Add offline pnpm and Bun text lockfile synchronization for `package.json` releases and local tool diagnostics.
  Keep one Node.js lockfile per owning directory; mixed lockfiles now fail before release writes.
  Migrate binary `bun.lockb` files to `bun.lock` before versioning.
  Reject child pnpm lockfiles below a workspace root before writes. Use the workspace-root lockfile with shared locking and remove stale child lockfiles.

- Sources: [786fd81fd425](https://github.com/changenote/changenote/commit/786fd81fd42592aa5d2ebe545858a1fa5393e4a6)
  
  Support explicit `tool.poetry.version` in `pyproject.toml`, with
  `project.version` taking priority. Leave `poetry.lock` unchanged for
  version-only releases.

- Sources: [2e7a860f1e7a](https://github.com/changenote/changenote/commit/2e7a860f1e7a20c30b1fcea9659754cfafc96146), [8f9b22f79a6a](https://github.com/changenote/changenote/commit/8f9b22f79a6a1161be986fd995dbc65c3335df78)
  
  Move the Rust CLI into a four-member Cargo workspace while preserving Cargo and Python distribution builds.
  Keep the public `changenote` entry points thin, with private `changenote-core`, `changenote-cli`, and `changenote-skill` implementation crates.
  Cargo publication assembles a self-contained public crate; the private crates are not published separately.
  To install from a source checkout, use `cargo install --locked --path crates/changenote`; registry installation commands are unchanged.
  The source skill moves from `skills/changenote/SKILL.md` to `crates/changenote-skill/SKILL.md`.
  Update direct source-path references, or run `changenote skill` to retrieve the bundled Markdown without a source checkout.

### Patch Changes

- Sources: [132acee666d9](https://github.com/changenote/changenote/commit/132acee666d99e2413173c8bb70613fe6c80b9d7)
  
  Fix the bundled skill guidance to prefer `changenote/action` and its inputs for release workflows.
  Use standalone Actions only for requirements that root cannot satisfy, and add only the necessary entry points.
  Document PR-only defaults, explicit publication controls, and guarded independent CI and publication.
  Require durable routing or a recovery path before enabling scripts that can be skipped when a pending run is replaced.

## 0.13.1

### Patch Changes

- Sources: [ffa5f79dd2bb](https://github.com/changenote/changenote/commit/ffa5f79dd2bb45a10fbf233d6326f54c6575fec3)
  
  Improve bundled skill guidance for separate, concise changelog entries.

## 0.13.0

### Minor Changes

- Sources: [82d5a7fb1c94](https://github.com/changenote/changenote/commit/82d5a7fb1c944a9007476c691233d7876cc0a31d)
  
  Update the bundled skill for complete root operations and reusable release Actions.
  Use a trusted same-job CLI path to reuse setup.
  Check publication-needed separately from batch identity before automatic GitHub publication.

- Sources: [82d5a7fb1c94](https://github.com/changenote/changenote/commit/82d5a7fb1c944a9007476c691233d7876cc0a31d)
  
  Add optional `changelog.source_repository` to include reproducible commit links for each changenote.
  Sources include creation and later edits on first-parent history, with actual renames followed.
  Enable source links for this repository's own release notes.
  Use complete Git history and commit notes before versioning; unprovable sources stop version writes.
  Upgrade the CLI in all release stages before enabling this setting.

### Patch Changes

- Sources: [82d5a7fb1c94](https://github.com/changenote/changenote/commit/82d5a7fb1c944a9007476c691233d7876cc0a31d)
  
  Update the bundled skill to use separate notes for independent changes and preserve verified implementation PR links.
  State required migration steps and known limits only when supported by current evidence.
  Correct Action installation guidance to use PyPI wheels with uv and require a `v` prefix for exact CLI versions.

## 0.12.1

### Patch Changes

- Fix macOS ARM64 wheel publication by using the supported macos-15 runner.

## 0.12.0

### Minor Changes

- Add the `skill` command to print the bundled changenote agent skill without project configuration or file changes.

- Remove the Dockerfile and the container image publication workflow. New container images are no longer published to Docker Hub or GitHub Container Registry. Use `cargo install changenote --locked` or `uvx changenote` instead.

- Add the completion command to generate Bash, Zsh, and Fish shell completion scripts without project configuration.

- Move the root, check, preview, publish, and release GitHub Actions from `changenote/changenote` to `changenote/action`.
  The CLI repository no longer provides Action entry points.
  Update workflow references to the same Action paths under `changenote/action`, with a reviewed full commit SHA from that repository.
  New configuration files use the schema URL under `changenote/changenote` after the repository transfer.

- Use one `changenote` skill for local CLI release work and GitHub Actions workflows.
  Update installed skills and exact-name references from `changenote-manage-releases`, `changenote-cli`, or `changenote-action` to `changenote`.
  The old skill paths are no longer provided.

## 0.11.0

### Minor Changes

- Run optional publication and release scripts after a verified managed version PR merge. Configure them with `publish-script` and `release-script`. Run publish before release, with both scripts disabled by default.
  
  Replace `publish-command` with `publish-script` and `release-command` with `release-script` in workflows. The old input names are not supported. Bash script text, execution order, and empty defaults are unchanged.
  
  The root Action now accepts only base-branch push and workflow_dispatch events. Move contributor PR note checks to the /check Action. Keep the installed compatible CLI and lockfile tools; the root Action sets up uv for merge routing. Existing /release, /publish, /preview, and /check contracts remain supported.
  
  Commands run at the verified commit with batch metadata and caller-provided credentials. Manual dispatch manages the PR only. Re-running an eligible workflow repeats commands; scripts must handle partial publication safely.

### Patch Changes

- Accept fully published historical note-bearing batches after complete release-tree and remote-state validation.
  Keep historical batches read-only and reject missing or conflicting publication.

## 0.10.0

### Minor Changes

- Support .xcconfig version files for macOS and iOS apps with byte-preserving MARKETING_VERSION updates and unchanged build numbers.
  
  Breaking change: files with an `.xcconfig` extension now use Xcode settings instead of the plain-text SemVer format.
  For an existing plain-text `.xcconfig` source, rename it to `VERSION` and update its configured path, or use `MARKETING_VERSION = <version>`.
  Complete unpublished releases that use the old format with their matching CLI and Action pins before upgrading.

## 0.9.2

### Patch Changes

- Update the release skill to omit notes when no release is needed and report the reason instead of creating empty notes.

## 0.9.1

### Patch Changes

- Publish the Rust crate to crates.io from the verified release commit through Trusted Publishing, with safe retries for existing versions.

## 0.9.0

### Minor Changes

- Add a config-driven release Action with trusted CLI installation and automatic package-cache preparation. Support read-only release selection, guarded publication after external CI, and complete package version and tag outputs.

### Patch Changes

- Fix Release PR updates after note renames and preserve non-UTF-8 note filenames during publication preview and retries.

## 0.8.0

### Minor Changes

- Select package-relative files that require PR notes with changed_file_patterns, without filtering pending releases.

- Configure a default local comparison ref with base_branch while retaining explicit --since overrides.

- Select fixed version group members with validated name patterns while preserving historical release membership.

- Plan linked version groups from a shared baseline while releasing only active members and preserving direct note ownership.

- Control changelog output and render notes with bounded data-only templates; reject GitHub publication of changelog-disabled batches before remote writes.

- Pause selected package releases with ignore, retain their notes, and recover all known notes safely on write failures.

## 0.7.1

### Patch Changes

- Fix release publication when newer notes remain pending and prevent ordinary pushes from replacing queued publication runs.

## 0.7.0

### Minor Changes

- Add package-level note coverage and a read-only PR report Action.
  
  - Initialize configuration from an existing version file without changing it.
  - Read note messages from a file or stdin.
  - Synchronize additional version files under one release identity and support literal package tag prefixes.
  - Add local doctor diagnostics without package-manager execution or network access.
  - Restore known release files and consumed notes after ordinary write failures.
  
  Upgrade CLI and Action pins together before using the new configuration fields or check Action. Release writes now reject symlink output files and parent directories. Replace these links with regular in-repository files and directories before versioning. Recovery is best-effort and does not cover process termination or concurrent writes.

## 0.6.0

### Minor Changes

- Add optional changenote types and configurable changelog sections.
  Use `add --type` and configure `changelog.sections` to group notes by type independently of SemVer bumps.
  Upgrade the CLI and Actions together before using typed notes or section configuration.

## 0.5.1

### Patch Changes

- Fix release skill guidance by placing PR links in changenotes and removing instructions for unused release notes files.

## 0.5.0

### Minor Changes

- Use each package's exact CHANGELOG.md version entry as its GitHub Release body, preserving change groups and multiline Markdown. Add the read-only release-notes command. Breaking change: saved releases.json batches now contain only release metadata, without notes. Upgrade the CLI and Actions together. Complete old unpublished batches with matching old tooling before upgrade, or inspect and handle them manually; do not convert them by editing committed batch data. Publication validates every body before writes and retries preserve existing GitHub Release text. Nested SemVer headings remain inside their note list items, while indented history entries stay separate. Temporary body filenames use batch indexes so long package names remain supported, and publication passes hyphen-leading package names as option values.

## 0.4.1

### Patch Changes

- Only publish automatically after a managed Release PR merge; keep ordinary pushes limited to PR management and require an explicit operation for publication retries. Validate the selected batch again before remote writes.

## 0.4.0

### Minor Changes

- Synchronize existing Cargo.lock, uv.lock, and package-lock.json files after manifest version updates, including shared workspace locks. Install Cargo, uv, or npm and populate its cache before running version for projects with matching lockfiles. Commands run offline, npm lifecycle scripts are disabled, and manager failures restore manifest and lockfile contents without consuming notes. Upgrade the CLI and release Actions together to stage and verify lockfile outputs.

- Generate collision-safe note names when add omits the positional name.

- Support disjoint fixed version groups with shared versions and direct-note provenance.

- Add opt-in direct note paths to release plans without changing default or saved JSON.

- Add a read-only GitHub publication preview with complete batch validation and conflict reports.

### Patch Changes

- Use Cargo.toml as the repository release version source.

- Use the PYPI_TOKEN GitHub Actions secret for PyPI publication instead of Trusted Publishing. Configure a PyPI API token scoped to changenote as PYPI_TOKEN in the pypi environment or repository before publishing.

- Read the configured Cargo.toml version source when preparing Python releases and checking installed wheels, without requiring a root VERSION file. Keep build-only synchronization for older releases configured with VERSION.

## 0.3.0

### Minor Changes

- Group changelog notes by their own bump and preserve existing titles, introductions, and prior entries. Publication verifies exact current or legacy release trees for older batches.

- Create one note with independent package bumps using repeatable --major, --minor, and --patch options while retaining the shared-bump CLI and Rust add API.

- Add read-only PR note checks against a Git merge base with JSON reports and explicit release exemptions. Validate committed changes in a clean repository; this is a PR-level check, not per-package coverage.

### Patch Changes

- Replace only the top-level package.json version token, preserving all other bytes. Reject duplicate top-level version keys before writes.

## 0.2.0

- Support optional $schema metadata in configuration and provide a repository JSON Schema for editor validation and completion.
  
  Breaking Rust API change: Config now has a public schema: Option<String> field. Add schema: None to existing struct literals. Include schema in exhaustive destructuring, or use .. to ignore it. Existing configuration files remain supported.

- Support pyproject.toml, Cargo.toml, and package.json as configured version files while retaining plain-text VERSION support.

- Preserve exact numbers and objects in unrelated package.json fields when updating the version, including objects with serde_json private keys.

## 0.1.2

- Fix Linux Python release builds by creating the distribution directory with runner ownership before the manylinux container writes artifacts.

## 0.1.1

- Publish the Rust CLI to PyPI as tested Linux, macOS, and Windows wheels and a source distribution through the Release workflow using Trusted Publishing.

## 0.1.0

- Fix release Actions rejecting installation tokens when repository permission metadata is absent or reports push access as false. Let Git pushes and GitHub API writes check actual token access.

- Package the Rust CLI for the existing changenote PyPI project using a root Python package manifest and the wrapper module in python/changenote. Platform wheels include the compiled executable for use with uvx changenote, and python -m changenote runs the installed binary. The Python distribution version is read directly from the Rust CLI's Cargo.toml so the wheel metadata and CLI version match.

- Format Release PR descriptions with Changesets-style package version headings and per-note Major, Minor, and Patch Changes lists. Add status --include-note-bumps for PR generation without changing default release plans or saved batches.

- Add reusable GitHub Actions for Release PRs and retry-safe tag and GitHub Release publication, with one Release workflow for automatic runs and manual retries. Reject symlinked release outputs, including the saved release batch.

- Initial release of the Rust CLI with language-independent version files, Markdown changenotes, changelogs, and single-package or monorepo release tags.

- Require Python 3.12 or later for the Python distribution; drop Python 3.10 and 3.11 support.

- Use a single root Cargo package for the Rust CLI. Update installation, Python binary packaging, CI, Docker, and release paths without changing support for monorepo release plans.

