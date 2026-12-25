## Apply an approved release plan

1. Require an explicit request to apply versions and a clean working tree.
   Run `status` and review the exact packages, bumps and tags before writing.
   Check the local prerequisites, including the selected lockfile tools and offline caches.
   Stop if the plan differs from the approved scope.
2. Inspect the changelog generator before running `version`.
   - For source links, ensure that notes are committed and history is complete.
   - For GitHub credits, check repository identity, the intended PR base, GitHub CLI access and token availability without exposing secrets.
   - For a script, including a legacy command array, review the command, runtime and dependencies.
     Require separate explicit permission before allowing execution.
     Only then use the script opt-in from `version --help`.
     The script is not sandboxed and must not change files or Git state.
3. Run `version` once, never concurrently.
   If it fails, inspect the reported paths and partial changes before retrying.
   Do not discard unrelated work or assume recovery was atomic.
4. Inspect the diff against the approved plan.
   Check version files, supported lockfiles, consumed and retained notes, and changelogs where enabled.
   Do not assume internal dependency ranges were updated.
   A nonempty release can remove a legacy batch file; it does not write a new one.
   Keep the deletion with the release outputs and never reconstruct old batches manually.
5. Review generated text and credits.
   Preserve the release tree unless an authorized Release PR edit is in scope.
   Only GitHub and script generators allow edits to the new changelog body.
   Preserve headings, separators, history and all other files.
6. Run `status` again and verify that the consumed notes are no longer pending.
   Report the local changes and stop before tagging or publication.
