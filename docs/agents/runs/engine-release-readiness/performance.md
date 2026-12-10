# Performance — 1.0 readiness closure (2026-12-10)

## Reference environment

| Field | Value |
| --- | --- |
| OS | Linux 6.8.0-155-generic x86_64 (glibc 2.39) |
| CPU | Intel Core i5-3230M @ 2.60 GHz |
| Memory | 7.64 GiB |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Profile | release (`cargo build --release --locked`) |
| Binary | `target/release/pentapro`, 14.584 MiB |
| Harness | `scripts/engine/perf.py`, 100 specs / 10,000 requirements / 100 changes / 1,000 artifacts |

Raw results: [performance.json](performance.json).

## Results

| Scenario | Input | p50 / p95 | Budget | Disposition |
| --- | --- | --- | --- | --- |
| `--version` | fresh process | 2.17 / 2.17 ms (cold) | p95 ≤ 30 ms | PASS |
| `list --json` | full corpus | 5.26 / 5.26 ms (cold) | non-gating | — |
| `show --type spec --json` | one spec | 5.11 / 5.11 ms (cold) | non-gating | — |
| `status --change --json` | one change | 2.84 / 2.84 ms (cold) | p95 ≤ 150 cold / 75 warm | PASS |
| `task next --json` | 100-task plan | 37.22 / 37.22 ms (cold) | p95 ≤ 150 cold / 75 warm | PASS |
| `validate --all --json` | 10,000 requirements | 258.37 / 258.37 ms (cold) | p95 ≤ 2 s | PASS |
| `archive execution` | 10 specs / 1 change | 38.85 ms (single execution) | non-gating | — |
| **`archive planning`** | **medium change / 50 added requirements** | **2.62 / 3.06 ms** (5 fresh projects) | non-gating p95 observation | **measured** |
| Peak RSS | 10,000-requirement corpus | 7.00 MiB | ≤ 150 MiB | PASS |
| Release binary | Linux x86_64 | 14.584 MiB | ≤ 25 MiB | PASS |

## Archive-planning method

No dry-run surface is added. The harness runs the existing archive transaction under
`strace -f -ttt -e trace=mkdir,openat` and measures the interval between creating the
exclusive `.pentapro-engine.lock` and creating the first
`.pentapro/archive/<txn>/` directory. That interval is exactly the read, validation
and delta-planning work that precedes any project mutation. Five independent copies
of the medium change are measured; the median is 2.62 ms and the p95 is 3.06 ms.

Limits: `strace` adds syscall overhead, so the number is slightly conservative; if
`strace` is missing the harness records planning as `not_measured` instead of
inventing a value. The measurement is Linux/POSIX only, matching the reference
environment.

## Notes

- `task next` remains the closest scenario to its budget (37 ms cold against 75 ms warm).
- No parallelism gain is claimed; the Engine has no parallel execution path.
- Timing applies to this reference environment only; CI timing is a smoke guardrail.
