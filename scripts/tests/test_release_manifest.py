import importlib.util
import json
import pathlib
import shutil
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "engine" / "release_manifest.py"
spec = importlib.util.spec_from_file_location("release_manifest", SCRIPT)
release_manifest = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release_manifest)


class ReleaseManifestTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)

    def test_uuid_is_deterministic_uuid_shape(self):
        first = release_manifest.uuid_from_text("1.0.0:abc")
        self.assertEqual(first, release_manifest.uuid_from_text("1.0.0:abc"))
        self.assertNotEqual(first, release_manifest.uuid_from_text("1.0.0:def"))
        self.assertEqual(len(first), 36)
        self.assertEqual(first[8], "-")
        self.assertEqual(first[13], "-")

    def test_sbom_is_deterministic_and_sorted(self):
        rows = [
            {"name": "zeta", "version": "2.0.0", "license": "MIT"},
            {"name": "alpha", "version": "1.0.0", "license": "Apache-2.0"},
        ]
        bom = release_manifest.cyclonedx("0.1.0", "abc123", rows, "0" * 64)
        self.assertEqual(bom["bomFormat"], "CycloneDX")
        self.assertEqual(bom["specVersion"], "1.5")
        self.assertTrue(bom["serialNumber"].startswith("urn:uuid:"))
        self.assertNotIn("timestamp", json.dumps(bom))
        self.assertEqual([item["name"] for item in bom["components"]], ["alpha", "zeta"])
        self.assertEqual(bom, release_manifest.cyclonedx("0.1.0", "abc123", rows, "0" * 64))

    def test_unknown_license_is_detected(self):
        rows = [{"name": "mystery", "version": "1.0.0", "license": None}]
        self.assertEqual(release_manifest.unknown_licenses(rows), ["mystery 1.0.0"])
        rows = [{"name": "filed", "version": "1.0.0", "license": None, "license_file": "LICENSE"}]
        self.assertEqual(release_manifest.unknown_licenses(rows), [])

    def test_artifacts_and_checksums_are_generated(self):
        binary = self.root / "pentapro"
        binary.write_bytes(b"fake-binary")
        output = self.root / "dist"
        rows = [{"name": "serde", "version": "1.0.0", "license": "MIT OR Apache-2.0"}]
        manifest = release_manifest.build_artifacts(
            output, binary, "0.1.0", "deadbeef", "x86_64-unknown-linux-gnu", "release", rows
        )
        self.assertTrue((output / "manifest.json").is_file())
        self.assertTrue((output / "sbom.cdx.json").is_file())
        self.assertTrue((output / "dependency-licenses.json").is_file())
        self.assertTrue((output / "SHA256SUMS").is_file())
        notices = (output / "THIRD-PARTY-NOTICES.md").read_text()
        self.assertIn("serde", notices)
        self.assertIn("MIT OR Apache-2.0", notices)
        self.assertIn("not a legal compatibility ruling", notices)
        sums = {}
        for line in (output / "SHA256SUMS").read_text().splitlines():
            digest, name = line.split("  ", 1)
            sums[name] = digest
        self.assertEqual(sums["pentapro"], release_manifest.sha256_file(output / "pentapro"))
        self.assertEqual(len(sums), len([p for p in output.iterdir() if p.is_file()]) - 1)
        saved = json.loads((output / "manifest.json").read_text())
        self.assertEqual(saved["source"]["commit"], "deadbeef")
        self.assertEqual(saved["build"]["target"], "x86_64-unknown-linux-gnu")
        self.assertIn("pentapro", [item["name"] for item in saved["artifacts"]])
        sbom = json.loads((output / "sbom.cdx.json").read_text())
        self.assertEqual(sbom["components"][0]["name"], "serde")

    def test_copies_notices_when_available(self):
        binary = self.root / "pentapro"
        binary.write_bytes(b"fake")
        output = self.root / "dist"
        release_manifest.build_artifacts(
            output, binary, "0.1.0", "deadbeef", "x86_64-unknown-linux-gnu", "release", []
        )
        repo_root = SCRIPT.parents[2]
        if (repo_root / "LICENSE").is_file():
            self.assertTrue((output / "LICENSE").is_file())
        if (repo_root / "src/OPENSPEC-LICENSE").is_file():
            self.assertTrue((output / "OPENSPEC-LICENSE").is_file())


if __name__ == "__main__":
    unittest.main()
