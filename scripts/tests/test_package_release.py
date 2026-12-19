import hashlib
import importlib.util
import io
import json
import pathlib
import subprocess
import sys
import tarfile
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "engine" / "package_release.py"


def load_module():
    spec = importlib.util.spec_from_file_location("package_release", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class PackageReleaseTests(unittest.TestCase):
    def setUp(self):
        self.module = load_module()
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)
        self.binary = self.root / "pro5"
        self.binary.write_bytes(b"#!/bin/sh\necho 'pro5 1.0.0'\n")
        self.binary.chmod(0o755)
        self.shim = self.root / "openspec"
        self.shim.write_bytes(b"#!/bin/sh\necho '2.4.1'\n")
        self.shim.chmod(0o755)
        self.metadata = self.root / "meta"
        self.metadata.mkdir()
        payloads = {
            "manifest.json": json.dumps({"schema_version": 1, "sbom": "sbom.cdx.json"}, indent=2) + "\n",
            "sbom.cdx.json": '{"bomFormat": "CycloneDX"}\n',
            "dependency-licenses.json": '{"dependencies": []}\n',
            "THIRD-PARTY-NOTICES.md": "# Third-party notices\n",
            "LICENSE": "MIT License\n",
            "OPENSPEC-LICENSE": "OpenSpec License\n",
        }
        for name, text in payloads.items():
            (self.metadata / name).write_text(text, encoding="utf-8")

    def package(self, output):
        return self.module.package_release(
            metadata=self.metadata,
            binary=self.binary,
            shim=self.shim,
            output=output,
            asset="pro5-linux-x64.tar.gz",
            prefix="pro5-linux-x64",
        )

    def test_packaging_is_deterministic_with_expected_members_and_checksums(self):
        first = self.root / "dist-one"
        second = self.root / "dist-two"
        self.package(first)
        self.package(second)
        names = sorted(path.name for path in first.iterdir())
        self.assertEqual(names, sorted(path.name for path in second.iterdir()))
        self.assertEqual(
            names,
            sorted(
                [
                    "pro5-linux-x64.tar.gz",
                    "pro5-linux-x64.manifest.json",
                    "pro5-linux-x64.sbom.cdx.json",
                    "pro5-linux-x64.dependency-licenses.json",
                    "pro5-linux-x64.THIRD-PARTY-NOTICES.md",
                    "LICENSE",
                    "OPENSPEC-LICENSE",
                    "SHA256SUMS",
                ]
            ),
        )
        for name in names:
            self.assertEqual((first / name).read_bytes(), (second / name).read_bytes(), name)
        archive = first / "pro5-linux-x64.tar.gz"
        with tarfile.open(archive, "r:gz") as tar:
            members = tar.getmembers()
            self.assertEqual([member.name for member in members], ["pro5", "openspec"])
            for member, source in zip(members, (self.binary, self.shim)):
                self.assertTrue(member.isfile())
                self.assertEqual(member.mode, 0o755)
                self.assertEqual(member.mtime, 0)
                self.assertEqual(member.uid, 0)
                self.assertEqual(member.gid, 0)
                self.assertEqual(tar.extractfile(member).read(), source.read_bytes())
        lines = (first / "SHA256SUMS").read_text(encoding="utf-8").splitlines()
        listed = [line.split("  ", 1) for line in lines]
        self.assertEqual([name for _, name in listed], sorted(n for n in names if n != "SHA256SUMS"))
        for digest, name in listed:
            self.assertRegex(digest, r"^[0-9a-f]{64}$")
            self.assertEqual(digest, hashlib.sha256((first / name).read_bytes()).hexdigest())
        self.assertNotIn("SHA256SUMS", [name for _, name in listed])

    def test_metadata_copies_are_verbatim_and_prefixed(self):
        output = self.root / "dist"
        self.package(output)
        mapping = {
            "pro5-linux-x64.manifest.json": "manifest.json",
            "pro5-linux-x64.sbom.cdx.json": "sbom.cdx.json",
            "pro5-linux-x64.dependency-licenses.json": "dependency-licenses.json",
            "pro5-linux-x64.THIRD-PARTY-NOTICES.md": "THIRD-PARTY-NOTICES.md",
            "LICENSE": "LICENSE",
            "OPENSPEC-LICENSE": "OPENSPEC-LICENSE",
        }
        for published, original in mapping.items():
            self.assertEqual((output / published).read_bytes(), (self.metadata / original).read_bytes(), published)
        manifest = json.loads((output / "pro5-linux-x64.manifest.json").read_text())
        self.assertEqual(manifest["sbom"], "sbom.cdx.json")

    def test_refuses_missing_or_nonregular_inputs_and_unsafe_names(self):
        output = self.root / "dist"
        (self.metadata / "sbom.cdx.json").unlink()
        with self.assertRaises(ValueError):
            self.package(output)
        self.assertFalse((output / "pro5-linux-x64.tar.gz").exists())

        (self.metadata / "sbom.cdx.json").write_text("{}\n")
        real = self.root / "real-pro5"
        real.write_bytes(b"binary")
        linked = self.root / "linked-pro5"
        linked.symlink_to(real)
        with self.assertRaises(ValueError):
            self.module.package_release(
                metadata=self.metadata,
                binary=linked,
                shim=self.shim,
                output=output,
                asset="pro5-linux-x64.tar.gz",
                prefix="pro5-linux-x64",
            )
        for bad in ("../escape.tar.gz", "a/b.tar.gz", "-leading.tar.gz", "asset.zip"):
            with self.assertRaises(ValueError):
                self.module.package_release(
                    metadata=self.metadata,
                    binary=self.binary,
                    shim=self.shim,
                    output=output,
                    asset=bad,
                    prefix="pro5-linux-x64",
                )
        for bad_prefix in ("../x", "a/b", "Upper", "-bad"):
            with self.assertRaises(ValueError):
                self.module.package_release(
                    metadata=self.metadata,
                    binary=self.binary,
                    shim=self.shim,
                    output=output,
                    asset="pro5-linux-x64.tar.gz",
                    prefix=bad_prefix,
                )

    def test_validate_tag_grammar_and_core_matching(self):
        self.assertEqual(self.module.validate_tag("v1.0.0", "1.0.0"), ("1.0.0", None))
        self.assertEqual(self.module.validate_tag("v1.0.0-test.1", "1.0.0"), ("1.0.0", "test.1"))
        self.assertEqual(self.module.validate_tag("v2.3.0-rc-1", "2.3.0"), ("2.3.0", "rc-1"))
        self.assertEqual(self.module.validate_tag("v10.20.30-alpha.1.2", "10.20.30"), ("10.20.30", "alpha.1.2"))
        invalid = [
            ("v1.0.0", "1.0.1"),
            ("v01.0.0", "1.0.0"),
            ("v1.0", "1.0"),
            ("v1.0.0-", "1.0.0"),
            ("v1.0.0-.1", "1.0.0"),
            ("v1.0.0-a..b", "1.0.0"),
            ("v1.0.0+build", "1.0.0"),
            ("v1.0.0/a", "1.0.0"),
            ("v1.0.0 beta", "1.0.0"),
            ("1.0.0", "1.0.0"),
            ("v1.0.0-", "1.0.0"),
            ("v1.0.0\nevil", "1.0.0"),
            ("v1.0.0\n", "1.0.0"),
            ("", "1.0.0"),
        ]
        for tag, version in invalid:
            with self.assertRaises(ValueError, msg=tag):
                self.module.validate_tag(tag, version)

    def test_check_tag_cli_positive_and_negative(self):
        cargo = self.root / "Cargo.toml"
        cargo.write_text('[package]\nname = "pro5"\nversion = "1.0.0"\n', encoding="utf-8")
        script = str(SCRIPT)
        ok = subprocess.run(
            [sys.executable, script, "--check-tag", "v1.0.0-test.1", "--cargo-toml", str(cargo)],
            capture_output=True,
            text=True,
        )
        self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
        bad = subprocess.run(
            [sys.executable, script, "--check-tag", "v1.2.0-test.1", "--cargo-toml", str(cargo)],
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn("Cargo", bad.stderr + bad.stdout)
        malformed = subprocess.run(
            [sys.executable, script, "--check-tag", "v1.0.0-", "--cargo-toml", str(cargo)],
            capture_output=True,
            text=True,
        )
        self.assertNotEqual(malformed.returncode, 0)


if __name__ == "__main__":
    unittest.main()
