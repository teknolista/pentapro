# I6 correction — fix-i6-09 (human output)

- Run: `engine-task-state`, invocation `fix-i6-09`.
- Input snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- Resulting snapshot: `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- No contract, dependency or unrelated changes. No commit/push.

## Outcome

Plain-English human output implemented for every I6 command when `--json` is absent. JSON envelopes, data shapes and exit classes are unchanged.

Changed source: `src/run_state.rs`, `src/events.rs`, `src/receipts.rs`, `src/plan.rs`, `src/tdd.rs`.
Changed tests: `test/run_state.rs`, `test/events.rs`, `test/receipts.rs`, `test/plan.rs`, `test/tdd.rs`.

Examples from an actual demo run:

```
$ pentapro run snapshot
Snapshot: 6af3e9b15b182dbc22fd203db96f16b4d3cd64508df560bc2fa33e211d1c07da at HEAD 67e54a5b254a9a80e4b85b681e69b7d984d793f1

$ pentapro run status --run-id demo-run
Run demo-run: record version 1, state INTAKE
Snapshot: current
Blockers: none
Pending required gates: none
Uncertain operations: none
Unfinished run tasks: none
Open invocations: 0
Plan: absent
Plan unfinished tasks: none
Duplicate run/plan task IDs: none

$ pentapro task next --run-id demo-run
Next task: a (owner factory_implementer, scopes src/a/, criteria a-1)

$ pentapro receipt verify --repo "$D" --receipt "$D/receipt.json" --expect-exit 0
Receipt verified: exit 0, timed out false, sha256 8a036fc2...
Git: fingerprint 9377b3ec..., HEAD 67e54a5b...
```

`run reconcile` adds a final `Reconcile: consistent` or `Reconcile: findings present` line. Events, plan updates/status/evidence and TDD record/verify render one line per salient result, with no raw JSON.

## Tests added

Five behavioral tests, one per I6 area, asserting stdout is not JSON, contains the expected status/key fields, and is free of stderr noise:

- `human_output_is_plain_text_for_run_commands` (snapshot, init, check, status, save, reconcile)
- `human_output_reports_append_and_summary` (events append, duplicate append, summary)
- `human_output_for_exec_and_verify` (receipt exec, verify)
- `human_output_for_plan_commands` (plan init/update/show, validate, next, status, evidence, unchanged paths)
- `human_output_for_record_and_verify` (tdd record, unchanged record, verify red/green)

Existing tests were not weakened; tests needing exact data already use `--json`.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all` | rc 0 |
| `cargo fmt --all --check` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-09/target cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-09/target cargo test --offline` | rc 0; 547 passed, 0 failed |
| `CARGO_TARGET_DIR=/tmp/opencode/fix-i6-09/target cargo test --locked --offline` | rc 0; 547 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 552 Markdown files, 1674 links/anchors, 26 version checks, 0 issues; 20 eval cases |
| `run_state.py snapshot` | `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`, HEAD `77958ec2` |

## Remaining gaps

- Final differential rerun on the new snapshot is owned by `differential-i6-02`; the baseline oracle is ready.
- Inherited non-blocking items: `receipt verify --repo` unused, deterministic receipt temp name, recursive `strict_json`, Linux-only assumptions, summary invocation-array ordering.
- `receipt exec` now prints one success/status line on stdout in human mode; it still suppresses child stdout/stderr. `--json` behavior is unchanged.

## PDSA / lesson candidate

Plan: add per-module human renderers over existing result data, keep JSON paths untouched, add one focused human-output test per I6 area. Do: implemented renderers for run/task/events/receipt/tdd; added five tests. Study: all checks pass (547 tests twice, clippy, fmt, verify.sh). One new test initially failed because the save candidate file sat inside the snapshot fingerprint scope; moving it under the excluded run directory fixed the test, confirming the renderer was correct. Act: no contract/dependency changes; reported the differential/SL6 gap to the orchestrator.

Lesson candidate: when adding a human renderer for commands whose JSON payload is the authoritative result, test the renderer separately and place mutable test fixtures under the fingerprint-excluded run directory; an ordinary repo-root candidate file changes the snapshot and can make a CAS save fail for unrelated reasons. Confidence: high; limits: single Linux snapshot, no adversarial filesystem-race testing.
