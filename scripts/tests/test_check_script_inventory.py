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
            (tmp / "docs").mkdir()
            (tmp / "scripts" / "engine" / "probe.py").write_text("print(1)\n")
            (tmp / "docs" / "script-inventory-manifest.json").write_text("{}\n")
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("scripts/engine/probe.py", r.stderr)

    def test_engine_mjs_missing_fails(self):
        with tempfile.TemporaryDirectory() as td:
            tmp = Path(td)
            (tmp / "scripts" / "engine").mkdir(parents=True)
            (tmp / "docs").mkdir()
            (tmp / "scripts" / "engine" / "generator.mjs").write_text("console.log(1)\n")
            (tmp / "docs" / "script-inventory-manifest.json").write_text("{}\n")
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
            (tmp / "docs").mkdir()
            (tmp / "scripts" / "a.py").write_text("print(1)\n")
            (tmp / "docs" / "script-inventory-manifest.json").write_text("{}\n")
            # copy script
            (tmp / "scripts" / "check_script_inventory.py").write_text(SCRIPT.read_text())
            r = subprocess.run([sys.executable, str(tmp / "scripts" / "check_script_inventory.py")], cwd=tmp, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertIn("missing from manifest", r.stderr)


if __name__ == "__main__":
    unittest.main()
