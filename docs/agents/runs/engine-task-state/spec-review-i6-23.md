# I6 spec reconciliation — spec-i6-23 (review history)

- Run: `engine-task-state`, record v80.
- Invocation: `spec-i6-23` (task `i6-spec-review-23`), role `factory_spec`, read-only.
- Input snapshot: `2914b1871675ff0180bbea2dc295e62528ea655c8d298edf711f01b92424b484`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. G-SPEC-REVIEW can pass on `2914b187`.

## Checks performed

1. Delta is wording-only, proven byte-level. Reconstructed the `fb6aecba` predecessor exactly by substituting three predecessor blobs from the host snapshot object store (`change.md b9f3e879`, `process.md f2d61bb5`, `proof.md 03358e0f`) into the current inventory; recomputed fingerprint equals `fb6aecba` bit-exactly. Diff `fb6aecba`→`2914b187` is 5 changed lines (10 diff lines) across 3 files: `change.md:12` review history, `process.md:16` flow step 12, `process.md:50/61` I6-P9/G-ACCEPT, `proof.md:25` G-ACCEPT. Nothing else changed (index/roadmap/product/project/production/oracle-matrix/source/tests/Cargo unchanged). Matches traceability-i6-05 edits 1–3.
2. Wording accurate against run.json/events. Tasks `i6-spec-review-14/15/16/19/20/21/22` exist; gate `spec-review-12` carries `spec-review-i6-22.md`; 17–18 appear only as invocation events with reports. `spec-review-i6-21.md` PASS WITH NOTES on 962aa1a4; `spec-review-i6-22.md` PASS WITH NOTES on fb6aecba. `accept-i6` gate failed with reason "Developer rejected final acceptance on 2026-12-07", evidence acceptance-i6-07 (REJECTED); "acceptance pending/latest attempt rejected" accurate. No stale "final spec reconciliation passed", "reviews 14–21", or "run spec review 11" remains.
3. Gate state. G-ACCEPT/G-CLOSE remain Pending in process/proof; G-SPEC-REVIEW defers to run.json; no gate pass claimed. `run_state.py check` rc 0, v80, VERIFY; no passed gate differs from fingerprint or lacks evidence. G-ACCEPT Pending vs accept-i6 failed is consistent (rejected attempt).
4. Links/structure. 83 local links across 9 files, 0 missing/unresolved; 181 matrix rows/181 IDs; decisions I6-D-01..22 only; 29 I6-R IDs. Edited files LF-only, final newline, no trailing whitespace.
5. Read-only: `git status --porcelain` 28 entries, index empty, snapshot unchanged.

## Blocking findings

None.

## Non-blocking notes

1. `change.md` compresses spec-i6-21/22 to "passed"; both reports are PASS WITH NOTES. Snapshot-qualified and consistent with G-SPEC-REVIEW semantics, but not the literal verdict.
2. `process.md` step 12 "(12–22)" is a historical range; once spec-i6-23 is recorded it stays accurate as history because the run directory/event log is authoritative.
3. `change.md` still says only "developer acceptance is pending"; the 2026-12-07 rejection is cited in I6-P9/G-ACCEPT, so a reader of change.md alone does not see the attempt. Acceptable per the optional item.
4. `run.json` gate `spec-review-12` points at `spec-review-i6-22.md` (record naming quirk, orchestrator-owned). Not a contract defect.

## No file changes

Read-only; no repository/run/event/index writes; snapshot `2914b187`/HEAD `77958ec2` unchanged. Only `/tmp/opencode` scratch.

## PDSA / lesson candidate

Plan: prove the delta is wording-only rather than trust the traceability, then audit every review-history/status claim against run.json tasks/gates and events.jsonl, and confirm gates stay pending. Do: recovered predecessor blobs, reproduced `fb6aecba` exactly, diffed five files (5 replacements), cross-checked review IDs/snapshots/rejection date, resolved 83 links/anchors, recounted matrix/decisions, re-ran snapshot/check and status. Study: claims accurate; delta confined to review-history/status wording; no requirement/decision/authority/gate-state change; only cosmetic notes. Act: no edits; PASS WITH NOTES.

Lesson candidate: for untracked contract files, prove a wording-only delta by reconstructing the predecessor fingerprint from exact predecessor blobs in the host snapshot object store, and audit review-ID coverage against both run.json tasks/gates and events.jsonl (reports alone can hide ledger gaps). Evidence: three substituted blobs reproduced `fb6aecba` bit-exactly while live tree hashed to `2914b187`; 10 diff lines = 5 wording replacements. Prevention: run both-ledger audit before claiming review-history accuracy. Confidence high (one run); limits: host-specific snapshot store, requires known predecessor fingerprint, complements but does not replace semantic review.
