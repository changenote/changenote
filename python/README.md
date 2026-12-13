# changenote Python distribution

Distribute the Rust changenote CLI as a Python package, following the example of [uv's Python distribution](https://github.com/astral-sh/uv/tree/main/python/uv).

Use the `changenote` release name for Python wrapper changes.

## Run with uvx

After this binary-wrapper version is published to the existing [changenote PyPI project](https://pypi.org/project/changenote/) with a wheel for your platform:

```sh
uvx changenote --help
uvx changenote status
```

To test a local wheel, run from the repository root:

```sh
uv build --out-dir dist/python-binary
uv run --no-project python scripts/check_python_sdist.py dist/python-binary/*.tar.gz
uvx --isolated --no-index --find-links dist/python-binary changenote --help
```

A compatible wheel needs no Rust toolchain at runtime. A source installation requires Rust and Cargo. A local build does not produce wheels for all platforms.

## Development

Run from the repository root:

```sh
uv sync --locked
uv run --locked changenote status
uv run --locked python -m changenote --help
uv run --locked python -m unittest discover -s python/tests
```

See [package resources](../docs/development.md#package-resources) before changing files that ship with the CLI.
Do not add a separate Python manifest version. For manual publication, update the Rust crate version and lockfile first. Use a version that is not already published on PyPI.

## Automated publication

For supported wheel platforms, see the `wheels` matrix in the [Release workflow](../.github/workflows/release.yml).
Keep the source archive builder compatible with workspace members so the archive includes the root license file.
Wheel metadata and the CLI version must match the validated release version.

Before enabling uploads:

1. Create the GitHub environment `pypi`. Restrict deployments to `main`; add required reviewers if approval is needed.
2. In the existing PyPI `changenote` project's **Publishing** settings, add a GitHub [Trusted Publisher](https://docs.pypi.org/trusted-publishers/adding-a-publisher/).
   - Set the owner to `changenote`.
   - Set the repository to `changenote`.
   - Set the workflow filename to `release.yml`, not its path or display name.
   - Set the environment to `pypi`.
3. A project owner must verify these account settings; local tests cannot verify them. Uploads fail if the publisher is absent or does not match.
4. Confirm that the next release version is unused on PyPI. Keep environment branch restrictions and any required approvals in place. Remove an old `PYPI_TOKEN` secret after a separately authorized publication confirms the new authentication path.

After a partial failure, run **Release** on `main` with `operation=retry-publication`. `uv publish --check-url https://pypi.org/simple/` skips matching files that were already uploaded and rejects conflicting contents. A rebuilt artifact can differ from an earlier upload; inspect conflicts instead of replacing published files. Do not merge another Release PR until the current release is fully published.
