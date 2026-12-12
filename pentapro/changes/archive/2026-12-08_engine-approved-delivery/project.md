# PROJECT — I7 architecture, closeout formats and invariants

## Baseline

Accepted I1–I6 Engine in `src/`: `main.rs`, `native.rs`, `compat/`, `run_state.rs`, `plan.rs`, `events.rs`, `receipts.rs`, `tdd.rs`, `strict_json.rs` and `time_util.rs`. I6 owns the v1 run/event compatibility, task plan, receipts and TDD evidence. The Python helpers remain canonical for `run.json` and `events.jsonl` v1; I7 adds Engine-owned closeout records without changing those formats.

The governing constraints are the accepted I6 contract, the software-factory [closure](../../../../skills/software-factory/references/closure.md), [delivery closeout](../../../../skills/software-factory/references/delivery-closeout.md), [change records](../../../../skills/software-factory/references/change-records.md) and [run records](../../../../skills/software-factory/references/run-records.md) contracts, and the target specification's persistence/lifecycle sections: [§5.5](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md), [§6.4](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md) and [§9](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md).

I7 is **Engine-owned**: it has no external Python/Rust oracle for approval, consolidation, archive, delivery or journal formats. The contract in this change and the behavior/oracle matrix are normative; targeted Rust and black-box tests are the evidence.

## Module design

Keep one synchronous binary, no async runtime, database, daemon or network dependency. Extend the existing flat layout:

```text
src/
  main.rs                    native CLI routing; compat route unchanged
  native.rs                  I1 commands unchanged
  compat/                    I2–I5 compatibility surface unchanged
  run_state.rs               existing run identity, snapshot, lock, v1 record
  plan.rs                    existing plan v1 (unchanged)
  events.rs                  existing events v1 (unchanged)
  receipts.rs                existing receipts v1 (unchanged)
  tdd.rs                     existing TDD v1 (unchanged)
  approval.rs                I7 approval record validation and storage
  consolidation.rs           I7 consolidation plan, ID/link checks, apply
  archive.rs                 I7 archive plan, move/update, link checks
  delivery.rs                I7 delivery plan, append-only records, verify
  transaction.rs             I7 journal, backups, rollback/complete recovery
  closeout.rs                I7 CLI dispatch and read-only status/reconcile
  strict_json.rs             existing ordered JSON reader/emitter
  time_util.rs               existing timestamp utilities
```

Rules:

- Pure decisions (schema/ID/link checks, effect-chain comparison, status transitions, digest comparisons) are functions over owned values. Filesystem, clock and Git identity stay at the edges and are injectable for tests.
- The CLI formats human/JSON output and exits; it contains no domain rules. New commands are native and never reach `compat`.
- No `unwrap()` on user input, environment or I/O. Errors carry a stable code, a target and an actionable message.
- No record, plan, approval or delivery string is executed. I7 spawns no process. The only Git calls are fixed read-only identity probes already used by I6.
- A failed precondition never publishes a partial record. Journaled operations preserve recoverable state and report it honestly.

## Storage layout

All I7 state stays under the existing run directory and is excluded from the source fingerprint by the `docs/agents/runs/` rule:

```text
docs/agents/runs/<run-id>/
├── run.json                       # existing v1, unchanged
├── events.jsonl                   # existing v1, unchanged
├── approvals/
│   └── <approval-id>.json         # NEW: immutable approval record
├── closeout/
│   ├── plans/
│   │   └── <plan-id>.json         # NEW: validated plan copy
│   └── transactions/
│       └── <transaction-id>/
│           ├── journal.json       # NEW: transaction intent/state
│           ├── backups/           # NEW: pre-apply bytes
│           └── staged/            # NEW: captured staged input
└── delivery.jsonl                 # NEW: append-only delivery records
```

- Approval, plan, journal and delivery files are regular, single-hard-link, non-symlinked files with no symlinked parent; creation uses 0600. Existing modes are not validated.
- `approval.json`, plan copies and journals are replaced atomically (same-directory temporary, flush, fsync, rename). `delivery.jsonl` is appended and fsync'd; no rewrite.
- Journal/backup content is evidence, not canonical project source. It is excluded from the fingerprint and must not hold credentials or unrelated data.
- No multi-file atomicity is claimed. The journal makes partial effects inspectable and recoverable; power-loss durability is not claimed.

## Effect chain and snapshot binding

I7 records the approved transition chain:

```text
reviewed snapshot --consolidate--> consolidation result --archive--> archive result --commit/push--> delivery evidence
```

- An approval binds the **reviewed snapshot** (`fingerprint`, `head`) and its authorized effects.
- Consolidation requires the current source/change snapshot to equal the reviewed snapshot; on success it records a **result snapshot** in the plan copy and journal.
- Archive with disposition `completed` requires the current snapshot to equal the recorded consolidation result; disposition `cancelled` requires the reviewed snapshot and a resolved cancellation. Archive is never performed without the corresponding approval effect. On success it records an **archive result**.
- Delivery requires the current snapshot to equal the last recorded effect result (reviewed, consolidated or archived) and the approval to cover the requested effects.
- Any source, contract or baseline change outside the approved chain fails `approval_stale` or `snapshot_stale`. The Engine never re-stamps the approval or silently advances the chain.
- The run directory is excluded from the fingerprint, so closeout records do not invalidate their own snapshot.

## Approval record (Engine-owned v1)

`approvals/<approval-id>.json` is immutable after creation. Strict fields:

```json
{
  "schema_version": 1,
  "approval_id": "i7-accept-01",
  "run_id": "engine-approved-delivery",
  "change_id": "engine-approved-delivery",
  "decision": "accepted",
  "authority": "developer message 2026-12-08 ...",
  "reviewed_snapshot": {"fingerprint": "<64 hex>", "head": "<40-64 hex>"},
  "effects": ["consolidate", "archive", "commit", "push"],
  "paths": ["pentapro/product/", "pentapro/project/", "pentapro/production/", "pentapro/proof/", "pentapro/process/", "pentapro/changes/", "docs/agents/runs/"],
  "branch": "main",
  "remote": "origin",
  "ref": "refs/heads/main",
  "evidence": ["docs/agents/runs/<run-id>/spec-review-i7-01.md"],
  "recorded_at": "2026-12-08T12:00:00+00:00"
}
```

- `decision`: `accepted` or `rejected` from `change approve`; `cancelled` only from `change cancel`. Only `accepted` permits effects; a rejected/cancelled record is audit evidence with no effects.
- `effects`: duplicate-free subset of `consolidate`, `archive`, `commit`, `push`. A rejected/cancelled approval has no effects. Each effect is required independently.
- `paths`: nonempty project-relative prefixes that gate consolidation targets, archive move sources/targets and update targets, and delivery paths. A target outside the prefixes fails `scope_denied`. Absolute paths, `..`, empty segments, backslashes and escaping symlinked parents fail.
- `supersedes`: optional approval ID. An accepted approval must name the active accepted record when one exists; if an active `cancelled` record exists the change identity is closed and the new approval fails `approval_conflict`. A `cancelled` record must name the prior active accepted record (if any), is terminal, and cannot be superseded. The record named by the latest `supersedes` chain is active; a superseded record remains immutable evidence but authorizes no new effect. A `rejected` record is audit evidence and is not active.
- `cancellation`: required when `decision` is `cancelled` and forbidden otherwise. It contains `reason` (nonempty text), `partial_effects` (list of nonempty strings, possibly empty), `recovery_decision` (nonempty text) and `resolution` (`pending` or `resolved`). Archive with disposition `cancelled` requires `resolution: resolved` plus an independent structural check: no transaction in `staged`/`applying`/`failed`, no delivery operation in `planned`/`uncertain`, and no pending required gate.
- `branch` is a symbolic branch name; `remote` and `ref` are required for commit/push. A later approval may authorize a different ref; the Engine never widens an earlier one.
- `evidence` references existing regular project files; it is recorded, not semantically authenticated.
- `recorded_at` is a validated timestamp; the Engine never invents approval from timestamps.

## Consolidation plan (Engine-owned v1)

`closeout/plans/<plan-id>.json` is a validated copy of the caller's plan. Strict fields:

```json
{
  "schema_version": 1,
  "plan_id": "i7-consolidation-01",
  "run_id": "engine-approved-delivery",
  "change_id": "engine-approved-delivery",
  "approval_id": "i7-accept-01",
  "files": [
    {
      "target": "pentapro/product/features.md",
      "operation": "modify",
      "base_sha256": "<64 hex>",
      "staged_path": "docs/agents/runs/<run-id>/closeout/staged/features.md",
      "final_sha256": "<64 hex>",
      "id_pattern": "\\bENG-0(?:17|18)\\b|\\bI7-R\\d+\\b",
      "base_ids": ["ENG-017", "ENG-018"],
      "final_ids": ["ENG-017", "ENG-018", "I7-R1"],
      "removed_ids": []
    }
  ]
}
```

Rules:

- The pattern selects the ID family this plan claims to preserve; a broader pattern must declare its full match set. A narrow pattern is allowed only when the plan intentionally scopes the loss check, and the matrix evidence records that scope.

- `operation` is `add` or `modify`. Whole-file deletion of a baseline file is not supported.
- `target` and `staged_path` are project-relative, regular, single-hard-link, non-symlinked and have no symlinked parent. Staged files live under the run's `closeout/staged/`; targets are existing baseline files for `modify` and absent for `add`.
- `base_sha256` matches the current target (`add` has no base); `final_sha256` matches the staged bytes.
- `id_pattern` is a bounded Rust `regex` pattern. `base_ids` must equal the pattern matches in the current target; `final_ids` must equal the matches in the staged content. `removed_ids` is an array of `{id, reason}` objects with a nonempty reason; a plain string is `plan_invalid`. Every base ID appears in `final_ids` or in `removed_ids`; a removed ID is absent from the staged content; every added ID is declared; duplicates fail.
- Links are checked with the bounded grammar in “Link and ID validation”. No semantic Markdown interpretation.
- No target appears twice; no file outside the plan is changed; no file under `docs/agents/runs/` is a target.
- Plan identity is compared as canonical parsed JSON content; a formatting-only rewrite is not a conflict, while the same plan ID with different content fails `plan_conflict`.

## Archive plan (Engine-owned v1)

`closeout/plans/<plan-id>.json` is a validated copy. Strict fields:

```json
{
  "schema_version": 1,
  "plan_id": "i7-archive-01",
  "run_id": "engine-approved-delivery",
  "change_id": "engine-approved-delivery",
  "approval_id": "i7-accept-01",
  "date": "2026-12-08",
  "disposition": "completed",
  "files": [
    {
      "action": "move",
      "source": "pentapro/changes/engine-approved-delivery/change.md",
      "target": "pentapro/changes/archive/2026-12-08_engine-approved-delivery/change.md",
      "staged_path": "docs/agents/runs/<run-id>/closeout/staged/archive/change.md",
      "source_sha256": "<64 hex>",
      "target_sha256": "<64 hex>"
    },
    {
      "action": "update",
      "target": "pentapro/process/index.md",
      "staged_path": "docs/agents/runs/<run-id>/closeout/staged/archive/index.md",
      "base_sha256": "<64 hex>",
      "final_sha256": "<64 hex>",
      "id_pattern": "\\bI7-[A-Z0-9-]+\\b",
      "base_ids": ["I7-R1"],
      "final_ids": ["I7-R1"],
      "removed_ids": []
    }
  ]
}
```

Rules:

- `date` is explicit `YYYY-MM-DD` from the developer's local archive date; it is never inferred from UTC. The destination must equal `pentapro/changes/archive/<date>_<change-id>/` and must not exist.
- Every regular file under the active change directory must be declared as a `move`; the six required change records must be present. `update` entries cover declared incoming-link files.
- `disposition` is `completed` or `cancelled` and must match the approval decision. A cancelled change is not consolidated as delivered; `resolution: resolved` plus no transaction in `staged`/`applying`/`failed`, no delivery operation in `planned`/`uncertain` and no pending required gate are required before archive.
- `move` verifies the source, staged and target hashes. `update` verifies the base and final hashes and preserves its declared IDs. No target appears twice; no path escapes the project; no symlink/hard link/non-regular managed file.
- The Engine does not rewrite links. The caller supplies link-corrected staged content; the Engine verifies that relative links resolve from each target location.
- The archive transaction creates the destination, applies updates and moves, verifies target hashes and links, and removes source files only after every target is complete. Rollback restores sources and removes the destination.

## Delivery ledger (Engine-owned v1)

`delivery.jsonl` is append-only canonical JSONL. Strict record fields:

```json
{
  "schema_version": 1,
  "record_id": "i7-push-01",
  "run_id": "engine-approved-delivery",
  "approval_id": "i7-accept-01",
  "operation_id": "push-i7",
  "kind": "push",
  "status": "confirmed",
  "expected_revision": "<sha>",
  "remote_observation": {
    "remote": "origin",
    "ref": "refs/heads/main",
    "revision": "<sha>",
    "observed_at": "2026-12-08T12:00:00+00:00"
  },
  "observation": "git ls-remote --heads origin refs/heads/main returned <sha>",
  "occurred_at": "2026-12-08T12:00:00+00:00"
}
```

Rules:

- `kind`: `commit`, `push` or `ci`. `status`: `planned`, `confirmed`, `failed` or `uncertain`.
- A `confirmed` commit requires a revision and nonempty observation. A confirmed push requires the same revision as a confirmed commit for the same operation chain, plus a `remote_observation` whose `remote`/`ref` match the approval and whose `revision` matches the push. A confirmed `ci` record requires `ci_observation` with `workflow`, `workflow_run_id`, `conclusion` and `revision`; `conclusion` is `success`, `failure`, `cancelled`, `skipped` or `unknown`; the CI `revision` must equal the confirmed commit/push revision when one exists, otherwise the current effect-chain head.
- `remote_observation` is optional for commit/ci and required for a confirmed push. `ci_observation` is required for a confirmed ci record and optional otherwise. Unknown/absent values are not synthesized.
- Allowed transitions: `planned → confirmed|failed|uncertain`; `uncertain → confirmed|failed`; terminal `confirmed`/`failed` is immutable. A later conflicting terminal record fails. Identical duplicate records are idempotent.
- `record_id` is unique; records are canonical, compact, UTF-8, one per line, with a trailing newline. Reading rejects empty lines, duplicate JSON fields, invalid UTF-8, non-finite numbers and non-regular/symlinked/hard-linked files.
- The ledger records external observations; the Engine never queries a remote. `delivery verify` fails `remote_unverified` (exit 1) when a confirmed push lacks a matching `remote_observation`. A present ci record whose conclusion is not `success` fails `delivery_incomplete` (exit 1); an absent ci record is not itself a failure.
- `delivery plan` requires every required gate to pass except a required `closeout-*` gate that represents the delivery closure itself; that gate cannot be its own precondition. Nonempty run blockers and any `planned`/`uncertain`/`failed` ledger operation also fail the plan.

## Transaction journal and recovery

`closeout/transactions/<transaction-id>/journal.json` is strict v1:

```json
{
  "schema_version": 1,
  "transaction_id": "i7-consolidation-01",
  "kind": "consolidate",
  "run_id": "engine-approved-delivery",
  "change_id": "engine-approved-delivery",
  "approval_id": "i7-accept-01",
  "plan_id": "i7-consolidation-01",
  "status": "applying",
  "created_at": "2026-12-08T12:00:00+00:00",
  "updated_at": "2026-12-08T12:00:01+00:00",
  "files": [
    {
      "target": "pentapro/product/features.md",
      "backup": "closeout/transactions/<tx>/backups/features.md",
      "staged": "closeout/transactions/<tx>/staged/features.md",
      "before_sha256": "<64 hex>",
      "after_sha256": "<64 hex>",
      "applied": false
    }
  ],
  "result_snapshot": null
}
```

- `status`: `staged`, `applying`, `complete`, `failed` or `rolled_back`.
- Apply order: write the journal with preconditions and backups; apply each file via temp+fsync+rename; update `applied`; verify final hashes/links; set `complete` and `result_snapshot`.
- On failure, leave `applying`/`failed` with exact applied state. A `failed` journal is reported as an uncertain effect that blocks dependents until explicit recovery. `closeout recover --transaction ID --action rollback|complete` requires the same approval and expected snapshot. Rollback restores backups and removes created targets; complete applies remaining staged files only if preconditions and hashes still match. No action is automatic, and no Git/source rollback is implied.
- Journal and backups are retained as evidence; no automatic deletion. A new plan with the same ID but different bytes conflicts; an identical retry resumes the existing transaction.

## Link and ID validation

- **ID pattern:** supplied per file as a bounded Rust `regex`; matches are compared as sets. This lets the project choose its stable-ID grammar without hard-coding PentaPRO taxonomies in the Engine. Pattern length is bounded; matching is linear-time via the `regex` crate.
- **Links:** bounded Markdown subset — inline links written as a bracketed label followed by a parenthesized target, and reference definitions written as a bracketed id, a colon and a target; fenced code blocks and inline code are skipped; absolute URLs, `mailto:`, anchors-only targets and data URLs are ignored. A relative target is joined to the source file's directory and must resolve to an existing regular file or directory inside the project. Exotic Markdown/HTML links and automatic rewriting are out of I7.
- The validation is structural: it proves declared IDs/links resolve as structured, not that prose or semantics are correct.

## Native interface

`--project PATH` and `--json` are global and follow the I1 before/after-subcommand behavior.

```text
pentapro change approve --run-id ID --input PATH [--json]
pentapro change consolidate --run-id ID --input PATH [--json]
pentapro change archive --run-id ID --input PATH [--json]
pentapro change cancel --run-id ID --input PATH [--json]
pentapro closeout status --run-id ID [--json]
pentapro closeout reconcile --run-id ID [--json]
pentapro closeout recover --run-id ID --transaction ID --action rollback|complete [--json]
pentapro delivery plan --run-id ID [--json]
pentapro delivery record --run-id ID --input PATH [--json]
pentapro delivery verify --run-id ID [--json]
```

- Mutations (`approve`, `consolidate`, `archive`, `cancel`, `delivery record`, `recover`) take the shared per-run `.run.lock`. Read-only `closeout status/reconcile`, `delivery plan` and `delivery verify` do not take it.
- `change approve` writes an immutable `accepted` or `rejected` approval; an existing approval ID with different bytes fails `approval_conflict`. An accepted approval must set `supersedes` to the active accepted record when one exists; if an active cancelled record exists the change identity is closed and approval fails `approval_conflict`. A cancelled record is terminal and cannot be superseded. `change cancel` writes `decision: cancelled` with the required `cancellation` object and no effects.
- `delivery plan` is read-only output; `delivery record` appends; `delivery verify` is read-only.
- Native JSON uses `{schema_version, command, data}`; errors use `{schema_version, command, error:{code,message}}` on stderr with empty stdout. Human output is plain and non-interactive.

## Error and outcome catalog

Rows whose outcome is a data status use stdout; codes use the error envelope on stderr.

| Condition | Code | Exit |
| --- | --- | --- |
| Usage/flag/argument shape | `usage_error` (clap) | 2 |
| Missing run/change/approval/plan/transaction | `run_not_found`, `change_not_found`, `approval_missing`, `plan_missing`, `transaction_missing` | 1 |
| Approval snapshot or effect chain stale | `approval_stale`, `snapshot_stale` | 1 |
| Rejected/cancelled approval or out-of-scope effect/path/ref | `authority_denied`, `scope_denied` | 1 |
| Approval/plan/transaction ID exists with different bytes | `approval_conflict`, `plan_conflict`, `transaction_conflict` | 1 |
| Missing/invalid base, staged, target or ID set | `plan_invalid`, `baseline_changed`, `id_lost`, `id_duplicate`, `id_undeclared`, `link_unresolved` | 1 |
| Archive destination exists or collides | `archive_exists`, `archive_collision` | 1 |
| Uncertain/failed transaction, delivery or non-success CI | `transaction_uncertain`, `delivery_incomplete`, `delivery_conflict` | 1 |
| Confirmed push lacks a matching remote observation; verify fails | `remote_unverified` | 1 |
| Unsafe path/kind | `unsafe_path`, `invalid_content`, `io_error` | 1 |
| Lock held/stale | `run_locked` | 1 |

## Security and trust boundaries

- The Engine validates structure, hashes, declared IDs, declared links and recorded authority. It cannot authenticate a developer, prove a review's semantic quality, verify a remote or establish CI truth. Those remain human/role responsibilities.
- Approval, plan and delivery strings are data; none is executed. No network, model, host dispatch or Git mutation occurs.
- Paths are resolved inside the selected project. Symlinked, hard-linked or non-regular managed files and symlinked parents are refused. Journals, backups and delivery records are excluded from the fingerprint but are not a hiding place for source or acceptance criteria.
- A cooperating `.run.lock` excludes concurrent Engine writers. It is not an OS sandbox against a process that ignores it; adversarial concurrent path replacement remains a later hardening concern.
- Archive/consolidation are per-file atomic with journaled recovery, not multi-file transactions or power-loss guarantees. A local commit is not a push; an archive is not a publication; a recorded CI value is not independently authenticated.

## Dependencies

No new runtime dependency is proposed. I7 reuses `sha2` for hashes, `regex` for bounded ID/link patterns, `serde_json`/`strict_json` for JSON, and the standard library for filesystem/journal work. If `regex` is unavailable in the accepted dependency set, the fallback is the already-required `regex` from I3; no dependency is added silently.

## Risks and limits

- Markdown link/ID extraction is a bounded structural subset; exotic syntax may be missed and is documented.
- The journal cannot guarantee power-loss durability or multi-file atomicity; it guarantees inspectable/recoverable state for the exercised failures.
- Delivery evidence is caller-supplied; the Engine cannot verify a remote ref or CI run without network access, which it forbids.
- The approval record is not an identity proof; it records the authority reference supplied by the orchestrator.
- Linux is the exercised platform; other platforms are unit-modeled only.
