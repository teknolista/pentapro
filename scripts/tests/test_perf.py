import importlib.util
import pathlib
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "engine" / "perf.py"
spec = importlib.util.spec_from_file_location("perf", SCRIPT)
perf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(perf)


class PerfTests(unittest.TestCase):
    def test_percentile_nearest_rank(self):
        samples = [1.0, 2.0, 3.0, 4.0, 5.0]
        self.assertEqual(perf.percentile(samples, 0.50), 3.0)
        self.assertEqual(perf.percentile(samples, 0.95), 5.0)
        self.assertEqual(perf.percentile([7.0], 0.95), 7.0)
        with self.assertRaises(ValueError):
            perf.percentile([], 0.5)

    def test_alpha_id_is_alpha_only_and_unique(self):
        values = [perf.alpha_id("capability", index) for index in range(100)]
        self.assertEqual(len(set(values)), 100)
        self.assertTrue(all(value.isalpha() and value.islower() for value in values))
        self.assertEqual(values[0], "capabilitya")

    def test_corpus_shape(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            perf.write_corpus(root, specs=2, requirements_per_spec=3, changes=2)
            specs = sorted((root / "openspec/specs").iterdir())
            changes = sorted((root / "openspec/changes").glob("change-*"))
            self.assertEqual(len(specs), 2)
            self.assertEqual(len(changes), 2)
            body = (specs[0] / "spec.md").read_text()
            self.assertEqual(body.count("### Requirement:"), 3)
            self.assertTrue((changes[0] / "specs").is_dir())
            self.assertTrue((root / "openspec/config.yaml").is_file())

    def test_measure_records_samples(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            result = perf.measure(
                [sys.executable, "-c", "pass"], root, 3, dict(**__import__("os").environ)
            )
            self.assertEqual(result["iterations"], 3)
            self.assertLessEqual(result["min_ms"], result["p50_ms"])
            self.assertLessEqual(result["p50_ms"], result["p95_ms"])


if __name__ == "__main__":
    unittest.main()
