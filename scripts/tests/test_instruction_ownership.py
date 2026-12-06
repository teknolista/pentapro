"""Keep durable rules in one owner instead of duplicating instruction sentences."""
from collections import defaultdict
from pathlib import Path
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


if __name__ == "__main__":
    unittest.main()
