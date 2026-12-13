# Version groups and paused packages

Use fixed groups to release packages together, linked groups to share a version baseline, or `ignore` to pause pending releases.
Upgrade CLI and Action pins together before you use these settings.

## Fixed version groups

In `.changenote/config.json`, put `fixed` beside `packages`:

```json
{
  "packages": {
    "pkg-a": { "path": "packages/pkg-a", "version_file": "VERSION" },
    "pkg-b": { "path": "packages/pkg-b", "version_file": "package.json" }
  },
  "fixed": [["pkg-a", "pkg-b"]]
}
```

Choose at least two packages per group and keep groups separate.
For a family of packages, use a name pattern such as `"fixed": [["sdk-*"]]`.
Do not assume that picomatch patterns work here.
Review the matches when you add a package: the new package can join future releases.
Use actual package names in change notes.

Check the effect on packages that start at a lower version.
For example, if the two members start at `1.0.0` and `2.4.9`, a patch note for
either member brings both to `2.4.10`.
Review the version files and tags for every member, including those without direct notes.

## Linked version groups

To share a baseline without releasing every member, replace the `fixed` entry
in the example with `"linked": [["pkg-a", "pkg-b"]]`. Use explicit package names.

For example, suppose `pkg-a` is at `1.0.0` and `pkg-b` is at `1.2.0`.
With a patch note for `pkg-a` alone, expect `pkg-a` to reach `1.2.1` and
`pkg-b` to stay at `1.2.0`.

For either group type, run `changenote status --include-note-paths` to check
which notes affected the group. Distinguish the group's `source_note_paths`
from each package's direct `note_paths` when you review coverage.

## Pause package releases

Use `"ignore": ["pkg-a"]` to pause a package without losing pending notes.
Keep notes for paused packages separate from notes for active packages.

- Pause every member of a fixed group or none.
- For a linked group, check the baseline even if the highest-version member is paused.
- Review dependencies on paused packages and check shared lockfiles for changes.
- Do not use `ignore` to stop publication of an already committed release.

For note format and multi-package assignments, see [Change notes and changelogs](notes.md).
For PR comparison settings, see [Check PR notes](checks.md).
