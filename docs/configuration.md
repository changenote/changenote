# Configuration

Configure packages in `.changenote/config.json`.
Start with the package paths below, then select the guide for your setup:

| Configure | Guide |
| --- | --- |
| Version fields and file formats | [Version sources](version-files.md) |
| Fixed or linked releases and paused packages | [Version groups](version-groups.md) |
| Existing lockfiles and offline tools | [Lockfile synchronization](lockfiles.md) |
| Changelog generators, sections, source links, and templates | [Changelog configuration](changelogs.md) |
| PR comparison refs and file filters | [PR note checks](checks.md) |

## Initialize from an existing version file

Choose one example for a new configuration; do not run both in the same project.

### Cargo package

```sh
changenote init \
  --name pkg-a \
  --version-file Cargo.toml
```

### Node.js package

```sh
changenote init \
  --name sdk \
  --version-file packages/sdk/package.json
```

Pass the source path relative to `--root`. Choose the directory carefully:
in the Node.js example, the package changelog goes in `packages/sdk`.
Use regular files for the source and any existing changelog.
Avoid symlinks in the source path.

To start with a new `VERSION` file instead, use `--version` in place of `--version-file`.

## Package configuration

Create `.changenote/config.json` with explicit packages.
Set `path` relative to the repository root and the version paths relative to that directory:

```json
{
  "$schema": "https://raw.githubusercontent.com/changenote/changenote/main/schema.json",
  "packages": {
    "pkg-a": { "path": "packages/pkg-a", "version_file": "VERSION" },
    "pkg-b": { "path": "packages/pkg-b", "version_file": "VERSION" }
  }
}
```

The optional `$schema` field enables editor validation and completion with the repository's [JSON Schema](https://raw.githubusercontent.com/changenote/changenote/main/schema.json).
Replace `main` with a commit SHA to pin the schema, or use a local schema path.
Run `changenote status` to check the actual files and versions.

If you edit the configuration with Rust, do not serialize the result of `load_config()` back to disk.
You can lose settings such as version groups and tag prefixes.

Create a version file in each package directory. For example, put this in `packages/pkg-a/VERSION`:

```text
0.1.0
```

You can mix manifests and plain-text files in the same repository:

```json
{
  "packages": {
    "pkg-python": { "path": "packages/pkg-python", "version_file": "pyproject.toml" },
    "pkg-rust": { "path": "packages/pkg-rust", "version_file": "Cargo.toml" },
    "pkg-node": { "path": "packages/pkg-node", "version_file": "package.json" },
    "pkg-go": { "path": "packages/pkg-go", "version_file": "VERSION" }
  }
}
```

For a [Blood workspace](blood.md#configure-a-workspace), list each package with its own `package.blood`.
Do not use `workspace.blood` as a version source or output.

For root and nested Go modules, see the [Go release guide](go.md), including v2+ module paths and tag prefixes.

## Additional version files and tag prefixes

Use one package when several files must carry the same release version.
For example, this SDK uses a Cargo manifest, a Node.js manifest, and a plain-text file:

```json
{
  "packages": {
    "sdk": {
      "path": "packages/sdk",
      "version_file": "Cargo.toml",
      "version_outputs": ["package.json", "VERSION"],
      "tag_prefix": "sdk/v"
    }
  }
}
```

Start with the same [stable version](version-files.md#supported-formats) in all three files.
Do not list a dynamic Python version that already comes from the primary source.

Set `tag_prefix` before versioning. For example, use `sdk/v` for Go submodule tags
such as `sdk/v1.2.3`, or an empty string for a bare `1.2.3` tag.
Choose names that satisfy Git ref rules. Git cannot store both `v1.2.3` and `v1.2.3/child`.
Do not edit committed release outputs or move existing tags.

Upgrade CLI and Action pins together before using these fields.

## Default tag names

Check your tag convention before you add a second package.
For example, the default tag for `pkg-a` at `0.1.1` changes from `v0.1.1` to
`changenote/pkg-a@v0.1.1` even if only `pkg-a` changes.
Set an explicit [tag prefix](#additional-version-files-and-tag-prefixes) to keep the original convention.

## Automatic lockfile synchronization

Install the selected package manager and prepare its offline cache before a release.
See [Lockfile synchronization](lockfiles.md) for tool selection, workspace setup, and recovery.

## Fixed version groups

To release packages together, see [fixed groups and package patterns](version-groups.md#fixed-version-groups).

## Linked version groups

To share a version baseline without releasing every member, see [linked groups](version-groups.md#linked-version-groups).

## Pause package releases

Before using `ignore`, review the [group and dependency constraints](version-groups.md#pause-package-releases).
