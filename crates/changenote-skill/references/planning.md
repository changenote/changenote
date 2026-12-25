## Review a release plan

Run `status` to inspect pending releases without changing files.
Compare each proposed version and tag with its configured source and the requested bumps.
Use the detailed note paths and bumps from `status --help` if the result is unexpected.

- Distinguish a package's direct notes from the notes that affect its group.
  A fixed group releases all members together.
  A linked group shares the highest baseline without necessarily releasing every member.
  A patch can therefore move a lower-version member much farther than one patch.
- Check whether paused packages explain missing releases or a higher linked baseline.
  Their pending notes stay in place.
  Pausing a package does not cancel publication of an already committed release.
- For changelog review, preview native sections and note types with `status`.
  This does not look up GitHub credits or run a script.
  Check the actual text of an existing release with `release-notes` at the release commit, not a later checkout.
- Use `doctor` to investigate local prerequisites.
  Report unresolved errors and distinguish local checks from publication readiness.

Report the plan and explain unexpected changes.
Do not apply versions, create tags or edit notes during a read-only review.
