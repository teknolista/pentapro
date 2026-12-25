# Specification review — `fxr-spec-02` (READY WITH NOTES)

- Run/task: `factory-review-residuals`, `FXR-T1`, attempt 2; role `factory-spec`; fresh assignment; observed session `ses_d519fb481ffe6oLCFhIpe7Di7I`.
- Snapshot: HEAD `42e204e93b2edd60e32457703439fae107abc8e1`; aggregate change `5dab9c71aa658e2578fb92cfc46636dfd0263a0b73b87b9fa189d728b888e269`; source `59e43ae55cc76ac4112d9b3f95a0b31708d29eb948294b05da5be09559c33ae1`; all `55c86280d4a14fc97768511b08a1fee2a9c02ebd762d05b7e56afd7fd6baee4f`; disposition file SHA-256 `337975e544426342feb49a5ecfa06a9e3602821f8b933c4992a72050b8e5a595`. Read-only.
- Verdict: **READY WITH NOTES** — 0 blocking; prior `fxr-spec-01` 3 blocking + 6 non-blocking corrections verified.

## Non-blocking precision notes applied

1. Clarify `scope` job runs on every trigger with no job-level event `if`, push-only classification/fallback, `--validate` step gated on `steps.scope.outputs.receipts_only == 'true'`, mutation pins; do not overstate concurrency guarantee beyond `cancel-in-progress: false`.
2. Order closure sequence explicitly (active tasks/gates/operations → active check-records → archive + indexes → archived contracts path → archived check-records; README pointer before closure review; exact metrics record/summarize/events summary commands and metrics.jsonl primary/freeze rule).
3. Local OpenCode override test requires exact six canonical role files when directory exists; reported unittest skip on CI absence.
4. Record disposition SHA-256 in run evidence and treat later disposition edits as explicit input changes.
5. Future event input_snapshot/source-vs-change hash distinction; reconcile stale run snapshot/gates when saving next checkpoint; do not rewrite append-only events.

Checks run: scope/validate/host/lessons/receipt/check-records/events summary, focused Python tests (ownership expected failure reproduced), package/collection/inventory, mirror diffs; `pro5 run check` exit 1 expected pending run reconciliation; no Cargo gates run; no project edits. PDSA: verified corrections against source/contracts; remaining notes are precision only; no blocking issue. Lesson candidate: require explicit trigger/condition/closure ordering and verbatim lifecycle commands in contract + mutation pins for conditional CI lanes/closure stages.
