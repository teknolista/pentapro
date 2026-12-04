#!/usr/bin/env python3
"""Check that in-scope scripts/evals/plugin/test files are classified in the inventory manifest.

This is a lightweight guard against unclassified scripts. It does not measure line coverage.
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs" / "script-inventory-manifest.json"
ALLOWED = {"test", "fixture-or-overlay", "helper", "check", "optional-smoke", "optional-example"}
PATTERNS = [
    "scripts/*.py", "scripts/tests/*.py", "scripts/tests/*.mjs",
    "evals/*.py", "evals/**/*.py",
    "skills/*/scripts/*.py", "skills/*/scripts/tests/*", "skills/*/scripts/tests/*/*",
    "skills/setup-pentapro/assets/prompt-logging/*.mjs",
    "skills/setup-pentapro/assets/prompt-logging/*.ts",
    "plugin/opencode.mjs", "test/differential.py", "test/fixtures/*.mjs",
    "scripts/**/*.sh", "skills/**/*.sh", "skills/**/*.cjs", "skills/**/*.mjs", "skills/**/*.js", "skills/**/*.ts",
]


def in_scope(root: Path) -> set[str]:
    files: set[str] = set()
    for p in PATTERNS:
        for f in root.glob(p):
            if not f.is_file() or "__pycache__" in f.parts:
                continue
            rp = f.relative_to(root).as_posix()
            if rp.startswith('.agents/') or rp.startswith('.opencode/'):
                continue
            files.add(rp)
    return files


def main() -> int:
    if not MANIFEST.exists():
        print(f"FAIL: missing manifest {MANIFEST}", file=sys.stderr)
        return 1
    data = json.loads(MANIFEST.read_text())
    if not isinstance(data, dict):
        print("FAIL: manifest must be a JSON object", file=sys.stderr)
        return 1
    scope = in_scope(ROOT)
    manifest_files = set(data.keys())
    missing = sorted(scope - manifest_files)
    extra = sorted(manifest_files - scope)
    bad = []
    for f, meta in data.items():
        if not isinstance(meta, dict):
            bad.append(f"{f}: entry must be object")
            continue
        cls = meta.get("classification")
        if cls not in ALLOWED:
            bad.append(f"{f}: invalid classification {cls!r}")
        if not isinstance(meta.get("test_status"), str) or not meta["test_status"].strip():
            bad.append(f"{f}: missing test_status")
    if missing or bad:
        for m in missing:
            print(f"FAIL: in-scope file missing from manifest: {m}", file=sys.stderr)
        for b in bad:
            print(f"FAIL: {b}", file=sys.stderr)
        return 1
    if extra:
        for e in extra:
            print(f"WARN: manifest entry not in scope (stale?): {e}", file=sys.stderr)
    print(f"OK: {len(scope)} in-scope files classified in {MANIFEST.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
