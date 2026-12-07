# PROJECT — reconciliation mapping

## Scope

Documentation-only reconciliation of the accepted I6 baseline. The authoritative I6 contract remains [2026-12-07_engine-task-state](../2026-12-07_engine-task-state/change.md); this change maps its accepted facts into the root pillars.

## Affected records

| Record | Change |
| --- | --- |
| `pentapro/product/features.md` | Add the I6 capability, authority and limit summary after I5. |
| `pentapro/project/architecture.md` | Add the I6 delivered layout and record ownership/boundaries. |
| `pentapro/production/operations.md` | Add I6 operation, recovery and accepted inherited limits. |
| `pentapro/proof/verification.md` | Add I6 accepted evidence and post-acceptance re-execution scope. |
| `README.md` | Include I6 in the Engine increment summary. |
| `pentapro/process/index.md` | Replace the stale “opened” heading and point to the consolidated pillars. |
| `pentapro/changes/archive/2026-12-07_engine-task-state/change.md` | Editorial acceptance citation: cite `acceptance-i6-10.md` and the earlier same-day rejections, as permitted by its note 1. |
| `docs/agents/runs/engine-task-state/baseline-reconciliation-2026-12-07.md` | Dated provenance for the frozen fingerprint and the open `verify-i6-01` capture gap. |

## Delivered layout recorded in PROJECT

The implementation is the flat `src/run_state.rs`, `src/plan.rs`, `src/events.rs`, `src/receipts.rs`, `src/tdd.rs`, `src/strict_json.rs` and `src/time_util.rs` layout routed by `src/main.rs`. The archived I6 `project.md` module sketch (`native_cli/`, nested `run/`, `clock.rs`) is historical design text; behavior is governed by the I6 oracle matrix.

## Invariants

- No source, test, dependency, lockfile or run-record edit.
- The frozen run record and event ledger are not rewritten.
- No terminal event is invented for the open invocation.
- Existing I1–I5 pillar sections remain intact.
