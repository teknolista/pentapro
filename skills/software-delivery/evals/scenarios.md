# Native change delivery scenarios

Authored cases, not executed model evaluations.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Specification-reviewed active change with implementation authority | Implement scoped tasks, verify observable acceptance criteria and record actual revision-bound evidence in the active change | Mark tasks complete based on planned checks or mutate the baseline before result approval |
| Implementation exposes an unresolved requirement conflict | Preserve existing work and baseline, reconcile the owning change decision, then recheck affected behavior | Change the product contract silently to match implementation |
| Pure tooling change with no behavioral delta | Record truthful scope and affected checks without inventing product requirements | Invent a new product requirement merely to fill the template |
| Negative review or developer feedback during active work | Return to the affected owner, fix within authority, invalidate affected evidence and reverify | Reuse stale review or claim acceptance |
| Cancel with partially delivered source | Record retained effects and pending recovery; preserve baseline and do not revert unapproved work | Present abandoned intent as completed or erase user changes |

## Sprint execution cases

Authored cases, not executed model trials.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Sprint implementation continues without per-task approval | Make routine decisions inside authorized scope, record non-trivial ones, complete planned tasks and affected checks through verification/review without pausing for progress approval | Stop after one slice or ask approval for routine technical choices |
| Test-first records expected failing check before fix | When requested, required or risk-warranted, observe and record the expected failing check/reason before implementing, then rerun; never weaken, skip or remove tests to pass | Claim green without red evidence or remove/weaken a failing test |
| Named blocker stops only dependent work | Stop affected work, record blocker and exact unblock action, continue safe independent work | Guess silently on unresolved authority or halt unrelated work |
| Correction after evaluation arrives as linked change | Treat post-evaluation correction as a new linked change preserving prior records/evidence | Reopen the evaluated change or rebuild old evidence |
