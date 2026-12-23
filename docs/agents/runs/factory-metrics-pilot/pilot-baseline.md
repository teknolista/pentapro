# Pilot baseline (read-only, 2026-12-23)

Selected completed archived runs with valid `run.json` and `events.jsonl` (no historical files modified). Exact read-only commands:

- `pro5 events summary --run-id <id> --project . --json`
- `pro5 audit report --run <id> --root . --json`

| Run | State / recordVersion | invocation_count | events.jsonl lines | open_count | retry_count | outcomes | roles | audit gates/tasks/operations | metrics ledger | available timing / usage | gaps |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `factory-review-followup` | DONE / 8 | 7 | 28 | 0 | 3 | result_accepted 7 | factory-reviewer 2, factory-shipper 1, factory-spec 2, factory-verifier 2 | 4 / 5 / 3 | none (`metrics` null) | 7/7 invocations have `duration_seconds` 190–1253; `usage` null for all; `project_wall_time_seconds` null | token/cost unavailable; agent-authored events only |
| `factory-sync-release` | DONE / 11 | 8 | 28 | 0 | 3 | failed 4, result_accepted 4 | factory-implementer 1, factory-reviewer 1, factory-shipper 1, factory-spec 4, factory-verifier 1 | 4 / 5 / 4 | none (`metrics` null) | 8/8 invocations have `duration_seconds` 54–1901; `usage` null for all; `project_wall_time_seconds` null | includes host usage-limit failures; token/cost unavailable; agent-authored events only |
| `delivery-closeout-classifier` | DONE / 5 | 6 | 24 | 0 | 2 | result_accepted 6 | factory-reviewer 2, factory-shipper 1, factory-spec 1, factory-verifier 2 | 4 / 5 / 3 | none (`metrics` null) | 6/6 invocations have `duration_seconds` 95–853; `usage` null for all; `project_wall_time_seconds` null | token/cost unavailable; agent-authored events only |

Observed baseline summary: three runs; zero `metrics.jsonl` ledgers; zero open invocations at final state; invocation counts 6–8 (not event-record counts; `events.jsonl` line counts are 24–28); retry counts 2–3; per-invocation `duration_seconds` are present (ranges above), while `usage` and `project_wall_time_seconds` are null for all. Per-invocation durations are not project wall time and are not summed for an efficiency claim; the runs differ in scope/correction rounds, so counts are descriptive only, not a controlled comparison.

Frozen-file check (SHA-256 before/after the read-only probes, unchanged):

- `factory-review-followup`: `run.json` `7b15eacc4bab6f15…` (10,216 bytes), `events.jsonl` `1a6e4672c40ad2d6…` (12,649 bytes)
- `factory-sync-release`: `run.json` `7e96df227992aad8…` (13,835 bytes), `events.jsonl` `34199f1bae15987a…` (12,460 bytes)
- `delivery-closeout-classifier`: `run.json` `940493c2b6aff0d2…` (10,070 bytes), `events.jsonl` `e33e89b2e8c975a9…` (9,964 bytes)
