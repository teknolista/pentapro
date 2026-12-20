"""Structural and CI-parity controls for scripts/verify.sh."""

from __future__ import annotations

from pathlib import Path
import unittest

import yaml

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / "scripts" / "verify.sh"
WORKFLOW = ROOT / ".github" / "workflows" / "validate.yml"
PREAMBLE = [
    "set -euo pipefail",
    'cd "$(dirname "$0")/.."',
    "export PYTHONDONTWRITEBYTECODE=1",
]
EXPECTED_COMMANDS = [
    "python3 scripts/package_plugin.py --check",
    "python3 scripts/validate_collection.py",
    "python3 scripts/check_script_inventory.py",
    "python3 scripts/run_skill_evals.py --check-cases",
    "python3 evals/check_factory_journey.py",
    "python3 -m unittest discover -s scripts/tests",
    "node skills/pr-quiz/scripts/tests/workflow.cjs",
    "node --test scripts/tests/test_opencode_plugin.mjs",
    "git diff HEAD --check",
]


def active_lines(text: str) -> list[str]:
    lines = []
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        lines.append(line)
    return lines


def script_commands(text: str) -> list[str]:
    return [line for line in active_lines(text) if line not in PREAMBLE]


def workflow_text() -> str:
    return WORKFLOW.read_text(encoding="utf-8")


def workflow_active_lines(text: str) -> list[str]:
    data = yaml.safe_load(text)
    steps = data["jobs"]["validate"]["steps"]
    lines = []
    for step in steps:
        if step.get("if", "true") == "steps.scope.outputs.receipts_only == 'true'":
            continue
        lines.extend(active_lines(step.get("run", "")))
    return lines


def assert_verify_contract(text: str) -> None:
    lines = active_lines(text)
    if lines[: len(PREAMBLE)] != PREAMBLE:
        raise AssertionError(
            f"verify preamble must be the exact ordered prefix {PREAMBLE!r}, got {lines[: len(PREAMBLE)]!r}"
        )
    if script_commands(text) != EXPECTED_COMMANDS:
        raise AssertionError(
            f"verify commands differ: {script_commands(text)!r} != {EXPECTED_COMMANDS!r}"
        )
    comment_lines = [raw.strip() for raw in text.splitlines() if raw.strip().startswith("#")]
    if not any("CI additionally asserts a clean checkout has no untracked .agents/skills install" in line for line in comment_lines):
        raise AssertionError("missing declared CI-only clean-checkout comment")
    if not any("`test ! -e .agents/skills`" in line for line in comment_lines):
        raise AssertionError("missing declared CI-only clean-checkout command mention")
    if any(line.startswith("test ! -e .agents/skills") for line in lines):
        raise AssertionError("clean-checkout CI-only assertion must not run locally")


def assert_ci_contract(text: str) -> None:
    lines = workflow_active_lines(text)
    for command in EXPECTED_COMMANDS:
        if command == "git diff HEAD --check":
            if not any(line.startswith("git diff --check ") and "--check" in line for line in lines):
                raise AssertionError("missing active CI base-diff whitespace check")
            if "git show --format= --check HEAD --" not in lines:
                raise AssertionError("missing active CI show-check fallback")
            continue
        if command == "python3 -m unittest discover -s scripts/tests":
            if not any(
                line == command or line == command + " -v"
                for line in lines
            ):
                raise AssertionError("missing active CI unittest command")
            continue
        if command not in lines:
            raise AssertionError(f"missing active CI command: {command}")
    if "test ! -e .agents/skills" not in lines:
        raise AssertionError("missing active CI clean-checkout assertion")


class VerifyScriptTests(unittest.TestCase):
    def test_verify_script_structure(self):
        text = VERIFY.read_text(encoding="utf-8")
        self.assertIn("set -euo pipefail", text)
        self.assertIn('cd "$(dirname "$0")/.."', text)
        self.assertIn("export PYTHONDONTWRITEBYTECODE=1", text)
        self.assertIn("test ! -e .agents/skills", text)
        assert_verify_contract(text)

    def test_verify_commands_are_mirrored_in_ci_without_receipt_shortcut(self):
        assert_ci_contract(workflow_text())

    def test_clean_checkout_step_is_declared_ci_only(self):
        verify = VERIFY.read_text(encoding="utf-8")
        self.assertRegex(verify, r"# CI additionally asserts a clean checkout has no untracked \.agents/skills install")
        self.assertIn("test ! -e .agents/skills", workflow_active_lines(workflow_text()))
        self.assertNotIn("test ! -e .agents/skills", script_commands(verify))

    def test_mutations_disable_verify_and_ci_safeguards(self):
        verify = VERIFY.read_text(encoding="utf-8")
        assert_verify_contract(verify)
        moved_cd = verify.replace('cd "$(dirname "$0")/.."\n', "").rstrip() + '\ncd "$(dirname "$0")/.."\n'
        moved_export = verify.replace("export PYTHONDONTWRITEBYTECODE=1\n", "").rstrip() + "\nexport PYTHONDONTWRITEBYTECODE=1\n"
        for old, new in (
            ("set -euo pipefail", "# set -euo pipefail"),
            ('cd "$(dirname "$0")/.."', 'cd "$(dirname "$0")/../.."'),
            ("export PYTHONDONTWRITEBYTECODE=1", "# export PYTHONDONTWRITEBYTECODE=1"),
            ("python3 scripts/validate_collection.py", "# python3 scripts/validate_collection.py"),
        ):
            self.assertIn(old, verify)
            with self.assertRaises(AssertionError, msg=f"mutation not detected: {old} -> {new}"):
                assert_verify_contract(verify.replace(old, new, 1))
        with self.assertRaises(AssertionError, msg="moved cd must fail"):
            assert_verify_contract(moved_cd)
        with self.assertRaises(AssertionError, msg="moved bytecode env must fail"):
            assert_verify_contract(moved_export)
        workflow = workflow_text()
        assert_ci_contract(workflow)
        for old, new in (
            ("python3 scripts/validate_collection.py", "# python3 scripts/validate_collection.py"),
            ("test ! -e .agents/skills", "# test ! -e .agents/skills"),
            ('git diff --check "$BASE_REVISION" HEAD --', '# git diff --check "$BASE_REVISION" HEAD --'),
        ):
            self.assertIn(old, workflow)
            with self.assertRaises(AssertionError, msg=f"CI mutation not detected: {old} -> {new}"):
                assert_ci_contract(workflow.replace(old, new, 1))


if __name__ == "__main__":
    unittest.main()
