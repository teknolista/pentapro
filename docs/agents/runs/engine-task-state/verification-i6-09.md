# I6 verification — verify-i6-09 (final)

- Run: `engine-task-state`, invocation `verify-i6-09`.
- Input/tested snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Record: v39 at start, v40 at end (parallel review acceptance); source snapshot unchanged.
- Verdict: **PASS** — no blocking findings. All three `fix-i6-08` corrections are independently reproduced; B1-B6, the named deviations, B11-B23 and SL1-SL5 re-pass. SL6 remains **PARTIAL** only because the inherited required command `test/differential.py` cannot run without the pinned OpenSpec oracle.
- Read-only: no repository writes. Probes under `/tmp/opencode/verify-i6-09`.

## fix-i6-08 results

| Finding | Probe | Actual | Result |
| --- | --- | --- | --- |
| B4-R1 `run save` missing run | valid candidate/expect-version | rc 1 `run_not_found`, empty stdout, no run dir, no `.run.lock` | PASS |
| B4-R1 extra edge | existing empty run dir, no `run.json` | rc 1 `run_not_found`, no leftover `.run.lock` | PASS |
| B4-R2 `tdd record` missing run | missing run and receipt | rc 1 `run_not_found`, no run dir, no `tdd.jsonl` | PASS |
| status/reconcile unsafe plan | symlink, dangling symlink, hard link, directory × both | rc 1 `unsafe_path`, empty stdout; regular plan reports | PASS |
| status/reconcile unsafe events | symlink, dangling symlink, hard link, directory × both | rc 1 `unsafe_path`, empty stdout; regular events `open_invocations:1` | PASS |

Source inspection agrees: absent-run classification precedes `Lock::acquire` (`src/run_state.rs:880-889`); `tdd record` validates run identity before `read_plan` (`src/tdd.rs:258-262`); status uses shared lstat-based `read_plan` (`src/plan.rs:42-59`, `src/run_state.rs:1027-1055`); `open_invocations` lstat-refuses unsafe events (`src/run_state.rs:1085-1106`).

## Criterion table

| Criterion | Evidence | Result |
| --- | --- | --- |
| B1 plan-init pending/empty | done/empty rc 1 `plan_immutable_change`, no plan; pending control rc 0 | PASS |
| B2 dangling receipt destination | rc 2 before spawn; marker absent; symlink intact; no receipt | PASS |
| B3 plan path safety | 3 link kinds × next/tdd record/tdd verify = 9× rc 1 `unsafe_path` | PASS |
| B4 normative missing/invalid codes | no plan `plan_missing` ×3; missing run `run_not_found` ×9; missing receipt `receipt_missing` ×2; events `events_invalid`/`events_truncated` | PASS |
| B5 cycle diagnostics | sorted `["a","b"]` | PASS |
| B6 responsible IDs | blocked `["a","z"]`; in-progress `["a","r","z"]` sorted | PASS |
| D1 full envelopes | full subcommands | PASS |
| D2 `plan_version: 0` | invalid | PASS |
| D3 `interruption_signal` type | string rejected | PASS |
| D4 unknown flags | rc 2 | PASS |
| D5 summary later-null usage | keeps prior non-null value | PASS |
| D6 no-op status/evidence | `unchanged`, no version advance | PASS |
| D7 `tdd verify` shape | keys exactly `run_id,tasks`; no `all_green` | PASS |
| D8 reconcile malformed plan | `plan_invalid:true`, diagnostics, rc 1 | PASS |
| B11-B23 | all re-passed, including B14 Python parity, B15 TDD gate, B19/B23 symlink refusals, B20 no panic, B21/B22 exit classes | PASS |
| SL1 | run_state 15 tests, B12, B14 | PASS |
| SL2 | events 7 tests, B20 events, D5 | PASS |
| SL3 | receipts 12 tests, B11, B14 argv, B21, B22 | PASS |
| SL4 | plan 16 tests, B1/B3/B5/B6/B16/B17/B18/B23 | PASS |
| SL5 | tdd 7 tests, B15, B19, B20 TDD | PASS |
| SL6 | fmt, clippy, 542 tests, `verify.sh`, diff check pass; `test/differential.py` NOT RUN | **PARTIAL** (inherited) |

Probe totals: `probe-1` 67/67, `probe-2` 98/98, `probe-3` 58/58, plus B15 and empty-run-dir probes; no failures.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 542 passed, 0 failed, 17 binaries |
| `cargo test --locked --offline` | rc 0; 542 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 548 Markdown files, 1674 links/anchors, 26 version checks, 0 issues, 20 eval cases, one pre-existing Python skip |
| `run_state.py snapshot/check` | `ae3ce291`, HEAD `77958ec2`; check rc 0 (v39 start, v40 end) |
| `git diff --check` / `git diff --cached` | rc 0 / empty |
| `python3 test/differential.py …` | NOT RUN — no pinned OpenSpec checkout `f1cd852f…` found |

Focused suites: run_state 15, events 7, receipts 12, plan 16, tdd 7 — all pass.

Environment: Linux 6.8.0-155 x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0 (CI pins Node 24); Git 2.56.1.

## Non-blocking notes and inherited gaps

1. SL6 partial / inherited evidence gap: `test/differential.py` cannot run without the pinned OpenSpec oracle; keep recorded as blocked/partial, not passed.
2. Inherited summary ordering difference: invocations appended `b` then `a` give Engine `["a","b"]` (sorted by `invocation_id`) and Python `["b","a"]` (insertion order); payloads otherwise match; contract does not mandate array order. Recommend a recorded divergence or preserving encounter order.
3. Inherited conformance gaps: human non-`--json` output remains compact JSON (`I6-BOUND-05`); `receipt verify --repo` accepted but unused; deterministic receipt temp name; recursive `strict_json`.
4. Missing-input edge: `run save` with a missing `--input` can return `invalid_content` because two failed canonicalizations compare equal. No directory/lock side effect; valid-candidate B4-R1 passes.
5. Lock ordering edge: existing run dir without `run.json` returns `run_not_found` and leaves no lock; a stale `.run.lock` can return `run_locked` before reading the record.
6. Bookkeeping/parallel drift: `change.md`/`process.md` still carry final-review/implementation pending text; record advanced v39→v40 during the run; source snapshot unchanged.
7. Environment limits: Linux only; Node v26.14 vs CI Node 24; no adversarial filesystem-race testing.

## Tested snapshot and no-change confirmation

Start/end fingerprint `ae3ce291…`; HEAD `77958ec2`; `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty; `git diff --check` clean. No repository file, test, index, record or event was written by this role. The v39→v40 record change was made in parallel by the orchestrator/reviewer.

## PDSA / lesson candidate

Plan: independently verify the three `fix-i6-08` corrections and re-run B1-B6, named deviations, B11-B23 and SL1-SL6 on `ae3ce291`. Do: inspected contract/fix/source/regression tests; ran fmt, clippy (locked/unlocked), 542-test suites, `verify.sh`, run-state checks; executed 223 black-box probe assertions plus B15 and empty-run-dir probes and a summary-order comparison. Study: every assigned criterion passes; the fixes are ordered correctly; no regression or weakened test observed. SL6 is partial for the inherited oracle gap, and several non-blocking conformance/evidence items remain. Act: no edits; report PASS with non-blocking notes and route the differential-oracle and conformance-divergence decisions to the orchestrator/developer.

Lesson candidate: a missing-run fix that only creates the run lock later is incomplete unless absent state is classified before the first filesystem effect; likewise, read-only reporting commands must use the same lstat-based reader as writes. Evidence: B4-R1 `io_error`→`run_not_found`, B4-R2 `plan_missing`→`run_not_found`, and status/reconcile reading through links→`unsafe_path`. Pair negative link tests with a positive regular-file assertion (`plan_present:true`, `open_invocations:1`), since error-only tests do not exercise the success branch. Confidence: high; limits: Linux single snapshot, no adversarial race testing.
