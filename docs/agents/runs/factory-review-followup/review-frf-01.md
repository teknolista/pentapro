# Independent review `frf-review-01`

- **Task:** `FRF-T3-REVIEW`; **Run:** `factory-review-followup`; **Invocation:** `frf-review-01` (attempt 1); host session `ses_d6686a528ffe0x4sJpjU08uW1B`
- **Record inspected:** run.json v4 VERIFY (read-only); snapshot `all 4eaaecda9c93ce27cbd78e7784c62d48f934509750f7dcec47de687f35e50749`, `source 139e608fe9d970aea5f9490a0100990e048ff4c4c7a408a4aa953c931c0a6922`, `change 44e15b553dded6fbc5bf6ac8342e69875e578a6ba96c9e31dd5a86c8d9a15aee`; unchanged before/after.
- **Verdict:** No blocking findings (PASS WITH NON-BLOCKING NOTES). FRF-R1..R3 substantively correct; FRF-R4 closure downstream pending T4/T5.

## Findings (non-blocking)

- **FRF-REV-01 [P2]:** `verify.sh`/CI selected `target/debug/pro5` whenever executable; if its `host check --help` preflight failed, compatible installed `pro5` on PATH was never tried and host check was skipped. Correction: probe candidates in order (target then PATH), accept first whose capability preflight succeeds, skip only after all fail; add mixed-candidate and preference behavior tests.
- **FRF-REV-02 [P3]:** `run status` stale-gate calculation still marks a preserved pre-archive `change` gate stale after archival (while `run check` accepts it); `run reconcile` would exit nonzero. Correction: apply same empty-active-change-scope exception to stale diagnostic and assert status/reconcile in archive transition test.
- **FRF-REV-03 [P3]:** Archive transition test removed active directory instead of moving under `pentapro/changes/archive/` and omitted a passed `all`-basis acceptance gate after archive. Correction: extend fixture with real archive move and passed all acceptance gate save/check while retaining negative change-gate controls.
- **FRF-REV-04 [P3]:** Expected T4/T5 closure items: contract/task/proof status sync, README review pointer, review index entry, baseline pillars (operations bundle 3.8.3), and local Pro5 reinstall; use current `target/debug/pro5` for archive saves until reinstall.

## Verification evidence

Reviewed full 75-file diff and untracking snapshots; ran `bash scripts/verify.sh` (1153 MD/3066 links/27 versions/0 issues; 55 inventory; 20 cases; 248 Python OK/14 skipped; Node 27+4; host check passed; whitespace clean), `cargo fmt/clippy/test` (33 groups/1167 passed), strict parity 10, Windows check/clippy, host check 18/18 current (3 metadata_customized), lessons 8/0, metadata collection/inventory/evals, mirrors/templates/versions; temporary probes reproduced FRF-REV-01 skipped fallback and FRF-REV-02 status stale result; diff review confirmed additive test changes and no frozen/dependency edits.

## Limitations

Hosted CI, native macOS/Windows runtime, remote publication, full T4/T5 closure and model/host trials not run; local Rust 1.100.1 vs CI 1.100.0 and Node 26.15.1 vs CI 24; installed local Pro5 binary stale until reinstall.

## PDSA summary

- **Plan:** Fresh adversarial review of fixed implementation against contract/policy, tests, harness parity and frozen boundaries.
- **Do/Study:** Full diff/checks green; no blocking; four non-blocking findings on mixed-candidate fallback, stale status diagnostic, transition test coverage, and scheduled closure/local-install sync.
- **Act:** No edits by role; orchestrator applies non-blocking corrections and completes T4/T5 using current binary and synchronized records.

Lesson candidate: enumerate and preflight each candidate binary in deterministic order, skipping only after all fail; add mixed-candidate behavior test (applies to multi-candidate capability wrappers).
