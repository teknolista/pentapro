# S12 performance measurements (2026-12-09)

## Reference environment (recorded before measurement)

| Field | Value |
| --- | --- |
| OS | Linux 6.8.0-155-generic x86_64 (glibc 2.39) |
| CPU | Intel Core i5-3230M @ 2.60 GHz |
| Memory | 7.64 GiB |
| Rust | rustc 1.100.1 (20ddd0171 2026-11-25) |
| Profile | release (`cargo build --release --locked`) |
| Commit | `43f833fc8a73b323d7d1ecff79870ee0e5dd7224` |
| Binary | `target/release/pentapro`, SHA-256 `20e62cc3…`, **14.555 MiB** |

Raw machine-readable results: [performance.json](performance.json). Harness:
`scripts/engine/perf.py` (stdlib-only; synthetic project with 100 specs /
10,000 requirements / 100 changes / 1,000 artifacts). Spec IDs use the documented alpha-only
set so the corpus does not widen I1–I8 identifier behavior. Each sample is a fresh process; cold is the
first run, warm repeats with the OS file cache (the Engine owns no cache).

## Results

| Scenario | Input | p50 / p95 | Budget | Disposition |
| --- | --- | --- | --- | --- |
| `--version` | fresh process | 3.58 / 4.78 ms | p95 ≤ 30 ms | PASS |
| `list --json` | 100 specs / 100 changes / 1,000 artifacts | 7.01 / 10.28 ms | non-gating observation | — |
| `show --type spec --json` | one spec | 7.39 / 10.44 ms | non-gating observation | — |
| `status --change --json` | one change | 5.08 / 7.40 ms | p95 ≤ 150 cold / 75 warm | PASS |
| `task next --json` | 100-task plan / 1,000 artifacts | 66.75 / 74.37 ms | p95 ≤ 150 cold / 75 warm | PASS (0.63 ms warm margin) |
| `validate --all --json` | 10,000 requirements / 100 changes | 417.51 / 499.58 ms | p95 ≤ 2000 ms | PASS |
| `archive --yes --json` | 10 specs / 1 change | 37.82 ms (single execution) | non-gating observation | — |
| Peak RSS | 10k-requirement corpus | **7.25 MiB** | ≤ 150 MiB | PASS |
| Release binary | Linux x86_64 | **14.555 MiB** | ≤ 25 MiB | PASS |

Bounded parallelism: the Engine has no parallel execution path, so the measured
gain is **1.0×** against an aspiration of ≥2×; it is reported, not a 1.0 gate.
No Engine cache exists; "warm" means the OS file cache only. No universal
speed claim is made.

## Limits

- `archive planning` has no separate dry-run mode; only full archive execution
  on a small disposable fixture was measured, and planning remains not measured.
- The `task next` fixture is a generated 100-task DAG-free plan, not a real run.
- Timing applies to the recorded Linux reference environment only; CI timing is
  a smoke guardrail, not this certification measurement.
