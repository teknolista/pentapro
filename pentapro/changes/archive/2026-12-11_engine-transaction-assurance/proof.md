# PROOF — evidence and gates

## Gates

| Gate | Scope | Meaning | State |
| --- | --- | --- | --- |
| I12-SPEC | Contract | Five pillars and the behavior/oracle matrix are reviewable and cover I12; no implementation before PASS | Passed — `i12-spec-04` PASS WITH NOTES; ten notes applied as wording/test clarifications without normative change; see `docs/agents/runs/engine-transaction-assurance/spec-review-i12.md` |
| I12-CLOSE | Recovery | Every closeout journal/publication boundary converges under `complete` and `rollback`, including multi-file state, two-link repair and rollback interruption | Passed locally — crash matrices in `test/closeout.rs` with pre-crash state (including the multi-file first-file-applied/second-file-absent/`applying` state), terminal status, exact bytes and a second recovery; see `implementation-evidence.md` |
| I12-MOVE | Recovery | Archive move targets/source removals and empty-directory cleanup converge and are idempotent | Passed locally — archive crash matrix asserts planned target bytes, source removal/restore and empty-directory cleanup in both directions |
| I12-SETUP | Recovery | Setup `create`/`ensure_lines` converge in both directions; identical creates stay idempotent; external changes are refused before write | Passed locally — `setup_crash_boundaries_converge` plus skip-preservation, refusal and interrupted-rollback tests |
| I12-PUB | Safety | New targets are no-clobber; two-link and replace temp states are repaired only on expected bytes/identity; replacement is preconditioned | Passed locally — `src/closeout/mod.rs` unit tests and the `after-link`/`after-temp` crash stages |
| I12-READ | Safety | Closeout and setup transaction reads open once, reject symlink/hard-link/FIFO and enforce the size bound | Passed locally (Unix) — symlink, hard-link, FIFO and sparse-size refusal units; the Windows reparse row stays platform-gated |
| I12-DUR | Durability | Journal-before-effect and effect-before-claim ordering with parent-directory sync on Unix | Passed by source inspection — `sync_dir` ordering checklist in `implementation-evidence.md`; no power-loss experiment |
| I12-REG | Regression | No CLI/schema/dependency/facade change; full suite and strict parity pass | Passed locally — fmt, Linux and Windows-target clippy, `cargo test --locked`, strict parity and `scripts/verify.sh` |
| I12-ACCEPT | Acceptance | Explicit developer result approval covering consolidation, archive, commit and normal push | Passed — 2026-12-11; the CI gate was recorded as a declared deviation at acceptance and passed after publication |
| I12-VERIFY | Acceptance | Independent verifier report on the implemented snapshot | Passed — `i12-verify-07` (PASS WITH NON-BLOCKING) on `source 7826e4d4`; report `verify-i12-07.md`; round 6 preceded it on `94c2b965` |
| I12-REVIEW | Acceptance | Independent reviewer report on the implemented snapshot | Passed — `i12-review-07` (PASS WITH NON-BLOCKING) on `source 7826e4d4`; report `review-i12-07.md`; round 6 preceded it on `94c2b965` |
| I12-CI | Portability | CI green on Linux, macOS and Windows; Windows-specific rows executed or explicitly unavailable | Passed — runs 48780891534 (rust, macOS, Windows) and 48780891443 on `e8babd2`; the final head `4625ebb` also passed. Unix-gated crash/read matrices remain Unix evidence |

## Test plan

### Closeout crash matrix (`test/closeout.rs`, new tests Unix-gated)

`test/closeout.rs` is compiled on Windows today; only the new crash-matrix tests are `#[cfg(unix)]`, so existing Windows closeout coverage is preserved. The two-link `after-link` case is Unix evidence; Windows closeout/two-link rows are unavailable unless a Windows journey is added.

Use a helper that runs the binary with `PENTAPRO_TX_TEST_CRASH`, asserts exit 70, removes `.run.lock`, and then performs exactly one recovery action. Most cases assert the observable post-crash state before recovery so a hook that fires too early cannot pass; the multi-file case also asserts its pre-recovery state (first file applied, second absent, journal `applying`) in both directions.

1. **Consolidation, modify and add.** Stages: `after-journal` (before `begin`), `after-begin` (before parent creation; use a target with a genuinely missing nested parent such as `pentapro/product/nested/new.md`), `before-publish-0`, `after-temp-0`, `after-publish-0`, `after-applied-0`, `before-finish`. For each stage, one fixture runs `recover complete` and asserts the planned bytes, parent creation when the crash prevented it, `complete` status, no stale publication temp, a single-link target, the intended non-default mode (`0o600` so preservation cannot be confused with a `0o644` default) and an idempotent second complete; a second fixture runs `recover rollback` and asserts the original bytes and `0o600` mode (or absent target for `add`), `rolled_back` status and an idempotent second rollback.
2. **Two-link repair.** The stage `after-link-0` exits after `hard_link` but before temp removal. Assert the target and temp share an inode with `nlink == 2`; `recover complete` removes the temp, leaves a single-link target with `after` bytes and finishes; `recover rollback` removes the temp and restores/removes the target as its action requires. A second recovery is idempotent.
3. **Replace temp crash.** `after-temp-0` exits after the temp write and before `rename` for a `modify`/`update`. Complete and rollback both remove the stale temp first; complete publishes the plan or rollback leaves the original; no temp remains.
4. **Multi-file.** At least two files, with a crash after the first file is applied; assert the pre-recovery state (first file at `after`, second file absent, journal `applying`), then that completion applies the second file and rollback restores the first, never partially reported as complete.
5. **Archive move.** Stages use the publication index derived from the staged path (the first move is `staged/1000.bin`, so index 1000): `after-journal`, `after-begin`, `before-publish-1000`, `after-temp-1000`, `after-link-1000`, `after-publish-1000`, `after-applied-1000`, `after-source-remove-1000`, `before-finish`. Completion asserts the target exists with planned bytes, the source is absent, empty directories under `pentapro/changes/<change>` are cleaned like the normal archive path, and the journal is `complete`; rollback asserts the source is restored and the target is absent. A second recovery is idempotent. The `after-begin` case must fail to publish in a naive implementation because the destination/parents do not exist; completion creates them.
6. **External change after crash.** Crash at `before-publish-0`, replace the target with different bytes, then run `recover complete`; assert `baseline_changed`/`transaction_conflict`, the external bytes and mode are intact, and the journal remains non-terminal. Restore the expected bytes, rerun complete, and assert convergence. A rollback variant uses a third-state `add`/`modify` target and asserts refusal without modification.
7. **Applied target externally reverted.** Crash at `after-applied-0` (journal `applying`, `applied=true`), change the target externally, then run `recover complete`; the applied-target reconciliation returns `baseline_changed`, not an opaque `io_error`, and does not rewrite the external bytes.
8. **Move source third state.** After the target is published, replace the source with different bytes; `recover complete` returns `baseline_changed`, does not remove the source and leaves the journal non-terminal. A rollback fixture with a third-state move source returns `transaction_conflict`, does not remove the target or source, and leaves the journal non-terminal.
9. **Interrupted rollback.** Create a non-terminal two-file transaction, run `recover rollback` with `PENTAPRO_TX_TEST_CRASH=after-rollback-1` (the first reverse step in a two-file journal), remove the lock, and run `recover rollback` again; assert the first file is undone, the remaining file is completed by the second run, both are undone exactly once and the terminal status is `rolled_back`. A separate complete fixture covers the same crash point without a rollback.

### Setup crash matrix (`test/i8.rs`, Unix)

`test/i8.rs` is Unix-gated; the setup crash matrix is therefore Unix evidence. Windows setup rows are recorded as unavailable unless a Windows journey is added.

1. A plan with one `create` and two `ensure_lines` actions: one whose target exists at planning (`backup != null`, replace family) and one whose target is absent (`backup == null`, new-target family). Apply stages: `after-journal`, `before-write-0`, `after-temp-0`, `after-link-0`, `after-write-0`, `before-state-0`, `after-state-0`, `before-write-1`, `after-temp-1`, `after-write-1`, `before-state-1`, `after-state-1`, `before-write-2`, `after-temp-2`, `after-link-2`, `after-write-2`, `before-state-2`, `after-state-2`, `before-finish`.
2. For each apply stage, `recover complete` asserts exact planned files, intended modes, no `.pentapro-tx-*.tmp`, `complete` status and an idempotent second complete; `recover rollback` asserts the pre-apply tree (created file absent, ensure-only file restored or absent as planned), no temp, `rolled_back` and an idempotent second rollback.
3. Crash at `after-write-1`, modify the `ensure_lines` target externally, then `recover complete`; assert `conflict` before any write and that the external bytes remain.
4. **Skip preservation.** A pre-existing identical `create` target (or `ensure_lines` target already at `after`) is journaled `skipped`; a later action fails or crashes, then `recover rollback` leaves the skipped file byte-identical. Crash at `before-state-0` for a pre-existing identical create (skip decision not yet journaled, `created=false`) and assert completion records `skipped` and rollback preserves it. A crash-window `create` at `after-write-0`/`after-link-0` (`created=true`) is recorded `applied` by completion, and a later failed completion rolls it back; a direct rollback from the pending crash window removes it.
5. **Skipped ensure_lines completion.** A satisfied `ensure_lines` action (`before == after`, journaled `skipped`) must remain `skipped` and byte-identical after `recover complete`; a completion that checks `before` before state would rewrite it and flip the state, so the test asserts the journal and bytes stay unchanged.
6. **Missing pre-state completion conflict.** An `ensure_lines` action with `backup != null` whose target is absent returns `conflict` from completion, does not recreate the file, and leaves the journal non-terminal.
7. **Interrupted setup rollback.** Run `recover rollback` with `PENTAPRO_TX_TEST_CRASH=after-rollback-2` (the first reverse step on the three-action plan), remove the lock, then run `recover rollback` again; assert all three actions are undone exactly once and the terminal status is `rolled_back`.
8. **Create pre-check.** Start with a pre-existing identical `create` target, run a plan whose later action fails, then assert the journal records `skipped` before any write and rollback preserves the file. Do not rely on the completed-journal early return.
9. A setup target that is a hard link or a sparse file above `MAX_FILE` is refused before write; a `backup == null` `ensure_lines` target created externally between the pre-check and publication is refused with `transaction_conflict`.

### Publication and read units (`src/closeout/mod.rs`, `src/platform.rs`)

1. `publish_new` against an existing target returns conflict, leaves the target bytes/mode unchanged and removes the temp.
2. `publish_new` against an absent target produces a single-link regular file with the planned bytes and intended mode (`0o644` default) and no temp.
3. A stale temp with matching bytes is removed before publication; a stale temp with different bytes or a different target identity is refused and left for inspection. The two-link cleanup accepts only a same-identity target.
4. `publish_replace` replaces the target, preserves the intended mode, leaves no temp, and fails without writing when the caller's `before` precondition is not met.
5. `read_transaction_file` accepts a regular single-link file below `MAX_FILE`; uses a sparse file at `MAX_FILE + 1` to prove the size refusal without writing 128 MiB; a symlink is refused without following (Unix; Windows reparse where permitted), a hard-linked file is refused, and a FIFO is refused without blocking (`#[cfg(unix)]`).
6. `managed_target` uses `single_link_path`; a hard-linked setup target is refused before any read/write.
7. `sync_dir` is exercised on a normal directory; an unsupported-directory-sync path is covered by source inspection and the documented policy.

### Durability

The proof records an implementation checklist rather than a power-loss experiment:

- journal temp `sync_all` before rename; journal parent `sync_dir` after rename;
- target temp `sync_all` before link/rename; target handle `sync_all` after `hard_link`; target parent `sync_dir` after publication;
- source/target removal parent `sync_dir`;
- `applied`/`complete` journaled only after the effect;
- `sync_dir` errors are returned except `InvalidInput`/`Unsupported`, which are documented as outside the durability claim;
- `fsync` is not `F_FULLFSYNC`; macOS/APFS power-loss behavior is reasoned, not tested.

The evidence states explicitly that no power loss was simulated and that multi-file atomicity is not claimed.

### Regression

- Existing closeout, setup, archive, consolidation, delivery, run-state, events, receipts, parity and CLI suites.
- `cargo fmt --all --check`; Linux and Windows-target clippy; Windows-target test check.
- `cargo test --locked`; `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`; `bash scripts/verify.sh`.
- Schema fixtures and a dependency diff showing no new crate and no journal/CLI field change.
- General `read_absolute` callers (plan, lessons, metrics) keep their previous hard-link behavior; a regression test or source inventory records the unchanged callers.
- CI run IDs for the three certified targets and a note of which Windows tests actually executed.

## Evidence expected

- Exact test names, commands and exit codes.
- The crash-matrix table: stage × recovery action × observed bytes/status/link count/temp presence.
- Publication/read unit output and platform scope.
- A source checklist for synced ordering with file/function locators.
- Independent verifier/reviewer reports naming the tested `HEAD` and source hash.
- CI run IDs and the Windows test log.
- A statement of every unexecuted check (power loss, unsupported filesystem, privileged Windows symlink, Windows setup matrix, Windows closeout/two-link matrix) and its remaining risk.

## Limits

This is a plan. No result above is evidence until the command or test actually runs on the named snapshot. A green Linux suite does not prove Windows behavior; a source inspection does not prove power-loss durability; a crash hook does not prove that a real process cannot die at another instruction. The proof must keep those distinctions visible.
