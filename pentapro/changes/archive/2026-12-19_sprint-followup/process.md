# PROCESS — Sprint follow-up refinements

## Authority and baseline

- Developer instruction 2026-12-19: “Caso esteja de acordo com algo a ser corrigido, resolva agora então. Em seguida, considere aprovado todo o conjunto que você implementou e arquive a change. Ao final, acione o factory-shipper para publicarmos no repositório.” Recorded advance authorization for this bounded follow-up. No merge/tag/release/deploy/force-push/history rewrite.
- Base `main` `2f8d2fe64d125bc41307e9bbd6a592b0b9581ff6`; predecessor `sprint-delivery` accepted/archived and frozen. Working tree clean before this change.
- `follow-spec-01` returned NOT READY (B1 proof executability, B2 canonical readiness checklist owner; notes N1-N3); `follow-spec-02` returned NOT READY (1 blocking proof discrimination finding; notes N1-N3); proof tightened; `follow-spec-03` returned PASS WITH NOTES (0 blocking; all 39 new-content assertions fail baseline individually).

## Tasks

- [x] SFR-T1 — Specification review completed (`follow-spec-03` PASS WITH NOTES, 0 blocking after `follow-spec-01`/`02` corrections).
- [x] SFR-T2 — Valid in-scope refinements implemented in software-factory/penta-pro/software-delivery skills, references, templates and evals; README/plugin/guide metadata updated; ignored mirrors refreshed.
- [x] SFR-T3 — Deterministic verification run: `bash scripts/verify.sh` rc 0 (1043 Markdown, 2838 links/anchors, 27 version checks, 0 issues; 67 inventory files; 20 cases; 277 Python tests OK/14 skipped; 14+26+15 additional; 27+4 Node); all proof rows SFR-R1..R4 rc 0; proof/evidence updated.
- [x] SFR-T4 — Independent gates complete: `follow-verify-01` PASS (0 blocking; notes); `follow-review-01` blocking FR-01 plus notes FR-02..05 corrected in one batch; `follow-verify-02` PASS (0 findings); `follow-review-02` no blocking findings with non-blocking FR-06 staged-only proof-inventory gap fixed index-aware after review and proof rows rerun green.
- [ ] SFR-T5 — Baseline records reconciled (PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS) and change archived at `pentapro/changes/archive/2026-12-19_sprint-followup/`; acceptance gate `followup-accept`, `factory-shipper` publication, remote/CI confirmation and bounded receipt closeout remain separate run-record facts after archive.

## Correction batch after follow-review-01

- FR-01: `change.md`/`process.md`/`proof.md` lifecycle, tasks, executed evidence and run record reconciled.
- FR-02: proof SFR-R4 asserts exact plugin/package manifests equal `3.7.1`.
- FR-03: proof SFR-R4 asserts an explicit positive allowed-path set (plus negative sample rejection) instead of a partial blocklist.
- FR-04: later CI observation recorded at `docs/agents/runs/sprint-followup/ci-observation-2026-12-19.md` and cited by the validation record; frozen predecessor run unchanged.
- FR-05: minimal Portuguese summaries updated in `docs/guides/guia-fabrica-changes.md` and `docs/guides/pentapro-cenarios-sdd.md`.

## Correction after follow-review-02

- FR-06: SFR-R4 proof changed-path/EOF inventory now uses the index-aware union of `git diff --name-only HEAD` and untracked `git ls-files --others --exclude-standard` (positive allowlist plus negative sample still asserted); isolated Git probe confirmed staged-only new file detection; all proof rows and deterministic gates rerun green. Source snapshot `888248b3...` unchanged by proof-only correction.

## Review, resumption and bounds

- Spec review gate before implementation; independent verify/review before acceptance; ship only under recorded request. Stop on conflicting edits, failed required gates or scope conflict. Historical evidence is read-only.
- If interrupted, reconcile actual files, Git state and run record before resuming; only the orchestrator updates run/event/lesson records.

## Write scope

- Skills/templates/evals under `skills/software-factory/`, `skills/penta-pro/`, `skills/software-delivery/`.
- `README.md`, `plugin.json` and generated package/plugin metadata, `docs/reference/plugin-distribution.md`, minimal current-guide updates if needed.
- Successor change records, run records/reports under `docs/agents/runs/sprint-followup/`, archive destination and named baseline records.
- Ignored `.agents/skills`/`.agents/plugin` mirrors. No Rust/Cargo/scripts/evals-fixtures/role-template/archived-predecessor changes.
