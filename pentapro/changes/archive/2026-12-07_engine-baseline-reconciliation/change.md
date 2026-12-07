# Change: engine-baseline-reconciliation

- Status: **Accepted/archived (2026-12-07).** The developer authorized resolving the post-acceptance documentation pendencies, archiving this change and normal commit/push. Published in `2496d3a8521ba1ebc3ac5cd4a7d40931991e31b9`; CI Rust `47925209785` and collection `47925209800` passed. This change consolidates the accepted I6 behavior into the four root pillars and corrects stale post-acceptance text; it does not change Engine behavior, the accepted I6 contract, the frozen `engine-task-state` run record or any test.
- Increment: post-I6 documentation reconciliation (not a new Engine increment; I7 remains planned).
- Baseline: accepted/archived/published I6 [2026-12-07_engine-task-state](../2026-12-07_engine-task-state/change.md); delivered revision `4a59b37a2af0882c2a8b9e1c039a7648db74eb7b` with CI Rust 47858087835 and collection 47858087794. The current maintenance HEAD also contains `015a71f`, `9d81f8c` and `73347f6`.
- Authority: developer request on 2026-12-07 to verify the review observations, resolve the genuine pendencies, treat the reconciliation as approved, archive this change and invoke `factory_shipper` for normal commit/push. No merge, release or deployment authority was granted.
- Scope: add I6 sections to PRODUCT, PROJECT, PRODUCTION and PROOF; correct `README.md`, `pentapro/process/index.md` and the archived I6 `change.md` acceptance citation; record the frozen-record fingerprint provenance and the open `verify-i6-01` capture gap in a dated note. No source, test, dependency or run-record change.
- Non-goals: reopening I6, rewriting `docs/agents/runs/engine-task-state/run.json` or `events.jsonl`, fabricating a terminal event for `verify-i6-01`, fixing the accepted inherited limits, or starting I7.
- Outcome: the root pillars and process index describe the accepted I6 behavior; the frozen record's fingerprint provenance and the open invocation are documented as historical facts; no behavior changed.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md) and [PROCESS](process.md).
