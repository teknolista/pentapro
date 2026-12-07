# I6 independent review — review-i6-05 (overlap fix)

- Run: `engine-task-state`, record v48.
- Invocation: `review-i6-05`, role `factory_reviewer`, read-only.
- Input/tested snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- No repository edits, staging, commit or push. No acceptance authority inferred.

## Overlap fix — verified correct

- `src/plan.rs:236-238` — `normalized_scope` strips one trailing `/`.
- `src/plan.rs:240-264` — `validate_scope` reuses it; double trailing slash still invalid via the empty-segment check.
- `src/plan.rs:368-374` — `prefix_overlap` normalizes both operands before equality and `/`-boundary prefix checks, symmetric for trailing-slash spellings.
- `src/plan.rs:376-406` + callers `src/plan.rs:503-520` (`next`/`next --all`) and `src/plan.rs:712-724` (running transition) inherit the shared comparator.
- Non-overlap `src/shared/` vs `src/sharedness/` and sibling prefixes remain disjoint; identical scopes still conflict; overlap is still accepted at plan creation and `task validate` still reports `valid: true`.

Independent probes (44/44 assertions) confirmed conflict for all four parent/child spelling combinations (slash/slash, slash/plain, plain/slash, plain/plain), mixed identical scopes, and non-overlap for `src/shared/` vs `src/sharedness/`, plain vs plain, and sibling prefixes. `next --all` on overlap returned `tasks: []`, `conflicts: [["a","b"]]`, rc 1; the running transition returned `task_scope_overlap` with plan version unchanged and the child still `pending`. The prior bypass no longer reproduces.

## Regression test quality

`test/plan.rs:383-462` — `overlap_detection_normalizes_trailing_slash_across_next_and_running` exercises both trailing-slash pairs across `next --all`, `next` with a running peer, and the running transition; it also asserts no partial write (version 2, child pending) and the non-overlap case (rc 0, `task`, 2 tasks). This test genuinely fails against the old comparator's false negative for the slash/slash pair. Existing identical-scope coverage at `test/plan.rs:269-299` and human-output test at `test/plan.rs:1272-1450` are preserved. Plan suite rose 17 → 18 tests; no ignored/skipped tests.

## Human output / JSON parity — intact

Dispatch still routes non-`--json` through `print_human`; errors remain on stderr. Probes showed `task next --all` overlap = plain `Scope overlap between task pairs: a/b.` rc 1, and running-transition failure = empty stdout, plain `task_scope_overlap: …` on stderr rc 1. JSON shape/exit preserved (`status: scope_overlap`, `conflicts`, `tasks: []`, rc 1). The only intentional delta versus the prior snapshot is the overlap case now returning `scope_overlap`/rc 1 instead of `task`/rc 0 — the required fix. Adjacent human tests still pass.

## Non-blocking findings

1. Duplicate-free check is not normalized (`src/plan.rs:134`): a task may list both `src/x` and `src/x/` (probe: `task plan init` rc 0), despite `project.md:152` requiring a duplicate-free list of normalized prefixes. Pre-existing; same-task dedup only, no cross-task guard bypass.
2. New regression test does not cover asymmetric spellings (`src/shared/` vs `src/shared/deep`) or assert `conflicts` content/empty `tasks`; probes cover these and pass, but the suite has a gap.
3. Inherited review-i6-04 notes: human error-path coverage mainly via `--json`; `print_next` complete/blocked/in_progress/invalid branches and `run status/reconcile` plan-present human branches under-tested; `receipt exec` timeout/spawn wording; child-stream suppression not asserted; `receipt verify --repo` unused; deterministic receipt temp name; recursive `strict_json`; Linux/Unix assumptions; pre-existing missing-`--run-id` exit-class inconsistency (rc 1 vs usage rc 2). None block acceptance of this fix.
4. Process state: `verify-i6-11` and `differential-i6-03` were pending at review time; final verification remains an orchestrator/verifier gate. (differential-i6-03 subsequently passed.)

## Inspected / ran

Read `src/plan.rs`, `test/plan.rs`, `review-i6-04.md`, `fix-i6-10.md`, `verification-i6-10.md`, `run.json`, `change.md`, and the relevant `product.md`/`project.md`/`oracle-matrix.md` requirements (I6-R11, I6-PLAN-08/14/27/28, I6-BOUND-05/14).

Ran with `CARGO_TARGET_DIR=/tmp/opencode/review-i6-05/target`: `cargo test --offline --test plan` (18 passed); `cargo test --offline --test run_state --test tdd --test events --test receipts` (16/8/8/13); `cargo clippy --offline --all-targets -- -D warnings` rc 0; `cargo fmt --all --check` rc 0; independent probes (44 assertions + duplicate-scope, validate, JSON/human checks) all expected. Snapshot recomputed `acfdb787`, HEAD `77958ec2`.

## No repository changes

`git status --porcelain` stayed at the same 28 entries; `git diff --cached` empty; `git diff --check` rc 0; fingerprint and HEAD identical before/after. All effects under `/tmp/opencode/review-i6-05`.

## PDSA / lesson candidate

Plan: independently revalidate the blocking overlap fix, its regression quality, and unchanged human-output/JSON contract. Do: read contract/fix/review and changed code; ran focused suites, clippy/fmt, and 44+ black-box assertions across all spelling combinations and the three required paths. Study: shared normalization closes the bypass symmetrically; the new test is effective and additive; no regression appeared; remaining items are the pre-existing normalized-duplicate validation gap and coverage gaps. Act: no edits; report PASS WITH NON-BLOCKING NOTES.

Lesson candidate: when a validator normalizes a value, apply the same normalization to both duplicate detection and every safety comparator; cover asymmetric spelling pairs, not only both-slashed or both-plain forms, because a one-sided normalization bug can hide in the asymmetric case. Confidence: high; limits: single Linux snapshot, targeted probes, no adversarial race testing.
