"""Keep durable rules in one owner instead of duplicating instruction sentences."""
from collections import defaultdict
from pathlib import Path
from unittest import mock
import datetime
import json
import math
import re
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[2]
OWNERSHIP = ROOT / "skills" / "agent-instructions" / "references" / "instruction-ownership.md"
TEMPLATE = ROOT / "skills" / "setup-pentapro" / "assets" / "AGENTS.md"
TOKEN_SECTION = "## Token Efficiency"
MIN_SENTENCE = 120
ARCHIVED_MULTI_CHANGE = "2026-12-25_multi-change-sprint"
ARCHIVED_CONTRACT_FILES = (
    "change.md",
    "product.md",
    "project.md",
    "production.md",
    "proof.md",
    "process.md",
)
EXPECTED_CONTRACT_FILES = (
    "change.md",
    "product.md",
    "project.md",
    "production.md",
    "proof.md",
    "process.md",
)
ARCHIVE_INDEX_ENTRY = f"- [{ARCHIVED_MULTI_CHANGE}]({ARCHIVED_MULTI_CHANGE}/change.md)"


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


def archive_contract_errors(root):
    root = Path(root)
    errors = []
    archive_dir = root / "pentapro/changes/archive" / ARCHIVED_MULTI_CHANGE
    if not archive_dir.is_dir():
        errors.append(f"missing archived change directory: {ARCHIVED_MULTI_CHANGE}")
    else:
        for name in ARCHIVED_CONTRACT_FILES:
            if not (archive_dir / name).is_file():
                errors.append(f"missing archived contract file: {name}")
    index = root / "pentapro/changes/archive/README.md"
    if not index.is_file():
        errors.append("missing archive index: pentapro/changes/archive/README.md")
    else:
        index_lines = {line.strip() for line in index.read_text(encoding="utf-8").splitlines()}
        if ARCHIVE_INDEX_ENTRY not in index_lines:
            errors.append(f"archive index missing entry: {ARCHIVE_INDEX_ENTRY}")
    if (root / "pentapro/changes" / ARCHIVED_MULTI_CHANGE).exists():
        errors.append(f"active change directory exists: {ARCHIVED_MULTI_CHANGE}")
    return errors


def write_archived_contract_fixture(root, *, index_entry=True, active=False):
    root = Path(root)
    archive_dir = root / "pentapro/changes/archive" / ARCHIVED_MULTI_CHANGE
    archive_dir.mkdir(parents=True)
    for name in EXPECTED_CONTRACT_FILES:
        (archive_dir / name).write_text("# fixture\n", encoding="utf-8")
    lines = ["# Archive index\n\n## Complete archive index\n\n"]
    if index_entry:
        lines.append(ARCHIVE_INDEX_ENTRY + "\n")
    (root / "pentapro/changes/archive/README.md").write_text(
        "".join(lines), encoding="utf-8"
    )
    if active:
        (root / "pentapro/changes" / ARCHIVED_MULTI_CHANGE).mkdir(parents=True)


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
    if len(headings) != 29:
        errors.append(f"expected 29 lesson headings, got {len(headings)}")
    if len(set(headings)) != len(headings):
        errors.append("duplicate lesson headings")
    for lesson_id in ("LL-096", "LL-097", "LL-098", "LL-099"):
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

    def test_review_residuals_documentation_and_metadata_sync(self):
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("planned multi-change sequence", factory)
        self.assertIn('version: "1.10.1"', factory)
        engine = (ROOT / "skills/pentapro-engine/SKILL.md").read_text(encoding="utf-8")
        self.assertIn("[parity ledger reference](references/parity-ledger.md)", engine)
        self.assertIn('version: "1.6.4"', engine)
        self.assertIn(
            "for non-receipt pushes, pull requests and manual dispatch; validated receipt-only push closeouts skip the heavy jobs after Pro5 classification and `--validate`",
            engine,
        )
        docs_index = (ROOT / "docs/README.md").read_text(encoding="utf-8")
        for guide in ("guides/pentapro-cenarios-sdd.md", "guides/pentapro-simulacao.md"):
            line = next(line for line in docs_index.splitlines() if guide in line)
            self.assertIn("Portuguese guide", line)
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        for clause in (
            "guidance-only 3.12.x bundles (inventory unchanged at 27 skills)",
            "the full Engine CI matrix for non-receipt pushes, pull requests and manual dispatch; validated receipt-only push closeouts skip the heavy jobs after Pro5 classification and `--validate`",
            "compares ignored `.agents/skills` and `.agents/plugin` mirrors with canonical `skills/` and `plugin/` via visible `diff -rq -x __pycache__` and fails on drift",
            "the 2026-12-25 factory review residuals change",
        ):
            self.assertIn(clause, readme)
        agents = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        for clause in (
            "classifies pushes with Pro5 so validated receipt-only closeout pushes run the lightweight `scope` lane while other pushes, pull requests and manual dispatch run Rust 1.100.0 on Linux, macOS and Windows",
            "conditional visible-output `diff -rq -x __pycache__` mirror checks for present ignored `.agents/skills`/`.agents/plugin` copies (clean CI checkouts have no `.agents`)",
            "after authorized skill/plugin changes refresh those ignored mirrors before local verification",
        ):
            self.assertIn(clause, agents)
        runs = (ROOT / "docs/agents/runs/README.md").read_text(encoding="utf-8")
        for clause in (
            "engine-baseline-reconciliation",
            "contains only `shipper-invocation-2026-12-07.md`",
            "no `run.json` or `events.jsonl`",
            "both the validate and engine workflows select the lightweight receipt-only lane for eligible record-only changes; the engine workflow restricts that lane to push events, so pull requests and manual dispatch remain full there",
        ):
            self.assertIn(clause, runs)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        for clause in (
            "## Review residuals bundle 3.12.1",
            "Software Factory 1.10.1",
            "`pentapro-engine` 1.6.4",
            "guidance-only 3.12.x bundles (inventory unchanged at 27 skills)",
        ):
            self.assertIn(clause, distribution)
        inventory = (ROOT / "docs/reference/factory-script-inventory.md").read_text(encoding="utf-8")
        for clause in (
            "classification/validation `scope` lane with non-canceling concurrency",
            "visible `diff -rq -x __pycache__` output",
            "local-only OpenCode model-override check",
        ):
            self.assertIn(clause, inventory)
        manifest = json.loads((ROOT / "scripts/script-inventory-manifest.json").read_text(encoding="utf-8"))
        self.assertIn("receipt-only scope lane", manifest[".github/workflows/engine.yml"]["test_status"])
        self.assertIn("mirror-guard tests", manifest["scripts/verify.sh"]["test_status"])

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
            "current bundle 3.12.1",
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
        self.assertIn("3.12.1 is the current bundle", distribution)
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
            self.assertIn("3.12.1", (ROOT / path).read_text(encoding="utf-8"))
        self.assertEqual((ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8").split('version: "', 1)[1].split('"', 1)[0], "1.10.1")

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
            self.assertEqual(json.loads((ROOT / path).read_text(encoding="utf-8"))["version"], "3.12.1")
        self.assertIn("| [Software Factory](skills/software-factory/SKILL.md) | 1.10.1 |", readme)
        self.assertEqual(
            (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8").split('version: "', 1)[1].split('"', 1)[0],
            "1.10.1",
        )
        self.assertNotIn("current bundle 3.11.2", readme)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        self.assertNotIn("3.11.2 is the current bundle", distribution)
        self.assertIn("Final audit bundle 3.11.3", distribution)
        for path in ("pentapro/product/features.md", "pentapro/production/operations.md"):
            self.assertIn("current bundle is 3.12.1", (ROOT / path).read_text(encoding="utf-8"))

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



def clause_pattern(clause):
    return clause[3:] if clause.startswith("re:") else re.escape(clause)


def clause_errors(text, clauses):
    haystack = normalized(text)
    errors = []
    for label, clause in clauses.items():
        pattern = clause_pattern(clause)
        match = re.search(pattern, haystack, re.I | re.S)
        if not match:
            errors.append(label)
            continue
        prefix = haystack[max(0, match.start() - 32):match.start()]
        if re.search(
            r"(?:^|[^A-Za-z])(?:not|never|no|without|cannot|do not|does not|must not)\s+(?:\w+\s+){0,3}$",
            prefix,
            re.I,
        ):
            errors.append(label)
    return errors


def assert_clause_matrix(test, source, text, clauses):
    errors = clause_errors(text, clauses)
    test.assertEqual(errors, [], f"{source}: {errors}")
    haystack = normalized(text)
    for label, clause in clauses.items():
        pattern = clause_pattern(clause)
        removed = re.sub(pattern, "", haystack, flags=re.I | re.S)
        negated = re.sub(pattern, lambda match: "never " + match.group(0), haystack, flags=re.I | re.S)
        test.assertIn(label, clause_errors(removed, clauses), f"{source}: removal of {label} was not detected")
        test.assertIn(label, clause_errors(negated, clauses), f"{source}: negation of {label} was not detected")


class MultiChangeSprintContractTests(unittest.TestCase):
    """MCL-R1..R5 positive semantics, mutation controls, versions and scope guards."""

    def test_multi_change_intake_decomposition_and_announcement(self):
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "execution.md MCL-R1", execution, {
            "section heading": "## Planned multi-change sprints",
            "separable criteria": "two or more separable changes",
            "distinct kinds": "distinct features, modifications or fixes",
            "coherent outcome/contract": "coherent outcome, observable acceptance and a viable separate change contract and review",
            "cohesive feature stays one": "One cohesive feature or increment stays one change even across layers or many tasks",
            "do not split or merge": "do not split by layer or task count and do not merge unrelated outcomes",
            "ask only material ambiguity": "Ask the developer only when decomposition or ordering is materially ambiguous",
            "announcement timing": "Before opening the first change, announce the plan in the response",
            "unique identities checked": "unique two- or three-word identities checked against active and archive names",
            "outcome and scope each": "intended outcome and scope for each entry",
            "dependency order rationale": "dependency-based order and its rationale",
            "sequential processing": "factory will create and process the changes sequentially",
            "directory at turn": "Open each `pentapro/changes/<name>/` directory only when its turn starts",
            "one active change": "keep one active change at a time",
        })
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "software-factory SKILL MCL-R1", factory, {
            "planned sequence": "announced multi-change sequence",
            "discovery identifies changes": "Discovery identifies two or more separable changes before the first change opens",
            "announce and serialize": "announce the ordered sequence, create each directory only at its turn and process one active change at a time",
            "reference link": "planned multi-change sprints",
        })
        penta = (ROOT / "skills/penta-pro/SKILL.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "penta-pro SKILL MCL-R1", penta, {
            "separable features": "two or more separable features, modifications or fixes",
            "cohesive stays one": "one cohesive feature or increment stays a single change even across layers or many tasks",
            "contribute plan": "Contribute candidate identities, outcomes and dependency order for the orchestrator's plan announcement",
            "ask ambiguity only": "ask only when decomposition or ordering is materially ambiguous",
            "future dirs at turn": "create future change directories only when each sprint starts",
        })
        discovery = (ROOT / "skills/penta-pro/references/discovery.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "discovery MCL-R1", discovery, {
            "section heading": "## Multi-change discovery",
            "separable changes": "two or more separable changes",
            "coherent outcome/contract": "coherent outcome, observable acceptance and a viable separate change contract and review",
            "cohesive stays single": "One cohesive feature or increment remains a single change",
            "no split or merge": "do not split because of layer boundaries or task count and do not merge unrelated outcomes",
            "unique identities": "unique two- or three-word identities checked against active and archive names",
            "dependency order": "dependency-based order with rationale",
            "material ambiguity": "Ask only when decomposition or ordering is materially ambiguous",
            "no backlog or future dirs": "Do not create future change directories or a separate backlog",
        })

    def test_multi_change_plan_persistence_and_serial_handoff(self):
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "execution.md MCL-R2", execution, {
            "record full plan": "Record the announced sequence (identities, outcomes, order, current position and remaining entries) in the first active change's `process.md`",
            "link request and position": "link the original request, plan position and predecessor/successor in `change.md`",
            "next action run record": "keep the next action in the existing run record",
            "carry and open successor": "Carry remaining entries into each successor and open it only after the previous change closes and archives, linking its archived path",
            "collision mapping": "If a planned identity collides later, choose a new unused identity and record the mapping in the current active or successor record without rewriting an archived predecessor",
            "no extra store": "Do not add a backlog file, new field or schema, extra or sixth dimension, parallel state store, skill or role",
            "no pre-create": "never pre-create future active directories",
            "preserve safety": "Preserve stable IDs, baseline reconciliation and existing archive-collision safety",
        })
        records = (ROOT / "skills/software-factory/references/change-records.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "change-records.md MCL-R2", records, {
            "plan in process": "full plan—identities, outcomes, dependency order, current position and remaining entries—lives in the active change's `process.md`",
            "change links": "`change.md` links the original request, plan position and predecessor/successor or archived path",
            "successor carries remaining": "each successor carries the remaining entries",
            "one active and successor order": "Keep one active change directory at a time: create future directories only at their turn and open a successor only after its predecessor closes/archives",
            "collision mapping": "If a planned identity collides later, choose a new unused name and record the mapping in the current active or successor record without rewriting an archived predecessor",
            "run next action": "The existing run record's next action tracks the active sprint",
            "no extra store": "Add no backlog file, new schema field, extra or sixth dimension, parallel state store, skill or role",
        })
        process_template = (ROOT / "skills/penta-pro/assets/change/process.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "process template MCL-R2", process_template, {
            "record ordered plan": "record the ordered plan here: unique identities, intended outcome/scope for each entry, dependency order, current position and remaining entries",
            "future directory at turn": "Create each future change directory only when its turn starts",
            "successor order and carry": "open a successor only after the predecessor closes/archives, and carry the remaining entries into that successor",
            "collision mapping": "Record a later identity collision and replacement mapping here or in the successor without rewriting an archived predecessor",
            "no extra store": "Never add a backlog file, new schema field or parallel plan store",
        })
        change_template = (ROOT / "skills/penta-pro/assets/change/change.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "change template MCL-R2", change_template, {
            "plan position": "link the announced plan record and your position in it",
            "predecessor/successor": "link predecessor change/archive and any successor when applicable",
        })
        specification = (ROOT / "skills/penta-pro/references/change-specification.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "change-specification MCL-R2", specification, {
            "plan in process": "record the ordered entries, current position and remaining work in the active `process.md`",
            "change links": "`change.md` links the original request, position in the plan and predecessor/successor or archived path",
            "successor order/carry": "Open a successor only after its predecessor closes/archives and carry the remaining entries into it",
            "collision mapping": "new unused identity recorded in the current active or successor record without editing an archived predecessor",
            "one active no extra": "Keep one active change at a time, never pre-create future directories, and add no backlog file, new schema field, extra or sixth dimension or parallel state store",
        })
        skills = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))["skills"]
        self.assertEqual(len(skills), 27)
        self.assertFalse(any("backlog" in path.lower() for path in skills))
        self.assertFalse(any("backlog" in path.name.lower() for path in (ROOT / "skills").iterdir()))
        self.assertFalse(any("backlog" in path.name.lower() for path in (ROOT / "pentapro/changes").iterdir()))

    def test_multi_change_lesson_record_and_negative_control(self):
        lessons = (ROOT / "docs/agents/lessons-learned.md").read_text(encoding="utf-8")
        self.assertEqual(lesson_errors(lessons), [])
        for clause in (
            "## LL-099 — Pin ordering words in mutation clauses and label dirty-worktree scope guards",
            "Before opening the first change",
            "dirty-versus-HEAD",
            "harmless shrinkage",
            "Status: validated in context",
        ):
            self.assertIn(clause, lessons)
        self.assertTrue(lesson_errors(lessons.replace("## LL-099", "## LL-098")))
        self.assertTrue(lesson_errors(lessons.replace("## LL-099 — Pin ordering words in mutation clauses and label dirty-worktree scope guards\n", "")))

    def test_multi_change_full_flow_continuation_and_authority(self):
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "execution.md MCL-R3", execution, {
            "full lifecycle": "normal full sprint lifecycle: discovery and specification, independent specification review, planning, implementation, verification, independent review, result acceptance under actual authority, consolidation/archive, authorized publication and existing records",
            "immediate same session": "After a change's closure completes, immediately start the next planned change in the same request and session without asking the developer to confirm continuation or issue a new request, and continue through the final planned change",
            "questions allowed": "Normal consequential questions during each change remain allowed",
            "stop only": "Stop only for an explicit developer instruction, a mandatory project gate, a named critical blocker, repeated non-progress or exhausted budget—not merely because other planned changes remain",
            "default acceptance per change": "Default explicit result acceptance remains per change",
            "per-change gate then continue": "honor the explicit acceptance gate for each change and continue automatically after approval and closure",
            "exact advance wording": "Only exact recorded developer wording that explicitly authorizes processing the whole planned sequence through closure/delivery without per-change decisions grants advance authority",
            "never infer": "never infer it from a broad request, the plan announcement, silence or elapsed time",
            "preserve narrower authority": "Preserve narrower, local-only or separately requested authority",
            "record blocked/cancelled": "Record blocked, cancelled or revised work, recoverable partial effects and the resume action",
            "no skip/reorder/drop": "do not silently skip, reorder or drop a planned change, promote abandoned intent or start dependent work on an unclosed predecessor",
        })
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "software-factory SKILL MCL-R3", factory, {
            "immediate next": "After a planned change closes, immediately start the next in the same request/session",
            "per-change default": "normal per-change result acceptance unless exact recorded wording authorizes the whole sequence",
            "closure continuation": "immediately begin the next planned change in the same request and session—no new developer request or continuation confirmation",
            "default not advance": "Default per-change result acceptance remains and does not authorize later changes; advance authority requires exact recorded wording for the whole sequence",
        })
        closure = (ROOT / "skills/software-factory/references/closure.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "closure.md MCL-R3", closure, {
            "carry and link": "Link the archived predecessor path and carry the remaining plan entries from the predecessor's `process.md`",
            "per-change lifecycle/acceptance": "Each successor runs its own full lifecycle and gates with default per-change result acceptance unless exact recorded wording granted advance authority for the whole sequence",
            "cancellation/blocker safety": "Cancellation or a blocker records partial effects, plan position and resume action; no planned item is dropped, skipped, reordered or used to start dependent work on an unclosed predecessor",
        })
        scenarios = (ROOT / "skills/software-factory/evals/scenarios.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "software-factory scenarios MCL-R3", scenarios, {
            "section": "Multi-change sprint controls (authored, not executed model trials)",
            "broad matching": "Matching: broad request with separable changes",
            "announce before opening": "announces unique two/three-word identities checked against active/archive names, each outcome/scope, dependency order/rationale and sequential processing before opening the first change",
            "ambiguous": "Ambiguous decomposition or order",
            "non-matching": "Non-matching: cohesive single feature or narrower route",
            "advance vs default": "Advance authority versus default result acceptance",
            "questions/blockers": "Consequential questions, blockers and cancellation",
            "resumption/collision": "Resumption and identity collision",
            "no inference": "neither infers acceptance from broad request, plan, silence or time",
            "not merely remaining": "not merely because planned changes remain",
            "no silent skip": "silently skips, reorders or drops no planned change",
            "collision mapping": "collision picks a new unused identity and records the mapping in current active/successor without rewriting the archive",
        })
        guides = {
            "docs/guides/guia-fabrica-changes.md": {
                "separable": "duas ou mais features, modificações ou correções separáveis",
                "unique names": "identidades únicas de duas ou três palavras",
                "one active": "única change ativa por vez",
                "immediate": "começa imediatamente na mesma solicitação/sessão",
                "per-change acceptance": "aceitação explícita do resultado continua sendo por change",
                "advance wording": "autorização explícita registrada",
                "no inference": "pedido amplo, o anúncio do plano, silêncio ou tempo decorrido não bastam",
                "questions": "Perguntas consequentes e bloqueios normais",
                "no skip": "Não se pula, reordena nem abandona silenciosamente",
                "collision": "nome que colida depois recebe nova identidade",
            },
            "docs/guides/pentapro-cenarios-sdd.md": {
                "separable": "duas ou mais features, modificações ou correções separáveis",
                "one active": "mantém apenas uma change ativa por vez",
                "immediate": "começa imediatamente na mesma sessão, sem novo pedido",
                "per-change acceptance": "aceitação explícita do resultado permanece por change",
                "advance wording": "autorização explícita registrada",
                "no inference": "pedido amplo ou o anúncio do plano não bastam",
                "no skip": "Não se pula, reordena nem abandona silenciosamente",
                "collision": "identidade planejada colidir depois",
            },
            "docs/guides/pentapro-simulacao.md": {
                "separable": "duas ou mais features, modificações ou correções com resultado próprio",
                "one active": "Só existe uma change ativa por vez",
                "immediate": "começa imediatamente na mesma sessão, sem novo pedido",
                "per-change acceptance": "aceitação explícita do resultado continua por change",
                "advance wording": "autorização explícita registrada",
                "no inference": "pedido amplo, o anúncio do plano, silêncio ou tempo decorrido não bastam",
                "collision": "colisão posterior de nome escolhe nova identidade",
            },
        }
        for relative, clauses in guides.items():
            assert_clause_matrix(self, relative, (ROOT / relative).read_text(encoding="utf-8"), clauses)

    def test_preserved_routes_scope_guard_and_versions(self):
        execution = (ROOT / "skills/software-factory/references/execution.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "execution.md MCL-R4", execution, {
            "single change no loop": "A request resolving to one change keeps the existing single-sprint flow without an extra plan or loop",
            "narrow routes": "Direct localized edits, small clear updates, exploration/specification-only requests, bounded single-agent work and setup separation keep their narrower routes",
            "no mechanism or bypass": "This outer loop adds no skill, role, dependency, runtime command, schema, backlog store or host configuration and bypasses no documentation, review, verification, acceptance, archive or publication authority",
        })
        factory = (ROOT / "skills/software-factory/SKILL.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "software-factory SKILL MCL-R4", factory, {
            "single/narrow unchanged": "a single change and narrower routes stay unchanged",
            "selected scope": "Respect the user's selected scope",
        })
        process_template = (ROOT / "skills/penta-pro/assets/change/process.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "process template MCL-R4", process_template, {
            "single change ordinary": "A single change keeps the ordinary sprint flow without an extra sequence",
            "no extra state": "do not add a sixth dimension or competing state store",
        })
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "README MCL-R5", readme, {
            "separable": "two or more separable features, modifications or fixes",
            "announced plan": "unique two/three-word identities, each outcome/scope and dependency order before opening the first change",
            "cohesive one": "one cohesive feature or increment remains one change",
            "routes unchanged": "single-change and narrower routes stay unchanged",
            "one active": "only one active change exists at a time",
            "existing records only": "existing active `process.md`/`change.md` and run record—no backlog or parallel state store",
            "immediate continuation": "After each closure the next planned change starts immediately in the same request/session",
            "questions/blockers": "normal consequential questions and blockers still interrupt only dependent work",
            "default acceptance": "default per-change result acceptance remains unless exact recorded developer wording authorizes the whole planned sequence through closure/delivery",
        })
        routing = (ROOT / "docs/reference/SKILL-ROUTING.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "SKILL-ROUTING MCL-R5", routing, {
            "route row": "including a planned multi-change sequence",
            "sequencing": "sequencing announced multi-change plans one active change at a time with default per-change acceptance",
            "generic owner": "announced multi-change sequencing",
            "owner bullet": "planned multi-change sequence",
        })
        setup_template = (ROOT / "skills/setup-pentapro/assets/AGENTS.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "setup template MCL-R5", setup_template, {
            "sequence pointer": "announced sequential multi-change plan with one active change at a time",
            "per-change default": "default result acceptance stays per change and only exact recorded advance wording waives that gate",
            "single unchanged": "Single-change routes stay unchanged",
        })
        root = (ROOT / "AGENTS.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "root AGENTS MCL-R5", root, {
            "sequence pointer": "one sprint or its announced sequential multi-change plan—one active change at a time",
            "routes unchanged": "single-change and narrow routes stay unchanged",
            "default scope": "One explicit approval of a reviewed result authorizes consolidation, archival, commit and normal push for that change by default",
            "narrower prevails": "present that scope at the acceptance gate and preserve narrower instructions",
            "no inferred advance": "broad requests, plans, silence and elapsed time never grant advance acceptance—only exact recorded wording for the whole planned sequence does",
        })
        penta_scenarios = (ROOT / "skills/penta-pro/evals/scenarios.md").read_text(encoding="utf-8")
        assert_clause_matrix(self, "penta-pro scenarios MCL-R5", penta_scenarios, {
            "section": "Multi-change discovery cases — 4.4.0",
            "matching": "Matching: broad request with two or more separable changes",
            "ambiguous": "Ambiguous: decomposition or order depends on a material decision",
            "non-matching": "Non-matching: one cohesive feature across layers/tasks",
            "resumption/collision": "Resumption and later identity collision",
            "one active/no future": "one active change at a time with no future directories pre-created",
            "collision mapping": "new unused identity and records the mapping in current active/successor without rewriting the archived predecessor",
        })

        versions = {
            "skills/software-factory/SKILL.md": ('version: "', "1.10.1"),
            "skills/penta-pro/SKILL.md": ('version: "', "4.4.0"),
            "skills/setup-pentapro/SKILL.md": ('version: "', "2.15.0"),
        }
        for relative, (needle, expected) in versions.items():
            text = (ROOT / relative).read_text(encoding="utf-8")
            self.assertIn(f'{needle}{expected}"', text, relative)
        process_pillar = (ROOT / "skills/penta-pro/assets/process.md").read_text(encoding="utf-8")
        self.assertIn("| Template version | 4.4.0 |", process_pillar)
        for path in ("plugin.json", ".codex-plugin/plugin.json", ".antigravity-plugin/plugin.json", "package.json"):
            self.assertEqual(json.loads((ROOT / path).read_text(encoding="utf-8"))["version"], "3.12.1", path)
        self.assertIn("current bundle 3.12.1", readme)
        self.assertNotIn("current bundle 3.11.3", readme)
        self.assertIn("| [Setup PentaPRO](#setup-pentapro) | 2.15.0 |", readme)
        self.assertIn("| [PentaPRO](#pentapro) | 4.4.0 |", readme)
        self.assertIn("| [Software Factory](skills/software-factory/SKILL.md) | 1.10.1 |", readme)
        distribution = (ROOT / "docs/reference/plugin-distribution.md").read_text(encoding="utf-8")
        self.assertIn("3.12.1 is the current bundle with 27 skills", distribution)
        self.assertNotIn("3.11.3 is the current bundle", distribution)
        self.assertIn("## Multi-change sprint bundle 3.12.0", distribution)
        self.assertIn("## Review residuals bundle 3.12.1", distribution)
        self.assertIn("## Final audit bundle 3.11.3", distribution)

    def test_archived_contract_guard_and_negative_controls(self):
        self.assertEqual(ARCHIVED_CONTRACT_FILES, EXPECTED_CONTRACT_FILES)
        self.assertEqual(archive_contract_errors(ROOT), [])
        for missing in EXPECTED_CONTRACT_FILES:
            with self.subTest(missing=missing), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                write_archived_contract_fixture(root)
                self.assertEqual(archive_contract_errors(root), [])
                (root / "pentapro/changes/archive" / ARCHIVED_MULTI_CHANGE / missing).unlink()
                errors = archive_contract_errors(root)
                self.assertIn(f"missing archived contract file: {missing}", errors)
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            write_archived_contract_fixture(root, index_entry=False)
            errors = archive_contract_errors(root)
            self.assertTrue(errors)
            self.assertTrue(any("archive index" in error for error in errors), errors)
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            write_archived_contract_fixture(root, active=True)
            errors = archive_contract_errors(root)
            self.assertTrue(errors)
            self.assertTrue(any("active change" in error for error in errors), errors)

    def test_assert_clause_matrix_evaluates_positive_once(self):
        clauses = {"durable": "durable clause"}
        with mock.patch.object(sys.modules[__name__], "clause_errors", wraps=clause_errors) as patched:
            assert_clause_matrix(self, "call count", "A durable clause is present.", clauses)
        self.assertEqual(patched.call_count, 3)


if __name__ == "__main__":
    unittest.main()
