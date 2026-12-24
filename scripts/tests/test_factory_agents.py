"""Validate distributed Codex role configuration before installation."""
from pathlib import Path
import subprocess
import tempfile
import tomllib
import unittest
import yaml

ROOT = Path(__file__).resolve().parents[2]
TEMPLATES = ROOT / "skills/setup-pentapro/assets/agents"
COPILOT_DIR = Path(".github/agents")
ROLE_NAMES = ("spec", "implementer", "verifier", "reviewer", "retrospective", "shipper")


def github_copilot_profile_mismatches(root):
    """Return tracked/actual canonical Copilot profile mismatches under root."""
    directory = root / COPILOT_DIR
    expected = {
        f"factory-{role}.agent.md": TEMPLATES / f"factory-{role}" / "github-copilot.md"
        for role in ROLE_NAMES
    }
    entries = {path.name: path for path in directory.iterdir()} if directory.is_dir() else {}
    mismatches = []
    if set(entries) != set(expected) or any(
        path.is_symlink() or not path.is_file() for path in entries.values()
    ):
        mismatches.append("file-set")
    for name, template in expected.items():
        target = directory / name
        if (
            not target.is_file()
            or target.is_symlink()
            or target.read_bytes() != template.read_bytes()
        ):
            mismatches.append(name)
    return sorted(mismatches)


class FactoryAgentTests(unittest.TestCase):
    def test_roles_have_unique_names_and_required_schema(self):
        names = set()
        for path in TEMPLATES.glob("*/codex.toml"):
            with self.subTest(path=path.name):
                role = tomllib.loads(path.read_text())
                for key in ("name", "description", "developer_instructions"):
                    self.assertIsInstance(role[key], str)
                    self.assertTrue(role[key].strip())
                self.assertNotIn("model", role)
                self.assertNotIn("model_reasoning_effort", role)
                self.assertNotIn(role["name"], names)
                names.add(role["name"])
                self.assertEqual(path.parent.name.replace("-", "_"), role["name"])
        self.assertEqual(names, {"factory_spec", "factory_implementer", "factory_verifier",
                                 "factory_reviewer", "factory_retrospective", "factory_shipper"})

    def test_all_host_adapters_cover_each_role_and_shipper_guard(self):
        roles = {"factory-spec", "factory-implementer", "factory-verifier", "factory-reviewer", "factory-retrospective", "factory-shipper"}
        hosts = {"codex.toml", "claude-code.md", "github-copilot.md", "opencode.md", "antigravity.md", "cursor.md"}
        self.assertEqual({p.name for p in TEMPLATES.iterdir() if p.is_dir()}, roles)
        for role in roles:
            self.assertEqual({p.name for p in (TEMPLATES / role).iterdir()}, hosts)
        for path in (TEMPLATES / "factory-shipper").iterdir():
            text = path.read_text()
            for required in ("git-ship", "direct request to invoke this role", "commit", "normal push"):
                self.assertIn(required, text, str(path))
            self.assertNotIn("factory_shipper without a narrower task", text)
            self.assertNotIn("reinvoke factory_shipper", text)
        role = tomllib.loads((TEMPLATES / "factory-shipper/codex.toml").read_text())
        self.assertNotIn("model", role)
        self.assertNotIn("model_reasoning_effort", role)

    def test_native_workflow_does_not_depend_on_external_sdd_tool(self):
        entrypoint = (ROOT / "skills/setup-pentapro/SKILL.md").read_text()
        guidance = (ROOT / "skills/setup-pentapro/references/factory-setup.md").read_text()
        project_instructions = (ROOT / "skills/setup-pentapro/assets/AGENTS.md").read_text()
        for text in (entrypoint, guidance, project_instructions):
            self.assertNotIn("openspec", text.lower())
        self.assertIn("pentapro/changes/archive/", guidance)
        self.assertIn("one explicit developer approval", guidance)
        for path in TEMPLATES.glob("*/*"):
            with self.subTest(path=str(path)):
                text = path.read_text()
                self.assertNotIn("openspec", text.lower())
                if path.parent.name == "factory-shipper":
                    self.assertIn("one explicit developer approval", text)
                    self.assertIn("narrower scope", text)

    def test_pdsa_contract_is_available_in_every_host_role(self):
        for path in TEMPLATES.glob("*/*"):
            with self.subTest(role=path.parent.name, host=path.name):
                if path.suffix == ".toml":
                    body = tomllib.loads(path.read_text())["developer_instructions"]
                else:
                    _, header, body = path.read_text().split("---", 2)
                    metadata = yaml.safe_load(header)
                    self.assertIsInstance(metadata["description"], str)
                for clause in ("Plan-Do-Study-Act", "even when invoked alone", "two attempts",
                               "Never write the shared lessons record", "persistence pending",
                               "standard deterministic route", "unavailable or incompatible",
                               "missing automatic checks"):
                    self.assertIn(clause, body)
                if path.parent.name in {"factory-spec", "factory-reviewer", "factory-verifier", "factory-retrospective"}:
                    self.assertIn("Read-only roles report required fixes", body)
                    self.assertIn(
                        "Read-only boundary: do not create, modify or delete project files or the Git index; return report text and recommendations to the orchestrator, using only isolated temporary output locations outside tracked content for checks.",
                        body,
                    )
                else:
                    self.assertNotIn("Read-only boundary: do not create", body)

    def test_review_roles_request_one_batched_finding_set(self):
        for role in ("factory-spec", "factory-reviewer", "factory-verifier"):
            for path in (TEMPLATES / role).iterdir():
                with self.subTest(role=role, host=path.name):
                    text = path.read_text()
                    self.assertIn("non-blocking", text)
                    self.assertTrue(
                        any(clause in text for clause in ("one response", "one return", "at once")),
                        str(path),
                    )

    def test_setup_bundles_protocol_and_empty_record_separately(self):
        assets = ROOT / "skills/setup-pentapro/assets"
        protocol = (assets / "continuous-improvement.md").read_text()
        for clause in (
            "orchestrator alone",
            "after commit or push",
            "Never amend",
            "cause confidence",
            "derive them from the final command output and re-read the evidence before delivery",
        ):
            self.assertIn(clause, protocol)
        ledger = (assets / "lessons-learned.md").read_text()
        self.assertIn("No lessons recorded yet", ledger)
        self.assertNotIn("LL-001", ledger)

    def test_tracked_copilot_profiles_are_exact_canonical_copies(self):
        tracked = set(
            subprocess.check_output(
                ["git", "ls-files", "--", COPILOT_DIR.as_posix()],
                cwd=ROOT,
                text=True,
            ).splitlines()
        )
        expected = {
            (COPILOT_DIR / f"factory-{role}.agent.md").as_posix()
            for role in ROLE_NAMES
        }
        self.assertEqual(tracked, expected)
        self.assertEqual(github_copilot_profile_mismatches(ROOT), [])

    def test_copilot_profile_comparison_detects_single_byte_mutation(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            directory = root / COPILOT_DIR
            directory.mkdir(parents=True)
            for role in ROLE_NAMES:
                target = directory / f"factory-{role}.agent.md"
                target.write_bytes((TEMPLATES / f"factory-{role}" / "github-copilot.md").read_bytes())
            self.assertEqual(github_copilot_profile_mismatches(root), [])
            target = directory / "factory-spec.agent.md"
            target.write_bytes(target.read_bytes() + b"\n")
            self.assertEqual(github_copilot_profile_mismatches(root), ["factory-spec.agent.md"])
            target.write_bytes((TEMPLATES / "factory-spec" / "github-copilot.md").read_bytes())
            extra = directory / "extra"
            extra.mkdir()
            (extra / "nested.md").write_text("unexpected\n", encoding="utf-8")
            self.assertEqual(github_copilot_profile_mismatches(root), ["file-set"])

    def test_host_metadata_and_instructions_match_the_canonical_role(self):
        class UniqueLoader(yaml.SafeLoader):
            def construct_mapping(self, node, deep=False):
                result = super().construct_mapping(node, deep=deep)
                if len(result) != len(node.value):
                    raise yaml.YAMLError("duplicate host metadata field")
                return result

        for directory in TEMPLATES.iterdir():
            if not directory.is_dir():
                continue
            canonical = tomllib.loads((directory / "codex.toml").read_text())
            for path in directory.glob("*.md"):
                with self.subTest(role=directory.name, host=path.name):
                    _, header, body = path.read_text().split("---", 2)
                    metadata = yaml.load(header, Loader=UniqueLoader)
                    self.assertEqual(metadata["description"], canonical["description"])
                    self.assertEqual(body.strip(), canonical["developer_instructions"].strip())
                    readonly = directory.name in {
                        "factory-spec",
                        "factory-verifier",
                        "factory-reviewer",
                        "factory-retrospective",
                    }
                    expected = {"description", "mode"} if path.name == "opencode.md" else {"name", "description"}
                    if path.name == "opencode.md" and readonly:
                        expected.add("permission")
                    if path.name == "antigravity.md":
                        expected.add("subagent")
                        self.assertIs(metadata["subagent"], True)
                    self.assertEqual(set(metadata), expected)
                    if path.name == "opencode.md":
                        self.assertEqual(metadata["mode"], "subagent")
                        if readonly:
                            self.assertEqual(metadata["permission"], {"edit": "deny"})
                        else:
                            self.assertNotIn("permission", metadata)
                    else:
                        self.assertEqual(metadata["name"], directory.name if path.name == "cursor.md" else canonical["name"])

    def test_roles_do_not_embed_unsupported_permission_or_provider_overrides(self):
        allowed = {"name", "description", "developer_instructions"}
        for path in TEMPLATES.glob("*/codex.toml"):
            with self.subTest(path=path.name):
                role = tomllib.loads(path.read_text())
                self.assertFalse(set(role) - allowed)


if __name__ == "__main__":
    unittest.main()
