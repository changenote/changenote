# Changelog configuration

Configure generated output with the optional `changelog` object in `.changenote/config.json`.
For note format, bump selection, and writing guidance, see [Change notes](notes.md).
For insertion and extraction rules, see [Release behavior](releases.md#changelog-entries).

## Default output

For an example of grouping notes by their own bumps, see the [combined changelog](notes.md#combined-changelog-example).

## Note types and changelog sections

[Assign a type to a note](notes.md#note-types-and-changelog-sections) to select a section without changing its SemVer bump.

Add optional `changelog.sections` to `.changenote/config.json` to group notes by type:

```json
{
  "packages": {
    "pkg-a": { "path": ".", "version_file": "VERSION" }
  },
  "changelog": {
    "sections": [
      { "title": "Features", "types": ["feat"] },
      { "title": "Bug Fixes", "types": ["fix"] },
      { "title": "Performance", "types": ["perf"] },
      {
        "title": "Maintenance",
        "types": ["chore", "docs", "style", "refactor", "test"]
      }
    ]
  }
}
```

List sections in the order you want readers to see them.
Assign each type to one section. Existing untyped notes can stay under `Other Changes`.
Do not start a section title with a SemVer version: it could be read as a release heading.
Breaking changes still need migration instructions and the bump required by the repository's compatibility policy.

Preview the note types and sections before versioning:

```sh
changenote status --include-note-types --include-note-sections
```

If you edit the configuration from Rust, do not use the return value of `load_config()` to write it back. You would lose the section settings.

Upgrade the CLI and Actions together before using typed notes or section configuration.
To remove this feature before versioning, remove section configuration and `$type` metadata from pending notes.
Do not edit committed release batches.

## Automatic commit source links

Set `changelog.source_repository` to enable links from each direct note to its local Git history:

```json
{
  "changelog": {
    "source_repository": "https://github.com/owner/repo"
  }
}
```

Use the canonical HTTPS GitHub URL of the repository that contains the note history.
Omit the trailing slash and `.git` suffix.

Commit the notes and provide complete local Git history before versioning.
Use `changenote status --include-note-sections` to preview the links.
If a source link is missing from the preview, check that the note matches `HEAD` and that the checkout is not shallow.

The `Sources:` paragraph precedes the summary so that even an unclosed code fence cannot hide the links.
The links identify commits that changed the note, not necessarily the complete implementation.
Keep verified PR links in the summary when useful. Several PR links can explain one change.

Before enabling source links, pin the same exact compatible CLI version for generation, preview, and publication.
To disable source links before versioning, remove the field.
For an existing release batch, keep compatible tooling and its historical configuration for replay; do not edit the generated tree.

## Changelog output controls and native templates

```json
{
  "changelog": {
    "enabled": true,
    "note_template": "{package}@{version} [{bump}]\n\n{summary}"
  }
}
```

To add metadata, put one line above `{summary}`, separated by a blank line.
Use `{package}` for the package name, `{version}` for the target version, and `{bump}` for the note's own bump.
Leave headings and list indentation to the renderer.

Keep changelogs enabled for `/inspect`, `/publish`, and the root Action with `create-github-releases`.
If you set `"enabled": false`, versioning still consumes notes without saving their summaries in a changelog.
You cannot enable built-in GitHub Release publication for that batch by changing the setting later.
You can still use local tags and the root Action's custom `publish-script` and `release-script`.

Upgrade the CLI and all Action pins together before using these controls.

For version calculation, release identity, and changelog insertion, see [Release behavior](https://github.com/changenote/changenote/blob/main/docs/releases.md).
