#!/usr/bin/env python3
"""Check that in-scope scripts/evals/plugin/test files are classified in the inventory manifest.

This is a lightweight guard against unclassified scripts. It does not measure line coverage.
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "scripts" / "script-inventory-manifest.json"
ALLOWED = {"test", "fixture-or-overlay", "helper", "check", "optional-smoke", "optional-example"}
SCRIPT_SUFFIXES = {".py", ".mjs", ".cjs", ".js", ".ts", ".tsx", ".sh", ".bash"}
YAML_SUFFIXES = {".yml", ".yaml"}
YAML_ROOTS = (".github/workflows/", "skills/pr-quiz/assets/")
EXCLUDED_PARTS = {".git", "target", "node_modules", "__pycache__", ".agents", ".opencode", ".codex"}
EXCLUDED_PREFIXES = ("pentapro/changes/archive/",)
REFERENCED_PATH = re.compile(
    r"(?<![\w/.-])((?:scripts|test|evals|skills|src|\.github)/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*\.(?:py|mjs|cjs|js|ts|tsx|sh|bash|rs|yml|yaml))\b"
)


def in_scope(root: Path) -> set[str]:
    try:
        listing = subprocess.check_output(
            ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
            cwd=root,
            stderr=subprocess.DEVNULL,
        )
        candidates = [root / os.fsdecode(raw) for raw in listing.split(b"\0") if raw]
    except (OSError, subprocess.CalledProcessError):
        candidates = list(root.rglob("*"))
    files: set[str] = set()
    for f in candidates:
        if not f.is_file():
            continue
        rel = f.relative_to(root)
        rp = rel.as_posix()
        suffix = f.suffix.lower()
        executable_yaml = suffix in YAML_SUFFIXES and rp.startswith(YAML_ROOTS)
        if suffix not in SCRIPT_SUFFIXES and not executable_yaml:
            continue
        if any(part in EXCLUDED_PARTS for part in rel.parts) or rp.startswith(EXCLUDED_PREFIXES):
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
        status = meta.get("test_status")
        if not isinstance(status, str) or not status.strip():
            bad.append(f"{f}: missing test_status")
            continue
        for reference in sorted(set(REFERENCED_PATH.findall(status))):
            if not (ROOT / reference).is_file():
                bad.append(f"{f}: test_status references missing path {reference}")
    for e in extra:
        bad.append(f"{e}: manifest entry not in scope (stale)")
    if missing or bad:
        for m in missing:
            print(f"FAIL: in-scope file missing from manifest: {m}", file=sys.stderr)
        for b in bad:
            print(f"FAIL: {b}", file=sys.stderr)
        return 1
    print(f"OK: {len(scope)} in-scope files classified in {MANIFEST.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
