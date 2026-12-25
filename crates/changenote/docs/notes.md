# changenotes and changelogs

Use notes to record release changes with the implementation.
Use [Changelog configuration](https://github.com/changenote/changenote/blob/main/docs/changelogs.md) to change generated output.

## Decide whether a note is needed

Follow the repository's release policy and check the change's effect on users and release artifacts, not only its file type.

- If a release is needed, add or update a note with a configured package, a valid bump, and a nonempty summary of the effect on users.
- If no release is needed, create no note and state the reason in the completion report or PR description.
    - Documentation-only changes, test-only changes, and internal refactors without release impact normally need no note.

Do not use empty notes as no-release markers or invent a package bump or summary.
For changes that need a check exemption, see [Check PR notes](https://github.com/changenote/changenote/blob/main/docs/checks.md).

## Note format

To write a note without the CLI, create a Markdown file directly in `.changenote/`.
In the front matter, give each affected package a SemVer bump.
Keep verified implementation PR links in the body; do not guess unknown PR numbers.

```markdown
---
pkg-a: minor
---

Add an API for shared configuration.
```

### Write for the generated changelog

Write each note as an entry in the combined `CHANGELOG.md`.

- Start with a short plain-text summary of the change's effect on users.
    - Use backticks for commands, paths, option names, and API names.
- Use a separate note for each independent change, even within one PR or with the same package and bump.
    - Update an existing note only for the same change.
    - Keep tightly related details together; do not split notes by sentence count or paragraph length.
- Keep required user actions, migration steps, and known limits with the change they explain.
    - Include only instructions and limits supported by the change evidence.
- Do not add release headings or an outer list marker just to format the generated entry.
    - Use nested lists or numbered steps when needed for related details or migration instructions.

Select the appropriate bump for each independent change.
These are writing guidelines, not additional validation rules.

#### Combined changelog example

This example starts with `pkg-a` at `1.0.0` and uses the default changelog settings.

Example `.changenote/message-file.md`:

```markdown
---
pkg-a: minor
---

Read changenote messages from a file.
Use `--message-file <path>` to supply a Markdown file.
```

Example `.changenote/quoted-package-names.md`:

```markdown
---
pkg-a: patch
---

Fix parsing of quoted package names in changenotes.
```

The combined `CHANGELOG.md` entry is:

```markdown
## 1.1.0

### Minor Changes

- Read changenote messages from a file.
  Use `--message-file <path>` to supply a Markdown file.

### Patch Changes

- Fix parsing of quoted package names in changenotes.
```

Leave automatic [commit links](#automatic-commit-source-links) and [template metadata](#changelog-output-controls-and-native-templates) out of the note body.

### Separate change examples

Use separate notes for repository migration and CLI installation changes:

```markdown
---
pkg-a: minor
---

Move the Actions to the dedicated Action repository.
Update workflow references to the new repository and use a reviewed Action commit SHA.
```

```markdown
---
pkg-a: minor
---

Install the CLI from a prebuilt PyPI wheel with uv.
Remove separate CLI installation steps.
Set the same exact compatible CLI version in each release job.
```

Replace package names and instructions with the actual change evidence.
Add only verified source links and current compatibility limits.
These examples do not change published release text or establish that a particular CLI version is available.

## Notes for multiple packages

One note can name multiple packages with different bumps:

```markdown
---
"pkg-a": patch
"pkg-b": minor
---

Update the shared API
```

To create a note with the same bump for several packages:

```sh
changenote add shared-api -p pkg-a -p pkg-b --bump minor -m "Update the shared API"
```

To use different bumps in one note:

```sh
changenote add shared-api --minor pkg-a --patch pkg-b -m "Update the shared API"
```

Repeat `--major`, `--minor`, or `--patch` for each package.
Do not combine these options with `--package` or `--bump`.

## Note sources and automatic names

Use the note paths to distinguish changes with identical summaries.
Omit the note name from `add` to generate one automatically.

```sh
changenote status --include-note-paths
changenote status --include-note-paths --include-note-bumps
changenote add --patch pkg-a -m "Fix output"
changenote add -p pkg-a --bump minor -m "Add an API"
```

If a write fails, inspect `.changenote/` for a partial note before retrying.

### Read a note message from a file or stdin

```sh
changenote add --minor pkg-a --message-file migration.md
printf '%s\n' 'Fix output formatting.' | changenote add --patch pkg-a --message-file -
```

Use `--message-file` instead of `--message` for UTF-8 Markdown.
Give the path relative to the current directory, not `--root`.

## Automatic commit source links

If you set `changelog.source_repository_url` (legacy name: `changelog.source_repository`), commit the notes and provide complete local history before versioning.
The native generator adds commit links. The [GitHub generator](https://github.com/changenote/changenote/blob/main/docs/changelogs.md#github-credits) adds confirmed PR and contributor links instead.
Both identify changes to the note, not necessarily the complete implementation.
Keep verified implementation PR links when useful. Changenote does not remove duplicate manual credits.
See [Automatic commit source links](https://github.com/changenote/changenote/blob/main/docs/changelogs.md#automatic-commit-source-links) for configuration and replay requirements.

## Note types and changelog sections

Classify a note independently of its SemVer bump:

```sh
changenote add fix-parser --package pkg-a --bump patch --type fix -m "Fix parsing of quoted package names."
```

Use one type for all packages in the note:

```markdown
---
pkg-a: patch
$type: fix
---

Fix parsing of quoted package names.
```

Choose the bump and decide whether a note is needed according to repository policy, not the note type.
To group notes by type instead of bump, configure [changelog sections](https://github.com/changenote/changenote/blob/main/docs/changelogs.md#note-types-and-changelog-sections).

## Changelog output controls and native templates

See [Output controls and native templates](https://github.com/changenote/changenote/blob/main/docs/changelogs.md#changelog-output-controls-and-native-templates) to add a metadata line or disable changelog output.
Keep output enabled to preserve summaries in the changelog and to publish GitHub Releases with the built-in Actions.

For version calculation, release identity, and changelog insertion, see [Release behavior](https://github.com/changenote/changenote/blob/main/docs/releases.md).
