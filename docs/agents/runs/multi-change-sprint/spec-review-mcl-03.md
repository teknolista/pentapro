# Specification re-review — `mcl-spec-03` (READY WITH NOTES)

- Run/task: `multi-change-sprint`, `MCL-T1`, attempt 3; role `factory-spec`; context fresh assignment; observed session `ses_d52e4c777ffeYRXkwJxRw9fjyL`.
- Contract: `pentapro/changes/multi-change-sprint/`; exercised aggregate change hash `a7afc64d8ba57f1763bbb50ac36478c87039cbea2d13bb6dcb7f1b80421ebe02`; input snapshot `66ad1d277adebf3ea202b7d3f7e3df968af075bdcd6e8747900f19637cc69081`; source `f554912d6a77bee7522d5a0b7ab56c0cee61c56e714566761ef875757e64fd49`; HEAD `229059b7182f773b4a78320e3d963aa037ca9220`.
- Runtime: observed model `opencode-go`/`deepseek-v4.1-flash`; effort/usage unknown. Read-only; temporary `/tmp/opencode` only.
- Verdict: READY WITH NOTES — 0 blocking, 8 non-blocking; prior blocking findings substantively resolved (closure sequence, MCL-R5 owner coverage).

## Non-blocking notes

1. Lifecycle prose still said recapture/dispatch `mcl-spec-03`; update state fields when recording result.
2. Align REQ-SDD-7/8 preservation in summary and MCL-R4 parent list.
3. Clarify ignored-mirror refresh timing (before T3 verification or pending T5).
4. Add unique two/three-word name/archive check + dependency order rationale to MCL-R1 proof clauses and original-request link to MCL-R2.
5. Sync README latest-maintenance-review pointer; save `mcl-spec-01..03` report files for review-index links.
6. Clarify test-module edits are in scope despite no runtime/helper script changes.
7. Make explicit closure-delta verification/review reports and final archived source refresh `mcl-verify`/`mcl-review` before `pro5 run check`.
8. Use sixth-dimension/parallel-store wording instead of seventh state store.

## Checks exercised

Read-only scope/snapshot (`change` `a7afc64d…`, source `f554912d…`, all `66ad1d27…`), `run check-records` active 6 tasks/0 findings, `run check` exit 0, `host check` 18/current/3 customized + exact three model lines, `lessons check --lessons ... --strict` 28/0, `validate_collection.py` 1271 MD/3336 links/27 versions/0, mirror diffs empty, ownership/template tests 18/15 OK, guards root 1,764 <=1,800 and setup 19,383 <=19,500, 27 skills. No project/shared-record edits. Lesson candidate pending orchestrator: cross-check rewritten contract claims across summary/table/state/proof and installed CLI/profile JSON before re-review.
