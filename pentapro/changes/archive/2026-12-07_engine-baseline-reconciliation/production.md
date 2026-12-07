# PRODUCTION — reconciliation operation

## Procedure

1. Inspect the accepted I6 contract, oracle matrix and archived delivery records.
2. Add the I6 sections to PRODUCT, PROJECT, PRODUCTION and PROOF, preserving I1–I5 content.
3. Correct the stale increment text in `README.md`, `pentapro/process/index.md` and the archived I6 `change.md` acceptance citation.
4. Record the frozen fingerprint provenance and the open invocation in a dated note under `docs/agents/runs/engine-task-state/` (excluded from the source fingerprint).
5. Run the collection verification and whitespace checks.

## Recovery

- If a link or anchor check fails, repair the link in the new text; do not rewrite historical evidence.
- If the archived `change.md` edit conflicts with another preservation rule, keep the acceptance facts and report the conflict rather than inventing a verdict.
- Do not touch `run.json`, `events.jsonl`, source or tests. If the frozen record is found modified, stop and report it.

## Accepted inherited limits

The I6 acceptance notes remain in force: `receipt verify --repo` is accepted without being used; the receipt temporary name is deterministic; `strict_json` recursion is unbounded; a missing `--run-id` reports exit 1 in `run check/status` rather than the usage class 2; human error paths lack dedicated tests; only Linux was exercised; local Node 26 differs from CI Node 24; and the pinned oracle's mode-zero EACCES concurrency flake is documented with stable reruns.
