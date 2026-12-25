# Release Blood packages

Use `package.blood` as the release version source. The changenote CLI does not
require Blood or Clang.

## Initialize one package

Start with an existing `package.blood` in the repository root. This example
has no dependencies:

```text
Package {
    name: "my_app"
    version: "0.1.0"
}
```

For a new configuration, use `my-app` as the changenote package name and
preview a minor release:

```sh
changenote init --name my-app \
  --version-file package.blood
changenote add export-data \
  --package my-app --bump minor \
  --message "Add a data export command."
changenote status
```

`init` creates `.changenote/config.json` without editing the manifest or creating
`VERSION`. The plan takes `my-app` from `0.1.0` to `0.2.0`. The default tag is
`v0.2.0`. When you [apply the release](releases.md), only the version string
content changes in `package.blood`.

## Configure a workspace

Instead of running `init` for each member, list the packages in
`.changenote/config.json`. If the file exists, add entries to `packages`.
Changenote does not discover members from `workspace.blood`.

```json
{
  "packages": {
    "blood_template": {
      "path": ".",
      "version_file": "package.blood"
    },
    "cli": {
      "path": "apps/cli",
      "version_file": "package.blood"
    },
    "helper": {
      "path": "pkg/helper",
      "version_file": "package.blood"
    }
  }
}
```

If all three packages start at `0.1.0`, a patch note for `helper` alone brings
it to `0.1.1`. Its changelog is `pkg/helper/CHANGELOG.md` and its default tag
is `changenote/helper@v0.1.1`. Even if `cli` depends on `helper`, its version
stays at `0.1.0`.

- Use a [fixed group](version-groups.md#fixed-version-groups) to release `cli` and `helper` together.
  Use a [linked group](version-groups.md#linked-version-groups) to share a baseline without releasing both.
- To use tags such as `cli/v1.2.1`, set `"tag_prefix": "cli/v"` in the `cli` entry.
- To update an existing `VERSION` alongside `package.blood`, add `"additional_version_files": ["VERSION"]` to that package.
  You can also use `package.blood` as an [additional output](configuration.md#additional-version-files-and-tag-prefixes).
  All files for the package must start at the same version.

## Fix version errors

- Set exactly one top-level `version` in `Package`, for example `version: "0.1.0"`.
  Blood's default `0.1.0` and nested dependency versions do not supply this field.
- Use a string literal that decodes to stable SemVer. Raw strings, triple-quoted
  block strings, and escapes are supported. Replace interpolation or computed
  values with a literal. Remove any `v` prefix, prerelease suffix, or build metadata.
- Changenote rejects `workspace.blood` as a source or output. Use the member's `package.blood` instead.
  If you used either filename for a plain-text version, rename that file to
  `VERSION` and update the configuration.

Changenote does not update dependency declarations, `toolchain`,
`workspace.blood`, or `package.lock`. Install and manage the Blood toolchain
separately to run your project's tests.
