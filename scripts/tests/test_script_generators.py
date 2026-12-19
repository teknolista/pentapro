"""Direct controls for maintenance-only generator scripts."""
import hashlib
import json
import pathlib
import shutil
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY_SCRIPT = ROOT / "scripts" / "engine" / "generate_completion_registry.mjs"
FUZZ_SCRIPT = ROOT / "test" / "fixtures" / "generate-i3-fuzz.mjs"
NODE = shutil.which("node")
GIT = shutil.which("git")


@unittest.skipUnless(NODE and GIT, "node and git are required")
class GeneratorTests(unittest.TestCase):
    def setUp(self):
        self.temp = pathlib.Path(self.enterContext(__import__("tempfile").TemporaryDirectory()))

    def run_script(self, script, *args):
        return subprocess.run(
            [NODE, str(script), *map(str, args)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )

    def git(self, repo, *args):
        completed = subprocess.run(
            [
                GIT,
                "-C",
                str(repo),
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "commit.gpgsign=false",
                *args,
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)
        return completed.stdout.strip()

    def registry_oracle(self):
        oracle = self.temp / "oracle"
        module_dir = oracle / "dist" / "core" / "completions"
        module_dir.mkdir(parents=True)
        (oracle / "package.json").write_text(
            json.dumps({"name": "fixture-openspec", "version": "9.9.9", "type": "module"})
        )
        (module_dir / "command-registry.js").write_text(
            'export const COMMAND_REGISTRY = {commands: [{name: "alpha", flags: []}]};\n'
        )
        self.git(oracle, "init", "-q")
        self.git(oracle, "add", ".")
        self.git(oracle, "commit", "-q", "-m", "fixture")
        return oracle

    def test_registry_generator_missing_oracle_fails_closed(self):
        out = self.temp / "registry.json"
        result = self.run_script(REGISTRY_SCRIPT, "--oracle", self.temp / "missing", "--out", out)
        self.assertEqual(result.returncode, 2)
        self.assertIn("Could not load", result.stderr)
        self.assertFalse(out.exists())

    def test_registry_generator_write_check_record_and_missing_output(self):
        oracle = self.registry_oracle()
        out = self.temp / "registry.json"
        record_path = self.temp / "record.json"

        written = self.run_script(REGISTRY_SCRIPT, "--oracle", oracle, "--out", out)
        self.assertEqual(written.returncode, 0, written.stderr)
        rendered = out.read_text()
        self.assertEqual(
            rendered,
            json.dumps({"commands": [{"name": "alpha", "flags": []}]}, indent=2) + "\n",
        )
        check = self.run_script(REGISTRY_SCRIPT, "--oracle", oracle, "--out", out, "--check")
        self.assertEqual(check.returncode, 0, check.stderr)
        self.assertIn("Completion registry matches", check.stdout)

        out.write_text("changed\n")
        mismatch = self.run_script(REGISTRY_SCRIPT, "--oracle", oracle, "--out", out, "--check")
        self.assertEqual(mismatch.returncode, 1)
        self.assertIn("Completion registry differs", mismatch.stderr)

        missing = self.run_script(
            REGISTRY_SCRIPT, "--oracle", oracle, "--out", self.temp / "absent.json", "--check"
        )
        self.assertEqual(missing.returncode, 2)
        self.assertIn("Could not read", missing.stderr)

        recorded = self.run_script(
            REGISTRY_SCRIPT, "--oracle", oracle, "--out", out, "--record", record_path
        )
        self.assertEqual(recorded.returncode, 0, recorded.stderr)
        record = json.loads(record_path.read_text())
        module = oracle / "dist" / "core" / "completions" / "command-registry.js"
        module_digest = hashlib.sha256(module.read_bytes()).digest()
        expected_tree = hashlib.sha256()
        expected_tree.update(b"core/completions/command-registry.js\0")
        expected_tree.update(module_digest)
        self.assertEqual(
            record,
            {
                "schema_version": 1,
                "package": "fixture-openspec",
                "version": "9.9.9",
                "commit": self.git(oracle, "rev-parse", "HEAD"),
                "dist_tree_sha256": expected_tree.hexdigest(),
                "node_version": subprocess.check_output([NODE, "--version"], text=True).strip(),
                "registry_sha256": hashlib.sha256(out.read_bytes()).hexdigest(),
            },
        )

    def test_i3_fuzz_generator_refuses_missing_args_and_wrong_revision(self):
        missing = self.run_script(FUZZ_SCRIPT)
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("expected upstream checkout and output path", missing.stderr)

        source = self.temp / "source"
        source.mkdir()
        self.git(source, "init", "-q")
        (source / "marker.txt").write_text("fixture\n")
        self.git(source, "add", ".")
        self.git(source, "commit", "-q", "-m", "wrong revision")
        output = self.temp / "fuzz.json"
        wrong = self.run_script(FUZZ_SCRIPT, source, output)
        self.assertNotEqual(wrong.returncode, 0)
        self.assertIn("unexpected upstream revision", wrong.stderr)
        self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
