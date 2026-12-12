# PROJECT — I8 architecture, schemas and invariants

## Baseline

Accepted I1–I7 Engine in `src/`: native `init/new/list/show/validate`, the compatibility slice, run state, task plan, events, receipts, TDD evidence and the I7 approval-bound closeout/delivery surface. Accepted formats and commands remain authoritative. I8 adds native, project-scoped diagnostics and a bounded setup/metrics surface; it does not change any I1–I7 record.

The governing constraints are the accepted I7 contract, the target specification's PentaPRO requirements [§4.1](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md) (`PP-01`, `PP-02`, `PP-07`, `PP-09`, `PP-16`, `PP-17`, `PP-24`), the software-factory [run records](../../../../skills/software-factory/references/run-records.md), [invocation events](../../../../skills/software-factory/references/invocation-events.md) and [change records](../../../../skills/software-factory/references/change-records.md) contracts, and the project's [continuous improvement protocol](../../../../docs/agents/continuous-improvement.md). Each cited PP requirement has an explicit partial/deferred disposition in the [PP traceability table](oracle-matrix.md#pp-to-i8-traceability). `PP-15` (process audit) is **not** an I8 requirement; it is deferred to I9 and is not claimed here.

I8 is **Engine-owned** for its inventory, plan, journal, manifest, candidate, policy and metric formats. The contract in this change and the behavior/oracle matrix are normative; targeted Rust and black-box tests are the evidence. There is no external oracle for these formats.

## Module design

Keep one synchronous binary, no async runtime, database, daemon, network or new dependency. Extend the existing flat layout:

```text
src/
  main.rs                    native routing for the new families; existing routes unchanged
  native.rs                  I1 commands unchanged
  compat/                    I2–I5 compatibility surface unchanged
  run_state.rs               I6 run identity/snapshot/lock/v1 record unchanged
  plan.rs                    I6 plan unchanged
  events.rs                  I6 events unchanged
  receipts.rs                I6 receipts unchanged
  tdd.rs                     I6 TDD unchanged
  closeout/                  I7 closeout/delivery unchanged
  factory.rs                 NEW: shared native envelope, option parsing, findings/strict exit and human-output sanitization
  host.rs                    NEW: host catalog, bounded profile metadata, inventory/diagnose
  setup.rs                   NEW: setup plan validation, authorization, journal/staging/backups, apply/recover
  bundle.rs                  NEW: bundle inventory and manifest verification
  lessons.rs                 NEW: lessons check and candidate validation/deduplication
  profile.rs                 NEW: Vibe/SDD assurance policy resolution
  metrics.rs                 NEW: run-local metrics record and summary
  strict_json.rs             existing ordered JSON reader/emitter
  time_util.rs               existing timestamp utilities
```

Rules:

- Pure decisions (catalog mapping, plan validation, hash/manifest comparison, candidate deduplication, policy resolution, metric aggregation) are functions over owned values. Filesystem, clock and Git identity stay at the edges and stay injectable for tests.
- Reuse the existing strict JSON reader, hash helpers, path-safety helpers, atomic-write pattern and lock behavior. Do not duplicate a second JSON or transaction implementation when a shared internal helper can be extracted without changing I7 formats.
- The CLI formats human/JSON output and exits; it contains no domain rules. New commands are native and never reach `compat`.
- No `unwrap()` on user input, environment or I/O. Errors carry a stable code, a target and an actionable message.
- No record, plan, manifest or candidate string is executed. I8 spawns no process, performs no network call and makes no model request.
- A failed precondition never publishes a partial record. Journaled setup operations preserve recoverable state and report it honestly.

## Host catalog and metadata

Fixed host catalog, in this order:

| Host | Directory | Profile format |
| --- | --- | --- |
| codex | `.codex/agents` | TOML |
| claude-code | `.claude/agents` | Markdown |
| cursor | `.cursor/agents` | Markdown |
| github-copilot | `.github/agents` | Markdown (`.md` or `.agent.md`) |
| opencode | `.opencode/agents` | Markdown |
| antigravity | `.agents/agents` | Markdown |

Metadata extraction is deliberately bounded:

- Markdown frontmatter is parsed with the existing `saphyr` dependency (no new crate). Only top-level scalar keys are extracted. A nested mapping/sequence or a multi-line value for a recognized key is reported as `unknown`; it is not flattened or guessed. A top-level `tools` or `permission`/`permissions` mapping is reduced to its key names, never its values; a sequence of scalars for those keys is reported as the declared list of tool/permission names (names are not secret values). A Markdown profile without frontmatter is valid: declared fields are `null` and `instructions_bytes`/`instructions_sha256` cover the whole file body.
- Codex TOML is read as text. Only simple `key = "value"` top-level assignments and a bounded triple-quoted `developer_instructions` block for recognized keys are extracted; tables, arrays and other multiline values are `unknown`. A full TOML parser is not added.
- Recognized keys: `name`, `description`, `model`, `mode`, `tools`, `permission`/`permissions`, `model_reasoning_effort`, `developer_instructions`. For Markdown, `instructions_bytes`/`instructions_sha256` cover the body after the closing frontmatter delimiter. For TOML, they cover the bounded `developer_instructions` value when extractable, otherwise `unknown`. Instruction text is not emitted. Permission/tool values are reduced to key names.
- Logical role identity is the filename stem with `_` normalized to `-` (`factory_spec` and `factory-spec` are the same role). For `.agent.md`, strip `.agent.md`; for `.md`, strip `.md`; for TOML, strip `.toml`. Normalize the declared `name` identically before comparison. Only `normalize(declared) != normalize(filename_stem)` after both sides are normalized is a finding; `name: factory_spec` in `factory-spec.agent.md` is not a finding. It never rewrites or replaces the profile.
- A file is accepted only if it is regular, single-hard-link, not a symlink and has no symlinked parent, and is at most 256 KiB. Larger or unsafe files are reported as `invalid`, not read.

Capability is always reported as `unverified`. `host diagnose` is a comparison of files and conventional role names, not proof of host discovery.

## Storage layout

I8 adds only run-local state, excluded from the source fingerprint by the `docs/agents/runs/` rule:

```text
docs/agents/runs/<run-id>/
├── run.json                       # existing v1, unchanged
├── events.jsonl                   # existing v1, unchanged
├── metrics.jsonl                  # NEW: append-only local metrics
└── setup/
    └── <plan-id>/
        ├── journal.json           # NEW: setup intent/state
        ├── authorization.json     # NEW: exact authorization evidence copy
        ├── backups/               # NEW: pre-apply bytes for ensure_lines
        └── staged/                # NEW: captured source bytes
```

- Journal, authorization, backups and metrics are regular, single-hard-link, non-symlinked files with no symlinked parent; creation uses 0600. Existing modes are not retroactively validated.
- The journal is replaced atomically (same-directory temporary, flush, fsync, rename); `metrics.jsonl` is appended and fsynced, never rewritten.
- Setup target files are outside `docs/agents/runs/`. No target may be a managed run record or a legacy prompt log.
- No multi-file atomicity is claimed. The journal makes partial setup effects inspectable and recoverable; power-loss durability is not claimed.

## Setup plan (Engine-owned v1)

`setup plan` validates and canonicalizes this strict object. Unknown fields fail.

```json
{
  "schema_version": 1,
  "plan_id": "setup-01",
  "run_id": "engine-host-automation",
  "host": "opencode",
  "route": "plugin",
  "snapshot": {"fingerprint": "<64 hex>", "head": "<40-64 hex>"},
  "decisions": {
    "readme": "preserve",
    "license": "preserve",
    "agents_md": "preserve",
    "claude_md": "skip"
  },
  "create": [
    {
      "path": "docs/agents/setup-notes.md",
      "source": "docs/agents/templates/setup-notes.md",
      "sha256": "<64 hex>"
    }
  ],
  "ensure_lines": [
    {"path": ".gitignore", "lines": [".agents/", ".opencode/"]}
  ],
  "preserve": [
    {"path": "AGENTS.md", "reason": "existing project instructions"},
    {"path": "AGENTS.log", "reason": "legacy append-only log"}
  ],
  "manual": [
    {"path": "AGENTS.md", "reason": "Factory execution pointer requires an explicit merge"}
  ]
}
```

Rules:

- `plan_id` and `run_id` are lowercase hyphenated identifiers. Planning validates the run ID but does not require the run to exist; `setup apply` requires `docs/agents/runs/<run_id>/run.json` because the journal is run-local.
- `host` is one of the six catalog names. `route` is exactly one of `plugin`, `skills-cli`, `manual`.
- `snapshot` is the pre-apply `source` scope fingerprint and head `S0` (`run_state.py scope`), not the all-project fingerprint: contract/run edits do not invalidate a setup plan, while project files do. The first apply requires the current source snapshot to equal `S0`; recovery and an idempotent retry are validated against the journal and recorded action hashes instead (see below). A target under `docs/agents/` is excluded from the `source` fingerprint by the existing run-record exclusion; a target elsewhere changes it.
- `decisions` keys are exactly `readme`, `license`, `agents_md`, `claude_md`. Values: `readme` in `preserve|create`; `license` in `preserve|create|none`; `agents_md` in `preserve|create`; `claude_md` in `preserve|create|skip`. `skip` is allowed only for `claude_md` because a non-Claude host does not need that file; `AGENTS.md` remains the shared instruction entrypoint. `create` requires exactly one matching `create` action for the conventional path (`README.md`, `LICENSE`, `AGENTS.md`, `CLAUDE.md`). `preserve` requires the path to exist and forbids a create action. `none`/`skip` forbid a create action.
- `create` paths are project-relative, outside `docs/agents/runs/`, not `AGENTS.log*`, not duplicates, and not the same path as an `ensure_lines` target. `source` is a project-relative regular file outside `docs/agents/runs/`; `sha256` is its SHA-256. The target may be absent or byte-identical to the source. Parent directories may be absent; a symlinked or non-directory ancestor fails.
- `ensure_lines` targets are exactly `.gitignore` or `.gitattributes`. Lines are nonempty, contain no CR/LF, are unique within the entry, and the target must be an existing regular file or absent (absent creates it). Existing bytes are preserved as a prefix.
- `preserve` entries are existing regular paths (except an absent legacy log is simply not listed); duplicates fail. `manual` entries are report-only and never applied.
- No action may target the journal, authorization, metrics ledger or any `docs/agents/runs/` file.
- Plan identity is canonical parsed JSON. The canonical hash is SHA-256 over the compact, sorted-key serialization of the validated object.

## Setup authorization (Engine-owned v1)

`setup apply` and `setup recover` require this strict file. It is copied verbatim to the transaction directory as evidence.

```json
{
  "schema_version": 1,
  "authorization_id": "setup-auth-01",
  "run_id": "engine-host-automation",
  "kind": "setup",
  "authority": "developer message 2026-12-08 ...",
  "snapshot": {"fingerprint": "<64 hex>", "head": "<40-64 hex>"},
  "paths": [".gitignore", ".gitattributes", "AGENTS.md", "CLAUDE.md", "README.md", "LICENSE", "docs/", "pentapro/"],
  "plan_sha256": "<64 hex>",
  "recorded_at": "2026-12-08T12:00:00+00:00"
}
```

Rules:

- `kind` is exactly `setup`; `authorization_id` and `run_id` are lowercase hyphenated; `authority` is nonempty text.
- `snapshot` is the pre-apply `source` snapshot `S0`; it must equal the plan snapshot. The **first** apply additionally requires the current source snapshot to equal `S0`. `S0` remains provenance: recover and idempotent retry compare `authorization_sha256`, `plan_sha256` and the journal's per-action hashes/result snapshot, not `current == S0`.
- `paths` are nonempty project-relative prefixes. A path is allowed when it equals a prefix or starts with `prefix/`; every create target, create source and ensure-lines target must be allowed. Absolute paths, `~`, empty segments, `..`, backslashes and escaping parents fail.
- `plan_sha256` must equal the canonical plan hash. A mismatch fails `authorization_stale`.
- The Engine records the authorization but cannot authenticate the human or the referenced message. A missing/mismatched record fails `authorization_required` or `authorization_stale`.

## Setup journal and recovery

`setup/<plan-id>/journal.json` is strict v1:

```json
{
  "schema_version": 1,
  "transaction_id": "setup-01",
  "plan_id": "setup-01",
  "run_id": "engine-host-automation",
  "status": "applying",
  "created_at": "2026-12-08T12:00:00+00:00",
  "updated_at": "2026-12-08T12:00:01+00:00",
  "plan_sha256": "<64 hex>",
  "authorization_sha256": "<64 hex>",
  "pre_apply_snapshot": {"fingerprint": "<64 hex>", "head": "<40-64 hex>"},
  "result_snapshot": null,
  "actions": [
    {
      "kind": "create",
      "path": "docs/agents/setup-notes.md",
      "source": "docs/agents/templates/setup-notes.md",
      "before_sha256": null,
      "after_sha256": "<64 hex>",
      "backup": null,
      "state": "pending",
      "created": false
    },
    {
      "kind": "ensure_lines",
      "path": ".gitignore",
      "lines": [".agents/"],
      "before_sha256": "<64 hex>",
      "after_sha256": "<64 hex>",
      "backup": "setup/<plan-id>/backups/gitignore",
      "state": "pending",
      "created": false
    }
  ]
}
```

Rules:

- `transaction_id` equals `plan_id`: I8 creates one setup transaction per plan, and `setup recover --transaction` selects that ID. A different journal at the same ID with a different plan/authorization hash fails `conflict`.
- Journal status values: `applying`, `complete`, `failed`, `rolled_back`. A completed journal is immutable. Any non-terminal journal (`applying` or `failed`) is the uncertain state and blocks a dependent apply for the same plan ID until explicit recovery; a crash that leaves `applying` is treated exactly like `failed` for admission purposes and is never silently overwritten. A `rolled_back` journal is terminal for that transaction/authorization: `result_snapshot` stays null, and re-applying the same plan requires a new plan/transaction ID; the rolled-back transaction is never reused. Action states are `pending`, `applied`, `skipped` and `failed`.
- Strict top-level fields: `schema_version`, `transaction_id`, `plan_id`, `run_id`, `status`, `created_at`, `updated_at`, `plan_sha256`, `authorization_sha256`, `pre_apply_snapshot`, `result_snapshot`, `actions`. Strict per-kind action fields: `create` has `kind`, `path`, `source`, `before_sha256`, `after_sha256`, `backup`, `state`, `created`; `ensure_lines` has `kind`, `path`, `lines`, `before_sha256`, `after_sha256`, `backup`, `state`, `created`. Unknown/missing fields fail.
- `pre_apply_snapshot` is `S0` from the authorization/plan. `result_snapshot` is null until completion, then records the post-apply `source` snapshot `S1`. A complete journal is immutable; a failed journal retains null until explicit recovery.
- `create` actions have `before_sha256: null`; a later non-null existing target with different bytes is a conflict. An already-identical target is recorded `skipped` with `created: false` and is not removed by rollback. `ensure_lines` actions have a backup and a before hash; an action with no missing lines is `skipped`.
- Apply preflights every action, stages every source under `setup/<plan-id>/staged/`, writes `applying`, then applies in stable plan order. `create` uses temp+fsync+rename; `ensure_lines` appends the missing suffix via temp+fsync+rename after backing up the original. A newly written `create` action records `created: true`.
- After all actions, targets are re-read; hashes, prefixes, decisions, preserve paths and manual items are verified. On success status becomes `complete` and `result_snapshot` records `S1`.
- `setup recover --transaction <id> --action rollback` requires a matching `authorization_sha256` and `plan_sha256`, verifies each applied action's current content still equals its `after_sha256`, restores its `before_sha256`/backup, and removes only targets this transaction created (`created: true`). `--action complete` applies only `pending`/`failed` actions whose source hash, target precondition and plan hash still match. A mismatch fails without force. Recovery does not require the current tree to equal `S0`.
- A completed journal makes an identical apply a no-op when the current source equals `result_snapshot` `S1` and plan/authorization hashes match, or when a fresh authorization binds the current snapshot. A failed journal requires explicit recovery; there is no automatic retry, repair or cleanup. Journals and backups are retained as evidence.

## Bundle manifest (Engine-owned v1)

`bundle inventory` emits this object on stdout; `bundle verify` accepts it as `--manifest`.

```json
{
  "schema_version": 1,
  "bundle_id": "pentapro-3.5.0",
  "version": "3.5.0",
  "license": "MIT",
  "origin": "https://github.com/teknolista/pentapro",
  "root": ".agents/skills",
  "skills": [
    {
      "id": "software-factory",
      "path": "software-factory/SKILL.md",
      "description": "Coordinate native PentaPRO delivery",
      "version": "1.0.0",
      "license": "MIT",
      "resources": ["software-factory/references/closure.md"]
    }
  ],
  "files": [
    {"path": "software-factory/SKILL.md", "sha256": "<64 hex>", "kind": "skill"},
    {"path": "software-factory/LICENSE", "sha256": "<64 hex>", "kind": "license"}
  ],
  "findings": []
}
```

Rules:

- `root` is the explicit project-relative bundle directory; paths in `skills` and `files` are relative to it.
- `bundle_id` is the bundle directory name. `version`, `license` and `origin` are optional metadata: `bundle inventory` emits them from caller-independent evidence when available and `null` otherwise; `bundle verify` accepts `null` and reports it as unknown. The inventory output is directly usable as `--manifest`, so both commands share one schema and there is no separate strict variant.
- Every immediate child directory with a `SKILL.md` is a skill. A `SKILL.md` whose frontmatter `name` differs from the directory name is a finding; the directory name remains the identity for the report.
- Every skill directory is expected to contain `LICENSE`. Its presence and hash are recorded; the declared identifier is surfaced. No legal interpretation is made.
- `files` includes every regular file under the bundle, sorted by path. Symlinks, hard links, non-regular files and paths escaping the bundle fail `unsafe_path`.
- Unknown frontmatter metadata is `null`/`unknown`; it is never invented.
- `bundle verify` compares the manifest to a fresh inventory. A manifest path outside the bundle, duplicate path, invalid hash, missing file, extra file or changed hash is a finding. No file is replaced.

## Lessons candidate (Engine-owned v1)

The record checker follows the lessons record's own entry format: distinct `proposed prevention` and `applicability limits` fields, and `next verification or supersession reference`. The record's `cause/confidence` accepts `confirmed` or `hypothesis`; the candidate schema below additionally accepts `unknown` because a candidate may honestly lack a cause. Extra record fields (`Owner`, `Persistence/publication`, `Historical note`, `Limits`) are permitted and ignored by structural validation.

`lessons candidates` accepts a JSON array or JSONL of this strict object:

```json
{
  "schema_version": 1,
  "candidate_id": "i8-lesson-01",
  "source_role": "factory-reviewer",
  "task_id": "review-i8-01",
  "context": "Short reusable trigger",
  "evidence": ["docs/agents/runs/<run>/review-i8-01.md"],
  "cause": "Confirmed or explicit unknown description",
  "cause_confidence": "confirmed",
  "unknown_cause": false,
  "correction_result": "Observed correction and result",
  "prevention": "Proposed reusable prevention",
  "limits": "Applicability limits",
  "next_check": "Next verification",
  "status": "proposed",
  "pdsa": {"attempts": 1, "outcome": "succeeded", "stop_reason": null}
}
```

Rules:

- `cause_confidence` is `confirmed`, `hypothesis` or `unknown`. `unknown` requires `unknown_cause: true` and `cause: "unknown"` exactly; the unknown description belongs in `context`/`limits`, so the deduplication key stays stable. `confirmed`/`hypothesis` require `unknown_cause: false` and a nonempty `cause`.
- `pdsa.attempts` is 1 or 2. `pdsa.outcome` is `succeeded`, `stopped` or `unknown`. `succeeded` may use `stop_reason: null`; `stopped` and `unknown` require a nonempty `stop_reason`. More than two attempts fails. This is schema-checkable and does not claim semantic proof of "no progress".
- `status` uses the lessons status enum. `evidence` is a nonempty list of project-relative locators; existence is reported as a finding, not authenticated.
- `candidate_id` is unique within the input. An identical duplicate ID is idempotent; a conflicting reuse fails.
- Deduplication key is canonical `(source_role, context, cause_confidence, cause)`. A later duplicate is reported, not rejected as invalid.
- The command never writes the lessons record and never assigns `LL-NNN` IDs. Adoption and English prose remain orchestrator responsibilities.

## Assurance policy (Engine-owned v1)

`profile resolve` accepts:

```json
{
  "schema_version": 1,
  "profile_id": "delivery",
  "mode": "sdd",
  "required_checks": ["source-tests", "security"],
  "optional_checks": ["performance"],
  "cost_limit": {"unit": "tokens", "value": 100000},
  "attempt_limit": 2
}
```

Rules:

- `profile_id` is a required lowercase hyphenated identifier used only as a report label; it is not a path and is unique within the input.
- `mode` is `vibe` or `sdd`. `required_checks`/`optional_checks` are duplicate-free identifier lists; a check cannot appear in both.
- Mandatory policy: `scope`, `checks`, `developer-acceptance` for both modes; `spec-review`, `verification`, `independent-review` additionally for `sdd`. A requested policy that removes a mandatory check, moves it to optional, or sets an incompatible mode fails `policy_invalid`.
- `cost_limit` is optional; `unit` is `tokens` or `cost_usd`; `value` is a finite nonnegative number. It cannot reduce the mandatory checks.
- `attempt_limit` is 1 or 2. More than two fails; zero/negative fails.
- The output reports effective required/optional checks, denied requests, accepted limits and findings. It does not select a model or claim execution.

## Metrics record (Engine-owned v1)

`metrics record` appends strict records to `docs/agents/runs/<run>/metrics.jsonl`:

```json
{
  "schema_version": 1,
  "metric_id": "m-01",
  "run_id": "engine-host-automation",
  "role": "factory-implementer",
  "phase": "implementation",
  "metric": "duration_ms",
  "value": 1234,
  "unit": "ms",
  "source": "observed",
  "coverage": "complete",
  "recorded_at": "2026-12-08T12:00:00+00:00",
  "details": null
}
```

Rules:

- `role`/`phase` are lowercase hyphenated identifiers; `metric` is a bounded lowercase token matching `[a-z][a-z0-9_]{0,63}` (for example `duration_ms`, `retries`, `tokens`, `cost`). `unit` is `ms`, `count`, `tokens`, `cost_usd` or `cost_credits`. `source` is `observed`, `reported` or `unknown`. `coverage` is `complete`, `partial` or `none`.
- `value` is a finite nonnegative number for `observed`/`reported`, and `null` for `unknown`. A non-null value with `source: unknown`, a negative/non-finite number or a missing unit fails.
- `details` is optional, `null`, or a flat object of string/number/boolean/null values with at most 16 keys and at most 8 KiB serialized; nested objects/arrays fail.
- `metric_id` is unique. An identical duplicate record is idempotent; a conflicting duplicate fails `conflict`.
- The input may be one object, a JSON array or JSONL. Every record is validated before the first append; records are appended in order; a partial append is reported so an identical retry can complete it idempotently.
- The run must exist. The ledger is created with mode 0600 on the first append. An absent ledger is valid for summarization and yields `records: 0`, `groups: []`, `unknown_count: 0`, `coverage: "none"` (exit 0); a malformed or unsafe ledger fails.
- The ledger is canonical compact JSONL with a trailing newline. Reading rejects empty lines, duplicate JSON fields, invalid UTF-8, non-finite numbers and non-regular/symlinked/hard-linked files.
- `metrics summarize` aggregates only numeric values and reports unknown counts. Unknown is never converted to zero.

## Path, hash and safety invariants

- Every project path is resolved from the actual Git root and must be relative, normalized, contained in the root, and free of `..`, empty segments, backslashes, `~` expansion and escaping symlinked parents.
- Managed files must be regular, single-hard-link and non-symlinked; writes use same-directory temporary files, flush, fsync and rename. Existing modes are not silently changed.
- `docs/agents/runs/` is execution metadata: setup journals/metrics may live there, but setup targets and bundle roots may not. No executable source or acceptance criteria are stored there.
- The `all` fingerprint excludes `docs/agents/runs/`; the narrower `source` fingerprint excludes all of `docs/agents/` (and `pentapro/changes/`). I8 run-local records therefore do not invalidate `source` or `all`, a setup target under `docs/agents/` does not change `source`, and a target elsewhere does change `source` and must be recorded.
- No command reads or writes user/global configuration, credentials, environment secrets or network resources.

## Decisions and alternatives

The approved decisions **I8-D-01..15** are recorded in [process.md](process.md#decisions-approved-before-implementation). The developer approved them on 2026-12-08 and confirmed the reconciled contract on 2026-12-09. Alternatives considered and rejected for I8:

- **Full YAML/TOML libraries:** rejected to avoid new dependencies and unbounded metadata scope; existing `saphyr` covers Markdown frontmatter and simple TOML is bounded.
- **Automatic README/AGENTS merge and replacement:** rejected because it cannot preserve project choices safely; reported as manual with an explicit decision.
- **Automatic lesson adoption:** rejected because the orchestrator owns the shared record and English prose; the Engine validates and deduplicates only.
- **Automatic metrics/telemetry:** rejected by the product contract and privacy boundary; records are explicit and local.
- **Network bundle fetch/repair:** rejected; verification is read-only and offline.
- **Global setup:** rejected; every operation is project-scoped and requires an explicit project root.

## Risks

- Bounded metadata parsing can under-report custom profile fields. It reports `unknown` rather than guessing; a future reviewed parser expansion is a separate change.
- Setup application can still be interrupted between files. The journal exposes the exact applied set and supports explicit rollback/complete; no multi-file atomicity is claimed.
- Bundle manifests are self-declared; hash verification proves byte equality, not publisher identity or legal compliance.
- Metrics depend on what the host exposes. Unknown values remain unknown; comparisons across unlike tasks are not established.
- Cross-platform path/link behavior is not certified in I8; Linux remains the exercised runtime.
