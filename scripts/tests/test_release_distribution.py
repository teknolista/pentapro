import json
import pathlib
import re
import unittest

import yaml

ROOT = pathlib.Path(__file__).resolve().parents[2]
README = ROOT / "README.md"
WORKFLOW = ROOT / ".github" / "workflows" / "release.yml"
ENGINE_README = ROOT / "scripts" / "engine" / "README.md"
MANIFEST = ROOT / "docs" / "script-inventory-manifest.json"
INVENTORY_DOC = ROOT / "docs" / "reference" / "factory-script-inventory.md"
INSTALLER = ROOT / "scripts" / "install" / "install.sh"

RAW_PREFIX = "https://raw.githubusercontent.com/teknolista/pentapro/main/"


class ReleaseDistributionTests(unittest.TestCase):
    def readme_section(self):
        text = README.read_text(encoding="utf-8")
        heading = "### Install Pro5 on Linux (test installer)"
        self.assertIn(heading, text, "README must contain the Linux test installer heading")
        start = text.index(heading)
        next_heading = re.search(r"\n###? ", text[start + len(heading):])
        end = start + len(heading) + next_heading.start() if next_heading else len(text)
        return text, text[start:end]

    def test_readme_documents_linux_installer_and_limits(self):
        text, section = self.readme_section()
        command = f"curl -fsSL {RAW_PREFIX}scripts/install/install.sh | sh"
        self.assertIn(command, section)
        warning = section.index("> [!WARNING]")
        command_index = section.index(command)
        self.assertLess(warning, command_index, "version warning must precede the install command")
        warning_text = section[warning:command_index]
        self.assertIn("Pro5 **1.0.0**", warning_text)
        self.assertIn("Pro5 **1.1.0**", warning_text)
        self.assertIn("v1.0.0-test.1", warning_text)
        self.assertTrue(INSTALLER.is_file(), "README raw URL must map to scripts/install/install.sh")
        self.assertIn("[Install Pro5 on Linux (test installer)](#install-pro5-on-linux-test-installer)", text)
        heading_index = text.index("### Install Pro5 on Linux (test installer)")
        for source_command in (
            "cargo build --locked",
            "cargo test --locked",
            "cargo run --locked -- --help",
            "cargo install --path . --locked",
        ):
            self.assertIn(source_command, text[:heading_index], source_command)
        self.assertIn("source build commands above", section)
        for token in (
            "PRO5_VERSION",
            "PRO5_INSTALL_DIR",
            "PRO5_DOWNLOAD_URL",
            "PRO5_RELEASES_URL",
            "$HOME/.local/bin",
            "Linux x86_64",
            "glibc",
            "pre-release",
            "test-only",
            "integrity",
            "mutable",
            "cargo install --path . --locked",
            "pro5 --version",
            "openspec --version",
        ):
            self.assertIn(token, section, token)
        self.assertRegex(section, r"(?:PRO5_[A-Z_]+=[^\s|]+\s+)+sh\b")
        self.assertIn("PRO5_VERSION=v1.0.0-test.1", section)
        self.assertNotRegex(section, r"PRO5_VERSION=\S+\s+curl\b")
        self.assertNotRegex(section, r"(?i)installers?\s+(?:for|on)\s+(?:macos|windows|linux arm64)")
        self.assertNotRegex(section, r"(?i)\b(?:generally available|GA release)\b")
        self.assertIn("2.4.1", section)

    def test_engine_readme_and_inventory_document_new_tooling(self):
        engine = ENGINE_README.read_text(encoding="utf-8")
        self.assertIn("package_release.py", engine)
        self.assertIn("--check-tag", engine)
        self.assertIn("verbatim", engine.lower())
        self.assertIn("pro5-linux-x64.tar.gz", engine)
        manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
        for path in (
            "scripts/install/install.sh",
            "scripts/engine/package_release.py",
            "scripts/tests/test_install_sh.py",
            "scripts/tests/test_package_release.py",
            "scripts/tests/test_release_distribution.py",
        ):
            self.assertIn(path, manifest)
        doc = INVENTORY_DOC.read_text(encoding="utf-8")
        for path in (
            "scripts/install/install.sh",
            "scripts/engine/package_release.py",
            "scripts/tests/test_install_sh.py",
            "scripts/tests/test_package_release.py",
            "scripts/tests/test_release_distribution.py",
        ):
            self.assertIn(path, doc)

    def test_workflow_static_structure_and_order(self):
        self.assertTrue(WORKFLOW.is_file(), "release workflow missing")
        workflow = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
        trigger = workflow.get("on", workflow.get(True))
        self.assertEqual(set(trigger.keys()), {"push"})
        self.assertEqual(set(trigger["push"].keys()), {"tags"})
        self.assertIn("v*", trigger["push"]["tags"])
        self.assertEqual(workflow.get("permissions"), {"contents": "read"})
        jobs = workflow["jobs"]
        self.assertEqual(list(jobs.keys()), ["linux-x64"])
        job = jobs["linux-x64"]
        self.assertEqual(job["runs-on"], "ubuntu-24.04")
        self.assertEqual(job.get("permissions"), {"contents": "write"})
        steps = job["steps"]
        combined = "\n".join(step.get("run", "") for step in steps)
        uses = [step["uses"] for step in steps if "uses" in step]
        self.assertTrue(uses)
        for use in uses:
            self.assertRegex(use, r"@[0-9a-f]{40}$")
        self.assertIn("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", uses)
        checkout = next(step for step in steps if step.get("uses", "").startswith("actions/checkout@"))
        self.assertEqual(checkout.get("with", {}).get("persist-credentials"), False)
        required = [
            "rustup toolchain install 1.100.0",
            "rustup target add x86_64-pc-windows-msvc",
            "package_release.py --check-tag",
            "cargo fmt --all --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity",
            "cargo check --locked --tests --target x86_64-pc-windows-msvc",
            "cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings",
            "cargo build --release --locked",
            "release_manifest.py",
            "package_release.py",
            "--asset pro5-linux-x64.tar.gz",
            "PRO5_DOWNLOAD_URL=http://127.0.0.1",
            "scripts/install/install.sh",
            "gh release view",
            "gh release create",
            "--draft",
            "--verify-tag",
            "gh release upload",
            "--clobber",
            "SHA256SUMS",
            "gh release edit",
            "--draft=false",
            "--prerelease",
        ]
        for token in required:
            self.assertIn(token, combined, token)
        self.assertNotIn("git tag", combined)
        self.assertNotIn("workflow_dispatch", WORKFLOW.read_text(encoding="utf-8"))
        names = [step.get("name", "") for step in steps]
        order_tokens = [
            "Select Rust toolchain",
            "Build release artifact",
            "Generate release metadata",
            "Package Linux x64 release assets",
            "Smoke-test installer",
            "Publish GitHub release",
        ]
        indices = []
        for token in order_tokens:
            matches = [i for i, name in enumerate(names) if token in name]
            self.assertTrue(matches, token)
            indices.append(matches[0])
        self.assertEqual(indices, sorted(indices))

        publish = next(step.get("run", "") for step in steps if "Publish GitHub release" in step.get("name", ""))
        self.assertIn("isDraft", publish)
        self.assertRegex(publish, r"already published")
        self.assertLess(publish.index("gh release create") if "gh release create" in publish else 0, publish.index("gh release upload"))
        first_upload = publish.index("gh release upload")
        sums_upload = publish.index("SHA256SUMS", first_upload + 1)
        self.assertLess(first_upload, sums_upload)
        self.assertIn("while IFS= read -r file", publish)
        self.assertIn("continue", publish)
        self.assertIn("gh release view", publish[publish.index("verify", 0) if "verify" in publish else 0:])
        self.assertIn('case "$tag"', publish)
        self.assertIn("--prerelease", publish)

    def test_readme_onboarding_and_distribution_notes(self):
        text = README.read_text(encoding="utf-8")
        quick = text[text.index("## Quick start"):text.index("## Choose a workflow")]
        self.assertIn("Rust 1.100.0", quick)
        self.assertIn("Node.js 22.20", quick)
        self.assertIn("cargo install --path . --locked", quick)
        self.assertIn("fresh host session", quick)
        locations = text[text.index("### Native skill locations"):text.index("### Required capabilities")]
        for row in ("| OpenCode |", "| Antigravity CLI |"):
            self.assertIn(row, locations)
        self.assertIn("Claude Code and Cursor have no native PentaPRO plugin export", text)
        self.assertIn("Copyright © 2026", text)
        self.assertNotIn("Copyleft © 2026", text)
        self.assertIn(".github/workflows/release.yml", text[text.index("## Repository structure"):])
        for token in (
            "Native specification commands (`init`, `new`, `list`, `show`, `validate`) and local deterministic runtime commands are local and noninteractive",
            "`pro5 receipt exec` (runs trusted caller-authorized argv with caller-owned effects)",
            "`pro5 quiz publish` (uses `gh`/GitHub when not in `--dry-run`)",
            "compatibility facade includes interactive prompts, editor launch (`config edit`) and network operations",
            "standard deterministic route",
            "rejects invalid IDs, symlinks/non-regular files, paths outside the runs root and stored/requested `run_id` mismatch",
            "present in the Git index (tracked/staged content, reading current working-tree bytes)",
            "refuses untracked non-ignored files under skill packages before creating output",
            "`cargo fetch --locked`",
        ):
            self.assertIn(token, text, token)
        plugin_doc = (ROOT / "docs" / "reference" / "plugin-distribution.md").read_text(encoding="utf-8")
        self.assertIn("Claude Code and Cursor have no native plugin export", plugin_doc)
        self.assertIn("refuses untracked non-ignored files under skill packages before creating output", plugin_doc)

    def test_workflow_smoke_uses_local_fixture_server(self):
        workflow = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
        steps = workflow["jobs"]["linux-x64"]["steps"]
        smoke = next(step["run"] for step in steps if "Smoke-test installer" in step.get("name", ""))
        self.assertIn("http.server", smoke)
        self.assertIn("PRO5_DOWNLOAD_URL=http://127.0.0.1", smoke)
        self.assertIn("sh scripts/install/install.sh", smoke)
        self.assertIn("--version", smoke)


if __name__ == "__main__":
    unittest.main()
