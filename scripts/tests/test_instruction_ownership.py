"""Keep durable rules in one owner instead of duplicating instruction sentences."""
from collections import defaultdict
from pathlib import Path
import datetime
import json
import math
import re
import unittest


ROOT = Path(__file__).resolve().parents[2]
OWNERSHIP = ROOT / "skills" / "agent-instructions" / "references" / "instruction-ownership.md"
TEMPLATE = ROOT / "skills" / "setup-pentapro" / "assets" / "AGENTS.md"
TOKEN_SECTION = "## Token Efficiency"
MIN_SENTENCE = 120


def strip_frontmatter(text):
    if text.startswith("---\n"):
        end = text.find("\n---\n", 4)
        if end != -1:
            return text[end + 5:]
    return text


def without_token_section(text):
    parts = re.split(r"(?m)^## ", text)
    kept = [part for part in parts if not part.startswith("Token Efficiency")]
    return "\n".join(kept)


def sentences(text):
    text = without_token_section(strip_frontmatter(text))
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    text = re.sub(r"~~~.*?~~~", "", text, flags=re.S)
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    text = re.sub(r"^\|.*$", "", text, flags=re.M)
    text = re.sub(r"(?m)^#.*$", "", text)
    result = []
    for part in re.split(r"(?<=[.!?])\s+", text):
        normalized = " ".join(part.split())
        if len(normalized) >= MIN_SENTENCE:
            result.append(normalized)
    return result


def normalized(text):
    return " ".join(text.split())


def missing_phrases(text, phrases):
    haystack = normalized(text).lower()
    return [phrase for phrase in phrases if normalized(phrase).lower() not in haystack]


def closure_sync_errors(text):
    return missing_phrases(
        text,
        (
            "verify-ffr-02.md",
            "review-ffr-02.md",
            "PASS WITH NOTES",
            "NO BLOCKING FINDINGS",
            "c8935c4e",
            "0c51f026",
            "post-closure",
            "bca34fbf",
            "fee1803a",
            "51639782132",
            "18:03:35Z",
            "51639782247",
            "18:19:58Z",
            "2026-12-24T19:13Z",
            "18:08:42Z",
            "historical",
            "three OpenCode model",
            "pro5 1.1.2",
            "openspec 2.4.1",
        ),
    )


STATE_PATHS = (
    ".pentapro-engine.lock",
    ".pentapro-stage-*",
    ".pentapro-tx-*.tmp",
    ".pentapro/",
)


def state_paths_errors(text):
    return [path for path in STATE_PATHS if path not in text]


def readme_structure_errors(text):
    errors = []
    if len(re.findall(r"(?m)^## Install PentaPRO$", text)) != 1:
        errors.append("exactly one ## Install PentaPRO heading required")
    if len(re.findall(r"(?m)^### Installation and activation$", text)) != 1:
        errors.append("exactly one ### Installation and activation heading required")
    for anchor in (
        "- [Install PentaPRO](#install-pentapro)",
        "  - [Installation and activation](#installation-and-activation)",
    ):
        if anchor not in text:
            errors.append(f"missing TOC anchor: {anchor}")
    markers = ("## AI development workflow", "## License and attribution", "## Data privacy")
    positions = [text.find(marker) for marker in markers]
    if any(position < 0 for position in positions) or positions != sorted(positions):
        errors.append("AI workflow, License and Data privacy order invalid")
    footer = '<p align="center"><small>'
    if text.count(footer) != 1 or not text.rstrip().endswith("</small></p>"):
        errors.append("single centered footer must close the README")
    elif positions[-1] >= 0 and text.index(footer) < positions[-1]:
        errors.append("footer must follow Data privacy")
    return errors


def metrics_semantics_errors(text):
    haystack = normalized(text)
    checks = {
        "pre-primary cutoff": r"pre-primary observation cutoff",
        "complete only declared window": r"`?(?:coverage:\s*)?complete`? only for the declared pre-primary window",
        "partial for omitted/unavailable": r"`?partial`? for (?:any )?omitted(?:/| or )unavailable",
        "later events excluded/disclosed": (
            r"exclude(?:/| and )disclose later[^.]{0,100}"
            r"|later[^.]{0,180}(?:excluded|exclude)[^.]{0,140}disclos"
        ),
    }
    return [name for name, pattern in checks.items() if not re.search(pattern, haystack, re.I)]


def lesson_errors(text):
    headings = re.findall(r"(?m)^## (LL-\d{3}) — .+$", text)
    errors = []
    if len(headings) != 28:
        errors.append(f"expected 28 lesson headings, got {len(headings)}")
    if len(set(headings)) != len(headings):
        errors.append("duplicate lesson headings")
    for lesson_id in ("LL-096", "LL-097", "LL-098"):
        if lesson_id not in headings:
            errors.append(f"missing {lesson_id}")
    return errors


def owner(path):
    path = Path(path)
    if path == ROOT / "AGENTS.md":
        return "root"
    if path == TEMPLATE:
        return "template"
    return path.parent.name.split("-")[0]


def duplicate_findings(entries):
    occurrences = defaultdict(list)
    for source_owner, path, text in entries:
        for sentence in sentences(text):
            occurrences[sentence].append((source_owner, str(path)))
    findings = []
    for sentence, places in occurrences.items():
        owners = {place[0] for place in places}
        if len(owners) < 2:
            continue
        if owners <= {"root", "template"}:
            findings.append((sentence, places))
        elif "root" in owners or "template" in owners:
            findings.append((sentence, places))
        elif len(owners) > 1:
            findings.append((sentence, places))
    return findings


class InstructionOwnershipTests(unittest.TestCase):
    def test_ownership_map_covers_each_layer(self):
        text = OWNERSHIP.read_text(encoding="utf-8")
        for layer in (
            "Root `AGENTS.md`",
            "Setup template",
            "Skill `SKILL.md`",
            "Skill `references/`",
            "`penta-pro/` records",
            "`software-factory/references/`",
            "`docs/`",
            "Host configuration",
        ):
            with self.subTest(layer=layer):
                self.assertIn(layer, text)

    def test_duplicate_detection_ignores_fences_frontmatter_and_token_section(self):
        sentence = "This deliberately long durable rule exists only to prove that the ownership check detects a duplicated normative sentence across two different layers without raising a false positive."
        entries = [
            ("root", ROOT / "AGENTS.md", sentence),
            ("template", TEMPLATE, sentence),
        ]
        self.assertEqual(len(duplicate_findings(entries)), 1)
        fenced = "---\nname: sample\n---\n```text\n" + sentence + "\n```\n"
        self.assertEqual(duplicate_findings([("root", ROOT / "AGENTS.md", fenced),
                                             ("template", TEMPLATE, fenced)]), [])
        token = TOKEN_SECTION + "\n\n" + sentence + "\n"
        self.assertEqual(duplicate_findings([("root", ROOT / "AGENTS.md", token),
                                             ("template", TEMPLATE, token)]), [])

    def test_no_cross_owner_duplicate_sentences_in_collection(self):
        files = [ROOT / "AGENTS.md", TEMPLATE]
        files.extend(sorted((ROOT / "skills").glob("*/SKILL.md")))
        entries = [(owner(path), path, path.read_text(encoding="utf-8")) for path in files]
        findings = duplicate_findings(entries)
        if findings:
            details = []
            for sentence, places in findings[:10]:
                locations = ", ".join(f"{place[0]}:{place[1]}" for place in places)
                details.append(f"{locations}\n  {sentence[:180]}")
            self.fail("Duplicate instruction sentences across owners:\n" + "\n".join(details))


class FactoryReviewFollowupDocumentationTests(unittest.TestCase):
    """Check active route/role contracts do not contradict the standard Pro5 policy."""

    def test_active_guides_use_standard_route_language(self):
        guide = (ROOT / "docs/guides/guia-fabrica-changes.md").read_text(encoding="utf-8")
        self.assertIn("rota determinística padrão", guide)
        self.assertIn("pro5 delivery receipt", guide)
        self.assertNotIn("são opcionais", guide)
        migration = (ROOT / "docs/guides/native-sdd-migration.md").read_text(encoding="utf-8")
        self.assertIn("standard deterministic route", migration)
        self.assertIn("installing Pro5 is not required to use the six-file SDD contract", migration)
        self.assertNotIn("optional local conveniences", migration)

    def test_factory_and_specification_skills_wire_native_commands_and_roles(self):
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        for clause in (
            "When an installed Pro5 provides `new`, `list`, `show` and `validate`",
            "preserve that passed gate unchanged after archival",
            "Substantive code or test corrections require an explicit delta re-review",
            "`factory-retrospective`",
            "`pro5 events summary`",
        ):
            self.assertIn(clause, factory)
        penta = (ROOT / "skills/penta-pro/SKILL.md").read_text(encoding="utf-8")
        for clause in (
            "`pro5 new`, `pro5 list`, `pro5 show` and `pro5 validate`",
            "`pro5 validate` to check the six-file structure",
        ):
            self.assertIn(clause, penta)
        setup = (ROOT / "skills/setup-pentapro/references/factory-setup.md").read_text(encoding="utf-8")
        for clause in (
            "pro5 bundle inventory --bundle <dir> --json",
            "pro5 bundle verify --bundle <dir> --manifest <file> --json",
            "pro5 host inventory",
            "pro5 host diagnose",
            "do not replace live host discovery or install anything",
        ):
            self.assertIn(clause, setup)

    def test_record_contract_documents_archive_gates_and_closeout_drift(self):
        records = (ROOT / "skills/software-factory/references/run-records.md").read_text(encoding="utf-8")
        for clause in (
            "pro5 metrics record|summarize",
            "orchestrator-only writes",
            "preserves an identical previously passed `change` gate across archival",
            "rejects newly added or changed passed `change` gates",
            "expected historical state, not corruption",
            "Historical frozen records with earlier empty-scope stamps are read as history",
        ):
            self.assertIn(clause, records)
        closeout = (ROOT / "skills/software-factory/references/delivery-closeout.md").read_text(encoding="utf-8")
        self.assertIn("pro5 events summary --run-id <run-id>", closeout)
        self.assertIn("expected historical state; do not reopen or restamp it", closeout)
        self.assertIn("never the working tree", closeout)
        self.assertIn("Malformed, unreadable or unfinished record/event data stays in the lightweight lane", closeout)

    def test_retrospective_role_is_read_only_for_metrics(self):
        roles = (ROOT / "skills/software-factory/references/roles.md").read_text(encoding="utf-8")
        self.assertIn("no dedicated Planner profile", roles)
        self.assertIn("never invokes `pro5 metrics record`", roles)
        self.assertIn("orchestrator alone records observed run-local metrics", roles)
        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        self.assertIn("must not call `pro5 metrics record` or write files", retrospective)
        self.assertIn("orchestrator is the sole writer", retrospective)
        self.assertIn("pro5 metrics summarize", retrospective)

    def test_metrics_pilot_guidance_and_shared_resource_delegation(self):
        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        for clause in (
            "Metrics pilot (bounded, existing ledger only)",
            "pro5 metrics record --run <run-id> --input <file>",
            "starts with a lowercase ASCII letter",
            "at most 64 characters",
            "host, CI or developer",
            "source: unknown",
            "coverage: none",
            "summary coverage becomes `partial`",
            "numeric_count: 0",
            "never invent or zero-fill values",
        ):
            self.assertIn(clause, retrospective)
        match = re.search(r"```json\n(\{.*?\})\n```", retrospective, re.S)
        self.assertIsNotNone(match, "metrics pilot schema example missing")
        record = json.loads(match.group(1))
        units = {"ms", "count", "tokens", "cost_usd", "cost_credits"}
        sources = {"observed", "reported", "unknown"}
        coverages = {"complete", "partial", "none"}
        identifier = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")

        def valid_example(item):
            required = {
                "schema_version",
                "metric_id",
                "run_id",
                "role",
                "phase",
                "metric",
                "value",
                "unit",
                "source",
                "coverage",
                "recorded_at",
            }
            if not required <= set(item) <= required | {"details"}:
                return False
            if item["schema_version"] != 1:
                return False
            if not re.fullmatch(r"[a-z][a-z0-9_-]{0,63}", str(item["metric_id"])):
                return False
            if not all(
                isinstance(item[key], str) and identifier.fullmatch(item[key])
                for key in ("run_id", "role", "phase")
            ):
                return False
            if not re.fullmatch(r"[a-z][a-z0-9_]{0,63}", str(item["metric"])):
                return False
            if item["unit"] not in units or item["source"] not in sources or item["coverage"] not in coverages:
                return False
            value = item["value"]
            coverage = item["coverage"]
            if item["source"] == "unknown":
                if value is not None or coverage != "none":
                    return False
            else:
                if coverage not in {"complete", "partial"}:
                    return False
                if (
                    isinstance(value, bool)
                    or not isinstance(value, (int, float))
                    or not math.isfinite(value)
                    or value < 0
                ):
                    return False
            if not isinstance(item["recorded_at"], str) or not re.fullmatch(
                r"\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}(?::\d{2}(?:\.\d{1,9})?)?(?:Z|[+-]\d{2}(?::?\d{2})?)",
                item["recorded_at"],
            ):
                return False
            try:
                datetime.datetime.fromisoformat(item["recorded_at"].replace("Z", "+00:00"))
            except ValueError:
                return False
            if "details" in item and item["details"] is not None:
                details = item["details"]
                if not isinstance(details, dict) or len(details) > 16:
                    return False
                for value in details.values():
                    if value is not None and not isinstance(value, (bool, int, float, str)):
                        return False
                    if isinstance(value, float) and not math.isfinite(value):
                        return False
                if len(json.dumps(details, separators=(",", ":"))) > 8192:
                    return False
            return True

        self.assertTrue(valid_example(record), record)
        for key, bad_value in (
            ("metric_id", "1bad"),
            ("metric_id", "a" * 65),
            ("run_id", "bad_run"),
            ("role", "Factory Spec"),
            ("phase", "INTAKE"),
            ("metric", "bad-metric"),
            ("source", "estimated"),
            ("unit", "seconds"),
            ("recorded_at", "2026-12-23T19:00:00"),
            ("recorded_at", "2026-13-23T19:00:00+00:00"),
            ("value", -1),
        ):
            bad = dict(record)
            bad[key] = bad_value
            self.assertFalse(valid_example(bad), (key, bad_value))
        bad = dict(record)
        bad["source"] = "unknown"
        bad["value"] = 1
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["source"] = "unknown"
        bad["value"] = None
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["source"] = "unknown"
        bad["value"] = None
        bad["coverage"] = "complete"
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["source"] = "unknown"
        bad["value"] = None
        bad["coverage"] = "partial"
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["coverage"] = "none"
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["value"] = None
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["value"] = float("nan")
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["value"] = float("inf")
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["details"] = {"nested": {"x": 1}}
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["details"] = {"nested": [1]}
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["details"] = {"number": float("nan")}
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["details"] = {f"k{i}": i for i in range(17)}
        self.assertFalse(valid_example(bad))
        bad = dict(record)
        bad["details"] = {"blob": "x" * 8200}
        self.assertFalse(valid_example(bad))

        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        for clause in (
            "shared files, generated artifacts, fixtures, ports, caches and other exclusive resources",
            "integration rule (serial write, parallel read-only or isolated parallel)",
            "software-delivery's execution-controls guidance",
        ):
            self.assertIn(clause, execution)
        roles = (ROOT / "skills/software-factory/references/roles.md").read_text(encoding="utf-8")
        self.assertIn("owned paths and shared/exclusive resources", roles)
        self.assertIn("integration rule (serial write, parallel read-only or isolated parallel)", roles)
        scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        self.assertIn("Metrics pilot recording", scenarios)
        self.assertIn("Shared-resource delegation", scenarios)

    def test_historical_boundaries_and_version_owners_are_synchronized(self):
        archive = (ROOT / "pentapro/changes/archive/README.md").read_text(encoding="utf-8")
        for clause in (
            "Historical snapshot notice",
            "publication pending",
            "not a current pending operation",
            "Do not reopen or rewrite frozen archives",
        ):
            self.assertIn(clause, archive)
        reviews = (ROOT / "docs/history/reviews/README.md").read_text(encoding="utf-8")
        self.assertIn("maintenance-final-follow-up-2026-11-21.md", reviews)
        self.assertIn("removed or renamed after their snapshot", reviews)
        routing = (ROOT / "docs/reference/SKILL-ROUTING.md").read_text(encoding="utf-8")
        self.assertIn("not shipped by this collection; retained as dated evidence", routing)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for clause in (
            "current bundle 3.11.3",
            "actively maintained and evolving",
            "preserves an identical passed pre-archive `change`-basis gate through archival",
            "specific history failure",
            "untracked non-ignored files",
            "host-profile check",
            "target history contains a finished primary factory-shipper invocation",
        ):
            self.assertIn(clause, readme)
        agents = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        self.assertIn("host-profile check", agents)
        self.assertIn("tracked and untracked non-ignored files", agents)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        self.assertIn("3.11.3 is the current bundle", distribution)
        self.assertIn("Comprehensive review bundle 3.11.1", distribution)
        self.assertIn("Follow-up review bundle 3.11.2", distribution)
        self.assertIn("Final audit bundle 3.11.3", distribution)
        self.assertIn("Factory review follow-up bundle 3.9.0", distribution)
        self.assertIn("Factory record-sync and Pro5 1.1.0 release bundle 3.10.0", distribution)
        self.assertIn("Delivery closeout classifier bundle 3.10.1", distribution)
        self.assertIn("Metrics pilot and shared-resource delegation bundle 3.10.2", distribution)
        self.assertIn("Review consolidation bundle 3.11.0", distribution)
        self.assertIn("lightweight metrics pilot", readme)
        parity = (ROOT / "docs/reference/pro5-runtime-parity.md").read_text(encoding="utf-8")
        self.assertIn("Archive gate preservation and diagnostics", parity)
        self.assertIn("Record-prose consistency", parity)

    def test_check_records_wiring_is_documented(self):
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("pro5 run check-records --run-id <run-id>", factory)
        self.assertIn("never `--version`", factory)
        records = (ROOT / "skills/software-factory/references/run-records.md").read_text(encoding="utf-8")
        self.assertIn("pro5 run check-records --run-id <id>", records)
        self.assertIn("Run/change prose consistency", records)
        closure = (ROOT / "skills/software-factory/references/closure.md").read_text(encoding="utf-8")
        self.assertIn("pro5 run check-records --run-id <run-id>", closure)
        packaged = (ROOT / "skills/setup-pentapro/assets/runs-readme.md").read_text(encoding="utf-8")
        self.assertIn("`check-records`", packaged)
        tracked = (ROOT / "docs/agents/runs/README.md").read_text(encoding="utf-8")
        self.assertIn("`check-records`", tracked)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.assertIn("check-records", readme)

    def test_review_consolidation_contracts_and_scenarios(self):
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        for clause in (
            "read-only retrospective",
            "metrics.jsonl",
            "self-review",
            "inline orchestrator retrospective",
        ):
            self.assertIn(clause, factory)
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        for clause in ("metrics.jsonl", "read-only retrospective", "receipt-only"):
            self.assertIn(clause, execution)
        closeout = (ROOT / "skills/software-factory/references/delivery-closeout.md").read_text(encoding="utf-8")
        for clause in ("metrics.jsonl", "Do not add or modify", "read-only retrospective"):
            self.assertIn(clause, closeout)
        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        for clause in ("Record run-local metrics before the primary commit", "after primary delivery", "read-only"):
            self.assertIn(clause, retrospective)
        roles = (ROOT / "skills/software-factory/references/roles.md").read_text(encoding="utf-8")
        self.assertIn("Planner — orchestrator default", roles)
        self.assertIn("inline", roles)
        git_ship = (ROOT / "skills/git-ship/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("pro5 delivery receipt --base <sha> --staged --validate --json", git_ship)
        setup = (ROOT / "skills/setup-pentapro/references/factory-setup.md").read_text(encoding="utf-8")
        for clause in ("OpenCode v2.6.7", "permission: edit: deny", "shell remains", "re-probe"):
            self.assertIn(clause, setup)
        scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        for clause in ("Metrics before primary commit", "Self-review disclosure", "Shipper handshake"):
            self.assertIn(clause, scenarios)
        setup_scenarios = (ROOT / "skills/setup-pentapro/evals/scenarios.md").read_text(encoding="utf-8")
        self.assertIn("OpenCode read-only permission", setup_scenarios)
        git_scenarios = (ROOT / "skills/git-ship/evals/scenarios.md").read_text(encoding="utf-8")
        self.assertIn("Shipper receipt closeout", git_scenarios)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for clause in ("## Pro5 (1.1.2)", "latest published release", "rustup default 1.100.0", "Removing PentaPRO", "--json --strict"):
            self.assertIn(clause, readme)
        for path in ("SECURITY.md", "CONTRIBUTING.md", ".editorconfig"):
            self.assertTrue((ROOT / path).is_file(), path)

    def test_comprehensive_review_contracts_and_docs(self):
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        for clause in (
            "fresh assignment",
            "continued-session delta",
            "disclosed self-review, not independent",
            "inline orchestrator retrospective is not a factory-role invocation",
            "re-query within a bounded interval",
        ):
            self.assertIn(clause, factory)
        closure = (ROOT / "skills/software-factory/references/closure.md").read_text(encoding="utf-8")
        for clause in ("disclosed self-review, not independent", "emits no dispatch/terminal events"):
            self.assertIn(clause, closure)
        roles = (ROOT / "skills/software-factory/references/roles.md").read_text(encoding="utf-8")
        for clause in ("fresh assignment", "continued-session delta", "disclosed self-review, not independent", "bounded interval"):
            self.assertIn(clause, roles)
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        self.assertIn("inline orchestrator retrospective is not a factory-role invocation", execution)
        closeout = (ROOT / "skills/software-factory/references/delivery-closeout.md").read_text(encoding="utf-8")
        for clause in ("re-query within a bounded interval", "inline orchestrator retrospective is not a factory-role invocation"):
            self.assertIn(clause, closeout)
        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        for clause in (
            "not a factory-role invocation",
            "restricted timestamp grammar",
            "source: unknown` requires `value: null` and `coverage: none",
            "cannot enter the receipt-only closeout",
        ):
            self.assertIn(clause, retrospective)
        events = (ROOT / "skills/software-factory/references/invocation-events.md").read_text(encoding="utf-8")
        for clause in ("keyed by `task_id` within the run", "inline orchestrator retrospective is analysis"):
            self.assertIn(clause, events)
        records = (ROOT / "skills/software-factory/references/run-records.md").read_text(encoding="utf-8")
        self.assertIn("pro5 lessons check --strict", records)
        git_ship = (ROOT / "skills/git-ship/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("re-query within a bounded interval", git_ship)
        setup = (ROOT / "skills/setup-pentapro/references/factory-setup.md").read_text(encoding="utf-8")
        for clause in (
            "installed skill's `assets/agents/`",
            "create only the missing `pentapro/changes/` and `pentapro/changes/archive/` directories",
            "permission-key inventory",
        ):
            self.assertIn(clause, setup)
        repository = (ROOT / "skills/setup-pentapro/references/repository-setup.md").read_text(encoding="utf-8")
        self.assertIn("Setup-only runs create only missing `pentapro/changes/` and `pentapro/changes/archive/` directories", repository)
        ownership = (ROOT / "skills/agent-instructions/references/instruction-ownership.md").read_text(encoding="utf-8")
        self.assertIn("not installed with the skill package", ownership)
        setup_scenarios = (ROOT / "skills/setup-pentapro/evals/scenarios.md").read_text(encoding="utf-8")
        for clause in ("session-model/effort inheritance", "Inline retrospective fallback", "without creating pillar scaffolds"):
            self.assertIn(clause, setup_scenarios)
        sf_scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        for clause in ("Continued-session delta labeling", "Post-push CI observation", "Durable retrospective report timing", "Attempt sequencing and lessons strictness", "Metrics schema rejection"):
            self.assertIn(clause, sf_scenarios)
        git_scenarios = (ROOT / "skills/git-ship/evals/scenarios.md").read_text(encoding="utf-8")
        self.assertIn("CI observation timing", git_scenarios)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        for clause in ("2026-12-24", "OpenCode v2.6.7", "Antigravity CLI 1.6.4", "local host/mirror verification confirmed"):
            self.assertIn(clause, distribution)
        self.assertNotIn("tests cover positive/negative metadata plus preserved local model overrides", distribution)
        proof = (ROOT / "pentapro/proof/verification.md").read_text(encoding="utf-8")
        for clause in ("verify-frc-04", "review-frc-05", "7d8e4024", "implementation-review snapshot"):
            self.assertIn(clause, proof)
        reviews = (ROOT / "docs/history/reviews/README.md").read_text(encoding="utf-8")
        self.assertIn("final closure review", reviews)
        self.assertNotIn("with [final review](../../agents/runs/factory-review-consolidation/review-frc-03.md)", reviews)
        editorconfig = (ROOT / ".editorconfig").read_text(encoding="utf-8")
        self.assertIn("[*.py]\nindent_style = space\nindent_size = 4", editorconfig)
        for path in ("docs/reference/host-readiness-checklist.md", "docs/reference/factory-capability-matrix.md"):
            self.assertTrue((ROOT / path).read_bytes().endswith(b"\n"), path)
            self.assertFalse((ROOT / path).read_bytes().endswith(b"\n\n"), path)
        for path in ("docs/guides/pentapro-cenarios-sdd.md", "docs/guides/pentapro-simulacao.md"):
            text = (ROOT / path).read_text(encoding="utf-8")
            self.assertNotIn("factory_", text)
            self.assertNotIn("/home/dever", text)
        for path in ("README.md", "docs/reference/factory-run-persistence.md", "docs/reference/SKILL-EVALUATION.md"):
            text = (ROOT / path).read_text(encoding="utf-8")
            self.assertIn("does not run Cargo", text)
        evaluation = (ROOT / "docs/reference/SKILL-EVALUATION.md").read_text(encoding="utf-8")
        for clause in ("Porting journey plan", "Factory recovery plan", "Terminal UI boundary", "Web UI boundary", "Android UI boundary"):
            self.assertIn(clause, evaluation)
        coverage = (ROOT / "docs/reference/evaluation-coverage.md").read_text(encoding="utf-8")
        for clause in ("no recorded model trial", "read-only cases the automatic grader checks only mutation boundaries", "Registered graders differ by case"):
            self.assertIn(clause, coverage)
        parity = (ROOT / "docs/reference/pro5-runtime-parity.md").read_text(encoding="utf-8")
        for clause in ("Audit report invocation fields", "skillUsage", "Metrics validation", "Host-check template path", "1.1.2"):
            self.assertIn(clause, parity)
        for path in ("skills",):
            for file in (ROOT / path).rglob("*"):
                if file.is_file():
                    self.assertNotIn("/home/dever", file.read_text(encoding="utf-8", errors="ignore"), str(file))

    def test_followup_review_docs_guidance_and_metadata(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for clause in (
            "[CONTRIBUTING.md](CONTRIBUTING.md)",
            "[SECURITY.md](SECURITY.md)",
            "PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity",
            "cargo check --locked --tests --target x86_64-pc-windows-msvc",
            "cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings",
            "dated 2026-11-06 (not the current 27-skill collection)",
            "Native Rust recovery-control suites",
            "`evals/scenarios.md` maintenance cases",
            "### Installation and activation",
            "#### Install with the skills CLI",
            "#### Manual installation",
        ):
            self.assertIn(clause, readme)
        self.assertNotIn("cargo clippy --locked --offline", readme)
        self.assertNotIn("cargo test --locked --offline", readme)
        self.assertLess(
            readme.index("## AI development workflow"),
            readme.index("## License and attribution"),
        )
        self.assertTrue(readme.rstrip().endswith("</small></p>"))
        gitignore = (ROOT / ".gitignore").read_text(encoding="utf-8")
        for pattern in (
            ".pentapro-engine.lock",
            ".pentapro-stage-*",
            ".pentapro-tx-*.tmp",
            ".pentapro/",
        ):
            self.assertIn(pattern, gitignore)
        archive = (ROOT / "pentapro/changes/archive/README.md").read_text(encoding="utf-8")
        for clause in ("Status", "Current phase", "Historical snapshot notice", "frozen"):
            self.assertIn(clause, archive)
        routing = (ROOT / "docs/reference/SKILL-ROUTING.md").read_text(encoding="utf-8")
        generic = routing.split("## Generic owners", 1)[1].split("The earlier closure round", 1)[0]
        for skill in sorted(path.parent.name for path in (ROOT / "skills").glob("*/SKILL.md")):
            self.assertIn(f"](../../skills/{skill}/SKILL.md)", generic, skill)
        inventory = (ROOT / "docs/reference/factory-script-inventory.md").read_text(encoding="utf-8")
        self.assertIn("Nine package-local Python runtime helpers were removed", inventory)
        self.assertIn("Justified maintenance, evaluation, release, installer and host-adapter scripts remain below", inventory)
        reviews = (ROOT / "docs/history/reviews/README.md").read_text(encoding="utf-8")
        for report in ("verify-fcr-05.md", "review-fcr-05.md", "verify-fcr-06.md", "review-fcr-06.md"):
            self.assertIn(report, reviews)
        for path in ("pentapro/proof/verification.md", "pentapro/process/index.md"):
            text = (ROOT / path).read_text(encoding="utf-8")
            self.assertIn("verify-fcr-06.md", text)
            self.assertIn("review-fcr-06.md", text)
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", factory)
        self.assertIn("never represent the ledger as whole-run coverage", factory)
        roles = (ROOT / "skills/software-factory/references/roles.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", roles)
        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", retrospective)
        self.assertIn("Use `coverage: complete` only for the declared pre-primary window", retrospective)
        closeout = (ROOT / "skills/software-factory/references/delivery-closeout.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", closeout)
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", execution)
        scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        self.assertIn("pre-primary observation cutoff", scenarios)
        for path in ("pentapro/product/features.md", "pentapro/production/operations.md"):
            self.assertIn("3.11.3", (ROOT / path).read_text(encoding="utf-8"))
        self.assertEqual((ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8").split('version: "', 1)[1].split('"', 1)[0], "1.9.6")

    def test_final_audit_closure_sync_and_metadata(self):
        maintained_docs = (
            "docs/history/reviews/README.md",
            "pentapro/proof/verification.md",
            "pentapro/process/index.md",
            "pentapro/production/operations.md",
        )
        for path in maintained_docs:
            text = (ROOT / path).read_text(encoding="utf-8")
            errors = closure_sync_errors(text)
            self.assertEqual(errors, [], f"{path}: {errors}")
            self.assertTrue(closure_sync_errors(text.replace("review-ffr-02.md", "review-ffr-01.md")))
            self.assertTrue(closure_sync_errors(text.replace("2026-12-24T19:13Z", "")))
            self.assertTrue(closure_sync_errors(text.replace("three OpenCode model", "OpenCode models")))
        reviews = (ROOT / "docs/history/reviews/README.md").read_text(encoding="utf-8")
        self.assertTrue(
            closure_sync_errors(
                "Factory follow-up review: verify-ffr-01 PASS WITH NOTES; publication/CI pending."
            )
        )
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for phrase in (
            "2026-12-24 factory final audit",
            "records earlier bounded corrections",
        ):
            self.assertIn(phrase, readme)
        state_lines = [
            next(line for line in readme.splitlines() if marker in line)
            for marker in (
                "After an interrupted operation,",
                "- **Pro5 binary:**",
                "- **Stale Pro5 state.**",
            )
        ]
        for line in state_lines:
            self.assertEqual(state_paths_errors(line), [])
            self.assertTrue(state_paths_errors(line.replace(".pentapro-tx-*.tmp", "")))
            self.assertTrue(state_paths_errors(line.replace(".pentapro/", "")))
        stale_state = "inspect stale `.pentapro-engine.lock` or `.pentapro-stage-*` state before manual recovery"
        self.assertTrue(state_paths_errors(stale_state))
        runs_readme = (ROOT / "docs/agents/runs/README.md").read_text(encoding="utf-8")
        exception_clauses = (
            "Preserved pre-dispatch timestamp gap",
            "ffr-spec-01-request",
            "2026-12-24T15:00:00Z",
            "2026-12-24T17:15:44Z",
            "8,144-second",
            "pre-filled",
            "not invocation duration",
            "preserved without rewriting",
            "LL-096",
        )
        self.assertEqual(missing_phrases(runs_readme, exception_clauses), [])
        self.assertTrue(missing_phrases("Known historical exceptions: none.", exception_clauses))
        for path in (
            "plugin.json",
            ".codex-plugin/plugin.json",
            ".antigravity-plugin/plugin.json",
            "package.json",
        ):
            self.assertEqual(json.loads((ROOT / path).read_text(encoding="utf-8"))["version"], "3.11.3")
        self.assertIn("| [Software Factory](skills/software-factory/SKILL.md) | 1.9.6 |", readme)
        self.assertEqual(
            (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8").split('version: "', 1)[1].split('"', 1)[0],
            "1.9.6",
        )
        self.assertNotIn("current bundle 3.11.2", readme)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        self.assertNotIn("3.11.2 is the current bundle", distribution)
        self.assertIn("Final audit bundle 3.11.3", distribution)
        for path in ("pentapro/product/features.md", "pentapro/production/operations.md"):
            self.assertIn("current bundle is 3.11.3", (ROOT / path).read_text(encoding="utf-8"))

    def test_readme_structure_and_negative_controls(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.assertEqual(readme_structure_errors(readme), [])
        variants = (
            readme.replace(
                "## Install PentaPRO\n",
                "## Install PentaPRO\n\n## Install PentaPRO\n",
                1,
            ),
            readme.replace(
                "### Installation and activation\n",
                "### Installation and activation\n\n### Installation and activation\n",
                1,
            ),
            readme.replace("## AI development workflow", "## Workflow removed", 1),
            readme.replace("</small></p>", "", 1),
            readme.replace("- [Install PentaPRO](#install-pentapro)", "- [Install PentaPRO]", 1),
        )
        for variant in variants:
            self.assertTrue(readme_structure_errors(variant))

    def test_metrics_semantics_across_six_software_factory_files_and_guidance(self):
        six_files = (
            "skills/software-factory/SKILL.md",
            "skills/software-factory/references/roles.md",
            "skills/software-factory/references/retrospective.md",
            "skills/software-factory/references/delivery-closeout.md",
            "skills/software-factory/references/execution.md",
            "skills/software-factory/evals/scenarios.md",
        )
        for path in six_files:
            text = (ROOT / path).read_text(encoding="utf-8")
            errors = metrics_semantics_errors(text)
            self.assertEqual(errors, [], f"{path}: {errors}")
            self.assertTrue(metrics_semantics_errors(text.replace("pre-primary observation cutoff", "completion snapshot")))
            self.assertTrue(metrics_semantics_errors(text.replace("`partial`", "`complete`", 1)))
        self.assertTrue(metrics_semantics_errors("Record whole-run metrics as complete when convenient."))

        events = (ROOT / "skills/software-factory/references/invocation-events.md").read_text(encoding="utf-8")
        event_clauses = (
            "Capture `occurred_at` from the actual host clock when appending each event.",
            "Never prefill, backdate, copy from a plan or prior event",
            "Request→dispatch waiting is handoff latency, not invocation duration.",
            "Invocation elapsed time is available only from observed dispatch→terminal timestamps",
            "request→dispatch handoff waits separately",
            "request→dispatch gap or placeholder timestamp",
            "preserve its bytes",
            "component intervals",
        )
        self.assertEqual(missing_phrases(events, event_clauses), [])
        self.assertTrue(missing_phrases("Request timestamps may be prefilled; use request-to-terminal elapsed time.", event_clauses))

        retrospective = (ROOT / "skills/software-factory/references/retrospective.md").read_text(encoding="utf-8")
        retrospective_clauses = (
            "Compute timelines from observed timestamps",
            "report request→dispatch handoff wait separately from dispatch→terminal invocation duration",
            "never fold an unexplained, placeholder or pre-filled timestamp gap into invocation duration",
            "disclose component intervals and treat unknown causes as unknown",
            "phase/wall duration from observed timestamps",
            "request→dispatch handoff wait reported separately from dispatch→terminal invocation duration",
        )
        self.assertEqual(missing_phrases(retrospective, retrospective_clauses), [])

        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        execution_clauses = (
            "a new feature or material behavior change uses the reviewed change contract",
            "a clearly localized, reversible bug fix or improvement with known expected behavior uses the direct implementation route with a regression or affected check",
            "an unclear-cause defect routes through `diagnose-defect` before editing",
            "preflight the contract's verbatim acceptance commands against installed CLI help",
            "verify lifecycle, timing and owner claims against the owning references on the current snapshot",
            "serialize or isolate full build/test suites that use shared target/cache directories when timing-sensitive",
            "record the observation and isolated/full rerun results without claiming an unproven cause from temporal correlation",
        )
        self.assertEqual(missing_phrases(execution, execution_clauses), [])
        self.assertTrue(missing_phrases("Run Cargo concurrently and treat any flake as contention.", execution_clauses))

        scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        scenario_clauses = (
            "Final audit controls (authored, not executed model trials)",
            "Event timestamp and dispatch-wait integrity",
            "Parallel build/test isolation",
            "Contract command and timing preflight",
            "Autonomous bug-fix/improvement routing",
            "never prefill/backdate/reuse timestamps",
            "do not claim unproven cause from temporal correlation",
            "Clear localized reversible bug/improvement uses direct route with regression/affected checks",
        )
        self.assertEqual(missing_phrases(scenarios, scenario_clauses), [])

    def test_final_audit_lessons_are_complete_and_unique(self):
        lessons = (ROOT / "docs/agents/lessons-learned.md").read_text(encoding="utf-8")
        self.assertEqual(lesson_errors(lessons), [])
        for clause in (
            "## LL-096 — Capture event timestamps from the host clock and separate handoff wait from invocation duration",
            "## LL-097 — Serialize or isolate concurrent full build/test suites sharing a target",
            "## LL-098 — Distinguish aggregate change-scope hash from single-file digest when stamping change gates",
            "cause unconfirmed",
            "pro5 run scope",
            "change-basis gates",
            "preserved the frozen ledger unchanged",
        ):
            self.assertIn(clause, lessons)
        self.assertTrue(lesson_errors(lessons.replace("## LL-098", "## LL-097")))
        self.assertTrue(lesson_errors(lessons.replace("## LL-097 — Serialize or isolate concurrent full build/test suites sharing a target\n", "")))

    def test_archive_readme_indexes_every_archived_change(self):
        archive_root = ROOT / "pentapro/changes/archive"
        readme = (archive_root / "README.md").read_text(encoding="utf-8")
        directories = sorted(path.name for path in archive_root.iterdir() if path.is_dir())
        self.assertGreater(len(directories), 0)
        self.assertIn("## Complete archive index", readme)
        index = readme.split("## Complete archive index", 1)[1]
        listed = re.findall(r"^- \[([^]]+)\]\(([^)]+)/change\.md\)$", index, re.M)
        self.assertEqual([name for name, _ in listed], directories)
        self.assertTrue(all(target == name for name, target in listed))
        self.assertEqual(len({name for name, _ in listed}), len(directories))
        for name in directories:
            self.assertTrue((archive_root / name / "change.md").is_file(), name)


if __name__ == "__main__":
    unittest.main()
