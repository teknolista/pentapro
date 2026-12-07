# I6 independent review — review-i6-06 (normalized duplicates)

- Run: `engine-task-state`, record v54.
- Invocation: `review-i6-06`, role `factory_reviewer`, read-only.
- Input/tested snapshot: `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- No repository edits, staging, commit or push. No acceptance authority inferred.

## Blocking findings

None. The developer's rejection item (`acceptance-i6-02.md:7`, `project.md:152`) is fixed.

`src/plan.rs:134` now inserts `normalized_scope(scope)` into `seen_scopes`, so `src/x` + `src/x/` collide in either order. `validate_plan` is used by init (`src/plan.rs:1291`) and update (`src/plan.rs:1327`) before any write. Rejection returns exit 1, `plan_invalid` / `Duplicate write scope` (`src/plan.rs:135`); init validates before acquiring its lock/writing (`src/plan.rs:1308-1309`); update aborts inside `mutate` before `atomic_write` (`src/plan.rs:618-619`).

## Independent evidence

- Current plan suite: **20 passed, 0 failed, 0 ignored** (`CARGO_TARGET_DIR=/tmp/opencode/review-i6-06/target cargo test --offline --test plan`); it was 18 tests on the prior snapshot, and only the two new test names were added.
- Black-box probe (separate temporary Git repos, 87 assertions): init/update both reject `["src/x","src/x/"]` and `["src/x/","src/x"]` with rc 1, `plan_invalid`, duplicate message, no plan file on init, unchanged plan bytes/version/task count and no `.run.lock` left on update; distinct scopes `["src/x","src/y"]`, `["src/shared/","src/sharedness/"]` and a lone `["src/x/"]` are accepted; exact duplicates and `src/x/` + `src/x//` remain rejected; cross-task identical scopes are still accepted at creation; `task validate` stays valid; `task next --all` returns `scope_overlap`/`conflicts: [["a","b"]]`/empty tasks rc 1; plain output is `Scope overlap between task pairs: a/b.`; the running transition still fails `task_scope_overlap` with plan unchanged at version 2 and `b` pending.
- Red-state check without touching the repository: copied `Cargo.toml`, `Cargo.lock`, `src/`, `test/` to `/tmp/opencode/review-i6-06/redcopy`, reverted only line 134 to the raw `scope.to_owned()` insert, ran the plan suite: **18 passed, 2 failed** — exactly the two new tests (`test/plan.rs:490`/`:564`, `left: Some(0), right: Some(1)`). Restored copy/current snapshot passes 20/20.
- Read-only behavior on an out-of-band plan containing duplicates: `task validate` rc 1 `valid:false`, `diagnostics:["Duplicate write scope"]`; `task plan show` rc 0 `valid:false`; `task next` rc 1 `status:"invalid"`; `task status` refuses with `plan_invalid` and leaves version 1 / pending.
- `cargo fmt --all --check` rc 0. Did not duplicate full cargo test, clippy, `verify.sh` or differential runs already recorded; `fix-i6-11.md`/`verification-i6-11.md` evidence remains applicable, subject to pending `verify-i6-12`.

## Non-blocking findings

1. Contract traceability gap: the normalized-duplicate rule exists only at `project.md:152`; `oracle-matrix.md:137` (`I6-PLAN-07`), `proof.md:10` and product R9 (`product.md:43`) describe invalid scopes but not duplicate-after-normalization. Recommend adding a matrix row/proof bullet during final spec reconciliation. Does not block the implementation fix.
2. Inherited coverage gap: the overlap regression (`test/plan.rs:383-462`) still does not assert asymmetric slash/plain spellings or `conflicts` content; prior probes/verification cover these. Not introduced by this fix.
3. Inherited review notes: human error-path/`print_next` branch coverage, receipt wording, child-stream suppression, etc. from `review-i6-05.md` remain open and unrelated; none block this change.
4. Minor test-strength note: the update distinct-scope control asserts success only, not resulting version 2; rejection cases assert unchanged version 1/task count, and the probe confirmed version 2.
5. Process state: `differential-i6-04` and `verify-i6-12` were pending at review time; final acceptance/consolidation/commit/push remain orchestrator/developer decisions.

## Inspected / ran

Read `src/plan.rs` validator/test/contract/records, `review-i6-05.md`, `fix-i6-11.md`, `verification-i6-11.md`, `run.json`, `acceptance-i6-02.md`. Ran plan suite, targeted probes, read-only invalid-plan probes, fmt check and isolated red-copy experiment under `/tmp/opencode/review-i6-06`.

## No repository changes

`git status --porcelain` stayed at 28 entries; `git diff --cached` empty; `git diff --check` rc 0; fingerprint/HEAD match. Only `/tmp/opencode/review-i6-06` used. No staging, commit, push, archive or run-record/event edit.

## PDSA / lesson candidate

Plan: independently verify the one-line normalization fix, init/update rejection and side effects, adjacent acceptance behavior and regression quality without duplicating full verification. Do: inspected validator/test/contract/records; ran plan suite, targeted probes, read-only invalid-plan probes, fmt check and isolated red-copy experiment. Study: behavior matches `project.md:152`; both orders fail with no write; distinct scopes, cross-task overlap, overlap guard and human output remain correct; new tests fail only when the fix is reverted. Act: no edits; report PASS with non-blocking notes.

Lesson candidate: when a one-line validator fix is justified mainly by new tests, reviewers can prove test effectiveness by copying the project outside the repository, reverting only the fix, and running the suite: expect exactly the new tests to fail and all pre-existing tests to pass. Evidence: red copy 18 pass/2 fail at the new tests; fixed snapshot 20/20. Confidence: high; limits: synthetic CLI tests on Linux, no adversarial filesystem/race testing.
