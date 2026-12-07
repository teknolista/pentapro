# I6 independent review — review-i6-04 (human output)

- Run: `engine-task-state`, record v44 (observed v45 after the parallel differential).
- Invocation: `review-i6-04`, role `factory_reviewer`, read-only.
- Input/tested snapshot: `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL for acceptance of this snapshot** because of one blocking plan-overlap guard bypass. The `fix-i6-09` human-output change itself is **PASS WITH NON-BLOCKING NOTES**. The blocking defect is inherited, not introduced by the renderer change.
- No repository edits, staging, commit or push. No acceptance authority inferred.

## Blocking finding — scope-overlap guard bypassed by accepted trailing-slash scopes

Violates `I6-R11`, `I6-PLAN-08`, `I6-PLAN-14` and `I6-PLAN-27`: overlapping write scopes must be rejected by `task next`, `task next --all` and the `pending/blocked → running` transition.

Evidence:
- `src/plan.rs:237` — `validate_scope` strips a trailing `/`, so `src/shared/` is accepted and stored as authored.
- `src/plan.rs:364-367` — `prefix_overlap` does not normalize: for `a="src/shared/"`, `b="src/shared/deep/"`, `b.strip_prefix(a)` yields `"deep/"`, which does not start with `/`, so the function returns `false`.
- `src/plan.rs:387-399` and callers at `src/plan.rs:502` (`next --all`) and `src/plan.rs:711` (`task status running`) inherit the false negative.
- `test/plan.rs:269-299` only exercises identical scopes (`src/shared/` vs `src/shared/`); there is no parent/child scope case.

Concrete failure scenario (independently reproduced):
1. `run init --run-id r --objective overlap`.
2. Plan tasks: `a` scope `src/shared/`, `b` scope `src/shared/deep/`, both pending. `task plan init` succeeds (overlap is allowed at creation).
3. `task status --run-id r --task a --status running --expect-version 1` → rc 0, plan version 2.
4. `task status --run-id r --task b --status running --expect-version 2` → expected rc 1 `task_scope_overlap`; actual rc 0, plan version 3, both running.
5. `task next --run-id r --all` → expected `status: scope_overlap` and rc 1; actual `status: task` and rc 0.

The same plan with `src/shared` and `src/shared/deep` (no trailing slash) correctly rejects. Impact: the planning guard against concurrent overlapping writes can be bypassed by an accepted scope spelling, silently, with rc 0 and a plan-version advance. The contract calls this a planning guard, not an OS sandbox, but it is still a safety-relevant guard failure.

Suggested correction: normalize both scopes before comparison (strip one trailing `/`, or store normalized scopes) and add parent/child trailing-slash regressions for `next`, `next --all` and the running transition.

## Human-output change — requested checks pass

| Check | Result |
| --- | --- |
| Every I6 command without `--json` emits plain text, not a raw JSON envelope | PASS — all dispatch paths call `print_human`; fallback is `"{command} completed."`; no human path contains a JSON envelope. |
| `--json` envelopes/data/exit classes unchanged | PASS — independently compared run snapshot/status, task next, events append/summary, receipt exec/verify, tdd verify. |
| Deterministic, no ANSI/color, non-interactive | PASS — no escape sequences or color; fixed line order, authored list order, sorted event counts; no stdin prompt. |
| No child stdout/stderr leakage from `receipt exec` | PASS — noisy child produced only the wrapper line; child stdio remains null; `--json` silent. |
| Errors remain on stderr | PASS — missing run, usage and validation errors print plain `code: message` on stderr with empty stdout; JSON errors remain envelopes on stderr. |
| No behavior/state/error-code/safety regression in renderers | PASS — renderers only read result data; exit classes preserved. |
| No test weakened; exact-data tests use `--json` | PASS — no ignored/disabled tests; existing exact-data assertions still use `--json`. |

Human probes passed for run snapshot/init/check/status/save/reconcile; events append/duplicate/summary; receipt exec (0, 3, 124, 127) and verify; task plan init/update/show, validate, next (task/blocked/in_progress/invalid), status, evidence; TDD record (red/green/duplicate) and verify (red_only/green_observed).

## Non-blocking findings

1. Human error paths are untested by the new suite; existing error tests use `--json`. Add one human error assertion per module (stdout empty, plain stderr, correct rc).
2. `print_next` branches are under-covered; only the `"task"` branch is tested. `complete`, `blocked`, `in_progress`, `scope_overlap` and `invalid` are probed but not in the suite.
3. `run status`/`reconcile` human plan branches are under-covered; only `Plan: absent` is tested.
4. `receipt exec` human wording is imprecise for non-child statuses: timeout prints `child exit 124`, missing executable `child exit 127`; no child exit occurred.
5. Child-output suppression is not asserted by the suite; the implementation is correct (probed).
6. `task plan show` human output for an invalid DAG says "invalid" but does not list diagnostics; the JSON shape is `{valid, plan}` per `I6-PLAN-28`, so the renderer has no diagnostics. Contract ambiguity/pre-existing shape issue.
7. Inherited items unchanged: `receipt verify --repo` accepted but unused; deterministic receipt temp name; recursive `strict_json`; Unix/Linux assumptions. `events summary` ordering is deterministic.
8. Differential status is no longer pending: `differential-i6-02` completed with 322 PASS/0 FAIL on snapshot `150dcd48`; the log ends with `PASS I4 families complete`. This reviewer did not run it; the orchestrator/developer should verify its own evidence.
9. Pre-existing exit-class inconsistency: `run status`/`reconcile`/`init` with missing `--run-id` return rc 1 `invalid_content`, while events/TDD/task missing-flag paths return rc 2. Unchanged by `fix-i6-09`; note for triage if `I6-ERR-01` covers missing required options.

## Test-quality assessment

The five added tests are behavioral and substantive: stdout not JSON, key fields, empty stderr on success/no-op, duplicate/unchanged paths. Exact-data assertions use `--json`. Gaps: no human error-path test; no `print_next` non-`"task"` branch test; no plan-present/invalid human status branch; no noisy-child suppression assertion; no parent/child trailing-slash overlap regression. The overlap test uses identical scopes only, which is why the guard bypass passed the suite.

## Inspected / ran

Read `product.md` (I6-R7–R29), `project.md` (output channels, native interface, plan scope grammar/output channels), `oracle-matrix.md` (I6-BOUND-05/-14/-15, I6-PLAN-08/-14/-26/-27/-28, I6-RUN-33/-37, I6-ERR-01), `acceptance-i6-01.md`, `fix-i6-09.md`, `review-i6-03.md`; all new source/tests and `main.rs`.

Ran `CARGO_TARGET_DIR=/tmp/opencode/review-i6-04/target cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` → 62 passed (16/8/13/17/8), 0 failed. Independent probes under `/tmp/opencode/review-i6-04/probe` for every human/JSON path, including the overlap bypass, noisy-child suppression, timeout/spawn statuses, missing-run errors and no-op paths. Recomputed snapshot `150dcd48`; `git status --porcelain` stayed at 28 entries; `git diff --cached` empty; `git diff --check` rc 0. Did not duplicate full cargo test, clippy, fmt, `verify.sh` or `test/differential.py`.

## PDSA / lesson candidates

Plan: verify every I6 human path, JSON/exit parity, determinism, stderr and child suppression; use targeted suites/probes; inspect the plan guard as a safety path. Do: read contract/fix/review/source/tests; ran 62 focused tests; probed all human paths, errors and a hidden overlap case. Study: `fix-i6-09` meets its requirements with no observed regression; the snapshot has a blocking inherited scope-overlap guard bypass and several human-renderer test gaps; the differential is complete. Act: no edits; report FAIL for snapshot acceptance and PASS for human output; route the overlap fix and test gaps to the implementer/orchestrator.

Lesson candidate 1: normalize a value everywhere the validator normalizes it, especially before safety/eligibility comparisons; a validator that accepts `src/shared/` but a comparator that only understands `src/shared` creates a spelling-based guard bypass. Add parent/child overlap tests in both trailing-slash forms for `next`, `next --all` and the running transition. Confidence: high; limits: single Linux snapshot, targeted probes, no adversarial race testing.

Lesson candidate 2: human-output tests should include at least one error path (stdout empty, plain stderr, correct rc) and each status branch of the renderer; success/no-op-only tests miss error leakage and branch regressions. Confidence: high; limits: same.
