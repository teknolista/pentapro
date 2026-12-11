# Specification review — I12 transaction assurance

Reviewed contract snapshot: `3df74ee8…` (`change` scope). Later edits to the
change directory were status, evidence and wording clarifications with no
normative requirement change; verification/review round 6 re-checked that
delta, and the run `i12-spec` gate reason records both hashes.

## Round 1 — `i12-spec-01` (2026-12-10)

Verdict: **FAIL** — five blocking findings and twenty non-blocking notes. The reviewer inspected the seven change records, the baseline, I7/I8/I11 predecessors and the named Rust paths read-only; it recomputed the `change` fingerprint (`064ba58d…`) and ran `scripts/validate_collection.py` clean (752 Markdown, 2497 links, 0 issues). No implementation or execution evidence existed.

### Blocking findings and disposition

| Finding | Disposition |
| --- | --- |
| B1 — the two-link `hard_link` state cannot pass the contract's single-link read guard; recovery cannot converge after `hard_link` before temp removal. | **Fixed in the revised contract.** Added the publication state machine, `file_identity`/`same_file`, an identity-aware cleanup that accepts a two-link temp only when the target is the same inode, cleanup before reconciliation/link verification, and `after-link` tests asserting a single-link result. |
| B2 — the replace path has no stale-temp cleanup and no mid-publication crash stage. | **Fixed.** The replace path uses the same deterministic temp cleanup gated by `after` bytes and identity, and a new `after-temp-<index>` stage covers the temp-written-before-rename state. |
| B3 — the documented setup recovery command omits required `--authorization`. | **Fixed.** PRODUCTION now shows `--authorization <original-authorization.json>` for both setup recovery actions, states that the journal copy is evidence rather than input, and the plan requires a test of the documented command. |
| B4 — `publish_new`'s blanket conflict contradicts I8 `create` idempotency. | **Fixed.** Setup `create` now checks an observed `after` target and marks it `skipped` before `publish_new`; `publish_new`'s conflict is scoped to a target that appears after that pre-check. Added `I12-SETUP-04`. |
| B5 — setup target reads bypass the handle guard and `MAX_FILE`. | **Fixed.** Added `read_transaction_file` and applied it to setup target/journal/staged/backup/authorization reads; `managed_target` gains `single_link_path`; added `I12-SETUP-05` and `I12-READ-04`. General `read_absolute` inputs keep their previous behavior. |

### Non-blocking findings and disposition

| Note | Disposition |
| --- | --- |
| N1 move source third state | Added explicit `baseline_changed` refusal before removal and `I12-MOVE-03`/`I12-CLOSE-05` wording. |
| N2 applied target externally changed | Reconcile now inspects applied files and returns `baseline_changed`; added `I12-CLOSE-08`. |
| N3 interrupted rollback | Added `after-rollback-<index>` stages for closeout and setup; added `I12-ROLL-01`. |
| N4 rollback third state | Added `I12-CLOSE-07` and a rollback external-change test. |
| N5 durability overclaim | Narrowed R6 and the limits to `fsync` ordering, explicitly excluding macOS `F_FULLFSYNC`, multi-file atomicity and Windows directory entries; documented unsupported-directory-sync as outside the claim. |
| N6 missing owners / wrong requirement citation | Added an Owner column and corrected SETUP citations to R1/R3; R7 appears only in evidence. |
| N7 I8 `created:true` supersession | Added `I12-D-11`, the observed-`after` safety argument and residual risk. |
| N8 baseline mechanism text | Expanded the post-acceptance documentation plan to the I7/I8 mechanism descriptions; added `I12-DOC-01`. |
| N9 check-to-rename window | Added to PRODUCT limits. |
| N10 unsupported hard-link code | Fixed to `io_error` only, with operator remedy and a recorded unavailable simulated-filesystem check. |
| N11 temp formula / snapshot visibility | Formula now states `sha256(tx + ":" + i)` with the zero-based journal index; compatibility notes the untracked temp and that recovery is the only retry path. |
| N12 general `read_absolute` callers | Split the hardened transaction reader from `read_absolute`; general inputs are unchanged and covered by `I12-READ-04`. |
| N13 archive empty directories | Completion now removes them like the normal archive path; added `I12-MOVE-04`. |
| N14 debug/release and compat hook | Stated the debug test profile, the release no-op and the compat hook's explicit exclusion; added `I12-REG-03`. |
| N15 removal link guard | Removal now uses the transaction reader and refuses a hard-linked/non-regular candidate. |
| N16 mismatched temp resolution | PRODUCTION documents inspection and explicit resolution; no blind deletion. |
| N17 I7-TX-08 retention | Added `I12-D-12`: temps are transients removed only by explicit recovery with hash/identity gating; journals/backups remain retained. |
| N18 setup matrix platform | PROOF states `test/i8.rs` is Unix-gated and Windows setup rows are unavailable unless a journey is added. |
| N19 missing I11 baseline consolidation | Added `I12-D-13`; I11 reconciliation is a separate documentation correction, not folded into I12. |
| N20 "published main revision" claim | Changed to "baseline `main` revision … observed locally; the I11 publication receipt is in its run record." |

## Current contract snapshot

The revised `change` scope fingerprint is recorded with the re-review dispatch. No implementation exists. The link validator passes on the revised files.

## Limits

This is a contract review, not implementation verification. All execution evidence remains future.

## Round 2 — `i12-spec-02` (2026-12-10)

Verdict: **FAIL** — B3/B4/B5 substantially resolved; four blockers remained.

| Finding | Disposition |
| --- | --- |
| B-R1 — cleanup reader named but not defined; the normal transaction reader still rejects the two-link state. | **Fixed.** Added `read_publication_file`: no-follow/nonblocking, handle metadata, regular, `MAX_FILE`, reads `(bytes, identity, nlink)`, accepts nlink 1/2; two-link removal requires same-identity target bytes `after`. The normal reader stays single-link. Added the PRODUCT R5 exception. |
| B-R2 — the generic cleanup rule rejected a `nlink == 1` replace temp while the target still exists at `before`. | **Fixed.** Cleanup is now action-aware by state: a matching `nlink == 1` temp is removed regardless of target state; only a `nlink == 2` temp requires the same-identity target. Replace publication uses `create_new` after cleanup and defines `AlreadyExists` as `transaction_conflict`. |
| B-R3 — archive move index conflicted between the journal `files` position and the `1000 + ordinal` capture index. | **Fixed.** The publication index is now the numeric stem of the staged/backup path (`staged/1000.bin` for the first move), derived from the existing journal; PROOF/oracle move stages use 1000 consistently. |
| B-R4 — seam omitted `before-publish`/`before-write` used by the proof/oracle. | **Fixed.** Added `before-publish-<index>` and `before-write-<index>` with defined positions; the closeout/setup stage lists and tests now match. |

Non-blocking corrections applied: journal-copy wording; closeout `add` qualified to normal apply; authorization-input and plan-validation compatibility; applied-target test uses `after-applied`; interrupted-rollback procedure; archive `pentapro/changes/<change_id>` cleanup naming; closeout matrix Unix gating; post-link `sync_all`; duplicate "Baseline"; note count; operations.md Linux-only; temp collision residual risk; `.i7-*` temps; setup create evidence; setup oversized-target test; `src/tx_fault.rs` in scope.

## Current contract snapshot

The revised `change` scope fingerprint is recorded with the round-3 dispatch. No implementation exists. Link validation remains clean.

## Limits

Contract review only; no implementation or execution evidence.

## Round 3 — `i12-spec-03` (2026-12-10)

Verdict: **FAIL** — B-R1–B-R4 verified resolved; two new blockers and fifteen notes.

| Finding | Disposition |
| --- | --- |
| B-R5 — setup rollback unconditionally removed an observed `after` target, so a journaled `skipped` pre-existing file could be deleted; completion could also mark a crash-window write `skipped`. | **Fixed.** Rollback now conditions on recorded state: `skipped` is never removed/rewritten; `applied` removes only `created=true`; `pending` observed `after` is the unrecorded-write window. Completion records a pending observed `after` as `applied`/`created=true`, never `skipped`. Added skip-preservation and crash-window tests, `I12-SETUP-06`, and updated I12-D-08/D-11. |
| B-R6 — completion from `after-begin`/`after-journal` could not publish because archive destination/target parents were created only by the normal path. | **Fixed.** Normal and recovery paths now ensure every planned target parent with `create_dir_safe`; added `after-journal`, defined `after-begin` before parent creation, and added `I12-D-14` plus completion tests. |

Non-blocking corrections: closeout file is not crate-gated (only new tests are Unix-gated); rollback index basis is the journal file index; setup matrix now has two `ensure_lines` actions (existing and absent families); absence with a backup is a completion conflict; `backup` presence disambiguates the empty-file alias; temp mode is the intended target mode and is asserted; `file_identity` is a new handle helper, `same_file`/`events.rs` unchanged; create pre-check uses a pre-existing target plus a later failure; setup temp absence asserted; authorization copy is not read by recovery; cross-kind temp ID collision recorded; product/production Linux-only lists aligned; gate/oracle status updated to round 3; `after-source-remove` position fixed; `open_read_nofollow` is a new helper and existing `nofollow()` is unchanged.

## Current contract snapshot

The revised `change` scope fingerprint is recorded with the round-4 dispatch. No implementation exists. Link validation remains clean.

## Limits

Contract review only; no implementation or execution evidence.

## Round 4 — `i12-spec-04` (2026-12-10)

Verdict: **PASS WITH NOTES** — no blocking finding. B-R5 and B-R6 verified resolved against the saved artifacts and the current code; the plan-intent `created` rule preserves the completed I8 journal for normal paths and only changes the non-terminal pending view. Ten non-blocking notes were recorded.

Disposition of the ten notes:

1. `after-link` applies to every new-target publication (`create` and `ensure_lines` with `backup == null`).
2. `ensure_lines` state precedence is explicit: `skipped`/`applied` stay unchanged, including `before == after`; only pending/failed actions apply.
3. The pre-I12 pending-journal ambiguity is recorded as a compatibility limit; normal recovery still runs, byte-exact rollback for that old window is not guaranteed.
4. PRODUCT R3 now distinguishes closeout `baseline_changed` from setup `conflict`.
5. Tests add completion-after-skipped-`ensure_lines`, missing-pre-state conflict, move rollback third-state source, and a genuinely missing nested parent for `after-begin`.
6. The check-to-remove/restore window is added to the limits.
7. Windows read handles use share read/write/delete.
8. Setup `recover complete` is documented as a re-verification, not an unconditional no-op.
9. The journal authorization copy is documented as a best-effort raw copy, never read by recovery.
10. Release wording is narrowed to "no effective exit-70 path" with the debug-gated seam.

No normative requirement changed in this batch; the notes clarified wording and test coverage. `I12-SPEC` is passed on the revised contract snapshot.
