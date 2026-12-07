# PRODUCTION — I6 build, operation, recovery and security

## Runtime and build

- Linux is the exercised runtime. macOS/Windows path, timestamp and process-group behavior is unit-modeled; no native certification is claimed (I6-D-11).
- Rust 1.100.1 with Cargo, edition 2024, offline locked builds. No Node.js is required to use I6; Node is needed only for the existing collection/plugin tests.
- Build and check:

```bash
cargo build --locked --offline
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
python3 test/differential.py <engine> <openspec-oracle> <node>
```

I6 differential parity is exercised by the Rust integration suites (I6-D-22); no separate `test/differential_i6.py` is required. See [proof.md](proof.md#required-commands-fixed-snapshot) for the complete required command set.

- Installation remains `cargo install --path . --locked`. The Engine never contacts a registry, model provider or update service at runtime.

## Files, ownership and modes

| Surface | Location | Mode and publication |
| --- | --- | --- |
| Run record | `docs/agents/runs/<run-id>/run.json` | created 0600; existing mode not validated; temp + fsync + atomic rename |
| Invocation events | `docs/agents/runs/<run-id>/events.jsonl` | created 0600; existing mode not validated; append + fsync; no rewrite |
| Task plan | `docs/agents/runs/<run-id>/plan.json` | 0600; temp + fsync + atomic rename |
| TDD records | `docs/agents/runs/<run-id>/tdd.jsonl` | created 0600; canonical JSONL; append + fsync; no rewrite |
| Shared lock | `docs/agents/runs/<run-id>/.run.lock` | 0600, create-exclusive; never auto-removed |
| Command receipt | Caller-selected path | 0600 from temporary; published by `hard_link`; never overwritten |

- The run directory is excluded from the source fingerprint. Adding `plan.json`/`tdd.jsonl` therefore does not silently invalidate gates, but their content is execution metadata, not a place to hide source or acceptance criteria.
- Existing files are read without rewriting. I6 never adds fields to `run.json` or events and never rewrites completed history.
- Refuse symlinked, hard-linked or non-regular state files and symlinked parents inside the project. Refuse active merge/cherry-pick/revert/rebase states. `run init/check/save` and run-scoped plan/event/TDD commands refuse detached HEAD; `run snapshot` and `receipt exec` accept it.

## Run checkpoint operation

1. `run snapshot` performs the read-only Git inventory and fingerprint; it writes nothing and accepts a detached HEAD. Branch identity is checked by `run init`/`check`/`save` and the run-scoped plan/event/TDD commands.
2. `run init` preflights the run ID, project root, branch, Git state and target absence; captures the initial snapshot; writes the complete v1 envelope with history entry 1 under the lock.
3. `run check` reads the saved record, re-validates the strict schema and current snapshot, project root and branch; it writes nothing and never repairs drift.
4. `run save` takes the shared lock, re-reads and validates the saved record, compares `record_version` to `--expect-version`, enforces immutable identity and exact prior history, copies the candidate, increments the version, appends the history entry, validates against the **current** snapshot, and publishes atomically.
5. Any source change requires a fresh snapshot. Passed gates from an older fingerprint cannot survive validation; the caller must re-run the affected checks and save a record whose passed gates carry the new fingerprint.
6. `run status`/`run reconcile` derive a report from the saved record and current snapshot; they accept a detached HEAD and never mutate state. They identify stale gates, unsatisfied required gates, blockers, uncertain operations and open invocations, but never change them.

## Task plan operation

1. `task plan init` validates the run identity and the complete plan against the live source, then writes version 1 atomically under the lock. New tasks are `pending` with empty evidence. Plan commands may read `run.json` only to validate run identity and branch; they never rewrite it and never use `run.json.tasks` as plan authority. `run save` never reads the plan; that separation is explicit.
2. Every task/evidence/status mutation re-reads the plan, validates it, checks `--expect-version`, applies only the permitted change, increments `plan_version`, validates again and publishes atomically. An identical status or evidence link is `unchanged` and does not increment.
3. `task validate` is read-only and reports structural and scope diagnostics even when the plan is invalid. Commands that require a valid DAG (`task status`/`evidence`) use an error envelope; `task next` returns data status `invalid` with the same diagnostics for a readable invalid plan. Scope overlap is reported as an eligibility warning, not a structural error.
4. `task next` is read-only: it computes depths, cycles, eligibility and scope conflicts, then prints one task or the complete/blocked/in_progress/scope_overlap/invalid status with `conflicts` when applicable.
5. `task status done` checks dependencies and evidence (including TDD chains when required) before the transition. It cannot mark a task done with missing evidence. A `done` task is immutable in I6.
6. `task evidence` verifies the referenced file exists and, for a receipt, that its v1 shape and SHA-256 match; it records the observed exit/timeout/snapshot without executing anything.

## Events operation

1. `events append` takes the run lock, re-reads the run identity and the complete existing JSONL history, validates the new event shape and transition, and either reports an identical duplicate as `unchanged` or appends one canonical line and fsyncs.
2. A conflicting duplicate, broken transition, backward timestamp, invalid attempt sequence, truncated file or invalid UTF-8 is rejected without modifying the file.
3. `events summary` follows the helper and takes the shared lock for a consistent read (no state change), then derives counts, open invocations, attempts, elapsed time where both dispatch and terminal timestamps exist, and observed/requested model/effort/usage. A truncated or inconsistent file is reported, not repaired.
4. Missing terminal events remain open. Unknown usage is `null`. The summary is derived evidence, not a second authoritative record.
5. The orchestrator appends events before dispatch and after observing the outcome. A failed terminal append leaves capture pending; it never triggers a re-dispatch or an invented outcome.

## Receipt operation

1. Validate repo/root, receipt path containment, absence of the destination, finite positive timeout and nonempty argv before any effect.
2. Capture the Git snapshot, record the UTC start and monotonic start, spawn the argv with null standard streams and a new process group (Unix).
3. On exit, timeout or signal, terminate the owned group as required, wait for the process and publish the v1 receipt atomically without overwriting.
4. Return the child status (or 128+signal). A signal-terminated child stores the raw negative wait status in `exit_code`. On spawn failure, record 126/127 and return the same status; on argument/setup failure, return 2 without a receipt. The child's own network/publication/credential effects are caller-owned; the Engine neither prevents nor attests them.
5. A receipt publication failure after the child ran is reported as an operational error. The child is not re-run to obtain a receipt.

## TDD operation

1. `tdd record --record-id ID` validates the plan task/criterion, explicit record identity, phase order, receipt path/hash and receipt exit class before appending. Identical duplicate IDs are `unchanged`; conflicting IDs fail.
2. RED is accepted only for a real failing receipt; environment-class failures are rejected and reported separately.
3. RED is required before GREEN and GREEN before refactor. GREEN/refactor require a passing receipt. Ordering and timestamps are enforced per criterion; backfilled phases fail. Negative/signal exits are environment failures, not RED.
4. `tdd verify` is read-only and reports `pending`/`red_only`/`green_observed`/`refactor_observed` plus explicit limits. It never edits or deletes a record and never invents an environment status.

## Recovery and support

- **Stale lock.** Inspect the recorded run and actual process/effect state. Remove only after confirming no writer is active and with the appropriate authority; the Engine will not do it.
- **Leftover temporary file.** A `.run-*`/`.plan-*`/receipt temporary may remain after a crash. Inspect it; it was never published and is safe to remove only after checking the destination.
- **Partial append.** A truncated `events.jsonl`/`tdd.jsonl` is preserved and reported. Reconcile the actual observation, then append only the missing real event/record; never truncate or rewrite history.
- **Failed save after an external effect.** Inspect the effect (commit/push/archive) first. Record the observed outcome in the operation; do not repeat the effect to make the record green.
- **Missing or invalid plan.** Task commands report `plan_missing` until an explicit plan exists. `task plan show` and `task validate` still report an invalid plan's diagnostics; I6 has no automatic repair or plan replacement.
- **Branch/root change.** The record is bound to the original root, branch and base commit. Reconcile identity explicitly; do not silently repoint a run.
- **Receipt hash mismatch.** Preserve the original receipt and the current bytes. Do not overwrite the receipt; investigate who changed it and record the gap.

Diagnostics use stable codes and actionable messages on stderr (or the JSON error envelope). Support requests should include the command, exit code and reported target.

## Security and privacy

- State and evidence are constrained to the selected project except the caller-chosen receipt path, whose parent is validated. No home-directory or global-config writes.
- Record, plan, event, TDD and receipt content is never executed. Only the explicit `receipt exec` argv is spawned; that child can perform any effect the caller supplies and is not sandboxed or attested.
- No credentials, environment dumps, stdout/stderr or raw prompts are stored. Receipts contain hashes and counts.
- Path traversal, symlink/hard-link substitution and concurrent cooperating writers are rejected or serialized. Adversarial replacement of a path between check and use is not fully prevented; descriptor-relative confinement is a later hardening gate.
- The Engine does not authenticate a human reviewer, a developer approval or a test's semantic intent. It records observations and enforces structure; reviews and acceptance remain human/role responsibilities. Plan/TDD immutability is enforced on Engine writes, not tamper-evident; a manual edit inside the run directory is not detected.
- No network, telemetry, background retry, automatic cleanup or remote support channel is added.

## Capacity and compatibility

- Operations are linear in the number of Git-inventoried files for snapshots and linear in task/event count for validation and summaries. No cache is added in I6 (I8 owns content-keyed caches).
- `plan.json`/`tdd.jsonl` are ignored by the Python helpers; the Python helpers remain usable for runs without a plan. A project may use either writer sequentially, never concurrently.
- Existing run records/events are read and extended without migration. A record that predates I6 simply has no plan; task commands report `plan_missing` until one is created explicitly. `run.json.tasks` and plan tasks are not auto-synchronized; `run reconcile` reports the separation.
- These native commands do not parse, validate, interpret or write OpenSpec content. The fingerprint reads inventoried bytes, including files under `openspec/`, without interpreting them; `compat openspec` behavior is unaffected.
