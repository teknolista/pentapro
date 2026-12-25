# Specification re-review — `mcl-spec-02` (NOT READY)

- Run/task: `multi-change-sprint`, `MCL-T1`, attempt 2; role `factory-spec`; context fresh assignment; observed session `ses_d52ed61baffeNnD3nCv1sp93YX`.
- Contract: `pentapro/changes/multi-change-sprint/`; exercised aggregate change hash `e5a587d549cf12afafa22205b763baf94bdb815b133aeba3593949c9fda658d1`; input snapshot `9188d416e9b1ecd1bcdb3297fbffa7fcc084f5f04bfcde52a7b14f6e6f66454d`; HEAD `229059b7182f773b4a78320e3d963aa037ca9220`.
- Runtime: observed model `opencode-go`/`deepseek-v4.1-flash`; effort/usage unknown. Read-only.
- Verdict: NOT READY — 2 blocking, 5 non-blocking; prior corrections substantially resolved.

## Blocking findings

1. **B-01** — Closure-delta verification/review still sequenced before acceptance/baseline/archive/lesson edits, leaving final tracked closure state outside reviewed snapshot. Reorder: implementation verify/review T3; acceptance/baseline/index/archive/lesson edits then closure-delta verifier and fresh reviewer on final archived/reconciled snapshot with batch fixes/reruns; then pre-primary cutoff/metrics/events and final gate/check before shipper.
2. **B-02** — MCL-R5 proof omitted semantic positive/mutation assertions for README Software Factory behavior, `SKILL-ROUTING` sprint routes, setup-template factory pointer, root `AGENTS.md` guidance and current guides, and omitted citing setup-template 19,500-byte guard tests.

## Non-blocking findings

- **N-01** Add REQ-SDD-7/SC-SDD-7 and REQ-SDD-8/SC-SDD-8 parent links for archive/cancellation behavior.
- **N-02** Specify exact changed-path allowlist/rejected sample, profile expectation (18 current with three customizations + three literal model lines), and mutation controls for all MCL-R4 preserved-route clauses.
- **N-03** Say edit `plugin.json` to `3.12.0` before `package_plugin.py --sync`/`--check`.
- **N-04** Update lifecycle/next-action prose and clarify archive index wording.
- **N-05** Make `docs/history/reviews/README.md` row mandatory, including reports and run record, before final closure review/cutoff.

## Checks exercised

`pro5 run scope` (change `e5a587…`, source `f55491…`, all `9188d4…`), `pro5 lessons check --lessons docs/agents/lessons-learned.md --json --strict` 28/0, `pro5 run check`/`check-records` exit 0, `pro5 events summary`, `pro5 metrics summarize`, `pro5 host check` 18/current/3, mirror diffs empty, `validate_collection.py` 1271 MD/3336 links/27 versions/0, `package_plugin.py --check`, archive 49/49, 27 skills. No source edits. Lesson candidate: No new lesson identified.
