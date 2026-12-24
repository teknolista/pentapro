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
        binary = self.root / "pro5"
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
        self.assertEqual(sums["pro5"], release_manifest.sha256_file(output / "pro5"))
        self.assertEqual(len(sums), len([p for p in output.iterdir() if p.is_file()]) - 1)
        saved = json.loads((output / "manifest.json").read_text())
        self.assertEqual(saved["source"]["commit"], "deadbeef")
        self.assertEqual(
            saved["source"]["repository"], "https://github.com/teknolista/pentapro"
        )
        self.assertNotIn("/home/", saved["source"]["repository"])
        self.assertEqual(saved["build"]["target"], "x86_64-unknown-linux-gnu")
        artifact_names = [item["name"] for item in saved["artifacts"]]
        self.assertIn("pro5", artifact_names)
        self.assertNotIn("manifest.json", artifact_names)
        for item in saved["artifacts"]:
            self.assertEqual(
                item["sha256"],
                release_manifest.sha256_file(output / item["name"]),
                item["name"],
            )
        self.assertIn("manifest.json", sums)
        self.assertEqual(sums["manifest.json"], release_manifest.sha256_file(output / "manifest.json"))
        self.assertEqual(set(sums), {p.name for p in output.iterdir() if p.is_file()} - {"SHA256SUMS"})
        sbom = json.loads((output / "sbom.cdx.json").read_text())
        self.assertEqual(sbom["components"][0]["name"], "serde")
        self.assertEqual(
            sbom["components"][0]["licenses"],
            [{"expression": "MIT OR Apache-2.0"}],
        )

    def test_cyclonedx_license_shapes(self):
        cases = {
            "MIT": {"license": {"id": "MIT"}},
            "Apache-2.0": {"license": {"id": "Apache-2.0"}},
            "MIT OR Apache-2.0": {"expression": "MIT OR Apache-2.0"},
            "Unlicense OR MIT": {"expression": "Unlicense OR MIT"},
            "MIT/Apache-2.0": {"expression": "MIT OR Apache-2.0"},
            "Apache-2.0/MIT": {"expression": "Apache-2.0 OR MIT"},
            "(MIT OR Apache-2.0) AND Unicode-3.0": {
                "expression": "(MIT OR Apache-2.0) AND Unicode-3.0"
            },
            "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT": {
                "expression": "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT"
            },
            "Custom License": {"license": {"name": "Custom License"}},
            "Proprietary": {"license": {"name": "Proprietary"}},
            "Proprietary OR MIT": {"license": {"name": "Proprietary OR MIT"}},
            "LicenseRef-Acme": {"license": {"id": "LicenseRef-Acme"}},
            "DocumentRef-doc:LicenseRef-Acme": {
                "license": {"id": "DocumentRef-doc:LicenseRef-Acme"}
            },
            "BSD-4-Clause": {"license": {"id": "BSD-4-Clause"}},
            "MIT-0": {"license": {"id": "MIT-0"}},
            "CC-BY-3.0": {"license": {"id": "CC-BY-3.0"}},
            "Apache-1.1": {"license": {"id": "Apache-1.1"}},
            "MIT OR BSD-4-Clause": {"expression": "MIT OR BSD-4-Clause"},
            "MIT WITH LLVM-exception": {"expression": "MIT WITH LLVM-exception"},
            "MIT AND (Apache-2.0 OR BSD-4-Clause)": {
                "expression": "MIT AND (Apache-2.0 OR BSD-4-Clause)"
            },
            "LicenseRef-": {"license": {"name": "LicenseRef-"}},
            "MIT OR": {"license": {"name": "MIT OR"}},
            "OR MIT": {"license": {"name": "OR MIT"}},
            "MIT WITH MIT": {"license": {"name": "MIT WITH MIT"}},
            "MIT AND (Apache-2.0 OR": {"license": {"name": "MIT AND (Apache-2.0 OR"}},
            "MIT OR MIT": {"expression": "MIT OR MIT"},
            "GPL-2.0+": {"license": {"id": "GPL-2.0+"}},
            "GPL-2.0++": {"license": {"name": "GPL-2.0++"}},
            "GPL-2.0++ OR MIT": {"license": {"name": "GPL-2.0++ OR MIT"}},
        }
        for value, expected in cases.items():
            with self.subTest(value=value):
                self.assertEqual(release_manifest.cyclonedx_license(value), expected)

    def test_packages_exclude_first_party_root(self):
        metadata = {
            "packages": [
                {"id": "root-id", "name": "pro5", "version": "1.0.0", "license": "MIT", "source": None},
                {"id": "dep-id", "name": "serde", "version": "1.0.0", "license": "MIT OR Apache-2.0", "source": "registry+https://github.com/rust-lang/crates.io-index"},
            ]
        }
        rows = release_manifest.packages(metadata, exclude_id="root-id")
        self.assertEqual([row["name"] for row in rows], ["serde"])
        self.assertNotIn("pro5", release_manifest.third_party_notices(rows))
        self.assertNotIn("pro5", [item["name"] for item in release_manifest.cyclonedx("1.0.0", "abc", rows, "0" * 64)["components"]])

    def test_main_excludes_root_from_generated_artifacts(self):
        binary = self.root / "pro5"
        binary.write_bytes(b"fake-binary")
        output = self.root / "main-dist"
        metadata = {
            "packages": [
                {"id": "root-id", "name": "pro5", "version": "1.2.3", "license": "MIT", "source": None},
                {"id": "dep-id", "name": "serde", "version": "1.0.0", "license": "MIT OR Apache-2.0", "source": "registry+https://github.com/rust-lang/crates.io-index"},
            ]
        }
        original = (
            release_manifest.cargo_metadata,
            release_manifest.toolchain,
            release_manifest.commit,
        )
        release_manifest.cargo_metadata = lambda: metadata
        release_manifest.toolchain = lambda: "rustc 1.100.0"
        release_manifest.commit = lambda: "deadbeef"
        try:
            result = release_manifest.main(
                [
                    "--output", str(output),
                    "--binary", str(binary),
                    "--target", "x86_64-unknown-linux-gnu",
                    "--commit", "deadbeef",
                ]
            )
        finally:
            (
                release_manifest.cargo_metadata,
                release_manifest.toolchain,
                release_manifest.commit,
            ) = original
        self.assertEqual(result, 0)
        dependencies = json.loads((output / "dependency-licenses.json").read_text())["dependencies"]
        self.assertEqual([row["name"] for row in dependencies], ["serde"])
        notices = (output / "THIRD-PARTY-NOTICES.md").read_text()
        self.assertNotIn("| pro5 |", notices)
        sbom = json.loads((output / "sbom.cdx.json").read_text())
        self.assertEqual([item["name"] for item in sbom["components"]], ["serde"])
        self.assertEqual(sbom["metadata"]["component"]["name"], "pro5")

    def test_copies_notices_when_available(self):
        binary = self.root / "pro5"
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
