# PRODUCT — native SDD behavior

Status: accepted scoped collection baseline, 2026-11-22. Source acceptance: the owner approved the reviewed migration result with “sim, prossiga” after the consolidation/archive/commit/normal-push scope was presented.

The collection supports a five-dimensional specification and an agent-guided change lifecycle. The current collection has 26 reusable skill packages (24 at the 2026-11-22 baseline); the native factory coordinates requested end-to-end work without requiring a prompt for every stage. Exploration-only and narrower requests retain their scope.

## Requirements and scenarios

| ID | Change intent | Observable contract and acceptance scenario |
| --- | --- | --- |
| REQ-SDD-1 / SC-SDD-1 | Add | Given a new or existing project, when setup prepares native tooling, active changes belong under pentapro/changes and archive is a separate subdirectory; no fake active change or accepted baseline is created. |
| REQ-SDD-2 / SC-SDD-2 | Modify | Given an outcome request, the host main session clarifies scope and dispatches specification review, implementation, verification and review without requiring a prompt for each skill; exploration-only requests stop within scope. |
| REQ-SDD-3 / SC-SDD-3 | Add | Every active change has change.md and product/project/production/proof/process.md, explicit stable IDs and baseline/unchanged links; names use two or three lowercase hyphen-separated words and do not collide with history. |
| REQ-SDD-4 / SC-SDD-4 | Modify | Before final result approval, root pillar scaffolds stay Pending and existing baseline facts stay unchanged; tasks and evidence record current work inside the change. |
| REQ-SDD-5 / SC-SDD-5 | Add | When the developer explicitly accepts the reviewed result after its scope is presented, consolidation/archive/commit/normal push proceed by default; silence and process-policy approval do not count. Separate/local-only directions prevail. |
| REQ-SDD-6 / SC-SDD-6 | Add | On negative feedback or changed baseline, affected contract/review/test evidence is re-evaluated before closure; prior passing evidence is not relabeled for changed software. |
| REQ-SDD-7 / SC-SDD-7 | Add | After accepted reconciliation across affected dimensions, the change moves to archive/YYYY-MM-DD_name with local date, preserved unaffected requirements/scenarios and repaired links; a collision never overwrites content. |
| REQ-SDD-8 / SC-SDD-8 | Add | On cancellation, record partial effects and recovery; do not promote abandoned intent or automatically revert source; unresolved effects keep archival pending and archived disposition remains cancelled. |
| REQ-SDD-9 / SC-SDD-9 | Remove | Active setup, role instructions, runner and current guides require no separate SDD executable or configurable schema; historical records and permitted attribution remain identifiable as such. |
| REQ-SDD-10 / SC-SDD-10 | Preserve | Host model/effort choices, read-only review boundaries, privacy/prompt rules, independent grading and safe package export continue; a template/model label is not runtime evidence. |

The [completed change](../changes/archive/2026-11-22_native-sdd-process/product.md) retains the original change-intent context. The requirements/scenario IDs above are preserved as the accepted scoped baseline; later work must preserve unaffected behavior.


## Engine I1 — accepted 2026-11-26

Requirements ENG-001–005, ENG-027 and ENG-028 for the bounded first increment are implemented by the local Rust `pentapro` CLI: native initialization, change creation/list/show and structural validation with human/JSON output. See the [accepted contract](../changes/archive/2026-11-26_engine-foundation/product.md) for exact behavior and scenarios. Validation is structural, not human acceptance. Full OpenSpec compatibility and additional deterministic factory capabilities remain pending future increments; the linked inventories are research, not evidence of delivered behavior.


## OpenSpec read compatibility I2 — accepted 2026-11-27

The Engine provides the limited read-only `compat openspec list --specs [--json]` and `compat openspec show ID --type spec [--json]` forms, with explicit refusals for unsupported commands, root configurations, identifier ordering and operating systems as defined in the [accepted contract](../changes/archive/2026-11-27_openspec-reading/product.md). It does not implement OpenSpec validation or full parity. In the explicitly documented compatibility behavior, a selected capability directory symlink may expose an external `spec.md`; the composed final-file link fallback has additional containment requirements.


## OpenSpec validation I3 — accepted 2026-12-02

The Engine provides `pentapro compat openspec validate ID --type spec [--json] [--strict]`: an offline, read-only validator for one explicitly typed main spec against the pinned 2.2.0 rules, covering schema shape, placeholders, requirement/scenario structure and warnings; `--strict` turns a warning into a failed exit. Unsupported forms and malformed inputs fail with typed diagnostics, and the selected capability-directory read may follow links outside the project as documented. See the [accepted contract](../changes/archive/2026-12-02_openspec-validation/product.md). This is bounded rule evidence, not exhaustive parity.


## OpenSpec stores and worksets I4 — accepted 2026-12-04

The Engine adds the noninteractive stores/worksets/root/environment surface: global path and config reads, root precedence with `--store`/`--store-path`, `store setup|register|unregister|remove|list|doctor`, `workset create|list|remove`, legacy `project.md` and registry-`repos` preservation, and binding to I2/I3 list/show/validate. TTY prompts, `workset open`, `context`, root `doctor`, config writes and `init`/`update` migrations were explicitly deferred to I5. See the [accepted contract](../changes/archive/2026-12-04_engine-stores-worksets/product.md).


## Engine extended parity I5 — accepted 2026-12-05

The Engine delivers the remaining I5 surfaces: the static `view` dashboard, engine-native shell completions and `__complete`, local `version` with offline `--check` and `install` refusal, global `config`/profiles, skills-only `init`/`update` integrations with pinned assets and the supported-tools catalog, interactive store/workset prompts, and real `workset open`/`.code-workspace` generation. Divergences are explicit: no registry upgrade or self-upgrade, no standalone download, project-scoped skills only, no telemetry, host-dependent prompt rendering not byte-identical, and atomic 0600 global config. See the [accepted contract](../changes/archive/2026-12-05_engine-extended-parity/product.md) and [behavior/oracle matrix](../changes/archive/2026-12-05_engine-extended-parity/oracle-matrix.md). Linux is the only exercised runtime; Windows/macOS behavior is modeled only.


## Engine task state I6 — accepted 2026-12-07

The Engine delivers deterministic factory bookkeeping for ENG-013, ENG-014, ENG-015, ENG-016 and ENG-029: a versioned task plan with dependency-aware next-task selection and scope-overlap diagnostics, compare-and-swap run checkpoints that stay compatible with the Python `run_state.py` v1 format, append-only invocation events compatible with `run_events.py` v1, criterion evidence and command receipts compatible with `command_evidence.py` v1, and receipt-backed TDD evidence in Engine-owned `plan.json`/`tdd.jsonl`. `run.json` and `events.jsonl` remain v1; the Python helpers stay canonical for those formats, and Rust/Python writers must not write the same run concurrently. Explicit limits: `run.json.tasks` and plan tasks are separate non-atomic records; plan/TDD immutability is enforced on Engine writes but is not tamper-evident; evidence proves an observed outcome, not semantic test quality; and `receipt exec` runs caller-supplied argv outside an OS sandbox. See the [accepted contract](../changes/archive/2026-12-07_engine-task-state/product.md), [behavior/oracle matrix](../changes/archive/2026-12-07_engine-task-state/oracle-matrix.md) and the [post-acceptance reconciliation](../changes/archive/2026-12-07_engine-baseline-reconciliation/change.md).

## Engine approved delivery closeout I7 — accepted 2026-12-08

The Engine delivers approval-bound, loss-aware closeout for ENG-017 and ENG-018: immutable approval and cancellation records bound to a reviewed snapshot, effect-chain validation across consolidation, archive and delivery, loss-aware consolidation with declared IDs and byte-exact rollback, collision-safe dated archive with declared incoming-link updates, delivery plan/record/verify over an append-only ledger with structured remote and CI observations, and fail-closed handling of missing authority, stale snapshots and uncertain effects. The Engine performs no Git publication, network query, telemetry or model call; commit and push remain with the authorized shipping route. Accepted limits: ID and link validation is structural, not semantic; transactions are per-file atomic with journaled recovery but not multi-file atomic or power-loss durable; closeout journals are not tamper-evident; the Engine cannot authenticate a developer, a review or a remote; and only Linux is exercised. See the [accepted contract](../changes/archive/2026-12-08_engine-approved-delivery/product.md), [behavior/oracle matrix](../changes/archive/2026-12-08_engine-approved-delivery/oracle-matrix.md) and [verification evidence](../changes/archive/2026-12-08_engine-approved-delivery/proof.md).

## Engine host/setup/bundle/lessons/profile/metrics I8 — accepted 2026-12-09

The Engine delivers project-scoped automation for ENG-019–024: `host inventory|diagnose` (six local catalogs, bounded metadata, instruction hash/length, capability always `unverified`), `setup plan|apply|recover` (strict canonical plan, explicit authorization bound to the pre-apply source snapshot, create-only plus idempotent ignore/attribute lines, journaled apply with explicit rollback/complete and no automatic recovery), `bundle inventory|verify` (SHA-256 file inventory directly usable as its own strict manifest, drift and license presence, never replacing files), `lessons check|candidates` (structure/status/PDSA validation and canonical deduplication; adoption stays with the orchestrator), `profile resolve` (one mandatory Vibe/SDD assurance policy that cost/attempt limits cannot weaken), and `metrics record|summarize` (explicit append-only run-local records where unknown stays `null`). No command performs network, telemetry, model, host dispatch, Git mutation or global writes. Accepted limits: no live host/model verification, no legal license interpretation, no automatic lesson adoption or metrics collection, no multi-file power-loss durability, and only Linux was exercised. See the [accepted contract](../changes/archive/2026-12-09_engine-host-automation/product.md), [behavior/oracle matrix](../changes/archive/2026-12-09_engine-host-automation/oracle-matrix.md) and [verification evidence](../changes/archive/2026-12-09_engine-host-automation/proof.md).
