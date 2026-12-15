#!/usr/bin/env python3
"""Merge the I14 parity overlay into the consolidated 2.3.0 base ledger.

This is the deterministic acceptance transition. It never deletes the overlay;
the orchestrator removes it explicitly after the merge is reviewed. The 2.2.0 and 2.3.0 registry snapshots are not touched.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import sys

OLD_VERSION = "2.3.0"
NEW_VERSION = "2.4.1"


def load(path: pathlib.Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def merge(base: dict, overlay: dict, old_version: str = OLD_VERSION, new_version: str = NEW_VERSION) -> dict:
    if base.get("upstream", {}).get("version") != old_version:
        raise SystemExit(
            f"base upstream must be {old_version}, got {base.get('upstream', {}).get('version')}"
        )
    if overlay.get("upstream", {}).get("version") != new_version:
        raise SystemExit(
            f"overlay upstream must be {new_version}, got {overlay.get('upstream', {}).get('version')}"
        )
    base_keys = {row["surface_key"] for row in base["rows"]}
    overlay_keys = {row["surface_key"] for row in overlay["rows"]}
    duplicates = sorted(base_keys & overlay_keys)
    if duplicates:
        raise SystemExit(f"overlay duplicates base surface_key(s): {duplicates}")
    if len(overlay_keys) != len(overlay["rows"]):
        raise SystemExit("overlay has duplicate surface_key rows")
    merged = {
        "schema_version": base.get("schema_version", 1),
        "upstream": overlay["upstream"],
        "rows": [*base["rows"], *overlay["rows"]],
    }
    return merged


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", type=pathlib.Path, required=True)
    parser.add_argument("--overlay", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--old-version", default=OLD_VERSION)
    parser.add_argument("--new-version", default=NEW_VERSION)
    parser.add_argument(
        "--check",
        action="store_true",
        help="verify the output file already equals the merged result",
    )
    args = parser.parse_args(argv)
    merged = merge(load(args.base), load(args.overlay), args.old_version, args.new_version)
    rendered = json.dumps(merged, indent=2) + "\n"
    if args.check:
        if not args.output.is_file() or args.output.read_text(encoding="utf-8") != rendered:
            print(f"stale merged ledger: {args.output}", file=sys.stderr)
            return 1
        print(f"merged ledger matches {args.output}")
        return 0
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(rendered, encoding="utf-8")
    print(
        f"merged {len(merged['rows'])} rows into {args.output} "
        f"({merged['upstream']['version']} / {merged['upstream']['commit']})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
