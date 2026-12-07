# I6 independent implementation review — review-i6-01

- Run: `engine-task-state`, record v34.
- Invocation: `review-i6-01`, role `factory_reviewer`, read-only.
- Input snapshot: `2e67320e84c1d6c9ca15d6d179eb1fe28a5bac3dae090e55be9da4f933f35e4a`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL**
- No source, test, contract, run-record or Git-index changes. No acceptance, commit, push or publication authority inferred.

## Inspected and executed

Read the seven contract files, `run.json` v34, `verification-i6-05/06/07`, `spec-review-i6-13/14/15`, all new `src/{run_state,strict_json,time_util,events,receipts,plan,tdd}.rs`, their five test files, `Cargo.toml`, `test/differential.py`, and the Python helpers `run_state.py`, `run_events.py`, `command_evidence.py`.

Ran `cargo build --offline` (pass); `cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` (exit 0; 11/5/10/8/5); `run_state.py snapshot/check` (snapshot `2e67320e`, HEAD `77958ec2`, check rc 0); black-box probes in `/tmp/opencode/review-i6-01/`; `git status --porcelain` unchanged; `git diff --check` clean.

## Blocking findings

### B1 — `task plan init` accepts tasks that are not `pending` with empty evidence

`src/plan.rs:1030-1053` validates the candidate and checks `plan_version == 1`, then writes. It never enforces `project.md:160`: "New tasks start `pending` with empty `evidence`." A plan whose only task is `{"status":"done","evidence":[]}` is accepted by `task plan init` (rc 0). Afterwards `task next` returns `status:"complete"` and `task validate` returns `valid:true`, bypassing the done/evidence gate in `I6-PLAN-17`/`project.md:150` and the TDD done gate before any `task status`/`task evidence`/`tdd record` runs. `task plan update` correctly enforces pending/empty evidence for appended tasks (`src/plan.rs:1118-1130`); init does not.

### B2 — `receipt exec` runs the child when the receipt destination is a dangling symlink

`src/receipts.rs:116` uses `if receipt.exists()`, which follows symlinks. A dangling symlink at the destination reports false, so the child is spawned; publication later fails at `src/receipts.rs:267`. The Python helper uses `os.path.lexists` (`command_evidence.py:40`). `production.md:64` requires validating "absence of the destination … before any effect"; `I6-RECEIPT-01` requires an existing destination to be refused.

Probe: `ln -s /nonexistent-target.json receipt.json`; `pentapro receipt exec … -- sh -c 'echo ran > marker'` gave rc 2 `io_error: … File exists`, but `marker` was created and no receipt exists. Python gave rc 2 "receipt already exists" and no marker. This is a pre-spawn validation bug, not an unavoidable post-child publication failure. `test/receipts.rs:157` only covers an existing regular file, not a dangling symlink.

### B3 — Plan path safety is inconsistent; TDD follows a symlinked `plan.json`

`src/plan.rs:402` uses `path.exists()` in `next`; a dangling `plan.json` symlink is reported as `plan_missing`, while `task plan show`/`task status` correctly report `unsafe_path`. `src/tdd.rs:262` (`record`) and `src/tdd.rs:369` (`verify`) read `plan.json` with raw `fs::read`, bypassing `read_plan`'s symlink/hard-link checks. With `plan.json` symlinked to an external file, `tdd verify` read the external plan and reported its task/criterion rather than `unsafe_path`. `I6-PLAN-18` requires plan reads to reject symlinked/hard-linked/non-regular files; `I6-ERR-04` requires refusal of symlinked state/TDD paths. B16 covered only an existing-target plan symlink for `task plan show`/`validate`/`next`.

### B4 — The normative error catalog is not implemented for missing state or malformed events

`project.md:310` requires `run_not_found`/`plan_missing`/`receipt_missing`; `project.md:320` requires `events_invalid`/`events_truncated`.

| Probe | Actual | Contract |
| --- | --- | --- |
| `task plan show --run-id pr` with no plan | `io_error`, rc 1 | `plan_missing` |
| `task validate` with no plan | `io_error` | `plan_missing` |
| `task next --run-id nope` (missing run) | `io_error` | `run_not_found` |
| `task plan init --run-id nope` | `io_error` | `run_not_found`; `src/plan.rs:1049` is unreachable because `read_identity` fails first |
| `receipt verify --receipt nope.json` | `io_error` | `receipt_missing` |
| `tdd record … --receipt nope.json` | `tdd_receipt_mismatch` | `receipt_missing` never emitted |
| Events invalid transition/backward time/truncated last line | `invalid_content` | `events_invalid`/`events_truncated` |

`read_record` (`src/run_state.rs:672-678`) and `read_plan` (`src/plan.rs:42-44`) map `NotFound` to `io_error`. This is broader than N2: every missing run/plan/receipt path is affected; consumers cannot distinguish absent state from an I/O failure.

### B5 — Cycle diagnostics do not report sorted member IDs

`src/plan.rs:291` returns `"Dependency cycle at {id}"` and `src/plan.rs:317` returns `"Dependency cycle"`. With `a ↔ b`, diagnostics are `["Dependency cycle at b"]`, not the sorted members `["a","b"]`. `project.md:187` requires a cycle to report its sorted member IDs; `I6-PLAN-05`/`I6-R9` and `proof.md:64` confirm. The existing cycle test asserts only the `task_cycle` code (`test/plan.rs:240-267`).

### B6 — `task next` responsible IDs are not sorted (N1 is a contract violation)

`src/plan.rs:444-458` collects `blocked`/`in_progress` task IDs in authored order. Probe: blocked `tasks:["z","a"]`; in_progress `["r","z","a"]`. `project.md:188` requires "the sorted blocking task IDs" and "their sorted IDs"; `I6-PLAN-15` requires sorted blocking IDs. No divergence is recorded. N1 must be fixed or explicitly approved as a divergence.

## Non-blocking findings and contract deviations

1. N3 envelope naming: `src/plan.rs:858-859` builds `"task plan"` for all plan subcommands; `project.md:296` requires the full space-joined subcommand.
2. N6 `plan_version: 0`: `src/plan.rs:68-70` checks only that the value is an unsigned integer; `project.md:149` requires `>= 1`.
3. N7 `interruption_signal` type: `src/plan.rs:253-278` never checks the type; a string passes `task validate`.
4. Unknown flags accepted: `task next --bogus`, `task validate --bogus` exit 0; `task plan show --input x` ignores the flag. `I6-ERR-01` requires exit 2. Read-only commands, but a clear CLI-contract violation.
5. Event summary usage compatibility: `src/events.rs:404-430` uses `.rev().find_map(|u| u.get(key))`; an explicit later `null` wins, while Python `run_events.py:207-208` skips `None` and keeps the most recent non-null value. Probe: dispatch usage `{"input_tokens":10}` then completed `{"input_tokens":null}` yields Engine `null`, Python `10`.
6. No-op output shape: `task status`/`task evidence` return `{"changed":false,"plan":…}` (`src/plan.rs:931`); `project.md:166` says an identical update "returns `unchanged`".
7. `tdd verify` extra field: `src/tdd.rs:452` adds `all_green`; `project.md:300` documents `{run_id,tasks:[…]}` only, and `test/tdd.rs:192` encodes the deviation.
8. Human output: `src/plan.rs:1002`, `src/events.rs:577`, `src/tdd.rs:565`, `src/run_state.rs:1213/1296` print compact JSON for non-`--json` output; `I6-BOUND-05` says human output is plain English.
9. `run reconcile` hides a malformed plan: `src/run_state.rs:1015-1033` uses `if let Ok(plan)` and otherwise reports `plan_present:true` with no finding; corrupt `plan.json` → exit 0. `I6-RUN-33`/`I6-R5` require reporting.
10. `receipt verify --repo` is unused (`src/receipts.rs:358`); not clearly repo containment, but the flag is accepted and ignored.
11. N4 timestamp precision is the declared I6-X-01 normalization; acceptable.
12. Unix-only build: `src/{events,plan,receipts,run_state,tdd}.rs` use `std::os::unix` unconditionally while `libc` is `cfg(unix)`; the crate cannot compile on Windows despite I6-D-11's "modeled" wording. Residual portability gap.
13. Publication/write robustness: deterministic temp name in `src/receipts.rs:250-256`; `src/run_state.rs:735-737` leaves a temp file on write/sync failure. Low probability.
14. Deep JSON recursion: `strict_json` is recursive; very deeply nested input can overflow the stack rather than return a validation error. Not probed.

## Verifier-note assessment

| Note | Assessment |
| --- | --- |
| N1 sorted responsible IDs | Blocking under the approved text; probed unsorted. |
| N2 missing plan `plan_missing` vs `io_error` | Blocking, and broader: missing run/receipt codes are also wrong. |
| N3 envelope command naming | Nonconforming; fix with the same envelope pass. |
| N6 `plan_version: 0` | Nonconforming strict-format hole; fix in `validate_plan`. |
| N7 `interruption_signal` type | Nonconforming validation hole; fix with N6. |
| Unrun `test/differential.py` | Real gate/evidence gap; `proof.md:103-113` lists it as required. SL6 is PARTIAL; acceptance must record this as blocked, not passed. |
| `I6-P6`/`G-IMPL` drift | Bookkeeping; reconcile before acceptance/consolidation. |

## Test-quality assessment

Positive tests are generally good: byte differentials for init/events/receipts, final-symlink evidence tests, and B11-B23 regressions exist and pass. Gaps that allowed the findings above:

- no test for plan-init pending/empty-evidence enforcement (B1);
- no dangling-symlink destination test for `receipt exec` (B2);
- symlink tests use an existing external target, not a dangling one; TDD tests never symlink `plan.json` (B3);
- no missing-run/missing-plan/missing-receipt code assertions (B4);
- cycle test asserts only the code, not sorted members (B5);
- no blocked/in_progress ordering assertion (B6);
- no event-summary differential and no later-null usage case; `test/tdd.rs:192` encodes the undocumented `all_green` field.

## Acceptance truth

- G-REVIEW cannot pass on this snapshot while B1-B6 stand; `verify-i6-07`'s PASS WITH NON-BLOCKING NOTES does not cover these findings.
- The required-command set is not fully executed (`test/differential.py` unrun). That is an evidence/gate gap, not a source defect, but it must be recorded as blocked/partial rather than passed.
- The contract status surfaces still say final spec review/implementation pending. They do not authorize acceptance and should be reconciled by the orchestrator/developer.
- No developer acceptance, commit, push, merge, release or publication authority is inferred.

## PDSA / lesson candidate

Plan: independently test the verifier's non-blocking notes and defect-prone I6 surfaces on `2e67320e`, using the approved contract and Python helpers as oracles. Do: read all new modules/tests and the contract; built and ran the five I6 suites; ran targeted probes for plan authority, symlink/path handling, error codes, DAG diagnostics, CLI shapes, event summary usage and tamper validation. Study: the verifier's PASS missed blocking contract divergences — plan init accepting done/unevidenced tasks, receipt exec executing the child on a dangling symlink destination, inconsistent plan-read safety, missing-state error codes, and unsorted/absent DAG diagnostics. Act: no edits; report the corrected verdict and evidence.

Lesson candidate: destination-existence checks must use the oracle's semantics (lexists/symlink_metadata), not `exists()`; otherwise a dangling symlink passes pre-spawn validation and the caller's command runs before publication fails. Pair it with a negative test that asserts both the pre-spawn exit class and the absence of the child's side effect. Confidence: high; limits: Linux-only probe, single snapshot.
