# PROCESS · Change: factory-hygiene-followup

## Authority and sprint state

- Developer request 2026-12-21 (Portuguese) asks to verify the prior review response, fix valid findings, accept/consolidate/archive the implemented set and invoke `factory-shipper` for repository publication; after that, perform another review and apply corrections found before final publication. This records authority for agreed corrections, verification/review, consolidation/archive and normal branch commit/push via `factory-shipper` plus one bounded receipt-only closeout; excludes tag, release, deploy, merge, force-push, history rewrite, new dependencies and host-global configuration.
- Developer advance approval of the implemented set is recorded separately from gate evidence; acceptance finalized after required gates and baseline reconciliation.
- Run record: `docs/agents/runs/factory-hygiene-followup/run.json` and `events.jsonl`. Only the orchestrator writes records/events/lessons.
- Current phase: Accepted under recorded developer approval; spec/verify/review gates passed with notes (0 blocking), review corrections applied and full local gates rerun; archived at `pentapro/changes/archive/2026-12-21_factory-hygiene-followup/`; publication and bounded receipt closeout pending.

## Tasks

- [x] FHF-T1 Contract authoring, snapshot capture, specification review and corrections — `fhf-spec-01` NOT READY corrected; `fhf-spec-02` PASS WITH NOTES (0 blocking); later editorial sync recorded.
- [x] FHF-T2 Prior-review disposition and agreed fixes — PR-01 archive pointer, PR-05 engine-workflow test with active-step parsing and mutation controls, executable-writer sweep conversions (workset_open/store_setup/worksets/version), LL-069 correction; PR-02/03/04/06/07 disposed; PR-08 shipping destinations enumerated/included.
- [x] FHF-T3 Full local verification — Cargo fmt/clippy/test 33 groups/1166 passed, strict parity 10, Windows-target check/clippy, repeated focused integration runs, verify.sh pass, inventory/lessons/host-check/diff checks.
- [x] FHF-T4 Independent verification and fresh review — `fhf-verify-01` PASS WITH NOTES (0 blocking), `fhf-review-01` PASS WITH NOTES (0 blocking); FHF-REV-01..04 corrected and affected checks/tests rerun.
- [ ] FHF-T5 Acceptance/consolidation/archive, shipper publication and bounded receipt closeout — baseline/archive done; publication/closeout pending.

## Write scope

- Existing tracked changes: `README.md`, `docs/README.md`, `docs/agents/lessons-learned.md`, `docs/agents/lessons-triage-2026-12-11.md` (PR-01), `docs/pentapro-unified-development-plan.md`, `docs/reference/factory-script-inventory.md`, delete `docs/reviews.md`, delete `docs/script-inventory-manifest.json`, `scripts/check_script_inventory.py`, `scripts/tests/test_check_script_inventory.py`, `scripts/tests/test_release_distribution.py` (engine workflow test), `test/support/mod.rs`, `test/i13.rs`, `test/i16.rs`, `test/i18.rs`, `test/i19.rs`, `test/version.rs`, `test/workset_open.rs`, `test/store_setup.rs`, `test/worksets.rs`, `pentapro/project/architecture.md`, `pentapro/proof/verification.md`.
- New/moved destinations explicitly in scope and required in the shipper commit: `docs/agents/lessons-learned-archive-2026-12-21.md`, `docs/history/reviews/README.md`, `scripts/script-inventory-manifest.json`; delete old `docs/reviews.md`, `docs/script-inventory-manifest.json`.
- Native change and evidence: `pentapro/changes/factory-hygiene-followup/*` (moved to `pentapro/changes/archive/2026-12-21_factory-hygiene-followup/`), `docs/agents/runs/factory-hygiene-followup/*` (run, events, disposition, spec/verify/review reports). Baseline reconciliation: `pentapro/{product/features,project/architecture,production/operations,proof/verification,process/index,changes/archive/README}.md` and `docs/history/reviews/README.md` at closure.
- Read-only/frozen: prior archived changes, prior run records/events, historical reviews/PDFs, archived lesson entries `LL-001`–`LL-068`; Cargo dependencies/lockfile; OpenSpec facade/parity; release/tag/deploy; skill packages (no version change).
- Execution note: the uncommitted implementation predates this change record; this change records its actual contract, validates it, adds the agreed fixes and closes the maintenance set. No false claim of earlier gate execution is made.

## Reviews, resumption and next action

- Required gates: `fhf-spec` (change), `fhf-verify` (source), `fhf-review` (source), `fhf-accept` (all), plus deterministic local checks.
- Resumption: inspect current diff, `run.json`, `events.jsonl`, gate reports and immutable historical files before continuing; do not replay confirmed effects.
- Next action: reconcile baseline owners and review-history index, move change to archive, update final record gates/operations, publish via `factory-shipper`, record remote/CI observations and finish bounded receipt-only closeout.
