# I8 behavior and oracle matrix

Status: **Normative contract and oracle — accepted and archived 2026-12-09. Spec review (`spec-i8-02` PASS WITH NOTES), post-review clarifications, I8-D-01..15 approval (2026-12-08), contract confirmation (2026-12-09), independent verification (`verify-i8-09` PASS) and review (`review-i8-03` PASS) are complete.** Where an implementation convenience disagrees with a row, the row wins unless the developer accepts a recorded divergence.

## Oracle identity and recovery method

- **Contract oracle:** this change's [PRODUCT](product.md), [PROJECT](project.md) and [PRODUCTION](production.md), plus the target specification [§4.1](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/pentapro-engine-especificacao-inicial-rust.md) (`PP-01`, `PP-02`, `PP-07`, `PP-09`, `PP-16`, `PP-17`, `PP-24`; `PP-15` is deferred to I9 and is not an I8 requirement), the software-factory [run records](../../../../skills/software-factory/references/run-records.md), [invocation events](../../../../skills/software-factory/references/invocation-events.md) and [change records](../../../../skills/software-factory/references/change-records.md) contracts, and [continuous improvement](../../../../docs/agents/continuous-improvement.md).
- **No external oracle:** host inventory, setup plan/journal, bundle manifest, lessons candidate, assurance policy and metrics formats are new Engine-owned v1 formats. Targeted Rust and black-box tests are the evidence; no upstream comparison is fabricated.
- **Regression oracle:** accepted I1–I7 suites and formats (`run.json` v1, `events.jsonl` v1, plan/events/receipts/TDD, closeout/delivery).
- **Method:** disposable Git projects with seeded host profiles, skill bundles, lessons records, policy inputs, run directories and metrics ledgers. Normalize only temporary roots, timestamps, durations and absolute paths in messages; never normalize keys, field presence, IDs, hashes, statuses or modes.

Legend: **S** supported in I8; **D** deferred/refused with an explicit diagnostic; **O** out of I8 with another owner.

## ENG mapping

| Requirement | I8 rows | Disposition |
| --- | --- | --- |
| ENG-019 host capability/role inventory and profile diagnostics; preserve custom models, effort, instructions and permissions; never invent capability | `I8-HOST-*` | S; live discovery remains unverified |
| ENG-020 setup plan/apply preserving manifests, licenses, README decisions, mandatory instructions and append-only logs; routes distinct | `I8-SETUP-*` | **S** for the bounded create/ensure-lines/journal scope; **Partial** for mandatory AGENTS/README instruction merge and content complementing, which remain explicit manual items (I8-D-07) |
| ENG-021 skill bundle manifests, resources/license inventory, hash verification, read-only drift; no forced replacement | `I8-BUNDLE-*` | S |
| ENG-022 PDSA attempt limits, unknown-cause handling, deduplicated candidates; only orchestrator adopts English lessons | `I8-LESSON-*` | S for validation/deduplication; adoption is orchestrator-owned |
| ENG-023 Vibe and SDD profiles share assurance policy; cost controls cannot bypass mandatory safety/acceptance | `I8-PROFILE-*` | S |
| ENG-024 local metrics for measured duration, retries and available tokens/cost; unknown != zero; no automatic telemetry or savings claims | `I8-METRIC-*` | S |
| ENG-027/028 mutation safety, no implicit activation | `I8-STATUS-*`, `I8-BOUND-*` | S for I8 scope |
| I1–I7 accepted behavior/formats | `I8-BOUND-*` | regression only |

## PP to I8 traceability

The target-spec PentaPRO requirements are broader than I8. This table makes the disposition explicit and prevents unaccounted scope.

| PP requirement | I8 engagement | Disposition |
| --- | --- | --- |
| PP-01 setup/doctor/upgrade | `I8-SETUP-*`, `I8-HOST-*` | **Partial**: project-scoped setup plan/apply, create-only + ensure-lines, host/profile diagnostics. No upgrade, no global setup, no README/AGENTS merge. |
| PP-02 skill/agent registry | `I8-HOST-*`, `I8-BUNDLE-*` | **Partial**: project-local profile inventory and bundle manifest/hash verification. No global registry, lock installation, dependency graph or live capability attestation. |
| PP-07 policy and authority | `I8-SETUP-10`..`I8-SETUP-14`, `I8-BOUND-*` | **Partial**: explicit setup authorization bound to plan/snapshot and path scope. General policy resolution and all effect classes remain I9/other owners. |
| PP-09 model routing | `I8-HOST-04`..`I8-HOST-06` | **Partial**: preserve and report declared model/effort; never select, validate availability or fallback. Full routing remains I9. |
| PP-15 process audit | none | **Deferred to I9**: I8 has no run/period audit report command and makes no coverage claim. |
| PP-16 metrics and budget | `I8-METRIC-*` | **Partial**: explicit local metrics and unknown-preserving summaries. No budget enforcement, provider pricing or automatic collection. |
| PP-17 lessons learned | `I8-LESSON-*` | **Partial**: validate/deduplicate candidates; adoption and English prose remain orchestrator actions. |
| PP-24 evaluation and skill improvement | `I8-BUNDLE-*` | **Partial**: inventory and hash drift only. No eval runner, model comparison or certification. |

## 1. Host and profile diagnostics

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-HOST-01 | `host inventory` reads only the six project-local catalog directories and reports a missing directory as absent without creating it. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-catalog` |
| I8-HOST-02 | Markdown frontmatter is parsed with the existing bounded YAML parser; only recognized top-level scalar keys are extracted. Nested/multiline recognized values are `unknown`; a top-level tools/permission mapping is reduced to key names and a scalar sequence to declared names. A profile without frontmatter is valid and covers the whole body. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-markdown` |
| I8-HOST-03 | Codex TOML extracts only simple top-level scalar assignments and a bounded triple-quoted `developer_instructions` block; tables, arrays, other multiline values and nested structures are `unknown`. No TOML dependency is added. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-toml` |
| I8-HOST-04 | Recognized metadata is `name`, `description`, `model`, `mode`, `tools`, `permission`/`permissions`, `model_reasoning_effort` and `developer_instructions`; unknown keys are counted, not printed. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-keys` |
| I8-HOST-05 | Declared model, effort, mode and tools are reported verbatim as `declared`; they are never defaulted, normalized or replaced. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-preserve` |
| I8-HOST-06 | Instruction text is never printed. Markdown `instructions_bytes`/`instructions_sha256` cover the body after frontmatter or the whole file when there is none; TOML covers the bounded `developer_instructions` value when extractable, otherwise `unknown`. Permission/tool values are not printed; only key names or declared names are reported. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-privacy` |
| I8-HOST-07 | Capability is always `unverified`; a profile file does not prove discovery, model availability, tools, permissions, isolation or execution. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-capability` |
| I8-HOST-08 | Unsafe, oversized, symlinked, hard-linked or non-regular profile files are reported `invalid` without aborting the whole inventory. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-unsafe` |
| I8-HOST-09 | `host diagnose` compares the six conventional role names and reports missing, duplicate, invalid and shadowed profiles. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-diagnose` |
| I8-HOST-10 | Cursor precedence is reported: `.cursor/agents` shadows the same logical role in `.claude/agents` or `.codex/agents`. The Engine does not claim live discovery. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-shadow` |
| I8-HOST-11 | Host findings exit 0 by default; `--strict` exits 1 when findings exist. Both commands are read-only. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-strict` |
| I8-HOST-12 | Output uses catalog order then path order, the native JSON envelope and no ANSI; human output is plain and deterministic. | [product.md](product.md#host-capability-and-profile-diagnostics) | `i8-host-output` |
| I8-HOST-13 | Logical role identity is the filename stem with `_` normalized to `-`; `.agent.md`/`.md`/`.toml` suffixes are stripped. The declared `name` is normalized the same way before comparison; only a normalized mismatch is a finding, so `name: factory_spec` in `factory-spec.agent.md` is not. It never rewrites the profile. | [project.md](project.md#host-catalog-and-metadata) | `i8-host-identity` |

## 2. Setup planning and application

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-SETUP-01 | `setup plan` validates a strict v1 object with plan/run IDs, host, route, snapshot, decisions, create, ensure_lines, preserve and manual; unknown fields fail. | [project.md](project.md#setup-plan-engine-owned-v1) | `i8-setup-schema` |
| I8-SETUP-02 | The canonical plan hash is SHA-256 over canonical parsed JSON; formatting-only differences do not change it, while a same-ID different-content plan conflicts. | [project.md](project.md#setup-plan-engine-owned-v1) | `i8-setup-canonical` |
| I8-SETUP-03 | `route` is exactly one of `plugin`, `skills-cli`, `manual`; `host` is one of six; mixed/global/unsupported values fail. | [product.md](product.md#setup-planning-and-application) | `i8-setup-route` |
| I8-SETUP-04 | A `create` target must be absent or byte-identical to its declared source; a differing target fails without overwrite. Targets cannot be under `docs/agents/runs/` or a legacy log. | [project.md](project.md#setup-plan-engine-owned-v1) | `i8-setup-create` |
| I8-SETUP-05 | Create sources are project-relative regular files with a matching SHA-256; symlinked/hard-linked/escaping paths fail. | [project.md](project.md#setup-plan-engine-owned-v1) | `i8-setup-source` |
| I8-SETUP-06 | `ensure_lines` is limited to root `.gitignore` and `.gitattributes`; lines are nonempty, CR/LF-free and unique; apply appends only missing lines and preserves the existing prefix. | [product.md](product.md#setup-planning-and-application) | `i8-setup-lines` |
| I8-SETUP-07 | README, license, AGENTS.md and CLAUDE.md decisions are explicit; `create` requires a matching action, `preserve` requires an existing file, `none`/`skip` forbid one. | [project.md](project.md#setup-plan-engine-owned-v1) | `i8-setup-decisions` |
| I8-SETUP-08 | Replacement, complementing and Markdown section merging are manual items; the Engine never rewrites README/AGENTS.md/CLAUDE.md. | [product.md](product.md#setup-planning-and-application) | `i8-setup-manual` |
| I8-SETUP-09 | Preserve paths are never touched. A legacy `AGENTS.log`/`AGENTS.log.*` is never created, truncated or rewritten; no prompt log is created. | [product.md](product.md#setup-planning-and-application) | `i8-setup-preserve` |
| I8-SETUP-10 | `setup apply` requires a strict authorization with nonempty authority, `kind: setup`, pre-apply `source` snapshot `S0`, allowed prefixes and canonical plan SHA; the first apply checks current == `S0`; missing/stale/out-of-scope fails before writes. | [project.md](project.md#setup-authorization-engine-owned-v1) | `i8-setup-authorization` |
| I8-SETUP-11 | Apply takes the shared run lock, preflights every action, stages sources, writes the journal as `applying`, applies create/ensure-lines atomically, and records `complete`. | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-apply` |
| I8-SETUP-12 | A failure records `failed` with the exact applied set; any non-terminal journal (`applying` or `failed`, including a crash) blocks a dependent apply until explicit recovery; no automatic retry, repair, cleanup or lock deletion occurs. | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-failed` |
| I8-SETUP-13 | `setup recover --action rollback` restores backups and removes only targets this transaction created; `--action complete` applies only remaining actions whose hashes/preconditions/plan still match. | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-recover` |
| I8-SETUP-14 | Recovery requires the same authorization identity and plan hash and validates the journal's per-action `before_sha256`/`after_sha256`/state; it does not require the current tree to equal the original pre-apply snapshot. Missing/mismatched/unsafe transactions fail without force. | [product.md](product.md#setup-planning-and-application) | `i8-setup-recover-scope` |
| I8-SETUP-15 | An identical completed retry is a no-op when the current source equals the journal's `result_snapshot` and plan/authorization hashes match, or when a fresh authorization binds the current snapshot. Changed plan/source/target or a different first-apply snapshot fails `plan_conflict`/`conflict`/`snapshot_stale` without a silent partial write. | [product.md](product.md#setup-planning-and-application) | `i8-setup-idempotent` |
| I8-SETUP-16 | Setup targets stay outside `docs/agents/runs/`; journals, authorization, backups and staged copies stay inside it and are excluded from the source fingerprint. | [project.md](project.md#storage-layout) | `i8-setup-isolation` |
| I8-SETUP-17 | Planning validates the run ID but does not require the run to exist; apply requires `docs/agents/runs/<run>/run.json` because the journal is run-local. | [product.md](product.md#setup-planning-and-application) | `i8-setup-run` |
| I8-SETUP-18 | Journal actions record `state` (`pending`, `applied`, `skipped`, `failed`) and `created`; rollback removes only targets this transaction created and restores applied ensure-lines backups. | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-action-state` |
| I8-SETUP-19 | Journal records `pre_apply_snapshot` `S0` and `result_snapshot` `S1` (null until completion); the first apply checks current == `S0`, while recover/retry use journaled action hashes/`S1`. Strict per-kind action fields reject unknown/missing fields. | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-snapshot-lifecycle` |
| I8-SETUP-20 | A `rolled_back` journal is terminal for that transaction/authorization; `result_snapshot` stays null and re-apply requires a new plan/transaction ID (the rolled-back transaction is never reused). | [project.md](project.md#setup-journal-and-recovery) | `i8-setup-rollback-terminal` |

## 3. Skill bundle inventory and drift

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-BUNDLE-01 | `bundle inventory` requires an explicit project-relative `--bundle`; symlinked, hard-linked, non-regular or escaping paths fail. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-root` |
| I8-BUNDLE-02 | Each immediate child with `SKILL.md` is a skill; a frontmatter `name` differing from the directory is a finding, and the directory remains the identity. | [project.md](project.md#bundle-manifest-engine-owned-v1) | `i8-bundle-skill` |
| I8-BUNDLE-03 | Every regular file is hashed with SHA-256 and classified `skill`, `license`, `reference`, `asset`, `script`, `eval`, `agent` or `other`; output is path-sorted. | [project.md](project.md#bundle-manifest-engine-owned-v1) | `i8-bundle-files` |
| I8-BUNDLE-04 | Bounded frontmatter extracts `name`, `description`, `license` and `metadata.version`; unknown metadata is `null`/`unknown`, never invented. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-metadata` |
| I8-BUNDLE-05 | Every skill is expected to contain `LICENSE`; presence and hash are recorded and the declared identifier is surfaced. No legal interpretation is made. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-license` |
| I8-BUNDLE-06 | `bundle verify` accepts a v1 manifest with `bundle_id`, optional `version`/`license`/`origin` (null when unknown), `root`, files and skills; invalid fields/hashes fail. `bundle inventory` emits the same schema. | [project.md](project.md#bundle-manifest-engine-owned-v1) | `i8-bundle-manifest` |
| I8-BUNDLE-07 | Verification reports missing, extra and changed files, duplicate paths, skill ID/path mismatches, missing `SKILL.md`/`LICENSE` and unsafe paths. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-drift` |
| I8-BUNDLE-08 | Verification never replaces, repairs, downloads or writes a file. Findings exit 0 by default; `--strict` exits 1 on drift. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-readonly` |
| I8-BUNDLE-09 | Inventory emits a canonical manifest on stdout; the Engine does not save it. Output uses the native envelope and no ANSI. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-output` |
| I8-BUNDLE-10 | Hash equality proves byte identity only; publisher identity, registry provenance and legal compatibility are not claimed. | [product.md](product.md#skill-bundle-inventory-and-drift) | `i8-bundle-limits` |

## 4. Lessons and PDSA candidates

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-LESSON-01 | `lessons check` parses `## LL-NNN — Title` entries and requires a stable unique ID. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-headings` |
| I8-LESSON-02 | Required fields follow the record's entry format: date; source role/task; project/environment/snapshot; trigger/observation; evidence; cause and confidence; correction/result; proposed prevention; applicability limits; status; next verification or supersession reference. Extra fields are permitted and ignored; missing fields are findings. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-fields` |
| I8-LESSON-03 | Record cause is `confirmed` or `hypothesis` (candidates may add `unknown`); status is one of `proposed`, `in test`, `validated in context`, `superseded`, `discarded`; duplicate IDs and malformed headings are findings. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-status` |
| I8-LESSON-04 | `lessons candidates` accepts a strict JSON array or JSONL candidate set with the documented fields. | [project.md](project.md#lessons-candidate-engine-owned-v1) | `i8-lesson-schema` |
| I8-LESSON-05 | `cause_confidence` is `confirmed`, `hypothesis` or `unknown`; `unknown` requires `unknown_cause: true` and no invented cause. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-cause` |
| I8-LESSON-06 | PDSA `attempts` is 1 or 2 and `outcome` is `succeeded`, `stopped` or `unknown`; `stopped`/`unknown` require a nonempty `stop_reason`, `succeeded` may use null; more than two fails. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-pdsa` |
| I8-LESSON-07 | Candidates deduplicate by canonical `(source_role, context, cause_confidence, cause)`; unknown causes use `cause: "unknown"` for stability; duplicates are reported, not silently dropped. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-dedup` |
| I8-LESSON-08 | The Engine never appends to the lessons record and never assigns `LL-NNN` IDs; adoption and English prose remain orchestrator actions. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-boundary` |
| I8-LESSON-09 | Language is reported `unverified`; the Engine does not claim to prove English or semantic quality. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-language` |
| I8-LESSON-10 | Both lessons commands are read-only and emit the native envelope/no ANSI. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-readonly` |
| I8-LESSON-11 | `lessons check` ignores fenced code blocks and accepts documented label aliases from the existing record, including combined labels (`ID and date`, `Observation/cause/confidence`, `Proposed prevention and applicability limits`, `Limits/status`); legacy entries missing fields are reported, never rewritten. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-aliases` |
| I8-LESSON-12 | Candidate evidence locators are project-relative bounded strings; existence is reported as a finding, not authenticated. | [product.md](product.md#lessons-and-pdsa-candidates) | `i8-lesson-evidence` |
| I8-LESSON-13 | `candidate_id` is unique within the input; an identical duplicate is idempotent and conflicting reuse fails. | [project.md](project.md#lessons-candidate-engine-owned-v1) | `i8-lesson-candidate-id` |

## 5. Assurance profiles

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-PROFILE-01 | `profile resolve` validates a strict policy with profile ID, mode, required/optional checks, optional cost limit and attempt limit. | [project.md](project.md#assurance-policy-engine-owned-v1) | `i8-profile-schema` |
| I8-PROFILE-02 | Mode is `vibe` or `sdd`; check lists are duplicate-free identifiers and a check cannot be both required and optional. | [product.md](product.md#assurance-profiles) | `i8-profile-checks` |
| I8-PROFILE-03 | Mandatory for both modes: `scope`, `checks`, `developer-acceptance`. SDD additionally requires `spec-review`, `verification`, `independent-review`. | [product.md](product.md#assurance-profiles) | `i8-profile-mandatory` |
| I8-PROFILE-04 | Removing, downgrading or bypassing a mandatory check fails `policy_invalid`; cost limits cannot weaken assurance. | [product.md](product.md#assurance-profiles) | `i8-profile-assurance` |
| I8-PROFILE-05 | Cost limit unit is `tokens` or `cost_usd`, value finite nonnegative; it is reported but never removes a check. | [project.md](project.md#assurance-policy-engine-owned-v1) | `i8-profile-cost` |
| I8-PROFILE-06 | Attempt limit is 1 or 2; zero/negative or greater than two fails. | [project.md](project.md#assurance-policy-engine-owned-v1) | `i8-profile-attempts` |
| I8-PROFILE-07 | Output reports effective required/optional checks, denied requests, accepted limits and findings; `--strict` exits 1 on invalid/weakening policy. | [product.md](product.md#assurance-profiles) | `i8-profile-output` |
| I8-PROFILE-08 | The command is read-only, selects no model and makes no execution claim. | [product.md](product.md#assurance-profiles) | `i8-profile-readonly` |

## 6. Local metrics

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-METRIC-01 | `metrics record` appends strict v1 records to `docs/agents/runs/<run>/metrics.jsonl`; the run must exist and the ledger is created with mode 0600 on first append. | [project.md](project.md#metrics-record-engine-owned-v1) | `i8-metric-schema` |
| I8-METRIC-02 | Fields are metric ID, run, role, phase, metric, value, unit, source, coverage, recorded time and optional details; unknown fields fail. | [project.md](project.md#metrics-record-engine-owned-v1) | `i8-metric-fields` |
| I8-METRIC-03 | `source` is `observed`, `reported` or `unknown`; `unknown` requires `value: null`; non-null unknown, negative/non-finite or missing unit fails. | [product.md](product.md#local-metrics) | `i8-metric-unknown` |
| I8-METRIC-04 | `unit` is `ms`, `count`, `tokens`, `cost_usd` or `cost_credits`; `coverage` is `complete`, `partial` or `none`. | [project.md](project.md#metrics-record-engine-owned-v1) | `i8-metric-units` |
| I8-METRIC-05 | Duplicate `metric_id` is idempotent only when identical; conflicting reuse fails. | [product.md](product.md#local-metrics) | `i8-metric-duplicate` |
| I8-METRIC-06 | The ledger is regular, non-symlinked, 0600, canonical compact JSONL with a trailing newline, append-only and fsynced. | [project.md](project.md#metrics-record-engine-owned-v1) | `i8-metric-ledger` |
| I8-METRIC-07 | `metrics summarize` aggregates numeric values only and reports counts/sum/min/max, unknown counts and coverage; unknown is never zero. An absent ledger yields an empty summary with exit 0; a malformed/unsafe ledger fails. | [product.md](product.md#local-metrics) | `i8-metric-summary` |
| I8-METRIC-08 | No automatic collection, telemetry, network, provider-price inference or savings claim is made. | [product.md](product.md#local-metrics) | `i8-metric-boundary` |
| I8-METRIC-09 | Metrics are run-scoped; there is no project-wide or global ledger. | [product.md](product.md#local-metrics) | `i8-metric-scope` |
| I8-METRIC-10 | Summaries are read-only and use the native envelope/no ANSI. | [product.md](product.md#local-metrics) | `i8-metric-output` |
| I8-METRIC-11 | `metric` uses `[a-z][a-z0-9_]{0,63}`; `details` is null or a flat scalar object (≤16 keys, ≤8 KiB); the input may be one object/array/JSONL and is fully validated before the first append. | [project.md](project.md#metrics-record-engine-owned-v1) | `i8-metric-shape` |

## 7. Status, errors and boundaries

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I8-STATUS-01 | Every I8 command emits the native JSON envelope on stdout and the native error envelope on stderr with empty stdout. | [product.md](product.md#cross-cutting-contract) | `i8-status-envelope` |
| I8-STATUS-02 | Exit classes are 0 success/findings, 1 operational/validation/`--strict`, 2 usage/configuration. | [product.md](product.md#cross-cutting-contract) | `i8-status-exits` |
| I8-STATUS-03 | Human output is plain, deterministic and noninteractive; JSON has no ANSI. | [product.md](product.md#cross-cutting-contract) | `i8-status-human` |
| I8-STATUS-04 | `--project` resolves the actual Git root; a mismatch or missing root fails. | [production.md](production.md#files-ownership-and-modes) | `i8-status-root` |
| I8-STATUS-05 | Preconditions fail before a partial record or target write; errors name the code, path and remediation. | [product.md](product.md#cross-cutting-contract) | `i8-status-precondition` |
| I8-BOUND-01 | I1–I7 commands, formats and records remain unchanged; regression suites pass. | [product.md](product.md#cross-cutting-contract) | `i8-bound-regression` |
| I8-BOUND-02 | No network, telemetry, model, host dispatch, Git mutation, credential access or global/user write. | [product.md](product.md#cross-cutting-contract) | `i8-bound-no-effects` |
| I8-BOUND-03 | Project-relative containment; symlink, hard-link, non-regular and escaping-parent inputs fail with stable diagnostics. | [project.md](project.md#path-hash-and-safety-invariants) | `i8-bound-path-safety` |
| I8-BOUND-04 | Setup targets stay outside `docs/agents/runs/`; only run-local journals/metrics are written there. | [project.md](project.md#storage-layout) | `i8-bound-run-isolation` |
| I8-BOUND-05 | The Engine cannot authenticate a human, prove host discovery, certify a model/effort, establish legal license compatibility, verify English prose, prove semantic quality, measure unavailable usage or certify cross-platform behavior. | [product.md](product.md#cross-cutting-contract) | `i8-bound-limits` |
| I8-BOUND-06 | No I8 command creates a run directory, edits `run.json`/`events.jsonl`, publishes a commit or changes host configuration. | [product.md](product.md#cross-cutting-contract) | `i8-bound-records` |

## 8. Deferrals and limits

| ID | Disposition | Reason |
| --- | --- | --- |
| I8-DEF-01 | D | Global/user-wide setup and host/agent invocation are out of scope; project-scoped only. |
| I8-DEF-02 | D | Live host discovery, model availability, permission enforcement and isolation certification remain unverified. |
| I8-DEF-03 | D | Automatic README/AGENTS section merge, replacement and complementing remain manual. |
| I8-DEF-04 | D | Automatic lesson adoption and natural-language/English validation remain orchestrator responsibilities. |
| I8-DEF-05 | D | Automatic metrics collection, telemetry, provider pricing and savings claims are excluded. |
| I8-DEF-06 | D | Network bundle fetch, registry verification and forced repair/replacement are excluded. |
| I8-DEF-07 | D | Receipt-only Git diff classification (deferred by I7-DEF-01) remains deferred to I9 or the Python helper. |
| I8-DEF-08 | O | I9 full parity, cross-platform certification, licensing release, distribution, performance and 1.0. |
