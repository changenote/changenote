## Identify or tag a committed release

For inspection only, use Git history.
Do not run `tag` as a preview.

1. Confirm complete history and identify the newest release candidate.
   Inspect committed notes consumed by the release and the historical version sources.
   A note-only retraction or rename is not a release.
   A file-free candidate must also change a configured version file.
   Do not skip a malformed newest candidate in favor of an older release.
2. Check the release commit's configuration, not later settings.
   Compare package versions, tag prefixes and existing tag targets.
   Account for all historically configured packages when checking the default format.
   Do not infer release membership from missing tags or assume the target is today's `HEAD`.
3. If only a review was requested, report the expected commit and tags and stop.
   For tag creation, require explicit permission, committed release outputs and a clean working tree.
   Run `tag` only when the release identity is clear.
4. Verify that the local annotated tags resolve to the intended release commit.
   Report conflicts instead of moving or replacing tags.
   Do not push tags, create GitHub Releases or publish artifacts as part of local tagging.
