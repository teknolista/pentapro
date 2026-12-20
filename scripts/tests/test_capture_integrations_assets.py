"""CLI and safety controls for scripts/capture_integrations_assets.py."""

from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "capture_integrations_assets.py"
PINNED = "288182470c89874d098609396b98ce129ff4d4ab"

FAKE_NODE = """#!/bin/sh
if [ "$1" = "--version" ]; then
  printf '%s\\n' 'v20.0.0-fixture'
  exit 0
fi
if [ "${FAKE_NODE_FAIL:-0}" = "1" ]; then
  printf '%s\\n' 'synthetic capture failure' >&2
  exit 1
fi
cat <<'JSON'
{"commit":"PINNED","skillNames":["openspec"],"retired":[],"aliases":{"codex":"codex"},"tools":[{"value":"codex"}],"adapters":[],"currentCommands":{},"skillTemplates":[],"configTemplate":"schema: spec-driven\\n","copilot":{"setupSteps":"steps\\n","agent":"agent\\n"}}
JSON
"""

FAKE_GIT = """#!/bin/sh
if [ "$1" = "-C" ] && [ "$3" = "rev-parse" ] && [ "$4" = "HEAD" ]; then
  printf '%s\\n' "${FAKE_ORACLE_SHA:-PINNED}"
  exit 0
fi
exit 1
"""


class CaptureIntegrationsAssetsCli(unittest.TestCase):
    def setUp(self):
        self._temp = tempfile.TemporaryDirectory()
        self.addCleanup(self._temp.cleanup)
        self.root = Path(self._temp.name)
        self.fakebin = self.root / "fakebin"
        self.fakebin.mkdir()
        (self.fakebin / "node").write_text(FAKE_NODE.replace("PINNED", PINNED), encoding="utf-8")
        (self.fakebin / "git").write_text(FAKE_GIT.replace("PINNED", PINNED), encoding="utf-8")
        (self.fakebin / "node").chmod(0o755)
        (self.fakebin / "git").chmod(0o755)
        self.oracle = self.root / "oracle"
        (self.oracle / "dist" / "core").mkdir(parents=True)
        (self.oracle / "dist" / "core" / "config.js").write_text("// fixture\n", encoding="utf-8")
        (self.oracle / "skills" / "openspec").mkdir(parents=True)
        (self.oracle / "skills" / "openspec" / "SKILL.md").write_text("# Fixture skill\n", encoding="utf-8")
        (self.oracle / "schemas" / "spec-driven").mkdir(parents=True)
        (self.oracle / "schemas" / "spec-driven" / "schema.yaml").write_text("name: fixture\n", encoding="utf-8")
        shared = self.oracle / "src" / "core" / "shared"
        shared.mkdir(parents=True)
        (shared / "released-generated-fingerprints.ts").write_text(
            "export const RELEASED_GENERATED_FINGERPRINTS = [\n  'fp-one',\n];\n"
            "export const RELEASED_GENERATED_PATHS = [\n  'path/one',\n];\n",
            encoding="utf-8",
        )
        (self.oracle / "package.json").write_text(
            json.dumps({"name": "openspec", "version": "2.4.1"}), encoding="utf-8"
        )

    def assert_no_staging_leftovers(self):
        leftovers = [path.name for path in self.root.iterdir() if path.name.startswith(".assets.capture-")]
        self.assertEqual(leftovers, [], "staging directories must be removed on every path")

    def invoke(self, out, record=None, env_extra=None):
        env = dict(os.environ)
        env["PATH"] = f"{self.fakebin}:{env.get('PATH', '')}"
        env["FAKE_ORACLE_SHA"] = PINNED
        if env_extra:
            env.update(env_extra)
        argv = [
            sys.executable,
            str(SCRIPT),
            "--oracle",
            str(self.oracle),
            "--out",
            str(out),
        ]
        if record is not None:
            argv.extend(["--record", str(record)])
        return subprocess.run(argv, capture_output=True, text=True, env=env)

    def test_help_exits_zero_and_names_both_inputs(self):
        result = subprocess.run(
            [sys.executable, str(SCRIPT), "--help"],
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--oracle", result.stdout)
        self.assertIn("--out", result.stdout)

    def test_missing_oracle_is_refused_before_touching_the_output(self):
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp) / "assets"
            result = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
                    "--oracle",
                    str(Path(temp) / "missing-oracle"),
                    "--out",
                    str(out),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn("oracle build missing", result.stderr)
            self.assertFalse(out.exists(), "refusal must not create the output tree")

    def test_wrong_commit_is_refused_without_record_before_touching_output(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        result = self.invoke(out, env_extra={"FAKE_ORACLE_SHA": "0" * 40})
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("is not", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")

    def test_wrong_commit_is_refused_with_record_before_touching_output(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        record = self.root / "record.json"
        result = self.invoke(out, record=record, env_extra={"FAKE_ORACLE_SHA": "f" * 40})
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("is not", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")
        self.assertFalse(record.exists())
        self.assert_no_staging_leftovers()

    def test_node_capture_failure_preserves_existing_output(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        result = self.invoke(out, env_extra={"FAKE_NODE_FAIL": "1"})
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("oracle capture failed", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")

    def test_staging_failure_after_capture_preserves_existing_output(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        (self.oracle / "src" / "core" / "shared" / "released-generated-fingerprints.ts").unlink()
        result = self.invoke(out)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("capture staging failed", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")
        self.assert_no_staging_leftovers()

    def test_symlink_in_oracle_dist_is_refused_cleanly_with_record(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        record = self.root / "record.json"
        (self.oracle / "dist" / "ambiguous-link").symlink_to(self.oracle / "dist" / "core" / "config.js")
        result = self.invoke(out, record=record)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("capture staging failed", result.stderr)
        self.assertIn("symlink in oracle build", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")
        self.assertFalse(record.exists())
        self.assert_no_staging_leftovers()

    def test_record_write_failure_without_prior_output_removes_tree(self):
        out = self.root / "assets"
        record = self.root / "record-as-directory"
        record.mkdir()
        result = self.invoke(out, record=record)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("failed to publish capture output", result.stderr)
        self.assertFalse(out.exists())
        self.assert_no_staging_leftovers()

    def test_record_write_failure_restores_existing_output(self):
        out = self.root / "assets"
        out.mkdir()
        marker = out / "keep.txt"
        marker.write_text("preserve\n", encoding="utf-8")
        record = self.root / "record-as-directory"
        record.mkdir()
        result = self.invoke(out, record=record)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("failed to publish capture output", result.stderr)
        self.assertEqual(marker.read_text(encoding="utf-8"), "preserve\n")
        self.assertEqual(sorted(path.name for path in out.iterdir()), ["keep.txt"])
        self.assert_no_staging_leftovers()

    def test_valid_capture_writes_tree_and_records_identity(self):
        out = self.root / "assets"
        record = self.root / "meta" / "record.json"
        result = self.invoke(out, record=record)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertTrue((out / "tool-catalog.json").is_file())
        self.assertTrue((out / "skills" / "openspec" / "SKILL.md").is_file())
        self.assertTrue((out / "released-fingerprints.txt").is_file())
        manifest = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
        self.assertIn("tool-catalog.json", manifest)
        self.assertEqual(
            manifest["tool-catalog.json"],
            hashlib.sha256((out / "tool-catalog.json").read_bytes()).hexdigest(),
        )
        saved = json.loads(record.read_text(encoding="utf-8"))
        self.assertEqual(saved["schema_version"], 1)
        self.assertEqual(saved["package"], "openspec")
        self.assertEqual(saved["version"], "2.4.1")
        self.assertEqual(saved["commit"], PINNED)
        self.assertEqual(saved["node_version"], "v20.0.0-fixture")
        self.assertEqual(
            saved["manifest_sha256"],
            hashlib.sha256((out / "manifest.json").read_bytes()).hexdigest(),
        )
        self.assertEqual(len(saved["dist_tree_sha256"]), 64)
        self.assert_no_staging_leftovers()


if __name__ == "__main__":
    unittest.main()
