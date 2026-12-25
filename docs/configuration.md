# Configuration

Configure packages in `.changenote/config.json`.
Existing configurations still work. Before changing field names, see [Migrate to structured settings](#migrate-to-structured-settings).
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
      "additional_version_files": ["package.json", "VERSION"],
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

With [older tooling](#migrate-to-structured-settings), use `version_outputs` instead of `additional_version_files`.
Do not set both names for the same package.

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

Before using `release.paused_packages`, review the [group and dependency constraints](version-groups.md#pause-package-releases).

## Migrate to structured settings

Migration is optional. The CLI accepts both formats with the same behavior.
Keep the legacy forms until all tools that read the configuration support the new settings.
For example, `changenote/action` at `01644bd` reads `version_outputs`, `linked`, `changelog.source_repository`, and the legacy `changelog.generator` values directly.
Upgrading the CLI alone is not enough.

1. Upgrade local and CI tools first. Verify the pinned Action and CLI together, including release replay.
2. Run `changenote status` to record the current plan. Then edit `.changenote/config.json`. No format version is required.
    - Migrate independent settings one at a time. For example, `check.base_ref` can coexist with `changed_file_patterns`.
    - Use only one form per setting. The CLI rejects duplicates even if the values match or the arrays are empty.
    - Move all `fixed` and `linked` groups together. Remove both legacy keys when you add `release.version_groups`.
3. Run `changenote status` again and compare the plans.
    - If you change check settings, also compare [note coverage](checks.md#cli-check) against the same base ref.

| Legacy setting | Structured setting |
| --- | --- |
| `base_branch` | `check.base_ref` |
| `changed_file_patterns` | [`check.file_patterns`](checks.md#file-patterns-for-note-checks): move exclusions to `exclude` and remove exactly one leading `!`. Put the other patterns in `include`. |
| `ignore` | `release.paused_packages` |
| `fixed` and `linked` | [`release.version_groups`](version-groups.md): one object per group, with the old key as `mode` and the group's array as `packages`. |
| `packages.*.version_outputs` | `packages.*.additional_version_files` |
| `changelog.source_repository` | `changelog.source_repository_url` |
| `changelog.generator` string or array | [Generator object](changelogs.md#choose-a-generator): use the string as `type`, or set `type` to `"script"` and use the array as `command`. |

To roll back, restore the legacy configuration **before** downgrading the CLI or Action.
For a committed release, keep compatible tools to replay its historical configuration. Do not rewrite release history.
