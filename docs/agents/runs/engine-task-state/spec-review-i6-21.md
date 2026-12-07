# I6 spec reconciliation — spec-i6-21 (literal qualifier)

- Run: `engine-task-state`, record v70.
- Invocation: `spec-i6-21` (task `i6-spec-review-21`), role `factory_spec`, read-only.
- Input snapshot: `962aa1a46bde8ceeb86be0c53bf6607efdc880d54811e1e12a0a51ab1f278622`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. G-SPEC-REVIEW can pass on `962aa1a4`.
- No file changes.

## Checks performed

1. Snapshot identity: `run_state.snapshot` returned `962aa1a4`/`77958ec2`, matching the packet and run.json.
2. Delta proof: contract files are untracked, so `git diff` cannot show them. Replicated the helper's hashing with two in-memory reversions (matrix I6-PLAN-07 back to "a task's list has no duplicate write scopes after normalization…" and proof `i6-plan-*` back to "…within a task, additive update"). Recomputed fingerprint reproduced `802f31f2` bit-exactly. The only delta from the spec-i6-20 snapshot is those two lines, yielding four uniform surfaces; no source/test/Cargo/other contract change.
3. Literal phrase: "duplicate write scopes after normalization within a task's list" occurs once in matrix I6-PLAN-07, twice in proof (item 4 and `i6-plan-*`), once in product R9. No residual non-list "within a task" and no old `normalized-duplicate`/`duplicate-normalized`/`a task's list has no…` variants remain in the seven contract files.
4. Accuracy to `project.md:152`: that line defines `write_scopes` as a per-task duplicate-free list of normalized project-relative POSIX prefixes; the qualifier restates this rather than adding a rule. `src/plan.rs:134` dedupes normalized scopes per task; `normalized_scope` strips one trailing slash; `test/plan.rs:485+` exercises `src/x` + `src/x/` both orders. Cross-task reuse/overlap remains allowed (I6-PLAN-08, I6-R10/R11).
5. Matrix/proof/product consistency: all four surfaces describe the same within-task structural duplicate rejection while overlap remains an eligibility diagnostic; I6-PLAN-08, R9/R10/R11 and proof item 4 align. No second within-task duplicate rule.
6. Structure/no new decision: 181 matrix rows/181 unique IDs; exactly 22 decisions I6-D-01..22 (no D-23); 29 I6-R rows; ENG-013–016/029 mapping intact; R numbering unchanged.
7. Links/anchors: 46 local links across the contract set; 0 missing files, 0 unresolved anchors. One regex hit is inside a code-span timestamp grammar, not a link.
8. Gate-state ownership: `proof.md:20` and `process.md:56` say G-SPEC-REVIEW is "Tracked in `run.json` (authoritative)"; `oracle-matrix.md:3` defers gate state. No contract file asserts a spec pass; G-DECISIONS remains the only contract-marked Passed gate. No duplication introduced.
9. Hygiene: all seven contract files LF-only, final-newline terminated, 0 trailing-whitespace lines; `git diff --check` rc 0.
10. Read-only: Git status 28 entries, index empty, HEAD unchanged; only `/tmp/opencode/spec-i6-21-reconstruct.py` written.

## Blocking findings

None.

## Non-blocking notes

1. `traceability-i6-03.md` header said "record v69" while run.json is v70; clarified to "record v69 (resulting snapshot first recorded at v70)".
2. The same traceability cites `git diff --check` for the edit, but those contract files are untracked; independent whitespace/CRLF/final-newline checks passed.
3. Gate bookkeeping: a single spec gate `spec-review-12` was pinned to `802f31f2` and pending; re-pin to `962aa1a4` with this report; do not re-stamp the old pin.
4. `change.md` review history ends at 13 and still says final spec review pending (inherited). Conservative; reconcile at acceptance/consolidation.
5. "within a task's list" clarifies `project.md:152`, not a literal quote; accurate because `write_scopes` is per task and cross-task overlap/reuse is governed by I6-PLAN-08/R10/R11.

## Item-by-item answers

1. All four surfaces carry the literal phrase, accurate to `project.md:152`, with no new/contradictory requirement/decision.
2. Matrix/proof/product consistent; links/anchors valid; no gate-state duplication.
3. Contract otherwise exactly the spec-i6-20 snapshot; only qualifier wording changed.
4. G-SPEC-REVIEW can pass on `962aa1a4` — confirmed.

## No file changes

No contract/source/test/run-record/event/index writes; only `/tmp/opencode` scratch. Its reversal reproduced `802f31f2`; live tree hashes to `962aa1a4`.

## PDSA / lesson candidate

Plan: prove a docs-only qualifier delta rather than trusting the traceability, then re-check uniformity, accuracy, consistency, anchors and gate ownership on the new snapshot. Do: replicated the helper's hashing with in-memory reversions → `802f31f2` reproduced exactly; read the four surfaces against `project.md:152` and `src/plan.rs`; counted rows/IDs/decisions; resolved 46 links; inspected gate text; ran snapshot/status checks. Study: the edit is exactly two lines yielding four uniform phrases, adds no decision, keeps per-task semantics and overlap diagnostics. Act: no edits; PASS WITH NOTES.

Lesson candidate: for untracked spec documents, confirm a wording-only delta by re-hashing a described reverse edit under the run-snapshot algorithm, not by `git diff`/`git diff --check`. Evidence: reversing the two documented substitutions reproduced `802f31f2` bit-exactly while live tree hashed to `962aa1a4`; `git diff --check` returned rc 0 while inspecting none of the untracked contract files. Prevention: reconstruct the predecessor fingerprint for contract edits in untracked change directories. Confidence: high; limits: depends on an accurate, reversible edit description and unchanged hashing rules; does not replace reading content.
