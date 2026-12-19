#!/usr/bin/env python3
"""Package deterministic Linux Pro5 release assets and validate release tags.

Stdlib only. Consumes release_manifest.py metadata plus built binaries and
never performs a network call. Copied metadata stays verbatim; published
SHA256SUMS binds the actual published asset names.
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import io
import pathlib
import re
import sys
import tarfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
TAG_RE = re.compile(
    r"^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$"
)
ASSET_RE = re.compile(r"^[a-z0-9][a-z0-9.-]*\.tar\.gz$")
PREFIX_RE = re.compile(r"^[a-z0-9][a-z0-9.-]*$")
REQUIRED_METADATA = (
    "manifest.json",
    "sbom.cdx.json",
    "dependency-licenses.json",
    "THIRD-PARTY-NOTICES.md",
)
METADATA_NAMES = {
    "manifest.json": "{prefix}.manifest.json",
    "sbom.cdx.json": "{prefix}.sbom.cdx.json",
    "dependency-licenses.json": "{prefix}.dependency-licenses.json",
    "THIRD-PARTY-NOTICES.md": "{prefix}.THIRD-PARTY-NOTICES.md",
}
OPTIONAL_LICENSES = ("LICENSE", "OPENSPEC-LICENSE")


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def cargo_version(path: pathlib.Path | None = None) -> str:
    target = path or ROOT / "Cargo.toml"
    try:
        data = tomllib.loads(target.read_text(encoding="utf-8"))
        version = data["package"]["version"]
    except (OSError, tomllib.TOMLDecodeError, KeyError, TypeError) as exc:
        raise ValueError(f"cannot read package version from {target}: {exc}") from exc
    if not isinstance(version, str) or not version:
        raise ValueError(f"invalid package version in {target}")
    return version


def validate_tag(tag: str, version: str) -> tuple[str, str | None]:
    match = TAG_RE.fullmatch(tag)
    if not match:
        raise ValueError(f"invalid release tag: {tag!r}")
    core = f"{match.group(1)}.{match.group(2)}.{match.group(3)}"
    if core != version:
        raise ValueError(
            f"release tag core {core} does not match Cargo.toml version {version}"
        )
    return core, match.group(4)


def require_regular(path: pathlib.Path, label: str) -> None:
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"{label} must be a regular non-symlink file: {path}")


def deterministic_archive(path: pathlib.Path, binary: pathlib.Path, shim: pathlib.Path) -> None:
    with path.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w") as tar:
                for name, source in (("pro5", binary), ("openspec", shim)):
                    data = source.read_bytes()
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    info.mode = 0o755
                    info.mtime = 0
                    info.uid = 0
                    info.gid = 0
                    info.uname = ""
                    info.gname = ""
                    tar.addfile(info, io.BytesIO(data))


def package_release(
    metadata: pathlib.Path,
    binary: pathlib.Path,
    shim: pathlib.Path,
    output: pathlib.Path,
    asset: str = "pro5-linux-x64.tar.gz",
    prefix: str = "pro5-linux-x64",
) -> list[str]:
    metadata = pathlib.Path(metadata)
    binary = pathlib.Path(binary)
    shim = pathlib.Path(shim)
    output = pathlib.Path(output)
    if not ASSET_RE.fullmatch(asset):
        raise ValueError(f"unsafe or unsupported release asset name: {asset!r}")
    if not PREFIX_RE.fullmatch(prefix):
        raise ValueError(f"unsafe release metadata prefix: {prefix!r}")
    if metadata.is_symlink() or not metadata.is_dir():
        raise ValueError(f"metadata directory is missing or invalid: {metadata}")
    require_regular(binary, "pro5 binary")
    require_regular(shim, "openspec shim")
    for name in REQUIRED_METADATA:
        require_regular(metadata / name, f"metadata {name}")
    for name in OPTIONAL_LICENSES:
        candidate = metadata / name
        if candidate.exists() or candidate.is_symlink():
            require_regular(candidate, f"metadata {name}")
    if output.is_symlink():
        raise ValueError(f"output path must not be a symlink: {output}")
    output.mkdir(parents=True, exist_ok=True)

    archive_path = output / asset
    deterministic_archive(archive_path, binary, shim)
    published = [asset]
    for source_name, target_pattern in METADATA_NAMES.items():
        target_name = target_pattern.format(prefix=prefix)
        (output / target_name).write_bytes((metadata / source_name).read_bytes())
        published.append(target_name)
    for license_name in OPTIONAL_LICENSES:
        candidate = metadata / license_name
        if candidate.is_file():
            (output / license_name).write_bytes(candidate.read_bytes())
            published.append(license_name)
    published = sorted(dict.fromkeys(published))
    lines = [f"{sha256_file(output / name)}  {name}" for name in published]
    (output / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return published


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check-tag", metavar="TAG")
    parser.add_argument("--cargo-toml", type=pathlib.Path, default=ROOT / "Cargo.toml")
    parser.add_argument("--metadata", type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path)
    parser.add_argument("--shim", type=pathlib.Path)
    parser.add_argument("--output", type=pathlib.Path)
    parser.add_argument("--asset", default="pro5-linux-x64.tar.gz")
    parser.add_argument("--prefix", default="pro5-linux-x64")
    args = parser.parse_args(argv)
    if args.check_tag is not None:
        try:
            version = cargo_version(args.cargo_toml)
            _core, prerelease = validate_tag(args.check_tag, version)
        except ValueError as exc:
            print(f"error: {exc}", file=sys.stderr)
            return 1
        suffix = " (prerelease)" if prerelease else ""
        print(f"OK: {args.check_tag} matches Cargo.toml version {version}{suffix}")
        return 0
    missing = [
        flag
        for flag, value in (
            ("--metadata", args.metadata),
            ("--binary", args.binary),
            ("--shim", args.shim),
            ("--output", args.output),
        )
        if value is None
    ]
    if missing:
        parser.error("packaging requires " + ", ".join(missing))
    try:
        published = package_release(
            metadata=args.metadata,
            binary=args.binary,
            shim=args.shim,
            output=args.output,
            asset=args.asset,
            prefix=args.prefix,
        )
    except (OSError, ValueError, tarfile.TarError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    for name in published:
        print(name)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
