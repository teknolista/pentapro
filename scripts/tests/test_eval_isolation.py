"""Dedicated unit tests for scripts/eval_isolation.py.

Rationale: eval_isolation builds the Linux Bubblewrap + seccomp sandbox used by
skill-eval grading. It is security-sensitive (mount exclusion, read-only
workspace, no network/children, resource ceilings), so indirect coverage only
via test_run_skill_evals.py is not sufficient. These tests exercise the pure,
host-safe surface without requiring bwrap, libseccomp, or root: path checks,
sandbox argv construction, and bootstrap constants.
"""
from pathlib import Path
import importlib.util
import sys
import tempfile
import unittest
from unittest import mock

_spec = importlib.util.spec_from_file_location(
    "eval_isolation", Path(__file__).resolve().parents[1] / "eval_isolation.py"
)
sys.path.insert(0, str(Path(_spec.origin).parent))
eval_isolation = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(eval_isolation)
sys.path.pop(0)


class EvalIsolationTests(unittest.TestCase):
    def test_workspace_and_limits_are_sane(self):
        self.assertEqual(eval_isolation.WORKSPACE, "/workspace")
        self.assertGreater(eval_isolation.SCRATCH_BYTES, 0)
        self.assertGreater(eval_isolation.ADDRESS_SPACE_BYTES,
                           eval_isolation.SCRATCH_BYTES)
        for token in ("RLIMIT_AS", "RLIMIT_FSIZE", "RLIMIT_CPU",
                      "RLIMIT_CORE", "RLIMIT_NOFILE", "os.execvp"):
            self.assertIn(token, eval_isolation.OFFLINE_BOOTSTRAP)

    def test_has_direct_path_accepts_regular_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            direct = Path(tmp) / "file.txt"
            direct.write_text("ok")
            self.assertTrue(eval_isolation.has_direct_path(direct))

    def test_has_direct_path_rejects_symlinks(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "real.txt"
            target.write_text("ok")
            link = Path(tmp) / "link.txt"
            link.symlink_to(target)
            self.assertFalse(eval_isolation.has_direct_path(link))
            # A missing non-symlink has no link to trick resolution.
            self.assertTrue(eval_isolation.has_direct_path(Path(tmp) / "missing.txt"))

    def test_command_requires_bubblewrap(self):
        with tempfile.TemporaryDirectory() as tmp:
            with mock.patch("shutil.which", return_value=None):
                with self.assertRaises(RuntimeError) as ctx:
                    eval_isolation.command(Path(tmp), {}, ["true"])
                self.assertIn("Bubblewrap", str(ctx.exception))

    def test_command_builds_expected_argv(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Path(tmp)
            # Patch the module's own shutil reference so this stays reliable
            # regardless of how shutil.which is resolved across Python/CI envs.
            with mock.patch.object(eval_isolation.shutil, "which", return_value="/usr/bin/bwrap"), \
                 mock.patch.object(eval_isolation.Path("/usr/bin/python3").__class__, "is_file",
                                   return_value=True):
                argv = eval_isolation.command(workspace, {}, ["true"])
                self.assertIn("--unshare-user", argv)
                self.assertIn("--unshare-pid", argv)
                self.assertIn("--die-with-parent", argv)
                self.assertIn("--clearenv", argv)
                self.assertIn("/workspace", argv)
                self.assertEqual(argv[-1], "true")
                # Read-only workspaces must never be bound writable.
                ro = eval_isolation.command(workspace, {}, ["true"], read_only=True)
                bind_index = ro.index(str(workspace)) - 1
                self.assertEqual(ro[bind_index], "--ro-bind")

    def test_offline_probe_source_asserts_key_controls(self):
        import inspect
        source = inspect.getsource(eval_isolation.probe_offline)
        for token in ("EROFS", "AF_INET", "os.fork()", "RLIMIT_AS", "ST_RDONLY"):
            self.assertIn(token, source)


if __name__ == "__main__":
    unittest.main()
