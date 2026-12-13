# Release Lean 4 packages

Use `lakefile.toml` or a separate plain-text `VERSION` file as the package
release version source.

## Use a TOML Lake configuration

Set the top-level `version` explicitly, even if you use Lake's default of `0.0.0`:

```toml
name = "my_package"
version = "1.2.3" # package release
defaultTargets = ["MyPackage"]

[[lean_lib]]
name = "MyPackage"
```

From the consumer repository root, adopt this file:

```sh
changenote init --name my-package --version-file lakefile.toml
```

For a nested package, use
`changenote init --name my-package --version-file packages/my-package/lakefile.toml`.
For an existing monorepo configuration, add the package with its
repository-relative `path` and package-relative `version_file` instead.
A `lakefile.toml` can also be an
[additional version output](configuration.md#additional-version-files-and-tag-prefixes).

## Use a Lean Lake configuration

For a package with a `lakefile.lean` but no explicit package version,
create a separate release version source:

```sh
changenote init --name my-package --version 1.2.3
```

If `VERSION` already exists, adopt it with
`changenote init --name my-package --version-file VERSION` instead.

Do not configure `lakefile.lean` as a version file or additional output.
If it contains an explicit package version, keep it consistent separately or
use a TOML configuration for automatic updates.

## Review package versions and tags

Add a note and review the plan:

```sh
changenote add fix-proof --package my-package --bump patch \
  --message "Fix the exported theorem."
changenote status
```

Commit the note with the change.
After release approval, follow the
[release procedure](releases.md) to apply versions and create local tags.

Lake's default `versionTags` selects tags that start with `v` followed by
a digit, as in `v1.2.4`. For a monorepo, choose explicit
[tag prefixes](configuration.md#additional-version-files-and-tag-prefixes)
and matching Lake `versionTags` when needed.

## Keep toolchains and dependencies separate

- `lean-toolchain` pins the Lean toolchain, not the package release version.
  Do not configure it as a version file.
- `lake-manifest.json` records dependency resolutions. Its top-level
  `version` is the manifest format version, not the package version.
  Do not configure it as a version file.
- Run the project's Lean tests separately with its selected toolchain.
- Use a compatible CLI version for both release generation and replay.

The local integration test was verified with Lean 4.35.0 and its bundled Lake.
Verify Reservoir indexing, remote publication, and hosted GitHub Actions separately.

References:

- [Lake package configuration](https://github.com/leanprover/lean4/blob/v4.35.0/src/lake/README.md#package-configuration-options)
- [Lake dependency manifest format](https://github.com/leanprover/lean4/blob/v4.35.0/src/lake/Lake/Load/Manifest.lean)
