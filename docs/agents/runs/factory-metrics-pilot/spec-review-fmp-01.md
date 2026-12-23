# Specification Review — `factory-metrics-pilot` (`fmp-spec-01`)

- **Run / task / invocation:** `factory-metrics-pilot` / `FMP-T1` / `fmp-spec-01`
- **Role:** `factory-spec` (read-only; no project files modified)
- **Reviewed baseline:** `HEAD` `0f8a4690cfb65e1f73582cf8f349c0925c4e29ed` (`origin/main` matches)
- **Reviewed contract snapshot:** `change` `368bd3f9ed4f567d3d482cfefbd884f78d2ec38b09d6495857bdd261fbf88fb8`, `source` `cac4aac0c32d6286f6ba70135a3f4a5c897a62a6ec54f899fd8ed503567e4e23`, `all` `44021d6d42a86a93c0d0b648ee74c1adcfa07a7381b9c457bb219cc801b8ff9c`.
- **Verdict:** **READY WITH NOTES**
- **Blocking findings:** **None.**

## Verified read-only

- Contract valid (`pro5 validate factory-metrics-pilot --json`), scope consistent, HEAD = origin/main, working tree only expected change/run directories + two preserved untracked developer documents.
- Metrics schema/probes inspected (`src/metrics.rs`, `src/run_state.rs`, `src/time_util.rs`): `source` = observed/reported/unknown (numeric for observed/reported, null for unknown); `coverage` = complete/partial/none; role/phase are lowercase hyphen identifiers; `metric` lowercase token (`[a-z0-9_]`, max 64); `metric_id` allows hyphens and append idempotency/conflict; `recorded_at` restricted RFC 3339 with timezone; optional `details` = null or object ≤16 scalar fields/≤8192 bytes; summary `coverage` becomes partial if any record partial/none; empty ledger exits 0 with `records:0`.
- `events summary --run-id <id> --project . --json` and `audit report --run <id> --root . --json` are the exact read-only commands (audit rejects `--project`).
- Baseline: zero `metrics.jsonl`; 66 tracked `run.json`, 65 `events.jsonl`, 68 run directories including the new run (67 tracked-record dirs + `engine-baseline-reconciliation` without run.json); host check 18/18 (3 customized); lessons 10 entries/0 findings before adding LL-081/LL-082.
- `pentapro/production/operations.md:5` has stale current bundle `3.9.0` vs target `3.10.2`; `verify.sh` untracked-whitespace gate fails on both preserved developer documents; no scope creep found.

## Non-blocking findings (applied in contract bookkeeping)

- **N-01 — Metrics schema constraints/terminology:** add all schema constraints and observed/reported/unknown + complete/partial/none mappings, lowercase identifiers/tokens, timestamp/details limits, metric_id idempotency; include a schema-valid example and negative identifier/source/value controls in tests.
- **N-02 — Unobserved counts/stale commands:** remove pre-baked unverified counts, state exact `pro5 lessons check --lessons docs/agents/lessons-learned.md --json`, expect 12 entries/0 findings after LL-081/LL-082; record actual observed outcomes after runs.
- **N-03 — FMP-R2 clause ownership:** `execution.md` owns full shared-resource/integration sentence + by-name software-delivery execution-controls reference; `roles.md` compact packet carries owned/shared resources and integration rule; align product/project/scenarios/tests, no duplicated requirement, no cross-package links.
- **N-04 — Pilot observability:** require summary content (records>0, numeric group, `unknown_count>=1`, coverage `partial` with an unknown/none record), traceability of each value, baseline selection (3 completed archived runs with valid run.json/events or recorded fallback), exact commands and columns; read-only frozen verification.
- **N-05 — Closure/scope checks:** add changed-path allowlist/no-new-files checks, exact `verify.sh` outcome isolating preserved user-file whitespace, update stale `3.9.0` baseline statement to `3.10.2`; enumerate `check-records` pre/post, package check, host check 18/18 (3 customizations), mirror parity, local Pro5 `1.1.0` + `metrics summarize` verification.
- **N-06 — Pilot timing/run wiring:** finalize baseline and initial metrics before verification/review; append post-review metrics after reports and verify by `metrics summarize` at acceptance; populate/save run tasks/gates before stamping (docs/agents excluded from source fingerprint but records must reflect lifecycle).
- **N-07 — Baseline count precision:** clarify 67 baseline run directories (66 run.json/65 events.jsonl + one without run.json), 68 including this active run; zero `metrics.jsonl`.

## Missing acceptance cases (added to contract)

1. Schema-valid pilot record + reported numeric + unknown/null case, with negative identifier/source/value controls in tests.
2. `metrics summarize` content/traceability evidence (numeric + unknown, coverage partial) not just exit 0.
3. Baseline from 3 explicitly named archived runs with exact read-only commands/columns and frozen verification.
4. Authored scenarios for shared/generated files, fixtures, ports, caches, exclusive resources, one-writer, integration rules, shared filesystem not isolated, by-name execution-controls reference and negative signals.
5. Closure allowlist/frozen preservation, pre/post `check-records`, validate/collection/metadata/inventory/host/mirror/local Pro5 checks and synchronized versions/pointers.

## Lesson candidate (English; persistence applied)

- **Context:** a new contract copied planned counts from the prior archived proof while adding new lessons/tests.
- **Cause (confirmed):** planned proof text inherited prior counts without recomputing affected counts/commands.
- **Prevention:** recompute every count affected by added/removed artifacts and copy exact verified command arguments rather than prior summaries; applies to evidence bookkeeping. Persisted as LL-082.

## PDSA summary

- **Plan:** Review contract against baseline, Pro5 metrics/run/event/audit implementations, software-factory guidance/tests/version owners and current evidence.
- **Do:** Inspected source/docs/tests and ran read-only validations, scopes, CLI help/probes, package/collection/inventory/evaluation/ownership checks, host/lessons checks and archived event/audit summaries.
- **Study:** Coherent, low-risk, scope-disciplined; no blocking contradiction; seven non-blocking precision/acceptance/closure notes confirmed.
- **Act:** READY WITH NOTES; apply N-01..N-07 and proceed to implementation without another spec round.
