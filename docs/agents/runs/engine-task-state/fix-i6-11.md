# I6 correction — fix-i6-11 (normalized duplicate scopes)

- Run: `engine-task-state`, invocation `fix-i6-11`.
- Input snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- Resulting snapshot: `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No contract, dependency or unrelated changes. No commit/push.

## Outcome

`project.md:152` requires `write_scopes` to be duplicate-free after normalization; the check compared raw strings, so `src/x` + `src/x/` passed. `src/plan.rs:134` now inserts `normalized_scope(scope)` into the seen-set, so both orders fail with `plan_invalid` / `Duplicate write scope`. The shared `validate_plan` path covers `task plan init` and `task plan update`.

Changed: `src/plan.rs` (one-line validator change) and `test/plan.rs` (two regressions plus a helper).

## Regression coverage

- `plan_init_rejects_write_scopes_that_are_duplicates_after_normalization` — rejects `["src/x","src/x/"]` and `["src/x/","src/x"]` with `plan_invalid` / `Duplicate write scope` and no plan file; accepts `["src/x","src/y"]` and `["src/shared/","src/sharedness/"]`.
- `plan_update_rejects_write_scopes_that_are_duplicates_after_normalization` — same both-order rejection when appending a task; plan stays at version 1 with one task; accepts the distinct control.
- Existing `overlap_detection_normalizes_trailing_slash_across_next_and_running` still passes, confirming cross-task overlap at creation remains legal.

Red/green: temporary reversion of the one-line fix made both new tests fail (`left: Some(0), right: Some(1)`); fix restored and both pass.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all` | rc 0 |
| `cargo fmt --all --check` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-11/target cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-11/target cargo test --offline` | rc 0, 17 suites ok, 0 failures |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-11/target cargo test --locked --offline` | rc 0, 17 suites ok, 0 failures |
| `bash scripts/verify.sh` | rc 0; one pre-existing Python skip |
| `run_state.py snapshot` | `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`, HEAD `77958ec2` |

## Confirmations

No commit/push/merge/archive; no run-record/event-log edit. No contract, dependency or unrelated file changed. Working tree retains the pre-existing unrelated modifications.

## PDSA / lesson candidate

Plan: apply the smallest normalization-aware duplicate check in the shared validator; cover init/update, both orders and non-duplicate controls; preserve cross-task overlap. Do: one-line fix + two tests. Study: genuine red before the fix and green after; clippy, both test modes and `verify.sh` pass; no unexpected failures. Act: no further correction within scope; the pre-existing skip is unrelated.

Lesson candidate: when a spec says "normalized", apply the same normalizer to all checks on that field (duplicate, overlap, comparisons), not just the most visible one. Evidence: `src/x` + `src/x/` passed until `normalized_scope` was used in the duplicate set; red→green. Confidence: high; limits: synthetic CLI tests on Unix, no code change beyond the validator line.
