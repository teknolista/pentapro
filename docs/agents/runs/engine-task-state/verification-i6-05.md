# I6 verification — verify-i6-05

- Run: `engine-task-state`, invocation `verify-i6-05`, record v25.
- Tested snapshot: `61c0e54dddd1beafab96dea541fe1d4aa536153fce296ec6c252507198e500f8`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL**
- Scope: independent read-only verification of the uncommitted I6 implementation. No repository file or Git-index changes were made; probes used `/tmp/opencode/verify-i6-05`.
- The interrupted `verify-i6-04` result was not used.

## Commands executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i6-05/target cargo clippy --offline --all-targets -- -D warnings` | exit 0, no warnings |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i6-05/target cargo test --offline` | exit 0; 509 passed, 0 failed across 17 test binaries |
| `bash scripts/verify.sh` | exit 0 |
| `python3 skills/software-factory/scripts/run_state.py check --project /home/dever/workspace/teknolista/pentapro --run-id engine-task-state` | exit 0; record v25; snapshot matches |
| `git diff --check` | exit 0 |

Environment: Linux, Rust/cargo 1.100.1, Python 3.12.6, Node v26.14.0. CI specifies Node 24; `verify.sh` passed under Node 26.14.0, so this is not an exact CI-runtime reproduction.

## Blocking findings

### B14 — Fingerprint and argv hashes diverge from Python for ASCII JSON metacharacters

A temporary Git tree containing `a"b.txt` produced Python fingerprint `9f70ff1f…` and Engine fingerprint `2d34b1c4…`. Path names containing `\`, newline, tab and control characters also diverged; space and valid non-ASCII names matched. For argv `/bin/echo a"b`, Python `argv_sha256` was `dc700b6b…` and Engine was `34444d91…`.

Root cause: `python_ascii_path` (`src/run_state.rs`) and `python_ascii_bytes` (`src/strict_json.rs`) emit ASCII bytes literally instead of JSON-escaping `"`, `\` and control characters. This violates I6-R1, I6-RUN-06/11, I6-R19 and the differential parity claim.

### B15 — `tdd: true` tasks can become `done` with no criterion evidence

A plan task with `tdd: true`, one criterion and `evidence: []` was recorded RED then GREEN; `task status … --status done` exited 0 and left evidence `[]`. `status_change` calls `criterion_green` for TDD tasks but skips `evidence_complete` (`src/plan.rs`). This violates I6-R12 and I6-PLAN-17 ("every criterion … valid evidence **and** a valid RED+GREEN chain"). The existing `red_green_and_environment_failure` test encodes this non-compliant behavior and passes.

### B16 — Plan reads accept a symlinked `plan.json`

With `docs/agents/runs/<run>/plan.json` symlinked to a file outside the project, `task plan show`, `task validate` and `task next` all exited 0 and read it. `read_plan` performs no regular-file/symlink/hard-link check. This violates I6-PLAN-18 and I6-ERR-04.

### B17 — Symlinked write-scope parents are accepted

In a repository with `link -> src`, `task plan init` accepted `"write_scopes": ["link/sub/"]`. `validate_scope` checks syntax only. This violates I6-R11 and I6-PLAN-07.

### B18 — Malformed receipts are accepted as criterion evidence

`task evidence --kind receipt` accepted a file containing only `{"git": {…valid fingerprint/head…}}` and linked it with defaulted `exit_code: 0`, `timed_out: false`; no `version`, `started_at`, `command`, or real receipt fields were present. `receipt_observed` does not call `validate_receipt`. This violates I6-EVID-02/I6-R13 and can let the evidence gate pass with an invalid receipt.

### B19 — TDD accepts a receipt path that is a final symlink

`tdd record … --receipt red-link.json`, where `red-link.json -> red.json`, exited 0 and appended the record. Only symlinked parents are rejected; the final receipt is read through. This violates I6-TDD-03 and I6-RECEIPT-20 (regular, single-link, non-symlinked TDD receipts).

### B20 — Malformed non-ASCII timestamps panic

`events append` with `occurred_at: "202é-12-06T21:00:00Z"` panicked at `src/time_util.rs:52` (`end byte index 4 is not a char boundary`) and exited 101 instead of returning a validation error. This affects events, receipt validation and TDD reads. This violates the native error contract and "no panic on user input".

### B21 — A large finite timeout panics

`receipt exec --timeout 1e308 …` panicked inside `Duration::from_secs_f64` and exited 101. I6-R18 requires a finite positive timeout; the implementation should reject an unrepresentable duration with a usage/validation error.

### B22 — Invalid `receipt exec` repository exits 1 instead of 2

`receipt exec --repo notgit …` exited 1 with `project_not_found`; the Python helper exits 2 for the same setup failure. I6-R27/I6-RECEIPT-19 require pre-spawn validation to exit 2. This is a residual of the prior pre-spawn exit-class issue.

## Criterion-to-evidence

| Criterion | Check / observation | Result | Gaps |
| --- | --- | --- | --- |
| SL1 — Git identity, fingerprint, run init/snapshot/check/save/status/reconcile, lock, strict JSON | `cargo test`; Python-vs-Engine snapshots; manual status probe | FAIL | B14 fingerprint divergence; B12 fixed. |
| SL2 — Events schema/transitions, append/summary, canonical JSONL | `test/events.rs`; full suite | FAIL | B20 timestamp panic reaches `events append`; normal append/idempotency/conflict tests pass. |
| SL3 — Receipt exec/verify, timeout/signals, publication, ancestry | `test/receipts.rs`; B11 probe; differential argv probe | FAIL | B14b argv hash divergence; B22 exit-class mismatch; B20 via `receipt verify`; normal receipt tests pass. |
| SL4 — Plan schema/DAG/scopes/next/status/evidence | `test/plan.rs`; manual plan probes | FAIL | B16 plan symlink; B17 symlinked scope; B18 invalid receipt evidence; N1/N2/N3. |
| SL5 — TDD append/order/classification/verify/plan integration | `test/tdd.rs`; manual TDD probes | FAIL | B15 TDD done without evidence; B19 TDD receipt symlink; B20 timestamp panic. |
| SL6 — Differential/black-box/regression/security sweep | `cargo test`, `bash scripts/verify.sh` | PARTIAL | All executed gates pass, but differential fixtures miss B14/B18/B19/B20/B21 cases; no full adversarial sweep. |

## B11–B13 confirmation

- B11 resolved: `receipt verify --receipt /tmp/.../outside.json --expect-exit 3` exited 0 and reported valid; a mismatched expectation exited 1.
- B12 resolved: a record with `snapshot: 42` produced `invalid_content` and exit 1 from `run status`, with no panic; the regression tests pass.
- B13 resolved: non-leading `show compat --json` reaches the native command (`project-not-found`) instead of the old `unsupported compatibility syntax` guard; leading `compat openspec …` still routes through the compat facade. The regression test is present and passes.

## Non-blocking notes and limits

- N1: `task next` returns `blocked`/`in_progress` responsible IDs in authored order, not sorted. Example: `["z","a"]` instead of `["a","z"]` (I6-PLAN-15).
- N2: Missing plan gives `io_error` from `task validate` and `task plan show`, while `task next` gives `plan_missing` (I6-ERR-02/I6-PLAN-23).
- N3: `task plan show/init/update` envelope `command` is `"task plan"` rather than the full subcommand.
- N4: Receipt `started_at` is emitted with up to 9 fractional digits while the Python helper emits microseconds; normalized by I6-X-01.
- N5: Coverage gaps: no differential fixture for ASCII quote/backslash/control paths or argv; no plan-file symlink test; no symlinked write-scope test; no malformed-receipt evidence test; no TDD receipt final-symlink test; no non-ASCII timestamp test; no huge-timeout test.
- N6: `plan_version: 0` is not rejected by `validate_plan`; only lower-level operations normally prevent it.
- N7: `validate_observed` does not type-check `interruption_signal`.
- Limits: Linux only; no macOS/Windows certification, no adversarial filesystem race testing, no full network/telemetry audit, no independent reviewer verdict, no developer acceptance, no Git delivery. Prior B1–B10 were not individually re-audited; the regression suite passed, and B22 indicates one prior exit-class concern remains.
- Repository status and fingerprint were unchanged after verification: final fingerprint `61c0e54d…`, `git diff --cached` empty.

## PDSA / lesson candidate

Plan: check the fixed snapshot against SL1–SL6, re-test B11–B13, and probe edge behavior beyond the green suite. Do: ran all required gates and targeted differential/negative probes. Study: B11–B13 are fixed, but eight blocking defects remain, mostly in canonicalization, plan/TDD path safety, evidence validation, and input panic handling. Act: no source/test edits were made; blockers are reported for the implementer/orchestrator.

Lesson candidate: differential fixtures must include JSON-metacharacter ASCII path and argv cases; canonicalization must escape ASCII `"`, `\` and control characters, not only non-ASCII. User-supplied timestamps must be validated without byte-slicing `str`, and `Duration` conversion must be bounded. Add negative fixtures for symlinked plan files, symlinked TDD receipts, malformed receipts used as evidence, and over-range finite timeouts; green suites that encode non-compliant behavior can otherwise mask contract failures.
