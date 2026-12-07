# I6 correction — fix-i6-08

- Run: `engine-task-state`, invocation `fix-i6-08`.
- Input snapshot: `26421213ce769294e01766916373ffea51ae1e3e50d0926111f5163adc35daae`
- Resulting snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No contract, dependency, run-record or Git-index changes. No commit/push.

## Findings

| Item | Status | Implementation | Regression tests |
| --- | --- | --- | --- |
| B4-R1 `run save` missing run | Fixed | `src/run_state.rs:880-889` classifies an absent run directory before creating `.run.lock`; returns `run_not_found` (exit 1) with no run directory or lock. | `save_missing_run_returns_run_not_found_without_side_effects` |
| B4-R2 `tdd record` missing run | Fixed | `src/tdd.rs:258-262` validates run identity before reading `plan.json`; missing run returns `run_not_found` with no write/append. | `missing_run_reports_run_not_found_before_reading_plan` |
| Read-only plan/events safety | Fixed | `run status`/`run reconcile` use `crate::plan::read_plan` for `plan.json` and an lstat-based safe read for `events.jsonl`; symlinked, dangling-symlinked, hard-linked or non-regular files return `unsafe_path` (exit 1, no report). Regular events still count `open_invocations`. | `status_and_reconcile_refuse_unsafe_plan_files`, `status_and_reconcile_refuse_unsafe_event_files` |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all` | rc 0 |
| `cargo fmt --all --check` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-08/target cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-08/target cargo test --offline` | rc 0; 542 passed, 0 failed, 17 binaries |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-08/target cargo test --locked --offline` | rc 0; 542 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 546 Markdown files, 1674 links/anchors, 26 version checks, 0 issues, 20 eval cases, one pre-existing Python skip |
| `run_state.py snapshot` | `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`, HEAD `77958ec2` |

Manual probes in `/tmp/opencode/fix-i6-08/probe` confirmed `run save` and `tdd record` return `run_not_found` with no `docs/agents/runs` created, and status/reconcile return `unsafe_path` for symlinked plan, dangling plan and symlinked events.

## Remaining limits

- Broader human-output rewrite (`I6-BOUND-05`).
- `receipt verify --repo` semantics.
- Windows portability.
- Temp-name robustness (deterministic receipt temp name, leftover temp on write/sync failure).
- Deep-JSON recursion.
- `test/differential.py` unrun without a pinned OpenSpec oracle.

## PDSA / lesson candidate

Plan: fix the three listed findings against current source, reuse owning safe readers, add focused regressions. Do: edited four files, added four tests, ran fmt/clippy/tests/verify/snapshot and black-box probes. Study: all checks passed; manual probes match the new normative codes; no contract, dependency or unrelated-file change; no test weakened. Act: no further source change needed; remaining known limits listed above.

Lesson candidate: read-only reporting commands should call the authoritative owning file reader rather than raw `fs::read`; for lock-based writers, classify absent state before creating the lock so missing-run errors are not masked by `io_error`. Evidence: B4-R1 `io_error` before fix vs `run_not_found` after ordering check; B4-R2 `plan_missing` vs `run_not_found`; status/reconcile reading through links vs `unsafe_path`. Confidence: high; limits: Linux-only, single snapshot, no adversarial race testing.
