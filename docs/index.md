# Quickstart

Use changenote to turn Markdown changenotes into versions, changelogs, and local release tags.
This guide uses one package with a plain-text `VERSION` file.

For an agent-led workflow, see [Use with AI agents](agents.md).
For an existing project, start with [Package configuration](configuration.md).

## 1. Install changenote

Install [uv](https://docs.astral.sh/uv/getting-started/installation/), then run:

```sh
uv tool install changenote
changenote --help
```

The help output confirms that the CLI is available.
See [Installation](installation.md) for Cargo installation, `uvx`, and platform requirements.

## 2. Initialize a package

Run project commands from your project's Git repository root.
To select another root, use `changenote --root PATH <command>`.

```sh
changenote init \
  --name pkg-a \
  --version 0.0.0
```

For existing version files or multiple packages, see [Configuration](configuration.md).
The remaining steps use the plain-text `VERSION` example.

## 3. Add a changenote

```sh
changenote add hello-world \
  --package pkg-a \
  --bump minor \
  --message "Initial release"
```

Commit the configuration, version file, and note with your change.
Use notes for changes that need a release, according to your repository's policy.
Documentation-only changes, test-only changes, and internal refactors without release impact normally need no note.
Do not create empty notes as no-release markers.
See [changenotes](notes.md) for note format, bump selection, and changelog sections.

## 4. Review the release plan

```sh
changenote status
```

Before you continue, check the package and version in the plan.

## 5. Apply the approved release

Read [Releases](releases.md) for release outputs, safety rules, and recovery before you continue.
Start from a clean checkout after the release is approved:

```sh
changenote version
git diff
```

Review the changes before you commit them.

For the plain-text `VERSION` example, commit the release outputs, then create the local tag:

```sh
git add -- \
  VERSION CHANGELOG.md \
  .changenote/hello-world.md
git commit \
  -m "chore(release): version packages"
changenote tag
```

## Start with an AI agent

Run `changenote skill` to find a task, or ask your agent to read a topic directly.
For example, `changenote skill planning` prints the shared authorization rules and instructions for reviewing the release plan.
It does not apply the plan.
See [Use with AI agents](agents.md) for a sample prompt and how to save all tasks with `changenote skill --full`.

## Next steps

| Your task | Start here |
| --- | --- |
| Configure an existing project or monorepo | [Package configuration](configuration.md) |
| Record changes for a release | [changenotes](notes.md) |
| Review outputs or recover from a failed write | [Release behavior](releases.md) |
| Require notes in contributor PRs | [PR note checks](checks.md) |
| Find command examples or shell completion | [CLI commands](commands.md) |
| Automate release PRs and publication | [GitHub Actions](https://github.com/changenote/action/blob/main/docs/github-actions.md) |

For platform setup, see [Android](android.md), [Go](go.md), [Lean 4](lean.md), or [Swift and Apple apps](swift.md).
