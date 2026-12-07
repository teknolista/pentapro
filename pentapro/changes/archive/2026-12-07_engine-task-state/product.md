# PRODUCT — I6 deterministic task state, events and evidence

## Intent

I6 makes the factory's deterministic bookkeeping executable. Agents and humans still own semantic work, judgment and authorization; the Engine owns reproducible state transitions over files that already exist in a PentaPRO project.

The increment delivers five observable outcomes:

1. **A deterministic task plan.** A versioned DAG defines tasks, dependencies, one owner per task, disjoint write scopes and immutable criterion IDs. The Engine returns the next eligible task, or a precise diagnosis for cycles, unknown/unsatisfied dependencies and scope conflicts.
2. **Interoperable run checkpoints.** Native commands create, inspect, verify and compare-and-save `docs/agents/runs/<run-id>/run.json` with the same strict schema, identity, fingerprint, history, gate-staleness and operation rules as the existing Python helper.
3. **Append-only invocation events.** Native commands append and summarize `events.jsonl` with the same v1 identity, transition, idempotency, ordering, usage and configured-versus-observed-runtime semantics as the existing Python helper.
4. **Criterion evidence and command receipts.** Criterion IDs link to concrete repo-local evidence. A receipt command executes an explicit, trusted argv once; the receipt records the argv hash, input Git snapshot, timeout, exit code and interruption without storing output, environment or raw arguments. Arbitrary text from records is never executed.
5. **Honest TDD evidence.** RED, GREEN and refactor records are receipt-backed and ordered. Tool/environment failures (timeout, missing executable, permission denial, interruption) cannot be recorded as assertion RED, and the Engine never reconstructs a missing phase retrospectively.

The product goal is **ENG-013, ENG-014, ENG-015, ENG-016 and ENG-029**, not a generic workflow engine.

## Users and journeys

- **Orchestrator starting a run.** Creates the existing v1 run record, captures its input fingerprint, writes a task plan, and asks the Engine for the next task instead of choosing it by conversation order.
- **Orchestrator resuming.** Reads the current record, re-captures the source snapshot, sees stale gates and uncertain operations, and saves a corrected checkpoint only with the expected record version.
- **Orchestrator dispatching a worker.** Appends `dispatch_requested` before the dispatch, then `dispatched` with the observed agent identity. A crash leaves an open invocation, not an invented terminal outcome.
- **Verifier or reviewer.** Links a criterion to a receipt or a reviewed document, checks that the evidence still exists and still matches its recorded hash, and refuses completion when a criterion has no evidence.
- **Implementer practicing TDD.** Records a failing assertion receipt as RED, a later passing receipt as GREEN, and an optional refactor receipt. A broken toolchain is reported as an environment failure and does not satisfy RED.
- **Auditor.** Summarizes one run's invocations, usage (including unknown values), TDD chain and evidence coverage without executing record content and without cross-run aggregation.

## In-scope contract

The normative behavior table is [oracle-matrix.md](oracle-matrix.md). These requirements bind the increment.

### Run state and identity

- **I6-R1** `run snapshot` computes the same SHA-256 source fingerprint and HEAD as the Python `run_state.py snapshot` for the same Git-inventoried tree, including path/kind/mode/bytes hashing, symlink and deletion rules, and the `docs/agents/runs/` plus root `AGENTS.log*` exclusions. A detached HEAD is accepted by `run snapshot` (as by the helper). All run-scoped commands except `run snapshot`, `receipt exec` and the read-only `run status`/`run reconcile` diagnostics require a symbolic branch.
- **I6-R2** `run init`, `run check` and `run save` are fixture-compatible with `run_state.py` v1: the same strict envelope, immutable run/repository/orchestrator identity, monotonic `record_version`, preserved history, gate/task/operation validation, branch and project-root checks, and the same rejections. Native JSON output is the Engine envelope, not a byte copy of the helper's stdout.
- **I6-R3** `run save` is compare-and-swap on `record_version` under the shared per-run `.run.lock`; it rejects stale writers, concurrent writers, symlinked or hard-linked records and vanished/changed sources. A partially written record is never published.
- **I6-R4** A changed source snapshot invalidates passed gates: a passed gate must carry the current fingerprint, and saving after a change without re-gating fails. The Engine never re-stamps a gate automatically.
- **I6-R5** `run status` and `run reconcile` perform no persistent state mutation and take no shared lock. They report stale gates, unresolved blockers, open invocations, `uncertain` operations and, when a plan exists, plan completion without deriving one record from the other. Uncertain external effects require inspection and an explicit `run save`; the Engine never retries them or deletes a stale lock.
- **I6-R6** Native and Python writers target the same v1 files and the same `.run.lock`. They must never write the same run concurrently; the lock excludes cooperating writers, and a leftover lock is reported, never removed automatically. `run.json` schema remains version 1; I6 adds no fields to it.

### Task plan and next eligibility

- **I6-R7** A run-scoped `plan.json` v1 is a strict Engine-owned plan record containing the run identity, a monotonic `plan_version`, and tasks with `id`, `deps`, `owner`, `write_scopes`, `criteria`, `status`, `tdd` and `evidence`. Authority is explicit: `run.json.tasks` remains the run-level checklist owned by the Python v1 contract and is never auto-derived from or rewritten by plan commands; `plan.json` is authoritative for the change task DAG, eligibility and criterion evidence when a plan exists. `run save` does not read the plan, preserving helper compatibility. `run reconcile` reports plan presence/completion and duplicate task IDs without mutating either file. A `DONE` run record means run-level state is complete, not that plan tasks are complete; plan completion is reported by `task validate`/`task next`/`tdd verify`. The two records are not atomically synchronized in I6. Task commands report `plan_missing` until a plan is created explicitly; read-only `task plan show`/`task validate` still report an invalid plan.
- **I6-R8** Task and criterion IDs are lowercase hyphen identifiers and unique. Criterion IDs are immutable; a criterion's statement is immutable after first use. Existing tasks, dependencies, owners, scopes and criteria cannot be removed, renamed or reassigned; new tasks and criteria may be added only under the rules in [project.md](project.md#plan-update-rules). `owner` is one nonempty text value; the Engine does not validate role identity. Plan criteria are execution-level criteria; canonical acceptance criteria remain in the change contract.
- **I6-R9** The plan validator diagnoses duplicate IDs, self/unknown dependencies, dependency cycles (including the cycle members), duplicate write scopes after normalization within a task's list and invalid or escaping write scopes with stable codes. Scope overlap is not a structural plan error; it is an eligibility diagnostic (R10/R11). Read-only `task validate`/`task plan show` still report diagnostics for a plan whose DAG is invalid. The Engine never silently drops a task.
- **I6-R10** `task next` returns the deterministically first eligible task: `pending`, all dependencies `done`, ordered by dependency depth then task ID. `--all` returns all simultaneously eligible tasks only when their write scopes are pairwise disjoint; otherwise it returns status `scope_overlap`, reports the conflicting task pairs, and returns no partial runnable set. A single `task next` uses the same status when the selected task overlaps a running task. If no task is eligible, the status is `complete` when all tasks are done, `blocked` when pending tasks have unsatisfied dependencies, and `in_progress` when only `running`/`blocked` tasks remain, with the responsible task IDs.
- **I6-R11** Write scopes are project-relative POSIX path prefixes with no absolute path, empty segment, `.`/`..` escape or symlinked managed parent. Prefix matching is component-wise: `src/run` covers `src/run/...` but not `src/runner`. The active set is all `running` tasks plus the proposed eligible task(s); it must be pairwise scope-disjoint. A dependent task may reuse its predecessor's scope only after that predecessor is `done`. Overlap is rejected by `task next`, `task next --all` and the `pending/blocked → running` transition, not at plan creation. This is a planning guard, not an OS sandbox.
- **I6-R12** `task status` applies only the declared state machine (`pending → running|blocked`, `running → done|blocked`, `blocked → pending|running`, `done` terminal) under plan CAS. `done` requires every dependency to be done and every criterion to have valid evidence (and a valid RED+GREEN TDD chain when the task declares `tdd: true`).
- **I6-R13** `task evidence` links a criterion to a repo-local receipt, test record, review document or other existing document. A receipt link stores the SHA-256 digest of the receipt file bytes (not `command.argv_sha256`) plus a required `observed` object containing the receipt's exit code, timeout flag, interruption signal and fingerprint/HEAD. Duplicate identical links are idempotent and do not advance `plan_version`; conflicting identity or a missing evidence target fails. Evidence is not semantic proof and cannot be executed.

### Invocation events

- **I6-R14** `events append` and `events summary` are fixture-compatible with the Python `run_events.py` v1 schema, transition graph, task-attempt sequence, event-ID idempotency/conflict rules, usage restrictions and summary shape. Timestamp acceptance intentionally narrows to the pinned RFC 3339-like subset (`I6-X-02`); canonical helper timestamps are accepted, exotic `fromisoformat` forms accepted by the helper are rejected.
- **I6-R15** Events are append-only JSONL, one canonical compact object per line, created with mode 0600 and fsync'd, with no truncation, rewriting, automatic repair, empty lines or non-regular/symlinked/hard-linked files. An existing file's mode is not validated, matching the helper; creation uses 0600. A truncated final line is preserved and reported.
- **I6-R16** Unknown outcomes and usage stay unknown: a missing terminal event is open, and token/cost values that were not observed are `null`, never zero. `outcome` is a nonempty free-text value; only `event_type` is enumerated. `model_requested`/`effort_requested` and `model_observed`/`effort_observed` remain distinct; configured values never prove runtime selection.
- **I6-R17** The Engine records no host/model telemetry by itself. Only the orchestrator submits events; a role return is evidence, not authorization to write shared state.

### Command receipts

- **I6-R18** `receipt exec` runs exactly one explicit argv array in the selected Git root with stdin/stdout/stderr detached, a finite positive timeout, no shell, no implicit environment change and no record-supplied command text. Timeout, missing executable (`127`), permission denial (`126`), signals and ordinary exits are distinguished.
- **I6-R19** The receipt v1 document is fixture-compatible with `command_evidence.py`: UTC start, elapsed seconds, argument count, SHA-256 of the canonical JSON argv array, exit code, timeout flag, interruption signal and input Git snapshot. It excludes stdout, stderr, environment, raw arguments and file names.
- **I6-R20** A receipt is never overwritten and its parent may not contain symlinks. On Unix, timeout and SIGINT/SIGTERM terminate the owned process group; after publication the wrapper preserves its own signal status. Windows/macOS process-group behavior is modeled or unit-tested, not certified.
- **I6-R21** Receipts prove only the observed subprocess outcome. They do not prove environment completeness, absence of side effects, semantic test quality or acceptance.

### TDD evidence

- **I6-R22** `tdd record --record-id ID` appends `tdd.jsonl` v1 records that bind a task/criterion/phase to an existing command receipt by path and SHA-256. `record_id` is an explicit lowercase-hyphen identifier; an identical duplicate is idempotent and returns `unchanged`, while conflicting content fails. Phases are `red`, `green` and `refactor`; RED is required before GREEN, GREEN before refactor, RED may repeat until GREEN, GREEN occurs once, refactor may repeat.
- **I6-R23** A RED record requires a non-zero, non-timeout, non-interrupted receipt with a positive exit code outside `124`, `126` and `127`. A negative raw wait status (signal-terminated child) is environment failure, not RED. GREEN and refactor require exit code `0`, no timeout and no interruption. An environment-class receipt is rejected as `tdd_environment_failure`, never re-labelled as an assertion failure.
- **I6-R24** Records are ordered per criterion, timestamps may not go backwards, the receipt must already exist and its hash must match, and the receipt's HEAD must be an ancestor of the current HEAD or equal to it. The Engine rejects backfilled phases after a later phase and never synthesizes RED/GREEN history.
- **I6-R25** `tdd verify` reports `pending`, `red_only`, `green_observed` or `refactor_observed` per criterion. Environment-class attempts are rejected at `tdd record` time and are not persisted, so `tdd verify` does not invent an `environment_failure` status. It cannot prove that the test asserted the criterion's semantics; that limitation is explicit in output and documentation.

### Interface and compatibility

- **I6-R26** New commands are native (`run`, `task`, `events`, `receipt`, `tdd`) and never parse, validate, interpret or write `openspec/` content. The fingerprint reads inventoried bytes, including files under `openspec/`, without interpreting them. The `compat openspec` facade and accepted I1–I5 behavior are unchanged; I6-D-18 intentionally narrows only the previously rejected non-leading `compat` token case.
- **I6-R27** Every native I6 command except `receipt exec` keeps I1's `0/1/2` success/validation/usage classes; blocked, conflict and uncertain conditions are represented by stable JSON `status`/error codes and human text. `receipt exec` propagates the child status without remapping (`0`–`255`, `124` timeout, `126`/`127` spawn failure or `128 + signal` for signal termination) and emits no native envelope. Pre-spawn validation also returns `2`; a child that legitimately exits `2` therefore produces the same process status. Receipt publication is the normal-path distinction; a post-child publication failure is reported on stderr with no receipt. A fuller exit taxonomy remains an ADR owned by a later increment.
- **I6-R28** Native JSON uses the I1 envelope `{schema_version, command, data}` and errors use `{schema_version, command, error:{code,message}}` on stderr with empty stdout. Human output is plain, deterministic and non-interactive; JSON is never decorated with ANSI.
- **I6-R29** Engine-controlled code paths perform no network, telemetry, model call, host dispatch, Git publication, credential access or database write. `receipt exec` is the one process executor: it runs caller-supplied, trusted argv with caller-owned effects and is not a sandbox. No receipt proves the absence of side effects.

## Out of scope

- Approval-to-archive/commit/push authority, loss-aware consolidation and delivery closeout (I7).
- Host capability discovery, agent dispatch, model routing, budget enforcement, setup/package automation, metrics aggregation and lessons adoption (I8).
- Networked update/install, release packaging, full parity ledger and 1.0 certification (I9).
- Schema/artifact CRUD, TUI, background services, remote stores, cross-run audits, automatic lock cleanup, automatic record migration and semantic test verification.
- Changing the Python helper formats or replacing the helpers as the canonical contract for `run.json` and `events.jsonl`.
