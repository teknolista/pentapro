# Verification conv-verify-02

Read-only `factory-verifier` re-verification of run `factory-pro5-convergence` on assigned snapshot source `b23a03dbf56454ca902d175509ce35ec214acfd21d0c5a631de65f8e595c290a`, change `e61b5aedae32653e4d9d73ea7e55c0ac215392067f2fa627a6465b97de809252`, all `ab869151c004b627e5e229e374262601046be8172ef99699ee734e479754ddbc`, head `1ee029be2fe28ce3d16d85da4524797a93766851`; run record v6, state `VERIFY`, 2026-12-19.

Verdict: **FAIL** — all declared deterministic gates passed on the assigned snapshot, but two independently reproduced blocking defects and snapshot drift required correction and fresh verification.

- B1: prototype validation still accepted slash-separated active/style attributes and named-entity CSS, and rejected literal `--!>` text/attributes (matches `conv-review-02` B-R-04).
- B2: `host check` stack-overflowed (exit 134) on 20,000 nested TOML arrays instead of returning `invalid`/exit 1 (matches `conv-review-02` B-TOML-01).
- B3: workspace changed during verification (`src/prototype.rs`, `src/profile_check.rs`, tests, contract docs and `review-conv-02.md`), so the current tree requires fresh snapshot capture and full re-verification.

Non-blocking observations: local Cargo/rustc were 1.100.1 while CI declares 1.100.0; residual TOML edges matched concurrent review notes; historical differential/timing evidence is non-rerunnable; hosted CI/native Windows runtime/remote release state unobserved; baseline pillars still pending T7 reconciliation.

Corrections recorded in the current tree: stateful HTML attribute/entity scanner, TOML nesting/key-segment bounds and segment-vector bookkeeping plus residual edge fixes, expanded adversarial integration/unit tests. Final verification must run on the frozen corrected snapshot. See run record and `events.jsonl`.
