"""Check shared configuration rules in the editor schema and the packaged CLI."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parents[2]
REPO = "https://github.com/example/sdk"


class ConfigContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema = json.loads((ROOT / "schema.json").read_text())
        Draft202012Validator.check_schema(schema)
        cls.validator = Draft202012Validator(schema)

    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (self.root / ".changenote").mkdir()
        self.packages = {}
        for name in ("sdk-a", "sdk-b", "web", "api"):
            self.packages[name] = {"path": name, "version_file": "VERSION"}
            (self.root / name).mkdir()
            (self.root / name / "VERSION").write_text("1.2.3\n")
        (self.root / "sdk-a/COPY").write_text("1.2.3\n")

    def check(self, settings, valid):
        config = {"packages": self.packages, **settings}
        with self.subTest(settings=settings):
            errors = [e.message for e in self.validator.iter_errors(config)]
            self.assertEqual(not errors, valid, errors)
            path = self.root / ".changenote/config.json"
            path.write_text(json.dumps(config))
            result = subprocess.run(
                ["cargo", "run", "--locked", "-p", "changenote", "--",
                 "--root", self.root, "status"],
                cwd=ROOT, capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 0 if valid else 1, result.stderr)

    def test_structured_and_incremental_migration(self):
        self.packages["sdk-a"]["additional_version_files"] = ["COPY"]
        self.check({
            "check": {"base_ref": "origin/main", "file_patterns": {
                "include": ["**"], "exclude": ["docs/**"],
            }},
            "release": {"paused_packages": ["api"], "version_groups": [
                {"mode": "fixed", "packages": ["sdk-*"]},
                {"mode": "linked", "packages": ["web", "api"]},
            ]},
            "changelog": {"generator": {"type": "github"}, "source_repository_url": REPO},
        }, True)
        self.check({
            "check": {"base_ref": "main"}, "changed_file_patterns": ["**", "!docs/**"],
            "fixed": [["sdk-*"]], "release": {"paused_packages": ["api"]},
            "changelog": {"generator": "github", "source_repository_url": REPO},
        }, True)
        self.check({
            "base_branch": "main", "check": {"file_patterns": {"include": ["!literal"]}},
            "ignore": [], "release": {"version_groups": []},
            "changelog": {"generator": {"type": "github"}, "source_repository": REPO},
        }, True)
        for generator in ("native", ["node", "script.js"], {"type": "native"},
                          {"type": "script", "command": ["node", "script.js"]}):
            self.check({"changelog": {"generator": generator}}, True)

    def test_duplicate_settings(self):
        for settings in (
            {"base_branch": "main", "check": {"base_ref": "main"}},
            {"changed_file_patterns": ["**"], "check": {"file_patterns": {"include": ["**"]}}},
            {"ignore": [], "release": {"paused_packages": []}},
            {"fixed": [], "release": {"version_groups": []}},
            {"linked": [], "release": {"version_groups": []}},
            {"changelog": {"source_repository": REPO, "source_repository_url": REPO}},
            {"packages": {"sdk-a": {**self.packages["sdk-a"],
                                    "additional_version_files": [], "version_outputs": []}}},
        ):
            self.check(settings, False)

    def test_invalid_values(self):
        self.check({"changelog": [{"type": "native"}]}, False)
        self.check({"changelog": None}, False)
        self.check({"packages": {"sdk-a": ["sdk-a", "VERSION", []]}}, False)
        for check in (None, [], {"base_ref": " "}, {"base_ref": None}, {"extra": True}):
            self.check({"check": check}, False)
        for patterns in ([], {}, {"exclude": ["docs/**"]}, {"include": []},
                         {"include": ["**"], "exclude": None}, {"include": ["**"], "other": []}):
            self.check({"check": {"file_patterns": patterns}}, False)
        for release in (None, [], {"paused_packages": None}, {"version_groups": None}, {"fixed": []}):
            self.check({"release": release}, False)
        for group in (
            ["fixed", ["sdk-*"]], {"mode": "other", "packages": ["sdk-*"]},
            {"mode": 0, "packages": ["sdk-a", "sdk-b"]},
            {"mode": "fixed", "packages": []}, {"mode": "linked", "packages": ["web"]},
            {"mode": "linked", "packages": ["sdk-*", "web"]},
            {"mode": "fixed", "packages": ["sdk-*"], "extra": True},
        ):
            self.check({"release": {"version_groups": [group]}}, False)
        for generator in (
            "github", {"type": "github"}, {"type": "native", "command": ["node"]},
            {"type": 0}, {"type": "native", "command": None}, ["script", ["node"]],
            {"type": "script"}, {"type": "script", "command": []},
            {"type": "script", "command": [" "]}, {"type": "script", "command": ["x", "\0"]},
            {"type": "script", "command": ["x"], "extra": True}, {"type": "other"},
        ):
            self.check({"changelog": {"generator": generator}}, False)
