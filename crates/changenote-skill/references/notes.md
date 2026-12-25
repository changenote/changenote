## Add or update a note

1. Decide whether the change needs a release under the repository's policy.
   Consider effects on users and release artifacts, including installation, fixes and breaking changes.
   Documentation, tests and internal refactors without release impact normally need no note.
   If no release is needed, explain why and stop without creating a marker or inventing a bump.
   If policy conflicts with the required change, report the conflict.
2. Identify affected packages by their configured names.
   Choose a bump for each under the project's compatibility policy.
   Do not infer a major bump from a breaking change alone.
   Keep paused and active packages in separate notes.
3. Inspect pending notes directly under `.changenote/`.
   Update a matching note for the same change instead of adding a duplicate.
   Keep independent changes separate, even within one PR.
   Do not delete invalid notes or use a check exemption to hide them.
4. For a new note, use `add` with a nonempty summary.
   Quote arguments safely, or supply Markdown as data through a message file.
   Use the project's naming convention or let the CLI generate a name.
   For different bumps in one note, check the per-package form in `add --help`.
   If the project groups notes by type, choose one configured type for the note independently of its bumps.
   For a direct edit, preserve the package-to-bump mapping and any `$type` in the YAML frontmatter.
5. Run `status` and check the affected packages, bumps, versions and summaries.
   Account for version groups and paused packages.
   If sections are configured, preview the note types and native sections.
   Report validation errors and stop after verification.
   Do not consume notes for a note-only request.

### Write for the changelog

- Describe the user-visible effect, not the implementation history.
  Start with a short summary such as “Fix parsing of quoted package names.”
  Use ASD-STE100 principles for English text: active voice, precise technical terms and one sentence per line.
- Write one future changelog entry, without an outer list marker or heading.
  Keep related details and any nested migration steps with the summary.
  For a breaking change, say what no longer works and how to migrate.
- Put commands, paths and identifiers in backticks.
  Include only verified links and current limits.
  Do not duplicate automatic credits or change the generator to add a note.
- Review the technical facts and wording yourself.
  A valid plan does not verify the summary's accuracy.
