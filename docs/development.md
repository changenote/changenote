# Development and repository releases

These instructions cover local development and verification of changenote itself.
For approved publication and recovery, see [Maintainer releases](maintainer-releases.md).
For release automation in another repository, use the [GitHub Actions guide](https://github.com/changenote/action/blob/main/docs/github-actions.md).
Action implementation, consumer examples, and integration tests are maintained in [changenote/action](https://github.com/changenote/action).

## Repository layout

See the [workspace manifest](https://github.com/changenote/changenote/blob/main/Cargo.toml) for the Rust packages and [pyproject.toml](https://github.com/changenote/changenote/blob/main/pyproject.toml) for the Python build.

## Documentation site

Add each site page to `nav` in `zensical.toml`.
Keep task instructions separate from configuration reference material.
When moving a section, retain a useful summary and link at its existing heading so published section links still resolve.
Keep canonical packaged resources and their copies in sync as described under [Package resources](#package-resources).

Install the documentation tools and build the site from the repository root:

```sh
uv sync --locked --only-dev
uv run --locked --no-sync zensical build --clean
```

To preview the site, run `uv run --locked --no-sync zensical serve`.
Stop the preview before a clean build; both commands use the same cache.

Set the repository's GitHub Pages source to GitHub Actions before deployment.
The **Documentation** workflow uploads the site in **Build documentation**.
If **Deploy documentation** fails on the latest commit:

- Select **Re-run failed jobs** to reuse the uploaded site.
- If the artifact has expired, select **Re-run all jobs** to rebuild the site with a new artifact name.

## Rust checks

Run checks from the repository root:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
cargo run --locked -p changenote -- status
```

Check that the JSON Schema and CLI accept the same configuration examples and reject conflicting settings:

```sh
uv run --no-project --with jsonschema==4.26.0 python -m unittest discover -s tests/schema -v
```

For package-manager changes, install pnpm and Bun and run `cargo test --locked -p changenote-core --test lockfiles -- --show-output`.
Check the output for `Skipping real pnpm test` and `Skipping real bun test`. Neither message can be present for a complete check.
pnpm 12.21.0 and Bun 1.4.4 were verified. Bun must support `install --offline`.

Run the Poetry check in an isolated environment without changing this project's dependencies:

```sh
uv run --no-project --with poetry==2.5.1 \
  cargo test --locked -p changenote-core --test lockfiles real_poetry \
  -- --show-output
```

Poetry 2.5.1 was verified. Check that the output does not contain
`Skipping real poetry test`.

With Lean and Lake installed, run:

```sh
cargo test --locked -p changenote-core \
  --test manifest_versions real_lake \
  -- --show-output
```

The test loads both `lakefile.toml` and `lakefile.lean` after a version update.
Lean 4.35.0, 4.37.1, and 4.38.0-rc2 were verified with their bundled Lake versions.
Check that the output does not contain `Skipping real Lake test`.

With Blood 0.0.22 in `PATH`, run:

```sh
cargo test --locked -p changenote-core \
  --test manifest_versions real_blood \
  -- --show-output
```

The test sets `BLOOD_OFFLINE=1` and `BLOOD_TOOLCHAIN_AUTO=0` for Blood.
It checks the updated version with `blood --json pkg info NAME` and runs `blood check`.
If you see `Skipping real Blood test: ...`, the integration check did not run.
The changenote CLI does not require Blood or Clang.

With a JDK that supports Java 11 source-file mode in `PATH`, run:

```sh
cargo test --locked -p changenote-core --test gradle_properties real_java -- --show-output
```

Temurin JDK 25.0.5+8 was verified. This check must not print
`Skipping real Java properties test`.

To install from this checkout, run `cargo install --locked --path crates/changenote`.
Registry installation remains `cargo install changenote --locked`.

### Package resources

Keep the shared rules and task index in `crates/changenote-skill/SKILL.md`.
Edit each task in `crates/changenote-skill/references/<topic>.md`.
Describe decisions, checks and stop conditions there, not a second list of CLI options or Action inputs.
Register each topic once in `crates/changenote-skill/src/lib.rs`.
The CLI uses that list for argument validation, help, completion and the order of the [full export](agents.md#keep-a-saved-skill-current).
Do not maintain a separate full copy.
Check the assembled outputs with `cargo test --locked -p changenote --test cli cli::skill::`.

Root `README.md`, `LICENSE`, `schema.json`, `docs/notes.md`, and `docs/swift.md` remain canonical for the other package resources.
After changing one of those files, copy the current resources into the crate:

```sh
cp README.md LICENSE schema.json crates/changenote/
cp docs/notes.md docs/swift.md crates/changenote/docs/
```

Include the updated copies in the same commit.
Use absolute repository URLs for links to guides that do not ship in the crate.
Keep the final blank-line separator in changelog fixtures.

### Cargo archive assembly

Cargo cannot publish dependencies on unpublished private crates.
Use the assembly helper instead of direct `cargo package` or `cargo publish` commands for the current workspace:

```sh
uv run --no-project python scripts/package_crate.py package --locked -p changenote
```

The helper copies the CLI source tree to `src/changenote_cli/` in the archive.
This keeps nested modules and prevents CLI files from replacing core files with the same name.
Do not add `crates/changenote-cli/src/mod.rs`.
The helper renames the CLI's `lib.rs` to `mod.rs` in the archive.

To run only the executable suite, use `cargo test --locked -p changenote --test cli`.
The public crate hosts the suite so Cargo supplies the release executable and package version.

## Workflow and publication checks

Install actionlint, zizmor, and uv, then run from the CLI repository root:

```sh
actionlint
zizmor --offline .github/
uv run --no-project --with pyyaml python -m unittest discover -s tests/workflows -v
uv run --no-project python -m unittest discover -s tests/publication -v
uv run --no-project python -m unittest discover -s tests/python_release -v
```

For the shared Actions' shell checks and Git/mock GitHub integration tests, use the [Action development guide](https://github.com/changenote/action/blob/main/docs/development.md).

## Python distribution

For the Python distribution, run from the repository root:

```sh
uv sync --locked
uv run --locked changenote status
uv run --locked python -m changenote --help
uv run --locked python -m unittest discover -s python/tests
uv build --out-dir dist/python-binary
uvx --isolated --no-index --find-links dist/python-binary changenote --help
```

Compatible wheels require no Rust toolchain at runtime; source builds require Rust and Cargo.
See [Release artifacts](maintainer-releases.md#release-artifacts) for versioning guidance.

## Repository release workflow

See [Repository release workflow](maintainer-releases.md#repository-release-workflow) for guidance on pinning Actions.

### Routing and verification

See [Routing and verification](maintainer-releases.md#routing-and-verification) before changing how publication starts.

### Retry a partial publication

See [Retry a partial publication](maintainer-releases.md#retry-a-partial-publication) for manual retry selection and registry conflict limits.

### Registry publication

See [Registry publication](maintainer-releases.md#registry-publication) for registry setup and authentication.

## Source-link rollout

See [Source-link rollout](maintainer-releases.md#source-link-rollout) for compatible tooling, historical configuration, and hosted verification requirements.

## Registry setup

### crates.io

See [crates.io setup](maintainer-releases.md#cratesio) for the existing crate's Trusted Publisher and initial-upload limits.

### PyPI

See [PyPI setup](maintainer-releases.md#pypi) for the required Trusted Publisher and GitHub environment.
