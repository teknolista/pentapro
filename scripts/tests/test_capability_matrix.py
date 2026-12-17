import importlib.util
import json
import pathlib
import re
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "engine" / "capability_matrix.py"
spec = importlib.util.spec_from_file_location("capability_matrix", SCRIPT)
capability_matrix = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capability_matrix)

LEDGER = {
    "schema_version": 1,
    "upstream": {
        "name": "openspec",
        "version": "2.3.0",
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
            "matrix": "I13-A-01",
            "surface_key": "beta",
            "disposition": "approved-safety-divergence",
        },
    ],
}

MATRIX_I9 = """
| I9-A-01 | First criterion. | [product.md](product.md) | test |
| I9-A-02 | Second criterion. | [product.md](product.md) | test |
| I9-A-03 | Third criterion. | [product.md](product.md) | test |
| I9-D-01 | A decision row. | [process.md](process.md) | test |
"""

MATRIX_I13 = """
| I13-A-01 | I13-R1 | First behavior criterion. | [product.md](product.md) | test | T |
| I13-A-02 | I13-R2 | Second behavior criterion. | [product.md](product.md) | test | T |
| I13-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""

MATRIX_I14 = """
| I14-A-01 | I14-R1 | First preset criterion. | [product.md](product.md) | test | T |
| I14-A-02 | I14-R2 | Second preset criterion. | [product.md](product.md) | test | T |
| I14-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""

MATRIX_I15 = """
| I15-SHIM-01 | I15-R1 | Shim forwarding criterion. | [product.md](product.md) | test | T |
| I15-DOC-01 | I15-R6 | Doctor health criterion. | [product.md](product.md) | test | T |
| I15-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""

MATRIX_I16 = """
| I16-PRESET-01 | I16-R1 | Repository preset cache criterion. | [product.md](product.md) | test | T |
| I16-PRESET-10 | I16-R4 | Repository preset parity criterion. | [product.md](product.md) | test | T |
| I16-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""

MATRIX_I17 = """
| I17-SKILLS-01 | I17-R1 | Global skill paths criterion. | [product.md](product.md) | test | T |
| I17-DOC-01 | I17-R7 | Global skill boundaries criterion. | [product.md](product.md) | test | T |
| I17-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""


class CapabilityMatrixTests(unittest.TestCase):
    def test_matrix_rows_excludes_decisions_and_reads_per_family_columns(self):
        i9 = capability_matrix.matrix_rows(MATRIX_I9)
        self.assertEqual([row[0] for row in i9], ["I9-A-01", "I9-A-02", "I9-A-03"])
        self.assertEqual(i9[0][1], "First criterion.")
        i13 = capability_matrix.matrix_rows(MATRIX_I13)
        self.assertEqual([row[0] for row in i13], ["I13-A-01", "I13-A-02"])
        self.assertEqual(i13[0][1], "First behavior criterion.")
        self.assertNotIn("I13-R1", i13[0][1])

    def test_i14_matrix_uses_third_statement_column(self):
        i14 = capability_matrix.matrix_rows(MATRIX_I14)
        self.assertEqual([row[0] for row in i14], ["I14-A-01", "I14-A-02"])
        self.assertEqual(i14[0][1], "First preset criterion.")
        self.assertNotIn("I14-R1", i14[0][1])

    def test_i15_matrix_uses_third_statement_column(self):
        i15 = capability_matrix.matrix_rows(MATRIX_I15)
        self.assertEqual([row[0] for row in i15], ["I15-SHIM-01", "I15-DOC-01"])
        self.assertEqual(i15[0][1], "Shim forwarding criterion.")
        self.assertNotIn("I15-R1", i15[0][1])

    def test_i16_matrix_uses_third_statement_column(self):
        i16 = capability_matrix.matrix_rows(MATRIX_I16)
        self.assertEqual([row[0] for row in i16], ["I16-PRESET-01", "I16-PRESET-10"])
        self.assertEqual(i16[0][1], "Repository preset cache criterion.")
        self.assertNotIn("I16-R1", i16[0][1])

    def test_i17_matrix_uses_third_statement_column(self):
        i17 = capability_matrix.matrix_rows(MATRIX_I17)
        self.assertEqual([row[0] for row in i17], ["I17-SKILLS-01", "I17-DOC-01"])
        self.assertEqual(i17[0][1], "Global skill paths criterion.")
        self.assertNotIn("I17-R1", i17[0][1])

    def test_missing_i14_family_is_visible(self):
        matrix = capability_matrix.matrix_rows(MATRIX_I9) + capability_matrix.matrix_rows(
            MATRIX_I13
        )
        ledger = json.loads(json.dumps(LEDGER))
        ledger["rows"].append(
            {
                "matrix": "I14-A-01",
                "surface_key": "preset",
                "disposition": "implemented-pass",
            }
        )
        summary = capability_matrix.summarize(ledger, matrix)
        self.assertIn("I14-A-01", summary["missing_refs"])

    def test_summarize_reports_open_rows_and_reverse_coverage(self):
        matrix = capability_matrix.matrix_rows(MATRIX_I9) + capability_matrix.matrix_rows(
            MATRIX_I13
        )
        ledger = json.loads(json.dumps(LEDGER))
        ledger["rows"].append(
            {
                "matrix": "I13-MISSING-99",
                "surface_key": "gamma",
                "disposition": "implemented-pass",
            }
        )
        summary = capability_matrix.summarize(ledger, matrix)
        self.assertEqual(summary["rows"], 3)
        self.assertEqual(summary["matrix_rows"], 5)
        self.assertEqual(summary["open_ids"], ["I9-A-02", "I9-A-03", "I13-A-02"])
        self.assertEqual(summary["missing_refs"], ["I13-MISSING-99"])

    def test_merge_ledgers_uses_last_upstream_and_rejects_duplicate_keys(self):
        base = json.loads(json.dumps(LEDGER))
        base["rows"] = [base["rows"][0]]
        overlay = json.loads(json.dumps(LEDGER))
        overlay["rows"] = [overlay["rows"][1]]
        with tempfile.TemporaryDirectory() as directory:
            directory = pathlib.Path(directory)
            (directory / "base.json").write_text(json.dumps(base))
            (directory / "overlay.json").write_text(json.dumps(overlay))
            merged = capability_matrix.merge_ledgers(
                [directory / "base.json", directory / "overlay.json"]
            )
            self.assertEqual(merged["upstream"]["version"], "2.3.0")
            self.assertEqual(len(merged["rows"]), 2)
            (directory / "duplicate.json").write_text(json.dumps(base))
            with self.assertRaises(SystemExit):
                capability_matrix.merge_ledgers(
                    [directory / "base.json", directory / "duplicate.json"]
                )

    def test_render_is_deterministic_and_lists_open(self):
        matrix = capability_matrix.matrix_rows(MATRIX_I9) + capability_matrix.matrix_rows(
            MATRIX_I13
        )
        first = capability_matrix.render_matrix(LEDGER, matrix, "0.1.0", "abc")
        second = capability_matrix.render_matrix(LEDGER, matrix, "0.1.0", "abc")
        self.assertEqual(first, second)
        self.assertIn("I9-A-03", first)
        self.assertIn("I13-A-02", first)
        self.assertIn("Open matrix rows: 3", first)
        self.assertIn(
            "not a release",
            capability_matrix.render_release_notes(LEDGER, matrix, "0.1.0", "abc"),
        )

    def test_check_mode_detects_stale_artifact(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory)
            (output / "capability-matrix.md").write_text("stale\n")
            ok = capability_matrix.write_or_check(
                output / "capability-matrix.md", "fresh\n", check=True
            )
            self.assertFalse(ok)

    def current_contracts(self, name="openspec-parity-refresh"):
        root = ROOT
        active = root / "pentapro/changes" / name
        archive = root / "pentapro/changes/archive"
        matches = []
        if (active / "product.md").is_file() and (active / "oracle-matrix.md").is_file():
            matches.append(active)
        for entry in sorted(archive.glob(f"*_{name}")):
            if (entry / "product.md").is_file() and (entry / "oracle-matrix.md").is_file():
                matches.append(entry)
        self.assertEqual(len(matches), 1, f"expected one contract for {name}, found {matches}")
        return matches[0]

    def test_negative_control_missing_i14_family_is_visible(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-presets-store/parity-ledger-i14.json"
        if not overlay.is_file():
            self.skipTest("I14 overlay is already merged")
        ledger = capability_matrix.merge_ledgers([base, overlay])
        i9_matrix = capability_matrix.matrix_rows(
            (ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md").read_text()
        )
        summary = capability_matrix.summarize(ledger, i9_matrix)
        self.assertTrue(
            any(identifier.startswith("I14-") for identifier in summary["missing_refs"]),
            summary["missing_refs"],
        )

    def test_i16_overlay_covers_matrix_and_requirements(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-repo-presets/parity-ledger-i16.json"
        if not overlay.is_file():
            self.skipTest("I16 overlay is already merged")
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 459)
        i16_matrix_path = (
            ROOT / "pentapro/changes/openspec-repo-presets/oracle-matrix.md"
        )
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            i16_matrix_path,
        ]
        matrix = []
        for path in matrices:
            matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        summary = capability_matrix.summarize(merged, matrix)
        self.assertEqual(summary["open_ids"], [])
        self.assertEqual(summary["missing_refs"], [])
        i16_rows = [
            row for row in merged["rows"] if row["matrix"].startswith("I16-")
        ]
        self.assertEqual(len(i16_rows), 10)
        self.assertEqual(
            {row["requirement"] for row in i16_rows},
            {"I16-R1", "I16-R2", "I16-R3", "I16-R4"},
        )
        # Negative controls: omitting the I16 matrix exposes all I16 rows.
        without_i16 = capability_matrix.matrix_rows(
            matrices[0].read_text()
        ) + capability_matrix.matrix_rows(matrices[1].read_text())
        summary_missing = capability_matrix.summarize(merged, without_i16)
        self.assertTrue(
            any(identifier.startswith("I16-") for identifier in summary_missing["missing_refs"]),
            summary_missing["missing_refs"],
        )

    def test_i16_overlay_rows_match_matrix_requirements_and_surfaces(self):
        overlay = ROOT / "pentapro/changes/openspec-repo-presets/parity-ledger-i16.json"
        matrix_path = ROOT / "pentapro/changes/openspec-repo-presets/oracle-matrix.md"
        if not overlay.is_file():
            self.skipTest("I16 overlay is already merged")
        requirements = {}
        row_pattern = re.compile(
            r"^\|\s*(I16-[A-Z]+-\d+)\s*\|\s*(I16-R\d+)\s*\|"
        )
        for line in matrix_path.read_text().splitlines():
            match = row_pattern.match(line)
            if match:
                requirements[match.group(1)] = match.group(2)
        self.assertEqual(len(requirements), 10)
        expected_surfaces = {
            "I16-PRESET-01": "repo-download-cache",
            "I16-PRESET-02": "repo-git-profile",
            "I16-PRESET-03": "repo-error-classification",
            "I16-PRESET-04": "repo-add-links",
            "I16-PRESET-05": "repo-add-edit",
            "I16-PRESET-06": "repo-update-select",
            "I16-PRESET-07": "repo-update-guard",
            "I16-PRESET-08": "repo-update-diff",
            "I16-PRESET-09": "repo-prepare-extract",
            "I16-PRESET-10": "repo-parity-boundaries",
        }
        rows = json.loads(overlay.read_text())["rows"]
        self.assertEqual(len(rows), 10)

        def validate(rows):
            seen = {}
            keys = set()
            ids = set()
            for row in rows:
                if row["id"] in ids:
                    raise AssertionError("duplicate id")
                ids.add(row["id"])
                if row["surface_key"] in keys:
                    raise AssertionError("duplicate surface")
                keys.add(row["surface_key"])
                if row["matrix"] not in requirements:
                    raise AssertionError("unknown matrix")
                if row["requirement"] != requirements[row["matrix"]]:
                    raise AssertionError("requirement mismatch")
                expected = expected_surfaces[row["matrix"]]
                if row["surface_key"] != f"presets#effect:{expected}":
                    raise AssertionError("surface mismatch")
                evidence = row["evidence"].replace(";", " ")
                if not any(
                    "/" in token
                    and not token.startswith("/")
                    and "://" not in token
                    and (ROOT / token.rstrip(".,:;")).exists()
                    for token in evidence.split()
                ):
                    raise AssertionError("evidence locator missing")
                if row["matrix"] in seen:
                    raise AssertionError("duplicate matrix")
                seen[row["matrix"]] = row
            if set(seen) != set(requirements):
                raise AssertionError("matrix coverage mismatch")
            if {row["requirement"] for row in rows} != {
                "I16-R1",
                "I16-R2",
                "I16-R3",
                "I16-R4",
            }:
                raise AssertionError("requirement coverage mismatch")
            supersedes = [
                row["id"]
                for row in rows
                if row.get("supersedes") == "I14-PAR-PRESET-02"
            ]
            if len(supersedes) != 1:
                raise AssertionError("supersede count mismatch")

        validate(rows)
        mutated = json.loads(json.dumps(rows))
        mutated[0]["requirement"] = "I16-R2"
        with self.assertRaises(AssertionError):
            validate(mutated)
        mutated_surface = json.loads(json.dumps(rows))
        mutated_surface[3]["surface_key"], mutated_surface[4]["surface_key"] = (
            mutated_surface[4]["surface_key"],
            mutated_surface[3]["surface_key"],
        )
        with self.assertRaises(AssertionError):
            validate(mutated_surface)
        mutated_evidence = json.loads(json.dumps(rows))
        mutated_evidence[0]["evidence"] = "test/missing-i16-evidence.rs"
        with self.assertRaises(AssertionError):
            validate(mutated_evidence)

    def test_i17_overlay_covers_matrix_and_requirements(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-global-skills/parity-ledger-i17.json"
        if not overlay.is_file():
            self.skipTest("I17 overlay is already merged")
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 470)
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            self.current_contracts("openspec-repo-presets") / "oracle-matrix.md",
            self.current_contracts("openspec-global-skills") / "oracle-matrix.md",
        ]
        matrix = []
        for path in matrices:
            matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        summary = capability_matrix.summarize(merged, matrix)
        self.assertEqual(summary["open_ids"], [])
        self.assertEqual(summary["missing_refs"], [])
        i17_rows = [row for row in merged["rows"] if row["matrix"].startswith("I17-")]
        self.assertEqual(len(i17_rows), 11)
        self.assertEqual(
            {row["requirement"] for row in i17_rows},
            {f"I17-R{index}" for index in range(1, 8)},
        )
        without_i17 = []
        for path in matrices[:-1]:
            without_i17.extend(capability_matrix.matrix_rows(path.read_text()))
        missing = capability_matrix.summarize(merged, without_i17)
        self.assertTrue(
            any(identifier.startswith("I17-") for identifier in missing["missing_refs"]),
            missing["missing_refs"],
        )

    def test_i17_overlay_rows_match_matrix_requirements_and_surfaces(self):
        overlay = ROOT / "pentapro/changes/openspec-global-skills/parity-ledger-i17.json"
        contract = self.current_contracts("openspec-global-skills")
        matrix_path = contract / "oracle-matrix.md"
        if not overlay.is_file():
            self.skipTest("I17 overlay is already merged")
        requirements = {}
        row_pattern = re.compile(r"^\|\s*(I17-[A-Z]+-\d+)\s*\|\s*(I17-R\d+)\s*\|")
        for line in matrix_path.read_text().splitlines():
            match = row_pattern.match(line)
            if match:
                requirements[match.group(1)] = match.group(2)
        self.assertEqual(len(requirements), 11)
        expected_surfaces = {
            "I17-SKILLS-01": "global-skills-paths",
            "I17-SKILLS-02": "global-skills-install",
            "I17-SKILLS-03": "global-skills-removal",
            "I17-INIT-01": "global-skills-scope",
            "I17-INIT-02": "global-skills-init-move",
            "I17-UPD-01": "global-skills-update-branch",
            "I17-UPD-02": "global-skills-update-prompts",
            "I17-UPD-03": "global-skills-update-plan",
            "I17-PROMPT-01": "global-codex-prompts",
            "I17-PROMPT-02": "global-legacy-upgrade",
            "I17-DOC-01": "global-skills-boundaries",
        }
        rows = json.loads(overlay.read_text())["rows"]
        self.assertEqual(len(rows), 11)
        divergence = {
            "I17-SKILLS-01": "I17-D-02",
            "I17-SKILLS-02": "I17-D-02",
            "I17-SKILLS-03": "I17-D-02",
            "I17-UPD-01": "I17-D-03",
            "I17-UPD-02": "I17-D-02",
            "I17-INIT-02": "I17-D-05",
            "I17-PROMPT-02": "I17-D-02",
        }
        allowed_supersedes = {"PAR-INIT-09", "I14-PAR-UPD-03", "I15-PAR-UPD-01"}

        def validate(candidate):
            seen = {}
            keys = set()
            ids = set()
            superseded = []
            for row in candidate:
                if row["id"] in ids:
                    raise AssertionError("duplicate id")
                ids.add(row["id"])
                if row["surface_key"] in keys:
                    raise AssertionError("duplicate surface")
                keys.add(row["surface_key"])
                if row["owner"] != "I17":
                    raise AssertionError("owner mismatch")
                if row["kind"] != "effect" or row["probe"] is not None:
                    raise AssertionError("kind/probe mismatch")
                if row["matrix"] not in requirements:
                    raise AssertionError("unknown matrix")
                if row["requirement"] != requirements[row["matrix"]]:
                    raise AssertionError("requirement mismatch")
                expected = expected_surfaces[row["matrix"]]
                if row["surface_key"] != f"global-skills#effect:{expected}":
                    raise AssertionError("surface mismatch")
                expected_decision = divergence.get(row["matrix"])
                if expected_decision is not None:
                    if row["disposition"] != "implemented-divergence":
                        raise AssertionError("disposition mismatch")
                    if row["decision"] != expected_decision:
                        raise AssertionError("decision mismatch")
                elif row["disposition"] != "implemented-pass" or row["decision"] is not None:
                    raise AssertionError("pass disposition mismatch")
                for field in (row["evidence"], row["human_review"]["reason"]):
                    tokens = field.replace(";", " ").split()
                    if not any(
                        "/" in token
                        and "*" not in token
                        and not token.startswith("/")
                        and "://" not in token
                        and (ROOT / token.rstrip(".,:;")).exists()
                        for token in tokens
                    ):
                        raise AssertionError("locator missing")
                if row.get("supersedes") is not None:
                    if row["supersedes"] not in allowed_supersedes:
                        raise AssertionError("supersedes target")
                    superseded.append(row["supersedes"])
                if row["matrix"] in seen:
                    raise AssertionError("duplicate matrix")
                seen[row["matrix"]] = row
            if set(seen) != set(requirements):
                raise AssertionError("matrix coverage mismatch")
            if {row["requirement"] for row in candidate} != {
                f"I17-R{index}" for index in range(1, 8)
            }:
                raise AssertionError("requirement coverage mismatch")
            if len(superseded) != 3 or set(superseded) != allowed_supersedes:
                raise AssertionError("supersede coverage mismatch")

        validate(rows)
        mutated = json.loads(json.dumps(rows))
        mutated[0]["requirement"] = "I17-R2"
        with self.assertRaises(AssertionError):
            validate(mutated)
        mutated_surface = json.loads(json.dumps(rows))
        mutated_surface[0]["surface_key"], mutated_surface[1]["surface_key"] = (
            mutated_surface[1]["surface_key"],
            mutated_surface[0]["surface_key"],
        )
        with self.assertRaises(AssertionError):
            validate(mutated_surface)
        mutated_evidence = json.loads(json.dumps(rows))
        mutated_evidence[0]["evidence"] = "test/missing-i17-evidence.rs"
        with self.assertRaises(AssertionError):
            validate(mutated_evidence)
        mutated_decision = json.loads(json.dumps(rows))
        mutated_decision[0]["decision"] = "I17-D-03"
        with self.assertRaises(AssertionError):
            validate(mutated_decision)
        mutated_supersedes = json.loads(json.dumps(rows))
        for row in mutated_supersedes:
            if row.get("supersedes") == "PAR-INIT-09":
                row["supersedes"] = "I15-PAR-SHIM-01"
        with self.assertRaises(AssertionError):
            validate(mutated_supersedes)

    def test_missing_overlay_ledger_is_refused(self):
        base = json.loads(json.dumps(LEDGER))
        with tempfile.TemporaryDirectory() as directory:
            directory = pathlib.Path(directory)
            (directory / "base.json").write_text(json.dumps(base))
            with self.assertRaises(FileNotFoundError):
                capability_matrix.merge_ledgers(
                    [directory / "base.json", directory / "missing-overlay.json"]
                )

    def test_repository_artifacts_are_current(self):
        root = ROOT
        base = root / "pentapro/proof/parity-ledger.json"
        overlay = root / "pentapro/changes/openspec-presets-store/parity-ledger-i14.json"
        i16_overlay = root / "pentapro/changes/openspec-repo-presets/parity-ledger-i16.json"
        i17_overlay = root / "pentapro/changes/openspec-global-skills/parity-ledger-i17.json"
        i9_matrix = root / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md"
        i13_dir = self.current_contracts()
        i13_matrix = i13_dir / "oracle-matrix.md"
        i14_dir = self.current_contracts("openspec-presets-store")
        i14_matrix = i14_dir / "oracle-matrix.md"
        i15_dir = self.current_contracts("openspec-replacement")
        i15_matrix = i15_dir / "oracle-matrix.md"
        i16_dir = self.current_contracts("openspec-repo-presets")
        i16_matrix = i16_dir / "oracle-matrix.md"
        i17_dir = self.current_contracts("openspec-global-skills")
        i17_matrix = i17_dir / "oracle-matrix.md"
        version = re.search(
            r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.M
        ).group(1)
        base_rows = len(json.loads(base.read_text())["rows"])
        overlay_exists = overlay.is_file() or i16_overlay.is_file() or i17_overlay.is_file()
        overlay_rows = 0
        ledgers = [str(base)]
        if overlay.is_file():
            overlay_rows += len(json.loads(overlay.read_text())["rows"])
            ledgers.append(str(overlay))
        if i16_overlay.is_file():
            overlay_rows += len(json.loads(i16_overlay.read_text())["rows"])
            ledgers.append(str(i16_overlay))
        if i17_overlay.is_file():
            overlay_rows += len(json.loads(i17_overlay.read_text())["rows"])
            ledgers.append(str(i17_overlay))
        current_rows = base_rows + overlay_rows
        matrices = [
            str(i9_matrix),
            str(i13_matrix),
            str(i14_matrix),
            str(i15_matrix),
            str(i16_matrix),
            str(i17_matrix),
        ]
        checked = 0
        for generated_path in sorted((root / "docs/agents/runs").glob("*/capability-matrix.md")):
            generated = generated_path.read_text()
            recorded_version = re.search(r"Engine version: `([^`]+)`", generated)
            recorded_rows = re.search(r"Ledger rows: (\d+)", generated)
            if not recorded_version or not recorded_rows:
                continue
            if recorded_version.group(1) != version:
                continue
            rows = int(recorded_rows.group(1))
            if rows != current_rows:
                # Historical artifacts were generated by an earlier renderer
                # and ledger; they are not evidence for the current format.
                continue
            use_ledgers = ledgers
            use_matrices = matrices
            commit = re.search(r"Source commit: `([0-9a-f]{40,64})`", generated).group(1)
            ancestry = subprocess.run(
                ["git", "-C", str(root), "merge-base", "--is-ancestor", commit, "HEAD"],
                capture_output=True,
            )
            self.assertEqual(
                ancestry.returncode, 0, f"recorded commit is not an ancestor: {commit}"
            )
            args = []
            for ledger in use_ledgers:
                args += ["--ledger", ledger]
            for matrix in use_matrices:
                args += ["--matrix", matrix]
            result = capability_matrix.main(
                [
                    *args,
                    "--output-dir",
                    str(generated_path.parent),
                    "--commit",
                    commit,
                    "--check",
                ]
            )
            self.assertEqual(result, 0, generated_path)
            checked += 1
        if not overlay_exists:
            self.assertGreater(
                checked,
                0,
                "no capability matrix matches the current version and ledger",
            )


if __name__ == "__main__":
    unittest.main()
