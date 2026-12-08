# I7 implementation evidence — 2026-12-08

- Run: `engine-approved-delivery`.
- Authorized scope: developer approval of I7-D-01..17 and implementation of SL1–SL5. No commit, push, merge, release or deployment was requested or performed.
- Baseline: accepted I1–I6 behaviour in `src/`; `run.json`/`events.jsonl` v1 unchanged.

## Implemented slices

| Slice | Delivered |
| --- | --- |
| SL1 | `src/closeout/approval.rs`: strict immutable approval/cancellation records, active/supersedes chain, scope and snapshot validation, read-only `closeout status/reconcile`, CLI/error plumbing in `src/closeout/mod.rs`. |
| SL2 | `src/closeout/consolidation.rs`: strict plan, base/staged hashes, bounded ID extraction/preservation, bounded link checks, declared removals, staged apply. |
| SL3 | `src/closeout/archive.rs`: explicit date, destination/collision rules, complete source declaration, move/update actions, link validation from the destination, source removal after target verification. |
| SL4 | `src/closeout/delivery.rs`: read-only plan, append-only ledger with transitions/idempotency, commit/push/CI observations, `remote_unverified`, `delivery_incomplete`, verify. |
| SL5 | `src/closeout/transaction.rs`: journal, backups, staged copies, per-file temp+fsync+rename, rollback/complete recovery, shared `.run.lock`; `test/closeout.rs`, `test/delivery.rs` integration journeys and negatives. |

Command routing lives in `src/main.rs`; the new modules are `src/closeout/{mod,approval,consolidation,archive,delivery,transaction}.rs`.

## Verification executed

```text
cargo fmt --all --check                         -> OK
cargo clippy --locked --offline --all-targets -- -D warnings -> OK
cargo test --locked --offline                   -> 588 tests across 19 suites pass
cargo test --locked --offline --test closeout --test delivery -> 35 + 2 tests pass
bash scripts/verify.sh                          -> exit 0; 636 Markdown, 1827 links/anchors, 26 versions, 0 issues
git diff --check                                -> clean
```

New behavioural coverage includes explicit/immutable approval, missing approval, stale snapshot, loss-aware consolidation, exact rollback, archive move/update with link repair, archive rollback, terminal cancellation, pending-cancellation blocking, delivery plan/gates, commit/push/CI observations, `remote_unverified`, non-success CI, path escape, idempotent consolidation retry, plan-byte conflict, CI revision verification and the shared lock.

## Post-review corrections (2026-12-08)

The developer's review of the delivered I7 result raised four contract-level observations. All were reproduced against the compiled binary and corrected, with regression coverage:

| Correction | Change | Evidence |
| --- | --- | --- |
| Push without `remote_observation` used `invalid_content` | `delivery record` now fails `remote_unverified` (exit 1), matching I7-DELIVERY-09 | `delivery_requires_a_matching_remote_observation` |
| Missing required flags exited 1 | `--input`, `--transaction`, `--action` shape errors now exit 2 (usage), matching I7-STATUS-04 | `usage_errors_exit_two_and_json_errors_use_stderr` |
| Consolidation retry did not compare plan bytes | Plan copies are compared before replay; a completed identical retry is idempotent and a changed plan with the same ID fails `plan_conflict` | `identical_retry_is_idempotent_and_changed_plan_conflicts` |
| `delivery verify` accepted any successful CI conclusion | Every CI record must have `success` and the revision of the confirmed commit/push (or the chain head) | `delivery_requires_a_matching_remote_observation` (tampered ledger) |
| `delivery plan` ignored run blockers and open delivery operations | Plan now fails `delivery_incomplete` on nonempty `run.json` blockers and on `planned`/`uncertain`/`failed` ledger records | `delivery_plan_blocks_on_run_blockers_and_open_operations` |
| Re-approval followed by re-consolidation left two complete journals | `latest_complete` selects the most recent complete journal instead of failing `transaction_conflict`; the effect chain remains usable | `reapproval_and_reconsolidation_keep_delivery_usable` |
| Plan output omitted the base revision | `delivery plan` emits `base_revision` from the current head | `reapproval_and_reconsolidation_keep_delivery_usable` |
| Cancelled archive did not scope-check update/move paths | Cancelled archives apply the approval path prefixes through `authorize_paths` | `cancelled_archive_enforces_approval_path_scope` |
| Consolidation and archive ignored run blockers | Both fail `delivery_incomplete` before any plan copy or write | `run_blockers_block_consolidation_and_archive` |
| Symlinked run directory allowed an external ledger write | `Ctx::load` rejects symlinked/non-directory run directories and unsafe `run.json` | `symlinked_run_directory_is_refused` |
| Symlinked `approvals/`, `plans/` or `transactions/` were followed on read paths | `require_real_dir` refuses symlinked state subdirectories; status reports findings and mutations fail `unsafe_path` | `symlinked_state_directories_are_refused` |
| Usage errors ignored `--json` | Usage-shape errors emit the native envelope with `usage_error` when `--json` is present | `usage_errors_exit_two_and_json_errors_use_stderr` |
| Archive accepted duplicate `removed_ids` entries | Duplicate removed IDs fail `plan_invalid`, matching consolidation | parse parity in `archive.rs` |

Two reported observations were assessed as non-defects and left unchanged: `closeout status` deliberately ignores head drift once a confirmed commit exists (a local commit advances HEAD without changing the content fingerprint), and the archive source-removal window is the contract's declared `uncertain`/recoverable state verified by exact rollback tests. The RED-first capture deviation remains recorded as a limit.

## Evidence limits

- Tests were authored with the implementation in this session; a test-first RED capture was not preserved. The tests do exercise failure paths (missing approval, stale snapshot, lost ID, hash mismatch, unresolved link, archive collision, path escape, remote mismatch, non-success CI, tampered CI revision, plan-byte conflict, terminal transition, usage shape, lock contention) and exact round trips.
- Coverage gaps still recorded: journal interruption at every boundary (TX-09), repository regression for `recover --action complete` continuation (TX-07), and a few output/limit assertions. `closeout status` treats unsafe state directories as findings (read-only contract) while mutations still fail `unsafe_path`.

- No real Git commit/push, remote query or CI run was executed by the Engine; delivery evidence is exercised with synthetic records.
- Linux only, matching I7-D-17. macOS/Windows remain modelled.
- Independent verification and review are recorded separately; this file describes implementation evidence only.
