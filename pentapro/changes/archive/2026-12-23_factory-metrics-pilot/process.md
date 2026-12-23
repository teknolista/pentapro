# PROCESS · Change: factory-metrics-pilot

## Authority and sprint state

- Developer request 2026-12-23 approves the lightweight sprint from the proposal evaluation: implement only the safe incremental items (metrics pilot using existing Pro5, shared-resource delegation wording, evaluation/docs/tests/version sync, execute the pilot and baseline), then publish via `factory-shipper`, treat the implemented set as approved/archive the change, publish again, refresh the project-installed PentaPRO collection and rebuild/update local Pro5. Excluded: tickets/PR/merge queue/auto-merge, CI weakening/test selection/quarantine/migrations, new dependencies/skills/scripts/agents/ledgers/schemas, Pro5 runtime changes, tag/release, frozen historical edits and the two untracked developer documents.
- Run record: `docs/agents/runs/factory-metrics-pilot/run.json` and `events.jsonl`; only the orchestrator writes them and `docs/agents/lessons-learned.md`. Required gates: `fmp-spec`, `fmp-verify`, `fmp-review`, `fmp-accept`.
- Current phase: Accepted under the developer's 2026-12-23 approval; `fmp-spec-01` READY WITH NOTES, `fmp-verify-01` PASS WITH NOTES/`fmp-review-01` CHANGES REQUESTED (B-01 + N-01..N-05 corrected), `fmp-verify-02` PASS WITH NOTES delta/`fmp-review-02` NO BLOCKING FINDINGS delta; reconciling/archiving on 2026-12-23; publication/local refresh pending T5.

## Tasks

- [x] FMP-T1 Contract authoring and specification review — six change records authored; `fmp-spec-01` READY WITH NOTES (0 blocking; N-01..N-07 applied: exact metrics schema/mappings/example/tests, precise baseline counts and commands, clause ownership, pilot timing/summary assertions, allowlist/closure checks, stale operations bundle fix, LL-081/LL-082); `fmp-spec` change gate stamped while active.
- [x] FMP-T2 Implementation, docs, scenarios, tests and versions — updated retrospective/run-records/execution/roles/scenarios; Software Factory 1.9.2, bundle 3.10.2 metadata sync; README/plugin-distribution/tests/LL-081/LL-082/baseline pillars/indexes.
- [x] FMP-T3 Verification, review and pilot execution — `fmp-verify-01` PASS WITH NOTES/`fmp-review-01` CHANGES REQUESTED (B-01 baseline count/timing + N-01..N-05 precision/schema/test/readme); corrections applied; post-review metrics appended (6 records/5 numeric groups/unknown 1/coverage partial); `fmp-verify-02` delta PASS WITH NOTES and `fmp-review-02` delta NO BLOCKING FINDINGS.
- [x] FMP-T4 Acceptance, baseline reconciliation and archive — developer approval recorded; baseline pillars/review index/archive README/README pointer reconciled; pre-archive `pro5 run check-records` active 0 findings; archived at `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/` preserving pre-archive `change` gate; post-archive check recorded in run record.
- [ ] FMP-T5 Publication, closeout and local refresh — publish primary via `factory-shipper`, confirm remote SHA/CI; bounded receipt-only closeout; refresh ignored mirrors and rebuild/verify local Pro5 (`1.1.0`, metrics pilot summary) without changing tracked files after freeze.

## Write scope

- Instructions/tests/metadata/docs: `skills/software-factory/{SKILL.md,references/retrospective.md,references/run-records.md,references/execution.md,references/roles.md,evals/scenarios.md}`, `plugin.json` + generated metadata, `README.md`, `docs/reference/plugin-distribution.md`, `scripts/tests/test_instruction_ownership.py`, `docs/agents/lessons-learned.md`.
- Records/baselines: `pentapro/changes/factory-metrics-pilot/*` (after archive `pentapro/changes/archive/2026-12-23_factory-metrics-pilot/*`), `docs/agents/runs/factory-metrics-pilot/*` (run.json, events.jsonl, spec/verify/review reports, metrics.jsonl, pilot-baseline.md), `docs/history/reviews/README.md`, `pentapro/{changes/archive/README,product/features,project/architecture,production/operations,proof/verification,process/index}.md`.
- Ignored local mirrors (never committed): `.agents/skills`, `.agents/plugin`, `.agents/agents`, `.opencode/agents`; local `~/.local/bin/pro5` rebuilt from accepted source.
- Read-only/frozen: `Cargo.toml`/`Cargo.lock`, `src/`, `test/`, workflows, published `v1.1.0`/`v1.0.0-test.1`, prior archived changes/run records and the two untracked developer files.

## Reviews, resumption and next action

- Stop conditions: named blocker, unavailable required evidence/authority, or developer instruction. Two editorial-only rounds without blocking findings end a review loop; substantive corrections require delta re-review.
- Next action: implement FMP-R1..R4 (guidance, scenarios, tests, versions), build baseline/initial metrics, run gates, then verification/review.
