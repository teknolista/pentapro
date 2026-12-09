#!/usr/bin/env python3
"""Deterministic release manifest, licence inventory and CycloneDX SBOM.

Stdlib only. Reads Cargo metadata/lockfile and a built binary; never performs a
network call. Unknown/missing dependency licences fail the run.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def run(argv: list[str], cwd: pathlib.Path = ROOT) -> str:
    completed = subprocess.run(argv, cwd=cwd, text=True, capture_output=True, check=False)
    if completed.returncode != 0:
        raise SystemExit(completed.stderr.strip() or f"command failed: {' '.join(argv)}")
    return completed.stdout.strip()


def sha256_file(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def uuid_from_text(text: str) -> str:
    hexdigest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    return f"{hexdigest[:8]}-{hexdigest[8:12]}-{hexdigest[12:16]}-{hexdigest[16:20]}-{hexdigest[20:32]}"


def cargo_metadata() -> dict:
    return json.loads(run(["cargo", "metadata", "--locked", "--format-version", "1"]))


def toolchain() -> str:
    return run(["rustc", "-Vv"]).splitlines()[0]


def commit() -> str:
    return run(["git", "rev-parse", "HEAD"])


def packages(metadata: dict) -> list[dict]:
    rows = []
    for package in metadata["packages"]:
        rows.append(
            {
                "name": package["name"],
                "version": package["version"],
                "license": package.get("license"),
                "license_file": package.get("license_file"),
                "source": package.get("source"),
            }
        )
    rows.sort(key=lambda row: (row["name"], row["version"]))
    return rows


def license_inventory(rows: list[dict]) -> list[dict]:
    inventory = []
    for row in rows:
        license_value = row["license"]
        if not license_value and row.get("license_file"):
            license_value = f"file:{row['license_file']}"
        inventory.append(
            {
                "name": row["name"],
                "version": row["version"],
                "license": license_value,
            }
        )
    return inventory


def unknown_licenses(rows: list[dict]) -> list[str]:
    return [f"{row['name']} {row['version']}" for row in rows if not row["license"] and not row.get("license_file")]


def component(row: dict) -> dict:
    value = {
        "type": "library",
        "name": row["name"],
        "version": row["version"],
    }
    license_value = row["license"]
    if license_value:
        value["licenses"] = [{"license": {"id": license_value}}]
    elif row.get("license_file"):
        value["licenses"] = [{"license": {"name": row["license_file"]}}]
    return value


def cyclonedx(version: str, commit_sha: str, rows: list[dict], binary_sha: str) -> dict:
    components = [component(row) for row in rows]
    components.sort(key=lambda item: (item["name"], item["version"]))
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid_from_text(f'{version}:{commit_sha}')}",
        "version": 1,
        "metadata": {
            "component": {
                "type": "application",
                "name": "pentapro-engine",
                "version": version,
                "licenses": [{"license": {"id": "MIT"}}],
                "hashes": [{"alg": "SHA-256", "content": binary_sha}],
            }
        },
        "components": components,
    }


def third_party_notices(rows: list[dict]) -> str:
    lines = [
        "# Third-party notices",
        "",
        "pentapro-engine is MIT-licensed. Its distributed artifacts include the",
        "following third-party Rust crates, generated from `cargo metadata --locked`.",
        "This inventory is not a legal compatibility ruling; the full license text",
        "for each crate ships with its Cargo package source.",
        "",
        "| Crate | Version | License |",
        "| --- | --- | --- |",
    ]
    for row in rows:
        license_value = row["license"]
        if not license_value and row.get("license_file"):
            license_value = f"file:{row['license_file']}"
        lines.append(
            f"| {row['name']} | {row['version']} | {license_value or 'unrecorded'} |"
        )
    lines.append("")
    return "\n".join(lines)


def write_json(path: pathlib.Path, value: dict) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=False) + "\n", encoding="utf-8")


def build_artifacts(
    output: pathlib.Path,
    binary: pathlib.Path,
    version: str,
    commit_sha: str,
    target: str,
    profile: str,
    rows: list[dict],
) -> dict:
    output.mkdir(parents=True, exist_ok=True)
    if not binary.is_file():
        raise SystemExit(f"binary not found: {binary}")
    binary_destination = output / binary.name
    shutil.copy2(binary, binary_destination)
    binary_sha = sha256_file(binary_destination)
    inventory = license_inventory(rows)
    sbom = cyclonedx(version, commit_sha, rows, binary_sha)
    manifest = {
        "schema_version": 1,
        "engine": {"name": "pentapro-engine", "version": version},
        "source": {"commit": commit_sha, "repository": str(ROOT)},
        "build": {"target": target, "profile": profile, "toolchain": toolchain()},
        "artifacts": [
            {"name": binary_destination.name, "sha256": binary_sha},
        ],
        "dependency_licenses": inventory,
        "sbom": "sbom.cdx.json",
    }
    write_json(output / "manifest.json", manifest)
    write_json(output / "dependency-licenses.json", {"dependencies": inventory})
    write_json(output / "sbom.cdx.json", sbom)
    (output / "THIRD-PARTY-NOTICES.md").write_text(
        third_party_notices(rows), encoding="utf-8"
    )
    for name in ("LICENSE", "src/OPENSPEC-LICENSE"):
        source = ROOT / name
        if source.is_file():
            shutil.copy2(source, output / pathlib.Path(name).name)
    artifacts = sorted(
        path for path in output.iterdir() if path.is_file() and path.name != "SHA256SUMS"
    )
    lines = [f"{sha256_file(path)}  {path.name}" for path in artifacts]
    (output / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    manifest["artifacts"] = [
        {"name": name, "sha256": digest}
        for digest, name in (line.split("  ", 1) for line in lines)
    ]
    write_json(output / "manifest.json", manifest)
    # manifest changed after the first checksum pass; rewrite sums deterministically.
    artifacts = sorted(
        path for path in output.iterdir() if path.is_file() and path.name != "SHA256SUMS"
    )
    lines = [f"{sha256_file(path)}  {path.name}" for path in artifacts]
    (output / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return manifest


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path)
    parser.add_argument("--target")
    parser.add_argument("--profile", default="release")
    parser.add_argument("--version")
    parser.add_argument("--commit")
    args = parser.parse_args(argv)
    metadata = cargo_metadata()
    root_package = next(
        package for package in metadata["packages"] if package["name"] == "pentapro-engine"
    )
    version = args.version or root_package["version"]
    commit_sha = args.commit or commit()
    target = args.target or run(["rustc", "-vV"]).split("host: ", 1)[1].splitlines()[0]
    binary = args.binary or ROOT / "target" / "release" / "pentapro"
    rows = packages(metadata)
    missing = unknown_licenses(rows)
    if missing:
        print("unknown or missing dependency licences:", file=sys.stderr)
        for item in missing:
            print(f"  - {item}", file=sys.stderr)
        print("Record an explicit developer disposition before release.", file=sys.stderr)
        return 1
    manifest = build_artifacts(args.output, binary, version, commit_sha, target, args.profile, rows)
    print(json.dumps({"output": str(args.output), "artifacts": manifest["artifacts"]}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
