# I6 spec review 03 — finding resolutions

- Review: `spec-i6-03`, verdict FAIL (SB1–SB2, N1–N9).
- Revised contract snapshot: captured by `run.json` version 7 before review 04.

## Blocking

| ID | Resolution |
| --- | --- |
| SB1 | Exit contract corrected in product R27, project interface/exit rules, process D-05 and matrix BOUND-03/RECEIPT-19. `receipt exec` propagates the child status without remapping; pre-spawn validation also returns 2, distinguished by receipt publication. Added matrix RECEIPT-21 and proof negative case for a child exit 2. |
| SB2 | Matrix BOUND-08 and the ENG-006/012 disposition now say accepted I1–I5 behavior/invocations remain unchanged, existing suites stay green, and the previously rejected non-leading `compat` case changes per I6-D-18 with regression coverage. |

## Non-blocking

| ID | Resolution |
| --- | --- |
| N1 | Change/process review history now records 01, 02 and 03 FAIL with review 04 pending; tasks and gates updated. |
| N2 | G-DECISIONS scope now includes the I6-X-02 timestamp narrowing (proof/process). |
| N3 | Branch rule reworded: all run-scoped commands except snapshot, receipt exec and read-only status/reconcile require a symbolic branch. |
| N4 | `run save` re-emission and matrix RUN-36 now explicitly require the helper's trailing newline. |
| N5 | Receipt evidence digest clarified as the SHA-256 of receipt file bytes, not `command.argv_sha256` (product/project/production/matrix). |
| N6 | `task next` now returns `task_scope_overlap` and no task when the minimal eligible task overlaps a running task; it does not skip. Active-set checks added to the state table and PLAN-27. |
| N7 | Read-only `run status`/`run reconcile` accept detached HEAD; branch requirements scoped accordingly. |
| N8 | Summary shape now enumerates the `invocations` array and per-item keys. |
| N9 | Process D-12 now records the `events summary` lock exception. |
