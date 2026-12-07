# I6 spec reconciliation — spec-i6-20 (wording standardization)

- Run: `engine-task-state`, record v66 (observed v67).
- Invocation: `spec-i6-20` (task `i6-spec-review-20`), role `factory_spec`, read-only.
- Input snapshot: `802f31f255a36b2902ab5fbb3c0b877e55c363c9d302e46945e8305b87ec236f`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. G-SPEC-REVIEW can pass on `802f31f2`.
- No file changes.

## Checks performed

1. Delta proof. Contract files are untracked, so `git diff` is unavailable. Replicated the run-snapshot hashing (excluding `docs/agents/runs/**` and `AGENTS.log*`) and reversed exactly the four substitutions from `traceability-i6-02.md`: matrix "a task's list has no …"; proof item 4 "within a task's list"; proof family "within a task"; product R9 "within a task's list". The recomputed fingerprint reproduced `a2ab56fa` bit-exactly (the snapshot spec-i6-19 reviewed), while the unmodified tree yields `802f31f2`. So the delta is exactly those four wording substitutions; no other contract/source/test/dependency change. Label corrections verified by reading and against record history.
2. Uniform wording. "duplicate write scopes after normalization" is the single term in all four surfaces; no `normalized-duplicate`/`duplicate-normalized` variants remain in contract files (only historical run records keep old labels). Note 1 on qualifier placement.
3. Accuracy to `project.md:152`: "a list is duplicate-free after normalization within a task" == "`write_scopes` is a duplicate-free list of normalized project-relative POSIX prefixes". `src/x` + `src/x/` illustrates post-normalization equality; `src/x//` remains a grammar error. Confirmed by `src/plan.rs` and `verification-i6-13` probes.
4. No new/contradictory requirement, decision or authority. 181 matrix rows/181 unique IDs; 22 `I6-D-*` decisions (1-22, no D-23); R-numbering unchanged; ENG-013–016/029 mapping intact. I6-PLAN-08/I6-R10/I6-R11 still accept cross-task reuse and overlap at plan creation and reject only concurrent overlap. Product R9 and proof item 4 keep overlap as an eligibility diagnostic.
5. Links/anchors: 83 internal links across seven contract files plus `index.md`/`engine-roadmap.md`; 0 missing files, 0 invalid anchors; `project.md#plan-v1` resolves.
6. Gate-state ownership: `proof.md:20` and `process.md:56` say G-SPEC-REVIEW is "Tracked in `run.json` (authoritative)"; no contract file asserts a spec pass; G-DECISIONS remains the only contract-marked Passed gate. No duplication added.
7. Label corrections: `traceability-i6-01.md` header reads "record v59 (resulting snapshot first recorded at v60; later versions are evidence-only)"; history confirms `75e93bc6` = v54-59 and `a2ab56fa` first at v60. `verification-i6-13.md` note 1 matches. `traceability-i6-02.md` v65/a2ab56fa→802f31f2 matches.
8. Whitespace/hygiene: LF only, 0 trailing-whitespace lines, final newline on all three edited contract docs; `git diff --check` rc 0.
9. Snapshot/record/Git: `run_state.py snapshot` → `802f31f2`/`77958ec2` before and after; `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty. Read-only confirmed.

## Blocking findings

None.

## Non-blocking notes

1. Qualifier placement variance (cosmetic): matrix negates the phrase ("a task's list has no …"), proof family says "within a task", item 4/product say "within a task's list". Shared term uniform; all four semantically identical and per-task; no acceptance impact. Optional I7 tidying.
2. Record bookkeeping: gate list carries only `spec-review-12` (pinned to `a2ab56fa`, pending after the wording edit); no `spec-review-20` gate entry; `run.json.tasks` lacks entries for `spec-i6-13`, `-17`, `-18` despite events/reports. Keep one spec gate and re-pin to `802f31f2` with this report; do not re-stamp the a2ab56fa pin.
3. `change.md` bookkeeping (inherited): review history stops at 13 and still says final spec review pending; conservative, not a false claim. Reconcile at acceptance/consolidation.
4. `traceability-i6-02.md` evidence claim: cites `git diff --check`, which does not inspect untracked contract files; independent whitespace/CRLF/final-newline checks passed.
5. Normalization function undefined in `project.md:152`: `src/x` + `src/x/` example and implementation agree (one trailing slash stripped); optional I7 definition.
6. Historical records (`differential-i6-04`, `review-i6-05`, `verification-i6-12`, `spec-review-i6-19`) keep old terminology; correct as historical labels.

## Item-by-item answers

1. Uniform wording confirmed; accurate to `project.md:152`; no new/contradictory requirement/decision/authority.
2. Matrix/proof/product consistent; links/anchors valid; no gate-state duplication.
3. Contract otherwise as reviewed in spec-i6-19; only wording/labels changed — confirmed by exact fingerprint reconstruction.
4. G-SPEC-REVIEW can pass on `802f31f2` — confirmed, with notes carried to acceptance.

## No file changes

No repository/run-record/event/index/contract writes; only `/tmp/opencode/spec-i6-20-reconstruct.py` scratch. Fingerprint/HEAD unchanged; 28-entry Git status set unchanged; index empty.

## PDSA / lesson candidate

Plan: prove the wording-only delta without `git diff` on untracked docs, then re-check uniformity, accuracy, consistency, anchors and gate ownership. Do: reversed the four documented substitutions under the helper's exact hashing rules → reproduced `a2ab56fa` exactly; read the four surfaces against `project.md:152`; counted matrix IDs/decisions; resolved 83 links; inspected gate text; ran snapshot/status checks. Study: edit is exactly four lines, keeps per-task semantics and overlap diagnostics, adds no decision; only cosmetic qualifier variance and record bookkeeping remain. Act: no edits; PASS WITH NOTES.

Lesson candidate: reconstruct the predecessor fingerprint instead of diffing untracked docs. Evidence: reversing the four documented phrase substitutions under the run-snapshot algorithm reproduced `a2ab56fa` bit-exactly while the live tree hashed to `802f31f2`. Prevention: for docs-only contract edits in untracked change directories, verify by re-hashing a described revert rather than relying on `git diff --check`/mtime alone. Confidence: high (exact hash equality, one run); limits: requires an accurately documented and currently reversible edit set; does not replace reading content; assumes no hashing-rule change.
