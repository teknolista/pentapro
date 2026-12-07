# I6 independent re-review — review-i6-03

- Run: `engine-task-state`, record v39.
- Invocation: `review-i6-03`, role `factory_reviewer`, read-only.
- Input/tested snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- No repository edits, staging, commit, push or publication. No acceptance authority inferred.

## Blocking findings

None. B4-R1, B4-R2 and the `run status`/`run reconcile` strict-read requirement are corrected on this snapshot and independently reproduced.

| Requirement | Evidence | Independent result |
| --- | --- | --- |
| B4-R1 `run save` missing run | `src/run_state.rs:880-889` classifies an absent run directory before `Lock::acquire`; `save_missing_run_returns_run_not_found_without_side_effects` (`test/run_state.rs:468`) | PASS — rc 1 `run_not_found`, empty stdout, no run directory, no `.run.lock` |
| B4-R2 `tdd record` missing run | `src/tdd.rs:258-262` calls `read_identity` before `read_plan`; `missing_run_reports_run_not_found_before_reading_plan` (`test/tdd.rs:587`) | PASS — rc 1 `run_not_found`, empty stdout, no run dir, no `tdd.jsonl` |
| `status`/`reconcile` unsafe plan | `src/run_state.rs:1027-1054` delegates to `crate::plan::read_plan` (`src/plan.rs:42`), which lstat-refuses symlink/dangling/hard-link/non-regular | PASS — symlink, dangling symlink, hard link and directory all rc 1 `unsafe_path`, empty stdout |
| `status`/`reconcile` unsafe events | `src/run_state.rs:1085-1106` lstat-refuses before `fs::read` | PASS — symlink, dangling symlink, hard link, directory and FIFO all rc 1 `unsafe_path`, empty stdout |
| Regular plan/events still report | `src/run_state.rs:1028-1049`, `1108` | PASS — valid plan gives `plan_present:true`, `plan_invalid:false`, `plan_unfinished_tasks:["a"]`; regular events give `open_invocations:1` |

No regression found in the save happy path (`init_check_save_and_cas`), TDD record path, malformed-plan report (`plan_invalid:true`, status rc 0 / reconcile rc 1), or `task plan init` → `run status` integration.

## Non-blocking findings

1. Positive-path test gap for the changed reader. `src/run_state.rs:1028-1049` (the `Ok(plan)` branch of the new `read_plan` call) is not directly asserted by any test; `reconcile_reports_a_malformed_plan` only exercises the `plan_invalid` branch, and unsafe tests exercise error branches. A regression that rejected or misread all valid plans would not fail the new tests. The branch was verified by probe; the suite should keep a valid-plan `status`/`reconcile` assertion.
2. Pre-existing missing-run precedence edge (not introduced by this fix): in the `save` CLI branch, `fs::canonicalize(input).ok() == fs::canonicalize(&target).ok()` (`src/run_state.rs:1311`) treats two failed canonicalizations as "same file". `run save --run-id never-created --input <missing>` returns `invalid_content` rather than a missing-state/`io_error` code. No directory/lock side effect; the B4-R1 probe with a valid candidate passes.
3. `run save` still acquires the lock before reading the record when the run directory exists but `run.json` is absent. The fix checks only `target.parent().is_dir()` (`src/run_state.rs:885`). With an empty existing run directory, the unlock/read path returns `run_not_found` and leaves no lock, but with a stale/held `.run.lock` it returns `run_locked` before discovering the missing record. No lasting side effect in the normal case; strict "record before lock" precedence remains an ordering gap if required.
4. Human non-`--json` output is compact JSON, not plain English (`src/run_state.rs:1249,1332`; `src/plan.rs:1046`; `src/events.rs:578`; `src/tdd.rs:578`) versus `project.md:296`, `I6-BOUND-05` and `I6-R28`. Inherited and state-safe, but an explicit contract norm: implement it or record an explicit developer-approved divergence before claiming full conformance.
5. `test/differential.py` remains unrun. No pinned OpenSpec checkout at `f1cd852f4edce22b8df9548a4df889172ca8ff25` exists in the environment (searched `/home`, `/tmp`, workspace). `proof.md:103-115` lists it as required and SL6 includes I1-I5 regression. It must stay recorded as blocked/partial, not passed; this blocks a full SL6/G-IMPL evidence claim and needs orchestrator/developer disposition.
6. Fresh verifier on this snapshot is still pending. `verify-i6-08` tested `26421213` and is stale; `verify-i6-09` is pending on `ae3ce291`. Under `proof.md`, G-VERIFY cannot pass until that report exists.
7. Inherited limits not touched: `receipt verify --repo` accepted but unused, deterministic receipt temp name, recursive `strict_json`, Unix-only source assumptions.

## Test-quality assessment

The four added tests are behavioral and substantive: they assert exit class, exact error code, empty stdout on refusal, absence of run-directory/lock/TDD side effects, refusal of symlink/dangling/hard-link/non-regular plan and events, and positive event counting. No existing test was weakened. Gaps: no positive valid-plan assertion for the changed `status` reader; no empty-existing-run-directory regression; the save test does not assert empty stdout; the TDD test does not assert `.run.lock` absence (read-only path, low risk).

## Inspected / ran

Read: contract `project.md` (storage, authority, error catalog, security), `production.md` (files/modes, run status/reconcile), `proof.md` (required commands/gates), `oracle-matrix.md` (`I6-ERR-*`, `I6-PLAN-18`, `I6-BOUND-*`), `verification-i6-08.md`, `fix-i6-08.md`, `review-i6-02.md`; `src/run_state.rs`, `src/plan.rs`, `src/tdd.rs`, `src/main.rs`, `test/run_state.rs`, `test/tdd.rs`.

Ran in `/tmp/opencode/review-i6-03`: `CARGO_TARGET_DIR=/tmp/opencode/review-i6-03/target cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` → 57 passed (15/7/12/16/7), 0 failed. Independent black-box probes: B4-R1, empty existing run dir, B4-R2, held-lock edge, regular valid plan/events, symlinked/dangling/hard-linked/directory/FIFO plan and events, malformed-plan report, `task plan init` → `run status`. Recomputed snapshot `ae3ce291`, HEAD `77958ec2`; `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty; `git diff --check` rc 0. Did not duplicate full `cargo test`, clippy, fmt, `verify.sh`, or `test/differential.py`.

## No-change confirmation

Start/end fingerprint identical (`ae3ce291`); HEAD unchanged; working-tree status identical (28 entries); Git index untouched. All probe artifacts are under `/tmp/opencode/review-i6-03`.

## PDSA / lesson candidate

Plan: independently re-test B4-R1/B4-R2 and the status/reconcile strict-read fix on `ae3ce291`, checking contract codes, side effects, positive paths and regressions. Do: read contract/fix/source/tests; ran the five focused suites and targeted black-box probes including FIFO, empty-run-dir, held-lock and valid-plan cases. Study: all three target findings are corrected with no observed regression; remaining issues are inherited conformance/evidence gaps and test-coverage gaps. Act: no edits; report PASS WITH NON-BLOCKING NOTES and route conformance/acceptance decisions to the orchestrator/developer.

Lesson candidate: a directory-existence preflight fixes the never-created `run save` case but is not equivalent to "read the record before locking"; an existing run directory without `run.json` still creates a transient lock first and can mask `run_not_found` with `run_locked`. Pair such fixes with (a) a positive valid-plan `status`/`reconcile` regression, since unsafe/error-only tests do not exercise the success branch of the new reader, and (b) an empty-run-directory case. Confidence: medium-high; limits: single Linux snapshot, no adversarial race testing.
