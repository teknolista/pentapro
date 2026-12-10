import importlib.util
import json
import pathlib
import re
import subprocess
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "engine" / "capability_matrix.py"
spec = importlib.util.spec_from_file_location("capability_matrix", SCRIPT)
capability_matrix = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capability_matrix)

LEDGER = {
    "schema_version": 1,
    "upstream": {
        "name": "openspec",
        "version": "2.2.0",
        "commit": "f" * 40,
        "registry_sha256": "0" * 64,
    },
    "rows": [
        {
            "matrix": "I9-A-01",
            "surface_key": "alpha",
            "disposition": "implemented-pass",
        },
        {
            "matrix": "I9-A-02",
            "surface_key": "beta",
            "disposition": "approved-safety-divergence",
        },
    ],
}

MATRIX = """
| I9-A-01 | First criterion. | [product.md](product.md) | test |
| I9-A-02 | Second criterion. | [product.md](product.md) | test |
| I9-A-03 | Third criterion. | [product.md](product.md) | test |
| I9-D-01 | A decision row. | [process.md](process.md) | test |
"""


class CapabilityMatrixTests(unittest.TestCase):
    def test_matrix_rows_excludes_decisions(self):
        rows = capability_matrix.matrix_rows(MATRIX)
        self.assertEqual([row[0] for row in rows], ["I9-A-01", "I9-A-02", "I9-A-03"])

    def test_summarize_reports_open_rows(self):
        summary = capability_matrix.summarize(
            LEDGER, capability_matrix.matrix_rows(MATRIX)
        )
        self.assertEqual(summary["rows"], 2)
        self.assertEqual(summary["matrix_rows"], 3)
        self.assertEqual(summary["open_ids"], ["I9-A-03"])
        self.assertEqual(
            summary["dispositions"],
            {"approved-safety-divergence": 1, "implemented-pass": 1},
        )

    def test_render_is_deterministic_and_lists_open(self):
        matrix = capability_matrix.matrix_rows(MATRIX)
        first = capability_matrix.render_matrix(LEDGER, matrix, "0.1.0", "abc")
        second = capability_matrix.render_matrix(LEDGER, matrix, "0.1.0", "abc")
        self.assertEqual(first, second)
        self.assertIn("I9-A-03", first)
        self.assertIn("Open matrix rows: 1", first)
        self.assertIn("not a release", capability_matrix.render_release_notes(
            LEDGER, matrix, "0.1.0", "abc"
        ))

    def test_check_mode_detects_stale_artifact(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory)
            (output / "capability-matrix.md").write_text("stale\n")
            ok = capability_matrix.write_or_check(
                output / "capability-matrix.md", "fresh\n", check=True
            )
            self.assertFalse(ok)

    def test_repository_artifacts_are_current(self):
        root = SCRIPT.parents[2]
        ledger = root / "pentapro/proof/parity-ledger.json"
        matrix = root / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md"
        version = re.search(r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.M).group(1)
        rows = len(json.loads(ledger.read_text())["rows"])
        checked = 0
        for generated_path in sorted((root / "docs/agents/runs").glob("*/capability-matrix.md")):
            generated = generated_path.read_text()
            recorded_version = re.search(r"Engine version: `([^`]+)`", generated)
            recorded_rows = re.search(r"Ledger rows: (\d+)", generated)
            if not recorded_version or not recorded_rows:
                continue
            if recorded_version.group(1) != version or int(recorded_rows.group(1)) != rows:
                continue  # historical artifact from an earlier ledger or version
            commit = re.search(r"Source commit: `([0-9a-f]{40,64})`", generated).group(1)
            # The recorded commit must be a real ancestor of HEAD, not a self-certified value.
            ancestry = subprocess.run(
                ["git", "-C", str(root), "merge-base", "--is-ancestor", commit, "HEAD"],
                capture_output=True,
            )
            self.assertEqual(ancestry.returncode, 0, f"recorded commit is not an ancestor: {commit}")
            result = capability_matrix.main(
                [
                    "--ledger", str(ledger),
                    "--matrix", str(matrix),
                    "--output-dir", str(generated_path.parent),
                    "--commit", commit,
                    "--check",
                ]
            )
            self.assertEqual(result, 0, generated_path)
            checked += 1
        self.assertGreater(checked, 0, "no capability matrix matches the current version and ledger")


if __name__ == "__main__":
    unittest.main()
