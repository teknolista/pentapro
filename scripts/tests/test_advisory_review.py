import importlib.util
import pathlib
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "engine" / "advisory_review.py"
spec = importlib.util.spec_from_file_location("advisory_review", SCRIPT)
advisory_review = importlib.util.module_from_spec(spec)
spec.loader.exec_module(advisory_review)


def write_advisory(root, package, advisory_id, patched, unaffected=(), withdrawn=None):
    directory = root / "crates" / package
    directory.mkdir(parents=True, exist_ok=True)
    lines = ["```toml", "[advisory]", f'id = "{advisory_id}"', f'package = "{package}"']
    if withdrawn:
        lines.append(f'withdrawn = "{withdrawn}"')
    lines += ["[versions]", "patched = [" + ", ".join(f'"{p}"' for p in patched) + "]"]
    if unaffected:
        lines += ["unaffected = [" + ", ".join(f'"{u}"' for u in unaffected) + "]"]
    lines += ["```", "", "# Advisory", ""]
    (directory / f"{advisory_id}.md").write_text("\n".join(lines))


def write_lock(root, packages):
    lines = ["version = 3", ""]
    for name, version in packages:
        lines += ["[[package]]", f'name = "{name}"', f'version = "{version}"', ""]
    (root / "Cargo.lock").write_text("\n".join(lines))


class AdvisoryReviewTest(unittest.TestCase):
    def test_patched_and_unaffected_versions_pass(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "alpha", "RUSTSEC-0001", [">= 1.2.0"], ["< 1.0.0"])
            write_lock(root, [("alpha", "1.2.3")])
            result = advisory_review.review(root / "Cargo.lock", db)
            self.assertEqual(result["status"], "pass")
            self.assertEqual(result["findings"], [])

    def test_affected_version_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "alpha", "RUSTSEC-0002", [">= 1.2.0"], ["< 1.0.0"])
            write_lock(root, [("alpha", "1.1.0")])
            result = advisory_review.review(root / "Cargo.lock", db)
            self.assertEqual(result["status"], "fail")
            self.assertEqual(result["findings"][0]["advisory"], "RUSTSEC-0002")

    def test_compound_requirement_is_a_conjunction(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "beta", "RUSTSEC-0003", [">= 0.8.4, < 0.9.0"])
            write_lock(root, [("beta", "0.8.6")])
            self.assertEqual(advisory_review.review(root / "Cargo.lock", db)["status"], "pass")
            write_lock(root, [("beta", "0.9.1")])
            self.assertEqual(advisory_review.review(root / "Cargo.lock", db)["status"], "fail")

    def test_withdrawn_advisory_is_ignored(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "gamma", "RUSTSEC-0004", [">= 2.0.0"], withdrawn="2026-01-01")
            write_lock(root, [("gamma", "1.0.0")])
            result = advisory_review.review(root / "Cargo.lock", db)
            self.assertEqual(result["status"], "pass")
            self.assertEqual(result["advisories_withdrawn_matching"], 1)

    def test_unrelated_packages_are_not_counted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "delta", "RUSTSEC-0005", [">= 9.0.0"])
            write_lock(root, [("epsilon", "0.1.0")])
            result = advisory_review.review(root / "Cargo.lock", db)
            self.assertEqual(result["advisories_matching_locked_packages"], 0)

    def test_missing_database_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            write_lock(root, [("alpha", "1.0.0")])
            with self.assertRaises(ValueError):
                advisory_review.review(root / "Cargo.lock", root / "absent")

    def test_empty_database_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            (db / "crates").mkdir(parents=True)
            write_lock(root, [("alpha", "1.0.0")])
            with self.assertRaises(ValueError):
                advisory_review.review(root / "Cargo.lock", db)

    def test_malformed_advisory_fails_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            directory = db / "crates" / "alpha"
            directory.mkdir(parents=True)
            (directory / "RUSTSEC-0009.md").write_text("not a toml block\n")
            write_lock(root, [("alpha", "1.0.0")])
            with self.assertRaises(ValueError):
                advisory_review.review(root / "Cargo.lock", db)

    def test_bare_version_uses_cargo_caret_semantics(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            write_advisory(db, "aws", "RUSTSEC-0010", ["0.54.2"])
            write_lock(root, [("aws", "0.54.3")])
            self.assertEqual(advisory_review.review(root / "Cargo.lock", db)["status"], "pass")
            write_lock(root, [("aws", "0.55.0")])
            self.assertEqual(advisory_review.review(root / "Cargo.lock", db)["status"], "fail")

    def test_informational_advisory_is_a_warning(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            db = root / "db"
            directory = db / "crates" / "alpha"
            directory.mkdir(parents=True)
            (directory / "RUSTSEC-0011.md").write_text(
                "```toml\n[advisory]\nid = \"RUSTSEC-0011\"\npackage = \"alpha\"\n"
                "informational = \"unmaintained\"\n[versions]\npatched = []\n```\n"
            )
            write_lock(root, [("alpha", "1.0.0")])
            result = advisory_review.review(root / "Cargo.lock", db)
            self.assertEqual(result["status"], "pass")
            self.assertEqual(result["informational"][0]["kind"], "unmaintained")

    def test_caret_bounds_for_zero_versions(self):
        cases = [
            ("^0", "0.4.0", True),
            ("^0", "1.0.0", False),
            ("^0.0", "0.4.0", False),
            ("^0.0", "0.0.9", True),
            ("0.0.1", "0.0.1", True),
            ("0.0.1", "0.0.2", False),
            ("^0.2.3", "0.2.9", True),
            ("^0.2.3", "0.3.0", False),
        ]
        for requirement, version, expected in cases:
            got = advisory_review.satisfies(advisory_review.parse_version(version), requirement)
            self.assertEqual(got, expected, f"{requirement} against {version}")


if __name__ == "__main__":
    unittest.main()
