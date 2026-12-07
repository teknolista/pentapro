# PRODUCT — post-I6 baseline reconciliation

## Intent

The accepted I6 result was archived and published, but its consolidation updated only `pentapro/process/index.md` and `pentapro/process/engine-roadmap.md`. PRODUCT, PROJECT, PRODUCTION and PROOF still ended at I5, unlike every earlier increment. This change closes that documentation gap and corrects stale post-acceptance text without changing product behavior.

## Observable outcome

- PRODUCT records the accepted I6 capabilities, authority boundary and explicit residual limits.
- PROJECT records the delivered flat module layout and the Engine-owned versus helper-owned records.
- PRODUCTION records I6 operation, recovery and the accepted inherited limits.
- PROOF records the accepted I6 evidence and the scope of the post-acceptance re-execution.
- The catalog README, process index and archived I6 acceptance citation describe the accepted/archived state accurately.

## Non-goals and limits

No Engine, test, dependency or record behavior changes. The frozen `engine-task-state` record and event ledger are preserved. The accepted inherited limits remain accepted: `receipt verify --repo` is accepted without being used, the receipt temporary name is deterministic, `strict_json` recursion has no depth limit, a missing `--run-id` reports exit 1 in `run check/status` instead of 2, human error paths lack dedicated tests, and only Linux was exercised. I6 evidence proves observed behavior, not semantic test quality or developer acceptance.
