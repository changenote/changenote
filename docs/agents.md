# Use with AI agents

The `changenote` skill helps your agent configure packages, write changenotes, review release plans, and set up GitHub Actions.

## Read the bundled skill

Follow your repository's instructions for running changenote.
Use the same CLI version for the skill, command help, and project commands.
Check `changenote skill --help` to see which topics and options your [installed CLI](installation.md) supports.

`changenote skill` prints a short `SKILL.md` with shared authorization rules and a topic index.
If you know the [topic](commands.md#skill), request it directly:

```sh
changenote skill notes
```

This prints the same rules and index, followed by instructions for writing changenotes.
You do not need to read the index first.
Printing a skill does not run the task, read or write project files, or use the network.

With [uv](https://docs.astral.sh/uv/getting-started/installation/), you can also read the skill without a separate CLI installation:

```sh
uvx changenote skill
```

`uvx` may need network access to install the CLI.
To pin the CLI version, start each command with `uvx changenote@<version>` instead of `changenote`.

## Give the agent a task

Tell the agent what it can change and where to stop. For example:

```text
Run `changenote skill notes` and follow its instructions to review my changes.
Add or update a note if a release is needed.
Show the release plan.
Do not apply versions, create tags, or publish.
```

Reading a topic does not authorize the task.
Give separate approval for each release action, such as applying versions, creating tags, or publishing.

Use these references only as needed:

- For CLI options, run `changenote <command> --help`.
- For configuration fields, use `schema.json` from the matching CLI release.
- For Action inputs and outputs, read the relevant `action.yml` at the commit pinned in the workflow, not on `main`.

## Keep a saved skill current

If your agent can run the same CLI to read topics, you can save the short skill.
For all tasks in one standalone `SKILL.md`, use `changenote skill --full`.

**Migration:** Scripts that use `changenote skill > SKILL.md` now save only the short skill.
If you need all tasks, update the script to use `--full` and a temporary file.
Do not redirect output directly to an existing `SKILL.md`.
The shell empties the file even if the CLI rejects the command.

Refresh saved copies after each CLI upgrade.
To save the full skill, start in your agent's skill directory:

1. Check the CLI version and confirm that the help lists topics and `--full`:

    ```sh
    changenote --version
    changenote skill --help
    ```

    CLI v0.18.0 and earlier do not support topics or `--full`.
    If support is missing, stop here. Use `changenote skill` from that version or upgrade the CLI first.

2. Write the full skill to a new temporary file:

    ```sh
    tmp=$(mktemp ./SKILL.md.XXXXXX) &&
      changenote skill --full > "$tmp" &&
      test -s "$tmp" &&
      printf 'Review %s\n' "$tmp"
    ```

3. If all commands succeed, open the temporary file.
    Check for `name: changenote` in the YAML front matter and the shared rules.
    Confirm that the file contains instructions for all eight tasks, not just the index.
    Only then run `mv "$tmp" SKILL.md` in the same shell.
    If any check fails, keep the original file and remove the temporary file.

## Next steps

- [Quickstart](index.md): follow the same workflow with CLI commands.
- [changenotes](notes.md): decide whether a note is needed and write its summary.
- [CLI commands](commands.md): find command examples and shell setup instructions.
