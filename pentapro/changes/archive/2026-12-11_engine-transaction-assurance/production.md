# PRODUCTION — operating I12

## Build and test

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo check --tests --target x86_64-pc-windows-msvc
cargo test --locked
PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity
bash scripts/verify.sh
```

The normal CI matrix runs Linux x86_64, macOS arm64 and Windows Server 2022 x86_64. Crash matrices run under the debug test profile; a `cargo test --release` binary intentionally ignores the new fault seam. A platform-specific claim is made only for the runner that executed its test; an unavailable Windows read/symlink or setup case is recorded as unavailable and does not suppress the Unix evidence.

## Operator recovery

The accepted I7/I8 procedure is unchanged: inspect the journal and lock, then run exactly one explicit recovery action. Setup recovery requires the original `--authorization` file whose hashes are bound to the journal.

```sh
# after an interrupted consolidation or archive
pentapro closeout recover --run-id <run> --transaction <tx> --action complete --project .
pentapro closeout recover --run-id <run> --transaction <tx> --action rollback --project .

# after an interrupted setup apply
pentapro setup recover --run <run> --transaction <setup-id> --action complete \
  --authorization <original-authorization.json> --project .
pentapro setup recover --run <run> --transaction <setup-id> --action rollback \
  --authorization <original-authorization.json> --project .
```

The journal's `authorization.json` copy is retained as evidence and hashes identically to the original; the supported operator procedure is to keep and pass the original file named in the plan. A missing or mismatched authorization exits with `authorization_stale`/usage before any effect.

A stale `.run.lock` is not removed by the Engine; remove it only after confirming no Engine process is running, as I7-TX-03 requires. Recovery never runs automatically and never retries a failed action. `setup recover complete` re-verifies a complete journal rather than returning an unconditional no-op; an unchanged target set converges, while drift in a declared target fails explicitly. Unrelated repository drift is not a target-drift failure and is re-snapshotted in the result.

## Publication temp states

A crash can leave `.pentapro-tx-<hash>.tmp` in a target directory. The Engine repairs the following states during an explicit recovery:

- temp present, target absent, temp bytes equal `after` → remove the temp;
- temp and target present with the same identity and `after` bytes (the two-link state) → remove the temp, restoring the target to one link;
- temp present with different bytes or a different target identity → refuse with `transaction_conflict`/`unsafe_path` and leave the files for inspection.

Do not delete a mismatched temp blindly. Inspect it, confirm it is an Engine temp in the expected target directory and matches the journal's `after` hash, then remove it only if you are resolving the transaction explicitly. A temp is an Engine-owned transient, not a journal or backup; I7-TX-08 retention of journals and backups is unchanged.

A journaled `skipped` setup target is pre-existing and is never removed or rewritten by rollback. A pending crash-window write is recorded as `applied`/`created=true` during completion; a later failed completion can then roll it back. If a plan's target parent did not exist at the crash, recovery creates it with `create_dir_safe` before publishing.

## Fault injection for tests

The seam is debug-only:

```sh
PENTAPRO_TX_TEST_CRASH=after-temp-0 pentapro change consolidate ...
PENTAPRO_TX_TEST_CRASH=after-link-0 pentapro change consolidate ...
PENTAPRO_TX_TEST_CRASH=after-rollback-0 pentapro closeout recover ...
PENTAPRO_TX_TEST_CRASH=after-write-0 pentapro setup apply ...
```

Stages are documented in [PROJECT](project.md#fault-seam). The process exits 70 without normal cleanup. Test fixtures remove the stale lock and recover through the public path; they do not edit the journal to manufacture a state. The accepted compat `PENTAPRO_ARCHIVE_TEST_CRASH` hook is not part of this seam and is not changed.

## Compatibility and migration

- No journal migration is required. Existing v1 closeout and setup journals remain valid.
- A transaction interrupted before I12 can be recovered by the same commands. The new deterministic temp cleanup finds no pre-I12 temp and is a no-op.
- An externally modified target that used to be overwritten during `setup recover complete` now returns a conflict. The operator must inspect the target and choose rollback, complete after restoring the expected bytes, or a new plan.
- A create/move on a filesystem without hard-link support fails closed with `io_error` naming the unsupported operation. Move the project to a supported filesystem or use a new plan; do not work around it by deleting the target.
- Setup `create` keeps the accepted identical-target `skipped` behavior; closeout `add` still conflicts on any existing target in normal apply, while crash recovery attributes an observed `after` target to the Engine under I12-D-11.
- General non-transaction reads keep their previous behavior; only transaction files and setup targets use the hardened handle reader. The original setup `--authorization` input keeps `read_absolute` behavior; the journal copy is read through the transaction reader. `managed_target` now refuses a hard-linked target during plan validation as well as apply/recover.
- Pre-existing `.i7-*` temps from `atomic_write_bytes` are outside the publication repair path; a crash may leave them, and they are not newly cleaned by I12 recovery.
- No release, tag, deployment or merge is part of this increment.

## Rollback

Rolling back the software restores the previous publication and read behavior; it does not rewrite journals or user files. Do not delete journals, backups or staged copies to simulate rollback. If the new code fails a gate, keep the affected recovery claim unverified and do not accept the increment.

## Documentation

After explicit developer acceptance and consolidation, update the baseline records that describe the I7/I8 mechanism, not only the durability sentence:

- `pentapro/product/features.md`: state the post-I12 guarantee and limits (per-file no-clobber/durable publication on Unix with journaled recovery; multi-file atomicity and empirical power-loss behavior out of scope).
- `pentapro/project/architecture.md`: replace "temp+fsync+rename" as the universal mechanism with the actual split: new targets use temp+hard-link, existing targets use temp+rename, and recovery uses observed-hash/identity reconciliation.
- `pentapro/production/operations.md`: add the temp-state recovery note, the setup `--authorization` requirement and the hard-link filesystem limit.

Do not rewrite historical change records or run receipts. The missing I11 baseline consolidation and the stale "only Linux" sentences in `pentapro/product/features.md` and `pentapro/production/operations.md` are separate documentation corrections; record them separately rather than folding them into I12.

## Limits

- No multi-file atomicity, no empirical power-loss test, no Windows directory-entry durability claim.
- `File::sync_all` is `fsync`, not macOS `F_FULLFSYNC`; APFS durability is reasoned from ordering, not tested against a power cut.
- The check-to-rename window and the parent-directory symlink race remain.
- No stale-lock aging, no automatic recovery, no Git/source rollback.
- The compat OpenSpec archive transaction and its crash hook are not changed.
- No new dependency, CLI flag, output field or schema value.
