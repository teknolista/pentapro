# I6 behavior and oracle matrix

Status: **contract text includes developer-approved I6-D-22; see `run.json` for gate state**. This matrix is normative for I6. Where an implementation convenience disagrees with a row, the row wins unless the developer accepts a recorded divergence.

## Oracle identity and recovery method

- **Run/events/receipts oracle:** the accepted Python helpers at the I6 base commit — `skills/software-factory/scripts/run_state.py`, `run_events.py`, `command_evidence.py` — plus their tests in `scripts/tests/test_factory_runs.py`, `test_factory_events.py` and `test_command_evidence.py`. Record their SHA-256 hashes before capture.
- **Plan/TDD oracle:** [project.md](project.md#plan-v1) and [project.md](project.md#tdd-v1). These are new Engine-owned formats with no prior implementation; they are validated by targeted black-box and Rust tests.
- **Method:** disposable Git projects with identical seeded content; run the Python helper or Engine; compare exit/channel/JSON or file bytes, normalizing only temporary roots, timestamps, durations and absolute paths in messages.
- **Coverage labels** (`i6-*`) are normative family labels, not literal test names. Exact cases are finalized during G-IMPL.

Legend: **S** supported in I6; **D** deferred/refused with an explicit diagnostic; **X** intentional recorded divergence; **O** out of I6 with another owner.

## ENG mapping

| Requirement | I6 rows | Disposition |
| --- | --- | --- |
| ENG-013 deterministic next task, immutable criteria, ownership, disjoint scopes, cycles/deps diagnosed | `PLAN-*`, `EVID-*` | S |
| ENG-014 run checkpoint CAS/versioning, writer ownership, fingerprints, stale gates, interrupted effects | `RUN-*` | S; no auto-repair/retry |
| ENG-015 append-only events, identity/idempotency/order, unknown outcomes/usage, requested vs observed | `EVENT-*` | S |
| ENG-016 criterion-to-evidence links, command receipts, no record execution | `EVID-*`, `RECEIPT-*` | S |
| ENG-029 TDD RED/GREEN/refactor vs environment failures, no retrospective fabrication | `TDD-*` | S |
| ENG-006/012 command inventory/facade | `BOUND-*` | only named native commands; accepted compat behavior unchanged; non-leading `compat` rejection narrows per I6-D-18 |
| ENG-027/028 mutation safety/no implicit activation | `RUN-*`, `ERR-*`, `BOUND-*` | S for I6 scope |

## 1. Git identity and fingerprint

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-RUN-01 | The project must resolve to the real Git top-level; a different explicitly selected root fails. | `run_state.py:project_root` | `i6-run-root` |
| I6-RUN-02 | `run init/check/save` and run-scoped plan/event/TDD commands require a symbolic branch; a detached HEAD is rejected there. `run snapshot` and `receipt exec` accept a detached HEAD, matching the helper. | `run_state.py:branch`; `run_state.py:snapshot` | `i6-run-branch`, `i6-run-detached-snapshot` |
| I6-RUN-03 | Active merge, cherry-pick, revert and rebase states are rejected before recording. | `run_state.py:project_root` | `i6-run-gitop` |
| I6-RUN-04 | Fingerprint inventory is `git ls-files --cached --others --exclude-standard -z`, split, de-duplicated, byte-sorted. | `run_state.py:snapshot` | `i6-run-inventory` |
| I6-RUN-05 | `docs/agents/runs/` entries and root `AGENTS.log`/`AGENTS.log.*` are excluded. | `run_state.py:snapshot` | `i6-run-exclude` |
| I6-RUN-06 | Each item hashes canonical `[path, kind, mode, sha256]` ASCII JSON plus newline; kind is `file`/`symlink`; mode is `regular`/`executable`/`link`. | `run_state.py:snapshot` | `i6-run-item-hash` |
| I6-RUN-07 | A symlink is hashed as its link target and never dereferenced; a symlinked parent before the project root is rejected. | `run_state.py:snapshot` | `i6-run-symlink` |
| I6-RUN-08 | A missing inventoried path is skipped, so committing a deletion preserves identity. | `run_state.py:snapshot` | `i6-run-deletion` |
| I6-RUN-09 | A file changing size/mtime/inode during capture fails the snapshot. | `run_state.py:snapshot` | `i6-run-unstable` |
| I6-RUN-10 | Unsupported file kinds fail explicitly. | `run_state.py:snapshot` | `i6-run-kind` |
| I6-RUN-11 | Non-ASCII and space-containing paths hash identically to Python (`os.fsdecode`/UTF-8 behavior). | `run_state.py:snapshot` | `i6-run-utf8` |
| I6-RUN-12 | The result is `{fingerprint, head}` with the same digest and `git rev-parse HEAD`. | `run_state.py:snapshot` | `i6-run-fingerprint` |
| I6-RUN-13 | Ignored and untracked-but-ignored files are outside the fingerprint; tracked and ordinary untracked files are inside. | `run_state.py:snapshot` | `i6-run-ignored` |
| I6-RUN-14 | The Engine takes the snapshot before running a receipt and records it in the receipt. | `command_evidence.py:main` | `i6-run-receipt-snapshot` |

## 2. Run record commands

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-RUN-15 | `run init` creates exactly the v1 envelope with `record_version:1`, state `INTAKE`, orchestrator default `main-session`, empty gates/tasks/operations/blockers, `next_action` `Define scope, required gates and role packets.`, the initial history entry and the observed repository identity. | `run_state.py:initialize` | `i6-run-init`, `i6-run-init-defaults` |
| I6-RUN-16 | `run init` refuses an existing run directory/record and never replaces it. | `run_state.py:initialize` | `i6-run-init-exists` |
| I6-RUN-17 | Run IDs are lowercase hyphen identifiers; the record file is `<runs>/<id>/run.json` with no symlinked parent. | `run_state.py:record_path` | `i6-run-path` |
| I6-RUN-18 | A record path that is a symlink, hard link or non-regular file is refused. | `run_state.py:record_path` | `i6-run-regular` |
| I6-RUN-19 | `run check` validates strict fields, schema 1, states, gates/tasks/operations and the current snapshot; it writes nothing. | `run_state.py:verify` | `i6-run-check` |
| I6-RUN-20 | A record whose snapshot differs from the current project fails `run check`; the Engine does not repair it. | `run_state.py:verify` | `i6-run-stale` |
| I6-RUN-21 | `run save` requires the candidate to preserve schema/run/repository/orchestrator and the exact prior history; the Engine increments `record_version` and appends history. | `run_state.py:save` | `i6-run-save` |
| I6-RUN-22 | `--expect-version` must equal the saved version; a stale or concurrent writer fails without replacing bytes. | `run_state.py:save` | `i6-run-cas` |
| I6-RUN-23 | The saved record is validated against the current snapshot; a changed source fails unless the candidate re-captured it. | `run_state.py:save` | `i6-run-save-stale` |
| I6-RUN-24 | A passed gate requires the current fingerprint and nonempty evidence; a stale passed gate is rejected. | `run_state.py:validate` | `i6-run-gate-stale` |
| I6-RUN-25 | A required gate cannot be `not-applicable`; optional not-applicable needs a reason. | `run_state.py:validate` | `i6-run-gate-na` |
| I6-RUN-26 | Done tasks require evidence; confirmed operations require observation; commit/push confirmation requires a revision. | `run_state.py:validate` | `i6-run-task-op` |
| I6-RUN-27 | `SHIP`/`DONE` reject blockers, uncertain operations, missing contracts/gates and non-passing required gates. | `run_state.py:validate` | `i6-run-ship` |
| I6-RUN-28 | `DONE` also requires every task done and every operation confirmed. | `run_state.py:validate` | `i6-run-done` |
| I6-RUN-29 | History versions are contiguous from 1 and the last entry equals the current record. | `run_state.py:validate` | `i6-run-history` |
| I6-RUN-30 | Duplicate JSON keys, unknown fields, non-finite numbers and wrong types are rejected. | `run_state.py:read_json`, `validate` | `i6-run-strict-json` |
| I6-RUN-31 | The shared lock is `.run.lock` created exclusively 0600; a held/stale lock yields `run_locked` and is never removed. | `run_state.py:locked` | `i6-run-lock` |
| I6-RUN-32 | A failed validation or save preserves the previous record bytes and releases the lock. | `run_state.py:save` | `i6-run-preserve` |
| I6-RUN-33 | `run status`/`run reconcile` perform no persistent mutation and take no lock; they report stale gates, blockers, uncertain operations, open invocations, plan presence/completion and duplicate run/plan task IDs. | contract | `i6-run-status`, `i6-run-plan-report` |
| I6-RUN-34 | Uncertain operations block `SHIP`/`DONE`; the Engine never retries, confirms or deletes them automatically. | `run_state.py:validate`; contract | `i6-run-uncertain` |
| I6-RUN-35 | `run snapshot`, `receipt exec` and read-only `run status`/`run reconcile` accept a detached HEAD; branch checks belong only to run init/check/save and run-scoped plan/event/TDD commands. | `run_state.py:snapshot`, `branch` | `i6-run-detached-snapshot` |
| I6-RUN-37 | `run status` exits 0 on a successful report even with findings; `run reconcile` exits 1 on findings; read/identity failures use the error envelope. | `project.md#plan-output-channels` | `i6-run-report-exits` |
| I6-RUN-36 | `run save` preserves candidate object member order and re-emits two-space JSON with `ensure_ascii=false` and a trailing newline; non-UTF-8 paths/argv use Python surrogateescape. | `run_state.py:atomic_write`, `snapshot` | `i6-run-key-order`, `i6-run-nonutf8` |

## 3. Invocation events

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-EVENT-01 | Events live in `events.jsonl` beside the existing run; an existing run identity and branch are required. | `run_events.py:run_target` | `i6-event-target` |
| I6-EVENT-02 | The file is regular, single-hard-link and non-symlinked; a changed file during inspection is refused. Creation uses 0600; an existing file's mode is not validated, matching the helper. | `run_events.py:read_events` | `i6-event-file`, `i6-event-existing-mode` |
| I6-EVENT-03 | Reading rejects a truncated final line, empty lines, invalid UTF-8, duplicate JSON fields and non-finite numbers. | `run_events.py:read_events` | `i6-event-corrupt` |
| I6-EVENT-04 | Base shape is `{schema_version,event_id,invocation_id,run_id,event_type,occurred_at}`; unknown fields fail. | `run_events.py:validate_shape` | `i6-event-shape` |
| I6-EVENT-05 | Timestamps use the pinned RFC 3339-like subset with a required offset (`T` or space, optional 1–9 digit fraction, `Z`/`±HH:MM`/`±HHMM`/`±HH`); this intentionally narrows the helper's broader `fromisoformat` acceptance (`I6-X-02`). Per-invocation timestamps may not go backward. | `run_events.py:timestamp`, `validate_history` | `i6-event-time`, `i6-event-time-grammar` |
| I6-EVENT-06 | `dispatch_requested` is the first event of an invocation and carries role/task/positive attempt/reason/expected outcome/input snapshot. | `run_events.py:validate_shape` | `i6-event-request` |
| I6-EVENT-07 | `dispatched` carries a nonempty observed agent identity. | `run_events.py:validate_shape` | `i6-event-dispatched` |
| I6-EVENT-08 | Allowed transitions match the request→dispatched→completed→accepted/rejected graph; terminal events end the invocation. | `run_events.py:TRANSITIONS` | `i6-event-transition` |
| I6-EVENT-09 | Task attempts increment from one for each new invocation; a retry uses a new invocation ID. | `run_events.py:validate_history` | `i6-event-attempt` |
| I6-EVENT-10 | A repeated event ID with identical content is idempotent (`unchanged`); conflicting content fails. | `run_events.py:append` | `i6-event-idempotent` |
| I6-EVENT-11 | A duplicate `event_id`/`invocation_id` with different content is rejected; history is not rewritten. | `run_events.py:validate_history` | `i6-event-conflict` |
| I6-EVENT-12 | Optional model/effort fields preserve requested versus observed; unknown values stay null/absent. | `run_events.py:validate_shape` | `i6-event-runtime` |
| I6-EVENT-13 | Usage accepts only input/output tokens and cost; tokens are nonnegative integers; cost is finite nonnegative. | `run_events.py:validate_shape` | `i6-event-usage` |
| I6-EVENT-14 | Unknown usage is `null`, never zero; missing keys stay absent. | `run_events.py:summary` | `i6-event-usage-null` |
| I6-EVENT-15 | Optional evidence is a list of nonempty locators; output snapshot is 64-hex; parent invocation is a valid ID. | `run_events.py:validate_shape` | `i6-event-optional` |
| I6-EVENT-16 | Appending writes one canonical compact JSON object with sorted keys, UTF-8, shortest round-trip finite numbers and a trailing newline, then fsyncs. | `run_events.py:append` | `i6-event-canonical` |
| I6-EVENT-17 | Summary exposes run ID, invocation count, role/outcome counts, open count, retry count, null project wall time and per-invocation fields. | `run_events.py:summary` | `i6-event-summary` |
| I6-EVENT-18 | Elapsed time requires observed dispatch and terminal timestamps; overlapping durations are not wall time. | `run_events.py:summary` | `i6-event-duration` |
| I6-EVENT-19 | Open invocations remain open; a missing terminal event is never filled in by the Engine. | `run_events.py:validate_history`; contract | `i6-event-open` |
| I6-EVENT-20 | The orchestrator alone appends; a role return is evidence, not authority to write shared events. | contract | `i6-event-owner` |
| I6-EVENT-21 | Terminal `outcome` is nonempty free text; only `event_type` is enumerated. A non-enumerated outcome accepted by the helper is accepted by the Engine. | `run_events.py:validate_shape` | `i6-event-outcome-text` |
| I6-EVENT-22 | Timestamp parsing accepts the pinned subset and rejects date-only/offset-less forms; exotic helper-accepted forms (basic/week date, comma fraction, arbitrary separator, >9-digit fraction, offset seconds) are rejected as `I6-X-02`. | `run_events.py:timestamp` | `i6-event-time-grammar`, `i6-event-time-narrowing` |
| I6-EVENT-23 | `events summary` follows the helper: it takes the shared lock for a consistent read and makes no state change. | `run_events.py:summary` | `i6-event-summary-lock` |

## 4. Command receipts

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-RECEIPT-01 | Receipt path parent must exist; a symlinked parent or existing destination is refused. | `command_evidence.py:main` | `i6-receipt-path` |
| I6-RECEIPT-02 | The repo must be the real Git root; the snapshot is captured before execution. | `command_evidence.py:main` | `i6-receipt-repo` |
| I6-RECEIPT-03 | Timeout is finite and positive; argv is nonempty; invalid input exits 2 before any receipt. | `command_evidence.py:main` | `i6-receipt-input` |
| I6-RECEIPT-04 | Execution uses the explicit argv array, cwd=repo, null stdin/stdout/stderr, no shell and no implicit environment change. | `command_evidence.py:main` | `i6-receipt-argv` |
| I6-RECEIPT-05 | Missing executable records 127; permission denial records 126; both return the same status. | `command_evidence.py:main` | `i6-receipt-spawn` |
| I6-RECEIPT-06 | Timeout kills the process group, waits, records 124 and `timed_out:true`. | `command_evidence.py:main` | `i6-receipt-timeout` |
| I6-RECEIPT-07 | SIGINT/SIGTERM are remembered, kill the group, publish the interruption signal and re-raise the wrapper signal after publication. | `command_evidence.py:main` | `i6-receipt-signal` |
| I6-RECEIPT-08 | A signal during spawn or after normal exit still reaches surviving group members. | `command_evidence.py:main` | `i6-receipt-group` |
| I6-RECEIPT-09 | Receipt v1 keys/order: version, started_at, duration_seconds, command{argument_count,argv_sha256}, exit_code, timed_out, interruption_signal, git{fingerprint,head}. A signal-terminated child stores the raw negative wait status; a timeout stores 124. | `command_evidence.py:main` | `i6-receipt-shape`, `i6-receipt-negative-exit` |
| I6-RECEIPT-10 | `started_at` is UTC ISO 8601; duration is monotonic elapsed rounded to six decimals. | `command_evidence.py:main` | `i6-receipt-time` |
| I6-RECEIPT-11 | `argv_sha256` hashes canonical ASCII JSON of the argument list with `,`/`:` separators; `argument_count` is the argv length. | `command_evidence.py:main` | `i6-receipt-hash` |
| I6-RECEIPT-12 | The receipt is published by same-directory temporary, fsync and hard link; an existing receipt is never overwritten. | `command_evidence.py:main` | `i6-receipt-publish` |
| I6-RECEIPT-13 | The receipt never contains stdout, stderr, environment, raw arguments, file names or credentials. | `command_evidence.py` docstring; contract | `i6-receipt-sanitized` |
| I6-RECEIPT-14 | `receipt exec` returns the child status, or 128+signal; setup/usage failures return 2 without a receipt. | `command_evidence.py:main` | `i6-receipt-exit` |
| I6-RECEIPT-15 | `receipt verify` validates shape/hash/path plus optional `--expect-exit`/`--expect-fingerprint`/`--expect-head`; it emits `{valid,receipt:{version,exit_code,timed_out,interruption_signal,git}}`, exits 0/1, and never executes or repairs. | contract | `i6-receipt-verify` |
| I6-RECEIPT-16 | A receipt proves only the observed subprocess outcome, not test semantics, environment completeness or acceptance. | contract | `i6-receipt-limits` |
| I6-RECEIPT-17 | Windows/macOS process-group behavior is modeled/unit-tested only; no native certification. | contract | `i6-receipt-platform` (D) |
| I6-RECEIPT-18 | Non-UTF-8 argv uses Python-compatible surrogateescape for the canonical hash on Unix; other hosts are a declared divergence. | `command_evidence.py:main` | `i6-receipt-nonutf8` |
| I6-RECEIPT-19 | `receipt exec` emits no native envelope and returns the child status (124 timeout, 126/127 spawn failure, 128+signal); pre-spawn validation also exits 2, so a child exit 2 shares the status; receipt publication is the normal-path distinction and a post-child publication failure is stderr with no receipt. | contract | `i6-receipt-cli-status` |
| I6-RECEIPT-20 | Receipt evidence and TDD receipts are regular, single-link, non-symlinked files with no symlinked parent. | `project.md#plan-v1`; `project.md#tdd-v1` | `i6-receipt-path-kind` |
| I6-RECEIPT-21 | A child that exits 2 propagates exit 2 and publishes a receipt; pre-spawn validation exits 2 without a receipt. The Engine never remaps a child status. | `command_evidence.py:main` | `i6-receipt-child-exit-2` |

## 5. Task plan and eligibility

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-PLAN-01 | `plan.json` is strict v1 with `schema_version`, `run_id`, `plan_version`, `tasks`; unknown fields fail. | `project.md#plan-v1` | `i6-plan-shape` |
| I6-PLAN-02 | The plan requires an existing matching run; a missing run fails without creating anything. | `project.md#plan-v1` | `i6-plan-run` |
| I6-PLAN-03 | Task/criterion/dependency IDs are lowercase hyphen IDs and unique across their namespaces. | `project.md#plan-v1` | `i6-plan-ids` |
| I6-PLAN-04 | Dependencies reference existing tasks, contain no self-reference or duplicates, and form an acyclic graph. | `project.md#dag-and-eligibility` | `i6-plan-deps` |
| I6-PLAN-05 | A cycle reports its sorted member IDs and no eligible task. | `project.md#dag-and-eligibility` | `i6-plan-cycle` |
| I6-PLAN-06 | Each task has exactly one nonempty owner. | `project.md#plan-v1` | `i6-plan-owner` |
| I6-PLAN-07 | Write scopes are normalized project-relative POSIX prefixes; absolute, empty, `.`/`..`, backslash or symlink-escaping scopes fail, and there are no duplicate write scopes after normalization within a task's list (`src/x` + `src/x/` fails). | `project.md#plan-v1` | `i6-plan-scope-grammar` |
| I6-PLAN-08 | A dependent task may reuse its predecessor's scope; scopes must be disjoint only among concurrently eligible tasks. Overlap is accepted at plan creation. `task next`/`--all` return data status `scope_overlap` with `conflicts`; the running transition fails with error `task_scope_overlap`. | `project.md#dag-and-eligibility` | `i6-plan-scope-overlap`, `i6-plan-scope-structural-ok` |
| I6-PLAN-09 | Criteria are nonempty, IDs unique, statements nonempty and evidence entries valid for their kind. | `project.md#plan-v1` | `i6-plan-criteria` |
| I6-PLAN-10 | `task plan init` writes version 1 and refuses an existing plan. | `project.md#plan-update-rules` | `i6-plan-init` |
| I6-PLAN-11 | `task plan update` is CAS on `plan_version` and additive only; existing structure/criteria cannot change or disappear. | `project.md#plan-update-rules` | `i6-plan-additive` |
| I6-PLAN-12 | New criteria may be added only to pending tasks; done tasks are immutable. | `project.md#plan-update-rules` | `i6-plan-add-criterion` |
| I6-PLAN-13 | `next` returns the eligible task with the smallest `(depth, id)`. | `project.md#dag-and-eligibility` | `i6-plan-next` |
| I6-PLAN-14 | `next --all` returns all eligible tasks in `(depth,id)` order only when the full active set is pairwise scope-disjoint; overlap yields data status `scope_overlap` with `conflicts` and no partial set. | `project.md#dag-and-eligibility` | `i6-plan-next-all` |
| I6-PLAN-15 | With all tasks done, status is `complete`; with unsatisfied dependencies, `blocked` plus sorted blocking IDs; with only running/blocked tasks, `in_progress` plus their IDs; invalid DAG is `invalid`. | `project.md#dag-and-eligibility` | `i6-plan-blocked`, `i6-plan-in-progress` |
| I6-PLAN-26 | `task next` exits 0 for `task`/`complete` and 1 for `blocked`/`in_progress`/`scope_overlap`/`invalid`. | `project.md#native-interface` | `i6-plan-next-exit` |
| I6-PLAN-28 | `task plan show` returns `{valid,plan}` (exit 0) for a readable invalid plan; `task validate` returns `{valid,diagnostics}` (0/1); `task status`/`evidence` use an error envelope with no write. | `project.md#plan-output-channels` | `i6-plan-channels` |
| I6-PLAN-27 | The active set for `task next`/`--all` and the `pending/blocked → running` transition includes all `running` tasks; `next`/`--all` return data status `scope_overlap` with `conflicts`, the transition fails `task_scope_overlap`, and `next` does not skip to a later task. | `project.md#dag-and-eligibility` | `i6-plan-running-scope` |
| I6-PLAN-16 | `pending` may become `running` only when dependencies are done; `running` may become `done` or `blocked`; `blocked` may return to `pending`/`running`; `done` is terminal. | `project.md#state-machine` | `i6-plan-state` |
| I6-PLAN-17 | `done` requires every dependency done and every criterion evidenced; `tdd:true` additionally requires a valid RED+GREEN chain per criterion. | `project.md#state-machine`; `project.md#tdd-v1` | `i6-plan-done` |
| I6-PLAN-18 | Plan reads/writes reject symlinked/hard-linked/non-regular files; writes are temp+fsync+rename and 0600. | `production.md#files-ownership-and-modes` | `i6-plan-io` |
| I6-PLAN-19 | Plan writes use the shared `.run.lock`; read-only show/validate/next do not. A held/stale lock fails without mutation. | `project.md#shared-lock-and-writer-ownership` | `i6-plan-lock` |
| I6-PLAN-20 | Evidence/status updates advance `plan_version` exactly once and preserve all other bytes logically. | `project.md#plan-update-rules` | `i6-plan-cas` |
| I6-PLAN-21 | Plan content is data; no criterion, scope or locator is executed. | `production.md#security-and-privacy` | `i6-plan-noexec` |
| I6-PLAN-22 | `run.json.tasks` and plan tasks are separate records: plan commands never rewrite `run.json`, `run save` never reads the plan, and `run reconcile` reports the relationship and duplicate IDs. | `project.md#plan-run-and-task-authority` | `i6-plan-run-authority` |
| I6-PLAN-23 | A missing plan yields `plan_missing`; `task plan show`/`task validate` still report an invalid plan, and no automatic repair exists. | `production.md#recovery-and-support` | `i6-plan-missing`, `i6-plan-invalid` |
| I6-PLAN-24 | `task plan update` may only append new tasks (`pending`, empty evidence) and criteria to pending tasks; it rejects status/evidence/identity changes. Identical status/evidence updates are no-ops and do not advance `plan_version`. | `project.md#plan-update-rules` | `i6-plan-update-fields`, `i6-plan-noop` |
| I6-PLAN-25 | `owner` is one nonempty text value; role identity is not validated, and immutability is enforced on Engine writes, not tamper-evident. | `project.md#plan-v1` | `i6-plan-owner-limit` |

## 6. Criterion evidence

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-EVID-01 | Evidence kinds are `receipt`, `test`, `review`, `document`; locators are existing repo-relative nonempty regular files. | `project.md#plan-v1` | `i6-evid-kind` |
| I6-EVID-02 | Receipt evidence requires the 64-hex SHA-256 of the receipt file bytes (not `command.argv_sha256`) and an `observed` object copied from the valid receipt. | `project.md#plan-v1` | `i6-evid-receipt`, `i6-evid-observed` |
| I6-EVID-03 | A missing or changed evidence target fails validation. | `project.md#plan-v1` | `i6-evid-missing` |
| I6-EVID-04 | An identical evidence link is idempotent; the same criterion/kind/locator with different content fails. | `project.md#plan-update-rules` | `i6-evid-duplicate` |
| I6-EVID-05 | Evidence is bound to a criterion that exists in the same task. | `project.md#plan-v1` | `i6-evid-criterion` |
| I6-EVID-06 | Removing or rewriting evidence is refused; the plan is append-only for evidence. | `project.md#plan-update-rules` | `i6-evid-immutable` |
| I6-EVID-07 | A task cannot become done with an unevidenced criterion. | `project.md#state-machine` | `i6-evid-done` |
| I6-EVID-08 | Evidence records the observed receipt exit/timeout/interruption/fingerprint/HEAD in `observed` without executing the receipt. | `project.md#plan-v1` | `i6-evid-observe` |
| I6-EVID-09 | Evidence does not prove semantic correctness or acceptance. | `product.md#in-scope-contract` | `i6-evid-limits` |
| I6-EVID-10 | Evidence paths outside the project, URLs, shell strings or command substitutions are refused, not executed. | `production.md#security-and-privacy` | `i6-evid-local` |
| I6-EVID-11 | Evidence targets are regular, single-link, non-symlinked files with no symlinked parent; receipt observations are copied and immutable. | `project.md#plan-v1` | `i6-evid-path-kind` |
| I6-EVID-13 | `task validate` and `task status done` re-hash receipt evidence; `task next` checks structure only; non-receipt evidence has no digest. | `project.md#evidence-verification-depth` | `i6-evid-depth` |
| I6-EVID-12 | `task evidence` reads the receipt but never executes it. | `project.md#plan-v1` | `i6-evid-noexec` |

## 7. TDD evidence

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-TDD-01 | `tdd.jsonl` v1 records are strict with schema, explicit `record_id`, run/task/criterion, phase, receipt path+hash and timestamp. | `project.md#tdd-v1` | `i6-tdd-shape` |
| I6-TDD-02 | The task/criterion must exist in the plan; a missing plan or criterion fails. | `project.md#tdd-v1` | `i6-tdd-plan` |
| I6-TDD-03 | The receipt must already exist, be a repo-relative regular file and match its SHA-256. | `project.md#tdd-v1` | `i6-tdd-receipt` |
| I6-TDD-04 | A future-dated receipt fails; timestamps use the pinned `I6-X-02` grammar with a required offset. | `project.md#tdd-v1` | `i6-tdd-time` |
| I6-TDD-05 | Phase is `red`, `green` or `refactor`; any other value fails. | `project.md#tdd-v1` | `i6-tdd-phase` |
| I6-TDD-06 | RED requires a positive exit outside 124/126/127, no timeout and no interruption; a negative signal exit is environment failure. | `project.md#tdd-v1` | `i6-tdd-red`, `i6-tdd-signal-red` |
| I6-TDD-07 | GREEN/refactor require exit 0, no timeout and no interruption. | `project.md#tdd-v1` | `i6-tdd-green` |
| I6-TDD-08 | Timeout, 124, 126, 127, negative/signal exit, interruption and future-dated receipts are `tdd_environment_failure`, never RED. | `project.md#tdd-v1` | `i6-tdd-environment` |
| I6-TDD-09 | RED may repeat before GREEN; a RED after GREEN fails. | `project.md#tdd-v1` | `i6-tdd-order` |
| I6-TDD-10 | GREEN occurs once per criterion; refactor follows GREEN and may repeat. | `project.md#tdd-v1` | `i6-tdd-once` |
| I6-TDD-11 | Record IDs are unique; identical duplicate appends are idempotent; conflicting IDs fail. | `project.md#tdd-v1` | `i6-tdd-idempotent` |
| I6-TDD-12 | Per-criterion timestamps may not go backward; the record is never edited or deleted. | `project.md#tdd-v1` | `i6-tdd-append` |
| I6-TDD-13 | The receipt HEAD must equal or be an ancestor of the current HEAD; unrelated history fails. | `project.md#tdd-v1` | `i6-tdd-ancestor` |
| I6-TDD-14 | `tdd verify` reports pending/red_only/green_observed/refactor_observed per criterion; environment failures are rejected at record time and are not persisted. | `project.md#tdd-v1` | `i6-tdd-verify` |
| I6-TDD-15 | `tdd:true` tasks require a valid RED+GREEN chain per criterion before done; refactor is optional. | `project.md#state-machine` | `i6-tdd-done` |
| I6-TDD-16 | The Engine cannot prove semantic assertion intent; this limit is emitted/documented. | `project.md#tdd-v1` | `i6-tdd-limits` |
| I6-TDD-17 | `--record-id` is explicit and unique; identical duplicate records are idempotent, conflicting IDs fail. | `project.md#tdd-v1` | `i6-tdd-record-id` |
| I6-TDD-18 | TDD lines use the canonical sorted-key compact JSON serialization and append/fsync with creation mode 0600. | `project.md#tdd-v1` | `i6-tdd-serialization` |
| I6-TDD-19 | GREEN requires a preceding RED; refactor requires a preceding GREEN. | `project.md#tdd-v1` | `i6-tdd-prerequisites` |

## 8. Interface, compatibility and boundary

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-BOUND-01 | New commands are native under `run`, `task`, `events`, `receipt` and `tdd`; `compat openspec` is untouched. | `project.md#native-interface` | `i6-bound-native` |
| I6-BOUND-02 | Native commands do not parse, validate, interpret or write `openspec/` content. The fingerprint may read inventoried bytes under `openspec/` without interpreting them. | `production.md#capacity-and-compatibility` | `i6-bound-openspec` |
| I6-BOUND-03 | Every native command except `receipt exec` uses 0/1/2; blocked/conflict/uncertain are JSON status/error codes. `receipt exec` propagates the child status without remapping (`124` timeout, `126`/`127` spawn failure, `128+signal`); pre-spawn validation also returns 2. | `product.md#interface-and-compatibility` | `i6-bound-exits`, `i6-receipt-child-exit-2` |
| I6-BOUND-04 | Native JSON uses `{schema_version,command,data}`; errors use `{schema_version,command,error:{code,message}}` on stderr with empty stdout. | `product.md#interface-and-compatibility` | `i6-bound-envelope` |
| I6-BOUND-05 | Human output is plain, deterministic and non-interactive; JSON has no ANSI. | `product.md#interface-and-compatibility` | `i6-bound-human` |
| I6-BOUND-06 | Python and Engine can operate on the same run sequentially; neither reads a plan it does not own; concurrent writers are excluded by the lock. | `production.md#capacity-and-compatibility` | `i6-bound-interop` |
| I6-BOUND-07 | Engine-controlled paths perform no network, telemetry, model call, host dispatch, Git publication or credential access. `receipt exec` runs caller-supplied argv with caller-owned effects and is not a sandbox. | `production.md#security-and-privacy` | `i6-bound-effects` |
| I6-BOUND-08 | Accepted I1–I5 behavior and existing accepted invocations remain unchanged and their suites stay green. The previously rejected non-leading `compat` token case changes per I6-D-18 and gains regression coverage. | `proof.md#test-layers` | `i6-bound-regression` |
| I6-BOUND-09 | `plan.json`/`tdd.jsonl` are ignored by the Python helpers and do not alter the source fingerprint (run directory excluded). | `production.md#files-ownership-and-modes` | `i6-bound-compat` |
| I6-BOUND-10 | No automatic migration, lock cleanup, record repair or effect retry is added. | `production.md#recovery-and-support` | `i6-bound-recovery` |
| I6-BOUND-11 | Only Linux is executed; macOS/Windows behavior is modeled and not certified. | `production.md#runtime-and-build` | `i6-bound-platform` (D) |
| I6-BOUND-12 | A fuller exit taxonomy, cross-run audit, caches, host adapters and remote evidence remain in later increments. | `product.md#out-of-scope` | `i6-bound-deferred` (O) |
| I6-BOUND-13 | Compat routing is narrowed to a leading `compat` token so I6 values and `receipt exec -- tool compat` work; existing valid invocations remain valid. | `project.md#native-interface` | `i6-bound-compat-routing` |
| I6-BOUND-14 | `--project` and `--json` are global for run-scoped commands; `receipt exec` has no envelope. | `project.md#native-interface` | `i6-bound-global-flags` |
| I6-BOUND-15 | `receipt verify` and `tdd verify` have defined data shapes and 0/1 exits; `receipt verify` reports the receipt file SHA-256 and supports `--expect-sha256`; `tdd verify` reports `latest_receipt` and the distinct `--expect-fingerprint`/`--expect-head`. | `project.md#native-interface` | `i6-bound-verify-shape` |
| I6-BOUND-16 | Dependency decisions state the evidence honestly: no independent audit, possible dependency `unsafe`/FFI, RustSec/cargo-audit required. | `project.md#dependency-decision` | `i6-bound-dependency-claims` |
| I6-BOUND-17 | The contract cites engine-foundation ADR-005 and maps to target-specification §5.4–5.6, 6.4–6.7, 7.1–7.2 and 9.x. | `project.md#baseline` | `i6-bound-traceability` |
| I6-BOUND-18 | Slices are `SL1–SL6`, acceptance scenarios `SC01–SC08`, and `S` is reserved for the matrix disposition. | `proof.md`; `process.md` | `i6-bound-naming` |

## 9. Errors and adversarial cases

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I6-ERR-01 | Unknown command/flag/argument shapes fail with exit 2 before any project or file effect. | contract | `i6-err-usage` |
| I6-ERR-02 | Missing run, plan, task, criterion, receipt or file yields a stable code, a target and an actionable message. | contract | `i6-err-missing` |
| I6-ERR-03 | A lock conflict and a CAS conflict are distinct codes (`run_locked`/`plan_version_conflict` and `run_version_conflict`); neither overwrites state. | contract | `i6-err-conflict` |
| I6-ERR-04 | Symlinked/hard-linked/non-regular state, event, TDD or receipt paths are refused. | `production.md#files-ownership-and-modes` | `i6-err-file-kind` |
| I6-ERR-05 | Traversal, absolute and escaping scope/evidence paths are refused before writes. | `production.md#security-and-privacy` | `i6-err-path` |
| I6-ERR-06 | Malformed/truncated JSONL is preserved and reported; no truncation or rewrite. | `production.md#recovery-and-support` | `i6-err-jsonl` |
| I6-ERR-07 | Duplicate JSON keys, unknown fields and non-finite numbers are rejected everywhere. | `project.md#run-v1-compatibility` | `i6-err-json` |
| I6-ERR-08 | Record/plan/evidence text containing shell metacharacters causes no execution and no side effect. | `production.md#security-and-privacy` | `i6-err-noexec` |
| I6-ERR-09 | A child that times out or is signalled leaves a publishable receipt when possible; a publication failure never triggers re-execution. | `production.md#receipt-operation` | `i6-err-receipt` |
| I6-ERR-10 | Concurrent cooperating writers serialize; a non-cooperating writer is outside the guarantee and is not claimed safe. | `project.md#shared-lock-and-writer-ownership` | `i6-err-concurrency` |
| I6-ERR-11 | A receipt cannot be used as proof of semantic test quality or acceptance. | `product.md#command-receipts` | `i6-err-claim` |
| I6-ERR-12 | No test may weaken an existing protected check or fixture to obtain green I6 evidence. | `proof.md#test-layers` | `i6-err-integrity` |
| I6-ERR-13 | Error codes for I6 conditions are catalogued by condition and exit class; additions require a contract update. | `project.md#error-and-outcome-catalog` | `i6-err-catalog` |
| I6-ERR-14 | `plan_missing`, invalid plans and recovery are explicitly reported; no automatic repair or replacement. | `production.md#recovery-and-support` | `i6-err-plan-recovery` |
| I6-ERR-15 | Plan/TDD immutability is write-enforced, not tamper-evident; criteria are execution-level, not canonical acceptance. | `project.md#security-and-trust-boundaries` | `i6-err-tamper-limit` |

## Divergences and deferrals

| ID | Disposition | Reason and owner |
| --- | --- | --- |
| I6-X-01 | Receipt timestamps/durations and temporary roots are normalized in differential evidence. | They are inherently observed values; shape and semantics are still compared. Owner I6. |
| I6-X-02 | Timestamp grammar intentionally narrows to the pinned RFC 3339-like subset; the helper accepts broader `fromisoformat` forms. | Canonical helper timestamps remain accepted; exotic forms are rejected and covered by paired accepted/rejected fixtures. Approved by the developer on 2026-12-06. Owner I6. |
| I6-DEF-01 | Richer exit taxonomy (3/4/5) is not introduced. | Requires a separate ADR; I6 keeps I1 classes and JSON status. Owner I7/I9. |
| I6-DEF-02 | macOS/Windows runtime certification is not claimed. | Only Linux is exercised; modeled behavior is labeled. Owner I9. |
| I6-DEF-03 | TDD cannot prove assertion semantics. | Deterministic evidence can validate receipt class/order only. Owner review/acceptance. |
| I6-DEF-04 | Plan/TDD formats are not available to the Python helpers. | They are Engine-owned additive records; helpers ignore them. Owner I6. |
| I6-DEF-05 | No automatic lock cleanup, record repair or effect retry. | Preserves history and avoids repeated external effects. Owner I7. |
