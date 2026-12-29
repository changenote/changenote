"""Check CLI workflow permissions, release selection, and distribution gates."""

import re
import tomllib
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[2]
ACTION_REVISION = "ea79339c2c4d70b5be81251aea922b487c6b496c"
ACTION_MANAGE_PR = "changenote/action/manage-pr@" + ACTION_REVISION
ACTION_INSPECT = "changenote/action/inspect@" + ACTION_REVISION
ACTION_PUBLISH = "changenote/action/publish@" + ACTION_REVISION


def read_yaml(path):
    return yaml.load(path.read_text(), Loader=yaml.BaseLoader)


class Metadata(unittest.TestCase):
    def test_workflow_action_pins_and_credentials(self):
        for path in (ROOT / ".github/workflows").glob("*.yml"):
            for job in read_yaml(path)["jobs"].values():
                for step in job.get("steps", []):
                    uses = step.get("uses")
                    if not uses:
                        continue
                    with self.subTest(workflow=path.name, action=uses):
                        self.assertRegex(uses, r"^[^@]+@[0-9a-f]{40}$")
                        if uses.startswith("actions/checkout@"):
                            self.assertEqual(step["with"]["persist-credentials"], "false")

    def test_workflows_name_every_job(self):
        for path in (ROOT / ".github/workflows").glob("*.yml"):
            workflow = read_yaml(path)
            self.assertTrue(workflow.get("name"))
            for name, job in workflow["jobs"].items():
                with self.subTest(workflow=path.name, job=name):
                    self.assertTrue(job.get("name"))
                    if path.name == "ci.yml":
                        # Preserve existing check names for branch protection.
                        self.assertEqual(job["name"], name)

    def test_ci_and_docs_concurrency(self):
        ci = read_yaml(ROOT / ".github/workflows/ci.yml")
        self.assertEqual(ci["concurrency"], {
            "group": "${{ github.workflow }}-${{ github.ref }}",
            "cancel-in-progress": "true",
        })
        docs = read_yaml(ROOT / ".github/workflows/docs.yml")
        self.assertEqual(docs["concurrency"], {
            "group": "github-pages", "cancel-in-progress": "false",
        })

    def test_docs_limits_deployment_permissions_to_the_job(self):
        docs = read_yaml(ROOT / ".github/workflows/docs.yml")
        self.assertEqual(docs["permissions"], {"contents": "read"})
        self.assertNotIn("permissions", docs["jobs"]["build"])
        self.assertEqual(docs["jobs"]["deploy"]["permissions"], {
            "pages": "write", "id-token": "write",
        })

    def test_docs_reuses_the_build_artifact_on_deploy_retries(self):
        jobs = read_yaml(ROOT / ".github/workflows/docs.yml")["jobs"]
        build = jobs["build"]
        deploy = jobs["deploy"]
        self.assertEqual(deploy["needs"], "build")
        self.assertEqual(
            build["env"]["PAGES_ARTIFACT"], "github-pages-${{ github.run_attempt }}"
        )
        self.assertEqual(build["outputs"]["artifact_name"], "${{ env.PAGES_ARTIFACT }}")
        uploads = [
            (job, step["with"]["name"])
            for job, config in jobs.items()
            for step in config["steps"]
            if step.get("uses", "").startswith("actions/upload-pages-artifact@")
        ]
        self.assertEqual(uploads, [("build", build["outputs"]["artifact_name"])])
        deployments = [
            step["with"]["artifact_name"]
            for step in deploy["steps"]
            if step.get("uses", "").startswith("actions/deploy-pages@")
        ]
        self.assertEqual(deployments, ["${{ needs.build.outputs.artifact_name }}"])

    def test_linux_jobs_install_stable_rust_with_rustup(self):
        for workflow, names in (
            ("ci.yml", ("python", "check")),
            ("release.yml", ("release", "publish", "crates-io")),
        ):
            jobs = read_yaml(ROOT / ".github/workflows" / workflow)["jobs"]
            for name in names:
                with self.subTest(workflow=workflow, job=name):
                    steps = jobs[name]["steps"]
                    setup = next(
                        step for step in steps
                        if step.get("name") == "Set up Rust"
                    )
                    self.assertIn(
                        "rustup toolchain install stable --profile minimal",
                        setup["run"],
                    )
                    self.assertIn("rustup default stable", setup["run"])
                    if workflow == "ci.yml" and name == "check":
                        self.assertIn(
                            "rustup component add rustfmt clippy", setup["run"]
                        )
                    for step in steps:
                        self.assertFalse(step.get("uses", "").startswith(
                            "dtolnay/rust-toolchain@"
                        ))
                        if "cargo " in step.get("run", ""):
                            self.assertLess(steps.index(setup), steps.index(step))

    def test_dependabot_cooldowns(self):
        updates = read_yaml(ROOT / ".github/dependabot.yml")["updates"]
        self.assertEqual(
            {update["package-ecosystem"] for update in updates},
            {"github-actions", "cargo", "uv"},
        )
        for update in updates:
            with self.subTest(ecosystem=update["package-ecosystem"]):
                self.assertGreaterEqual(int(update["cooldown"]["default-days"]), 7)

    def test_public_actions_and_local_cli_builds(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]
        self.assertNotIn("preview", jobs)  # Preview must run before writes in the publication job.
        references = []
        for name in ("release", "publish"):
            steps = jobs[name]["steps"]
            self.assertEqual(steps[0]["with"]["ref"], "${{ github.sha }}")
            build = next(step for step in steps if step.get("name") == "Test and build")
            self.assertIn("cargo test --locked", build["run"])
            self.assertIn("cargo build --locked --release", build["run"])
            self.assertIn('echo "$GITHUB_WORKSPACE/target/release" >> "$GITHUB_PATH"', build["run"])
            for step in steps:
                uses = step.get("uses", "")
                if uses not in {ACTION_MANAGE_PR, ACTION_INSPECT, ACTION_PUBLISH}:
                    continue
                references.append(uses)
                self.assertLess(steps.index(build), steps.index(step))
                self.assertEqual(step["with"]["base-branch"], "main")
                self.assertEqual(step["with"]["cli-path"], "${{ github.workspace }}/target/release/changenote")
                expected_inputs = {"base-branch", "cli-path"}
                if uses == ACTION_MANAGE_PR:
                    expected_inputs.add("github-token")
                    self.assertEqual(step["with"].get("github-token"), "${{ secrets.PAT_TOKEN }}")
                elif uses == ACTION_PUBLISH:
                    expected_inputs.add("expected-release-commit")
                self.assertEqual(set(step["with"]), expected_inputs)
        self.assertEqual(references, [ACTION_MANAGE_PR, ACTION_INSPECT, ACTION_PUBLISH])
        workflow = (ROOT / ".github/workflows/release.yml").read_text()
        self.assertEqual(workflow.count("secrets.PAT_TOKEN"), 1)
        self.assertNotIn("scripts/action/", workflow)
        self.assertNotIn("uses: $/", workflow)
        self.assertNotIn("changenote/action/release@", workflow)
        route = next(step for step in jobs["route"]["steps"] if step.get("id") == "route")
        self.assertEqual(route["run"], "uv run --no-project python scripts/route-release.py")

    def test_ci_keeps_cli_gates_and_checks_the_built_wheel_with_pinned_action_tests(self):
        jobs = read_yaml(ROOT / ".github/workflows/ci.yml")["jobs"]
        self.assertEqual(set(jobs), {"workflows", "python", "check"})
        runs = "\n".join(step.get("run", "") for step in jobs["workflows"]["steps"])
        for suite in ("workflows", "publication", "python_release"):
            self.assertIn(f"python -m unittest discover -s tests/{suite} -v", runs)
        self.assertIn("--with pyyaml", runs)
        lint = next(step for step in jobs["workflows"]["steps"] if step.get("name") == "Check workflows")
        self.assertIn("actionlint@v1.7.11", lint["run"])
        self.assertIn('"$(go env GOPATH)/bin/actionlint"', lint["run"])
        self.assertNotIn("-ignore", lint["run"])
        ci = (ROOT / ".github/workflows/ci.yml").read_text()
        for removed in ("scripts/action/", "shellcheck"):
            self.assertNotIn(removed, ci)
        compatibility = next(step for step in jobs["python"]["steps"] if step.get("name") == "Check out compatible Action tests")
        self.assertEqual(compatibility["with"]["repository"], "changenote/action")
        self.assertEqual(compatibility["with"]["ref"], ACTION_REVISION)
        self.assertEqual(compatibility["with"]["persist-credentials"], "false")
        run = next(step for step in jobs["python"]["steps"] if step.get("name") == "Verify Action compatibility with the built wheel")
        self.assertEqual(run["working-directory"], compatibility["with"]["path"])
        self.assertIn("--no-index --find-links", run["run"])
        for suite in ("actions", "action_metadata"):
            self.assertIn(f"python -m unittest discover -s tests/{suite} -v", run["run"])
        rust = [step.get("run") for step in jobs["check"]["steps"]]
        for gate in (
            "cargo fmt --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "cargo run --locked -p changenote -- status",
        ):
            self.assertIn(gate, rust)
        archive = next(step for step in jobs["check"]["steps"] if step.get("name") == "Check crate archive")
        self.assertIn("uv run --no-project python scripts/package_crate.py package --locked -p changenote", archive["run"])
        self.assertIn("tar -xzf target/package/changenote-*.crate", archive["run"])
        self.assertIn('cargo test --locked --manifest-path "$archive"/changenote-*/Cargo.toml', archive["run"])
        distribution = [step.get("run") for step in jobs["python"]["steps"]]
        for gate in (
            "uv sync --locked",
            "uv run --locked python -m unittest discover -s python/tests",
            "uv build --out-dir dist/python-binary",
            "uv run --no-project python scripts/check_python_sdist.py dist/python-binary/*.tar.gz",
            "uvx --isolated --no-index --find-links dist/python-binary changenote --help",
        ):
            self.assertIn(gate, distribution)

    def test_build_preparation_uses_verified_commit_and_package_metadata(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]
        self.assertEqual(jobs["publish"]["outputs"]["releases"], "${{ steps.publish.outputs.releases }}")
        for name in ("crates-io", "wheels"):
            prepare = next(step for step in jobs[name]["steps"] if step.get("name") == "Set release build version")
            self.assertEqual(prepare["env"], {
                "EXPECTED_RELEASE_COMMIT": "${{ needs.publish.outputs.release-commit }}",
                "CHANGENOTE_RELEASES": "${{ needs.publish.outputs.releases }}",
            })
            self.assertIn("workflow/scripts/prepare-python-release.py source", prepare["run"])

    def test_ci_checks_source_archive_with_release_builder(self):
        ci = read_yaml(ROOT / ".github/workflows/ci.yml")["jobs"]["python"]
        release = read_yaml(ROOT / ".github/workflows/release.yml")
        release_build = next(
            step for step in release["jobs"]["wheels"]["steps"]
            if step.get("name") == "Build source archive"
        )
        steps = ci["steps"]
        builds = [
            step for step in steps
            if step.get("name") == "Build release source archive"
        ]
        self.assertEqual(
            len(builds), 1, "CI must test the release source archive builder"
        )
        build = builds[0]
        self.assertEqual(build["uses"], release_build["uses"])
        self.assertEqual(
            build["with"]["maturin-version"],
            release_build["with"]["maturin-version"],
            "CI and release must use the same source archive builder version",
        )
        self.assertRegex(
            build["with"]["maturin-version"], r"^v[0-9]+\.[0-9]+\.[0-9]+$"
        )
        self.assertEqual(build["with"]["command"], "sdist")
        self.assertEqual(build["with"]["args"], "--out dist/python-release")
        checks = [
            step for step in steps
            if step.get("name") == "Check release source archive"
        ]
        self.assertEqual(len(checks), 1)
        check = checks[0]
        self.assertEqual(
            check["run"],
            "uv run --no-project python scripts/check_python_sdist.py "
            "dist/python-release/*.tar.gz",
        )
        self.assertLess(steps.index(build), steps.index(check))
        self.assertNotIn("continue-on-error", ci)
        for step in (build, check):
            self.assertNotIn("if", step)
            self.assertNotIn("continue-on-error", step)

    def test_changelog_fixture_newlines_are_preserved(self):
        config = tomllib.loads((ROOT / "prek.toml").read_text())
        hook = next(
            hook for repo in config["repos"] for hook in repo["hooks"]
            if hook["id"] == "end-of-file-fixer"
        )
        exclusion = re.compile(hook["exclude"])
        fixtures = list((ROOT / "crates/changenote-cli/tests/e2e/fixtures/planning").glob(
            "*/expected-*-CHANGELOG.md"
        ))
        self.assertTrue(fixtures)
        for fixture in fixtures:
            with self.subTest(fixture=fixture.name):
                self.assertRegex(fixture.relative_to(ROOT).as_posix(), exclusion)
                self.assertTrue(fixture.read_bytes().endswith(b"\n\n"))
        for path in ("README.md", "crates/changenote/README.md",
                     "crates/changenote-cli/tests/e2e/fixtures/planning/provenance/fixture/.changenote/a.md"):
            self.assertIsNone(exclusion.search(path))
        self.assertIn(
            "crates/changenote-cli/tests/e2e/fixtures/planning/**/expected-*-CHANGELOG.md -text whitespace=-blank-at-eof",
            (ROOT / ".gitattributes").read_text(),
        )

    def test_triggers_concurrency_and_permissions(self):
        workflow = read_yaml(ROOT / ".github/workflows/release.yml")
        self.assertFalse((ROOT / ".github/workflows/release-pr.yml").exists())
        self.assertEqual(workflow["name"], "Release")
        # Routing must run for every event. PR updates must not replace a queued publication.
        self.assertNotIn("concurrency", workflow)
        self.assertNotIn("concurrency", workflow["jobs"]["route"])
        # Only routing may omit concurrency: every event must be processed.
        self.assertEqual(
            {name for name, job in workflow["jobs"].items()
             if "concurrency" not in job},
            {"route"},
        )
        self.assertEqual(workflow["jobs"]["release"]["concurrency"], {
            "group": "changenote-release-pr-main", "cancel-in-progress": "false",
        })
        self.assertEqual(workflow["jobs"]["publish"]["concurrency"], {
            "group": "changenote-publication-main", "cancel-in-progress": "false",
        })
        self.assertEqual(workflow["permissions"], {"contents": "read"})
        self.assertNotIn("permissions", workflow["jobs"]["release"])
        self.assertEqual(workflow["jobs"]["publish"]["permissions"], {"contents": "write"})
        # PR-management failure must not cancel independent publication.
        self.assertEqual(workflow["jobs"]["publish"]["needs"], "route")
        self.assertIn("!cancelled()", workflow["jobs"]["publish"]["if"])
        self.assertEqual(workflow["jobs"]["route"]["permissions"], {"contents": "read", "pull-requests": "read"})
        route_checkout = workflow["jobs"]["route"]["steps"][0]["with"]
        self.assertEqual(route_checkout["fetch-depth"], "0")
        self.assertEqual(route_checkout["persist-credentials"], "false")
        operation = workflow["on"]["workflow_dispatch"]["inputs"]["operation"]
        self.assertEqual(operation["default"], "manage-pr")
        self.assertEqual(operation["options"], ["manage-pr", "retry-publication"])
        self.assertEqual(set(workflow["on"]), {"push", "workflow_dispatch"})
        self.assertEqual(workflow["on"]["push"]["branches"], ["main"])
        self.assertEqual(
            workflow["jobs"]["release"]["if"], "github.ref == 'refs/heads/main' && needs.route.outputs.manage-pr == 'true'"
        )
        for name in ("release", "publish", "crates-io", "wheels"):
            job = workflow["jobs"][name]
            self.assertEqual(job["steps"][0]["with"]["persist-credentials"], "false")
        self.assertEqual(workflow["jobs"]["release"]["steps"][-1]["uses"], ACTION_MANAGE_PR)

    def test_wheel_and_pypi_concurrency_keeps_releases_independent(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]
        self.assertEqual(jobs["wheels"]["concurrency"], {
            "group": (
                "changenote-wheels-${{ needs.publish.outputs.release-commit }}"
                "-${{ matrix.target }}"
            ),
            "cancel-in-progress": "false",
        })
        self.assertEqual(jobs["pypi"]["concurrency"], {
            "group": "changenote-pypi-${{ needs.publish.outputs.release-commit }}",
            "cancel-in-progress": "false",
        })
        targets = [
            entry["target"]
            for entry in jobs["wheels"]["strategy"]["matrix"]["include"]
        ]
        groups = set()
        for commit in ("a" * 40, "b" * 40):
            for target in targets:
                group = jobs["wheels"]["concurrency"]["group"]
                group = group.replace(
                    "${{ needs.publish.outputs.release-commit }}", commit
                ).replace("${{ matrix.target }}", target)
                self.assertNotIn(group, groups)
                groups.add(group)

    def test_publication_checks_route_then_preview_before_writes(self):
        steps = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]["publish"]["steps"]
        preview, check, publish = steps[-3:]
        self.assertEqual(preview["uses"], ACTION_INSPECT)
        self.assertEqual(preview["id"], "preview")
        self.assertEqual(check["env"], {
            "EXPECTED_RELEASE_COMMIT": "${{ needs.route.outputs.release-commit }}",
            "PREVIEW_RELEASE_COMMIT": "${{ steps.preview.outputs.release-commit }}",
            "PREVIEW_READY": "${{ steps.preview.outputs.ready }}",
        })
        self.assertEqual(check["run"], "uv run --no-project python scripts/route-release.py check-preview")
        self.assertNotIn("continue-on-error", check)
        self.assertNotIn("if", check)
        self.assertEqual(publish["uses"], ACTION_PUBLISH)
        self.assertEqual(publish["id"], "publish")
        self.assertEqual(publish["with"]["expected-release-commit"], "${{ steps.preview.outputs.release-commit }}")
        # Empty expected commits disable the public guard. Do not call it for no batch.
        self.assertEqual(publish["if"], "steps.preview.outputs.release-commit != ''")
        for commit, selected in (("", False), ("a" * 40, True)):
            condition = publish["if"].replace("steps.preview.outputs.release-commit", repr(commit))
            self.assertEqual(eval(condition, {"__builtins__": {}}), selected)

    def test_pypi_builds_validated_commit_and_retries(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]
        self.assertEqual(
            jobs["publish"]["outputs"]["release-commit"],
            "${{ steps.publish.outputs.release-commit }}",
        )
        wheels = jobs["wheels"]
        self.assertEqual(wheels["needs"], "publish")
        self.assertIn("needs.publish.result == 'success'", wheels["if"])
        self.assertIn("needs.publish.outputs.release-commit != ''", wheels["if"])
        self.assertNotIn("outputs.published", wheels["if"])
        self.assertEqual(
            wheels["steps"][0]["with"]["ref"],
            "${{ needs.publish.outputs.release-commit }}",
        )
        self.assertEqual(wheels["steps"][0]["with"]["path"], "source")
        self.assertEqual(wheels["steps"][1]["with"]["path"], "workflow")
        self.assertNotIn("ref", wheels["steps"][1]["with"])
        targets = {entry["target"] for entry in wheels["strategy"]["matrix"]["include"]}
        self.assertEqual(
            targets,
            {
                "x86_64-unknown-linux-gnu",
                "aarch64-unknown-linux-gnu",
                "x86_64-apple-darwin",
                "aarch64-apple-darwin",
                "x86_64-pc-windows-msvc",
            },
        )
        build = next(step for step in wheels["steps"] if step.get("name") == "Build wheel")
        self.assertTrue(build["uses"].startswith("PyO3/maturin-action@"))
        self.assertEqual(build["with"]["manylinux"], "2_17")
        self.assertIn("--locked", build["with"]["args"])
        self.assertIn("--compatibility pypi", build["with"]["args"])
        sdist = next(step for step in wheels["steps"] if step.get("name") == "Build source archive")
        self.assertEqual(sdist["if"], "matrix.target == 'x86_64-unknown-linux-gnu'")
        self.assertEqual(sdist["with"]["command"], "sdist")
        self.assertEqual(sdist["with"]["maturin-version"], "v1.16.0")
        check_sdist = next(step for step in wheels["steps"] if step.get("name") == "Check source archive")
        self.assertEqual(check_sdist["if"], sdist["if"])
        self.assertEqual(check_sdist["shell"], "bash")
        self.assertEqual(check_sdist["run"],
                         "uv run --no-project python workflow/scripts/check_python_sdist.py source/dist/*.tar.gz")
        self.assertLess(wheels["steps"].index(sdist), wheels["steps"].index(check_sdist))
        self.assertLess(wheels["steps"].index(check_sdist), len(wheels["steps"]) - 1)
        prepare_dist = next(step for step in wheels["steps"] if step.get("name") == "Create distribution directory")
        self.assertEqual(prepare_dist["shell"], "bash")
        self.assertEqual(prepare_dist["run"], "mkdir -p source/dist")
        self.assertLess(wheels["steps"].index(prepare_dist), wheels["steps"].index(build))
        self.assertLess(wheels["steps"].index(prepare_dist), wheels["steps"].index(sdist))
        prepare = next(step for step in wheels["steps"] if step.get("name") == "Set release build version")
        self.assertEqual(prepare["id"], "prepare")
        self.assertIn("workflow/scripts/prepare-python-release.py source", prepare["run"])
        self.assertIn('echo "version=$version" >> "$GITHUB_OUTPUT"', prepare["run"])
        check = next(step for step in wheels["steps"] if step.get("name") == "Check installed wheel version")
        self.assertEqual(check["env"]["EXPECTED_VERSION"], "${{ steps.prepare.outputs.version }}")
        self.assertIn('test "$actual" = "changenote $EXPECTED_VERSION"', check["run"])
        self.assertNotIn("< VERSION", check["run"])
        pypi = jobs["pypi"]
        self.assertEqual(pypi["needs"], ["publish", "wheels"])
        self.assertIn("needs.wheels.result == 'success'", pypi["if"])
        self.assertEqual(pypi["permissions"], {"contents": "read", "id-token": "write"})
        self.assertEqual(pypi["environment"]["name"], "pypi")
        self.assertEqual(pypi["steps"][0]["with"]["pattern"], "python-*")
        upload = pypi["steps"][-1]
        self.assertNotIn("env", upload)
        self.assertNotIn("PYPI_TOKEN", (ROOT / ".github/workflows/release.yml").read_text())
        command = upload["run"]
        self.assertIn("uv publish --trusted-publishing always", command)
        self.assertIn("--check-url https://pypi.org/simple/", command)

    def test_macos_wheels_use_supported_native_runners(self):
        wheels = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]["wheels"]
        runners = {
            entry["target"]: entry["runner"]
            for entry in wheels["strategy"]["matrix"]["include"]
            if entry["target"].endswith("-apple-darwin")
        }
        self.assertEqual(runners, {
            "x86_64-apple-darwin": "macos-15-intel",
            "aarch64-apple-darwin": "macos-15",
        })
        self.assertEqual(wheels["runs-on"], "${{ matrix.runner }}")

    def test_crates_io_uses_validated_commit_and_retries(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]
        crate = jobs["crates-io"]
        self.assertEqual(crate["needs"], "publish")
        self.assertIn("needs.publish.result == 'success'", crate["if"])
        self.assertIn("needs.publish.outputs.release-commit != ''", crate["if"])
        self.assertNotIn("outputs.published", crate["if"])
        self.assertEqual(crate["permissions"], {"contents": "read", "id-token": "write"})
        for name, job in jobs.items():
            if name not in {"crates-io", "pypi"}:
                self.assertNotIn("id-token", job.get("permissions", {}))
        self.assertEqual(crate["concurrency"], {
            "group": "changenote-crates-io-main", "cancel-in-progress": "false",
        })
        self.assertEqual(crate["environment"], {
            "name": "crates-io", "url": "https://crates.io/crates/changenote",
        })
        source, workflow = crate["steps"][:2]
        self.assertEqual(source["with"]["ref"], "${{ needs.publish.outputs.release-commit }}")
        self.assertEqual(source["with"]["path"], "source")
        self.assertEqual(workflow["with"]["path"], "workflow")
        self.assertNotIn("ref", workflow["with"])
        self.assertEqual(workflow["with"]["persist-credentials"], "false")
        prepare = next(step for step in crate["steps"] if step.get("id") == "prepare")
        self.assertIn("workflow/scripts/prepare-python-release.py source", prepare["run"])
        self.assertIn('echo "version=$version" >> "$GITHUB_OUTPUT"', prepare["run"])
        auth = next(step for step in crate["steps"] if step.get("id") == "auth")
        self.assertRegex(auth["uses"], r"^rust-lang/crates-io-auth-action@[0-9a-f]{40}$")
        self.assertNotIn("continue-on-error", auth)
        self.assertLess(crate["steps"].index(prepare), crate["steps"].index(auth))
        upload = crate["steps"][-1]
        self.assertLess(crate["steps"].index(auth), len(crate["steps"]) - 1)
        self.assertNotIn("if", upload)
        self.assertEqual(upload["working-directory"], "source")
        self.assertEqual(upload["env"], {
            "CARGO_REGISTRY_TOKEN": "${{ steps.auth.outputs.token }}",
            "RELEASE_VERSION": "${{ steps.prepare.outputs.version }}",
        })
        self.assertEqual(
            upload["run"],
            'uv run --no-project python ../workflow/scripts/publish-crate.py . "$RELEASE_VERSION"',
        )

    def test_job_conditions_execute_routing_and_failure_cases(self):
        jobs = read_yaml(ROOT / ".github/workflows/release.yml")["jobs"]

        def enabled(job, values, cancelled=False):
            condition = jobs[job]["if"].removeprefix("${{").removesuffix("}}").strip()
            condition = condition.replace("!cancelled()", str(not cancelled))
            condition = condition.replace("&&", " and ").replace("||", " or ")
            condition = re.sub(r"(?:github|needs)\.[\w.-]+", lambda match: repr(values[match[0]]), condition)
            return eval(condition, {"__builtins__": {}})

        values = {
            "github.ref": "refs/heads/main",
            "needs.route.result": "success",
            "needs.route.outputs.manage-pr": "true",
            "needs.route.outputs.publish": "false",
            "needs.publish.result": "skipped",
            "needs.publish.outputs.release-commit": "",
            "needs.wheels.result": "skipped",
        }
        self.assertTrue(enabled("release", values))
        for job in ("publish", "crates-io", "wheels", "pypi"):
            self.assertFalse(enabled(job, values))
        # Explicit retry skips PR management. Publication need not create new tags.
        values.update({"needs.route.outputs.manage-pr": "false", "needs.route.outputs.publish": "true"})
        self.assertFalse(enabled("release", values))
        self.assertTrue(enabled("publish", values))
        values.update({"needs.publish.result": "success", "needs.publish.outputs.release-commit": "validated", "needs.wheels.result": "success"})
        for job in ("publish", "crates-io", "wheels", "pypi"):
            self.assertTrue(enabled(job, values))
            self.assertFalse(enabled(job, values, cancelled=True))
        for result in ("failure", "cancelled", "skipped"):
            self.assertFalse(enabled("publish", dict(values, **{"needs.route.result": result})))
            self.assertFalse(enabled("crates-io", dict(values, **{"needs.publish.result": result})))
            self.assertFalse(enabled("wheels", dict(values, **{"needs.publish.result": result})))
            self.assertFalse(enabled("pypi", dict(values, **{"needs.wheels.result": result})))
        self.assertFalse(enabled("crates-io", dict(values, **{"needs.publish.outputs.release-commit": ""})))
        self.assertFalse(enabled("wheels", dict(values, **{"needs.publish.outputs.release-commit": ""})))
        # A PyPI build failure must not prevent independent crates.io recovery.
        self.assertTrue(enabled("crates-io", dict(values, **{"needs.wheels.result": "failure"})))
        self.assertNotIn("needs.release.result", jobs["publish"]["if"])
        off_main = dict(values, **{"github.ref": "refs/heads/other"})
        self.assertFalse(enabled("release", off_main))
        self.assertFalse(enabled("publish", off_main))


if __name__ == "__main__":
    unittest.main()
