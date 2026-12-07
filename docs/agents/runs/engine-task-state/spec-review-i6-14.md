# I6 spec review 14 — corrected contract

- Run: `engine-task-state`, invocation `spec-i6-14`.
- Input snapshot: `4b37be3edcae39189d815a83617d201beff2968a7bbfc1ccb51380432a36f9b0`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL**
- Read-only: no repository file, index or Git state changed.

Context: started against record v29; `run_state.py check` returned rc=0 with record v30, same snapshot, HEAD. The orchestrator concurrently added `verify-i6-06` FAIL (B23), `i6-spec-review-14` running and `i6-fix-06` pending. The contract snapshot was unchanged, so this review remains valid. B23 is outside this contract review.

## Blocking finding

### B1 — `index.md:28` restores a stale gate/implementation status that B3 required removed

`pentapro/process/index.md:28` said:

> "I6 is open with a reviewed contract and a 2026-12-06 developer approval; … implementation starts only after the final narrow review."

This conflicted with:

- `run.json` v30: the latest spec gate was `spec-review-12` (`pending`, snapshot `587634d4`, review-13 evidence); no spec gate passed on `4b37be3e`; review 14 was pending. `i6-implement` and `i6-sl1`…`i6-sl6` were `done`.
- `index.md:59`: "SL1–SL6 are implemented … Contract reconciliation, independent verification/review and developer acceptance remain. Gate state is tracked only in the run record."
- `engine-roadmap.md:28`: "implementação SL1–SL6 concluída".
- Repository usage: "reviewed contract" denotes a contract whose spec review passed; this snapshot's contract had not been reviewed yet.

The implementation-order clause was also stale: implementation was recorded complete, while the sentence said it starts only after a future review. This is the same class of gate-state pre-emption B3 blocked. The explicit "G-SPEC-REVIEW passed" phrase was removed, but its implication remained.

Minimal correction applied by the orchestrator: snapshot-neutral text that points to `run.json` for gate state, records D-01..22, notes SL1–SL6 as implemented, and does not assert a passed review or a future implementation start.

## Checks performed and results

1. Approval/authority range for I6-D-22 — PASS. Current records use `I6-D-01..22` consistently: `change.md:3,6,10,12`; `process.md:17,46,57,66,89,93`; `proof.md:21`; `process.md` has 22 numbered decisions. The only `I6-D-01..21` strings are historical review reports, which is correct history. No current authority text excludes D-22.
2. I6-D-07 coherence — PASS. `process.md:74` separates the approved set (which included `time` as the preferred implementation) from the selected implementation (in-tree `time_util`); `change.md:10` repeats both facts and says `time` was not added. Actual state matches: `Cargo.toml` has `sha2 = "0.10"` and target-scoped `libc = "0.2"`, no `time`; `src/time_util.rs` exists. `project.md` documents the accepted timestamp grammar and permits the narrow in-tree alternative. G-DECISIONS does not assert `time` was installed.
3. Required-command set — PASS on the nonexistent-script point. `production.md` uses `python3 test/differential.py <engine> <openspec-oracle> <node>`; `production.md:17` points to the embedded Rust suites. `proof.md:109` has the same command. No reference requires `test/differential_i6.py` as a gate; remaining mentions are negative/historical. The overlapping commands are identical; proof's required block additionally includes the per-target cargo suites, `bash scripts/verify.sh` and `git diff --check`.
4. Index/roadmap gate state and parity — FAIL (B1). The explicit "G-SPEC-REVIEW passed" assertion and the "Python differential coverage for run/event/receipt formats" parity claim were gone. However, `index.md:28` reintroduced a review-status claim and a stale implementation-order statement. `engine-roadmap.md:28` itself was factual, though "reconciliação do contrato … pendente" was stale after the correction.
5. Links, anchors, new contradictions, unapproved requirements — mixed. All relative links in the change directory and the new `index.md`/roadmap references resolved; anchors existed. D-22's named tests exist (`test/run_state.rs:261`, `test/events.rs:247`, `test/receipts.rs:186`). No new requirement appeared beyond D-22 and the permitted D-07 selection. The index contradiction was the check-5 failure. No byte-level copy of the `587634d4` contract exists, so the review relied on review-13 quotes, current content and mtimes.

## Non-blocking notes

- D-22 supersession wording was overbroad: `process.md:89` said "This supersedes the proof and production command lists", while `proof.md:101` says I6 keeps the cargo commands as separate required gates and `proof.md:103` is "Required commands (fixed snapshot)". Clarified to supersede only the separate `differential_i6.py` expectation.
- `production.md` build/check block is a subset, omitting proof's per-target suites, `verify.sh` and `git diff --check`. Not contradictory, but a cross-reference to `proof.md#required-commands-fixed-snapshot` was added.
- `run.json` gate labeling: `spec-review-12` carries review-13 evidence and was `pending`; there is no `spec-review-13` gate or failed status for review 13. The reason text was truthful, but the ID/evidence/status pairing can mislead. Orchestrator-owned bookkeeping.
- Stale "reconciliation pending" text: `index.md:59` and `roadmap:28` were stale after the correction; only the final spec re-review, verification and result review remained.
- `change.md:12` attribution read as if B2-B5 were developer-approved. Only D-22's addition was developer-approved; B2-B5 were review-driven corrections. Corrected to separate them.
- Pre-existing flow gaps: `process.md` flow stops at review 11; `I6-P6` remains Pending while implementation is recorded complete. Reconcile at acceptance or label explicitly.
- `oracle-matrix.md:3` contained a gate-status phrase; kept conditional and pointed to `run.json` as the sole gate owner.

## Not performed

No Rust quality review, cargo build/test, clippy, fmt, `verify.sh`, or differential runs. No independent validation of the developer's D-22 approval beyond the supplied instruction and `run.json` evidence. No byte-diff of the `587634d4` contract snapshot. B23 is outside this review.

## PDSA / lesson candidate

Plan: confirm the B1-B5 corrections on `4b37be3e` without editing; check ranges, D-07, command ownership, index/roadmap gate claims, links and contradictions. Do: full reads of the five contract pillars plus `index.md`/roadmap; targeted `project.md`/`product.md`; grep for ranges and `differential_i6`; link/anchor checks; tracked diffs and mtimes; record checker. Study: B1-B2 and B4-B5 verified corrected; B3 remained incomplete because a restored status sentence re-asserted review status and implementation order; D-22 command-supersession wording was a secondary clarity risk. Act: no edits (read-only role); returned findings to the orchestrator.

Lesson candidate: restoring a historical "reviewed contract + approval" summary into a living process index can silently contradict the current run once implementation proceeds and the gate is re-opened. Prevention: in process indexes, either link to `run.json` without restating review status, or store the gate snapshot and status together and update them on every re-gate; do not reuse pre-implementation status text. Confidence: high; limits: single-run observation.
