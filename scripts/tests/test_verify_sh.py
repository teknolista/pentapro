"""Structural and CI-parity controls for scripts/verify.sh."""

from __future__ import annotations

import os
from pathlib import Path
import shutil
import stat
import subprocess
import tempfile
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
HOST_CHECK_COMMAND = (
    'PRO5_BIN=; for candidate in target/debug/pro5 "$(command -v pro5 || true)"; '
    'do if [ -n "$candidate" ] && [ -x "$candidate" ] && "$candidate" host check --help >/dev/null 2>&1; '
    'then PRO5_BIN="$candidate"; break; fi; done; '
    'if [ -n "$PRO5_BIN" ]; then "$PRO5_BIN" host check --project . --templates skills/setup-pentapro/assets/agents --json >/dev/null; '
    'else echo "Pro5 host check unavailable or incompatible (skipped)" >&2; fi'
)
CI_HOST_CHECK_COMMAND = (
    "target/debug/pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json >/dev/null"
)
SKILLS_MIRROR_COMMAND = (
    "if [ -e .agents/skills ]; then diff -rq -x __pycache__ skills .agents/skills; fi"
)
PLUGIN_MIRROR_COMMAND = (
    "if [ -e .agents/plugin ]; then diff -rq -x __pycache__ plugin .agents/plugin; fi"
)
LOCAL_ONLY_COMMANDS = (SKILLS_MIRROR_COMMAND, PLUGIN_MIRROR_COMMAND)
UNTRACKED_WHITESPACE_COMMAND = r"""git ls-files --others --exclude-standard -z | xargs -0 -r sh -c 'for f do out=$(git diff --no-index --check -- /dev/null "$f" 2>&1); rc=$?; if [ "$rc" -gt 1 ]; then printf "%s\n" "$out" >&2; exit 1; fi; done' sh"""
EXPECTED_COMMANDS = [
    "python3 scripts/package_plugin.py --check",
    "python3 scripts/validate_collection.py",
    "python3 scripts/check_script_inventory.py",
    "python3 scripts/run_skill_evals.py --check-cases",
    "python3 evals/check_factory_journey.py",
    HOST_CHECK_COMMAND,
    SKILLS_MIRROR_COMMAND,
    PLUGIN_MIRROR_COMMAND,
    "python3 -m unittest discover -s scripts/tests",
    "node skills/pr-quiz/scripts/tests/workflow.cjs",
    "node --test scripts/tests/test_opencode_plugin.mjs",
    "git diff HEAD --check",
    UNTRACKED_WHITESPACE_COMMAND,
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
        if command in LOCAL_ONLY_COMMANDS:
            if any(command in line for line in lines):
                raise AssertionError(f"local-only mirror command must not run in CI: {command}")
            continue
        if command == HOST_CHECK_COMMAND:
            if CI_HOST_CHECK_COMMAND not in lines:
                raise AssertionError("missing direct CI host check command")
            if any(
                "host check --help" in line or "unavailable or incompatible (skipped)" in line
                for line in lines
            ):
                raise AssertionError("CI must not probe or skip the built host check")
            continue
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
            (HOST_CHECK_COMMAND, "# " + HOST_CHECK_COMMAND),
            (SKILLS_MIRROR_COMMAND, "# " + SKILLS_MIRROR_COMMAND),
            (SKILLS_MIRROR_COMMAND, SKILLS_MIRROR_COMMAND.replace("diff -rq -x __pycache__", "diff -rq")),
            (PLUGIN_MIRROR_COMMAND, "# " + PLUGIN_MIRROR_COMMAND),
            (PLUGIN_MIRROR_COMMAND, PLUGIN_MIRROR_COMMAND.replace("diff -rq -x __pycache__", "diff -rq")),
            (UNTRACKED_WHITESPACE_COMMAND, "# " + UNTRACKED_WHITESPACE_COMMAND),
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
        self.assertIn("host check --help", HOST_CHECK_COMMAND)
        self.assertIn("unavailable or incompatible (skipped)", HOST_CHECK_COMMAND)
        self.assertIn("git diff --no-index --check", UNTRACKED_WHITESPACE_COMMAND)
        self.assertIn(CI_HOST_CHECK_COMMAND, workflow)
        for old, new in (
            ("python3 scripts/validate_collection.py", "# python3 scripts/validate_collection.py"),
            ("test ! -e .agents/skills", "# test ! -e .agents/skills"),
            ('git diff --check "$BASE_REVISION" HEAD --', '# git diff --check "$BASE_REVISION" HEAD --'),
            (CI_HOST_CHECK_COMMAND, "# " + CI_HOST_CHECK_COMMAND),
            (CI_HOST_CHECK_COMMAND, CI_HOST_CHECK_COMMAND + " || true"),
            (CI_HOST_CHECK_COMMAND, HOST_CHECK_COMMAND),
            (UNTRACKED_WHITESPACE_COMMAND, "# " + UNTRACKED_WHITESPACE_COMMAND),
        ):
            self.assertIn(old, workflow)
            with self.assertRaises(AssertionError, msg=f"CI mutation not detected: {old} -> {new}"):
                assert_ci_contract(workflow.replace(old, new, 1))
        for mirror_command in LOCAL_ONLY_COMMANDS:
            self.assertNotIn(mirror_command, workflow)
            with self.assertRaises(AssertionError, msg=f"CI must reject mirror command: {mirror_command}"):
                assert_ci_contract(workflow.replace("test ! -e .agents/skills", "test ! -e .agents/skills\n          " + mirror_command, 1))

    def test_mirror_guard_passes_matches_skips_absent_and_surfaces_drift(self):
        for label, canonical, mirror, command in (
            ("skills", "skills", ".agents/skills", SKILLS_MIRROR_COMMAND),
            ("plugin", "plugin", ".agents/plugin", PLUGIN_MIRROR_COMMAND),
        ):
            with self.subTest(label=label), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                (root / canonical).mkdir(parents=True)
                (root / canonical / "sample.txt").write_text("canonical\n", encoding="utf-8")
                absent = subprocess.run(
                    ["bash", "-c", command], cwd=root, capture_output=True, text=True
                )
                self.assertEqual(absent.returncode, 0, absent.stderr)
                mirror_path = root / mirror
                shutil.copytree(root / canonical, mirror_path)
                matching = subprocess.run(
                    ["bash", "-c", command], cwd=root, capture_output=True, text=True
                )
                self.assertEqual(matching.returncode, 0, matching.stderr)
                (mirror_path / "sample.txt").write_text("drifted\n", encoding="utf-8")
                drift = subprocess.run(
                    ["bash", "-c", command], cwd=root, capture_output=True, text=True
                )
                self.assertNotEqual(drift.returncode, 0)
                output = drift.stdout + drift.stderr
                self.assertIn("sample.txt", output)
                self.assertIn("differ", output)


class VerifyCommandBehaviorTests(unittest.TestCase):
    def test_host_check_capability_preflight_and_untracked_whitespace(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            binary_dir = root / "bin"
            binary_dir.mkdir()
            fake = binary_dir / "pro5"
            fake.write_text(
                "#!/bin/sh\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ] && [ \"$3\" = --help ]; then exit 2; fi\n"
                "exit 1\n"
            )
            fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
            env = os.environ.copy()
            env["PATH"] = f"{binary_dir}:/usr/bin:/bin"
            skipped = subprocess.run(
                ["bash", "-c", HOST_CHECK_COMMAND],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(skipped.returncode, 0, skipped.stderr)
            self.assertIn("unavailable or incompatible (skipped)", skipped.stderr)

            fake.write_text(
                "#!/bin/sh\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ] && [ \"$3\" = --help ]; then exit 0; fi\n"
                "exit 1\n"
            )
            fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
            drift = subprocess.run(
                ["bash", "-c", HOST_CHECK_COMMAND],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(drift.returncode, 0)

        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / "clean.txt").write_text("ok\n")
            clean = subprocess.run(
                ["bash", "-c", UNTRACKED_WHITESPACE_COMMAND],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertEqual(clean.returncode, 0, clean.stderr)
            (root / "dirty.txt").write_text("bad \n")
            dirty = subprocess.run(
                ["bash", "-c", UNTRACKED_WHITESPACE_COMMAND],
                cwd=root,
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(dirty.returncode, 0)
            self.assertIn("trailing whitespace", dirty.stderr)

    def test_host_check_prefers_compatible_target_then_falls_back_to_path(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            target_dir = root / "target/debug"
            target_dir.mkdir(parents=True)
            target_bin = target_dir / "pro5"
            target_bin.write_text(
                "#!/bin/sh\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ] && [ \"$3\" = --help ]; then exit 2; fi\n"
                "exit 0\n"
            )
            target_bin.chmod(target_bin.stat().st_mode | stat.S_IXUSR)
            binary_dir = root / "bin"
            binary_dir.mkdir()
            path_bin = binary_dir / "pro5"
            path_bin.write_text(
                "#!/bin/sh\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ] && [ \"$3\" = --help ]; then exit 0; fi\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ]; then printf path > \"$FRF_MARKER\"; fi\n"
                "exit 0\n"
            )
            path_bin.chmod(path_bin.stat().st_mode | stat.S_IXUSR)
            marker = root / "marker"
            env = os.environ.copy()
            env["PATH"] = f"{binary_dir}:/usr/bin:/bin"
            env["FRF_MARKER"] = str(marker)
            fallback = subprocess.run(
                ["bash", "-c", HOST_CHECK_COMMAND],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(fallback.returncode, 0, fallback.stderr)
            self.assertNotIn("skipped", fallback.stderr)
            self.assertEqual(marker.read_text(), "path")

            target_bin.write_text(
                "#!/bin/sh\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ] && [ \"$3\" = --help ]; then exit 0; fi\n"
                "if [ \"$1\" = host ] && [ \"$2\" = check ]; then printf target > \"$FRF_MARKER\"; fi\n"
                "exit 0\n"
            )
            target_bin.chmod(target_bin.stat().st_mode | stat.S_IXUSR)
            marker.unlink()
            preferred = subprocess.run(
                ["bash", "-c", HOST_CHECK_COMMAND],
                cwd=root,
                env=env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(preferred.returncode, 0, preferred.stderr)
            self.assertEqual(marker.read_text(), "target")


if __name__ == "__main__":
    unittest.main()
