# changenote

A CLI that turns Markdown changenotes into SemVer versions, changelogs, and release tags.
Inspired by [Changesets](https://github.com/changesets/changesets).

- Use one package or a monorepo, in any language.
- Review a release plan before applying it.
- Release locally or use GitHub Actions for version PRs and publication.

[Install](#install) · [Quick start](#quick-start) · [Commands](#commands) · [GitHub Actions](#github-actions) · [Agent skills](#agent-skills) · [Documentation](#documentation)

## Install

1. Install with `uv`:

   ```sh
   uv tool install changenote
   changenote --help
   ```

2. Run with `uvx`:

   ```sh
   uvx changenote --help
   ```

3. Install with Cargo. Requires stable Rust with edition 2024 support:

   ```sh
   cargo install changenote --locked
   changenote --help
   ```

Before releasing, check the [Git and package manager prerequisites](https://github.com/changenote/changenote/blob/main/docs/installation.md#release-prerequisites).
[Lean 4 packages](https://github.com/changenote/changenote/blob/main/docs/lean.md) can use an explicit version in `lakefile.toml` or `lakefile.lean`.

For Python wheels and `uvx` usage, see the [Python distribution guide](https://github.com/changenote/changenote/blob/main/python/README.md).

## Quick start

Run commands from your project's repository root, or use `changenote --root PATH <command>`.

### 1. Initialize a package

For a new package with a plain-text `VERSION` file, run:

```sh
changenote init --name pkg-a --version 0.0.0
```

To use an existing version source instead, run:

```sh
changenote init --name pkg-a --version-file Cargo.toml
```

Use only one initialization command.
See [configuration](https://github.com/changenote/changenote/blob/main/docs/configuration.md) for other formats and monorepos.

### 2. Add a changenote

```sh
changenote add hello-world --package pkg-a --bump minor --message "Initial release"
```

Commit the configuration, version file, and note with your change.
Add notes for changes that need a release, according to the repository's policy.
Documentation-only changes, test-only changes, and internal refactors without release impact normally need no note.
Do not create empty notes as no-release markers.
See [when a note is needed](https://github.com/changenote/changenote/blob/main/docs/notes.md#decide-whether-a-note-is-needed).

### 3. Review the plan

```sh
changenote status
```

### 4. Apply the release

When the release is approved, start from a clean checkout:

```sh
changenote version
git diff
```

For the plain-text `VERSION` example, review and commit those changes, then create the local tag:

```sh
git add -- VERSION CHANGELOG.md .changenote/hello-world.md
git commit -m "chore(release): version packages"
changenote tag
```

By default, changenote formats the notes locally.
To add GitHub credits or use a trusted script, choose a [changelog generator](https://github.com/changenote/changenote/blob/main/docs/changelogs.md#choose-a-generator).
See [release behavior and recovery](https://github.com/changenote/changenote/blob/main/docs/releases.md) before automating releases.

## Commands

Use `changenote --help` to list commands and `changenote <command> --help` for options.
See [CLI commands](https://github.com/changenote/changenote/blob/main/docs/commands.md) for examples.

### Shell completion

Regenerate the completion script after upgrading changenote.

1. Bash: add this line to `~/.bashrc`, then start a new shell:

   ```bash
   source <(changenote completion bash)
   ```

2. Zsh: add these lines to `~/.zshrc`, then start a new shell:

   ```zsh
   autoload -Uz compinit
   compinit
   source <(changenote completion zsh)
   ```

   If `compinit` is already enabled, add only the `source` line after it.

3. Fish: save the script, then start a new shell:

   ```fish
   mkdir -p ~/.config/fish/completions
   changenote completion fish > ~/.config/fish/completions/changenote.fish
   ```

## GitHub Actions

Use the root [changenote/action](https://github.com/changenote/action) for release PRs and optional publication.
Pin Actions to reviewed full commit SHAs from that repository, not CLI commit SHAs.
Enable `push-git-tags` and `create-github-releases` explicitly for built-in publication.
Upgrade the Action before enabling file-free CLI releases; replace batch-file readers with verified `release-commit` and `releases` outputs.

- [GitHub Actions guide](https://github.com/changenote/action/blob/main/docs/github-actions.md): setup, permissions, inputs, and external CI.
- [Minimal release workflow](https://github.com/changenote/example/blob/main/examples/actions/root.yml): built-in tag and GitHub Release publication.
- [Project-script workflow](https://github.com/changenote/example/blob/main/examples/actions/command-hooks.yml): caller-owned builds and publication.
- [PR note checks](https://github.com/changenote/action/blob/main/docs/checks.md#github-action-report): read-only checks for contributor PRs.
- [Lower-level Actions](https://github.com/changenote/action/blob/main/docs/github-actions-reference.md): separate PR, inspection, and publication operations.
- [Repository migration](https://github.com/changenote/action/blob/main/docs/migration.md): new repository publication and production pin requirements.

Keep changelog output enabled for built-in publication.
Use project scripts or separate jobs for registries and other distribution systems.

## Agent skills

Use the same CLI version for the skill and project commands.
Each topic includes the shared authorization rules, so you can request it directly:

```sh
changenote skill          # Short SKILL.md with rules and a topic index
changenote skill notes    # The same skill plus instructions for writing notes
changenote skill --full   # All tasks in one standalone SKILL.md
```

**Upgrading:** `changenote skill > SKILL.md` now saves only the short skill.
Check `changenote skill --help` before using topics or `--full`.
CLI v0.18.0 and earlier do not support them.
To keep all tasks, [verify the full output before replacing a saved skill](https://github.com/changenote/changenote/blob/main/docs/agents.md#keep-a-saved-skill-current).

The `changenote` skill replaces `changenote-manage-releases`, `changenote-cli`, and `changenote-action`.
Update installed skills and exact-name references to `changenote`.

## Documentation

Browse the [documentation site](https://changenote.github.io/changenote/) by task:

- **Getting started:** [Quickstart](https://github.com/changenote/changenote/blob/main/docs/index.md), [Installation](https://github.com/changenote/changenote/blob/main/docs/installation.md), and [Use with AI agents](https://github.com/changenote/changenote/blob/main/docs/agents.md).
- **Guides:** [changenotes](https://github.com/changenote/changenote/blob/main/docs/notes.md), [Release behavior](https://github.com/changenote/changenote/blob/main/docs/releases.md), [PR note checks](https://github.com/changenote/changenote/blob/main/docs/checks.md), and [GitHub Actions](https://github.com/changenote/action/blob/main/docs/github-actions.md).
- **Configuration:** [Packages](https://github.com/changenote/changenote/blob/main/docs/configuration.md), [Version sources](https://github.com/changenote/changenote/blob/main/docs/version-files.md), [Version groups](https://github.com/changenote/changenote/blob/main/docs/version-groups.md), [Lockfiles](https://github.com/changenote/changenote/blob/main/docs/lockfiles.md), and [Changelogs](https://github.com/changenote/changenote/blob/main/docs/changelogs.md).
- **Integrations:** [Android](https://github.com/changenote/changenote/blob/main/docs/android.md), [Blood](https://github.com/changenote/changenote/blob/main/docs/blood.md), [Go](https://github.com/changenote/changenote/blob/main/docs/go.md), [Lean 4](https://github.com/changenote/changenote/blob/main/docs/lean.md), and [Swift or Apple apps](https://github.com/changenote/changenote/blob/main/docs/swift.md).
- **Reference:** [CLI commands](https://github.com/changenote/changenote/blob/main/docs/commands.md) and [Python distribution](https://github.com/changenote/changenote/blob/main/python/README.md).
- **Maintainers:** [Development](https://github.com/changenote/changenote/blob/main/docs/development.md) and [Maintainer releases](https://github.com/changenote/changenote/blob/main/docs/maintainer-releases.md).

## Development

See the [Cargo workspace](https://github.com/changenote/changenote/blob/main/Cargo.toml) for the package layout and the [development guide](https://github.com/changenote/changenote/blob/main/docs/development.md) for local checks and maintainer release procedures.

The project uses the [MIT license](LICENSE).
