# Version sources

Choose one primary source for each package. If a second file must carry the
same release version, configure it as an [additional version file](configuration.md#additional-version-files-and-tag-prefixes).
See [Package configuration](configuration.md) for paths and initialization.

## Supported formats

Use an explicit stable SemVer version such as `1.2.3`.
If your manifest inherits or computes the version, use a plain-text
`VERSION` file instead.

## Manifest fields

| Project | Where to put the release version |
| --- | --- |
| Python | In `pyproject.toml`, set `project.version`, or use `tool.poetry.version` if `project.version` is absent. |
| Rust | Set `package.version` in the package's `Cargo.toml`. |
| Node.js | Set the top-level `version` in `package.json`. |
| [Blood](blood.md) | Set the top-level `Package.version` in `package.blood` to an explicit string literal. |
| [Lean 4](lean.md) | Set the top-level `version` in `lakefile.toml` or `version := v!"1.2.3"` in the `package` declaration of `lakefile.lean`. |

## File preservation

To adopt an existing source without editing it, use [`init --version-file`](configuration.md#initialize-from-an-existing-version-file).
Manage dependency requirements separately.

## Xcode configuration files

Put `MARKETING_VERSION` in a dedicated [Xcode configuration file](swift.md).
Upgrade CLI and Action pins together before using this format.

## Android properties

Connect `appVersionName` and `appVersionCode` in `gradle.properties` to your [Gradle build](android.md).

## Related guides

- [Lockfile synchronization](lockfiles.md): supported package managers and offline requirements.
- [Go modules](go.md): plain-text versions and module tag conventions.
- [Lean 4 packages](lean.md): Lake version fields and toolchain limits.
