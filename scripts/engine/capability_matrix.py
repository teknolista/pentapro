#!/usr/bin/env python3
"""Generate the capability matrix and release-notes draft from the parity ledger.

Stdlib only, no network. The ledger is the single surface inventory; this script
only projects it into human-readable release evidence.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
MATRIX_LINE = re.compile(r"(?m)^\|\s*(I9-[A-Z]+-\d+)\s*\|\s*(.*?)\s*\|")


def matrix_rows(text: str) -> list[tuple[str, str]]:
    rows = []
    for match in MATRIX_LINE.finditer(text):
        identifier = match.group(1)
        if identifier.startswith(("I9-D-", "I9-DEF-")):
            continue
        statement = match.group(2).replace("`", "").strip()
        rows.append((identifier, statement))
    return rows


def load_ledger(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def summarize(ledger: dict, matrix: list[tuple[str, str]]) -> dict:
    referenced = {row["matrix"] for row in ledger["rows"]}
    matrix_ids = [identifier for identifier, _ in matrix]
    open_ids = [identifier for identifier in matrix_ids if identifier not in referenced]
    dispositions: dict[str, int] = {}
    for row in ledger["rows"]:
        dispositions[row["disposition"]] = dispositions.get(row["disposition"], 0) + 1
    return {
        "rows": len(ledger["rows"]),
        "matrix_rows": len(matrix),
        "open_ids": open_ids,
        "dispositions": dict(sorted(dispositions.items())),
    }


def short(text: str, limit: int = 150) -> str:
    text = " ".join(text.split())
    return text if len(text) <= limit else text[: limit - 1] + "…"


def render_matrix(ledger: dict, matrix: list[tuple[str, str]], version: str, commit: str) -> str:
    summary = summarize(ledger, matrix)
    by_matrix: dict[str, list[dict]] = {}
    for row in ledger["rows"]:
        by_matrix.setdefault(row["matrix"], []).append(row)
    lines = [
        "# PentaPRO Engine capability matrix",
        "",
        "Generated from the parity ledger by `scripts/engine/capability_matrix.py`.",
        "Do not edit by hand; regenerate after a ledger change.",
        "",
        f"- Engine version: `{version}`",
        f"- Source commit: `{commit}`",
        f"- Upstream: {ledger['upstream']['name']} {ledger['upstream']['version']} "
        f"(`{ledger['upstream']['commit']}`)",
        f"- Ledger rows: {summary['rows']}",
        f"- Matrix rows: {summary['matrix_rows']}",
        f"- Open matrix rows: {len(summary['open_ids'])}",
        "",
        "## Dispositions",
        "",
        "| Disposition | Rows |",
        "| --- | ---: |",
    ]
    for disposition, count in summary["dispositions"].items():
        lines.append(f"| `{disposition}` | {count} |")
    lines += [
        "",
        "## Matrix coverage",
        "",
        "| Matrix | Statement | Surfaces | Dispositions |",
        "| --- | --- | ---: | --- |",
    ]
    for identifier, statement in matrix:
        rows = by_matrix.get(identifier, [])
        dispositions = ",".join(sorted({row["disposition"] for row in rows})) or "open"
        lines.append(
            f"| `{identifier}` | {short(statement)} | {len(rows)} | {dispositions} |"
        )
    lines += ["", "## Open matrix rows", ""]
    if summary["open_ids"]:
        for identifier in summary["open_ids"]:
            statement = next(text for key, text in matrix if key == identifier)
            lines.append(f"- `{identifier}` — {short(statement)}")
    else:
        lines.append("None.")
    lines.append("")
    return "\n".join(lines)


def render_release_notes(
    ledger: dict, matrix: list[tuple[str, str]], version: str, commit: str
) -> str:
    summary = summarize(ledger, matrix)
    lines = [
        "# PentaPRO Engine release notes (draft)",
        "",
        "**Status: not a release.** This draft is generated from the parity ledger.",
        "Publication, tagging, merge and deployment require separate G-RELEASE",
        "authority. No 1.0 claim is made while matrix rows remain open.",
        "",
        f"- Version: `{version}`",
        f"- Commit: `{commit}`",
        f"- OpenSpec baseline: {ledger['upstream']['version']} "
        f"(`{ledger['upstream']['commit']}`)",
        "",
        "## Covered capabilities",
        "",
        "| Disposition | Rows |",
        "| --- | ---: |",
    ]
    for disposition, count in summary["dispositions"].items():
        lines.append(f"| `{disposition}` | {count} |")
    lines += ["", "## Known gaps", ""]
    if summary["open_ids"]:
        for identifier in summary["open_ids"]:
            lines.append(f"- `{identifier}`")
    else:
        lines.append("None.")
    lines += [
        "",
        "## Limits",
        "",
        "- Findings come from the ledger and run record; this draft does not",
        "  establish semantic correctness, legal compatibility or remote state.",
        "- Linux is the only locally exercised platform in this draft; macOS and",
        "  Windows claims require their native CI evidence.",
        "- No telemetry, network check or persistent Engine cache is present.",
        "",
    ]
    return "\n".join(lines)


def write_or_check(path: pathlib.Path, content: str, check: bool) -> bool:
    if check:
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            print(f"stale generated artifact: {path}", file=sys.stderr)
            return False
        return True
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    return True


def package_version() -> str:
    """Read the Engine version from the Cargo.toml [package] table."""
    import tomllib

    data = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    version = data.get("package", {}).get("version")
    if not isinstance(version, str) or not version:
        raise SystemExit("Cargo.toml has no package version")
    return version


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ledger", type=pathlib.Path, required=True)
    parser.add_argument("--matrix", type=pathlib.Path, required=True)
    parser.add_argument("--output-dir", type=pathlib.Path, required=True)
    parser.add_argument("--version", default=None)
    parser.add_argument("--commit", default=None)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    version = args.version or package_version()
    commit = args.commit or subprocess.run(
        ["git", "-C", str(ROOT), "rev-parse", "HEAD"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    ledger = load_ledger(args.ledger)
    matrix = matrix_rows(args.matrix.read_text(encoding="utf-8"))
    ok = write_or_check(
        args.output_dir / "capability-matrix.md",
        render_matrix(ledger, matrix, version, commit),
        args.check,
    )
    ok = (
        write_or_check(
            args.output_dir / "release-notes-draft.md",
            render_release_notes(ledger, matrix, version, commit),
            args.check,
        )
        and ok
    )
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
