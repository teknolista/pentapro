# PROOF — reconciliation checks

## What this change proves

This change proves that the accepted I6 facts are present in the four root pillars and that the stale increment text is corrected, without changing Engine behavior or the frozen execution record.

## Checks

| Check | Expected |
| --- | --- |
| `grep -n "I6" pentapro/product/features.md pentapro/project/architecture.md pentapro/production/operations.md pentapro/proof/verification.md` | Each pillar contains the new I6 section. |
| `README.md` increment sentence | Mentions I6 as accepted/archived/published. |
| `pentapro/process/index.md` heading | No longer says “opened”; points to the consolidated pillars and the reconciliation change. |
| Archived I6 `change.md` | Cites `acceptance-i6-10.md` and the earlier `acceptance-i6-08.md`/`acceptance-i6-09.md` rejections. |
| `docs/agents/runs/engine-task-state/run.json` and `events.jsonl` | Byte-identical to the pre-change frozen state. |
| `bash scripts/verify.sh` | Exit 0. |
| `git diff --check` | No whitespace errors. |

## Limits

The reconciliation does not re-run the I6 Rust suites or the external OpenSpec differential; no Engine source changed. The accepted I6 evidence and its recorded scope remain authoritative. This change does not prove semantic correctness, reviewer independence or new acceptance.
