# PROOF — evidence and gates

| Gate | Scope | Meaning | State |
| --- | --- | --- | --- |
| REC-SPEC | Contract | Requirements REC-1..REC-11 are reviewable on the current contract bytes | **Passed** (PASS WITH NOTES) |
| REC-CLI | Correctness | Advisory CLI runs, pins the observed database, fails closed and has a `main()` regression test | **Passed** |
| REC-VERIFY | Acceptance | Independent verifier report names the base `HEAD` + `source` hash and reviewed paths | **Passed** (`verify-rec-06`) |
| REC-REVIEW | Acceptance | Independent reviewer report names the corrected snapshot | **Passed** (`review-rec-04`) |
| REC-DOCS | Collection | Current-tense docs agree on 27/3.6.1; historical snapshots excluded | **Passed** |
| REC-INSTALL | Collection | Installed skill matches source; six roles current | **Passed** |
| REC-PARITY | Regression | Strict parity still passes with 290/92/241 and zero open rows | **Passed** |
| REC-CHECKS | Regression | fmt, clippy, cargo test and `scripts/verify.sh` pass | **Passed** |
| REC-CI | Publication | CI is green for the published revision, or unavailable with a reason | Pending |
| REC-CLOSE | Programme | Acceptance decision, post-archive validation, publication and receipts | Pending |

## Evidence expected

- `scripts/engine/advisory_review.py` and `scripts/tests/test_advisory_review.py`.
- `docs/agents/runs/engine-i10-reconciliation/advisory-recheck.json` with `database_commit` equal to the observed checkout.
- `docs/agents/runs/engine-i10-reconciliation/verification.md` and `review.md` naming base `HEAD` + `source` hash and reviewed paths.
- `scripts/verify.sh`, `cargo test --locked` and strict parity output.
- Collection validation, plugin check, `check_script_inventory.py`, the invariant grep and the installed-copy comparison.
- CI run IDs for the reconciliation revision; a missing runner is recorded, not implied.

## Limits

Structural validation and recorded evidence do not prove semantic correctness. The earlier I10 reports remain evidence for `b91ba57`, not for this snapshot. The advisory recheck is one pinned revision.
