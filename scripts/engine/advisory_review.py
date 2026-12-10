#!/usr/bin/env python3
"""Offline dependency advisory review against a local RustSec advisory DB.

Reads a Cargo.lock and an advisory database checkout, matches each advisory's
`patched`/`unaffected` ranges against the locked version, and reports the
advisories that still apply. Stdlib only; no network, no subprocess.

Advisory front matter is a TOML block embedded in each `RUSTSEC-*.md` file.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

BLOCK = re.compile(r"^```toml\n(.*?)^```", re.S | re.M)
ORDER = {"major": 0, "minor": 1, "patch": 2}


def parse_version(text: str) -> tuple[tuple[int, int, int], tuple]:
    text = text.strip()
    core, _, build = text.partition("+")
    core, _, pre = core.partition("-")
    parts = core.split(".")
    if len(parts) > 3 or not all(part.isdigit() for part in parts if part):
        raise ValueError(f"unsupported version: {text}")
    numbers = tuple(int(part) for part in parts) + (0,) * (3 - len(parts))
    prerelease = tuple(pre.split(".")) if pre else ()
    return numbers, prerelease


def compare(left: tuple, right: tuple) -> int:
    lnum, lpre = left
    rnum, rpre = right
    if lnum != rnum:
        return -1 if lnum < rnum else 1
    if lpre == rpre:
        return 0
    if not lpre:
        return 1
    if not rpre:
        return -1
    for a, b in zip(lpre, rpre):
        if a == b:
            continue
        a_num, b_num = a.isdigit(), b.isdigit()
        if a_num and b_num:
            return -1 if int(a) < int(b) else 1
        if a_num != b_num:
            return -1 if a_num else 1
        return -1 if a < b else 1
    return -1 if len(lpre) < len(rpre) else 1


def bounds(text: str):
    """Return (lower, lower_inclusive, upper, upper_inclusive) for one requirement."""
    text = text.strip()
    match = re.match(r"^(\^|~|>=|<=|>|<|=)?\s*(\d+(?:\.\d+){0,2}(?:-[0-9A-Za-z.\-]+)?)$", text)
    if not match:
        raise ValueError(f"unsupported requirement: {text}")
    operator, value = match.group(1) or "", match.group(2)
    numbers, pre = parse_version(value)
    low = (numbers, pre)
    if operator == ">=":
        return low, True, None, False
    if operator == ">":
        return low, False, None, False
    if operator == "<":
        return None, False, low, False
    if operator == "<=":
        return None, False, low, True
    if operator == "=":
        return low, True, low, True
    if operator in {"^", ""}:
        components = value.count(".") + 1
        index = next((i for i in range(components) if numbers[i]), components - 1)
        high = bump(numbers, ("major", "minor", "patch")[index])
        return low, True, high, False
    if operator == "~":
        high = bump(numbers, "major" if value.count(".") == 0 else "minor")
        return low, True, high, False
    raise ValueError(f"unsupported requirement: {text}")


def bump(numbers: tuple, field: str) -> tuple:
    """Next version at `field`, used as an exclusive upper bound."""
    major, minor, patch = numbers
    if field == "major":
        return ((major + 1, 0, 0), ())
    if field == "minor":
        return ((major, minor + 1, 0), ())
    return ((major, minor, patch + 1), ())


def satisfies(version: tuple, requirement: str) -> bool:
    parts = [part for part in requirement.split(",") if part.strip()]
    if not parts:
        raise ValueError(f"empty requirement: {requirement!r}")
    return all(satisfies_one(version, part) for part in parts)


def satisfies_one(version: tuple, requirement: str) -> bool:
    low, low_inclusive, high, high_inclusive = bounds(requirement)
    if low is not None:
        relation = compare(version, low)
        if relation < 0 or (relation == 0 and not low_inclusive):
            return False
    if high is not None:
        relation = compare(version, high)
        if relation > 0 or (relation == 0 and not high_inclusive):
            return False
    return True


def range_hit(version: tuple, ranges: list[str]) -> bool:
    return any(satisfies(version, item) for item in ranges)


def read_advisory(path: Path) -> dict | None:
    match = BLOCK.search(path.read_text(errors="replace"))
    if not match:
        return None
    try:
        data = tomllib.loads(match.group(1))
    except tomllib.TOMLDecodeError:
        return None
    advisory = data.get("advisory") or {}
    if not advisory.get("package") or not advisory.get("id"):
        return None
    return {
        "id": advisory["id"],
        "package": advisory["package"],
        "withdrawn": advisory.get("withdrawn"),
        "informational": advisory.get("informational"),
        "versions": data.get("versions") or {},
        "path": str(path),
    }


def review(lock: Path, db: Path, database_commit: str | None = None) -> dict:
    locked = tomllib.loads(lock.read_text())["package"]
    packages = {}
    for entry in locked:
        packages.setdefault(entry["name"], set()).add(entry["version"])
    findings, informational, relevant, withdrawn, malformed = [], [], 0, 0, []
    total = 0
    for path in sorted(db.glob("crates/*/RUSTSEC-*.md")):
        total += 1
        advisory = read_advisory(path)
        if advisory is None:
            malformed.append(str(path))
            continue
        if advisory["package"] not in packages:
            continue
        if advisory["withdrawn"]:
            withdrawn += 1
            continue
        relevant += 1
        versions = advisory["versions"]
        patched = list(versions.get("patched") or [])
        unaffected = list(versions.get("unaffected") or [])
        if advisory["informational"]:
            informational.append({"advisory": advisory["id"], "package": advisory["package"],
                                  "kind": advisory["informational"]})
            continue
        for text in sorted(packages[advisory["package"]]):
            version = parse_version(text)
            if range_hit(version, patched) or range_hit(version, unaffected):
                continue
            findings.append(
                {
                    "advisory": advisory["id"],
                    "package": advisory["package"],
                    "version": text,
                    "patched": patched,
                    "unaffected": unaffected,
                    "path": advisory["path"],
                }
            )
    if not db.is_dir():
        raise ValueError(f"advisory database is not a directory: {db}")
    if total == 0:
        raise ValueError(f"advisory database contains no RUSTSEC advisories: {db}")
    if malformed:
        raise ValueError(
            "unparseable advisory files (fail closed): " + ", ".join(malformed[:5])
        )
    return {
        "schema_version": 1,
        "lock": str(lock),
        "database": str(db),
        "database_commit": database_commit,
        "locked_packages": len(packages),
        "advisories_in_database": total,
        "advisories_matching_locked_packages": relevant,
        "advisories_withdrawn_matching": withdrawn,
        "informational": informational,
        "findings": findings,
        "status": "fail" if findings else "pass",
    }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lock", type=Path, required=True)
    parser.add_argument("--db", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--db-commit", default=None, help="Revision of the advisory database checkout")
    args = parser.parse_args(argv)
    # Remove a previous result before reviewing so a failed run cannot leave a stale pass.
    if args.output and args.output.is_file():
        args.output.unlink()
    try:
        result = review(args.lock.resolve(), args.db.resolve(), args.db_commit)
    except ValueError as error:
        print(f"advisory review failed closed: {error}", file=sys.stderr)
        return 2
    text = json.dumps(result, indent=2)
    if args.output:
        args.output.write_text(text + "\n")
    print(text)
    return 1 if result["findings"] else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
