# CLI commands

Run project commands from the repository root, or select a root explicitly:

```sh
changenote --root /path/to/project status
```

Use `changenote <command> --help` for command options.

## Command index

- Set up and plan: [`init`](#init), [`add`](#add), [`status`](#status), [`check`](#check), [`doctor`](#doctor).
- Release: [`version`](#version), [`release-notes`](#release-notes), [`tag`](#tag).
- Integrate: [`skill`](#skill), [`completion`](#completion).

## init

Choose one form for a repository without an existing `.changenote` directory:

```sh
changenote init --name pkg-a --version 0.0.0
```

```sh
changenote init --name pkg-a --version-file Cargo.toml
```

See [Package configuration](configuration.md#initialize-from-an-existing-version-file) for package-directory selection and path limits.

## add

Create a named note with one shared bump:

```sh
changenote add fix-output -p pkg-a --bump patch -m "Fix output formatting."
```

Or select a bump for each package:

```sh
changenote add shared-api --minor pkg-a --patch pkg-b -m "Update the shared API."
```

See [changenotes](notes.md) for format, multiple packages, and authoring rules.

## status

```sh
changenote status
changenote status --include-note-paths --include-note-bumps
changenote status --include-note-types --include-note-sections
```

`--include-note-sections` previews native sections offline. It does not look up GitHub credits or run a custom script.
See [Version groups](version-groups.md) and [Changelog configuration](changelogs.md) to interpret the plan.

## check

```sh
changenote check --since origin/main
changenote check --since origin/main --coverage package
changenote check --since origin/main --skip-release --reason "Documentation only"
```

See [PR note checks](checks.md) for coverage rules, exemptions, file filters, and CI setup.

## doctor

```sh
changenote doctor
```

Do not use a passing report as approval to publish.
See [Local diagnostics](releases.md#local-diagnostics) for the check scope.

## version

After release approval, run from a clean checkout:

```sh
changenote version
git diff
```

Check the configured [changelog generator](changelogs.md#choose-a-generator) before you run the command:

1. Native (default): no generator option is needed.
2. GitHub: use `changenote version --github-base <branch>` to select a PR base other than the repository default.
3. Custom script: use `changenote version --allow-changelog-script` only after you review and approve the command.

The JSON matches the default `status` plan. Review the generated bodies in the changelog diff.
See [Release behavior](releases.md) for review and recovery limits.

## release-notes

```sh
changenote release-notes --package pkg-a --version 1.2.0
```

See [Read a release entry](releases.md#read-a-release-entry) for changelog formatting guidance.

## tag

After committing and reviewing the approved release outputs:

```sh
changenote tag
```

See [Local tags](releases.md#local-tags) before pushing a tag and [Tag names](configuration.md#default-tag-names) before adding a second package.

## skill

Print the bundled agent skill to standard output.
Once the CLI is installed, `skill` does not read or write project files or use the network.

```sh
changenote skill
changenote skill notes
changenote skill --full
```

- `changenote skill` prints a short, valid `SKILL.md` with shared authorization rules and a topic index.
- `changenote skill <topic>` prints the same skill plus instructions for one task. You can request the topic directly.
- `changenote skill --full` prints one standalone `SKILL.md` with all tasks. You cannot combine `--full` with a topic.

| Topic | Task |
| --- | --- |
| `config` | Configure packages and version sources. |
| `notes` | Decide whether to add a changenote and write or update it. |
| `planning` | Review planned versions and changelogs. |
| `check` | Check pull requests for required notes. |
| `version` | Apply an approved release plan and review the changes. |
| `tag` | Identify the release commit or create approved local tags. |
| `action` | Set up, review, or upgrade GitHub Actions workflows. |
| `recovery` | Investigate a failed publication before retrying. |

Check `changenote skill --help` for support.
CLI v0.18.0 and earlier do not support topics or `--full`.
See [Use with AI agents](agents.md) for a bounded task example and [how to update saved skills](agents.md#keep-a-saved-skill-current).

## completion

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
