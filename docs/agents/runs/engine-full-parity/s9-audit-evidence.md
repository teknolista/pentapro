# S9 `audit report` evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S9**, native `pentapro audit report --run <id> [--json] [--root <path>]`.
- This surface is Engine-owned (no upstream oracle). Evidence is the integration test and a report over the I9 run itself.

## Behaviour

- Resolves `docs/agents/runs/<id>/run.json` from the current directory or an ancestor; reads only that run directory.
- Composes state, record version, objective, repository/snapshot, gates, tasks, operations, blockers, next action, invocation events, optional `metrics.jsonl`, lesson references (`LL-*` found in observed text) and skill usage.
- Invocation status is derived from the observed events; missing model/effort/duration/usage stay `unknown`; no event, timestamp or usage is fabricated.
- Coverage gaps are reported for passed gates/tasks without evidence, pending required gates, blocked tasks and open invocations.
- Malformed metrics lines are counted, not invented.
- The command performs no write, network, model, host or Git effect.

Human output summarizes state, gate counts, task/invocation counts, next action and gaps. JSON includes the full composed report.

## Verification

- Integration test `audit_report_composes_one_run_read_only`: synthetic run with gates/tasks/events/metrics; asserts composition, `unknown` fields, lesson reference extraction, malformed metrics count, pending-gate gap, missing-run error and an unchanged project tree.
- A manual report over `engine-full-parity` showed state `BUILD`, 14 gates (2 passed/11 pending), 10 tasks, 2 closed invocations and the expected pending-gate gaps.

Limits: skill usage is `unknown` unless events carry a `skill` field; the report composes existing evidence but does not authenticate it; it does not scan other runs or historical lessons bodies.
