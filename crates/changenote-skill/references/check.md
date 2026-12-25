## Check PR coverage

1. Identify whether the job runs the CLI or the check Action.
   Do not assume their coverage defaults match.
   Check the installed `check --help` or the reviewed Action revision's `check/action.yml` as appropriate.
   Use the project's policy to select PR-wide or per-package coverage.
2. Require a clean working tree, committed changes, the intended comparison ref and enough Git history to find the merge base.
   Check the configured base and file filters.
   The CLI comparison ref is separate from the Action's release target.
   For a contributor PR, use a read-only check, not release management or publication.
3. Run `check` for the intended comparison or inspect the check Action report.
   Verify which packages changed and which notes changed relative to the base.
   An unchanged pending note does not cover a new change.
   Package coverage requires a direct assignment for each changed package, not just propagation through a version group.
4. If a check fails, distinguish a missing-coverage report from a command or validation error.
   Report uncovered packages and invalid notes.
   Use an exemption only with a specific nonempty reason authorized by repository policy.
   It does not waive note validation.
   Do not create an empty note, alter history or run a release to make a check pass.
