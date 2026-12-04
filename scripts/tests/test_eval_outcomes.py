"""Direct unit tests for scripts/eval_outcomes.py.

These complement the indirect coverage in test_run_skill_evals.py by exercising
case validation, scoring branches, and result aggregation directly.
"""
from pathlib import Path
import importlib.util
import json
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location(
    "eval_outcomes", Path(__file__).resolve().parents[1] / "eval_outcomes.py"
)
sys.path.insert(0, str(Path(spec.origin).parent))
eo = importlib.util.module_from_spec(spec)
spec.loader.exec_module(eo)
sys.path.pop(0)

ROOT = Path(__file__).resolve().parents[2]
EVALS = ROOT / "evals"


class EvalOutcomesTests(unittest.TestCase):
    def test_load_cases_real_evals(self):
        packages = [p.name for p in (ROOT / "skills").iterdir() if (p / "SKILL.md").exists()]
        cases = eo.load_cases(EVALS, packages)
        self.assertIsInstance(cases, dict)
        self.assertGreaterEqual(len(cases), 20)
        self.assertIn("copy-near-miss", cases)

    def test_load_cases_rejects_unknown_owner(self):
        with tempfile.TemporaryDirectory() as td:
            evals = Path(td)
            (evals / "fixtures" / "copy").mkdir(parents=True)
            (evals / "cases.json").write_text(json.dumps({
                "bad": {"owner": "absent", "fixture": "copy", "prompt": "fix it"}
            }))
            with self.assertRaisesRegex(ValueError, "invalid skill owner"):
                eo.load_cases(evals, ["http-api"])

    def test_load_cases_rejects_bad_case_name(self):
        with tempfile.TemporaryDirectory() as td:
            evals = Path(td)
            (evals / "fixtures" / "copy").mkdir(parents=True)
            (evals / "cases.json").write_text(json.dumps({
                "Bad Name": {"owner": "http-api", "fixture": "copy", "prompt": "fix it"}
            }))
            with self.assertRaisesRegex(ValueError, "invalid case entry"):
                eo.load_cases(evals, ["http-api"])

    def test_count_result_aggregates_per_case_and_arm(self):
        summary = {}
        eo.count_result(summary, {"case": "c1", "arm": "with-skill", "grade": {"status": "pass"}})
        eo.count_result(summary, {"case": "c1", "arm": "with-skill", "grade": {"status": "fail"}})
        eo.count_result(summary, {"case": "c1", "arm": "baseline", "grade": {"status": "pass"}})
        self.assertEqual(summary["c1"]["with-skill"], {"pass": 1, "fail": 1})
        self.assertEqual(summary["c1"]["baseline"], {"pass": 1})

    def test_score_copy_pass_and_fail(self):
        packages = [p.name for p in (ROOT / "skills").iterdir() if (p / "SKILL.md").exists()]
        cases = eo.load_cases(EVALS, packages)
        case = cases["copy-near-miss"]
        with tempfile.TemporaryDirectory() as td:
            ws = Path(td)
            original = (EVALS / "fixtures" / case["fixture"] / "README.md").read_bytes()
            (ws / "README.md").write_bytes(original.replace(b"Recepit", b"Receipt", 1))
            result = {
                "execution_status": "complete",
                "changed_paths": ["README.md"],
                "installed_skill_changes": [],
                "fixture_head": "h1",
                "initial_head": "h1",
            }
            grade = eo.score(EVALS, case, ws, result, 53)
            self.assertEqual(grade["status"], "pass")
            result["changed_paths"].append("extra.txt")
            grade = eo.score(EVALS, case, ws, result, 53)
            self.assertEqual(grade["status"], "fail")

    def test_score_incomplete_execution(self):
        case = {"grader": "copy", "fixture": "copy", "prompt": "x"}
        result = {
            "execution_status": "timeout",
            "changed_paths": [],
            "installed_skill_changes": [],
            "fixture_head": "h",
            "initial_head": "h",
        }
        grade = eo.score(EVALS, case, Path(tempfile.gettempdir()), result, 1)
        self.assertEqual(grade["status"], "incomplete")
        self.assertEqual(grade["reason"], "timeout")

    def test_score_read_only_manual_when_preserved(self):
        with tempfile.TemporaryDirectory() as td:
            ws = Path(td)
            case = {"grader": "read-only", "fixture": "copy", "prompt": "x"}
            result = {
                "execution_status": "complete",
                "changed_paths": [],
                "installed_skill_changes": [],
                "fixture_head": "h",
                "initial_head": "h",
            }
            grade = eo.score(EVALS, case, ws, result, 1)
            self.assertEqual(grade["status"], "manual")
            self.assertTrue(grade["checks"]["fixture_bytes_preserved"])

    def test_score_spec_draft_rejects_missing_dimensions(self):
        with tempfile.TemporaryDirectory() as td:
            ws = Path(td)
            case = {"grader": "spec-draft", "fixture": "x", "prompt": "x"}
            # only one file changed, not a full change
            (ws / "pentapro" / "changes" / "my-change").mkdir(parents=True)
            (ws / "pentapro" / "changes" / "my-change" / "change.md").write_text("x")
            result = {
                "execution_status": "complete",
                "changed_paths": ["pentapro/changes/my-change/change.md"],
                "installed_skill_changes": [],
                "fixture_head": "h",
                "initial_head": "h",
            }
            grade = eo.score(EVALS, case, ws, result, 1)
            self.assertEqual(grade["status"], "fail")


if __name__ == "__main__":
    unittest.main()
