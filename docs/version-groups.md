# Version groups and paused packages

Use fixed groups to release packages together, linked groups to share a version baseline, or `release.paused_packages` to pause pending releases.
With [older tooling](configuration.md#migrate-to-structured-settings), keep the top-level `fixed`, `linked`, and `ignore` settings.

## Fixed version groups

In `.changenote/config.json`, list all fixed and linked groups in `release.version_groups`.
Set `mode` to `"fixed"` to release every member when one has a note:

```json
{
  "packages": {
    "pkg-a": { "path": "packages/pkg-a", "version_file": "VERSION" },
    "pkg-b": { "path": "packages/pkg-b", "version_file": "package.json" }
  },
  "release": {
    "version_groups": [
      { "mode": "fixed", "packages": ["pkg-a", "pkg-b"] }
    ]
  }
}
```

Each group must contain at least two distinct packages. A package can belong to only one group.
For fixed groups, you can use `*` and `?` in package names, for example `"packages": ["sdk-*"]`.
Do not assume that picomatch patterns work here.
Review the matches when you add a package: the new package can join future releases.
Use actual package names in changenotes.

Check the effect on packages that start at a lower version.
For example, if the two members start at `1.0.0` and `2.4.9`, a patch note for
either member brings both to `2.4.10`.
Review the version files and tags for every member, including those without direct notes.

## Linked version groups

To share a baseline without releasing every member, change `mode` to `"linked"` in the example above.
Use explicit package names.

For example, suppose `pkg-a` is at `1.0.0` and `pkg-b` is at `1.2.0`.
With a patch note for `pkg-a` alone, expect `pkg-a` to reach `1.2.1` and
`pkg-b` to stay at `1.2.0`.

For either group type, run `changenote status --include-note-paths` to check
which notes affected the group. Distinguish the group's `source_note_paths`
from each package's direct `note_paths` when you review coverage.

## Pause package releases

To pause `pkg-a` in the linked example, add `"paused_packages": ["pkg-a"]` to `release`.
Changenote retains its pending notes until you resume releases for that package.
Keep notes for paused packages separate from notes for active packages.

- Pause every member of a fixed group or none.
- For a linked group, check the baseline even if the highest-version member is paused.
- Review dependencies on paused packages and check shared lockfiles for changes.
- Pausing a package does not stop publication of an already committed release.

For note format and multi-package assignments, see [changenotes and changelogs](notes.md).
For PR comparison settings, see [Check PR notes](checks.md).
