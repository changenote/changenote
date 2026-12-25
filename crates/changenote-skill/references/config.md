## Configure packages

1. Inspect `.changenote/config.json` and the package directories.
   Keep an existing configuration and its schema reference unless a change is in scope.
   Do not reinitialize a project to add a note.
2. For new setup, confirm the package name and stable SemVer version.
   Use `init` with an existing supported version source or a new `VERSION` file, not both.
   Check where the package changelog will go before choosing the source directory.
3. For a monorepo, use explicit package names and repository-relative package paths.
   Resolve each version file relative to its package directory.
   Check that the primary and additional files start at the same version.
   Review tag prefixes before adding a package, since the default tag format depends on the number of packages.
4. For fields and allowed combinations, consult `schema.json` from the same CLI release.
   An editor's `$schema` link may track a different version.
   The CLI does not fetch that link.
   Before migrating, verify that the CLI and pinned Action in every affected job support the new settings.
   Replace old names rather than specifying both forms, and migrate fixed and linked groups together.
5. Run `status` and inspect the diff.
   Check affected packages, versions, tags and retained notes against the intended plan.
   For changes to PR filters, also verify coverage on committed changes.
   Do not apply the plan to validate configuration.
