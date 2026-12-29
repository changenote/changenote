---
changenote: minor
---

Use a literal package version such as `version := v!"1.2.3"` in `lakefile.lean` as the release version source or an additional output. Changenote does not run Lean or Lake. Updates to `lakefile.toml` now keep the original line endings.

If you stored a plain-text version in a file named `lakefile.lean`, rename it to `VERSION` and update the path in your configuration.
