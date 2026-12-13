# Lockfile synchronization

Before running `changenote version`, install the package manager for each
lockfile that needs a refresh and prepare its offline cache.
Manage internal dependency requirements separately.

## Supported tools

Check both primary and additional manifests when you prepare the release environment.
See [Cargo](#cargo), [uv](#uv), [npm](#npm), [pnpm](#pnpm), or [Bun](#bun) below.

## Select a lockfile

Look for the nearest matching lockfile, starting in the manifest directory
and working up to the repository root. Check that the owning manifest is beside it.
For Node.js, check the lockfile even if you set `packageManager`.

In a pnpm workspace, use shared locking and keep `pnpm-lock.yaml` beside
`pnpm-workspace.yaml` at the workspace root. Remove stale child lockfiles:
pnpm can write to the workspace root instead of the selected child lockfile.
Check for an enclosing workspace even outside the repository.
An independent nested workspace can use its own root lockfile.

## Poetry and Lake

Poetry's own package version is not part of its lockfile content hash.
If another Poetry package locks the changed package as a path dependency, update
that lockfile with Poetry separately.

Lake package-version changes do not require dependency resolution.
The `version` field in `lake-manifest.json` identifies its file format, not the
package release.

## Node.js limits

Keep only one Node.js lockfile in each owning directory.
Do not combine a supported lockfile with `yarn.lock` or `npm-shrinkwrap.json`.
Migrate `bun.lockb` to text `bun.lock` with Bun before using changenote,
then remove the binary lockfile.

## Refresh commands

Use the [package manager commands](https://github.com/changenote/changenote/blob/main/crates/changenote-core/src/lockfile.rs) as a reference, not a sequence to run manually.

### Cargo

Prepare Cargo for `Cargo.lock`.

### uv

Prepare uv for `uv.lock`, even if you use a Poetry version field.

### npm

Prepare npm for `package-lock.json`.

### pnpm

Prepare pnpm for `pnpm-lock.yaml`. Check the [workspace layout](#select-a-lockfile) first.

### Bun

For `bun.lock`, use a Bun version that supports `install --offline`.

## Offline execution and recovery

pnpm 12.21.0 and Bun 1.4.4 were verified locally.
Existing dependency resolutions are retained where the package manager permits.
pnpm does not record package versions, and Bun does not record the root package version, so a version-only refresh can leave a lockfile unchanged.

If a tool is missing or fails, follow [Release-write recovery](releases.md#release-write-recovery).
Review all outputs before committing.
Use compatible package-manager versions and cached dependencies for release replay.
Before using pnpm or Bun in release automation, verify that the selected Action revision prepares the tools and caches and stages these lockfiles.
