# PROCESS — execution, gates and resumption

## Authority and baseline

- Developer instruction 2026-12-19 (recorded verbatim): "Outros cinco modelos constataram algumas pendências e elas foram expostas nas respostas em anexo. Quero que você verifique todas essas respostas e avalie se fazem sentido, ou se na sua opinião não procedem. Verifique o que foi reportado nas respostas em anexo, avalie e compare com o trabalho que você fez e me diga se há algo realmente pendente, conforme dizem as respostas, para concluirmos essas mudanças e melhorias da fábrica de software e passarmos para a próxima proposição. Caso esteja de acordo com algo a ser corrigido, resolva agora então. Em seguida, considere aprovado todo o conjunto que você implementou e arquive a change. Ao final, acione o factory-shipper para publicarmos no repositório." Attached input: `/home/dever/Downloads/resposta-factory.md`.
- This instruction is recorded as advance result approval/acceptance and delivery authorization for this bounded successor change (evaluate responses, fix confirmed defects, archive and normal push via `factory-shipper`, bounded receipt-only closeout). No merge/tag/release/deploy/force-push/history rewrite/new dependency is authorized; Pro5 remains `1.1.0` unreleased candidate.
- Baseline `main` `88a0d7fdd9176a50f5c53fe636808411168a650a`, clean and synchronized with `origin/main`; no active changes. Archived predecessors and historical records are frozen.
- `frr-spec-01` returned NOT READY (B-01 leading `--json`/main routing gap, B-02 `receipt exec --` delimiter, B-03 usage-vs-validation classification table) plus N-01–N-07; all were corrected in the contract, evaluation, parity plan, proof and scope before delta re-review `frr-spec-02`. `frr-spec-02` resolved B-01 original/B-02/B-03/N-01–N-07 but found B-04: blanket leading-option restoration conflicted with pre-Clap `compat`/`archive recover` routing and families without `--project`; the contract now defines per-consumer leading routing (leading `--json` for all custom runtime families, leading `--project` only for accepting families, explicit usage error for `quiz`/`receipt`/`audit`, non-runtime/top-level baseline behavior and facade output unchanged) plus N-08–N-10 alignments, with run snapshot reconciled before `frr-spec-03`.
- Only orchestrator writes run/events/lessons; read-only spec/verifier/reviewer roles return findings and snapshots; implementation is direct in the orchestrator session except verifier/reviewer/shipper roles.

## Linked predecessors

- `pentapro/changes/archive/2026-12-19_sprint-delivery/` — sprint-oriented factory requirements SPR-R1–R7.
- `pentapro/changes/archive/2026-12-19_sprint-followup/` — refinements SFR-R1–R4.
- `pentapro/changes/archive/2026-12-19_factory-pro5-convergence/` — Section 8 Tasks 1–6 convergence CONV-R1–R6 and archived proof.
- Predecessors are not reopened; this successor links and reconciles current docs/code without rewriting frozen archive/run facts.

## Tasks

- [x] FRR-T1 — Author six change files and initialize run `factory-review-reconciliation`; dispatch independent `factory-spec` review (`frr-spec-01`/`02` NOT READY corrected; `frr-spec-03` PASS WITH NOTES, 0 blocking).
- [x] FRR-T2 — Fix portable tests (`test/run_state.rs`: explicit empty `.git/` excludes, tracked fixture assertion, full hash `b1975490…`, canonical Windows comparison) and per-consumer CLI usage/error/help contract (`src/main.rs`, `src/run_state.rs`, `src/plan.rs`, `src/events.rs`, `src/tdd.rs`, `src/receipts.rs`, `src/quiz.rs`, `src/prototype.rs`, `src/audit.rs`, `src/delivery_receipts.rs`, `src/closeout/mod.rs`, `src/factory.rs`); regression coverage in `test/cli_robustness.rs`; manual CLI probe matrix.
- [x] FRR-T3 — Add `docs/reference/pro5-runtime-parity.md`, update README/docs/AGENTS/plan/baseline references, write `external-review-evaluation.md`, preserve frozen archives/mirrors versions.
- [x] FRR-T4 — Run full deterministic gates (`cargo fmt`, clippy Linux/Windows-target, Windows-target check, `cargo test`, strict parity, `scripts/verify.sh`, inventory/package/host/mirror checks, tracked and untracked/staged whitespace checks covering new files) on fixed snapshot; record exact results in proof/run.
- [x] FRR-T5 — Independent `factory-verifier` and fresh `factory-reviewer` on fixed snapshot: `frr-verify-01`/`frr-review-01` blocking findings B-1/B-2/FRR-REV-01/02 corrected in one batch; `frr-review-03` PASS WITH NOTES (0 blocking) and `frr-verify-03` functional PASS with metadata-only E-1 corrected; final metadata confirmation and gate snapshots are recorded in the run record.
- [ ] FRR-T6 — Archive snapshot and baseline reconciliation complete; publication via `factory-shipper` for normal `origin/main` commit/push, hosted CI observation and bounded receipt-only closeout are tracked as post-archive facts in the run record.

## Gates (stable IDs)

- `frr-spec` (`spec-review`, basis `change`, required): independent contract review PASS WITH NOTES or better before implementation.
- `frr-verify` (`check`, basis `source`, required): independent verifier assessment on final fixed source snapshot.
- `frr-review` (`review`, basis `source`, required): fresh reviewer defect/test-effectiveness review on final fixed source snapshot.
- `frr-accept` (`review`, basis `all`, required): recorded developer instruction acceptance/delivery authorization with notes/limits.

## Write scope

- `src/main.rs`, `src/run_state.rs`, `src/events.rs`, `src/tdd.rs`, `src/receipts.rs`, `src/plan.rs`, `src/delivery_receipts.rs`, `src/quiz.rs`, `src/prototype.rs`, `src/audit.rs`, `src/closeout/mod.rs`, `src/factory.rs` if needed; `test/run_state.rs`, `test/cli_robustness.rs`.
- `README.md`, `AGENTS.md`, `docs/README.md`, `docs/pentapro-unified-development-plan.md`, `docs/reference/pro5-runtime-parity.md`.
- Baseline reconciliation files `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`, `pentapro/process/engine-roadmap.md`.
- `pentapro/changes/factory-review-reconciliation/`, `docs/agents/runs/factory-review-reconciliation/`, archive destination and ignored local binary build if needed.
- Not in scope: Cargo manifests/lockfile/deps, skills/plugin contents/versions/mirrors, `.github/workflows`, scripts, parity ledger, historical archives/lessons/run records, ui-design-android evals, release/tag assets.

## Review, resumption and bounds

- Spec gate before dependent code/doc implementation; independent verify/review after implementation corrections; archive only after acceptance and reconciled baseline; ship only via `factory-shipper` under recorded authority.
- Stop on conflicting edits, failed required gate or missing authority; preserve uncertain effects and reconcile remote/branch state before retry. Historical records remain read-only. No fabricated usage/effort/CI results.
