# PRODUCT — I8 host, setup, bundle, lessons, profile and metrics automation

## Intent

I8 makes the project-scoped parts of adopting and operating PentaPRO deterministic without taking authority away from the developer or the host. The Engine inspects installed host profiles, plans a safe setup, verifies a skill bundle, validates lesson candidates and assurance profiles, and records local metrics. It reports what it observed, preserves custom choices, and never invents host capability, adoption authority, measured values or setup effects.

The increment delivers six observable outcomes:

1. **Host and profile diagnostics that tell the truth.** A read-only inventory discovers project-local host profiles, extracts recognized metadata, preserves custom models, effort, instructions and permissions, and reports live capability as unverified.
2. **A safe setup plan and bounded apply.** A strict plan captures route, host, explicit README/license/instruction decisions, create-only files, idempotent ignore/attribute lines, preserved legacy logs and manual merge items. Apply requires an explicit authorization bound to the canonical plan and current snapshot, is journaled, and is recoverable only by an explicit action.
3. **Skill-bundle inventory and drift verification.** The Engine hashes a skill bundle, inventories skills, resources and licenses, validates a strict manifest and reports drift without replacing files.
4. **Lesson-candidate validation.** The Engine validates candidate structure, PDSA attempt bounds and unknown-cause honesty, and deduplicates candidates. Adoption remains an orchestrator action under actual authority.
5. **One assurance policy for Vibe and SDD.** Profile resolution enforces mandatory safety and acceptance checks; cost and attempt limits cannot remove or weaken them.
6. **Honest local metrics.** Explicit records capture measured duration, retries and available tokens/cost. Unknown values are `null`, never zero, and the Engine performs no automatic collection, telemetry or savings claim.

The product goal is **ENG-019** through **ENG-024**, not the full I9 parity and 1.0 programme.

## Users and journeys

- **Developer adopting PentaPRO in a project.** Asks for a host inventory, a setup plan and a bundle verification before enabling a factory workflow; sees missing roles, drift and manual merge items instead of a silent replacement.
- **Orchestrator preparing a factory run.** Resolves the effective assurance profile for a Vibe or SDD request, records local metrics, and validates lesson candidates returned by roles without handing adoption to the Engine.
- **Maintainer auditing an installation.** Verifies an installed skill bundle against a manifest, checks that custom host profiles were preserved, and inspects a setup journal after an interrupted apply.
- **Reviewer or verifier.** Reproduces every finding from project-relative files and stable JSON; confirms that no global, network, host or model effect occurred.

## Command surface

All commands are native, noninteractive and use `--project <git-root>` plus the global `--json` flag. They never reach the compatibility facade.

| Family | Commands | Mutation |
| --- | --- | --- |
| Host | `host inventory`, `host diagnose` | none |
| Setup | `setup plan`, `setup apply`, `setup recover` | apply/recover only |
| Bundle | `bundle inventory`, `bundle verify` | none |
| Lessons | `lessons check`, `lessons candidates` | none |
| Profile | `profile resolve` | none |
| Metrics | `metrics record`, `metrics summarize` | record appends to a run-local ledger |

The exact JSON and human output, exit statuses and error codes are specified below and in [project.md](project.md).

## Host capability and profile diagnostics

### I8-R1 — Project-local host catalog only

`host inventory` inspects only existing project-local profile directories: `.codex/agents` (Codex TOML), `.claude/agents` (Markdown), `.cursor/agents` (Markdown), `.github/agents` (Markdown or `.agent.md`), `.opencode/agents` (Markdown) and `.agents/agents` (Antigravity Markdown). A missing directory is reported as absent. The Engine never reads user/global configuration, never writes, and never creates a directory.

### I8-R2 — Bounded metadata extraction

For Markdown profiles, the Engine parses the leading frontmatter with the existing bounded YAML parser and extracts only recognized top-level keys: `name`, `description`, `model`, `mode`, `tools`, `permission`/`permissions`, `model_reasoning_effort` and `developer_instructions`. For Codex TOML, it extracts only simple top-level scalar assignments and a bounded triple-quoted `developer_instructions` block for the same recognized keys. Nested, multiline or unsupported values are reported as `unknown`; they are never guessed. A top-level `tools` or `permission`/`permissions` mapping is reduced to its key names, never its values; a sequence of scalars for those keys is reported as the declared list of tool/permission names. A Markdown profile without frontmatter is valid: declared fields are `null` and the instruction hash/length cover the whole file body. Unknown additional keys are counted but their values are not printed.

Logical role identity is the profile filename stem with `_` normalized to `-` (for example, `factory_spec` and `factory-spec` identify the same conventional role); for `.agent.md` files the `.agent.md` suffix is stripped before the filename stem is taken. The declared `name` is normalized the same way before comparison, so `name: factory_spec` in `factory-spec.agent.md` is **not** a finding. Only `normalize(declared) != normalize(filename_stem)` after both sides are normalized is reported as a finding; it is not used to overwrite the file.

### I8-R3 — Preserve custom choices

Declared model, effort, mode and tools are surfaced verbatim and marked `declared`, never normalized, defaulted or replaced. Instruction text is not printed. For Markdown, `instructions_bytes`/`instructions_sha256` cover the body after the closing frontmatter delimiter or the whole file body when no frontmatter exists; for TOML, they cover the bounded `developer_instructions` value when extractable, otherwise they are `unknown`. Permission and tool values are not printed; only their key names (or the declared name list) are reported. This preserves customization while avoiding unnecessary disclosure.

### I8-R4 — Capability honesty

The inventory reports `capability: "unverified"`. A present profile file proves only that a file exists; it does not prove host discovery, model availability, tool access, permissions, isolation or role execution. The Engine performs no host dispatch and no model call, and it never converts a template or file into a capability claim.

### I8-R5 — Profile diagnostics

`host diagnose` compares the six conventional factory role names (`factory-spec`, `factory-implementer`, `factory-verifier`, `factory-reviewer`, `factory-retrospective`, `factory-shipper`) with the discovered profiles. It reports missing roles, duplicate logical names, invalid profiles and the documented Cursor precedence (`.cursor/agents` shadows the same logical role in `.claude/agents` or `.codex/agents`). It does not claim live discovery. Findings exit 0 by default; `--strict` exits 1 when findings exist.

### I8-R6 — Host output stability

Both host commands emit stable ordering (host catalog order, then path order), the native JSON envelope and plain human output without ANSI. Findings name the host, role, path and reason. A profile that cannot be parsed is reported as `invalid` with a bounded reason; it does not abort the whole inventory.

## Setup planning and application

### I8-R7 — Strict setup plan

`setup plan` validates a caller-supplied strict v1 plan and emits a canonical copy plus findings. Fields are `schema_version`, `plan_id`, `run_id`, `host`, `route`, `snapshot` (`fingerprint`, `head`), `decisions`, `create`, `ensure_lines`, `preserve` and `manual`. Unknown fields fail. `snapshot.fingerprint` is the current `source` scope fingerprint, so editing change/contract records does not invalidate a setup plan while project files do. Planning does not require the run to exist; `setup apply` does. The canonical plan hash is SHA-256 over the canonical parsed JSON; a formatting-only rewrite does not change it.

### I8-R8 — One route and one host

`route` is exactly one of `plugin`, `skills-cli` or `manual`; `host` is one of the six supported host families. Mixed routes, a global route, an unsupported host or a missing route fails `plan_invalid`. The plan records the route as declared provenance; the Engine does not install anything.

### I8-R9 — Create-only files

A `create` action names a project-relative `path`, a project-relative `source` regular file and the source `sha256`. The target must be absent, or present with byte-identical content for an idempotent retry; a differing existing target fails `conflict` without overwrite. Targets cannot be under `docs/agents/runs/`, cannot be an `AGENTS.log` variant, and cannot traverse symlinked or non-regular parents.

### I8-R10 — Idempotent ignore and attribute lines

`ensure_lines` is limited to the root `.gitignore` and `.gitattributes`. Each line is nonempty, contains no CR/LF, and appears at most once in the plan. Apply appends only missing lines, preserves every existing byte as a prefix, and becomes a no-op when all lines already exist. Any other target fails `plan_invalid`.

### I8-R11 — Explicit project decisions

`decisions.readme`, `decisions.license`, `decisions.agents_md` and `decisions.claude_md` are explicit values. `readme` and `agents_md` are `preserve|create`; `license` adds `none`; `claude_md` adds `skip`. `skip` is limited to `claude_md` because a non-Claude host does not need that file, while `AGENTS.md` remains the shared instruction entrypoint; `none` is limited to `license` because no license is a valid decision. `create` requires a matching `create` action; `preserve` requires an existing file and forbids a create action; `none`/`skip` forbid one. Replacement, complementing, section merging and content synthesis are manual items, never automated.

### I8-R12 — Preserve and manual boundaries

Every `preserve` entry must exist and is reported; apply never touches it. A legacy `AGENTS.log` or `AGENTS.log.*` is never created, truncated or rewritten; if present it is preserved. `manual` entries are reported with a reason and are never applied. The Engine does not create a prompt log.

### I8-R13 — Explicit setup authorization

`setup apply` requires a strict authorization file with a nonempty `authority` reference, `kind: "setup"`, the **pre-apply** `source` snapshot `S0`, project-relative allowed path prefixes, and the canonical plan SHA-256. A path is allowed when it equals a prefix or starts with `prefix/`; every create source, create target and ensure-lines target must be allowed. A missing, out-of-scope or mismatched authorization fails before any write; a current snapshot different from `S0` on the **first** apply fails `snapshot_stale`. The run directory and `run.json` must exist for apply. The Engine records the authorization bytes as evidence; it cannot authenticate the human or verify that the referenced message exists. `S0` is provenance, not a permanent current-state requirement: recovery and idempotent retry validate against the journal and recorded hashes, not by requiring `current == S0`.

### I8-R14 — Journaled apply and explicit recovery

Apply takes the shared run lock, preflights every action, writes a journal with status `applying` and the pre-apply `S0` provenance, stages source bytes under the run directory, applies via same-directory temporary file, flush, fsync and rename, re-verifies hashes and preserved prefixes, and records `complete` with a **post-apply result snapshot `S1`** in the journal. A failure records `failed` with the exact applied set and the current per-action state; `result_snapshot` stays null until completion. Any non-terminal journal (`applying` or `failed`, including a crash that leaves `applying`) blocks a new apply for that plan ID until explicit recovery. `setup recover --transaction <id> --action rollback|complete` requires the same authorization identity (matching `authorization_sha256`) and validates the current tree against the journal's per-action `before_sha256`/`after_sha256`/`state`, not against `S0`: rollback restores `before_sha256` for applied actions and removes only targets the transaction created; complete applies only `pending`/`failed` actions whose source, target precondition and plan hash still match. No recovery is automatic. A `rolled_back` journal is terminal for that transaction/authorization and requires a new plan/transaction ID to re-apply; it is never reused. The double mutation of `S0` and `S1` is why recovery cannot use the first-apply snapshot check.

### I8-R15 — Idempotency and conflict honesty

An identical plan retry against an already-applied state succeeds without changing bytes when either (a) the current source snapshot equals the completed journal's recorded `result_snapshot` and the plan/authorization hashes match, or (b) a fresh authorization binds the current snapshot. A changed plan, changed target, changed source or a different first-apply snapshot fails `plan_conflict`, `snapshot_stale` or `conflict` without a partial silent write. On a completed journal, a retry validates the recorded result snapshot and per-action `after_sha256` values; it does not re-require the original `S0`. The Engine never claims multi-file power-loss atomicity.

## Skill bundle inventory and drift

### I8-R16 — Bundle inventory

`bundle inventory --bundle <dir>` scans an explicit project-relative bundle directory. Each immediate skill directory must contain a regular `SKILL.md`; the Engine parses bounded frontmatter for `name`, `description`, `license` and `metadata.version`. It hashes every regular file with SHA-256, classifies `skill`, `license`, `reference`, `asset`, `script`, `eval`, `agent` or `other`, and emits stable JSON with skills, resources, licenses, duplicates and findings. It does not write.

### I8-R17 — Manifest verification

`bundle verify --bundle <dir> --manifest <file>` validates a v1 manifest (`bundle_id`, optional `version`/`license`/`origin` which may be `null`, `root`, `files` with `path`/`sha256`/`kind`, and `skills` with `id`/`path` and optional `version`/`license`/`description`/`resources`) and compares it with the current inventory. `bundle inventory` emits exactly this schema, so its output is directly usable as `--manifest`; unknown identity metadata is `null`, never invented. It reports missing, extra and changed files, duplicate paths, skill ID/directory mismatches, missing `SKILL.md` or `LICENSE`, and unsafe paths. It never replaces, repairs or downloads a file. Findings exit 0 by default; `--strict` exits 1 when drift exists.

### I8-R18 — License inventory, not legal advice

The Engine verifies license file presence and content hash and records the declared license identifier. It does not interpret legal compatibility, approve redistribution or replace the repository's notices. No network or registry lookup is performed.

### I8-R19 — Canonical bundle output

Inventory and verification output use stable path ordering, the native JSON envelope and no ANSI. Unknown metadata is `null` or `unknown`, never invented. The inventory can be saved by the caller as a manifest; the Engine does not write it.

## Lessons and PDSA candidates

### I8-R20 — Lessons record check

`lessons check --lessons <file>` parses entries headed `## LL-NNN — Title` outside fenced code blocks, requires a stable unique ID and the record contract's fields: date; source role/task; project/environment/snapshot; trigger/observation; evidence reference/gaps; cause and confidence (`confirmed` or `hypothesis` in the record); correction/observed result; proposed prevention; applicability limits; status; and next verification or supersession reference. It validates the status enum (`proposed`, `in test`, `validated in context`, `superseded`, `discarded`). Recognized label aliases in the existing record are accepted, including combined labels such as `ID and date`, `Observation/cause/confidence`, `Proposed prevention and applicability limits`, `Limits/status` (which supplies both labels) and the singles (`Source`/`Source role`, `Context`/`Trigger`, `Observation/evidence`/`Evidence`, `Prevention hypothesis`/`Proposed prevention`, `Limits`/`Applicability limits`, `Next check`/`Next verification`). Extra record fields such as `Owner`, `Persistence/publication` and `Historical note` are permitted and ignored by structural validation, not treated as errors. A recognized label with a prose value that is not a valid enum counts as present but invalid. It reports duplicate IDs, missing fields, malformed headings and gaps. Existing entries that predate the full field set are reported, never rewritten. It is read-only.

### I8-R21 — Candidate validation and deduplication

`lessons candidates --input <file>` accepts a strict JSON array or JSONL of candidates. Each candidate carries source role/task, context, evidence references, cause and confidence (`confirmed`, `hypothesis` or `unknown`), correction/result, proposed prevention, limits, next verification, status, and a PDSA object with `attempts` (1–2), `outcome` (`succeeded`, `stopped` or `unknown`) and `stop_reason` (nonempty when outcome is not `succeeded`, otherwise null). An `unknown` cause must declare `unknown_cause: true`, set `cause` exactly to `"unknown"`, and cannot invent a cause; the description belongs in context/limits. Evidence locators are validated as project-relative bounded strings; their existence is reported as a finding, not authenticated. `candidate_id` is unique within the input; an identical duplicate is idempotent and a conflicting reuse fails. Candidates are deduplicated by canonical key `(source_role, context, cause_confidence, cause)`; the command reports accepted, rejected and duplicate candidates and never writes.

### I8-R22 — Adoption remains an orchestrator action

The Engine never appends to the lessons record and never assigns long-lived IDs. The orchestrator adopts candidates under actual authority, writes English entries, and preserves existing content. The Engine reports language as `unverified`; it does not claim to prove natural-language compliance.

## Assurance profiles

### I8-R23 — One mandatory policy for Vibe and SDD

`profile resolve --input <file>` validates a strict profile policy with a required lowercase hyphenated `profile_id` (a report label, not a file path), `mode` (`vibe` or `sdd`), `required_checks`, `optional_checks`, optional `cost_limit` (`unit`, `value`) and `attempt_limit`. A fixed mandatory set always applies: `scope`, `checks` and `developer-acceptance` for both modes; SDD additionally requires `spec-review`, `verification` and `independent-review`. Cost limits and attempt limits cannot remove, downgrade or bypass a mandatory check; an attempt limit outside 1–2 fails.

### I8-R24 — Transparent resolution

The command emits the effective required and optional checks, any denied removal or downgrade, the accepted cost/attempt limits and findings. It is read-only. `--strict` exits 1 when a requested policy is invalid or would weaken mandatory assurance. The Engine does not select models or claim that a policy was executed.

## Local metrics

### I8-R25 — Explicit local records

`metrics record --run <run-id> --input <file>` appends strict v1 records to `docs/agents/runs/<run-id>/metrics.jsonl`. The run must exist; the ledger is created with mode 0600 on the first append. Fields are `schema_version`, `metric_id`, `run_id`, `role`, `phase`, `metric`, `value`, `unit`, `source`, `coverage`, `recorded_at` and optional `details`. `role`/`phase` are lowercase hyphenated identifiers; `metric` is a bounded lowercase token such as `duration_ms`, `retries`, `tokens` or `cost`; `unit` is `ms`, `count`, `tokens`, `cost_usd` or `cost_credits`; `source` is `observed`, `reported` or `unknown`; `coverage` is `complete`, `partial` or `none`. `details` is optional, null, or a flat object of string/number/boolean/null values with at most 16 keys and at most 8 KiB serialized; nested objects/arrays fail. The input may be one object, a JSON array or JSONL: every record is validated before the first append, records are appended in order, and a partial append is reported so an identical retry can complete it idempotently.

### I8-R26 — Unknown is not zero

`value` is a finite nonnegative number for `observed`/`reported` and `null` for `unknown`. A non-null value with `source: unknown`, a negative value, a non-finite number or a missing unit fails `invalid_content`. Duplicate `metric_id` values are idempotent only when identical; conflicting reuse fails. The file is regular, non-symlinked, 0600, append-only and fsynced.

### I8-R27 — Summaries without invented savings

`metrics summarize --run <run-id>` reads the run-local ledger and reports per role/phase/metric the numeric count, sum, minimum and maximum, the unknown count and coverage. Aggregates use only numeric values; unknown values are never replaced by zero. An absent ledger is an empty summary (`records: 0`, `groups: []`, `unknown_count: 0`, `coverage: "none"`) with exit 0; a malformed or unsafe ledger fails. The command makes no wall-clock, token-saving or cost-saving claim and performs no network, provider or telemetry call.

### I8-R28 — Run-scoped, not global

Metrics exist only under an existing run directory. A missing run fails `not_found`; there is no project-wide or global metrics store, no automatic collection and no background export. The Engine does not infer provider prices or convert credits to money.

## Cross-cutting contract

### I8-R29 — Native CLI and errors

All I8 commands use the native JSON envelope `{ "schema_version": 1, "command": "...", "data": ... }` on stdout for success and `{ "schema_version": 1, "command": "...", "error": { "code": "...", "message": "..." } }` on stderr for failure, with empty stdout on failure. Exit status is 0 for success (including read-only findings by default), 1 for operational/validation findings and `--strict` failures, and 2 for usage/configuration errors. JSON output contains no ANSI. Human output is plain, deterministic and noninteractive.

### I8-R30 — No external or global effects

I8 performs no network, telemetry, model, host dispatch, Git mutation, credential access or global/user configuration write. Every path is project-relative, contained in the resolved project root, and refuses symlinks, hard links, non-regular managed files and escaping parents. The only writes are the bounded setup journal/apply under `docs/agents/runs/` and the explicit local metrics ledger; setup targets are outside run records.

### I8-R31 — Accepted behavior remains stable

I1–I7 commands, JSON shapes, exit classes, `run.json` v1, `events.jsonl` v1, plan/events/receipts/TDD and closeout/delivery records remain unchanged. I8 adds new native commands and run-local files only. Regression suites continue to pass.

### I8-R32 — Honest limits

The Engine cannot authenticate a human authorization, prove live host discovery or capability, certify a model/effort selection, establish legal license compatibility, verify English prose, prove semantic quality, measure unavailable usage, or certify cross-platform behavior. These limits are reported, not hidden.

## Acceptance summary

I8 is acceptable only when every **S** row in [oracle-matrix.md](oracle-matrix.md) has a targeted Rust or black-box case on a fixed snapshot, I1–I7 regression remains green, independent verification and review pass, and the developer explicitly accepts the result. Passing structure checks do not authorize result acceptance or publication.
