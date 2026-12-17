# PROCESS — OpenSpec repository-backed presets (I16)

## Authority and baseline

- Developer instruction 2026-12-16 authorized Option B in separate changes starting with B1 repository presets; implementation/verification follows native SDD lifecycle; developer result acceptance is required before consolidation/archive/publication. No tag/release/deploy/merge authorized.
- Baseline: `main` `48e7bfb`; run `docs/agents/runs/engine-i16-repo-presets/run.json`. Consolidated base ledger before I16 had 449 rows (2.4.1, I9+I13+I14+I15); the I16 overlay at `pentapro/changes/openspec-repo-presets/parity-ledger-i16.json` was merged into the consolidated ledger (459 rows/365 matrix rows) and removed on acceptance.
- Preserved decisions: I9/I12/I13/I14/I15 accepted behavior/safety divergences unless explicitly superseded; one canonical ledger; no new runtime crate; explicit developer acceptance; archived accepted contracts not rewritten.

## Plan and tasks

- [x] I16-T1 — Author active records/run record/snapshot; initial spec review `i16-spec-01` FAIL (B1–B8, N1–N13) recorded and contract corrected as one batch.
- [x] I16-T2 — Spec reviews: `i16-spec-01` FAIL, `i16-spec-02` FAIL, `i16-spec-03` PASS WITH NOTES (0 blocking); corrected contract and notes recorded.
- [x] I16-T3 — Implemented `src/compat/preset_download.rs` (cache, Git runner/security/error classification, latest/download/placement/diff) with unit tests.
- [x] I16-T4 — Implemented repo links in `presets.rs`, add/update orchestration/help/notices in `preset_cmd.rs`, byte-preserving repo edits in `preset_edit.rs`, JSON-aware preparation call sites; updated local regressions.
- [x] I16-T5 — Added `test/i16.rs` (Cargo test target only), active `parity-ledger-i16.json`, updated `test/parity.rs`/scripts/tests for I16 family/overlay/negative controls.
- [x] I16-T6 — Ran focused/full gates (`fmt`, Linux/Windows clippy/check-tests, cargo test, strict parity, `scripts/verify.sh`, dependency diff) and recorded in `proof.md`/run; differential not run (no safe deterministic network-free oracle probe).
- [x] I16-T7 — Verifier/reviewer rounds: found blocking concurrency/cache/parity/portability/file-origin findings; applied two correction batches; final `i16-verify-03` and `i16-review-03` PASS WITH NOTES, 0 blocking.
- [x] I16-T8 — Developer acceptance 2026-12-17 authorized consolidated correction batch, baseline docs/ledger reconciliation, archive and publication via `factory-shipper`; five external audit responses reviewed (all converged on no code blockers; stale matrix header and P3 regex edge fixed); README/roadmap/features/architecture/operations/verification/skill/ledger updated, overlay merged (459 rows), change archived at `2026-12-17_openspec-repo-presets`, publication receipts tracked in run record.

## Write scope (planned)

- Source: `src/compat/preset_download.rs` (new), `src/compat.rs`, `src/compat/presets.rs`, `src/compat/preset_cmd.rs`, `src/compat/preset_edit.rs`, other compat call sites needing JSON-aware preparation.
- Tests/tooling: `Cargo.toml` (test target only), `test/i16.rs` (new), affected `test/i14.rs`, `test/parity.rs`, `scripts/engine/{merge_parity_overlay,capability_matrix}.py`, `scripts/tests/{test_parity_merge,test_capability_matrix}.py`, `docs/agents/runs/engine-i16-repo-presets/*`.
- Active change records under `pentapro/changes/openspec-repo-presets/*`. Acceptance-only baseline/docs: `README.md`, `pentapro/process/engine-roadmap.md`, `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `skills/pentapro-engine/SKILL.md`, `pentapro/proof/parity-ledger.json` and archive move. `pentapro/README.md` checked for stale claim at reconciliation.

## Reviews and resumption

- Specification gate `i16-spec` uses corrected contract snapshot; implementation/verify/review gates use source snapshot. Update run via orchestrator checked helper; append invocation events before dispatch/on return. Preserve unrelated work; no destructive/external operations.
