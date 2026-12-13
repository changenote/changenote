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

Set `"base_branch": "origin/main"` in `.changenote/config.json` to omit `--since` for routine checks.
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

Use `changed_file_patterns` in `.changenote/config.json` to limit which files require notes.
For example, exclude `docs/` and `tests/` within each package:

```json
{
  "changed_file_patterns": ["**", "!docs/**", "!tests/**"]
}
```

Match paths relative to the deepest package directory, with forward slashes.
Include at least one pattern, such as `**` for all files. Prefix exclusions with `!`.
Unlike Git ignore rules, exclusions take priority regardless of pattern order.

Use these patterns for coverage only, not to filter pending releases.
Upgrade CLI and check Action pins together before using this setting.

## GitHub Action report

See the [check Action guide](https://github.com/changenote/action/blob/main/docs/checks.md#github-action-report) for workflow examples, permissions, inputs, reports, and hosted verification limits.
Install a reviewed compatible CLI from `changenote/changenote`, not from a contributor PR.
CLI and Action pins identify different repositories; do not reuse one repository's SHA for the other.
