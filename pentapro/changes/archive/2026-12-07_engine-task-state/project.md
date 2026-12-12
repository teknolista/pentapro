# PROJECT — I6 architecture, formats and invariants

## Baseline

Accepted Rust Engine in `src/`: `main.rs` (native CLI and compat router), `native.rs` (I1 init/new/list/show/validate), `compat.rs` plus `compat/` (I2–I5 OpenSpec parity), `spec_parser.rs`, `validation_core.rs`, `validation_schema.rs`, `manifest.rs`. Tests are in `test/*.rs`, `test/differential.py` and `test/fixtures/`.

The canonical execution formats remain the Python helpers in `skills/software-factory/scripts/run_state.py`, `run_events.py` and `command_evidence.py`. The governing decision is **engine-foundation ADR-005** (not the target specification's unrelated ADR-005): port by fixture-backed equivalence before Engine-owned writers, and never allow concurrent writers. I6 adds new Engine-owned run-scoped records for task plans and TDD evidence; it does not change `run.json` v1 or `events.jsonl` v1.

Target-specification trace: [§5.4 domain model](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§5.5 persistence/invariants](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§5.6 adapter contract](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§6.4 state machine](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§6.5 roles](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§6.6 reference flows](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§6.7 budgets](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§7.1–7.2 CLI/JSON](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md) and [§9 verification/proof](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md).

## Module design

Keep one synchronous binary, no async runtime, database or daemon.

```text
src/
  main.rs                    native CLI routing; `compat` entry unchanged
  native.rs                  I1 commands unchanged
  native_cli/                I6 command parsing and dispatch only
    mod.rs
    run.rs
    task.rs
    events.rs
    receipt.rs
    tdd.rs
  run/
    mod.rs                   run identity, paths, shared errors
    git.rs                   bounded read-only Git probes (root, branch, HEAD, ls-files, ancestry)
    fingerprint.rs           v1 source fingerprint algorithm
    record.rs                run.json v1 types, strict validation, history
    store.rs                 lock, atomic replace, CAS save, event/plan/tdd append
    status.rs                read-only derived status/reconcile report
  plan/
    mod.rs                   plan.json v1 types and canonical output
    dag.rs                   graph validation, depths, cycles, eligibility
    scopes.rs                write-scope grammar and disjointness
    evidence.rs              criterion evidence validation and receipt binding
  events/
    mod.rs                   event v1 types and transition validation
    read.rs                   strict JSONL read and integrity checks
    summary.rs               derived invocation summary
  receipt/
    mod.rs                   receipt v1 type
    exec.rs                  process-group execution, timeout, signals
    verify.rs                receipt validation and hash
  tdd/
    mod.rs                   tdd.jsonl v1 type, ordering and phase validation
  strict_json.rs             ordered JSON AST, duplicate-key/finite-number reader and emitter
  clock.rs                   UTC timestamp generation/parsing
```

Rules:

- Pure decisions (ID grammar, DAG, scopes, transition tables, summaries) are functions over owned values. Filesystem, process and clock access stay at the edges and are injectable for tests.
- The CLI crate formats human/JSON output and exits; it contains no domain rules.
- New commands are native and cannot reach `compat` code. `main.rs` narrows compat routing to a leading `compat` token (I6-D-18), so legitimate I6 values and `receipt exec -- tool compat` are not rejected.
- No `unwrap()` on user input, environment or I/O in production paths. Errors carry a stable code, a target and an actionable message.
- No record or plan string is ever passed to a shell, `eval`, an interpreter or command concatenation. Only `receipt exec` spawns a process, from the explicit argv array.

## Storage layout

All I6 state stays under the existing run directory and is excluded from the source fingerprint by the existing `docs/agents/runs/` rule:

```text
docs/agents/runs/<run-id>/
├── run.json        # existing v1, unchanged envelope
├── events.jsonl    # existing v1, unchanged envelope
├── plan.json       # NEW I6 v1: task DAG, status, criterion evidence
├── tdd.jsonl       # NEW I6 v1: append-only phase records
├── .run.lock       # shared cooperating-writer lock
└── <receipt>.json  # caller-chosen receipt path, normally elsewhere
```

- `run.json`, `events.jsonl`, `plan.json`, `tdd.jsonl` are regular files with one hard link and no symlinked parent inside the project. They are created with mode 0600; an existing file's mode is not validated (matching the helper for run/events).
- `run.json`/`plan.json` are replaced atomically (same-directory temporary, flush, fsync, rename). `events.jsonl`/`tdd.jsonl` are appended and fsync'd. Multi-file atomicity is not claimed.

### Plan, run and task authority

`run.json.tasks` is the run-level checklist defined by the Python v1 contract. `plan.json` is the change-task plan and is authoritative for DAG structure, task eligibility/status and criterion evidence when a plan exists. Plan commands may read `run.json` only to validate run identity and branch; they never rewrite it and never use `run.json.tasks` as plan authority. `run save` never reads the plan. A plan task ID that duplicates a `run.json` task ID is reported by `run reconcile` but is not auto-merged. `DONE` in `run.json` means run-level state is complete, not that plan tasks are complete. There is no multi-file transaction or automatic projection in I6; this is an explicit, documented boundary, not a claim of cross-record consistency.
- Receipts are published by same-directory temporary plus `hard_link` to the final path, so an existing receipt is never replaced. Parent directories may not contain symlinks.
- Refuse to operate when another Git operation is active (`MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`, rebase state). `run init/check/save` and run-scoped plan/event/TDD commands also refuse a detached HEAD, matching the helper's `branch()` use; `run snapshot`, `receipt exec` and read-only `run status`/`run reconcile` accept it.

## Shared lock and writer ownership

- One per-run `.run.lock` serializes every cooperating writer of `run.json`, `events.jsonl`, `plan.json` and `tdd.jsonl`. The Python helpers use the same file and name for `run.json`/events, so a Rust plan write cannot overlap a Python record save. Read-only `run status`, `run reconcile`, `task plan show`, `task validate`, `task next`, `receipt verify` and `tdd verify` do not take the lock; they read complete files or report a truncated/inconsistent file explicitly. `events summary` follows the helper and takes the lock for a consistent read without mutating state.
- Acquisition is `O_CREAT|O_EXCL`, mode 0600, with explicit release in all normal/error paths. A stale lock is reported as `run_locked`; the Engine never deletes it, never guesses its owner and never starts an untracked replacement.
- `receipt exec` does not hold the run lock while the child runs: it reads only Git identity/snapshot, then executes. This avoids blocking event appends for the duration of a test suite.
- `run.json.orchestrator` is the recorded single-writer identity; it is immutable for the run. The lock is cooperating-writer exclusion, not an authentication or OS sandbox boundary.

## Run v1 compatibility

`run.json` remains exactly the Python v1 envelope and validation:

- Required fields: `schema_version`, `run_id`, `record_version`, `objective`, `contracts`, `repository`, `orchestrator`, `state`, `snapshot`, `gates`, `tasks`, `operations`, `blockers`, `next_action`, `history`. Unknown or missing fields fail.
- States: `INTAKE`, `CONTRACT`, `PLAN`, `BUILD`, `VERIFY`, `REVIEW`, `RECORDS`, `SHIP`, `ARCHIVE`, `RETROSPECTIVE`, `DONE`, `BLOCKED`.
- `snapshot.fingerprint` is 64 lowercase hex; `snapshot.head` is 40–64 lowercase hex. `repository` is `{root, branch, base_commit}` and all values are nonempty.
- Gates are `{id, kind, required, status, snapshot, evidence, reason}` with `kind ∈ {check, review, spec-review}` and `status ∈ {pending, passed, failed, unavailable, not-applicable}`. Passed requires the current fingerprint and nonempty evidence; only optional gates may be `not-applicable`.
- Tasks are `{id, owner, status, evidence}` with `status ∈ {pending, running, done, blocked}`; done requires evidence.
- Operations are `{id, kind, authorization, status, expected_revision, observation}` with `kind ∈ {commit, push, pr, merge, archive, release, deploy}` and `status ∈ {planned, uncertain, confirmed, failed}`. Confirmed requires observation; commit/push confirmation also requires a revision.
- History entries repeat `record_version`, `state`, `orchestrator`, `snapshot`; versions are contiguous from 1 and the last entry equals the current record.
- `SHIP`/`DONE` require no blockers and no `uncertain` operations, at least one contract and one gate, and every required gate passed. `DONE` also requires every task done and every operation confirmed.
- `run init` defaults `orchestrator` to `main-session` when omitted, emits empty `gates`/`tasks`/`operations`/`blockers`, `next_action` exactly `Define scope, required gates and role packets.`, state `INTAKE`, version 1 and the initial history entry. `run init` refuses an existing run.
- `run save` requires the candidate to preserve schema/run/repository/orchestrator and the exact prior history and `record_version`; the Engine increments and appends history. Candidate files must be separate from the saved record. The in-tree strict reader (I6-D-19) preserves object member order; re-emission uses that order with two-space indentation, `ensure_ascii=false` and a trailing newline, matching the helper's `atomic_write` for the accepted value types.
- Strict parsing rejects duplicate JSON object keys, non-finite numbers and unknown fields. Number formatting is the shortest round-trip form used by Python; differential fixtures cover integer and finite-float values.

## Fingerprint algorithm (must match Python exactly)

1. Resolve `--project` to the real Git top-level; reject a mismatch and active Git operations. `snapshot` accepts a detached HEAD; `run init/check/save` and run-scoped plan/event/TDD commands additionally require a symbolic branch.
2. List `git ls-files --cached --others --exclude-standard -z`; split on NUL, drop empty entries, sort the byte paths.
3. Skip entries under `docs/agents/runs/` and root files named `AGENTS.log` or `AGENTS.log.*`.
4. Decode each path with Python-compatible surrogateescape semantics: valid UTF-8 is kept; each undecodable byte maps to `U+DC80..U+DCFF`. The canonical item JSON escapes those surrogates as `\udcXX`, matching `json.dumps(ensure_ascii=True)`. On non-Unix hosts, undecodable native paths are a declared divergence.
5. For each remaining entry:
   - reject a symlinked parent between the entry and the project root;
   - symlink → `kind = "symlink"`, payload = link target bytes, `mode = "link"`;
   - missing path → skip (a committed deletion hashes the same before and after);
   - regular file → read bytes, verify size/mtime/inode did not change during capture, `kind = "file"`, `mode = "executable"` when any execute bit is set, otherwise `"regular"`;
   - anything else → fail as unsupported.
6. Feed each item as canonical JSON `[path, kind, mode, sha256(payload)]` with ASCII escaping and `,`/`:` separators plus a newline into the running SHA-256.
7. Result is `{fingerprint, head}` with the lowercase digest and `git rev-parse HEAD`.

The implementation must prove byte equality with the Python helper on a fixture corpus covering exec bits, symlinks, deletions, ignored/untracked files, nested roots, non-ASCII paths, undecodable byte names and the exclusions. `receipt exec` uses the same snapshot and therefore also accepts a detached HEAD.

## Plan v1

`plan.json` (strict; unknown fields fail):

```json
{
  "schema_version": 1,
  "run_id": "engine-task-state",
  "plan_version": 1,
  "tasks": [
    {
      "id": "run-state",
      "deps": [],
      "owner": "factory_implementer",
      "write_scopes": ["src/run/", "test/run.rs"],
      "criteria": [
        {"id": "run-state-fingerprint", "statement": "Fingerprint matches the v1 helper on the fixture corpus."}
      ],
      "tdd": true,
      "status": "pending",
      "evidence": []
    }
  ]
}
```

- `schema_version == 1`; `run_id` must match the existing run; `plan_version >= 1`.
- Task, criterion and dependency IDs are lowercase hyphen identifiers; task and criterion IDs are globally unique across the plan. `owner` is one nonempty text value; role identity is not validated.
- `deps` is a duplicate-free list of existing task IDs; self-dependencies are invalid.
- `write_scopes` is a duplicate-free list of normalized project-relative POSIX prefixes. Absolute paths, empty strings, `.`/`..` segments, backslashes and escaping symlinked parents are invalid. Prefix matching is component-wise (`src/run` covers `src/run/...`, not `src/runner`).
- `criteria` is nonempty; `statement` is nonempty text; `tdd` is boolean.
- `status ∈ {pending, running, done, blocked}`; `evidence` is a list of `{criterion_id, kind, locator, receipt_sha256?, observed?}` with `kind ∈ {receipt, test, review, document}`. A receipt evidence entry requires a repo-relative locator, its 64-hex SHA-256 and `observed` = `{exit_code, timed_out, interruption_signal, fingerprint, head}` copied from the receipt and validated at link time. Other kinds require an existing nonempty repo-relative file and omit `observed`. Evidence entries are immutable once written.
- Every evidence target (including a receipt) is a regular file with one hard link, is not a symlink and has no symlinked parent inside the project. Relativized locators may not escape the project.
- Canonical output uses two-space indentation, `ensure_ascii=false`, task order as authored and criteria order as authored, with a trailing newline (matching the helper's `atomic_write`). Lists are not silently sorted, so authored priority is visible; `next` supplies its own deterministic ordering.

### Plan update rules

- `task plan init` creates version 1 and refuses an existing plan or a run that does not exist. New tasks start `pending` with empty `evidence`.
- `task plan update --expect-version N` is compare-and-swap and additive only. It accepts a complete candidate plan and rejects any change to:
  - an existing task's `id`, `deps`, `owner`, `write_scopes`, `tdd`, `status` or `evidence`;
  - an existing criterion's ID or statement;
  - the task list by removal or reordering.
- `task plan update` may append new tasks (unique IDs, `pending`, empty evidence) and new criteria to `pending` tasks only. A `done` task is immutable, including evidence.
- `task status` and `task evidence` are compare-and-swap updates that may change only `status`/`evidence`. An identical status or identical evidence link is a no-op: it returns `unchanged` and does not advance `plan_version`. A `pending`/`blocked → running` transition checks the active-set scope disjointness rule and fails with `task_scope_overlap`.
- A structural validation error blocks writes and commands that need a valid DAG, but read-only `task plan show` and `task validate` still report the diagnostics. Scope overlap is not structural; it is evaluated by `task next`, `task next --all` and the running transition.
- The plan validator runs on every write. A structurally invalid plan cannot be extended. I6 provides no replacement command; recovery is an explicit out-of-band edit validated by `task validate` and reviewed by the owner, with the documented tamper limitation.

### Plan output channels

- `task plan init`/`task plan update`: a structural validation failure is an error envelope (`plan_invalid` plus the specific code) on stderr, exit 1, with no write.
- `task validate`: always emits stdout data `{valid, diagnostics}`; exit 0 when valid and 1 when invalid. Structural findings are not wrapped in the error envelope.
- `task plan show`: emits stdout data `{valid, plan}` for a readable plan even when structurally invalid; exit 0. A missing, unreadable or malformed JSON file is an error envelope with exit 1.
- `task next`: a missing/unreadable plan is an error envelope; a readable plan with an invalid DAG returns stdout data `{status: "invalid", diagnostics}` and exit 1.
- `task status`/`task evidence`: an invalid plan is an error envelope with exit 1 and no write.
- `run status`: exit 0 when the report is produced, even if it reports findings. `run reconcile`: exit 1 when it reports findings. A read or identity failure is an error envelope.

### Evidence verification depth

- Receipt evidence stores the file digest and the observed fields at link time. `task validate` and `task status done` re-hash every receipt evidence target and fail `evidence_mismatch` if it changed; `task next` checks structure only.
- Non-receipt evidence (`test`, `review`, `document`) has existence, regular-file and single-link checks but no digest. Freshness of those documents is a reviewer responsibility.
- `task status done` does not require the evidence snapshot to equal the current snapshot; RED receipts may predate the fix, and TDD ancestry is enforced separately. This is an explicit limit.

### DAG and eligibility

- Compute dependency depth as the longest path from a root (no deps). Unknown dependencies and cycles are fatal diagnostics; a cycle reports its sorted member IDs.
- `next`: among `pending` tasks whose dependencies are all `done`, choose the smallest `(depth, id)` tuple, then verify the active set (all `running` plus the selected task) is pairwise scope-disjoint. If none and all tasks are `done`, report `complete`; if none because pending dependencies are unsatisfied, report `blocked` with the sorted blocking task IDs; if only `running`/`blocked` tasks remain, report `in_progress` with their sorted IDs; if the graph is invalid, exit 1.
- `--all`: return all eligible tasks in `(depth, id)` order, but only if the active set (all `running` plus the eligible set) is pairwise scope-disjoint. Any overlapping pair in the active set yields data `status: "scope_overlap"` with `conflicts` task-ID pairs and exit 1; no partial set is returned as runnable. This check is evaluated at request time and does not make the saved plan invalid.
- The active set for a `next` request is every `running` task plus the proposed eligible task(s). Scope disjointness is required across that set; a dependent task may reuse its predecessor's scope only after that predecessor is `done`. If the minimal eligible task overlaps a running task, `next` returns data `status: "scope_overlap"` with `conflicts` and no task; it does not skip to a later task. `--all` applies the same data status against the full active set. Only the `task status` running transition uses the error code `task_scope_overlap`.

### State machine

| From | Allowed to | Additional condition |
| --- | --- | --- |
| `pending` | `running`, `blocked` | dependencies done and active-set scope disjoint for `running` |
| `running` | `done`, `blocked` | `done` requires all criteria evidenced (and TDD chain when `tdd: true`) |
| `blocked` | `pending`, `running` | `running` requires dependencies done and active-set scope disjoint |
| `done` | — | terminal |

A `done` task may not be reopened in I6; a rejected result needs a new run or a later-increment workflow. The Engine does not infer acceptance and provides no replacement command.

## Events v1 compatibility

Events remain the Python v1 format. Shape and transitions:

- Base fields: `schema_version`, `event_id`, `invocation_id`, `run_id`, `event_type`, `occurred_at`. The timestamp grammar is the Python 3.12 `datetime.fromisoformat` subset with a required offset: `YYYY-MM-DD[T ]HH:MM[:SS[.f{1,9}]](Z|±HH:MM|±HHMM|±HH)`. The reader normalizes a space separator, `Z` and compact offsets; date-only or offset-less values fail. A shared parser is used by events and TDD.
- `dispatch_requested` adds `role`, `task_id`, positive integer `attempt`, `reason`, `expected_outcome`, `input_snapshot` (64 hex). It must be the first event of an invocation.
- `dispatched` adds the observed nonempty `agent_id`.
- Terminal events add `outcome`, a nonempty free-text value (for example `completed`, `failed`, `FAIL verdict; return accepted for correction`). The enumerated values apply to `event_type`, not to the text of `outcome`; the helper accepts arbitrary nonempty text.
- Allowed transitions: request → dispatched/dispatch_failed/cancelled; dispatched → completed/failed/cancelled/interrupted; completed → result_accepted/result_rejected; other terminal events end the invocation.
- Optional fields: `model_requested`, `effort_requested`, `model_observed`, `effort_observed`, `output_snapshot`, `parent_invocation_id`, `usage`, `evidence`. `usage` is `{input_tokens, output_tokens, cost_usd}` with nonnegative integers for tokens and a finite nonnegative number for cost; missing keys stay absent, unknown values stay `null`.
- `event_id` and `invocation_id` are unique; a repeated event ID with identical content is idempotent (`status: unchanged`), conflicting content fails. Task attempts increment from one for each new invocation. Per-invocation timestamps do not go backward; parallel invocations may interleave.
- Canonical line serialization: sorted keys, `,`/`:` separators, UTF-8, shortest round-trip finite numbers, no NaN/Infinity, trailing newline. Files are created 0600; an existing mode is not validated. Reading rejects empty lines, truncated history, duplicate JSON fields, invalid UTF-8 and non-regular/symlinked/hard-linked files.
- Summary shape matches the helper: `run_id`, `invocation_count`, `roles`, `outcomes`, `open_count`, `retry_count`, `project_wall_time_seconds: null`, and `invocations` with per-item keys `invocation_id`, `task_id`, `role`, `attempt`, `status`, `open`, `agent_id`, requested/observed model/effort, `duration_seconds`, and `usage` (unknown values `null`).

## Receipt v1 compatibility

Receipt document (key order and content match `command_evidence.py`):

```json
{
  "version": 1,
  "started_at": "2026-12-06T12:00:00+00:00",
  "duration_seconds": 1.234567,
  "command": {"argument_count": 2, "argv_sha256": "<64 hex>"},
  "exit_code": 0,
  "timed_out": false,
  "interruption_signal": null,
  "git": {"fingerprint": "<64 hex>", "head": "<40-64 hex>"}
}
```

Execution rules:

- The caller supplies `--repo`, a new `--receipt` path, `--timeout` and an explicit argv after `--`. No shell is used; no string is parsed into arguments. On Unix, non-UTF-8 argv bytes are decoded with Python-compatible surrogateescape for the canonical hash; on other hosts undecodable argv is a declared divergence. `receipt exec` emits no native envelope, returns the child status, and reports setup errors on stderr.
- The receipt parent must exist and contain no symlink component; the final path must not exist.
- Capture the Git snapshot before spawn. Spawn with the project as cwd, null stdin/stdout/stderr and a new process group on Unix.
- Missing executable → 127; permission denied → 126; timeout → kill the group, wait, 124 and `timed_out: true`. A child terminated by a signal stores the raw negative wait status in `exit_code` (for example `-11`); the command's own exit is `128 + signal` (for example 139). A wrapper interruption is recorded in `interruption_signal` and propagated after publication.
- SIGINT/SIGTERM → remember the first signal, kill the group, wait, publish `interruption_signal`, restore the default handler and re-raise the signal; the shell observes the wrapper's signal status.
- Publish by flushing/fsyncing a same-directory temporary and hard-linking it to the final path. Never overwrite. A failure after the child ran is reported; the command is not re-executed to obtain a receipt.
- `receipt verify` validates shape, field formats, path containment and the SHA-256 digest of the receipt file; it cannot recompute `argv_sha256` because raw argv is deliberately absent. It supports `--expect-exit`, `--expect-fingerprint`, `--expect-head` and `--expect-sha256` (`--expect-snapshot` is not used because fingerprint and HEAD are distinct). It emits `{valid, receipt:{version, exit_code, timed_out, interruption_signal, git}, receipt_sha256}` in the native data envelope, performs no execution and no repair, and exits 0 when valid or 1 when invalid.

## TDD v1

`tdd.jsonl` append-only record:

```json
{
  "schema_version": 1,
  "record_id": "tdd-run-state-fingerprint-red-1",
  "run_id": "engine-task-state",
  "task_id": "run-state",
  "criterion_id": "run-state-fingerprint",
  "phase": "red",
  "receipt": {"path": "receipts/run-state-red.json", "sha256": "<64 hex>"},
  "occurred_at": "2026-12-06T12:05:00+00:00"
}
```

- `record_id`, run and task identities are validated; `record_id` is supplied explicitly and is unique. The task/criterion must exist in `plan.json`; the receipt path is repo-relative, regular, single-hard-link, non-symlinked and nonempty, with no symlinked parent.
- The receipt hash must equal the file bytes. The receipt must already exist at append time; a `started_at` more than 300 seconds in the future fails (clock-skew tolerance).
- `phase ∈ {red, green, refactor}`. RED is required before GREEN; GREEN is required before refactor. RED cannot be recorded after GREEN, and GREEN cannot be recorded after refactor. Identical duplicate records (same `record_id` and content) are idempotent; a conflicting `record_id` fails.
- RED requires a positive `exit_code` not in `{124, 126, 127}`, `timed_out == false` and `interruption_signal == null`. A negative exit code (signal-terminated child) is environment failure. GREEN/refactor require exit code `0`, no timeout and no interruption. Violations are `tdd_environment_failure` for environment-class evidence and `tdd_invalid_phase` for ordering.
- Per criterion, `occurred_at` may not go backward, and the receipt's `git.head` must equal or be an ancestor of the current HEAD (`git merge-base --is-ancestor`, read-only). The Engine never edits, deletes or backfills records.
- `tdd verify` reports per criterion: `pending` (no records), `red_only`, `green_observed` or `refactor_observed`, plus the latest valid receipt locator. Environment-class attempts are rejected at record time and are not persisted. It cannot prove assertion semantics; it proves receipt class and ordering only.
- Canonical line serialization matches events (sorted keys, compact separators, UTF-8, trailing newline); files are created 0600 and appended with fsync.

## Native interface

`--project PATH` (default: current directory) and `--json` are global for every run-scoped command and follow the I1 before/after-subcommand behavior.

```text
pentapro run init --run-id ID --objective TEXT [--contract REF]... [--orchestrator NAME] [--json]
pentapro run snapshot [--json]
pentapro run check --run-id ID [--json]
pentapro run save --run-id ID --input PATH --expect-version N [--json]
pentapro run status --run-id ID [--json]
pentapro run reconcile --run-id ID [--json]
pentapro task plan init --run-id ID --input PATH [--json]
pentapro task plan update --run-id ID --input PATH --expect-version N [--json]
pentapro task plan show --run-id ID [--json]
pentapro task validate --run-id ID [--json]
pentapro task next --run-id ID [--all] [--json]
pentapro task status --run-id ID --task ID --status STATUS --expect-version N [--json]
pentapro task evidence --run-id ID --task ID --criterion ID --kind KIND --locator PATH --expect-version N [--json]
pentapro events append --run-id ID --input PATH [--json]
pentapro events summary --run-id ID [--json]
pentapro receipt exec --repo PATH --receipt PATH --timeout SECONDS -- ARGV...
pentapro receipt verify --repo PATH --receipt PATH [--expect-exit N] [--expect-fingerprint HASH] [--expect-head HASH] [--expect-sha256 HASH] [--json]
pentapro tdd record --run-id ID --record-id ID --task ID --criterion ID --phase PHASE --receipt PATH [--json]
pentapro tdd verify --run-id ID [--task ID] [--criterion ID] [--json]
```

- For `task evidence`, `--locator` is the receipt path when `--kind receipt`; there is no separate `--receipt` flag. The Engine reads the receipt, copies its observations into `observed`, and stores the SHA-256 digest of the receipt file bytes (not `command.argv_sha256`).
- Native output uses the I1 envelope. `command` is the space-joined subcommand (for example `"task next"`). Human output is plain English and never prompts. `receipt exec` is the exception: it emits no envelope, suppresses child stdout/stderr, reports setup errors on stderr and returns the child status.
- Exit classes: every native I6 command except `receipt exec` uses 0 success; 1 operational/validation/blocked status; 2 usage/configuration. `receipt exec` propagates the child status without remapping (`0`–`255`, `124` timeout, `126`/`127` spawn failure, `128 + signal` for signal termination); pre-spawn validation also returns 2, so a child exit 2 shares the status. Receipt publication is the normal-path distinction; a post-child publication failure is reported on stderr with no receipt.
- `run status` and `run reconcile` are read-only (no lock, no writes) and accept a detached HEAD; `run reconcile` exits 1 when it finds uncertain operations, stale gates, blockers, open invocations or a plan whose tasks are not complete. It reports those facts without mutating either record.
- `task next` data includes `status ∈ {task, complete, blocked, in_progress, scope_overlap, invalid}`, the selected/all tasks or responsible IDs, `conflicts` (task-ID pairs for `scope_overlap`), and diagnostics. It exits 0 for `task`/`complete` and 1 for `blocked`/`in_progress`/`scope_overlap`/`invalid`. `task validate` always reports structural diagnostics and exits 1 when invalid; `task plan show` returns data `{valid, plan}` even when invalid.
- `tdd verify` data is `{run_id, tasks:[{task_id, criteria:[{criterion_id, status, latest_receipt}]}]}`, where `latest_receipt` is `null` or `{path, sha256, phase, occurred_at}`. With `--task`, only that task; with `--criterion`, only that criterion (and its task). Exit 0 when every selected criterion is `green_observed` or `refactor_observed`; exit 1 when any is `pending` or `red_only`, or the selection is unknown.
- `receipt verify` compares `--expect-fingerprint` with `git.fingerprint`, `--expect-head` with `git.head` and `--expect-sha256` with the file digest.

### Error and outcome catalog

Rows whose outcome is a data status use stdout; codes use the error envelope on stderr.

| Condition | Code | Exit |
| --- | --- | --- |
| Usage/flag/argument shape | `usage_error` (clap) | 2 |
| Missing run/plan/task/criterion/receipt/file | `run_not_found`, `plan_missing`, `task_not_found`, `criterion_not_found`, `receipt_missing`, `evidence_missing` | 1 |
| Lock held or stale | `run_locked` | 1 |
| Record/plan version CAS conflict | `run_version_conflict`, `plan_version_conflict` | 1 |
| Immutable identity/structure/evidence change | `run_identity_mismatch`, `plan_immutable_change` | 1 |
| Snapshot/branch/root drift | `run_snapshot_stale`, `run_branch_mismatch`, `run_root_mismatch` | 1 |
| Invalid plan/DAG | `plan_invalid`, `task_cycle`, `task_unknown_dep`, `task_duplicate_id` | 1 |
| `task next`/`--all` scope overlap | data status `scope_overlap` with `conflicts` | 1 |
| Running-transition scope overlap | `task_scope_overlap` | 1 |
| Invalid/ineligible status transition | `task_status_invalid`, `task_not_eligible` | 1 |
| Evidence mismatch/change | `evidence_mismatch`, `receipt_mismatch` | 1 |
| Event shape/order/conflict | `events_invalid`, `events_conflict`, `events_truncated` | 1 |
| TDD environment/order/receipt/identity | `tdd_environment_failure`, `tdd_invalid_phase`, `tdd_receipt_mismatch`, `tdd_record_conflict`, `tdd_ancestry_mismatch` | 1 |
| Unsafe/unsupported path or kind | `unsafe_path`, `invalid_content`, `io_error` | 1 |

The table is normative for these conditions; additional codes require a contract update. Errors never expose record content beyond the target path.

## Dependency decision

**Approved by the developer on 2026-12-06 (G-DECISIONS).** I6 needs three capabilities not present in the accepted dependency set: SHA-256, RFC 3339 timestamps and Unix process-group signaling.

| Candidate | Version/license | Role and assessment |
| --- | --- | --- |
| **`sha2`** | 0.10.x, MIT OR Apache-2.0, RustCrypto | Recommended. Widely used, small, stable API; hashing is fixture-tested against known vectors and the Python helper. Engine code adds no `unsafe`; crate internals may use `unsafe` SIMD paths. No independent audit is claimed unless recorded. |
| In-tree SHA-256 | — | Viable fallback: ~100 lines, deterministic, test vectors. Higher review/maintenance cost, easy to get subtly wrong and equally unaudited; not preferred. |
| **`time`** | 0.3.x, MIT OR Apache-2.0 | Recommended with `default-features = false`, `std`, `parsing`, `formatting`. Provides timestamp parse/format used by event/TDD validation and UTC generation; crate internals may use `unsafe`. Alternative: a narrow in-tree parser with a documented accepted subset. No audit is claimed. |
| **`libc`** | 0.2.x, MIT OR Apache-2.0 | Recommended as a **Unix-only target dependency** (FFI bindings) for `killpg`, signal disposition and process-group creation. Alternative: `nix` (larger) or child-only kill with a recorded divergence. Windows uses the modeled path. |

- No other runtime dependency is proposed. `clap`, `serde`, `serde_json` and `globset` remain as accepted.
- If the developer rejects a candidate, implementation stops for that slice and the approved fallback is recorded as a decision; no silent substitution.
- Evaluation must include license/notice updates, `cargo audit`/RustSec on the resolved lockfile, offline build with the pinned lockfile, MSRV check against the declared toolchain and a startup/binary-size observation. No performance, audit or security certification is claimed; "widely used" is not an audit result.

## Security and trust boundaries

- Paths are resolved against the selected project; managed descendants must be regular, non-symlinked and (for records) single-hard-link files. A symlinked parent inside the project is refused.
- Plan, run and receipt strings are data. Only `receipt exec` spawns a process, using the explicit argv array; it never executes a plan criterion, evidence locator or record field. The child may itself perform network, publication, credential or other effects; those effects are caller-owned, not prevented or attested by the Engine. `receipt exec` is not a sandbox.
- Receipts and events are sanitized by construction: no stdout/stderr, environment, credentials, raw arguments or prompt text.
- The Engine cannot prove that a receipt was produced by the claimed test intent or that a human reviewed a document. It validates existence, hashes, exit class and ordering; semantic claims remain with reviewers and the developer.
- Plan/TDD immutability and append-only behavior are enforced on Engine writes, not tamper-evident. The files are 0600 but user-editable inside the fingerprint-excluded run directory; a manual edit is not detected. Plan criteria are execution-level criteria; canonical acceptance criteria remain in the change contract.
- A cooperating lock is not a security boundary against another process that ignores it. Adversarial concurrent path replacement is outside I6; descriptor-relative confinement remains a later hardening gate.
- Engine-controlled code paths perform no network, telemetry or model access. `receipt exec` can run anything the caller supplies and is outside that guarantee. No automatic lock removal, record repair, migration or effect retry exists.
