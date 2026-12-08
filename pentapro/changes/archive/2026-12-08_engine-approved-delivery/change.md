# Change: engine-approved-delivery

- Status: **Accepted, independently verified and reviewed (2026-12-08); consolidation, archive and publication in progress.** The developer accepted the whole implemented set and authorized consolidation, archive, commit and normal push through the factory shipper. Verification and review passed on source snapshot `05ccf488…`; their reports are recorded in the run directory.
- Increment: I7 (sequential after accepted/archived/published I6).
- Baseline: accepted I6 [engine-task-state](../2026-12-07_engine-task-state/change.md); repository baseline `dafa06dd9c5dbd239c7638a243de66dbc01cc0d3` (2026-12-08). Accepted I1–I6 behavior and formats remain authoritative.
- Authority: developer request on 2026-12-08 to open I7, complete the five-pillar contract and behavior/oracle matrix, and run independent spec review. On the same date the developer approved I7-D-01..17 and authorized implementation after the pending observations were assessed and corrected. On 2026-12-08 the developer reviewed the delivered result, accepted the whole implemented set and authorized consolidation, archive, commit and normal push through the factory shipper. Merge, release and deployment remain unauthorized.
- Recorded programme decisions: sequential **I7 → I8 → I9**; **one change per increment**; explicit developer acceptance at the result gate; publication authority is never inferred from review, tests or elapsed time.
- Outcome target: deterministic, approval-bound, loss-aware closeout — explicit approval records tied to the reviewed snapshot, loss-aware pillar consolidation, collision-safe archive with link repair, delivery planning/recording, denied authority, stale snapshot and uncertain-effect handling, and journaled recovery. The Engine does not execute Git publication or infer approval.
- Scope: native `change`, `closeout` and `delivery` surfaces plus Engine-owned closeout records specified in [product.md](product.md), [project.md](project.md), [production.md](production.md), [proof.md](proof.md), [process.md](process.md) and the normative [oracle-matrix.md](oracle-matrix.md). Accepted I1–I6 behavior, `run.json` v1 and `events.jsonl` v1 remain unchanged.
- Approved decisions: **I7-D-01..17** in [process.md](process.md#decisions-approved-before-implementation) were explicitly approved by the developer on 2026-12-08. The matrix uses `I7-DEF-*` for deferrals.
- Non-goals: I8 host/setup/packaging/lesson/profile/metrics automation; I9 complete parity, cross-platform certification, release or 1.0; actual Git commit/push/merge/release/deploy by the Engine; semantic Markdown interpretation; OpenSpec migration; schema CRUD; network/model calls; rewriting existing run/event records; and the receipt-only Git diff classifier (deferred).
- Next action: consolidate the accepted behavior into the root pillars, archive this change with resolved links, and publish the accepted result through the authorized shipper route.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md), and the normative [behavior/oracle matrix](oracle-matrix.md).
