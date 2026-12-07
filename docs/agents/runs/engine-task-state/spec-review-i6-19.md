# I6 spec reconciliation — spec-i6-19 (traceability edit)

- Run: `engine-task-state`, record v60 (observed v62 at completion).
- Invocation: `spec-i6-19` (task `i6-spec-review-19`), role `factory_spec`, read-only.
- Input snapshot: `a2ab56fa5cfd1b832507181080d87c7be5dff29c95264f1940c8c7dadb1027a2`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. G-SPEC-REVIEW can pass on `a2ab56fa`.
- Traceability edit record: `traceability-i6-01.md` (`75e93bc6` → `a2ab56fa`).
- Read-only: no repository writes.

## Checks performed

1. Edit scope, byte-level. Recovered pre-edit blobs from the local session snapshot store; SHA-256 values match the `spec-i6-18` pins: matrix `641fcc60…`, product `c6244813…`, proof `f9be661b…`. Diff against current shows exactly four changed lines: `oracle-matrix.md:137`, `product.md:43`, `proof.md:10`, `proof.md:49`. No other contract text changed.
2. Accuracy against `project.md:152`: `write_scopes` is a duplicate-free list of normalized project-relative POSIX prefixes. The matrix row states the same per task with `src/x` + `src/x/`; proof item 4/family restate duplicate-after-normalization; product R9 adds duplicate-normalized scopes to validator diagnoses. Adds no new decision, gate or authority. The developer requested this correction in `acceptance-i6-03.md`.
3. Behavior reconstruction: `["src/x","src/x/"]` rejected at init/update; lone `src/x/` accepted; two tasks sharing `src/x` accepted at creation and become `scope_overlap`/`task_scope_overlap` at next/running. Matches project/matrix/product/proof. Behavior evidence unchanged and reviewed in `review-i6-06`; `verification-i6-13` records code/test bytes and binary identical to `75e93bc6`, 550 tests and collection gates passing.
4. Internal consistency: matrix I6-PLAN-07 covers within-task duplicates; I6-PLAN-08 and product R11 preserve cross-task reuse/overlap as an eligibility diagnostic; product R9 and proof item 4 repeat that overlap is not structural. No contradiction.
5. Links/anchors: 83 internal links across seven contract files plus `index.md`/`engine-roadmap.md`; 0 missing files, 0 invalid anchors. `project.md#plan-v1` resolves.
6. Gate-state ownership: G-SPEC-REVIEW remains "Tracked in `run.json` (authoritative)"; no contract file asserts a pass; G-DECISIONS is the only contract-marked Passed gate. No gate-state duplication added.
7. Matrix/decisions: 181 rows, 181 unique IDs; 22 `I6-D-*` decisions, max D-22, no D-23; ENG-013–016/029 mapped S. Unchanged by the edit.
8. Snapshot/record: `run_state.py snapshot` returns `a2ab56fa`/`77958ec2`; `check` rc 0, v62, state VERIFY, history contiguous, no passed gate off-snapshot. Current passes: `differential-i6-05`, `verify-i6-13`; `review-i6-07` and `spec-i6-19` were running.
9. Read-only: `git status --porcelain` hash unchanged; `git diff --cached` empty; `git diff --check` rc 0. No repository/run/event/index changes by this role.

## Blocking findings

None.

## Non-blocking notes

1. Within-task qualifier: matrix I6-PLAN-07 says "each task's list"; proof item 4 and product R9 say "duplicate write scopes after normalization"/"duplicate-normalized write scopes" without that qualifier. Because both preserve "scope overlap is an eligibility diagnostic" and I6-PLAN-08/I6-R11 accept cross-task overlap at creation, this is a clarity issue, not a contradiction. I7/acceptance-editorial improvement: "duplicate write scopes within a task's list."
2. Normalization definition: the `src/x/` example clarifies trailing slash normalization; `project.md:152` says "normalized" without defining the function. Implementation (`normalized_scope` strips one trailing slash) and tests confirm the interpretation; existing behavior, optional I7 refinement.
3. Terminology: "duplicate-normalized" (product), "duplicate … after normalization" (matrix/proof), "normalized-duplicate" (proof family) mean the same; standardize later if desired.
4. Record bookkeeping: packet v60; record v62. `spec-review-12` remains pending with spec-i6-18 evidence on `75e93bc6`. Record the new G-SPEC-REVIEW pass on `a2ab56fa` with this report; do not re-stamp the old gate. Acceptance should await `review-i6-07`.
5. Inherited: `change.md` review history stops at review 13 and says final spec review pending; process/proof/index/roadmap retain conservative Pending status cells. Reconcile at acceptance/consolidation, not for this gate.

## Item-by-item answers

1. Accurate trace, no new/contradictory requirement, decision or authority — confirmed. The rule predates the edit at `project.md:152`; the developer authorized the traceability correction; no D-23+ or new gate authority.
2. Matrix/proof/product consistent; links/anchors valid; no gate-state duplication — confirmed, with the within-task clarity note.
3. Contract text otherwise as reviewed in spec-i6-18; only traceability phrases changed — confirmed byte-level (exactly four lines; other six files plus index/roadmap hash-identical).
4. G-SPEC-REVIEW can pass on `a2ab56fa` — confirmed. Record on current fingerprint with this report; `review-i6-07` remains separate.

## No file changes

Read-only; no repository/run/event/index changes; fingerprint and HEAD unchanged. Only `/tmp/opencode` scratch copies used.

## PDSA / lesson candidate

Plan: verify the four traceability edits against `project.md:152`, prove only those lines changed, recheck consistency/links/gate ownership, bind to `a2ab56fa`. Do: recovered pre-edit blobs, matched spec-i6-18 pins, diffed; checked nine contract hashes, matrix IDs/decisions/ENG mapping, links/anchors, gate ownership, snapshot/check and Git state. Study: exactly four lines changed; edits restate the existing rule; no new decision/authority; internal consistency holds; one clarity note; record advanced v60→v62 but contract snapshot unchanged. No blocking findings. Act: no edits; PASS WITH NOTES.

Lesson candidate: recover pre-edit blobs to prove a documentation-only contract delta. Untracked contract files with no commit make ordinary `git diff` unavailable; when prior review pins exist, recovering pre-edit blobs enables an exact diff. Evidence: pre-edit matrix/product/proof blobs matched spec-i6-18 pins; diff showed exactly four lines; current snapshot `a2ab56fa`. Prevention: retain predecessor hashes and recover pre-edit blobs for docs-only contract edits. Confidence: high for this case; limits: depends on local snapshot availability and prior pins; one run; does not replace content review.
