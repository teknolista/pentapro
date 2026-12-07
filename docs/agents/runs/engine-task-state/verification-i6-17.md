# I6 verification — verify-i6-17 (review history)

- Run: `engine-task-state`, invocation `verify-i6-17`.
- Tested snapshot: `2914b1871675ff0180bbea2dc295e62528ea655c8d298edf711f01b92424b484`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES** — no blocking findings.
- Rebuilt binary SHA-256 `1afcb9e3…f78b`, identical to prior snapshots.
- Read-only: no repository source/index writes. Effects under `/tmp/opencode/verify-i6-17`.

## Wording results

| Criterion | Result |
| --- | --- |
| No "final spec reconciliation passed" in edited surfaces | PASS — absent from change/process/proof; remains only in historical reports/traceability quote |
| No "reviews 14–21" under-scope | PASS — change.md says 14–22 |
| No stale "run spec review 11" | PASS — process.md says successive reviews 12–22 |
| Reviews 14–22 narration accurate | PASS — run.json tasks cover 14/15/16/19/20/21/22; 17–18 are invocation events; spec-i6-21 PASS on 962aa1a4, spec-i6-22 PASS on fb6aecba; acceptance pending |
| G-ACCEPT/G-CLOSE pending; no false pass | PASS — process/proof pending; G-ACCEPT cites latest 2026-12-07 rejection; accept-i6 failed, i6-accept-close blocked |
| Links/formatting | PASS — 31/31 edited-doc links/anchors; verify.sh 1674 links/anchors, 0 issues; no CRLF/trailing whitespace/final-newline issues |

## Code/test and Engine unchanged

- Full source aggregate (src/test files + Cargo.toml/lock): `638b9240…d56a`, identical to differential-i6-04..09/verification-i6-16.
- `.rs` aggregate: `f719bc4b…e24ed6`, identical to prior reviews/verifications.
- Rebuilt Engine `1afcb9e3…f78b`, 72,126,800 bytes — identical to differential-i6-09 and prior snapshots.
- Source/test mtimes unchanged (newest `src/plan.rs` 08:57, `test/plan.rs` 08:56). Only three intended contract docs changed outside run artifacts.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | rc 0 |
| `cargo build --locked --offline` | rc 0; binary `1afcb9e3…f78b` |
| `cargo test --locked --offline` | rc 0; 550 passed, 0 failed |
| `cargo test --offline` | rc 0; 550 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 594 MD / 1674 links / 26 versions / 0 issues; 52 inventory; 20 eval; Python 182 (1 pre-existing skip), 14, 26, 15; Node 27/27, 4/4 |
| `run_state.py check` | rc 0; v82; snapshot `2914b187`, HEAD `77958ec2` |
| `run_state.py snapshot` | `2914b187`/`77958ec2` |

## Differential

Reused `differential-i6-09` (not duplicated): PASS, exit 0, 322 PASS/0 FAIL/0 SKIP, 24 NORMALIZE, oracle `f1cd852f` clean, Engine `1afcb9e3` identical.

## Non-blocking notes

1. `change.md:12` "run.json tasks/gates cover 14–16 and 19–22": task entries cover those IDs, but the gates array has no per-review rows for 14–16/19–21; only `spec-review-12` carries review-22 evidence. "Task entries cover…" would be exact. No false pass.
2. `traceability-i6-05.md:16` "No gate is claimed passed" is broad globally: G-DECISIONS remains legitimately passed pre-existing. "No gate is newly claimed passed by this edit" would be narrower.
3. Flow step 12 starts at review 12 and omits review 11's FAIL from the compressed flow; review 11 remains linked in change.md and recorded in run.json (consistency note).
4. Inherited limits: differential Node v26.14.0 vs CI Node 24; Linux-only; binary equality assumes same toolchain/profile/flags; differential reused; one pre-existing Python skip.
5. Record advanced v80→v82 during verification due to concurrent acceptance; snapshot/code unchanged.

## Tested snapshot and no-change confirmation

Tested snapshot `2914b187`, HEAD `77958ec2`; `git status --porcelain` 28 entries before/after; index 0 staged. No repository/index/run-record/event writes by this role; logs/target under `/tmp/opencode/verify-i6-17`.

## PDSA / lesson candidate

Plan: verify a docs-only review-history wording edit against run.json/events, keep gate state honest, prove code/test/binary identity, rerun required gates without duplicating the differential. Do: wording/ID scans, gate comparison, link/whitespace checks, snapshots, fmt/clippy/build/tests/verify.sh, aggregates, binary hash; reviewed differential-i6-09. Study: all blocking criteria pass; code/tests/binary byte-stable; only minor wording-precision notes remain. Act: PASS WITH NON-BLOCKING NOTES; no edits.

Lesson candidate: when describing ledger coverage, verify each review ID separately against tasks, gates, and events; a combined "tasks/gates cover …" phrase can read as per-store coverage when only tasks carry most IDs and the gates array carries just the latest review. Evidence: run.json tasks list 14–16/19–22, but only review 22 has a gate row; independently flagged by review-i6-11. Correction: "Task entries cover…"; prevention: scan all three stores independently. Confidence: high for this record convention; limits: single run, docs-only, no behavior impact.
