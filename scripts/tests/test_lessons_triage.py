"""Reconcile the lessons-triage summary with its matrix dispositions."""

from __future__ import annotations

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TRIAGE = ROOT / "docs" / "agents" / "lessons-triage-2026-12-11.md"

DISPOSITIONS = {
    "Implemented in this maintenance": "Implemented now",
    "Covered by an existing control": "Covered",
    "Process guidance only": "Guidance",
    "Superseded / retired": "Retired",
}


def summary_counts(text: str) -> dict[str, int]:
    counts = {}
    for label, _disposition in DISPOSITIONS.items():
        match = re.search(rf"^\| {re.escape(label)} \| (\d+)", text, flags=re.MULTILINE)
        if match:
            counts[label] = int(match.group(1))
    return counts


def matrix_counts(text: str) -> dict[str, int]:
    counts = {label: 0 for label in DISPOSITIONS}
    for line in text.splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 5 or not re.fullmatch(r"LL-\d{3}", cells[0]):
            continue
        disposition = cells[-1]
        for label, expected in DISPOSITIONS.items():
            if disposition == expected:
                counts[label] += 1
                break
        else:
            raise AssertionError(f"Unknown disposition {disposition!r} for {cells[0]}")
    return counts


class LessonsTriageSummary(unittest.TestCase):
    def test_summary_matches_matrix(self):
        text = TRIAGE.read_text(encoding="utf-8")
        self.assertEqual(
            summary_counts(text),
            matrix_counts(text),
            "triage summary counts must be derived from the matrix dispositions",
        )

    def test_every_lesson_appears_once(self):
        text = TRIAGE.read_text(encoding="utf-8")
        ids = re.findall(r"^\| (LL-\d{3}) \|", text, flags=re.MULTILINE)
        self.assertEqual(len(ids), 33)
        self.assertEqual(len(set(ids)), 33)


if __name__ == "__main__":
    unittest.main()
