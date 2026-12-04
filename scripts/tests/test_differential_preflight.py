import os
import subprocess
import sys
import tempfile
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "test" / "differential.py"
PINNED_SHA = "f1cd852f4edce22b8df9548a4df889172ca8ff25"


class DifferentialPreflightTests(unittest.TestCase):
    """Negative controls for the oracle identity gate.

    The full comparison needs a built pinned OpenSpec checkout and is a manual
    maintainer run. These tests exercise only the local preflight that must
    refuse an untrusted or incomplete oracle before any comparison starts.
    """

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.checkout = self.root / "oracle"
        (self.checkout / "bin").mkdir(parents=True)
        (self.checkout / "dist" / "cli").mkdir(parents=True)
        self.oracle = self.checkout / "bin" / "openspec.js"
        self.oracle.write_text("// oracle entry\n")
        (self.checkout / "dist" / "cli" / "index.js").write_text("// built oracle\n")
        (self.checkout / "pnpm-lock.yaml").write_text("lockfileVersion: '9'\n")
        self.engine = self.root / "pentapro"
        self.engine.write_text("#!/bin/sh\nexit 0\n")
        self.engine.chmod(0o755)
        self.fakebin = self.root / "fakebin"
        self.fakebin.mkdir()
        fake_git = self.fakebin / "git"
        fake_git.write_text(
            "#!/bin/sh\n"
            'case "$3 $4" in\n'
            '  "rev-parse --show-toplevel") printf \'%s\\n\' "' + str(self.checkout) + '"; exit 0 ;;\n'
            '  "rev-parse HEAD") printf \'%s\\n\' "${FAKE_SHA:-' + PINNED_SHA + '}"; exit 0 ;;\n'
            "esac\n"
            'if [ "$3" = "status" ]; then printf \'%s\' "${FAKE_DIRTY:-}"; exit 0; fi\n'
            "exit 1\n"
        )
        fake_git.chmod(0o755)

    def tearDown(self):
        self._tmp.cleanup()

    def invoke(self, oracle=None, engine=None, node=None, sha=None, dirty=None, argv=None):
        env = dict(os.environ, PATH=f"{self.fakebin}:{os.environ.get('PATH', '')}")
        if sha is not None:
            env["FAKE_SHA"] = sha
        if dirty is not None:
            env["FAKE_DIRTY"] = dirty
        if argv is None:
            argv = [
                sys.executable,
                str(SCRIPT),
                str(engine or self.engine),
                str(oracle or self.oracle),
                str(node or sys.executable),
            ]
        return subprocess.run(argv, capture_output=True, text=True, env=env, timeout=30)

    def assert_refused(self, result, text):
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("oracle identity preflight failed", result.stderr)
        self.assertIn(text, result.stderr)

    def test_wrong_pinned_sha_is_refused(self):
        self.assert_refused(self.invoke(sha="0" * 40), "upstream SHA mismatch")

    def test_dirty_oracle_checkout_is_refused(self):
        self.assert_refused(self.invoke(dirty="?? untracked\n"), "source changes")

    def test_missing_built_dist_is_refused(self):
        (self.checkout / "dist" / "cli" / "index.js").unlink()
        self.assert_refused(self.invoke(), "dist/cli/index.js is missing")

    def test_oracle_must_be_the_checkout_entrypoint(self):
        other = self.checkout / "other.js"
        other.write_text("// not the oracle entrypoint\n")
        self.assert_refused(self.invoke(oracle=other), "bin/openspec.js")

    def test_missing_engine_path_is_refused(self):
        self.assert_refused(self.invoke(engine=self.root / "missing"), "preflight failed")

    def test_usage_requires_three_operands(self):
        result = self.invoke(argv=[sys.executable, str(SCRIPT)])
        self.assert_refused(result, "usage:")


if __name__ == "__main__":
    unittest.main()
