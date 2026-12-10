# Independent verification — 1.0 readiness closure

Post-acceptance note (2026-12-10): this verification covers `b91ba57`. The corrected final snapshot is owned by `engine-i10-reconciliation/verification.md` in the reconciliation run (pending).


## Round 1 — `verify-rr-01` on `b8f2ebf` (2026-12-10)

Verdict: **FAIL for acceptance** (2 blocking gaps), pass for the source-level claims.

- Blocking: RR-4 had no reviewer report; no CI evidence existed for the snapshot.
- Passed: archive planning measured, advisory review plus real `serde_json` remediation, version `1.0.0` with facade `2.2.0`, strict parity, no regression.
- Non-blocking: performance evidence bound to the pre-change binary, advisory JSON lacked the database revision, `strace` denial aborted the harness, the matrix test self-certified its commit, CI did not enforce strict parity, README overclaimed, and task/gate bookkeeping was stale.

## Round 2 — `verify-rr-02` on `b91ba57` (2026-12-10)

Verdict: **no blocking finding remains.**

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets -- -D warnings` | pass |
| `cargo test` | 645 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0 |
| `cargo test --test parity` | 289 ledger rows, 92/92 registry surfaces, 241 matrix rows, 1 unreferenced (`I9-REL-01`, by design) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --test parity` | fails only on `I9-REL-01` |
| Advisory review re-run | byte-identical to the record, `database_commit` present, fail-closed verified for missing/empty/malformed databases |
| Performance record | commit `f79a77b` (ancestor with identical source), `binary_version: pentapro 1.0.0`, planning p50 2.876 / p95 3.196 ms |
| CI run 48537479261 | green on Linux x86_64, macOS arm64 and Windows x86_64 with the install/upgrade/remove/rollback smoke |

Remaining non-blocking observations at that snapshot: the `performance.md` summary did not match `performance.json` for six values, `proof.md` still said "Pending CI", the run record lagged the event log, the generated artifacts cited `f79a77b`, and the strict gate was temporarily removed from CI until `I9-REL-01` closes.

## Scope and limits

The verifier exercised Linux/POSIX only; macOS and Windows behaviour is claimed through the CI run, not a local rerun. The differential harness against the pinned OpenSpec checkout was not re-executed. Verification does not prove semantic correctness.
