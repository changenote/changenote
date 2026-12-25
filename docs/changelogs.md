# Changelog configuration

Configure generated output with the optional `changelog` object in `.changenote/config.json`.
For note format, bump selection, and writing guidance, see [changenotes](notes.md).
For insertion and extraction rules, see [Release behavior](releases.md#changelog-entries).

## Default output

Omit `changelog.generator` to group notes by their own bumps without a network lookup or script.
See the [combined changelog](notes.md#combined-changelog-example) for an example.

## Choose a generator

A generator supplies the Markdown body for each new version.
Changenote controls the version, heading, insertion point, and file writes.
Set `changelog.generator` to one of these objects. Do not add other fields.

1. `{ "type": "native" }` (default): use built-in sections, templates, and optional [commit links](#automatic-commit-source-links).
2. `{ "type": "github" }`: use the same sections and templates, but add [GitHub credits](#github-credits) instead of commit links.
3. `{ "type": "script", "command": ["node", "./scripts/changelog.mjs"] }`: use a [custom script](#custom-script) to format the raw notes.

Only `version` generates bodies. It skips generation when output is disabled or no packages need a release.
`status --include-note-sections` always shows the native preview offline.
The default JSON from `status` and `version` contains the same original summaries, not generated bodies.

With [older tooling](configuration.md#migrate-to-structured-settings), keep `"native"`, `"github"`, or the command array as the value of `generator`.
Before using a new generator with GitHub Actions, pin a compatible Action SHA and the same exact CLI version in all release jobs.
See [Release PR review](releases.md#release-pr-review) for the checks that change with the generator.

### GitHub credits

Add this setting to the existing configuration:

```json
{
  "changelog": {
    "generator": { "type": "github" },
    "source_repository_url": "https://github.com/owner/repo"
  }
}
```

The GitHub generator requires `source_repository_url` or its legacy name `source_repository`, but not both.
Use the repository that contains the [note history](#automatic-commit-source-links).
In GitHub Actions, it must match `GITHUB_REPOSITORY`.
Install GitHub CLI (`gh`) and set `GH_TOKEN` or `GITHUB_TOKEN` with read access to that repository and its PRs.
Changenote uses `gh api graphql` on GitHub.com.
It uses the repository's default branch unless you pass `version --github-base <branch>`.
The Action supplies its selected base branch. The local `check` comparison ref does not select this branch.

For each commit that changed a note, Changenote looks for a single merged PR in that repository with the selected base branch.
It links GitHub accounts for authors and co-authors of non-merge commits in the PR.
It excludes unlinked identities, reviewers who did not author commits, `[bot]` accounts, `Copilot`, and `claude`.

For each note, PRs with the same authors share one credit. For example, the links can read:

> Add JSON output. (#101, #102 by @alice; #103 by @bob & @carol)

A confirmed PR without known authors appears as `(#101)`.
If no PR is confirmed, the note gets no automatic credit or fallback commit link.
If `gh` or a token is missing, or a lookup fails, Changenote warns and omits unavailable details.
The lookup stops after 60 seconds or 64 requests. Each request has a 10-second timeout and a 2 MiB response limit.
Changenote reads up to 20 pages per connection. It omits a PR if it cannot complete the search for that commit.
Check the credits before merge.
Missing local Git history still stops versioning.
Changenote keeps manual credits even if they duplicate or contradict automatic ones.

### Custom script

A `script` generator requires a nonempty `command` array of strings. Other generators reject `command`.
The first string names the executable. The rest are arguments.

```json
{
  "changelog": {
    "generator": {
      "type": "script",
      "command": ["node", "./scripts/changelog.mjs"]
    }
  }
}
```

Configuration alone does not authorize execution. Review the command and supply the runtime and dependencies.

1. Locally, use `changenote version --allow-changelog-script` for an approved release.
2. In a trusted base-branch workflow, set `allow-changelog-script: 'true'` on the root Action or `/manage-pr`.
    - Never enable it on contributor PRs. The post-merge hooks `publish-script` and `release-script` do not generate changelogs.

Changenote runs the command directly, once for the whole batch, from the project root.
It clears the environment and passes only `PATH`, `TMPDIR`, `TEMP`, `TMP`, and `SystemRoot` when set.
It does not pass token variables or look up GitHub credits.
This is **not a sandbox**. Treat notes as data, not code. Do not modify files or Git state.
Changenote cannot undo script side effects.

#### Script input and output

Read one UTF-8 JSON object from stdin:

```json
{
  "schema_version": 1,
  "repository": null,
  "releases": [{
    "package": "my-cli",
    "old_version": "1.2.0",
    "version": "1.3.0",
    "bump": "minor",
    "notes": [{
      "path": ".changenote/add-json.md",
      "bump": "minor",
      "type": "feat",
      "summary": "Add JSON output.",
      "commits": []
    }]
  }]
}
```

- `repository` is the configured source repository URL or `null`. Each note's `commits` contains full source commit SHAs or is empty without source tracking.
- Each direct note has its own bump and a type or `null`. Use UTF-8 note paths. Paths distinguish identical summaries.
- A package released only because of a fixed group has an empty `notes` array.
- Changenote still validates note types. It does not apply `sections` or `note_template` to the script's output.

Write one UTF-8 JSON object to stdout. Send diagnostics only to stderr.

```json
{
  "releases": [{
    "package": "my-cli",
    "body": "### Changes\n\nAdd JSON output."
  }]
}
```

Return exactly one nonempty Markdown body per input package. Do not add fields.
Do not include the outer version heading, add another release heading, or leave a code fence open.
Changenote adds `## 1.3.0` in this example.

Save this Node.js example as `scripts/changelog.mjs`:

```js
import { readFileSync } from "node:fs";

const input = JSON.parse(readFileSync(0, "utf8"));
const releases = input.releases.map(({ package: name, notes }) => {
  const text = notes.map(note => note.summary).join("\n\n");
  const changes = text || "Released with the fixed version group.";
  return { package: name, body: "### Changes\n\n" + changes };
});
process.stdout.write(JSON.stringify({ releases }));
```

The deadline is 30 seconds. Stdin and stdout each have an 8 MiB limit.
Versioning stops without approval or if the command fails, exceeds a limit, or returns invalid output. There is no fallback.
Changenote validates the whole batch before it writes release files or removes notes.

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

If you edit the configuration from Rust, do not write the result of `load_config()` back to disk. It omits changelog settings.

Upgrade the CLI and Actions together before using typed notes or section configuration.
To remove this feature before versioning, remove section configuration and `$type` metadata from pending notes.
Do not edit committed release batches.

## Automatic commit source links

Set `changelog.source_repository_url` (legacy name: `changelog.source_repository`) to track local Git history for each direct note.
With the native generator, this adds commit links:

```json
{
  "changelog": {
    "source_repository_url": "https://github.com/owner/repo"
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
To disable source tracking before versioning, select `native` and remove the source repository setting.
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

For `native` or `github`, put one metadata line above `{summary}`, separated by a blank line.
Use `{package}` for the package name, `{version}` for the target version, and `{bump}` for the note's own bump.
Leave headings and list indentation to the renderer.

Keep changelogs enabled for `/inspect`, `/publish`, and the root Action with `create-github-releases`.
If you set `"enabled": false`, versioning still consumes notes without saving their summaries in a changelog.
You cannot enable built-in GitHub Release publication for that batch by changing the setting later.
You can still use local tags and the root Action's custom `publish-script` and `release-script`.

Upgrade the CLI and all Action pins together before using these controls.

For version calculation, release identity, and changelog insertion, see [Release behavior](https://github.com/changenote/changenote/blob/main/docs/releases.md).
