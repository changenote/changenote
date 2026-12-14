# Installation

Choose one installation method.

## Install with uv

Install [uv](https://docs.astral.sh/uv/getting-started/installation/), then run:

```sh
uv tool install changenote
changenote --help
```

A compatible wheel needs no Rust toolchain. A source installation requires Rust and Cargo.
See the [Python distribution guide](https://github.com/changenote/changenote/blob/main/python/README.md) for supported wheel platforms.

## Run with uvx

To run changenote without a persistent tool installation:

```sh
uvx changenote --help
```

Use `uvx changenote <command>` in place of `changenote <command>` in the guides.

## Install with Cargo

Install stable Rust with edition 2024 support, then run:

```sh
cargo install changenote --locked
changenote --help
```

## Release prerequisites

Check the [Git history requirements for local tags](releases.md#local-tags), [PR note checks](checks.md), and optional [commit source links](changelogs.md#automatic-commit-source-links).
For [GitHub credits](changelogs.md#github-credits), provide GitHub CLI and a token. For a [custom script](changelogs.md#custom-script), provide its runtime and dependencies.
For manifest releases, prepare the [package manager and offline cache](lockfiles.md) for each existing lockfile.

## Next step

Follow the [Quickstart](index.md) to configure a package and prepare its first release.
For an agent-led workflow, see [Use with AI agents](agents.md).
For examples and shell completion, see [CLI commands](commands.md).
