# I10 run record — errata (2026-12-10)

This file records post-acceptance discrepancies without rewriting the frozen
`run.json`, `events.jsonl` or their checkpoints. The frozen record remains the
evidence for the I10 source snapshot and publication; the
[engine-i10-reconciliation run](../engine-i10-reconciliation/run.json) owns the
corrections.

## Errata

1. **`next_action`.** The frozen field says to open the collection maintenance
   change for `pentapro-engine`. That change was completed and archived at
   `2026-12-10_collection-engine-skill` (published `74269eb`; archive commit
   `adea540`). The action is complete.
2. **Archive pointer.** Task `rr-t1-contract` points to
   `pentapro/changes/engine-release-readiness/change.md`, the pre-archive path.
   The accepted record is now
   `pentapro/changes/archive/2026-12-10_engine-release-readiness/change.md`.
3. **Independent reports.** `rr-verify` and `rr-review` describe `b91ba57`.
   The final code is `de65ca3` and the archive commit is `c8adff1`; the corrected
   snapshot was rechecked in the reconciliation run. The frozen gate reasons are
   retained as historical text.
4. **Advisory CLI.** The I10 advisory JSON is valid evidence for the pinned
   database, but the CLI entrypoint later regressed. The reconciliation reruns
   the pinned review with the corrected entrypoint and records
   `advisory-recheck.json`; the I10 evidence is not relabeled.

5. **RR-CLOSE / checkboxes.** The archived `proof.md` keeps the original `RR-CLOSE: Pending` cell and the original task checkboxes. The frozen `run.json` records `rr-close: passed` and the publication receipts; the archived proof/process notes explain that the stale cells are not rewritten.

No gate status, fingerprint, event, publication revision or decision is changed
here. See the [reconciliation change](../../../../pentapro/changes/archive/2026-12-10_engine-i10-reconciliation/change.md)
and its [run record](../engine-i10-reconciliation/run.json).
