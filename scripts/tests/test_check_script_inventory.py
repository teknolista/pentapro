import json, subprocess, sys, tempfile
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "check_script_inventory.py"


class ScriptInventoryTests(unittest.TestCase):
    def test_current_repo_passes(self):
        r = subprocess.run([sys.executable, str(SCRIPT)], cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("OK:", r.stdout)

    def test_engine_subdirectory_file_missing_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts" / "engine").mkdir(parents=True)
            (tmp / "scripts" / "engine" / "probe.py").write_text("print(1)\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text("{}\n")
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("scripts/engine/probe.py", r.stderr)

    def test_engine_mjs_missing_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts" / "engine").mkdir(parents=True)
            (tmp / "scripts" / "engine" / "generator.mjs").write_text("console.log(1)\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text("{}\n")
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            r = subprocess.run(
                [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                cwd=tmp,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("scripts/engine/generator.mjs", r.stderr)

    def test_missing_file_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "a.py").write_text("print(1)\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text("{}\n")
            # copy script
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("missing from manifest", r.stderr)

    def test_script_outside_legacy_directories_is_in_scope(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "docs").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            (tmp / "docs" / "helper.py").write_text("print(1)\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                "scripts/check_script_inventory.py": {
                    "classification": "helper",
                    "test_status": "test",
                },
            }))
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("docs/helper.py", r.stderr)

    def test_missing_referenced_test_path_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                "scripts/check_script_inventory.py": {
                    "classification": "helper",
                    "test_status": "direct: scripts/tests/test_missing.py",
                },
            }))
            r = subprocess.run(
                [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                cwd=tmp,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("references missing path scripts/tests/test_missing.py", r.stderr)

    def test_tsx_and_bash_files_missing_fail(self):
        for suffix in (".tsx", ".bash"):
            with self.subTest(suffix=suffix), tempfile.TemporaryDirectory() as td:
                tmp = Path(td)
                (tmp / "scripts").mkdir()
                (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
                probe = tmp / "scripts" / ("probe" + suffix)
                probe.write_text("echo 1\n")
                (tmp / "scripts" / "script-inventory-manifest.json").write_text("{}\n")
                r = subprocess.run(
                    [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                    cwd=tmp,
                    capture_output=True,
                    text=True,
                )
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(f"scripts/probe{suffix}", r.stderr)

    def test_missing_referenced_tsx_and_bash_paths_fail(self):
        for suffix in (".tsx", ".bash"):
            with self.subTest(suffix=suffix), tempfile.TemporaryDirectory() as td:
                tmp = Path(td)
                (tmp / "scripts").mkdir()
                (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
                (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                    "scripts/check_script_inventory.py": {
                        "classification": "helper",
                        "test_status": f"direct: scripts/tests/test_missing{suffix}",
                    },
                }))
                r = subprocess.run(
                    [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                    cwd=tmp,
                    capture_output=True,
                    text=True,
                )
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(f"scripts/tests/test_missing{suffix}", r.stderr)

    def test_archived_change_probes_are_excluded(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            archived = tmp / "pentapro" / "changes" / "archive" / "old"
            archived.mkdir(parents=True)
            (archived / "probe.py").write_text("print(1)\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                "scripts/check_script_inventory.py": {
                    "classification": "helper",
                    "test_status": "test",
                },
            }))
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("OK: 1 in-scope", r.stdout)


    def test_workflow_yaml_in_scope_and_metadata_config_out(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            (tmp / ".github" / "workflows").mkdir(parents=True)
            (tmp / ".github" / "workflows" / "ci.yml").write_text("name: CI\n")
            (tmp / "skills" / "pr-quiz" / "assets").mkdir(parents=True)
            (tmp / "skills" / "pr-quiz" / "assets" / "quiz.yaml").write_text("name: Quiz\n")
            (tmp / "skills" / "cybersec" / "agents").mkdir(parents=True)
            (tmp / "skills" / "cybersec" / "agents" / "openai.yaml").write_text("interface: {}\n")
            (tmp / "docs").mkdir()
            (tmp / "docs" / "config.yaml").write_text("name: docs\n")
            (tmp / "scripts" / "script-inventory-manifest.json").write_text("{}\n")
            r = subprocess.run(
                [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                cwd=tmp,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0)
            self.assertIn(".github/workflows/ci.yml", r.stderr)
            self.assertIn("skills/pr-quiz/assets/quiz.yaml", r.stderr)
            self.assertNotIn("skills/cybersec/agents/openai.yaml", r.stderr)
            self.assertNotIn("docs/config.yaml", r.stderr)

    def test_github_referenced_test_path_missing_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                "scripts/check_script_inventory.py": {
                    "classification": "helper",
                    "test_status": "direct: .github/workflows/missing.yml",
                },
            }))
            r = subprocess.run(
                [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                cwd=tmp,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("references missing path .github/workflows/missing.yml", r.stderr)

    def test_stale_manifest_entry_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts").mkdir()
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            (tmp / "scripts" / "script-inventory-manifest.json").write_text(json.dumps({
                "scripts/check_script_inventory.py": {
                    "classification": "helper",
                    "test_status": "test",
                },
                "scripts/stale.py": {
                    "classification": "helper",
                    "test_status": "test",
                },
            }))
            r = subprocess.run(
                [sys.executable, str(tmp / "scripts" / "check_script_inventory.py")],
                cwd=tmp,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("scripts/stale.py: manifest entry not in scope (stale)", r.stderr)


if __name__ == "__main__":
    unittest.main()
