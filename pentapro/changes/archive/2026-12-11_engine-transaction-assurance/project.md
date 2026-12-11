# PROJECT — design of I12 transaction assurance

## Architecture

No new command family, journal shape or output schema. The increment hardens existing modules:

- `src/platform.rs`: add `open_read_nofollow` (Unix `O_NOFOLLOW | O_NONBLOCK`, Windows `FILE_FLAG_OPEN_REPARSE_POINT`), `file_identity` (Unix `dev`/`ino`; Windows volume serial/file index from the existing handle query) and `sync_dir` (Unix directory `sync_all`; non-Unix no-op with a documented limit). Reuse `single_link_file` for opened handles.
- `src/closeout/mod.rs`: add the transaction-file reader (`read_transaction_file`), make `read_managed` use it, add durable parent sync to `atomic_write_bytes`, and add deterministic publication primitives, identity-aware cleanup and the publication state machine. Keep `read_absolute` unchanged for non-transaction inputs.
- `src/closeout/transaction.rs`: add observed-state reconciliation, no-clobber publication, durable move completion, archive directory cleanup and the full completion/rollback matrix.
- `src/closeout/archive.rs` and `src/closeout/consolidation.rs`: call the shared move-completion and publication paths; keep the accepted approval/plan/effect-chain checks unchanged.
- `src/setup.rs`: add `single_link_path` to `managed_target`, use the transaction-file reader for target/journal/staged/backup/authorization reads, and apply the same publication and reconciliation rules to `create` and `ensure_lines`.
- `src/tx_fault.rs` (or an equivalent private module): debug-only crash seam keyed by `PENTAPRO_TX_TEST_CRASH`.
- Tests: new matrices in `test/closeout.rs` and `test/i8.rs`, unit tests for publication/read/identity helpers, and Windows-target coverage where the platform permits symlink creation.

The accepted I7 journal (`closeout/transactions/<tx>/journal.json`) and setup journal remain strict v1 records with the same fields. I12 adds no journal field, status or action kind.

## Baseline gaps addressed

1. **Unattributed effect.** `transaction::apply_one` publishes a target and then saves `applied=true`. A crash between those steps leaves a target whose hash equals `after` while the journal says `applied=false`. `recover complete` currently re-runs the precondition and fails with `baseline_changed`/`transaction_conflict`; rollback behavior is not consistently derived from the observed hash. The same ordering exists in `setup::apply_actions`.
2. **Move source completion.** `transaction::recover complete` applies targets, verifies links and finishes without removing move sources or cleaning empty archive directories; only the normal archive path does either.
3. **Destructive setup completion.** `setup::apply_actions` for `ensure_lines` recomputes content from the current target and publishes before the final hash verification. An external change can be overwritten and only then reported as a mismatch.
4. **Check-then-write creation.** On Unix `fs::rename` replaces an existing destination. An `add`/`create`/`move` target that appears after the precondition check can be overwritten.
5. **Path-then-read.** `managed_file`/`managed_target` validate metadata and then `fs::read` re-opens by path. A swapped symlink or FIFO can bypass the check or block; setup target reads also omit the hard-link guard and `MAX_FILE`.
6. **No directory sync.** `atomic_write_bytes` and `run_state::atomic_write` fsync the temp file but not the parent directory, so a reported rename/removal is not durable against power loss on Unix.

## Publication contract

Publication helpers live in `closeout` and are used by closeout and setup targets.

### Temp path and identity

- For transaction/plan ID `tx` and publication index `i`, the temp name is `.pentapro-tx-<H>.tmp` in the target's parent directory, where `H` is the first 16 lowercase hex characters of `sha256(tx + ":" + i)`. `i` is the index used to create the staged/backup copy: for closeout, the numeric stem of the journal file's `staged` path (`staged/000.bin`, `staged/1000.bin` for the first move, and so on); for setup, the zero-based position in the `actions` array. Recovery derives `i` from the existing journal, so the temp name is reproducible without a schema field.
- `file_identity(file)` returns the platform's stable identity: `(dev, ino)` on Unix and `(volume serial, file index)` on Windows. `same_file` compares identities. This is required to recognize the two-link state without trusting a path.

### New target (`add`, archive `move` target, setup `create`)

State machine for one file:

| State | Temp | Target | Action |
| --- | --- | --- | --- |
| before | absent | absent | create temp |
| temp written | nlink 1, bytes `after` | absent | link |
| linked | nlink 2, same inode as target, bytes `after` | nlink 2, same inode | remove temp |
| published | absent | nlink 1, bytes `after` | journal `applied` |
| interrupted before link | nlink 1 | absent | recovery removes temp |
| interrupted after link | nlink 2 | nlink 2, same inode | recovery removes temp |
| target appeared externally | absent or nlink 1 | different identity or bytes | conflict, never overwrite |

Operations:

- **Cleanup** (always before publication, reconciliation or rollback): if the temp is absent, continue. Open it with `read_publication_file`. Require bytes hashing to `after`. If the temp has `nlink == 1`, it is not linked: remove it, sync the parent and continue regardless of the target's current state; the action-specific recovery then decides whether the target is before, after, absent or external. If the temp has `nlink == 2`, open the target with `read_publication_file`, require the target to be a regular file with the same identity and bytes `after`, then remove the temp and sync the parent. Any other state is `transaction_conflict` or `unsafe_path` and is left untouched for inspection. This rule is action-aware by construction: replace temps are normally `nlink == 1` with the target still present at `before`, while new-target temps can be `nlink == 1` before the link or `nlink == 2` after it.
- **Publish:** create the temp with `create_new` after cleanup and the intended target mode (so `hard_link` publishes that mode; the default for an absent target remains `0o644`). If `create_new` returns `AlreadyExists`, return `transaction_conflict` without touching the existing path. Write, `sync_all`, `fs::hard_link(temp, target)`, open the target with `read_publication_file`, `sync_all` the target handle, remove the temp, then sync the parent. `AlreadyExists` from `hard_link` means a concurrent creator won: remove the temp, return `transaction_conflict` and leave the external target untouched. Other errors remove the temp and return `io_error`.
- **Setup `create` precedence (I8 preserved):** before calling `publish_new`, read the target if present. A target whose bytes already equal `after` is `skipped` with `created=false`; any other existing target is `conflict`; only an absent target reaches `publish_new`. `publish_new` itself always refuses any existing target; its conflict covers a target that appears between the setup pre-check and the link.
- A filesystem without hard-link support fails closed with `io_error` (message names the unsupported operation). There is no overwriting-rename fallback. The operator remedy is a supported filesystem or a new plan.

### Existing target (`modify`, `update`, setup `ensure_lines`)

- Run the same action-aware temp cleanup first. A stale temp with `after` bytes is removed whether it is `nlink == 1` with the target still at `before`/absent (crash before `rename`) or `nlink == 2` with the same-identity target (a leftover new-target state); a different temp is refused and left for inspection.
- Re-read and hash the target immediately before publication, after any staged-copy read, and require the recorded `before` hash. The residual window between this check and `rename` is documented; I12 does not claim race-free replacement.
- Write the deterministic temp with `create_new` (after cleanup; `AlreadyExists` is `transaction_conflict`), `sync_all`, fault stage `after-temp`, `fs::rename(temp, target)`, then sync the parent. A failure removes the temp. Recovery reconciles by hash instead of trusting the journal bit.
- Setup `ensure_lines` chooses the publication family from the journal: `backup == null` means the target did not exist at planning, so it uses the new-target no-clobber path; `backup != null` means the target existed, so it uses the replace path. This preserves I8 idempotency without overwriting a concurrent creator.

### Removal

- Remove a target or move source only after re-reading it through the transaction reader and matching the recorded `after` (target) or `before` (source) hash. A hard-linked or non-regular removal candidate is refused as `unsafe_path`.
- Sync the parent directory after the removal.

## Read contract

`platform::open_read_nofollow(path)` is a new helper; the existing `PlatformOpenOptions::nofollow()` used by `events.rs` keeps its current semantics (no `O_NONBLOCK`) and is not changed.

- Unix: `OpenOptions::read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)`.
- Windows: `OpenOptions::read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)`, matching the existing link-query open so a read handle does not block a concurrent temp removal/replacement.

`file_identity(file)` is a new handle-based helper (`dev`/`ino` on Unix; volume serial/file index on Windows). It does not replace or change the existing `platform::same_file(&Metadata)` helper used by `events.rs`, whose Windows comparison remains a separate, weaker check.

`closeout::read_transaction_file(path, label)` then:

1. Takes `File::metadata()` from the handle (no second path lookup).
2. Requires a regular file, rejects a reparse point on Windows, and requires a single link through `platform::single_link_file`.
3. Enforces `MAX_FILE` before and after reading; reads from the same handle.
4. Maps a symlink open failure (`ELOOP`) or a failed handle check to `unsafe_path`; a missing file to the caller's existing code; other errors to `io_error`.

`read_transaction_file` is the normal single-link reader. Publication cleanup uses a distinct `read_publication_file(path)`:

1. Opens with the same no-follow/nonblocking flags.
2. Takes metadata from the handle, requires a regular file, enforces `MAX_FILE`, and reads the bytes.
3. Returns `(bytes, file_identity, nlink)` and accepts `nlink == 1` or `nlink == 2`; any other link count is `unsafe_path`. This reader is only for Engine publication temps and the same-inode target during two-link repair; it never replaces the normal transaction reader.
4. For `nlink == 2`, the caller must open the target with the same helper and require the new handle-based identity to match plus target bytes `after` before removing the temp.

`read_managed` keeps `safe_join` plus the parent-component check, then uses the transaction reader and preserves its current missing-file code (`invalid_content`). `read_transaction_file` is used for closeout/setup journal, staged, backup and target files. The original setup `--authorization` input keeps `load_authorization`/`read_absolute` behavior; `build_journal` copies it with the existing raw `fs::read(auth_path)` as best-effort evidence, and recovery never reads that copy. `read_absolute` keeps its current metadata-then-read behavior for general plan, lessons, metrics and other non-transaction inputs; I12 does not newly refuse hard-linked general inputs. `managed_file`/`managed_target` stay for callers that need a validated path; `managed_target` also gains `single_link_path`, so setup plan validation and transaction paths share the hard-link refusal for the target. The parent-directory swap race remains and is stated as a limit.

## Recovery contract

### Publication cleanup

Every closeout completion/rollback and every setup completion/rollback starts with the publication cleanup in [the publication contract](#publication-contract). Cleanup runs before reconciliation, hash observation and link verification so a two-link target is repaired to the single-link invariant first. The closeout and setup fault stages `after-link` and `after-temp` exist specifically to test this order.

### Closeout reconciliation (completion only)

`transaction::reconcile` inspects every file, including files already marked `applied`:

| Observed target | Journal bit | Action family | Result |
| --- | --- | --- | --- |
| missing | false | `add` | not applied; completion publishes |
| missing | false | `move` | conflict if the source is also missing; otherwise not applied |
| missing | false | `modify`/`update` | `transaction_conflict`; a recorded pre-state target cannot simply vanish |
| missing | true | any | `baseline_changed`; a claimed effect disappeared |
| hash `after` | false | any | mark `applied=true`, save the journal, continue |
| hash `after` | true | any | consistent; continue |
| hash `before` | false | `modify`/`update` | not applied |
| hash `before` | true | any | `baseline_changed`; a claimed effect was externally reverted |
| any other hash | any | any | `baseline_changed`; no write |

`recover complete` then: cleanup, `begin`, reconcile, **ensure each planned target parent exists with `create_dir_safe`** (including the archive destination and a consolidation `add` parent that the normal path did not create), `apply_remaining`, `verify_target_links`, `complete_moves`, remove empty directories under the source change directory (`pentapro/changes/<journal.change_id>`) when `kind == "archive"`, `finish`. This mirrors the normal archive path's `create_dir_safe` calls and `remove_empty_dirs(change_dir)`; the rollback helper `remove_empty_destination` that cleans target parents is separate. `complete_moves` verifies each move target is `after`, removes the source only when it still hashes `before`, tolerates an already absent source, syncs the source directory, and returns `baseline_changed` (leaving the journal non-terminal) when the source exists with any other hash. `finish` keeps its final hash verification.

The normal archive and consolidation paths also ensure each target parent exists with `create_dir_safe` before publication (in addition to the archive destination), so the normal and recovery paths share the same parent-creation rule. A crash at `after-journal` (journal `staged`, before `begin`) or `after-begin` (before parent creation) is therefore recoverable by completion.

### Closeout rollback

Rollback also starts with cleanup and derives every decision from the observed hash:

- `add`: absent → no-op; `after` → remove; anything else → `transaction_conflict` without modifying.
- `move`: target absent or `after`; remove only `after`. Source present must hash `before` (no-op) or be restored from backup if absent; any other source state conflicts. Both target and source absent is allowed: the backup restores the source, which is the pre-state.
- `modify`/`update`: `before` → no-op; `after` → restore the backup; absent → restore the backup when a before-state existed; any other hash → `transaction_conflict` without modifying.
- Mark `applied=false` and save the journal after each file (fault stage `after-rollback-<index>`) so an interrupted rollback is idempotent; set `rolled_back` only after the loop.

### Setup reconciliation

`setup::apply_actions` and `setup::recover` use observed hashes for the current content **and the journal's recorded `state`/`created` fields to distinguish a skip from an unrecorded write**. `setup recover complete` is a re-verification, not an early no-op: a complete journal re-runs the idempotent checks, and drift makes the recovery fail rather than silently returning success. The "second recovery is idempotent" claim means an unchanged target set converges to the same terminal state; it does not promise an unconditional success when a declared target changed.

- `create`: target absent → publish-new; present with `after`:
  - `state == "skipped"` → leave it skipped (a pre-existing identical file; I8 rule preserved);
  - `state == "applied"` → leave it applied;
  - `state == "pending"` with `created == true` → this is an unrecorded Engine write in the crash window: set `state="applied"`, keep `created=true`, save and continue;
  - `state == "pending"` with `created == false` → the plan found a pre-existing identical target and the skip decision was not yet journaled: set `state="skipped"`, save and continue. It is never converted into an Engine write.
  present with any other hash → `conflict` before writing. `build_journal` records `created=true` when the target was absent at planning and `created=false` when an identical target already existed, so the pending crash window is disambiguated by the existing field.
- `ensure_lines`: read the current target through the transaction reader; if it exists with a hash other than `before` or `after` → `conflict` before writing. **State precedence:** if `state` is `skipped` or `applied`, leave the action unchanged first, including the legal `before == after` satisfied case; only a `pending`/failed action proceeds to the hash rules. For an actionable action: `before` → apply; `after` with `state == "pending"` → record `state="applied"` (the plan-created flag is already `created = (backup == null)`), save and continue. Absence with `backup != null` is `conflict` for completion (a recorded pre-state target vanished); absence with `backup == null` is not applied. Publication uses the new-target path when `backup == null` (the file did not exist at planning) and the replace path when `backup != null`; `before == sha256(empty)` is not used to infer absence because an empty existing file has the same hash, so `backup` presence is authoritative.
- Rollback uses the recorded state first, then observed bytes:
  - `create` with `state == "skipped"` → no-op; never delete a file the journal recorded as pre-existing/identical.
  - `create` with `state == "applied"` → remove an `after` target, tolerate absence, refuse any other hash. `created=false` with `applied` is inconsistent → `conflict`.
  - `create` with `state == "pending"` and `created == false` → no-op (pre-existing skip); with `created == true` → absent is a no-op, `after` is an unrecorded Engine write (I12-D-11) and is removed, any other hash conflicts.
  - `ensure_lines` with `state == "skipped"` → no-op; never rewrite or delete a pre-existing/identical target.
  - `ensure_lines` with `state == "applied"` → `before` is already pre-state (no-op); `after` restores the backup when `backup != null` or removes the file when `backup == null`; absence restores the backup when `backup != null`, otherwise no-op; any other hash conflicts.
  - `ensure_lines` with `state == "pending"` → `before` no-op; `after` is an unrecorded Engine write: restore the backup when `backup != null`, remove when `backup == null`; absence restores the backup when `backup != null`, otherwise no-op; any other hash conflicts.
  - Save after each action (fault stage `after-rollback-<index>`, journal file/action index) so an interrupted rollback is idempotent. A `before-state-<index>` stage covers the decision-to-journal window.
- `apply_actions` ensures each target parent exists with `create_dir_safe` before publication, including `ensure_lines` targets, so a plan that creates a nested file is recoverable.

No new action state is introduced. The journal's `state` and `created` fields remain authoritative for skip-vs-write; observed bytes repair a stale content view but never convert a recorded skip into a write.

## Durability contract

- `atomic_write_bytes`: write temp, `sync_all`, `rename`, `sync_dir(parent)`.
- `run_state::atomic_write`: same ordering for `run.json`, events and other state files.
- `publish_*`: temp `sync_all` before publication; for a hard link, `sync_all` the target handle after the link; parent `sync_dir` after publication.
- Removals: parent `sync_dir` after `remove_file`.
- `sync_dir` on Unix opens the directory and calls `sync_all`; `InvalidInput`/`Unsupported` is tolerated as an unsupported filesystem and documented, other errors return `io_error`. On non-Unix it is a no-op; no Windows directory-entry durability claim is made. `File::sync_all` is `fsync`, not macOS `F_FULLFSYNC`; APFS is therefore reasoned from `fsync` ordering, not tested against a power cut.
- Ordering is always journal-before-effect and effect-before-`applied`/`complete`. A multi-file transaction is recoverable but not atomic.

## Fault seam

`src/tx_fault.rs`:

```text
crash(stage):
  debug build only; if PENTAPRO_TX_TEST_CRASH == stage, process::exit(70)
  release build: no-op
```

Closeout stages: `after-journal` (journal created in `staged` state, before `begin`), `after-begin` (after `begin`, before parent creation), `before-publish-<index>` (after preconditions and staged verification, before cleanup/temp creation), `after-temp-<index>` (temp written and synced, before link/rename), `after-link-<index>` (after `hard_link`, before target sync/temp removal), `after-publish-<index>` (after publication, temp removal and parent sync), `after-applied-<index>`, `after-source-remove-<index>` (after source removal and its parent sync), `after-rollback-<index>` (after the per-file journal save; index is the journal file index), `before-finish`.

Setup stages: `after-journal`, `before-write-<index>` (after idempotency/precondition checks, before cleanup/temp creation), `after-temp-<index>`, `after-link-<index>` (new-target publication: `create`, and `ensure_lines` with `backup == null`), `after-write-<index>` (after publication), `before-state-<index>` (after the effect or skip decision, before the journal state save), `after-state-<index>`, `after-rollback-<index>` (after the per-action journal save; index is the action index), `before-finish`.

`process::exit` deliberately skips `Drop`, leaving the lock, journal and any temp exactly as a crash would. Tests remove the stale lock themselves, matching the accepted operator procedure. The crash matrices run in the debug test profile (`cargo test --locked`); a release build has no effective exit-70 path because the seam is gated by `#[cfg(debug_assertions)]` (the empty branch is not an active crash path). The accepted compat `PENTAPRO_ARCHIVE_TEST_CRASH` hook is not changed and is out of I12 scope.

## Decisions

- **I12-D-01** — Crash reconciliation uses observed target hashes against the journal's `before`/`after`; no journal field, status or action state is added.
- **I12-D-02** — New targets publish through a deterministic temp plus atomic `hard_link`; existing targets publish through temp plus `rename`. New-target publication never overwrites; a hard-link-unsupported filesystem fails closed with `io_error`.
- **I12-D-03** — The publication state machine distinguishes temp-written (nlink 1), linked (nlink 2, same inode), published (nlink 1 target, no temp) and external interference. An identity-aware cleanup runs before reconciliation, link verification and rollback.
- **I12-D-04** — Managed transaction reads open once with no-follow/nonblocking semantics and verify the handle; `read_absolute` for general inputs is unchanged, and setup target reads adopt the hardened reader.
- **I12-D-05** — Parent-directory sync is added to publication, journal writes and removals; Unix is claimed, non-Unix is best-effort/no-op and documented.
- **I12-D-06** — A debug-only `PENTAPRO_TX_TEST_CRASH` seam provides named boundaries; release builds contain no new crash path.
- **I12-D-07** — `recover complete` owns move source removal and archive empty-directory cleanup; rollback and completion are idempotent and derive from observed bytes.
- **I12-D-08** — Setup `create` checks an observed `after` target and preserves the recorded `skipped` state; a pending `after` target from the crash window is recorded as `applied`/`created=true`, not `skipped`. Setup `recover complete` checks `before` before rewriting `ensure_lines`.
- **I12-D-09** — No multi-file atomicity or empirical power-loss claim; no stale-lock detection (I7-TX-03); no new CLI/schema/dependency.
- **I12-D-10** — The compat OpenSpec archive transaction and its crash hook are out of scope.
- **I12-D-11** — For crash recovery, an observed `after` target is treated as the Engine's effect only when the journal does not record it as `skipped`. A recorded `skipped` target is pre-existing and is never removed or rewritten by rollback. For an unrecorded `pending` write, the planned path plus exact `after` hash is the safety argument; an external file with identical bytes that was never journaled remains a recorded residual risk.
- **I12-D-12** — Stale publication temps are Engine-owned transient artifacts removed only by explicit recovery with expected-hash and identity gating; journal/backup retention (I7-TX-08) is unchanged.
- **I12-D-13** — I12 consolidation updates the I7/I8 mechanism descriptions affected by I12. The missing I11 baseline consolidation is a separate documentation correction and is not silently folded into I12.

## Compatibility

- Accepted closeout and setup journals remain v1 and readable. A journal written before I12 has no temp names; recovery computes the deterministic temp path and finds nothing to remove. A pre-I12 **non-terminal** setup journal wrote `created=false` before recording a create write, so an old crash-window write is indistinguishable from a pre-existing skip under the plan-intent rule. Recovery still runs, but byte-exact rollback is not guaranteed for that pre-I12 window; inspect it manually. A planned skip whose target is deleted before the write has the same ambiguity and is recorded as a residual risk, not a silent guarantee.
- A target that is externally changed now fails before being overwritten instead of failing after. This is the intended safety change; operators must resolve the conflict explicitly.
- `add`/`create` on a filesystem without hard links now fails closed with `io_error` instead of relying on an overwriting rename. This is an explicit compatibility limit.
- Setup `create` keeps its accepted identical-target `skipped` behavior; closeout `add` still conflicts on any existing target in normal apply, while crash recovery treats an observed `after` target as the Engine's effect under I12-D-11.
- Initialization/general input reads (`read_absolute` callers outside transactions) keep their previous hard-link behavior; only transaction files and setup targets gain the handle guard. The original setup `--authorization` input keeps `load_authorization`/`read_absolute` behavior; the journal copy is read through the transaction reader.
- `managed_target` now refuses a hard-linked target during setup plan validation as well as apply/recover; a plan that previously accepted a hard-linked target now fails `unsafe_path`.
- Missing-target rollback for a `modify`/`update` may restore from the backup instead of failing; this preserves the recorded pre-state.
- Rollback removes target parent directories that the transaction left empty, including a pre-existing empty parent of a consolidation `add`; the directory itself is not restored. Completion and rollback remove only empty directories, never non-empty ones.
- No CLI, output, schema or facade change. The OpenSpec parity ledger is untouched.
- A crashed Engine can leave an untracked `.pentapro-tx-*.tmp` in a target directory; it is visible to `git ls-files --others` until recovery removes it. Recovery is the only supported retry path; no automatic cleanup occurs outside an explicit recovery action. Pre-existing `.i7-*` temps from `atomic_write_bytes` are outside this repair path and are not newly cleaned.

## Risks

- The crash matrix is broad; a missed boundary or a test that passes without the intended effect would give false assurance. Every stage must assert an observable post-crash state and both recovery directions.
- The two-link state is the highest-risk part: cleanup must accept the same-inode two-link temp while the normal reader stays single-link. A missed identity check could remove the wrong file or leave an unrecoverable target.
- The deterministic temp name is derived from a transaction/plan ID and publication index; a user file at that path with exactly the `after` bytes and a matching link/identity state is indistinguishable from an Engine temp and may be removed. This is the same residual risk as an external file with identical target bytes; the hash/identity gate prevents blind deletion of different content. A closeout transaction ID and a setup plan ID can also collide in the same parent because the formula has no kind component; `create_new` fails closed, and explicit recovery is required.
- Hard links require a supporting filesystem; CI covers ext4, APFS and NTFS only. A simulated unsupported-hard-link path may remain unavailable and must be recorded honestly.
- Directory sync can fail on unusual filesystems; the error policy must be explicit and tested where practical. macOS `F_FULLFSYNC` is not used.
- The debug-only seam must not leak into release behavior; source review and a release-build check are required.
- Windows symlink creation may require privilege; the affected read test must record a fallback or mark the Windows row unavailable without weakening the Unix evidence.
- An external file with exactly the planned bytes is indistinguishable from an unrecorded Engine write; completion accepts it and rollback may remove it. The residual risk is recorded in PRODUCT.
