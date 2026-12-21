# Specification delta review `fhf-spec-02`

- **Task:** `FHF-T1`
- **Run:** `factory-hygiene-followup`
- **Invocation:** `fhf-spec-02` (attempt 2)
- **Record:** `docs/agents/runs/factory-hygiene-followup/run.json` v2, state CONTRACT (inspected, unchanged by this role)
- **Input/reviewed snapshot:** `02df80fa7a45b7c0508dd6657c8ae4c5d30af76df8bb5a23497db4c3342138c8` at HEAD `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`
- **Scope hashes:** all `02df80fa…`; change `f32ddc6d8f34ee7095a32e33ebdd76b269243a0f25e5e4c507a6d7a889233eae`; source `e66c834ff80636ac663dd99307de9ce51d702451f1318777d19614330bac3a01`
- **Verdict: PASS WITH NOTES — 0 blocking findings, 2 non-blocking findings.**

## Resolution of `fhf-spec-01`

- **B-01 resolved:** contract scopes `i13`, `i16`, `i18`, `i19`, `version`, `workset_open`, `store_setup`, `worksets` and i15's local equivalent; source inspection confirms shared helpers used and no remaining POSIX write-then-exec executable fixture writer; `version` correctly gates support under `#[cfg(unix)]`; `LL-069` corrected for sweep/applicability.
- **B-02 resolved:** baseline has `LL-001`–`LL-068`; archive prefix matches `HEAD` byte-for-byte, `LL-069`/`LL-070` are new with source/evidence; archive hash recorded and matches; lessons checks active 0/0 and archive 70 entries/99 legacy findings.
- **B-03 resolved in contract; run-record sync remained NB-01.**
- **N-01 resolved:** process scope enumerates all modified/new/deleted/moved paths; PR-08 marked planned shipping scope until publication.
- **N-02 resolved as planned closure:** add `factory-hygiene-followup` entry to `docs/history/reviews/README.md` at closure.
- **N-03 resolved:** proof binds checks to tested source snapshot, names planned reports, aligns `--locked`, records disposition hash, clarifies branch vs tag/release wording.
- **N-04 resolved:** preserved-behavior summary accurately names maintenance checker/manifest/test/lessons/doc changes.

## Non-blocking findings

- **NB-01 — Reconcile durable run record before verify/review dispatch.** `pro5 run check` exited 1 (`Record snapshot differs from actual project`); run record held `fe5cf39a…` while current all fingerprint was `02df80fa…`, and `FHF-T2`/`FHF-T3` task index lagged process checkboxes. Correction: save new record version via Pro5 with current snapshot, aligned tasks/evidence, `fhf-spec` passed on current change hash, terminal `fhf-spec-02` event, then rerun `pro5 run check`.
- **NB-02 — Qualify executable-writer sweep exceptions and complete PR-03 consumer list.** `test/i15.rs:47` chmods a child-copied executable safely (no write descriptor); `test/version.rs` retains Windows-only `fs::copy`; `version` added under `#[cfg(unix)]` in PR-03 source evidence; consider narrowing LL-069 title to POSIX integration test binaries. Wording/evidence precision only.

## Delta checks run

`pro5 run scope --json`; `pro5 run check` (exit 1 snapshot stale) and `pro5 run status`; `python3 scripts/check_script_inventory.py` OK 55 files; `python3 scripts/validate_collection.py` 1131 Markdown/3026 links/27 versions/0 issues; `pro5 lessons check` active 0/0 and archive 70/99 legacy; archive prefix `cmp` identical; manifest byte comparison identical; active old-path searches clean; source inspection of changed tests/support gating/sweep/dispositions/records moved indexes; `git diff --check` clean. No files edited by role. Full Cargo/parity/Windows-target/verify.sh/Node/host check left to verifier on final snapshot.

## Coverage gaps

`fhf-verify-01`/`fhf-review-01` reports, archive move, baseline reconciliation, shipper publication/CI observation and receipt closeout remain pending. `validate_collection` count differs by newly saved report; final closure counts must refresh run record.

## PDSA summary

Plan: recheck corrected contract, archive bytes, source sweep, dispositions and prior findings. Do/Study: confirmed B-01/B-02 and N-01..N-04 resolved, archive hash matches, source conversions cover missed POSIX writers; found stale run-record snapshot/task statuses and minor sweep/PR-03 wording notes. Act: PASS WITH NOTES; orchestrator reconciles record (NB-01) and applies/records NB-02 wording before verification/closure; no additional spec rewrite needed solely for record sync.
