# S3 `archive` core parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S3**, unit `archive` core (validation, delta application, move, output).
- Oracle: `/tmp/opencode/openspec-oracle`, commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`.
- Method: paired pristine fixtures (oracle and engine) per case; stdout, stderr, exit status and the whole `openspec/` tree compared byte-for-byte; root paths normalized.

## Cases (13/13 PASS)

| Case | Result |
| --- | --- |
| ADDED new capability (`add-search --yes --json`) | PASS (new spec + Purpose placeholder + totals) |
| MODIFIED existing requirement (`update-core --yes`, human and JSON) | PASS (unaffected requirement preserved) |
| REMOVED requirement (`removal --yes`) | PASS |
| RENAMED requirement (`rename --yes`) | PASS (heading changed, body preserved) |
| `--skip-specs` (human and JSON) | PASS (`specsUpdated:false`, no totals, main spec unchanged) |
| `--no-validate` | PASS (delta still applied) |
| Incomplete tasks with `--yes` | PASS (warning, exit 0) |
| Invalid MODIFIED target | PASS (`Aborted. No files were changed.`, exit 1, change stays active) |
| Missing change | PASS (available changes list) |
| No `--yes` (human and JSON) | PASS (confirmation error; nothing written) |

Captured behaviour:

- Archive destination is `openspec/changes/archive/YYYY-MM-DD-<name>` (hyphen after the date).
- New capabilities get `# <cap> Specification`, a Purpose placeholder and the archived requirements/scenarios.
- Human output includes proposal warnings, task status, per-spec plan (`create`/`update`), per-operation counts, totals and the archived name.
- JSON shape: `{archive:{change,archivedAs,path,specsUpdated,totals?},root}`; `totals` is omitted for `--skip-specs`.
- Delta failures abort before any write; the change directory remains active.

Repository tests: `archive_applies_deltas_and_moves_the_change`, `archive_aborts_without_writing_on_bad_delta`, `archive_skip_specs_and_confirmation_error`.

## Limits (remaining S3)

- Root lock, durable `.pentapro/archive/` journal/backups, per-target hashes and `archive recover` are **not yet implemented**; the current unit stages all spec contents in memory before writing and reports failures, but is not crash-recoverable across the multi-file write plus move.
- Proposal warnings cover the `Why` length rule only; other oracle warnings were not exercised.
- Archive collision, capability retirement/empty-main-spec edge cases and `RENAMED` reference updates beyond the heading were not exercised.

## Lock, durable journal and recovery (continued)

- Exclusive `.pentapro-engine.lock` using the accepted I6 create-exclusive semantics; a concurrent archive fails with `Operation lock exists: <path> (inspect before recovery)` before writing anything.
- Project-contained journal `.pentapro/archive/<transaction>/journal.json` plus `staged/` bytes and `backup/` pre-images, written and fsynced before the first target write. Per target it records pre-state (`absent`/`file`), before/after SHA-256, staged and backup locators; it also records the change move.
- Specs are published with temp-file + fsync + rename. Success removes the transaction directory (and empty `.pentapro` parents); failure preserves it.
- `pentapro archive recover --transaction <id> --action rollback|complete [--json]` resolves the journal from the selected root, requires the same root, verifies current hashes, restores backups or staged bytes, deletes transaction-created files, and moves the change back/forward. It never runs automatically and refuses mismatched trees.
- Stale lock: a crash leaves the lock; recovery refuses until the operator confirms no writer and removes the stale file (documented manual step), matching the accepted I6 lock semantics.

Failure-injection evidence (test hook `PENTAPRO_ARCHIVE_TEST_CRASH`):

| Stage | Observed after crash | Rollback | Complete |
| --- | --- | --- | --- |
| after journal | no spec write, change active | journal `rolled-back`, no data change | n/a |
| after specs | new spec written, change active | original spec restored | change archived, new spec kept |
| after move | new spec written, change archived | change moved back and spec restored | state `completed`, no-op |

Integration tests: `archive_crash_after_specs_recover_rollback_and_complete`, `archive_refuses_a_concurrent_lock`. The 13 oracle archive cases still match byte-for-byte; `.pentapro/` and the lock are Engine-owned artifacts excluded from oracle tree comparison.

Limits: no multi-file or power-loss atomicity; the journal is not tamper-evident; stale-lock removal is manual; crash-injection is process-exit based, not a real power loss.
