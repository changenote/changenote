# Check PR notes

Choose a coverage rule for committed PR changes. The CLI defaults to `pr`; the [check Action](https://github.com/changenote/action/blob/main/docs/checks.md) defaults to `package`.
For a short option reference, see [`check`](commands.md#check).

## CLI check

Run from the Git repository root with a clean working tree.
Make sure the base ref and enough history to find a merge base with `HEAD` are available locally.

```sh
changenote check --since origin/main
changenote check --since origin/main --coverage package
changenote check --since origin/main --skip-release --reason "Documentation only"
```

Set `check.base_ref` in `.changenote/config.json` to omit `--since` for routine checks. See the [example below](#file-patterns-for-note-checks).
Use `--since` to override that ref for one check. Set the Release PR and publication targets separately in the Action inputs.

For package changes since the merge base:

- Use `--coverage pr` if one new, modified, or renamed note in `HEAD` is enough for all changed packages.
- Use `--coverage package` to require a direct assignment for each changed package in a changed note.
    - One note can cover several packages. Do not rely on fixed-group propagation.

For documentation-only or test-only changes inside packages, use a reviewed exemption with `--skip-release` and a nonempty `--reason`.
An exemption waives missing coverage, not validation.

In CI, check for a JSON report when the command exits with code 1.
If there is no report, inspect the error before treating it as missing coverage.
Check `uncovered_packages` in package mode even if the PR has an exemption.

A consumer CI job can use the following steps. Replace the SHA with a reviewed compatible CLI revision. Exempt PRs must use an explicit repository review policy; this job does not infer exemptions.

```yaml
permissions:
  contents: read
steps:
  - uses: actions/checkout@v7
    with:
      fetch-depth: 0
      persist-credentials: false
  - uses: dtolnay/rust-toolchain@stable
  - name: Install changenote
    run: cargo install --git https://github.com/changenote/changenote --rev <full-cli-commit-sha> --locked
  - name: Check notes
    env:
      BASE_BRANCH: ${{ github.base_ref }}
    run: changenote check --since "refs/remotes/origin/$BASE_BRANCH"
```

Use this job for `pull_request` events. Checkout must contain `refs/remotes/origin/<base branch>` and a clean tree. Branch names enter the shell through an environment variable, not inline expression substitution.

For tested, isolated fixtures, see [changenote/example](https://github.com/changenote/example). Use its pinned CLI revision; released binaries can have different features.

## File patterns for note checks

Use `check.file_patterns` to limit which files require notes.
For example, add this `check` object beside `packages` to compare against `origin/main` and exclude `docs/` and `tests/` in each package:

```json
{
  "check": {
    "base_ref": "origin/main",
    "file_patterns": {
      "include": ["**"],
      "exclude": ["docs/**", "tests/**"]
    }
  }
}
```

By default, checks cover all package files. These patterns affect coverage only, not pending releases.

- Use glob patterns relative to the deepest package directory. Separate path components with forward slashes.
- Supply a nonempty `include` array. The `exclude` array is optional.
- Exclusions take priority regardless of pattern order. A leading `!` is literal in both arrays.

With [older tooling](configuration.md#migrate-to-structured-settings), use `base_branch` and `changed_file_patterns` at the top level.
The equivalent legacy patterns are `["**", "!docs/**", "!tests/**"]`.
When moving an exclusion to `exclude`, remove exactly one leading `!`. For example, `"!!draft/**"` becomes `"!draft/**"`.

## GitHub Action report

See the [check Action guide](https://github.com/changenote/action/blob/main/docs/checks.md#github-action-report) for workflow examples, permissions, inputs, reports, and hosted verification limits.
Install a reviewed compatible CLI from `changenote/changenote`, not from a contributor PR.
CLI and Action pins identify different repositories; do not reuse one repository's SHA for the other.
