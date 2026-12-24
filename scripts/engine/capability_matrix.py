#!/usr/bin/env python3
"""Generate the capability matrix and release-notes draft from the parity ledger.

Stdlib only, no network. The ledgers are the surface inventory; this script
only projects them into human-readable release evidence. Multiple ledgers are
merged (base + change overlay or a single merged ledger), and multiple matrix
families (I9, I13, I14, I15, I16, I17, I18, I19) are read with their own column
layout.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
MATRIX_ROW = re.compile(r"^\|\s*((?:I9|I13|I14|I15|I16|I17|I18|I19)-[A-Z]+-\d+)\s*\|")


def matrix_rows(text: str, family: str | None = None) -> list[tuple[str, str]]:
    """Read behavior rows from an oracle matrix.

    I9's table puts the statement in the second cell; I13's, I14's, I15's,
    I16's, I17's, I18's and I19's put the requirement in the second cell and
    the behavior in the third.
    Decision rows are not capabilities and are skipped.
    """
    rows = []
    for line in text.splitlines():
        match = MATRIX_ROW.match(line)
        if not match:
            continue
        identifier = match.group(1)
        if "-D-" in identifier or "-DEF-" in identifier:
            continue
        if family is not None and not identifier.startswith(f"{family}-"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 2:
            continue
        statement_cell = (
            2
            if identifier.startswith(
                ("I13-", "I14-", "I15-", "I16-", "I17-", "I18-", "I19-")
            )
            else 1
        )
        if statement_cell >= len(cells):
            continue
        statement = cells[statement_cell].replace("`", "").strip()
        rows.append((identifier, statement))
    return rows


def load_ledger(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def merge_ledgers(paths: list[pathlib.Path]) -> dict:
    """Merge ledger rows; the last ledger's upstream is the current claim."""
    ledgers = [load_ledger(path) for path in paths]
    if not ledgers:
        raise SystemExit("at least one --ledger is required")
    merged = {
        "schema_version": ledgers[-1].get("schema_version", 1),
        "upstream": ledgers[-1]["upstream"],
        "rows": [],
    }
    seen = set()
    for ledger in ledgers:
        for row in ledger["rows"]:
            if row["surface_key"] in seen:
                raise SystemExit(f"duplicate ledger surface_key: {row['surface_key']}")
            seen.add(row["surface_key"])
            merged["rows"].append(row)
    return merged


def summarize(ledger: dict, matrix: list[tuple[str, str]]) -> dict:
    referenced = {row["matrix"] for row in ledger["rows"]}
    matrix_ids = [identifier for identifier, _ in matrix]
    matrix_set = set(matrix_ids)
    open_ids = [identifier for identifier in matrix_ids if identifier not in referenced]
    missing_refs = sorted(referenced - matrix_set)
    dispositions: dict[str, int] = {}
    for row in ledger["rows"]:
        dispositions[row["disposition"]] = dispositions.get(row["disposition"], 0) + 1
    return {
        "rows": len(ledger["rows"]),
        "matrix_rows": len(matrix),
        "open_ids": open_ids,
        "missing_refs": missing_refs,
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
        f"- Unresolved ledger references: {len(summary['missing_refs'])}",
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
    lines += ["", "## Unresolved ledger references", ""]
    if summary["missing_refs"]:
        for identifier in summary["missing_refs"]:
            lines.append(f"- `{identifier}` is referenced by the ledger but absent from the matrices.")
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
        "authority for this version; open matrix rows and unresolved references remain",
        "reported below.",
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
    lines += ["", "## Unresolved ledger references", ""]
    if summary["missing_refs"]:
        for identifier in summary["missing_refs"]:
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
        "- No daemon or model call is present; network activity is limited to",
        "  declared admin/telemetry and user-initiated endpoints and",
        "  repository-preset Git operations.",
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
    parser.add_argument("--ledger", type=pathlib.Path, action="append", required=True)
    parser.add_argument("--matrix", type=pathlib.Path, action="append", required=True)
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
    ledger = merge_ledgers(args.ledger)
    matrix: list[tuple[str, str]] = []
    seen: set[str] = set()
    for path in args.matrix:
        for identifier, statement in matrix_rows(path.read_text(encoding="utf-8")):
            if identifier in seen:
                raise SystemExit(f"duplicate matrix row: {identifier}")
            seen.add(identifier)
            matrix.append((identifier, statement))
    summary = summarize(ledger, matrix)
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
    if summary["missing_refs"]:
        print(
            "ledger references matrices that were not supplied: "
            + ", ".join(summary["missing_refs"]),
            file=sys.stderr,
        )
        return 1
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
