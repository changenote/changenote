# Release Lean 4 packages

Use the package's existing `lakefile.toml` or `lakefile.lean` as its release
version source. Set the version explicitly, even for Lake's default of `0.0.0`.
Changenote does not run Lean or Lake.

## Use a TOML Lake configuration

Set the top-level `version`:

```toml
name = "my_package"
version = "1.2.3" # package release
defaultTargets = ["MyPackage"]

[[lean_lib]]
name = "MyPackage"
```

From the repository root, run:

```sh
changenote init --name my-package \
  --version-file lakefile.toml
```

When you update the version, Changenote writes the new value in double quotes.
It keeps the rest of the file, including comments, line endings, and dependency versions.

## Use a Lean Lake configuration

In `lakefile.lean`, put a literal version in the `package` declaration:

```lean
import Lake
open Lake DSL

package "my-package" where
  version := v!"1.2.3"

@[default_target]
lean_lib MyPackage
```

From the repository root, run:

```sh
changenote init --name my-package \
  --version-file lakefile.lean
```

Use a single, unconditional `package` command at the start of a line.
Indent the fields after `where` or enclose them in braces. Set `version`
exactly once with a stable version such as `v!"1.2.3"`.

Changenote replaces only the version text inside the quotes. It does not
evaluate expressions or insert missing fields. If you compute the version
or use a conditional package declaration, use a separate
[version source](version-files.md) instead.

## Configure nested packages and outputs

For a nested package, pass the repository-relative file path to `init`,
for example `--version-file packages/my-package/lakefile.toml`.
In an existing monorepo configuration, set the repository-relative `path`
and package-relative `version_file` instead. Each package can use a different
Lake format. Both formats also work in
[`additional_version_files`](configuration.md#additional-version-files-and-tag-prefixes).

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

See the [local integration test](development.md#rust-checks) for verified Lean and Lake versions.
Verify Reservoir indexing, remote publication, and hosted GitHub Actions separately.

References:

- [Lake package configuration](https://github.com/leanprover/lean4/blob/v4.35.0/src/lake/README.md#package-configuration-options)
- [Lake dependency manifest format](https://github.com/leanprover/lean4/blob/v4.35.0/src/lake/Lake/Load/Manifest.lean)
