"""Keep Setup PentaPRO's instruction templates and checkout guidance consistent."""
from pathlib import Path
import json
import re
import unittest


ROOT = Path(__file__).resolve().parents[2]
SKILL_DIR = ROOT / "skills" / "setup-pentapro"
TEMPLATE = SKILL_DIR / "assets" / "AGENTS.md"
CLAUDE_TEMPLATE = SKILL_DIR / "assets" / "CLAUDE.md"
REMOVED_MARKERS = (
    "## Prompt Logging",
    "AGENTS.log",
    "## Software Excellence Manifesto",
)


def pointer_clause_errors(text, clauses):
    haystack = " ".join(text.split())
    errors = []
    for label, phrase in clauses.items():
        index = haystack.find(phrase)
        if index < 0:
            errors.append(label)
            continue
        prefix = haystack[max(0, index - 28):index]
        if re.search(r"(?:^|[^A-Za-z])(?:not|never|no|without|cannot)\s+(?:\w+\s+){0,3}$", prefix, re.I):
            errors.append(label)
    return errors


def assert_pointer_matrix(test, source, text, clauses):
    test.assertEqual(pointer_clause_errors(text, clauses), [], source)
    for label, phrase in clauses.items():
        removed = " ".join(text.replace(phrase, "").split())
        negated = " ".join(text.replace(phrase, "never " + phrase).split())
        test.assertIn(label, pointer_clause_errors(removed, clauses), f"{source}: removal of {label} was not detected")
        test.assertIn(label, pointer_clause_errors(negated, clauses), f"{source}: negation of {label} was not detected")


class SetupPentaProTemplateTests(unittest.TestCase):
    def test_template_and_checkout_drop_prompt_logging_and_manifesto(self):
        for path in (TEMPLATE, ROOT / "AGENTS.md"):
            with self.subTest(path=str(path)):
                text = path.read_text(encoding="utf-8")
                for marker in REMOVED_MARKERS:
                    self.assertNotIn(marker, text)

    def test_skill_and_references_use_the_renamed_template(self):
        files = [SKILL_DIR / "SKILL.md", *SKILL_DIR.glob("references/*.md"), *SKILL_DIR.glob("*.md")]
        for path in files:
            with self.subTest(path=str(path)):
                text = path.read_text(encoding="utf-8")
                self.assertNotIn("assets/agents.md", text)

    def test_template_has_agent_skills_block_with_conditional_triage(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        self.assertIn("## Agent skills\n", text)
        section = text[text.index("## Agent skills\n"):]
        section = section[:section.index("\n## ", 1)]
        for required in (
            "docs/agents/issue-tracker.md",
            "docs/agents/domain.md",
            "docs/agents/triage-labels.md",
            "only when the `triage` skill is configured",
        ):
            self.assertIn(required, section)

    def test_template_has_empty_project_sections(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        for heading in ("## Project Overview", "## Coding Styles"):
            with self.subTest(heading=heading):
                start = text.index(heading + "\n")
                end = text.index("\n## ", start + 1)
                self.assertIn("[FILL IN", text[start:end])
        self.assertIn("## Token Efficiency", text)

    def test_claude_template_only_imports_agents(self):
        self.assertEqual(CLAUDE_TEMPLATE.read_text(encoding="utf-8").strip(), "@AGENTS.md")

    def test_factory_detail_points_to_the_installed_skill(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        self.assertIn("## Factory execution\n", text)
        self.assertNotIn("## Factory execution persistence", text)
        self.assertNotIn("## Factory continuous improvement", text)
        section = text[text.index("## Factory execution\n"):]
        self.assertIn("`software-factory` skill", section)
        self.assertIn("Only the orchestrator writes", section)
        self.assertNotIn("skills/software-factory/references", section)

    def test_template_routes_only_to_shipped_skill_owners(self):
        shipped = {Path(p).name for p in json.loads((ROOT / 'plugin.json').read_text())['skills']}
        routed = set()
        for row in TEMPLATE.read_text().splitlines():
            if row.startswith('| `'):
                routed.update(re.findall(r'`([a-z][a-z0-9-]+)`', row.split('|')[1]))
        self.assertTrue(routed)
        self.assertFalse(routed - shipped, 'Template routes to missing skill owners')
        self.assertEqual({n for n in routed if n.startswith('ui-design-')},
                         {n for n in shipped if n.startswith('ui-design-')})

    def test_definition_of_done_and_verification_levels(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        self.assertIn("## Definition of Done", text)
        self.assertIn("| Local |", text)
        self.assertIn("| Module |", text)
        self.assertIn("| Full |", text)
        self.assertIn("Single verification command (preferred)", text)
        self.assertIn("Search with grep or glob before reading", text)

    def test_run_directory_template_matches_current_contract_without_repo_specific_ci(self):
        runs = (SKILL_DIR / "assets" / "runs-readme.md").read_text(encoding="utf-8")
        self.assertIn(
            "`snapshot`, `scope`, `init`, `check`, `check-records`, `save`, `status`, `reconcile`",
            runs,
        )
        self.assertIn(
            "Historical records retain the input paths and fingerprints observed at run time",
            runs,
        )
        self.assertNotIn("in this repository the validate workflow selects", runs)
        self.assertIn(
            "the project's CI remains authoritative until a reviewed lightweight receipt-only lane is integrated there",
            runs,
        )
        self.assertIn("completed primary `factory-shipper` invocation", runs)
        self.assertIn("inline orchestrator retrospective is not a factory-role invocation", runs)
        self.assertNotIn("## Known historical exceptions", runs)
        for forbidden in (
            "factory-invocation-history",
            "workspace-git-delivery",
            "engine-i18-network-telemetry",
            "events_invalid",
            "/home/dever",
        ):
            self.assertNotIn(forbidden, runs)
        tracked = (ROOT / "docs/agents/runs/README.md").read_text(encoding="utf-8")
        self.assertIn("## Known historical exceptions", tracked)
        for exception in (
            "factory-invocation-history",
            "workspace-git-delivery",
            "engine-i18-network-telemetry",
            "events_invalid",
        ):
            self.assertIn(exception, tracked)
        self.assertNotIn("/home/dever", tracked)
        self.assertIn("inline orchestrator retrospective is not a factory-role invocation", tracked)

    def test_shipped_references_are_portable_and_privacy_clean(self):
        for path in (ROOT / "skills").rglob("*"):
            if path.is_file():
                self.assertNotIn(
                    "/home/dever",
                    path.read_text(encoding="utf-8", errors="ignore"),
                    str(path),
                )
        self.assertIn(
            "this installed skill's `assets/agents/`",
            (SKILL_DIR / "references" / "factory-setup.md").read_text(encoding="utf-8"),
        )
        setup = (SKILL_DIR / "references" / "factory-setup.md").read_text(encoding="utf-8")
        self.assertIn("create only the missing `pentapro/changes/` and `pentapro/changes/archive/` directories", setup)
        self.assertIn("permission-key inventory", setup)
        self.assertIn(
            "Create only missing `pentapro/changes/` and `pentapro/changes/archive/` directories (no pillar or README scaffolds unless specification initialization is explicitly authorized)",
            (SKILL_DIR / "SKILL.md").read_text(encoding="utf-8"),
        )
        scenarios = (SKILL_DIR / "evals" / "scenarios.md").read_text(encoding="utf-8")
        for clause in (
            "session-model/effort inheritance",
            "without creating pillar scaffolds unless specification initialization is explicitly authorized",
            "Create only missing `pentapro/changes/` and `pentapro/changes/archive/` directories",
            "Inline retrospective fallback",
        ):
            self.assertIn(clause, scenarios)
        self.assertNotIn("reports chosen models", scenarios)
        self.assertNotIn("Prepare missing change/archive directories and Pending pillar scaffolds", scenarios)

    def test_checkout_factory_guidance_stays_compact(self):
        text = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        self.assertIn("## PentaPRO factory guidance", text)
        section = text[text.index("## PentaPRO factory guidance"):]
        self.assertLessEqual(len(section.encode()), 1800)
        self.assertIn("`software-factory`", section)
        self.assertIn("Only the orchestrator writes", section)

    def test_routing_and_document_sections_keep_authority_rules(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        for required in (
            "one primary owner",
            "Record proposed change intent",
            "After explicit developer approval",
            "Never infer approval",
            "unexecuted checks remain `Unverified`",
            "do not claim to have executed it",
            "Findings, checks and next actions for active work stay in `pentapro/changes/<name>/`",
        ):
            with self.subTest(required=required):
                self.assertIn(required, text)

    def test_routing_and_document_sections_stay_within_budget(self):
        text = TEMPLATE.read_text(encoding="utf-8")
        limits = {
            "## Skill Selection and Coordination": 2500,
            "## Project Documents and Resumption": 2500,
        }
        for heading, limit in limits.items():
            with self.subTest(heading=heading):
                start = text.index(heading)
                end = text.index("\n## ", start + 1)
                size = len(text[start:end].encode())
                self.assertLessEqual(size, limit, f"{heading} is {size} bytes")
        self.assertLessEqual(len(text.encode()), 19500)

    def test_setup_installs_claude_import_only_for_claude_code(self):
        skill = (SKILL_DIR / "SKILL.md").read_text(encoding="utf-8")
        setup = (SKILL_DIR / "references" / "repository-setup.md").read_text(encoding="utf-8")
        for text in (skill, setup):
            self.assertIn("Claude Code", text)
            self.assertIn("`@AGENTS.md`", text)

    def test_deferred_setup_facts_have_an_explicit_consumer(self):
        setup = (SKILL_DIR / "SKILL.md").read_text(encoding="utf-8")
        consumer = (ROOT / "skills" / "penta-pro" / "SKILL.md").read_text(encoding="utf-8")
        maintenance = (ROOT / "skills" / "penta-pro" / "references" / "document-maintenance.md").read_text(encoding="utf-8")
        self.assertIn("`docs/agents/setup-notes.md`", setup)
        self.assertIn("read `docs/agents/setup-notes.md` when present", consumer)
        self.assertIn("preserving sources, dates", consumer)
        self.assertIn("mark reconciled notes with canonical links", maintenance)
        self.assertIn("Remove the `Setup status: temporary` marker only", maintenance)

    def test_multi_change_pointer_version_and_budget_controls(self):
        skill = (SKILL_DIR / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn('version: "2.15.0"', skill)
        template = TEMPLATE.read_text(encoding="utf-8")
        self.assertIn("## Factory execution\n", template)
        section = template[template.index("## Factory execution\n"):]
        assert_pointer_matrix(self, "setup template pointer", section, {
            "sequence": "announced sequential multi-change plan with one active change at a time",
            "per-change default": "default result acceptance stays per change and only exact recorded advance wording waives that gate",
            "single unchanged": "Single-change routes stay unchanged",
        })
        root = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        self.assertIn("## PentaPRO factory guidance", root)
        root_section = root[root.index("## PentaPRO factory guidance"):]
        assert_pointer_matrix(self, "root factory guidance", root_section, {
            "sequence": "one sprint or its announced sequential multi-change plan—one active change at a time",
            "routes unchanged": "single-change and narrow routes stay unchanged",
            "no inferred advance": "Broad requests, plans, silence and elapsed time never grant advance acceptance—only exact recorded wording for the whole planned sequence does",
        })
        self.assertLessEqual(len(template.encode()), 19500)
        self.assertLessEqual(len(root_section.encode()), 1800)


if __name__ == "__main__":
    unittest.main()
