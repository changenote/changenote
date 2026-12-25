# Release behavior

Review the release plan before changing files.
Use a clean checkout and run only one local version command at a time.

## Version calculation

Run `changenote status` before `changenote version`.
Compare the planned versions with the requested bumps. For example, see how [two notes with different bumps](notes.md#combined-changelog-example) contribute to a single release.
See [Version groups](version-groups.md) for fixed and linked group rules.

## Release outputs

Commit the notes before versioning so the parent of the release commit contains the inputs for tagging and publication.
After `changenote version`, review the diff before committing:

1. Check the primary and additional version files and any lockfile changes.
2. Review each package's `CHANGELOG.md` if changelog output is enabled.
3. Check that only consumed notes were removed. Keep paused notes pending.
4. If upgrading from a saved release batch, see [File-free release migration](#file-free-release-migration).

For lockfile tools, offline cache requirements, and supported formats, see [automatic lockfile synchronization](lockfiles.md).

## Changelog entries

In an existing changelog, keep the title and introduction before the first release heading, such as `## 1.2.0`.

You can configure [note types and changelog sections](changelogs.md#note-types-and-changelog-sections) or [output controls and templates](changelogs.md#changelog-output-controls-and-native-templates).
Keep changelog output enabled for built-in GitHub Release publication.
If you configure [source links](changelogs.md#automatic-commit-source-links), provide complete note history for release generation and replay.

## Release PR review

Check the actual `CHANGELOG.md` diff for each package. The Action uses the generated version bodies in the Release PR, subject to the PR length limit.
Review the summaries, migration steps, and credits against the original changes.

The Action uses the configuration from the release commit's first parent and the notes consumed by the release.
Keep [legacy settings](configuration.md#migrate-to-structured-settings) until the pinned Action and CLI both support the new format.
The [generator](changelogs.md#choose-a-generator) determines what you can edit before merge:

1. Native: do not edit the output. The Action rebuilds the changelog and compares it byte for byte.
2. GitHub or custom script: you can edit only the new version body in each changelog.
    - Keep the body nonempty. Preserve the exact version heading, insertion point, separators, introduction, and older releases.
    - Do not add or hide release headings. Check that each version can still be read separately.
    - Publication checks the structure, not whether the text matches the notes or the credits are correct. Reviewers must verify both.

The Action still compares the complete Git tree, including version files, lockfiles, configuration, and retained notes.
It reads the merged release body with `release-notes`. Inspection, publication, and publication retries do not repeat the credit lookup or run the generator script.

Before merge, fix generator settings on the base branch and regenerate the PR if necessary.
After merge, use compatible tools to retry the same release commit. Do not rewrite the release.
Changing the generator affects future releases only.

## Read a release entry

```sh
changenote release-notes --package pkg-a --version 1.2.0
```

Check the entry in the release checkout, not a later working tree.
When preparing a changelog for insertion or extraction, use a Markdown heading that starts with the SemVer version.
Keep release headings outside code blocks and note list items.

## Local tags

Review and commit the release outputs before tagging. Use a clean Git working tree with complete history.
Tag the release commit locally, even if `HEAD` has moved on:

```sh
changenote tag
```

For example, a minor release from `0.0.0` in a single-package project uses the default tag `v0.1.0`.
After publication approval, push the commit and tag:

```sh
git push origin HEAD
git push origin refs/tags/v0.1.0
```

See [default tag names](configuration.md#default-tag-names) and [custom tag prefixes](configuration.md#additional-version-files-and-tag-prefixes).
Do not edit committed release outputs or move published tags.

## File-free release migration

Upgrade to a compatible Action before enabling the file-free CLI writer.
Replace scripts that read `.changenote/releases.json` with verified Action `release-commit` and `releases` outputs.
Commit the legacy file deletion with the first nonempty release after upgrade.

Keep compatible tooling for historical metadata-only batches and for retries after a file-free release.
For older batches that contain notes, use matching old tooling to complete missing publication.
The current Action accepts those batches only if publication is already complete.
Never invent a replacement batch, rewrite a release commit, or move an existing tag.

See [maintainer rollout and recovery](maintainer-releases.md#file-free-release-rollout) for this repository's activation limits.

## Local diagnostics

```sh
changenote doctor
```

Use `doctor` to check the local Git tree, release inputs, output paths, lockfiles, and tools needed for pending releases.
For ambiguous Node.js lockfiles, see the [selection rules](lockfiles.md#select-a-lockfile).

Do not treat `passed: true` as publication readiness or approval.
Check write access, package-manager caches, and remote credentials separately.

## Release-write recovery

Recovery after ordinary errors is limited to known release files. The update is not atomic.
Do not rely on recovery after process termination, power loss, storage failure, or concurrent changes.
Check for changes to unlisted files made by external tools.

After a failure, inspect the reported paths and Git changes. Use Git to restore any partial changes before retrying.

## Scope and safety

- Use a stable SemVer version in the [supported version field](version-files.md#supported-formats).
- Use a package-specific build or publication step to synchronize unlisted manifests and internal dependency requirements.
- Use your own registry tools for uploads, either separately or through the root Action's optional commands.
