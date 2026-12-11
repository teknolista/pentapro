"""CLI controls for scripts/capture_integrations_assets.py."""

from __future__ import annotations

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "capture_integrations_assets.py"


class CaptureIntegrationsAssetsCli(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
