# I6 correction — fix-i6-07

- Run: `engine-task-state`, invocation `fix-i6-07`.
- Input snapshot: `2e67320e84c1d6c9ca15d6d179eb1fe28a5bac3dae090e55be9da4f933f35e4a`
- Resulting snapshot: `26421213ce769294e01766916373ffea51ae1e3e50d0926111f5163adc35daae`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No contract, dependency, run-record or Git-index changes. No commit/push.

## Findings

| Item | Status | Implementation | Regression tests |
| --- | --- | --- | --- |
| B1 plan init pending/empty evidence | Fixed | `src/plan.rs` plan init rejects any task not `pending` or with nonempty `evidence` via `plan_immutable_change`; no plan written. | `plan_init_requires_pending_tasks_with_empty_evidence` (done/empty and pending/nonzero evidence) |
| B2 dangling receipt destination | Fixed | `src/receipts.rs` uses `fs::symlink_metadata`; any existing entry, including a dangling symlink, is `already_exists` before spawn. | `dangling_symlink_destination_is_refused_before_spawn` (exit 2, no receipt, marker absent) |
| B3 plan path safety | Fixed | `read_plan` is the shared safe reader (`NotFound → plan_missing`, symlink/hard-link/non-regular → `unsafe_path`); `task next`, `tdd record`, `tdd verify` use it. | Extended `plan_reads_reject_symlinked_and_hard_linked_files` (existing-target symlink, dangling symlink, hard link across show/validate/next); `tdd_commands_use_the_safe_plan_reader` |
| B4 normative missing/malformed codes | Fixed | `read_record` `NotFound → run_not_found`; `read_plan` `NotFound → plan_missing`; receipt verify/tdd record missing receipt → `receipt_missing`; event shape/order → `events_invalid`; truncated JSONL → `events_truncated`. | `missing_state_uses_normative_codes`, `missing_receipt_verify_uses_receipt_missing`, TDD missing-receipt assertion, `truncated_and_malformed_event_history_use_normative_codes`, updated event code assertions |
| B5 sorted cycle members | Fixed | `src/plan.rs` cycle/depths diagnostics report `Dependency cycle: ["a","b"]` with sorted members. | `cycle_diagnostics_report_sorted_members` |
| B6 sorted responsible IDs | Fixed | `src/plan.rs` `next` sorts `blocked`/`in_progress` IDs. | `next_blocked_reports_sorted_responsible_ids`, `next_in_progress_reports_sorted_responsible_ids` |
| N3 envelope naming | Fixed | Full space-joined subcommand (e.g. `"task plan show"`). | `plan_envelopes_and_unknown_arguments` |
| N6 `plan_version: 0` | Fixed | `validate_plan` requires `plan_version >= 1`. | `plan_validation_rejects_zero_version_and_wrong_interruption_type` |
| N7 `interruption_signal` type | Fixed | `validate_observed` accepts only null or integer. | Same test as N6 |
| Unknown flags/arguments | Fixed | `task next`, `task validate`, and per-subcommand plan flags reject extras with `usage_error` (exit 2). | `plan_envelopes_and_unknown_arguments` |
| Event summary explicit-null usage | Fixed | `src/events.rs` skips explicit null and keeps the most recent non-null value. | `summary_usage_skips_explicit_null_like_python` (Rust vs Python differential) |
| No-op status/evidence shape | Fixed | Identical updates return `{"status":"unchanged"}` and do not advance `plan_version`. | `identical_status_and_evidence_return_unchanged` |
| `tdd verify` `all_green` | Removed | Response back to `{run_id,tasks}`; CLI exit derives from criterion statuses. | Updated `red_green_and_environment_failure` |
| `run reconcile` malformed plan | Fixed | Reports `plan_invalid`/`plan_diagnostics` and includes it in findings (exit 1). | `reconcile_reports_a_malformed_plan` |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all` | Completed |
| `cargo fmt --all --check` | Passed |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-07/target cargo clippy --offline --all-targets -- -D warnings` | Passed |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-07/target cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` | Passed: 7 / 16 / 12 / 12 / 6 |
| `cargo test --offline` | Exit 0, all suites passed |
| `cargo test --locked --offline` | Exit 0, all suites passed |
| `bash scripts/verify.sh` | Exit 0 |
| `run_state.py snapshot` | `26421213ce769294e01766916373ffea51ae1e3e50d0926111f5163adc35daae`, HEAD `77958ec2` |

## Remaining limits

- Human non-`--json` output remains compact JSON, not plain English (`I6-BOUND-05`).
- `receipt verify --repo` is accepted but unused.
- Unix-only source assumptions; no Windows portability certification.
- Deterministic receipt temporary name and leftover-temp behavior on failure.
- Recursive `strict_json` can overflow on pathological nesting.
- `python3 test/differential.py …` was not executed; separate gate/evidence gap.

## PDSA / lesson candidate

Plan: address the six blocking review findings plus the listed low-risk deviations with regression tests, preserving contract and dependency scope. Do: centralized plan reading/error mapping, tightened CLI parsing and diagnostics, fixed receipt destination lexists semantics, normalized event error codes, sorted DAG diagnostics/IDs, removed `all_green`, added targeted black-box/differential tests. Study: initial focused run exposed one remaining `invalid_content` source for malformed event timestamps; mapped it to `events_invalid`. All five I6 suites then passed, followed by full/locked tests, clippy, fmt, and collection verification. Act: no contract or dependency change needed.

Lesson candidate: centralize state-file reads so missing-vs-unsafe-vs-invalid mapping is identical across read-only and write commands; otherwise one command reports `plan_missing` while another reports `unsafe_path`, and TDD may bypass path-kind checks entirely. Evidence: I6 review B3/B4 and the fixed plan/TDD readers. Confidence: high; limits: single repository/snapshot, Linux-only probes. Prevention: route every consumer through the owning reader and add cross-command symlink/hard-link/missing-state tests.
