# PROCESS · Change: factory-lessons-followup

## Authority and sprint state

- Developer request 2026-12-21: after the first delivery, perform a review of recent changes/factory process, apply corrections found and invoke `factory-shipper` for publication. This change implements corrections under normal branch commit/push authority and one bounded receipt-only closeout; narrower restrictions remain (no tag/release/deploy/merge/force-push/history rewrite/dependency or host-global change).
- Run record: `docs/agents/runs/factory-lessons-followup/run.json` and `events.jsonl`; only orchestrator writes records/events/lessons.
- Execution note: lessons/README edits were retained from the post-delivery review before this change record was authored; this change validates/closes them. `flf-spec-01` NOT READY corrected; `flf-spec-02` PASS WITH NOTES; review corrections recorded.

## Tasks

- [ ] FLF-T1 Contract authoring/spec review and corrections — `flf-spec-01` NOT READY corrected (placeholder removed, LL-075 added, README token, sweep evidence, retained-work note, durable LL-074 refs); `flf-spec-02` pending.
- [x] FLF-T2 Persist lessons `LL-071`–`LL-076` and update README pointer — retained implementation corrected and evidence recorded.
- [ ] FLF-T3 Local verification, independent verification/review, archive/publication/closeout.

## Write scope

- `docs/agents/lessons-learned.md`, `README.md`, `docs/history/reviews/README.md` (closure entry), archive/change/run evidence `pentapro/changes/archive/2026-12-21_factory-lessons-followup/*` (moved from active path), `docs/agents/runs/factory-lessons-followup/*`, baseline `pentapro/{product/features,project/architecture,production/operations,proof/verification,process/index,changes/archive/README}.md` at closure.
- Frozen/read-only: archived lessons/change/run records, historical reviews, `Cargo.*`, source/tests, skills/plugins, release/tag/deploy.

## Reviews, resumption and next action

- Required gates: `flf-spec`, `flf-verify`, `flf-review`, `flf-accept`.
- Next action: publish archived snapshot through `factory-shipper` and complete bounded receipt-only closeout.
