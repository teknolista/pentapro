# Independent review — 1.0 readiness closure

Post-acceptance note (2026-12-10): this review covers `b91ba57`. The corrected final snapshot is owned by `engine-i10-reconciliation/review.md` in the reconciliation run (pending).


## Round 1 — `review-rr-01` on `b8f2ebf` (2026-12-10)

Verdict: **3 blocking findings**, not approved.

- **F1 (blocking)** — ledger row `MX-REL-01` claimed `G-DIST`, `G-VERIFY` and `G-REVIEW` passed while the run record and `proof.md` marked them pending. The strict parity test is structural and cannot detect a false disposition.
- **F2 (blocking)** — the CI install smoke copied the same artifact twice, never asserted a version change or hash, never exercised the project directory, and the pwsh variant could pass with a failing binary.
- **F3 (blocking)** — `advisory_review.py` returned `status: pass` for a missing or empty database and silently skipped malformed advisories.
- Non-blocking: performance evidence bound to the pre-change build, planning boundary overstated, strace denial aborted the harness, shared `HOME`, self-certified matrix commit, bare-version caret semantics, informational advisories treated as vulnerabilities, stale status wording, missing tests.

## Round 2 — `review-rr-02` on `b91ba57` (2026-12-10)

Verdict: **blocking set resolved; no new blocking defect.**

- F1 resolved: the row was removed so the open matrix row is visible; strict parity fails only on `I9-REL-01`.
- F2 resolved: distinct `0.9.0` and `1.0.0` artifacts, version assertions, SHA-256 rollback equality, project-data survival, explicit pwsh exit-code checks; CI run 48537479261 green on three runners.
- F3 resolved: missing, empty and malformed databases fail closed; informational advisories are warnings; caret semantics for bare versions; `--db-commit` recorded.

Remaining observations addressed before acceptance: restore the strict-parity CI step once `I9-REL-01` closes, reconcile the performance summary and the records that quote it, correct the planning-boundary wording, reconcile the root pillars, make the documented advisory re-run reproduce `--db-commit`, fix caret bounds for all-zero partial versions, and update the run record.

## Scope and limits

The reviewer read the workflow and CI step results rather than executing macOS or Windows. It did not evaluate publication authority. Review is a defect assessment, not proof of semantic correctness.
