# I6 correction — fix-i6-10 (scope overlap)

- Run: `engine-task-state`, invocation `fix-i6-10`.
- Input snapshot: `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`
- Resulting snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No contract, dependency or unrelated changes. No commit/push.

## Outcome

The blocking scope-overlap bypass from `review-i6-04.md` is fixed. Parent/child scopes now conflict consistently with or without a trailing slash across `task next`, `task next --all` and the `pending/blocked → running` transition.

Changed:
- `src/plan.rs` — added `normalized_scope()` and reused it in `validate_scope`; `prefix_overlap` normalizes both operands before comparison, so the shared `active_conflicts`/`scope_conflicts` path covers `next`, `next --all` and the running transition.
- `test/plan.rs` — added `init_two_task_plan()`/`start_running()` helpers and `overlap_detection_normalizes_trailing_slash_across_next_and_running`.

## Regression coverage

`overlap_detection_normalizes_trailing_slash_across_next_and_running` covers, for both `("src/shared/", "src/shared/deep/")` and `("src/shared", "src/shared/deep")`:

- `task next --all` → rc 1, `status: scope_overlap`.
- `task next` with an overlapping running task → rc 1, `status: scope_overlap`.
- `--status running` for the child → rc 1, `task_scope_overlap`, plan version stays 2, child stays `pending`.

Plus a non-overlap case (`src/shared/` vs `src/sharedness/`) asserting `next --all` returns rc 0, `status: task`, two tasks. Existing identical-scope coverage in `cycle_overlap_and_no_execution` is preserved.

Red/green: temporary reversion of only the comparison normalization made the new test fail (`next --all` `left: Some(0) right: Some(1)`); fix restored and the targeted plan suite passed 18/18.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all` | rc 0 |
| `cargo fmt --all --check` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-10/target cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-10/target cargo test --offline` | all suites ok, 0 failed |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-10/target cargo test --locked --offline` | all suites ok, 0 failed |
| `bash scripts/verify.sh` | rc 0, no failures |
| `run_state.py snapshot` | `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`, HEAD `77958ec2` |

## Confirmations

No commit/push; HEAD unchanged. No run-record/event-log edit. `git status --porcelain` remains the same 28 pre-existing entries; no new untracked artifacts.

## PDSA / lesson candidate

Plan: normalize scope spellings at the shared comparison boundary and cover all three required paths, including the non-trailing-slash form. Do: added `normalized_scope`, applied it in `validate_scope` and `prefix_overlap`, added the multi-path regression. Study: new test fails against the old comparison and passes with the fix; existing identical-scope/non-overlap behavior and full suites remain green. Act: no further correction; no contract conflict.

Lesson candidate: normalize a value at the same boundary where the validator normalizes it before any safety/eligibility comparison; accepting `src/shared/` while comparing raw `src/shared` creates a spelling-based guard bypass. Cover parent/child scopes in both trailing-slash forms for `next`, `next --all` and transitions. Confidence: high; limits: single snapshot, targeted suite plus full offline checks, no adversarial race testing.
