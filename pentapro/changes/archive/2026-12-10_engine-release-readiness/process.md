Post-acceptance note (2026-12-10): RR-T6..RR-T9 were completed; the original checkboxes were left stale. `ERRATA.md` records the correction and this file preserves the original task state.

# PROCESS — tasks and decisions

## Decisions

| ID | Decision |
| --- | --- |
| RR-D-01 | Measure archive planning by observing the existing transaction boundary (lock to first journal write) instead of adding a dry-run surface. |
| RR-D-02 | Review advisories with a pinned RustSec checkout and a local stdlib matcher; no `cargo-audit` dependency and no network at review time. |
| RR-D-03 | Run install/upgrade/remove/rollback on each certified runner in CI. |
| RR-D-04 | `1.0.0` is a candidate version; tag, release and deployment remain separate authority. |

## Tasks

- [x] RR-T1 — record the closure contract in this change.
- [x] RR-T2 — measure archive planning in `scripts/engine/perf.py` and refresh the performance record.
- [x] RR-T3 — add `scripts/engine/advisory_review.py`, run it against the pinned database and fix affected dependencies.
- [x] RR-T4 — add per-target install/upgrade/remove/rollback smoke to the engine workflow.
- [x] RR-T5 — update parity ledger rows, capability matrix and performance documentation.
- [ ] RR-T6 — run `fmt`, `clippy`, the full suite, parity (strict) and `scripts/verify.sh`.
- [ ] RR-T7 — dispatch independent verifier and reviewer on the fixed snapshot.
- [ ] RR-T8 — close the version gate to `1.0.0` after RR-T6/RR-T7 pass.
- [ ] RR-T9 — request result acceptance, consolidate, archive and publish.

## Verification per task

| Task | Check |
| --- | --- |
| RR-T2 | `perf.py` output contains `archive_planning` with `iterations >= 3` and p50/p95 |
| RR-T3 | `advisory_review.py` exits 0 and the record names the database revision |
| RR-T4 | all three CI jobs run the install smoke successfully |
| RR-T5 | `capability_matrix.py --check` and strict parity pass |
| RR-T6 | all local gates |
| RR-T7 | two independent reports, no blocking finding |
| RR-T8 | `--version` prints `1.0.0`; facade prints `2.2.0` |

## Stop conditions

Stop and report if an advisory finding cannot be remediated without a contract change, if a certified runner cannot execute the install smoke, or if an independent reviewer raises a blocking finding.
