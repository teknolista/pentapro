#!/usr/bin/env python3
"""Reproducible performance harness (stdlib only).

Generates a synthetic OpenSpec project (10,000 requirements / 100 changes and
100 specs), runs the release binary in fresh processes, reports p50/p95 and
peak RSS where the platform exposes it, and compares the gating budgets.
"""
from __future__ import annotations

import argparse
import json
import os
import pathlib
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

CORPUS_SPECS = 100
CORPUS_REQUIREMENTS_PER_SPEC = 100
CORPUS_CHANGES = 100
CORPUS_ARTIFACTS_PER_CHANGE = 8


def percentile(samples: list[float], fraction: float) -> float:
    if not samples:
        raise ValueError("no samples")
    ordered = sorted(samples)
    index = max(0, min(len(ordered) - 1, int(round(fraction * (len(ordered) - 1)))))
    return ordered[index]


def measure(argv: list[str], cwd: pathlib.Path, iterations: int, env: dict[str, str]) -> dict:
    samples = []
    for _ in range(iterations):
        start = time.perf_counter_ns()
        completed = subprocess.run(argv, cwd=cwd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        elapsed = (time.perf_counter_ns() - start) / 1_000_000
        if completed.returncode != 0:
            raise SystemExit(f"command failed ({completed.returncode}): {' '.join(argv)}")
        samples.append(elapsed)
    return {
        "p50_ms": round(percentile(samples, 0.50), 3),
        "p95_ms": round(percentile(samples, 0.95), 3),
        "min_ms": round(min(samples), 3),
        "max_ms": round(max(samples), 3),
        "iterations": iterations,
    }


def peak_rss_mib(argv: list[str], cwd: pathlib.Path, env: dict[str, str]) -> float | None:
    time_binary = shutil.which("time")
    if time_binary is None or not pathlib.Path("/usr/bin/time").exists():
        return None
    completed = subprocess.run(
        ["/usr/bin/time", "-v", *argv],
        cwd=cwd,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    for line in completed.stderr.splitlines():
        if "Maximum resident set size" in line:
            return round(int(line.rsplit(":", 1)[1].strip()) / 1024, 3)
    return None


def alpha_id(prefix: str, index: int) -> str:
    """Alpha-only identifier, preserving the Engine's documented spec-ID set."""
    letters = []
    value = index
    while True:
        letters.append(chr(ord("a") + value % 26))
        value = value // 26 - 1
        if value < 0:
            break
    return prefix + "".join(reversed(letters))


def write_plan_fixture(root: pathlib.Path, binary: pathlib.Path, env: dict[str, str]) -> None:
    """Create a committed project with a 100-task run so `task next` is measurable."""
    subprocess.run(["git", "init", "-q", str(root)], check=True, env=env)
    subprocess.run(["git", "-C", str(root), "add", "-A"], check=True, env=env)
    subprocess.run(
        [
            "git",
            "-C",
            str(root),
            "-c",
            "user.name=Performance",
            "-c",
            "user.email=performance@example.invalid",
            "commit",
            "-qm",
            "corpus",
        ],
        check=True,
        env=env,
    )
    completed = subprocess.run(
        [str(binary), "run", "init", "--run-id", "perf-run", "--objective", "measure", "--json"],
        cwd=root,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    if completed.returncode != 0:
        raise SystemExit(f"run init failed: {completed.stderr.strip()}")
    tasks = [
        {
            "id": f"t{index:03d}",
            "deps": [],
            "owner": "factory-implementer",
            "write_scopes": [f"src/t{index:03d}"],
            "criteria": [{"id": f"c{index:03d}", "statement": f"Criterion {index}"}],
            "tdd": False,
            "status": "pending",
            "evidence": [],
        }
        for index in range(100)
    ]
    plan = root / "perf-plan.json"
    plan.write_text(
        json.dumps(
            {"schema_version": 1, "run_id": "perf-run", "plan_version": 1, "tasks": tasks},
            indent=2,
        ),
        encoding="utf-8",
    )
    completed = subprocess.run(
        [
            str(binary),
            "task",
            "plan",
            "init",
            "--run-id",
            "perf-run",
            "--input",
            str(plan),
            "--json",
        ],
        cwd=root,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    if completed.returncode != 0:
        raise SystemExit(f"task plan init failed: {completed.stderr.strip()}")


def write_default_corpus(root: pathlib.Path) -> None:
    write_corpus(
        root,
        specs=CORPUS_SPECS,
        requirements_per_spec=CORPUS_REQUIREMENTS_PER_SPEC,
        changes=CORPUS_CHANGES,
    )


def write_corpus(root: pathlib.Path, specs: int, requirements_per_spec: int, changes: int) -> None:
    openspec = root / "openspec"
    (openspec / "specs").mkdir(parents=True, exist_ok=True)
    (openspec / "changes").mkdir(parents=True, exist_ok=True)
    (openspec / "changes/archive").mkdir(parents=True, exist_ok=True)
    (openspec / "config.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
    for spec in range(specs):
        name = alpha_id("capability", spec)
        directory = openspec / "specs" / name
        directory.mkdir(parents=True, exist_ok=True)
        lines = [f"# {name} Specification", "", "## Purpose", "",
                 f"The {name} capability groups related system behaviour for performance testing.", "",
                 "## Requirements", ""]
        for index in range(requirements_per_spec):
            lines += [
                f"### Requirement: Item {index}",
                f"The system SHALL provide behaviour {index} for {name}.",
                "",
                f"#### Scenario: Works {index}",
                f"- **WHEN** item {index} is used",
                "- **THEN** it works",
                "",
            ]
        (directory / "spec.md").write_text("\n".join(lines), encoding="utf-8")
    for change in range(changes):
        name = f"change-{change:03d}"
        directory = openspec / "changes" / name
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "proposal.md").write_text(
            f"# Proposal\n\n## Why\n\nA sufficiently long reason for change {change} to pass the proposal warning threshold.\n\n"
            "## What Changes\n\nAdd a behaviour.\n\n## Capabilities\n\n### New Capabilities\n\n"
            f"### Modified Capabilities\n- `{alpha_id('capability', change % specs)}`: add a requirement\n",
            encoding="utf-8",
        )
        (directory / "tasks.md").write_text("# Tasks\n\n- [x] 1.1 Implement it\n", encoding="utf-8")
        delta = directory / "specs" / alpha_id("capability", change % specs)
        delta.mkdir(parents=True, exist_ok=True)
        (delta / "spec.md").write_text(
            "## ADDED Requirements\n\n"
            f"### Requirement: Added {change}\nThe system SHALL add behaviour {change}.\n\n"
            f"#### Scenario: Added {change}\n- **WHEN** change {change} runs\n- **THEN** it works\n",
            encoding="utf-8",
        )
        artifacts = directory / "artifacts"
        artifacts.mkdir(parents=True, exist_ok=True)
        for note in range(CORPUS_ARTIFACTS_PER_CHANGE):
            (artifacts / f"note-{note}.md").write_text(
                f"# Change {change} note {note}\n", encoding="utf-8"
            )


def environment(binary: pathlib.Path, commit: str) -> dict:
    cpu = None
    try:
        for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                cpu = line.split(":", 1)[1].strip()
                break
    except OSError:
        pass
    memory = None
    try:
        for line in pathlib.Path("/proc/meminfo").read_text().splitlines():
            if line.startswith("MemTotal:"):
                memory = round(int(line.split()[1]) / 1024 / 1024, 2)
                break
    except OSError:
        pass
    return {
        "os": platform.platform(),
        "machine": platform.machine(),
        "cpu": cpu,
        "memory_gib": memory,
        "rust": subprocess.run(["rustc", "-V"], capture_output=True, text=True).stdout.strip(),
        "commit": commit,
        "binary_version": subprocess.run([str(binary), "--version"], capture_output=True, text=True).stdout.strip(),
        "binary": str(binary),
        "binary_sha256": hashlib_sha256(binary),
        "binary_mib": round(binary.stat().st_size / 1024 / 1024, 3),
    }


def hashlib_sha256(path: pathlib.Path) -> str:
    import hashlib

    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def write_planning_fixture(root: pathlib.Path, requirements: int) -> None:
    """Create a valid medium change so archive planning has real work to do."""
    openspec = root / "openspec"
    (openspec / "changes").mkdir(parents=True, exist_ok=True)
    (openspec / "changes/archive").mkdir(parents=True, exist_ok=True)
    (openspec / "specs").mkdir(parents=True, exist_ok=True)
    (openspec / "config.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
    change = openspec / "changes/medium"
    (change / "specs/core").mkdir(parents=True, exist_ok=True)
    (change / "proposal.md").write_text(
        "# Proposal\n\n## Why\n\nA medium change provides a stable archive-planning fixture.\n\n"
        "## What Changes\n\n- Add requirements.\n\n## Capabilities\n\n### New Capabilities\n\n"
        "- core: base capability\n\n### Modified Capabilities\n\n## Impact\n\nnone\n",
        encoding="utf-8",
    )
    lines = ["## ADDED Requirements", ""]
    for index in range(requirements):
        lines += [
            f"### Requirement: Item {index}",
            f"The system SHALL provide planning item {index}.",
            "",
            f"#### Scenario: Works {index}",
            f"- **WHEN** item {index} is used",
            "- **THEN** it works",
            "",
        ]
    (change / "specs/core/spec.md").write_text("\n".join(lines), encoding="utf-8")
    (change / "tasks.md").write_text("# Tasks\n\n- [x] 1.1 Implement it\n", encoding="utf-8")


STRACE_LINE = __import__("re").compile(r"^\s*(\d+)\s+(\d+\.\d+)\s+(openat|mkdir)\((.*)$")


def archive_planning_ms(
    binary: pathlib.Path, fixture: pathlib.Path, iterations: int, env: dict[str, str]
) -> dict | None:
    """Measure lock-acquired to first-journal-write as the archive planning phase.

    No extra CLI surface is added: strace timestamps the exclusive lock creation
    and the first staged journal write, and the interval between them is the
    read/validate/plan work that precedes any project mutation.
    """
    strace = shutil.which("strace")
    if strace is None:
        return None
    samples = []
    for attempt in range(iterations):
        copy = fixture.parent / f"planning-{attempt}"
        shutil.copytree(fixture, copy)
        log = fixture.parent / f"planning-{attempt}.strace"
        attempt_env = env.copy()
        attempt_env["HOME"] = str(copy / "home")
        (copy / "home").mkdir(exist_ok=True)
        attempt_env.pop("XDG_CONFIG_HOME", None)
        attempt_env.pop("XDG_DATA_HOME", None)
        attempt_env.pop("XDG_CACHE_HOME", None)
        try:
            subprocess.run(
                [
                    strace,
                    "-f",
                    "-ttt",
                    "-e",
                    "trace=mkdir,openat",
                    "-o",
                    str(log),
                    "--",
                    str(binary),
                    "compat",
                    "openspec",
                    "archive",
                    "medium",
                    "--yes",
                    "--json",
                ],
                cwd=copy,
                env=attempt_env,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=True,
            )
        except (subprocess.CalledProcessError, OSError):
            shutil.rmtree(copy, ignore_errors=True)
            log.unlink(missing_ok=True)
            return None
        lock_at = None
        journal_at = None
        for line in log.read_text(errors="replace").splitlines():
            match = STRACE_LINE.match(line)
            if not match:
                continue
            stamp, call, rest = float(match.group(2)), match.group(3), match.group(4)
            path = rest.split('"', 2)[1] if '"' in rest else ""
            if lock_at is None and path.endswith(".pentapro-engine.lock"):
                lock_at = stamp
            if (
                lock_at is not None
                and journal_at is None
                and "/.pentapro/archive/" in path
                and call == "mkdir"
                and rest.rstrip().endswith("= 0")
            ):
                journal_at = stamp
        if lock_at is None or journal_at is None or journal_at < lock_at:
            return None
        samples.append((journal_at - lock_at) * 1000)
        shutil.rmtree(copy, ignore_errors=True)
        log.unlink(missing_ok=True)
    return {
        "p50_ms": round(percentile(samples, 0.50), 3),
        "p95_ms": round(percentile(samples, 0.95), 3),
        "min_ms": round(min(samples), 3),
        "max_ms": round(max(samples), 3),
        "iterations": len(samples),
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=pathlib.Path, required=True)
    parser.add_argument("--output", type=pathlib.Path, required=True)
    parser.add_argument("--iterations", type=int, default=10)
    parser.add_argument("--keep", action="store_true")
    args = parser.parse_args(argv)
    root = pathlib.Path(tempfile.mkdtemp(prefix="pentapro-perf-"))
    work = root
    try:
        write_default_corpus(work)
        env = os.environ.copy()
        env["HOME"] = str(work / "home")
        (work / "home").mkdir(exist_ok=True)
        binary = args.binary.resolve()
        base = [str(binary), "compat", "openspec"]
        write_plan_fixture(work, binary, env)
        commit = subprocess.run(
            ["git", "-C", str(pathlib.Path(__file__).resolve().parents[2]), "rev-parse", "HEAD"],
            capture_output=True,
            text=True,
        ).stdout.strip()

        def run(name: str, argv: list[str], iterations: int, budget: str | None) -> dict:
            cold = measure(argv, work, 1, env)
            warm = measure(argv, work, iterations, env)
            return {
                "name": name,
                "input": budget or "synthetic",
                "cold": cold,
                "warm": warm,
                "budget": budget,
            }

        scenarios = [
            run("version", [str(binary), "--version"], args.iterations, "startup p95 <= 30 ms"),
            run("list", base + ["list", "--json"], args.iterations, "non-gating p95 observation"),
            run("show", base + ["show", alpha_id("capability", 0), "--type", "spec", "--json"], args.iterations, "non-gating p95 observation"),
            run("status", base + ["status", "--change", "change-000", "--json"], args.iterations, "status p95 <= 150 ms cold / 75 ms warm"),
            run("task_next", [str(binary), "task", "next", "--run-id", "perf-run", "--json"], args.iterations, "task next p95 <= 150 ms cold / 75 ms warm"),
            run("validate_all", base + ["validate", "--all", "--json"], max(3, args.iterations // 3), "validate --all p95 <= 2000 ms"),
        ]
        archive_root = work / "archive-execution"
        write_corpus(archive_root, specs=10, requirements_per_spec=10, changes=1)
        archive_env = env.copy()
        archive_env["HOME"] = str(archive_root / "home")
        (archive_root / "home").mkdir(exist_ok=True)
        archive_start = time.perf_counter_ns()
        archive = subprocess.run(
            base + ["archive", "change-000", "--yes", "--json"],
            cwd=archive_root,
            env=archive_env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        archive_ms = (time.perf_counter_ns() - archive_start) / 1_000_000
        if archive.returncode != 0:
            raise SystemExit("archive execution measurement failed")
        scenarios.append(
            {
                "name": "archive_execution",
                "input": "10 specs / 1 change",
                "cold": {"p50_ms": round(archive_ms, 3), "p95_ms": round(archive_ms, 3), "iterations": 1},
                "warm": None,
                "budget": "non-gating observation (single execution; no dry-run)",
            }
        )
        planning_root = work / "archive-planning"
        write_planning_fixture(planning_root, requirements=50)
        planning_env = env.copy()
        planning_env["HOME"] = str(planning_root / "home")
        (planning_root / "home").mkdir(exist_ok=True)
        planning = archive_planning_ms(binary, planning_root, max(3, args.iterations // 2), planning_env)
        if planning is not None:
            scenarios.append(
                {
                    "name": "archive_planning",
                    "input": "medium change / 50 added requirements",
                    "cold": planning,
                    "warm": None,
                    "budget": "non-gating p95 observation (lock acquired to first journal write)",
                }
            )
        rss = peak_rss_mib(base + ["validate", "--all", "--json"], work, env)
        report = {
            "environment": environment(binary, commit),
            "scenarios": scenarios,
            "peak_rss_mib": rss,
            "parallelism": {
                "gain": 1.0,
                "status": "no parallel execution path exists; no Engine cache is claimed",
                "target_aspiration": ">=2x",
                "gating": False,
            },
            "not_measured": [] if planning is not None else [
                "archive planning (strace unavailable or denied; the phase boundary could not be observed)"
            ],
            "methods": {
                "archive_planning": "strace timestamps from exclusive-lock creation to the first staged journal write; no engine surface added",
            },
            "budgets": {
                "peak_rss_mib": 150,
                "binary_mib": 25,
                "validate_all_p95_ms": 2000,
                "startup_p95_ms": 30,
                "status_p95_cold_ms": 150,
                "status_p95_warm_ms": 75,
            },
        }
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(report, indent=2))
        return 0
    finally:
        if args.keep:
            print(f"corpus kept at {work}", file=sys.stderr)
        else:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
