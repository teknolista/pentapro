import importlib.util
import json
import pathlib
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "engine" / "merge_parity_overlay.py"
spec = importlib.util.spec_from_file_location("merge_parity_overlay", SCRIPT)
merge_parity_overlay = importlib.util.module_from_spec(spec)
spec.loader.exec_module(merge_parity_overlay)


def ledger(version, rows):
    return {
        "schema_version": 1,
        "upstream": {
            "name": "openspec",
            "version": version,
            "commit": {"2.2.0": "a", "2.3.0": "b", "2.4.1": "c"}[version],
            "registry_sha256": "0" * 64,
        },
        "rows": rows,
    }


class ParityMergeTests(unittest.TestCase):
    def test_merge_appends_overlay_and_uses_new_upstream(self):
        base = ledger("2.3.0", [{"id": "I9-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I14-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I9-1", "I14-1"])

    def test_same_version_241_overlay_merge_is_supported(self):
        base = ledger("2.4.1", [{"id": "I9-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I15-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I9-1", "I15-1"])

    def test_same_version_241_i16_overlay_merge_is_supported(self):
        base = ledger("2.4.1", [{"id": "I15-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I16-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I15-1", "I16-1"])
        self.assertEqual(len(merged["rows"]), 2)

    def test_same_version_241_i17_overlay_merge_is_supported(self):
        base = ledger("2.4.1", [{"id": "I16-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I17-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I16-1", "I17-1"])

    def test_same_version_241_i18_overlay_merge_is_supported(self):
        base = ledger("2.4.1", [{"id": "I17-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I18-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I17-1", "I18-1"])
        self.assertEqual(len(merged["rows"]), 2)

    def test_i18_real_overlay_merge_simulation(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json"
        if not overlay.is_file():
            self.skipTest("I18 overlay is already merged")
        base_data = merge_parity_overlay.load(base)
        overlay_data = merge_parity_overlay.load(overlay)
        merged = merge_parity_overlay.merge(base_data, overlay_data)
        self.assertEqual(len(base_data["rows"]), 470)
        self.assertEqual(len(overlay_data["rows"]), 12)
        self.assertEqual(len(merged["rows"]), 482)
        ids = [row["id"] for row in merged["rows"]]
        keys = [row["surface_key"] for row in merged["rows"]]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(len(keys), len(set(keys)))
        self.assertEqual(
            sum(1 for row in merged["rows"] if row["owner"] == "I18"), 12
        )

    def test_i18_overlay_rejects_duplicate_and_wrong_version(self):
        base = ledger("2.4.1", [{"id": "I17-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [
            {"id": "I18-1", "surface_key": "beta"},
            {"id": "I18-2", "surface_key": "beta"},
        ])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)
        wrong = ledger("2.4.1", [{"id": "I18-1", "surface_key": "gamma"}])
        wrong["upstream"]["version"] = "2.5.0"
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, wrong)
        duplicate_base = ledger("2.4.1", [{"id": "I17-1", "surface_key": "beta"}])
        overlapping = ledger("2.4.1", [{"id": "I18-1", "surface_key": "beta"}])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(duplicate_base, overlapping)

    def test_same_version_241_i19_overlay_merge_is_supported(self):
        base = ledger("2.4.1", [{"id": "I18-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I19-1", "surface_key": "beta"}])
        merged = merge_parity_overlay.merge(base, overlay)
        self.assertEqual(merged["upstream"]["version"], "2.4.1")
        self.assertEqual([row["id"] for row in merged["rows"]], ["I18-1", "I19-1"])
        self.assertEqual(len(merged["rows"]), 2)

    def test_i19_real_overlay_merge_simulation(self):
        base = ROOT / "pentapro/proof/parity-ledger.json"
        overlay = ROOT / "pentapro/changes/openspec-config-editor/parity-ledger-i19.json"
        if not overlay.is_file():
            self.skipTest("I19 overlay is already merged")
        base_data = merge_parity_overlay.load(base)
        overlay_data = merge_parity_overlay.load(overlay)
        merged = merge_parity_overlay.merge(base_data, overlay_data)
        self.assertEqual(len(base_data["rows"]), 482)
        self.assertEqual(len(overlay_data["rows"]), 7)
        self.assertEqual(len(merged["rows"]), 489)
        ids = [row["id"] for row in merged["rows"]]
        keys = [row["surface_key"] for row in merged["rows"]]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(len(keys), len(set(keys)))
        i19_rows = [row for row in merged["rows"] if row["owner"] == "I19"]
        self.assertEqual(len(i19_rows), 7)
        self.assertEqual(
            {row["matrix"] for row in i19_rows},
            {
                "I19-CMD-01",
                "I19-SPLIT-01",
                "I19-LAUNCH-01",
                "I19-INIT-01",
                "I19-VALIDATE-01",
                "I19-BOUND-01",
                "I19-DOC-01",
            },
        )
        self.assertEqual(
            {row["requirement"] for row in i19_rows},
            {f"I19-R{index}" for index in range(1, 6)},
        )
        self.assertEqual(
            [row["supersedes"] for row in i19_rows if row.get("supersedes") is not None],
            ["MX-EXIST-04"],
        )

    def test_i19_overlay_rejects_duplicate_and_wrong_version(self):
        base = ledger("2.4.1", [{"id": "I18-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [
            {"id": "I19-1", "surface_key": "beta"},
            {"id": "I19-2", "surface_key": "beta"},
        ])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)
        wrong = ledger("2.4.1", [{"id": "I19-1", "surface_key": "gamma"}])
        wrong["upstream"]["version"] = "2.5.0"
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, wrong)
        duplicate_base = ledger("2.4.1", [{"id": "I18-1", "surface_key": "beta"}])
        overlapping = ledger("2.4.1", [{"id": "I19-1", "surface_key": "beta"}])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(duplicate_base, overlapping)

    def test_i17_overlay_rejects_duplicate_and_wrong_version(self):
        base = ledger("2.4.1", [{"id": "I16-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [
            {"id": "I17-1", "surface_key": "beta"},
            {"id": "I17-2", "surface_key": "beta"},
        ])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)
        wrong = ledger("2.4.1", [{"id": "17-1", "surface_key": "gamma"}])
        wrong["upstream"]["version"] = "2.5.0"
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, wrong)

    def test_i16_overlay_rejects_duplicate_and_wrong_version(self):
        base = ledger("2.4.1", [{"id": "I15-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [
            {"id": "I16-1", "surface_key": "beta"},
            {"id": "I16-2", "surface_key": "beta"},
        ])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)
        wrong = ledger("2.4.1", [{"id": "I16-1", "surface_key": "gamma"}])
        wrong["upstream"]["version"] = "2.5.0"
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, wrong)

    def test_same_version_wrong_direction_is_rejected(self):
        base = ledger("2.4.1", [{"id": "I9-1", "surface_key": "alpha"}])
        overlay = ledger("2.3.0", [{"id": "I15-1", "surface_key": "beta"}])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)

    def test_duplicate_surface_key_is_rejected(self):
        base = ledger("2.3.0", [{"id": "I9-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I14-1", "surface_key": "alpha"}])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)

    def test_wrong_versions_are_rejected(self):
        base = ledger("2.2.0", [])
        overlay = ledger("2.3.0", [])
        with self.assertRaises(SystemExit):
            merge_parity_overlay.merge(base, overlay)

    def test_check_mode_detects_a_stale_output(self):
        base = ledger("2.3.0", [{"id": "I9-1", "surface_key": "alpha"}])
        overlay = ledger("2.4.1", [{"id": "I14-1", "surface_key": "beta"}])
        with tempfile.TemporaryDirectory() as directory:
            directory = pathlib.Path(directory)
            (directory / "base.json").write_text(json.dumps(base))
            (directory / "overlay.json").write_text(json.dumps(overlay))
            (directory / "out.json").write_text("stale\n")
            result = merge_parity_overlay.main(
                [
                    "--base",
                    str(directory / "base.json"),
                    "--overlay",
                    str(directory / "overlay.json"),
                    "--output",
                    str(directory / "out.json"),
                    "--check",
                ]
            )
            self.assertEqual(result, 1)
            merge_parity_overlay.main(
                [
                    "--base",
                    str(directory / "base.json"),
                    "--overlay",
                    str(directory / "overlay.json"),
                    "--output",
                    str(directory / "out.json"),
                ]
            )
            result = merge_parity_overlay.main(
                [
                    "--base",
                    str(directory / "base.json"),
                    "--overlay",
                    str(directory / "overlay.json"),
                    "--output",
                    str(directory / "out.json"),
                    "--check",
                ]
            )
            self.assertEqual(result, 0)


if __name__ == "__main__":
    unittest.main()
