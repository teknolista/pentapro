import importlib.util
import json
import pathlib
import posixpath
import re
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "engine" / "capability_matrix.py"
spec = importlib.util.spec_from_file_location("capability_matrix", SCRIPT)
capability_matrix = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capability_matrix)

I18_ACTIVE = "pentapro/changes/openspec-network-telemetry"
I19_ACTIVE = "pentapro/changes/openspec-config-editor"
ACTIVE_CONTRACTS = (I18_ACTIVE, I19_ACTIVE)


def is_active_locator_token(raw):
    token = raw.rstrip(".,:;")
    if not token or "://" in token or "*" in token:
        return False
    normalized = posixpath.normpath(token).lstrip("/")
    return any(
        normalized == active or normalized.startswith(active + "/")
        for active in ACTIVE_CONTRACTS
    )


def normalized_stable_locator(raw):
    token = raw.rstrip(".,:;")
    if not token or token.startswith("/") or "://" in token or "*" in token:
        return None
    normalized = posixpath.normpath(token)
    if (
        normalized in ("", ".", "..")
        or normalized.startswith("../")
        or normalized.startswith("/")
    ):
        return None
    if any(
        normalized == active or normalized.startswith(active + "/")
        for active in ACTIVE_CONTRACTS
    ):
        return None
    return normalized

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

MATRIX_I18 = """
| I18-TELEMETRY-01 | I18-R1 | Telemetry config and tracking criterion. | [product.md](product.md) | test | T |
| I18-BOUND-01 | I18-R7 | Network boundary criterion. | [product.md](product.md) | test | T |
| I18-D-01 | — | A decision row. | [process.md](process.md) | test | T |
"""

MATRIX_I19 = """
| I19-CMD-01 | I19-R1 | Config edit command criterion. | [product.md](product.md) | test | T |
| I19-BOUND-01 | I19-R4 | Config edit boundary criterion. | [product.md](product.md) | test | T |
| I19-D-04 | — | A decision row. | [process.md](process.md) | test | T |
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

    def test_i18_matrix_uses_third_statement_column(self):
        i18 = capability_matrix.matrix_rows(MATRIX_I18)
        self.assertEqual(
            [row[0] for row in i18], ["I18-TELEMETRY-01", "I18-BOUND-01"]
        )
        self.assertEqual(i18[0][1], "Telemetry config and tracking criterion.")
        self.assertNotIn("I18-R1", i18[0][1])

    def test_i19_matrix_uses_third_statement_column(self):
        i19 = capability_matrix.matrix_rows(MATRIX_I19)
        self.assertEqual([row[0] for row in i19], ["I19-CMD-01", "I19-BOUND-01"])
        self.assertEqual(i19[0][1], "Config edit command criterion.")
        self.assertNotIn("I19-R1", i19[0][1])

    def test_release_notes_limits_are_accurate(self):
        matrix = capability_matrix.matrix_rows(MATRIX_I18)
        rendered = capability_matrix.render_release_notes(LEDGER, matrix, "0.1.0", "abc")
        self.assertNotIn(
            "No telemetry, network check or persistent Engine cache is present.",
            rendered,
        )
        self.assertIn("No daemon or model call is present", rendered)
        self.assertIn("declared admin/telemetry and user-initiated endpoints", rendered)
        self.assertNotIn("No 1.0 claim", rendered)
        self.assertIn(
            "open matrix rows and unresolved references remain\nreported below.",
            rendered,
        )
        self.assertNotIn("opt-in", rendered)
        self.assertIn("repository-preset Git", rendered)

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
        self.assertEqual(len(matrix), 376)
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

    def test_i18_overlay_covers_matrix_and_requirements(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json"
        if not overlay.is_file():
            self.skipTest("I18 overlay is already merged")
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 482)
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            self.current_contracts("openspec-repo-presets") / "oracle-matrix.md",
            self.current_contracts("openspec-global-skills") / "oracle-matrix.md",
            self.current_contracts("openspec-network-telemetry") / "oracle-matrix.md",
        ]
        pre_merge_matrix = []
        for path in matrices[:-1]:
            pre_merge_matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        self.assertEqual(len(pre_merge_matrix), 376)
        matrix = list(pre_merge_matrix)
        matrix.extend(capability_matrix.matrix_rows(matrices[-1].read_text()))
        self.assertEqual(len(matrix), 388)
        summary = capability_matrix.summarize(merged, matrix)
        self.assertEqual(summary["open_ids"], [])
        self.assertEqual(summary["missing_refs"], [])
        self.assertEqual(summary["rows"], 482)
        self.assertEqual(summary["matrix_rows"], 388)
        i18_rows = [row for row in merged["rows"] if row["matrix"].startswith("I18-")]
        self.assertEqual(len(i18_rows), 12)
        self.assertEqual(
            {row["requirement"] for row in i18_rows},
            {f"I18-R{index}" for index in range(1, 8)},
        )
        without_i18 = []
        for path in matrices[:-1]:
            without_i18.extend(capability_matrix.matrix_rows(path.read_text()))
        missing = capability_matrix.summarize(merged, without_i18)
        self.assertTrue(
            any(identifier.startswith("I18-") for identifier in missing["missing_refs"]),
            missing["missing_refs"],
        )

    def test_i18_overlay_rows_match_matrix_requirements_and_surfaces(self):
        overlay = ROOT / "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json"
        contract = self.current_contracts("openspec-network-telemetry")
        matrix_path = contract / "oracle-matrix.md"
        if not overlay.is_file():
            self.skipTest("I18 overlay is already merged")
        requirements = {}
        row_pattern = re.compile(r"^\|\s*(I18-[A-Z]+-\d+)\s*\|\s*(I18-R\d+)\s*\|")
        for line in matrix_path.read_text().splitlines():
            match = row_pattern.match(line)
            if match:
                requirements[match.group(1)] = match.group(2)
        self.assertEqual(len(requirements), 12)
        expected_surfaces = {
            "I18-TELEMETRY-01": "telemetry-config-tracking",
            "I18-TELEMETRY-02": "telemetry-action-hooks",
            "I18-TIP-01": "completion-tip",
            "I18-CONFIG-01": "telemetry-config-command",
            "I18-VERSION-01": "version-check-feed",
            "I18-VERSION-02": "version-check-report",
            "I18-UPDATE-01": "update-live-note",
            "I18-INSTALL-01": "standalone-install",
            "I18-INSTALL-02": "standalone-install-outcome",
            "I18-FEEDBACK-01": "feedback-format",
            "I18-FEEDBACK-02": "feedback-gh-flow",
            "I18-BOUND-01": "network-boundaries",
        }
        divergence = {
            "I18-TELEMETRY-01": "I18-D-05",
            "I18-TELEMETRY-02": "I18-D-02",
            "I18-TIP-01": "I18-D-06",
            "I18-CONFIG-01": "I18-D-05",
            "I18-VERSION-01": "I18-D-03",
            "I18-VERSION-02": "I18-D-03",
            "I18-UPDATE-01": "I18-D-03",
            "I18-INSTALL-01": "I18-D-04",
            "I18-INSTALL-02": "I18-D-04",
            "I18-FEEDBACK-01": "I18-D-07",
        }
        allowed_supersedes = {
            "PAR-VERSION-03",
            "PAR-INSTALL-01",
            "PAR-META-03",
            "PAR-FEEDBACK-01",
            "PAR-FEEDBACK-02",
        }
        rows = json.loads(overlay.read_text())["rows"]
        self.assertEqual(len(rows), 12)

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
                if row["owner"] != "I18":
                    raise AssertionError("owner mismatch")
                if row["kind"] != "effect" or row["probe"] is not None:
                    raise AssertionError("kind/probe mismatch")
                if row["matrix"] not in requirements:
                    raise AssertionError("unknown matrix")
                if row["requirement"] != requirements[row["matrix"]]:
                    raise AssertionError("requirement mismatch")
                expected = expected_surfaces[row["matrix"]]
                if row["surface_key"] != f"network-telemetry#effect:{expected}":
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
                    if any(is_active_locator_token(token) for token in tokens):
                        raise AssertionError("active locator")
                    if not any(
                        "/" in token
                        and (normalized := normalized_stable_locator(token)) is not None
                        and (ROOT / normalized).exists()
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
                f"I18-R{index}" for index in range(1, 8)
            }:
                raise AssertionError("requirement coverage mismatch")
            if len(superseded) != 5 or set(superseded) != allowed_supersedes:
                raise AssertionError("supersede coverage mismatch")

        validate(rows)
        mutated = json.loads(json.dumps(rows))
        mutated[0]["requirement"] = "I18-R2"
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
        mutated_evidence[0]["evidence"] = "test/missing-i18-evidence.rs"
        with self.assertRaises(AssertionError):
            validate(mutated_evidence)
        mutated_active = json.loads(json.dumps(rows))
        mutated_active[0]["human_review"]["reason"] = (
            "Evidence: pentapro/changes/openspec-network-telemetry/oracle-matrix.md"
        )
        with self.assertRaises(AssertionError):
            validate(mutated_active)
        for alias in (
            "./pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
            "pentapro/changes/./openspec-network-telemetry/oracle-matrix.md",
            "pentapro/changes/openspec-network-telemetry/../openspec-network-telemetry/oracle-matrix.md",
        ):
            for field, value in (
                ("evidence", alias),
                ("review", f"Evidence: {alias}"),
            ):
                mutated_active_alias = json.loads(json.dumps(rows))
                if field == "evidence":
                    mutated_active_alias[0]["evidence"] = value
                else:
                    mutated_active_alias[0]["human_review"]["reason"] = value
                with self.assertRaises(AssertionError, msg=alias):
                    validate(mutated_active_alias)
        for field, value in (
            (
                "evidence",
                "test/i18.rs pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
            ),
            (
                "evidence",
                "./pentapro/changes/openspec-network-telemetry/oracle-matrix.md test/i18.rs",
            ),
            (
                "review",
                "Evidence: test/i18.rs pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
            ),
            (
                "review",
                "Evidence: ./pentapro/changes/openspec-network-telemetry/oracle-matrix.md test/i18.rs",
            ),
        ):
            mutated_mixed = json.loads(json.dumps(rows))
            if field == "evidence":
                mutated_mixed[0]["evidence"] = value
            else:
                mutated_mixed[0]["human_review"]["reason"] = value
            with self.assertRaises(AssertionError, msg=value):
                validate(mutated_mixed)
        mutated_decision = json.loads(json.dumps(rows))
        mutated_decision[0]["decision"] = "I18-D-02"
        with self.assertRaises(AssertionError):
            validate(mutated_decision)
        mutated_supersedes = json.loads(json.dumps(rows))
        for row in mutated_supersedes:
            if row.get("supersedes") == "PAR-VERSION-03":
                row["supersedes"] = "I15-PAR-SHIM-01"
        with self.assertRaises(AssertionError):
            validate(mutated_supersedes)
        mutated_duplicate_supersedes = json.loads(json.dumps(rows))
        for row in mutated_duplicate_supersedes:
            if row.get("supersedes") is None:
                row["supersedes"] = "PAR-VERSION-03"
                break
        with self.assertRaises(AssertionError):
            validate(mutated_duplicate_supersedes)

    def test_i19_overlay_covers_matrix_and_requirements(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-config-editor/parity-ledger-i19.json"
        if not overlay.is_file():
            self.skipTest("I19 overlay is already merged")
        self.assertEqual(len(json.loads(base.read_text())["rows"]), 482)
        self.assertEqual(len(json.loads(overlay.read_text())["rows"]), 7)
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 489)
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            self.current_contracts("openspec-repo-presets") / "oracle-matrix.md",
            self.current_contracts("openspec-global-skills") / "oracle-matrix.md",
            self.current_contracts("openspec-network-telemetry") / "oracle-matrix.md",
            self.current_contracts("openspec-config-editor") / "oracle-matrix.md",
        ]
        pre_merge_matrix = []
        for path in matrices[:-1]:
            pre_merge_matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        self.assertEqual(len(pre_merge_matrix), 388)
        matrix = list(pre_merge_matrix)
        matrix.extend(capability_matrix.matrix_rows(matrices[-1].read_text()))
        self.assertEqual(len(matrix), 395)
        summary = capability_matrix.summarize(merged, matrix)
        self.assertEqual(summary["open_ids"], [])
        self.assertEqual(summary["missing_refs"], [])
        self.assertEqual(summary["rows"], 489)
        self.assertEqual(summary["matrix_rows"], 395)
        i19_rows = [row for row in merged["rows"] if row["matrix"].startswith("I19-")]
        self.assertEqual(len(i19_rows), 7)
        self.assertEqual(
            {row["requirement"] for row in i19_rows},
            {f"I19-R{index}" for index in range(1, 6)},
        )
        without_i19 = []
        for path in matrices[:-1]:
            without_i19.extend(capability_matrix.matrix_rows(path.read_text()))
        missing = capability_matrix.summarize(merged, without_i19)
        self.assertTrue(
            any(identifier.startswith("I19-") for identifier in missing["missing_refs"]),
            missing["missing_refs"],
        )

    def test_i19_overlay_rows_match_matrix_requirements_and_surfaces(self):
        overlay = ROOT / "pentapro/changes/openspec-config-editor/parity-ledger-i19.json"
        contract = self.current_contracts("openspec-config-editor")
        matrix_path = contract / "oracle-matrix.md"
        if not overlay.is_file():
            self.skipTest("I19 overlay is already merged")
        requirements = {}
        row_pattern = re.compile(r"^\|\s*(I19-[A-Z]+-\d+)\s*\|\s*(I19-R\d+)\s*\|")
        for line in matrix_path.read_text().splitlines():
            match = row_pattern.match(line)
            if match:
                requirements[match.group(1)] = match.group(2)
        self.assertEqual(len(requirements), 7)
        expected_surfaces = {
            "I19-CMD-01": "config-edit-command",
            "I19-SPLIT-01": "editor-command-split",
            "I19-LAUNCH-01": "editor-launch",
            "I19-INIT-01": "config-edit-initialization",
            "I19-VALIDATE-01": "config-edit-validation",
            "I19-BOUND-01": "config-edit-boundaries",
            "I19-DOC-01": "config-edit-parity-docs",
        }
        divergence = {
            "I19-CMD-01": "I19-D-04",
            "I19-SPLIT-01": "I19-D-02",
            "I19-LAUNCH-01": "I19-D-02",
            "I19-INIT-01": "I19-D-03",
            "I19-VALIDATE-01": "I19-D-03",
        }
        allowed_supersedes = {"MX-EXIST-04"}
        rows = json.loads(overlay.read_text())["rows"]
        self.assertEqual(len(rows), 7)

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
                if row["owner"] != "I19":
                    raise AssertionError("owner mismatch")
                if row["kind"] != "effect" or row["probe"] is not None:
                    raise AssertionError("kind/probe mismatch")
                if row["matrix"] not in requirements:
                    raise AssertionError("unknown matrix")
                if row["requirement"] != requirements[row["matrix"]]:
                    raise AssertionError("requirement mismatch")
                expected = expected_surfaces[row["matrix"]]
                if row["surface_key"] != f"config-editor#effect:{expected}":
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
                    if any(is_active_locator_token(token) for token in tokens):
                        raise AssertionError("active locator")
                    if not any(
                        "/" in token
                        and (normalized := normalized_stable_locator(token)) is not None
                        and (ROOT / normalized).exists()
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
                f"I19-R{index}" for index in range(1, 6)
            }:
                raise AssertionError("requirement coverage mismatch")
            if len(superseded) != 1 or set(superseded) != allowed_supersedes:
                raise AssertionError("supersede coverage mismatch")

        validate(rows)
        mutated = json.loads(json.dumps(rows))
        mutated[0]["requirement"] = "I19-R2"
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
        mutated_evidence[0]["evidence"] = "test/missing-i19-evidence.rs"
        with self.assertRaises(AssertionError):
            validate(mutated_evidence)
        mutated_active = json.loads(json.dumps(rows))
        mutated_active[0]["human_review"]["reason"] = (
            "Evidence: pentapro/changes/openspec-config-editor/oracle-matrix.md"
        )
        with self.assertRaises(AssertionError):
            validate(mutated_active)
        for alias in (
            "./pentapro/changes/openspec-config-editor/oracle-matrix.md",
            "pentapro/changes/./openspec-config-editor/oracle-matrix.md",
            "pentapro/changes/openspec-config-editor/../openspec-config-editor/oracle-matrix.md",
        ):
            for field, value in (
                ("evidence", alias),
                ("review", f"Evidence: {alias}"),
            ):
                mutated_active_alias = json.loads(json.dumps(rows))
                if field == "evidence":
                    mutated_active_alias[0]["evidence"] = value
                else:
                    mutated_active_alias[0]["human_review"]["reason"] = value
                with self.assertRaises(AssertionError, msg=alias):
                    validate(mutated_active_alias)
        for field, value in (
            (
                "evidence",
                "test/i19.rs pentapro/changes/openspec-config-editor/oracle-matrix.md",
            ),
            (
                "evidence",
                "./pentapro/changes/openspec-config-editor/oracle-matrix.md test/i19.rs",
            ),
            (
                "review",
                "Evidence: test/i19.rs pentapro/changes/openspec-config-editor/oracle-matrix.md",
            ),
            (
                "review",
                "Evidence: ./pentapro/changes/openspec-config-editor/oracle-matrix.md test/i19.rs",
            ),
        ):
            mutated_mixed = json.loads(json.dumps(rows))
            if field == "evidence":
                mutated_mixed[0]["evidence"] = value
            else:
                mutated_mixed[0]["human_review"]["reason"] = value
            with self.assertRaises(AssertionError, msg=value):
                validate(mutated_mixed)
        mutated_decision = json.loads(json.dumps(rows))
        mutated_decision[0]["decision"] = "I19-D-02"
        with self.assertRaises(AssertionError):
            validate(mutated_decision)
        mutated_supersedes = json.loads(json.dumps(rows))
        for row in mutated_supersedes:
            if row.get("supersedes") == "MX-EXIST-04":
                row["supersedes"] = "I18-PAR-LOCATOR-01"
        with self.assertRaises(AssertionError):
            validate(mutated_supersedes)
        mutated_missing_supersedes = json.loads(json.dumps(rows))
        for row in mutated_missing_supersedes:
            if row.get("supersedes") == "MX-EXIST-04":
                row["supersedes"] = None
        with self.assertRaises(AssertionError):
            validate(mutated_missing_supersedes)
        mutated_duplicate_supersedes = json.loads(json.dumps(rows))
        for row in mutated_duplicate_supersedes:
            if row.get("supersedes") is None:
                row["supersedes"] = "MX-EXIST-04"
                break
        with self.assertRaises(AssertionError):
            validate(mutated_duplicate_supersedes)

    def test_i19_post_merge_simulation_renders_489_395(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-config-editor/parity-ledger-i19.json"
        if not overlay.is_file():
            self.skipTest("I19 overlay is already merged")
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 489)
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            self.current_contracts("openspec-repo-presets") / "oracle-matrix.md",
            self.current_contracts("openspec-global-skills") / "oracle-matrix.md",
            self.current_contracts("openspec-network-telemetry") / "oracle-matrix.md",
            self.current_contracts("openspec-config-editor") / "oracle-matrix.md",
        ]
        matrix = []
        for path in matrices:
            matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        matrix_text = capability_matrix.render_matrix(merged, matrix, "1.0.0", "abc")
        notes = capability_matrix.render_release_notes(merged, matrix, "1.0.0", "abc")
        self.assertEqual(len(matrix), 395)
        self.assertIn("- Ledger rows: 489", matrix_text)
        self.assertIn("- Matrix rows: 395", matrix_text)
        self.assertIn("- Open matrix rows: 0", matrix_text)
        self.assertIn("- Unresolved ledger references: 0", matrix_text)
        self.assertNotIn(
            "No telemetry, network check or persistent Engine cache is present.",
            notes,
        )
        self.assertIn("No daemon or model call is present", notes)
        snapshots = {
            "parity-registry-2.2.0.json": "c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810",
            "parity-registry-2.3.0.json": "ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2",
        }
        import hashlib

        for name, expected in snapshots.items():
            path = ROOT / "pentapro/proof" / name
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), expected)

    def test_post_merge_simulation_preserves_snapshots(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json"
        if not overlay.is_file():
            self.skipTest("I18 overlay is already merged")
        merged = capability_matrix.merge_ledgers([base, overlay])
        self.assertEqual(len(merged["rows"]), 482)
        matrices = [
            ROOT / "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md",
            self.current_contracts("openspec-parity-refresh") / "oracle-matrix.md",
            self.current_contracts("openspec-presets-store") / "oracle-matrix.md",
            self.current_contracts("openspec-replacement") / "oracle-matrix.md",
            self.current_contracts("openspec-repo-presets") / "oracle-matrix.md",
            self.current_contracts("openspec-global-skills") / "oracle-matrix.md",
            self.current_contracts("openspec-network-telemetry") / "oracle-matrix.md",
        ]
        matrix = []
        for path in matrices:
            matrix.extend(capability_matrix.matrix_rows(path.read_text()))
        matrix_text = capability_matrix.render_matrix(merged, matrix, "1.0.0", "abc")
        notes = capability_matrix.render_release_notes(merged, matrix, "1.0.0", "abc")
        self.assertEqual(len(matrix), 388)
        self.assertIn("- Ledger rows: 482", matrix_text)
        self.assertIn("- Matrix rows: 388", matrix_text)
        self.assertIn("- Open matrix rows: 0", matrix_text)
        self.assertIn("- Unresolved ledger references: 0", matrix_text)
        self.assertNotIn(
            "No telemetry, network check or persistent Engine cache is present.",
            notes,
        )
        self.assertIn("No daemon or model call is present", notes)
        snapshots = {
            "parity-registry-2.2.0.json": "c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810",
            "parity-registry-2.3.0.json": "ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2",
        }
        import hashlib

        for name, expected in snapshots.items():
            path = ROOT / "pentapro/proof" / name
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), expected)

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
        i18_overlay = root / "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json"
        i19_overlay = root / "pentapro/changes/openspec-config-editor/parity-ledger-i19.json"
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
        i18_dir = self.current_contracts("openspec-network-telemetry")
        i18_matrix = i18_dir / "oracle-matrix.md"
        i19_dir = self.current_contracts("openspec-config-editor")
        i19_matrix = i19_dir / "oracle-matrix.md"
        version = re.search(
            r'^version = "([^"]+)"', (root / "Cargo.toml").read_text(), re.M
        ).group(1)
        base_rows = len(json.loads(base.read_text())["rows"])
        overlay_exists = (
            overlay.is_file()
            or i16_overlay.is_file()
            or i17_overlay.is_file()
            or i18_overlay.is_file()
            or i19_overlay.is_file()
        )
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
        if i18_overlay.is_file():
            overlay_rows += len(json.loads(i18_overlay.read_text())["rows"])
            ledgers.append(str(i18_overlay))
        if i19_overlay.is_file():
            overlay_rows += len(json.loads(i19_overlay.read_text())["rows"])
            ledgers.append(str(i19_overlay))
        current_rows = base_rows + overlay_rows
        matrices = [
            str(i9_matrix),
            str(i13_matrix),
            str(i14_matrix),
            str(i15_matrix),
            str(i16_matrix),
            str(i17_matrix),
            str(i18_matrix),
            str(i19_matrix),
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
