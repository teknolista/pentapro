# I6 spec reconciliation — spec-i6-18

- Run: `engine-task-state`, record v56.
- Invocation: `spec-i6-18` (task `i6-spec-review-18`), role `factory_spec`, read-only.
- Input snapshot: `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. Contract text is byte-identical to the snapshot `spec-i6-17` passed on `acfdb787`; only source/test code changed. G-SPEC-REVIEW can pass on `75e93bc6`.
- No file changes.

## Checks performed

1. Contract identity: recomputed full SHA-256 for all nine files; prefixes match spec-17/16 pins: `change 1aff4152`, `oracle-matrix 641fcc60`, `process a5c65e7f`, `production 36d6b689`, `product c6244813`, `project 38a03dee`, `proof f9be661b`, `index c9c38545`, `engine-roadmap 6fea51b4`. No contract change.
2. Drift sweep: `find -newermt "2026-12-06 22:33"` (excluding `.git`, `target`, `docs/agents/runs`) returns only the ten `src/`/`test/` paths; all contract files <= 2026-12-06 20:59:58.
3. Snapshot/record: `run_state.py snapshot` → `75e93bc6`/`77958ec2`; `check` rc 0, v56, history 1→56 contiguous, evidence paths resolve, no passed gate off-snapshot.
4. Decisions: `process.md` has exactly 22 numbered decisions, no `I6-D-23+`, no stale 01..21 range; approval range consistent.
5. D-07: `process.md:74` records the approved `time` preference and the in-tree `time_util` fallback; `Cargo.toml` has `sha2` + target-scoped `libc` only; no `time*` in `Cargo.lock`; `src/time_util.rs` exists.
6. Proof/production consistency: overlapping commands identical; `production.md:17` resolves to `proof.md#required-commands-fixed-snapshot`; `test/differential.py` exists with `ENGINE_BIN OPENSPEC_BIN NODE_BIN`; `differential_i6.py` absent and only the superseded expectation; D-22 test names exist.
7. Gate-state ownership: G-SPEC-REVIEW is "Tracked in `run.json` (authoritative)"; no file asserts a pass; G-DECISIONS is the only contract-marked Passed gate, matching the record.
8. Matrix: 181 rows, 181 unique IDs (RUN 37, EVENT 23, RECEIPT 21, PLAN 28, EVID 13, TDD 19, ERR 15, BOUND 18, DEF 5, X 2); ENG-013–016/029 mapped S; no ID collisions.
9. Links/anchors: 83 internal links, 0 missing files/anchors.
10. Rule presence: `project.md:152` contains the normalized-duplicate rule verbatim ("`write_scopes` is a duplicate-free list of normalized project-relative POSIX prefixes").
11. Record/evidence pairing: `differential-i6-04` (passed, `75e93bc6`, 322 PASS/0 FAIL) and `review-i6-06` (passed, `75e93bc6`, PASS WITH NON-BLOCKING NOTES) match current snapshot; `verify-i6-12` pending; spec gate pending; state/blockers/next_action agree.
12. No writes: `git status --porcelain` 28 entries, `git diff --cached` empty, `git diff --check` rc 0, start/end snapshot identical.

## Non-blocking notes

1. Traceability of the normalized-duplicate rule (review-i6-06 note 1) — non-blocking documentation improvement. The rule exists at `project.md:152`; `oracle-matrix.md:137` (I6-PLAN-07), `proof.md:10` and `product.md:43` (R9) name invalid/normalized scopes but not duplicate-after-normalization. It does not block the gate because I6-PLAN-07 anchors to `project.md#plan-v1` (the exact section), `proof.md:37` makes that section the normative plan oracle, matrix labels are coverage families finalized at G-IMPL, the behavior is covered by `test/plan.rs` and independently verified in `review-i6-06`, and no contract text claims the matrix enumerates every rule. Recommend a one-line row/bullet at the next contract revision (I7 or acceptance-time editorial), not now — editing it changes the fingerprint and voids this pass.
2. Inherited stale-negative status cells (from spec-i6-17 note 1): `process.md:47-50` I6-P6/P7-P9 Pending, `:58-60` G-IMPL/G-VERIFY/G-REVIEW Pending; `proof.md:22-24` same; `index.md:28/59` and `engine-roadmap.md:28` "final re-review / verification-review pending". G-VERIFY remains truthful (`verify-i6-12` open); G-IMPL/G-REVIEW lag v56. Conservative, never a false pass, and inside the fingerprint, so reconcile only as reference-only labels at acceptance or a later revision.
3. Record bookkeeping: gate id `spec-review-12` carried `spec-review-i6-17.md` and its reason said "Passed on acfdb787" while pending; close the gate under this invocation's report id rather than reusing 12. `events.jsonl` references `task_id: i6-spec-review-18`, but `run.json.tasks` ended at `i6-verify-12`.
4. Inherited: `project.md:15-50` module-tree drift vs flat `src/run_state.rs`/`src/time_util.rs`; differential Node v26 vs CI Node 24; `receipt verify --repo` unused; Linux-only assumptions.

## Item-by-item answers

1. Requirements/decisions/authority unchanged — confirmed (hashes; only `src/`/`test/` changed after 22:33).
2. I6-D-01..22, D-07, command consistency, gate-state ownership — all hold.
3. Normalized-duplicate rule present at `project.md:152`; traceability gap is non-blocking documentation improvement.
4. No new contradiction, stale parity claim, broken link/anchor, unapproved requirement or conflicting gate duplication; only inherited conservative status cells.
5. Passed differential/review on `75e93bc6` and pending verify/spec gates are consistent with the contract and evidence.

## No file changes

Read-only; no repository file, run record, event log, index or staging change; fingerprint and HEAD unchanged.

## PDSA / lesson candidate

Plan: prove contract identity by hash and mtime drift rather than re-auditing prose, then re-assert D-01..22/D-07/command/gate ownership, links and record truth on `75e93bc6`. Do: nine full hashes, drift sweep, snapshot/check, targeted reads, link/anchor checker, ID/range greps, gate/report pairing, Cargo and D-22 checks. Study: contract bytes identical; all confirmations hold; record truthful; residual issues are inherited conservative status cells plus one traceability omission. Act: no edits; PASS WITH NOTES.

Lesson candidate: when a fix lands in code only, the spec gate can be closed by proving document identity (pinned hashes + mtime drift sweep) instead of re-reviewing unchanged prose; but any "Pending" cells embedded in that same contract become unfixable after the pass because editing them changes the fingerprint — so status cells must be reference-only from authoring. Confidence: high; limits: one run, one documentation pattern.
