# PROCESS — OpenSpec global skill scope (I17)

## Authority and baseline

- Developer instruction 2026-12-17 authorized starting B2 and continuing autonomously one Option B block per change, asking only on real blockers ("Sim, prossiga para B2..."). Implementation/verification follows the native software-factory lifecycle; explicit developer result acceptance is required before consolidation/archive/publication. No tag/release/deploy/merge authorized.
- Baseline: `main` `f183ff079e4d118dff48157f36f070af9a13d6e7`, working tree clean at intake; run `docs/agents/runs/engine-i17-global-skills/run.json`. Consolidated base ledger before I17 had 459 rows (2.4.1, I9+I13+I14+I15+I16); the 11-row I17 overlay was merged at acceptance into the consolidated ledger (470 rows/376 matrix rows, 0 open/unresolved) and removed.
- Preserved decisions: I15/I16 accepted behavior/safety divergences unless explicitly superseded; one canonical ledger; no new runtime crate; explicit developer acceptance; archived accepted contracts not rewritten.

## Plan and tasks

- [x] I17-T1 — Author active five-pillar contract + oracle matrix + run record and snapshot; dispatch independent specification review (`factory-spec`).
- [x] I17-T2 — Resolve spec-review blocking findings as one batch and re-review until PASS/PASS WITH NOTES; record specification gate (`i17-spec-05` PASS WITH NOTES, 7 editorial notes applied 2026-12-17).
- [x] I17-T3 — Implement global skill core (`global_skills.rs`) with unit tests: dirs/env/support, lock files, change classification, Git tree SHA-1, install/link/copy/remove/approval, machine lock (impl-01..05; verify-05).
- [x] I17-T4 — Implement init scope resolution/global setup/project move/output/forget-scope and deferred global Codex prompt cleanup (impl-01..05; verify-05).
- [x] I17-T5 — Implement update global/project branch, prompts, global refresh/hint/output, `Plan.globalSkills` JSON/human/asks, legacy-tool upgrade/inference and global prompt cleanup (impl-01..05; verify-05).
- [x] I17-T6 — Add `test/i17.rs` (125 tests), update affected tests/harnesses (`test/integrations.rs`, `test/i15.rs`, `test/i14.rs`, `test/support/mod.rs`, `test/differential.py`, `test/parity.rs`), active overlay/tooling/script tests; baseline docs/ledger still acceptance-only (impl-01..05; verify-05/review-05).
- [x] I17-T7 — Run focused/full gates (`fmt`, Linux + Windows-target clippy/check-tests, `cargo test --locked`, strict parity, `scripts/verify.sh`, dependency/process diff) and record actual evidence in `proof.md`/run record (verify-05: all local gates exit 0; differential unavailable due missing oracle build; native Windows runtime unavailable).
- [x] I17-T8 — Independent verifier and fresh reviewer on fixed snapshot; iterative correction batches impl-01..05 applied and regenerated; final `i17-verify-05` PASS WITH NOTES and `i17-review-05` PASS WITH NOTES (0 blocking; N-05-1..4 non-blocking residuals recorded in proof).
- [x] I17-T9 — Persisted reviewed lesson LL-041 in `docs/agents/lessons-learned.md`; presented result/notes/evidence/limits; developer accepted the implemented set on 2026-12-17 after reviewing five external verification responses.
- [x] I17-T10 — On acceptance: reconciled README/roadmap/features/architecture/operations/verification/skill guidance/process index, merged ledger to 470 rows/376 matrix rows, archived change at `2026-12-17_openspec-global-skills`, persisted LL-041, recorded acceptance; dispatched `factory-shipper` for normal commit/push (receipts in run record; no tag/release/deploy/merge).

## Write scope (planned)

- Source: `src/compat/integrations/{global_skills.rs (new), init.rs, update.rs, plan.rs, legacy.rs, scope_config.rs, mod.rs, prompt.rs, skills.rs, detect.rs, cli.rs}`, small helpers elsewhere only if required.
- Tests/tooling: `Cargo.toml` (test target only), `test/i17.rs` (new), updated `test/integrations.rs`, `test/i15.rs`, `test/i14.rs`, `test/differential.py`, `test/parity.rs`, `scripts/engine/{capability_matrix,merge_parity_overlay}.py`, `scripts/tests/{test_capability_matrix,test_parity_merge}.py`, `docs/agents/runs/engine-i17-global-skills/*`, test fixtures under `test/fixtures/` as needed, active overlay `pentapro/changes/openspec-global-skills/parity-ledger-i17.json`.
- Active change records under `pentapro/changes/openspec-global-skills/*`. Acceptance-only baseline/docs: `README.md`, `pentapro/process/engine-roadmap.md`, `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `skills/pentapro-engine/SKILL.md`, `pentapro/proof/parity-ledger.json` and archive move. `pentapro/README.md` checked at reconciliation.

## Reviews and resumption

- Specification gate `i17-spec` uses `change` scope; implementation/verify/review gates use `source`. Run events append-only via orchestrator. Preserve unrelated work; no destructive/external operations. Spec review history and review reports recorded in run directory. On interruption/blocker record actual state and next safe action before resuming.
