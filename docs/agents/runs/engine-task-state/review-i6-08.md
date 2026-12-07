# I6 independent review — review-i6-08 (wording standardization)

- Run: `engine-task-state`, record v66.
- Invocation: `review-i6-08`, role `factory_reviewer`, read-only.
- Input snapshot: `802f31f255a36b2902ab5fbb3c0b877e55c363c9d302e46945e8305b87ec236f`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- No files written, staged, committed or pushed. No acceptance authority inferred.

## Blocking findings

None. Both developer-requested corrections are addressed:

1. Uniform wording: the semantic term is uniform across all four contract surfaces and the `normalized-duplicate`/`duplicate-normalized` variant is removed:
   - `oracle-matrix.md:137` I6-PLAN-07: "a task's list has no duplicate write scopes after normalization (`src/x` + `src/x/` fails)."
   - `proof.md:10` item 4: "duplicate write scopes after normalization within a task's list (`src/x` + `src/x/`)."
   - `proof.md:49` `i6-plan-*` family: "duplicate write scopes after normalization within a task."
   - `product.md:43` I6-R9: "duplicate write scopes after normalization within a task's list."
   Accurate to `project.md:152`; `src/x` + `src/x/` correctly illustrates post-normalization equality. No new requirement, decision, error code or authority. `project.md#plan-v1` anchor resolves.
2. Record labels corrected: `traceability-i6-01.md` header now reads "record v59 (resulting snapshot first recorded at v60; later versions are evidence-only)", matching history (`75e93bc6` = v54-59; `a2ab56fa` first at v60). `verification-i6-13.md` note 1 reflects the same. `traceability-i6-02.md` header (v65 / input a2ab56fa / result 802f31f2 / HEAD 77958ec2) matches the record.

## Non-blocking findings

1. Residual qualifier variance (cosmetic): proof family says "within a task" while item 4/product say "within a task's list", and matrix says "a task's list has no…". The common term is uniform and variants are semantically identical/non-contradictory; `traceability-i6-02.md` item 3 records the family text honestly. No acceptance impact.
2. Whitespace evidence granularity: `traceability-i6-02.md` cites `git diff --check` rc 0, but edited contract files are untracked, so that command does not inspect them. Independent check found no trailing whitespace/tabs, LF endings and final newline on all three docs.
3. Post-hoc note edit to prior evidence: `verification-i6-13.md` note 1 was edited to describe the corrected `traceability-i6-01` label. Tested-snapshot header unchanged; `traceability-i6-02.md` item 6 documents the edit. Acceptable, but a historical-record note change.
4. Inherited, no acceptance impact: historical run records (`differential-i6-04` title, `review-i6-05`, `verification-i6-12`, `spec-review-i6-19`) still use the old naming. Historical labels on prior snapshots, not the standardized contract surfaces.

## Inspected / ran

Read `traceability-i6-02.md`, `traceability-i6-01.md`, `acceptance-i6-04.md`, `review-i6-07.md`, `verification-i6-13.md`, `spec-review-i6-19.md`, relevant run.json records. Read edited lines in matrix/proof/product and `project.md:152`; grepped all change docs for duplicate/normalization wording — no contract-surface remainder. Ran `run_state.py check` → rc 0, v66, snapshot `802f31f2`, HEAD `77958ec2`; new gates correctly pending. Verified `project.md#plan-v1` anchor and whitespace/CRLF/final newline on the three docs.

## Code/tests unchanged

Files newer than 2026-12-07 09:31 are only docs and run records; newest `src`/`test` = `src/plan.rs` 08:57 / `test/plan.rs` 08:56; `Cargo.toml`/`Cargo.lock` 12-06. No source/test/dependency drift. `git status --porcelain` same 28-entry set as at review start. Prior conclusions (binary `1afcb9e3`, 550 tests, 322 PASS differential) apply to unchanged code; did not rerun full suite/clippy/verify.sh/differential.

## PDSA / lesson candidate

Plan: review a docs-only traceability re-edit for uniform/accurate wording and unchanged code/tests without duplicating full verification. Do: compared four surfaces to `project.md:152`, traced version labels to history, mtime drift sweep, whitespace/anchor checks, run_state check. Study: semantic core uniform; labels accurate; code/tests unchanged; no blocking. Act: PASS WITH NON-BLOCKING NOTES; no edits.

Lesson candidate: when a traceability edit is rejected for wording uniformity, verify the semantic term is uniform and trace record-version labels directly to run.json history, rather than trusting container phrasing or `git diff --check` on untracked docs. Evidence: only docs newer than 09:31; newest src/test 08:57; history shows a2ab56fa first at v60 and v66=802f31f2. Prevention: for untracked contract docs, use untracked-aware whitespace/link checks. Confidence: high for this snapshot; limits: mtime evidence assumes clock integrity; binary identity not re-proven here.
