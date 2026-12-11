# I12 implementation evidence

Snapshot: `main` at `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12
working-tree changes. No commit or push was performed by the implementation
step.

## Implemented surfaces

- `src/platform.rs`: `open_read_nofollow` (`O_NOFOLLOW | O_NONBLOCK` on Unix;
  reparse-point flag plus share read/write/delete on Windows), handle-based
  `file_identity`, `link_count_file`, `is_reparse_file`, and Unix `sync_dir`.
  The existing `same_file(&Metadata)` and `nofollow()` helpers are unchanged.
- `src/closeout/mod.rs`: `read_transaction_file`, `read_publication_file`,
  durable `atomic_write_bytes`, deterministic `publication_temp`,
  `cleanup_publication_temp`, `publish_new`, `publish_replace`,
  `remove_file_durable`, and unit tests for no-clobber, two-link repair,
  replacement/mode, stale-temp mismatch, symlink/hard-link/FIFO/size reads, and
  temp-name derivation; the foreign-identity mismatch case also asserts the
  foreign target bytes remain intact.
- `src/closeout/transaction.rs`: staged-index-derived publication index,
  parent creation, publication through the new primitives, observed-hash
  reconciliation (including applied files), completion move/empty-directory
  cleanup, state-aware rollback, durable removals, and the `after-journal`,
  `after-begin`, `after-publish`, `after-applied`, `after-source-remove`,
  `after-rollback` and `before-finish` seams.
- `src/closeout/archive.rs`: normal archive completion now uses
  `complete_moves` and records `after-journal`.
- `src/closeout/consolidation.rs`: records `after-journal`; parent creation is
  shared through `apply_one`.
- `src/setup.rs`: `managed_target` single-link guard; `read_target` uses the
  transaction reader; `build_journal` records plan-created intent in `created`;
  `apply_actions` cleanup, preconditions, no-clobber/replace publication and
  state-first skip handling; rollback uses recorded state plus observed hashes;
  `verify_completed` uses the transaction reader; `after-journal`,
  `before-write`, `after-temp`, `after-link`, `after-write`, `before-state`,
  `after-state`, `after-rollback` and `before-finish` seams.
- `src/tx_fault.rs`: debug-only `PENTAPRO_TX_TEST_CRASH` exit-70 seam; release
  builds have no effective crash path.
- `src/run_state.rs`: parent directory sync after atomic state writes.

## Tests added

`test/closeout.rs` (new tests are Unix-gated; the file still compiles on
Windows):

- `closeout_crash_boundaries_converge_for_modify` — `after-journal`,
  `before-publish-0`, `after-temp-0`, `after-publish-0`, `after-applied-0`,
  `before-finish`; complete and rollback; exact bytes; single link; non-default
  `0o600` mode preserved (not a `0o644` fallback); no temp; idempotent.
- `closeout_add_crash_and_nested_parent_converge` — transform add at
  `after-journal`, `before-publish`, `after-temp`, `after-link`,
  `after-publish`, `after-applied`, `before-finish`; two-link repair; nested
  parent creation; idempotent second complete.
- `closeout_archive_crash_boundaries_converge` — archive moves at
  `after-journal`, `after-temp-1000`, `after-link-1000`, `after-publish-1000`,
  `after-applied-1000`, `after-source-remove-1000`, `before-finish`;
  complete/rollback; source/target/empty-directory assertions.
- `closeout_interrupted_rollback_is_idempotent` — two-file
  `after-rollback-1`, then a second rollback that completes the remaining file.
- `closeout_multi_file_crash_converges` — modify + add, crash after the first
  applied file; asserts the pre-recovery state (first file at `after`, second
  absent, journal `applying`), then complete and rollback with terminal status
  and a second idempotent recovery in each direction.
- `closeout_recovery_refuses_third_state_and_applied_changes` — external
  target after `after-applied-0`; complete `baseline_changed`, rollback
  `transaction_conflict`, bytes preserved.
- `closeout_move_source_third_state_is_refused` — move source changed after
  target publication; both actions refused without destroying the target or
  source.
- `closeout_archive_recovery_after_begin_creates_destination` — recovery from
  `after-journal` with a crash at `after-begin` creates the archive destination
  and parents, then completes.

`test/i8.rs` (Unix-gated):

- `setup_crash_boundaries_converge` — create plus existing/absent
  `ensure_lines`; every apply stage (`after-journal`, `before-write`,
  `after-temp`, `after-link`, `after-write`, `before-state`, `after-state`,
  `before-finish`); complete/rollback; no temp; idempotent.
- `setup_skipped_pre_existing_create_survives_rollback` — pre-existing
  identical create, crash before the skip state is journaled, rollback
  preserves the file.
- `setup_completion_refuses_external_change_and_missing_pre_state` — external
  ensure target and deleted pre-state both return `conflict` without writing.
- `setup_satisfied_ensure_lines_stays_skipped_after_completion` — `before ==
  after` stays `skipped` and byte-identical.
- `setup_plan_refuses_hard_linked_target` — hard-linked setup target returns
  `unsafe_path`.
- `setup_recovery_refuses_hard_linked_or_symlinked_journal` — setup journal
  hard link and symlink both return `unsafe_path`.
- `setup_recovery_refuses_hard_linked_or_oversized_target` — recovery refuses a
  hard-linked target (`unsafe_path`) and a 128 MiB + 1 sparse target
  (`invalid_content`) without altering either file.
- `setup_apply_refuses_hard_linked_or_oversized_target` — the apply entry point
  refuses the same hard-linked and oversized target states before any target
  write; transaction staging artifacts may already exist, but no journal is
  created.
- `setup_pre_existing_create_completion_records_skipped` — a pre-existing
  identical create is journaled `skipped` after completion.
- `setup_absent_ensure_refuses_concurrent_empty_file` — an empty external
  `.gitattributes` created after the journal is refused with `conflict`.
- `setup_interrupted_rollback_is_idempotent` — two-file setup rollback with
  `after-rollback-2`, then a second rollback.
- `setup_journaled_skipped_create_survives_rollback` — a saved `skipped`
  create is preserved by rollback.

## Commands actually executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo check --tests --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| `cargo test --locked` | exit 0; 678 passed, 0 failed, 0 ignored (221 unit; closeout 43; i8 41) |
| `cargo test --locked --test closeout` | 43 passed, 0 failed |
| `cargo test --locked --test i8` | 41 passed, 0 failed |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; ledger matched |
| `bash scripts/verify.sh` | exit 0; 762 Markdown, 2517 links/anchors, 27 version checks, 0 issues; 20 evaluation cases; 223 Python tests OK with 1 skip; Node 27 + 4 passed |
| `python3 scripts/validate_collection.py` | exit 0; 0 issues |

## Durability checklist (source inspection)

- `closeout::publish_*` writes the temp, `sync_all`, publishes, syncs the
  target handle on Unix after `hard_link`, removes the temp and syncs the
  parent.
- `closeout::atomic_write_bytes` and `run_state::atomic_write` sync the temp,
  rename and sync the parent; `InvalidInput`/`Unsupported` are treated as an
  unsupported-directory-sync limit.
- `remove_file_durable` removes and syncs the parent.
- Journal `applied`/`complete` is saved only after the effect.
- `sync_dir` is Unix `fsync`; it is not `F_FULLFSYNC`, and no Windows
  directory-entry or power-cut experiment is claimed.

## Limits

- No power-loss experiment; durability is reasoned from synced ordering.
- Windows closeout/two-link and setup crash matrices are not executed by this
  local run; Windows target compile/clippy passed. CI is required before a
  Windows runtime claim.
- The unsupported-hard-link filesystem path is not simulated; it fails closed
  with `io_error` and is documented.
- The parent-directory symlink race and the check-to-rename/remove/restore
  windows remain; the contract records them.
- A pre-I12 non-terminal setup journal can contain a crash-window create with
  `created=false`; byte-exact rollback for that old window is not guaranteed.
- `setup recover complete` re-verifies a complete journal rather than returning
  an unconditional no-op.
