# PROCESS — Multi-change sprint loop

## Authority and baseline

- Developer request 2026-12-25 (Portuguese; full verbatim quote in `change.md`) asks for the multi-change outer loop and records advance delivery authorization/result-acceptance scope for this change: “Em seguida, considere aprovado todo o conjunto que você implementou para esta modificação e arquive essa change. Ao final, acione o factory-shipper para publicarmos no repositório.” Scope covers consolidation, archival, commit and normal push through `factory-shipper`; excludes merge, tag, release, deploy, force-push, history rewrite and host-global configuration.
- Baseline `main` `229059b7182f773b4a78320e3d963aa037ca9220`; clean tree; no active changes before this one. Archived names, 27-skill inventory and preserved baseline IDs (`REQ-SDD-1`–`10`, `SPR-R1`–`R7`, `SFR-R1`–`R4`) inspected.
- Setup remains separate initial preparation; no new skill/role/runtime command/schema/backlog store is introduced.

## Planned sequence

This change is one active change only; the new multi-change loop behavior is documented and tested, not used to create other active changes now. Single-change and narrower routes remain unchanged.

## Sprint state and resumption

- Current phase: Spec reviewed (`mcl-spec-03` READY WITH NOTES, 0 blocking); implementation `MCL-T2` completed; independent verification `mcl-verify-01` PASS WITH NOTES (0 blocking) and fresh review `mcl-review-01` NO BLOCKING FINDINGS (6 P3 accepted for closure batch). Accepted under recorded developer authority; reconciling baseline/indexes/archive and applying P3 fixes before closure-delta verification/review and pre-primary cutoff.
- Write scope: `AGENTS.md`, `README.md`, `docs/reference/SKILL-ROUTING.md`, current guides under `docs/guides/`, current reference docs under `docs/reference/` (`plugin-distribution.md` and directly affected current guides), `skills/software-factory/`, `skills/penta-pro/`, `skills/setup-pentapro/` (skill/reference/template/evals), `scripts/tests/test_instruction_ownership.py`, `scripts/tests/test_setup_pentapro_template.py` (template/guard assertions), generated metadata (`plugin.json`, `.codex-plugin/plugin.json`, `.antigravity-plugin/plugin.json`, `.claude-plugin/marketplace.json`, `.github/plugin/marketplace.json`, `package.json`, `plugin/catalog.json`), `docs/agents/runs/multi-change-sprint/`, `docs/agents/lessons-learned.md` (when a reviewed lesson is persisted), `docs/history/reviews/README.md` (mandatory run-report index update), active change `pentapro/changes/multi-change-sprint/`, baseline owners under `pentapro/` after acceptance (`product/features.md`, `project/architecture.md`, `production/operations.md`, `proof/verification.md`, `process/index.md`), `pentapro/changes/archive/README.md`, archive destination and ignored `.agents/skills`/`.agents/plugin` mirrors. No `src/`, `test/`, `Cargo.toml`, `Cargo.lock`, `scripts/engine/`, `scripts/validate_collection.py`, role templates or `.github/agents` changes; no edit to archived change content (only the index row/reference in `pentapro/changes/archive/README.md`); no new dependency.
- Reviews: independent `factory-spec` before implementation (`mcl-spec-03` after this batch); `factory-verifier` and fresh `factory-reviewer` on the implementation-integrated snapshot; correction batch and affected recheck; after acceptance, baseline/reconciliation/archive/lesson edits, run closure-delta `factory-verifier` and fresh `factory-reviewer` on final archived/reconciled snapshot with any batch fixes and affected reruns; then pre-primary metrics/events cutoff and final `pro5 run check`; `factory-shipper` primary publication; exact remote/CI observation; mirror refresh preserving local OpenCode overrides; read-only retrospective; bounded receipt-only closeout.
- Last confirmed effect: implementation verified/reviewed with no blocking findings; acceptance recorded from the 2026-12-25 developer request; closure batch edits (P3 fixes, baseline/index reconciliation, LL-099, archive) in progress.
- Blockers: none.
- Next action: finish closure batch, run pre-archive `pro5 run check-records`, archive, reconcile baseline/archive/review indexes, then dispatch closure-delta verification and fresh closure review.

## Tasks

- [x] MCL-T1 — Complete six-file change contract and independent specification review (`factory-spec`; `mcl-spec-03` READY WITH NOTES, 0 blocking; notes applied and `mcl-spec` gate stamped).
- [x] MCL-T2 — Implement multi-change loop guidance, templates, root instructions, README/routing/guides, authored evaluations, tests with negative controls and version/plugin metadata synchronization; refresh ignored mirrors before T3 verification.
- [x] MCL-T3 — Run deterministic verification suite and independent implementation verification/review on the integrated snapshot; apply findings in one batch, rerun affected checks and complete implementation gates.
- [ ] MCL-T4 — Record developer acceptance decision; reconcile baseline pillars and indexes including the mandatory review-index row and README pointer; run pre-archive `pro5 run check-records`; archive and verify links/index plus post-archive `pro5 run check-records`; persist any reviewed lesson with test updates and rerun affected checks; run closure-delta `factory-verifier` and fresh `factory-reviewer` on final archived/reconciled snapshot with batch fixes/reruns and refresh `mcl-verify`/`mcl-review` gates with the final source snapshot; then declare pre-primary cutoff, record/summarize reviewed metrics and events (no tracked source edit after closure review/cutoff) and stamp final gates including `mcl-accept` plus `pro5 run check`.
- [ ] MCL-T5 — Publish source through `factory-shipper` using the pre-primary record snapshot, observe exact remote/CI, recheck ignored mirrors preserving local OpenCode model overrides and complete read-only retrospective.
- [ ] MCL-T6 — Complete bounded receipt-only closeout/freeze, confirm final remote SHA and report CI status/limits.

## Review and recovery bounds

- Serialize overlapping writes; only the orchestrator writes shared run/event/lessons/change records. Read-only roles never write project files. Stop on conflicting edits, failed required gates or unclear authority; inspect actual files/Git/remotes before resuming interrupted operations. Preserve unrelated work and historical evidence. Apply PDSA corrections bounded to two attempts per failure; parent/label review context truthfully (`fresh assignment` vs `continued-session delta`) with observed agent/session IDs.
