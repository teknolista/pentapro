# PentaPRO plugin distribution

PentaPRO is the collection/plugin brand and `pentapro` its machine ID. The Rust utility delivered by the `pentapro-engine` skill is **Pro5**, invoked as `pro5`; the skill ID, plugin ID and specification directory keep their existing names. The repository is `teknolista/pentapro`; existing skill IDs (including `penta-pro`) remain unchanged; source directories are now under `skills/`.

The aggregate plugin started at version 1.0.0. Bundle 1.1.0 added execution-state resources; 1.1.1 reconciled role invocation and model-choice guidance; 1.2.0 added Cursor role templates; 2.0.0 adopted native PentaPRO SDD and 2.0.1 corrected setup/closure guidance; 2.1.0 added Git defaults and the permanent motivational manifesto; 2.2.0 added per-run factory invocation history; 2.3.0 added read-only installed-profile diagnostics and safe refresh guidance; 3.0.0 replaced the mixed UI Design package with the web, Android and terminal owners (24 to 26 skills). **3.10.2 is the current bundle with 27 skills**; each skill retains its own version. Plugin versioning describes a bundle release, not a claim that every skill changed.

## Ownership and formats

`plugin.json` owns package identity, version and the explicit list of all source skill directories. `scripts/package_plugin.py --sync` generates the Codex compatibility manifest, Antigravity overlay, Copilot/compatibility marketplace catalogs, OpenCode package metadata and skill catalog. `--check` fails on drift and is a CI gate. The explicit compatibility paths avoid moving the established packages or committing duplicate `SKILL.md` trees. The root manifest intentionally uses the supported legacy path-based format, not the fixed `skills/` semantics of Agent Plugins 1.0. Do not add the portable schema URL without deliberately migrating the layout and discovery checks.

| Host | Source entrypoint | Project-local adoption |
| --- | --- | --- |
| Codex | `.codex-plugin/plugin.json`, compatibility marketplace `.claude-plugin/marketplace.json` | Export bundle, merge repo marketplace and trusted-project config, then install through the host; inspect user enable choices and cache scope. |
| GitHub Copilot CLI | Legacy root `plugin.json`, `.github/plugin/marketplace.json` | Export bundle and launch with `--plugin-dir`; user-wide `plugin install` is optional. |
| OpenCode V2 | `package.json` default export `plugin/opencode.mjs` | Project `plugins` entry; adapter adds skills through `skill.transform`, preserving existing IDs and disposing its own registration. |
| Antigravity CLI | `.antigravity-plugin/plugin.json` in source; root manifest in clean export | Export to the target project's `.agents/plugins/pentapro`; no global installation required. |

Claude Code and Cursor have no native plugin export in this repository. `.claude-plugin/marketplace.json` is a compatibility marketplace catalog used by the Codex recipe, not a functional Claude plugin; on Claude Code and Cursor use the skills CLI or a manual project skill copy plus the Setup PentaPRO role templates.

The OpenCode adapter is dependency-free JavaScript in the documented `{ id, setup }` module shape. Its only effect is registration of the installed skill catalog. It performs no model request, hook registration, credential access or filesystem write. Skills keep their real source paths for loading adjacent resources. The adapter preserves an already registered skill with the same ID; mixed installations should still be reconciled explicitly instead of relying on that priority.

Agent definitions remain template assets within setup-pentapro. Plugins do not auto-register the six agents globally or impose their model choices on every project. Running setup in the target checkout creates only missing selected-host agents, protocol and lessons files, with current checks and preservation rules. Plugin cache, source checkout and target project are separate locations. Use the actually registered namespaced skill IDs where required; do not create forwarding copies to hide a namespace.

## Export, update and removal

Use the README's [installation recipes](../../README.md#install-pentapro). The exporter requires package inputs to be present in the Git index and refuses untracked non-ignored files under skill packages before creating output (including intent-to-add index entries); it reads current working-tree bytes for indexed paths. Ignored files, local prompt logs, project lesson history and root maintainer instructions remain excluded. It refuses package symlinks, non-regular sources, existing destinations, substituted output parents and output inside the source checkout. Inputs are preflighted before a staged export is renamed into place. A `bundle-files.json` SHA-256 inventory binds the output to exact contents. It is integrity evidence, not a publisher signature or proof of safe behavior.

For a local update, export to a new versioned directory, inspect the diff/checks and switch the project's plugin path or marketplace entry deliberately. Keep customized project agents/lessons and index selections. No blanket force overwrite is provided. A bundle cannot update project-generated documents by overwriting them; rerun setup and reconcile conflicts when appropriate. Removing/deactivating a plugin affects future skill availability; it does not delete project guidance, agents or lessons. Preserve those or remove them under a separate explicit cleanup request.

User-wide installation requires no changes to skill procedures: resources resolve from the installed package, while project facts remain in the checkout. It can affect many repositories after an update, shadow project copies or expose duplicate names. Choose the smallest scope, pin/review updates as appropriate, and confirm registered paths. Do not share lesson or prompt data globally merely because skills are globally available. Hosts may cache plugin bytes in user storage even with project-only activation. The skills CLI's default project copy route is the alternative when local file placement is required.

Never install both routes for the same host without inspecting effective discovery. No npm publication, release upload, global config mutation or official marketplace submission is performed by the package/export helpers. The root npm metadata is private; OpenCode uses a Git/local package source. Publishing to a registry or store is a separate task.

## Validation status (current + historical)

**Current inventory:** 27 skills (see `plugin.json` and `README.md`). The 2026-11-21 snapshot below is **historical** and was recorded when the bundle contained 24 skills. On 2026-12-20, project-local discovery recorded 27/27 project skills in GitHub Copilot CLI 1.0.129 and the six factory roles in OpenCode v2.6.4 and Antigravity CLI 1.6.1; the prior 2026-12-11 observation remains preserved in the [host-readiness checklist](host-readiness-checklist.md#revalidation-observations-2026-12-11). Codex, Claude Code and Cursor were not installed for a native probe. These observations cover project-local installation, not native plugin-cache or registry behavior; native plugin revalidation remains pending where noted. Do not read the historical counts as current state.

| Host | Current 27-skill status | Last recorded evidence | Fallback / note |
| --- | --- | --- | --- |
| Codex | Pending native revalidation | 2026-11-21 historical: discovered bundle from local marketplace (24-skill snapshot) | Use skills CLI or export+marketplace config; inspect effective scope/cache. |
| GitHub Copilot CLI | Project-local 27/27 skills listed | 2026-12-20: `copilot skill list` (1.0.129) listed all 27 project skills; native plugin route not re-probed | Use `--plugin-dir` or skills CLI fallback; revalidate the plugin route before claiming it. |
| OpenCode V2 | Project-local roles 6/6; 27 skills installed | 2026-12-20: `opencode debug agents` (v2.6.4) listed 6/6 factory roles and `.agents/skills` contains 27 skills; native V2 plugin registry remains unproven (2026-11-21 empty-registry snapshot) | Use the project skills/roles and skills CLI fallback; do not claim the V2 plugin route without a target-version probe. |
| Antigravity CLI | Project-local 6/6 roles discovered | 2026-12-20: `agy agent` (1.6.1) listed all six factory roles; 27-skill native export revalidation pending | Re-run `agy plugin validate --strict` on a 27-skill export before claiming a current native pass. |

## Historical validation record — 2026-11-21 (24-skill snapshot)

- Cached `skills` CLI 1.9.0 discovered exactly 24 skills and installed all 24 as project-local copies for `codex`, `github-copilot`, `opencode` and `antigravity-cli` in separate disposable projects. Telemetry was disabled. This exercised the same CLI entrypoint used by npx, without downloading or installing dependencies globally. **Historical snapshot; current inventory is 27 skills.**
- Ten offline packaging controls cover all four exports, byte/resource/license retention, preservation of existing destinations, path containment, ignored synthetic secrets, required-resource inventory, auxiliary symlink refusal, stale catalog rejection and reproducibility. Two optional native tests additionally validate Antigravity and Codex discovery when their CLIs are present.
- Antigravity CLI 1.5.13 strict native validation passed for the clean export with 24 skills and zero hooks. The full multi-tool source checkout has expected warnings about the inactive root maintainer AGENTS.md and overlay precedence; export provides the clean validation target. **Historical snapshot; revalidate with 27-skill export.**
- Codex CLI 0.160.0 discovered `pentapro@teknolista` from the source marketplace and the exported bundle from an explicitly configured temporary local marketplace. It was not installed into the developer's user cache and no model was invoked. Explicit marketplace configuration was necessary for this installed client; a catalog file alone did not make it available.
- Four Node adapter tests exercise real skill loading, preservation/disposal, an unsupported API and invalid/duplicate paths. No external SDK is needed for these offline tests.
- OpenCode 2.0.31's runtime registry stayed empty for both PentaPRO and a minimal JavaScript control, using explicit project config and automatic `.opencode/plugins` discovery. An empty session and an explicit deep-object `location[directory]` API query did not change that result. The scoped private server was terminated after each attempt. Native runtime success is not claimed; use the skills CLI fallback until the target client's plugin API/discovery is validated.
- The Copilot command on this host is a launcher without an installed Copilot CLI. Copilot native install remains unexecuted; the shipped manifest follows its documented legacy format. No user-wide installation or automatic update was performed for any host.

The maintenance run passed 106 Python tests (including the two native probes) and 47 Node tests, the 24-skill collection/link validator, metadata freshness and 15 evaluation-case checks. These ran with Python 3.12.6 and Node.js 27.0.0-alpha.0.0.0 rather than the CI Node.js 24 runtime. No live model-based setup or shipping trial was run. **Historical snapshot counts.** Current CI and local checks are recorded in the current README, the host readiness checklist and the archived engine run records, not in this 24-skill snapshot.

Run the full README/CI offline suite after source/package changes. `package_plugin.py --check` guards metadata freshness; existing collection checks guard links, versions and standalone skill portability. Optional native probes are not a six-host workflow trial, a PDSA effectiveness benchmark, or a security certification.

## Primary format references

- [Codex packaging and marketplaces](https://developers.openai.com/plugins/build/plugins), [configuration keys](https://learn.chatgpt.com/docs/config-file/config-reference).
- [Copilot plugin manifest, commands and locations](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference).
- [OpenCode plugin packaging](https://opencode.ai/docs/build/plugins/), [skill transforms](https://opencode.ai/docs/build/plugins/server/#skills).
- [Antigravity build and validation](https://antigravity.google/docs/build-plugins), [installation scopes](https://antigravity.google/docs/plugins).
- [Skills installer reference](https://github.com/vercel-labs/skills/blob/main/docs/commands.md).

Documentation and client versions can diverge. Check the installed version and actual discovery at adoption; report gaps instead of substituting an unsupported manifest, skill or model.


## Execution-state resources in bundle 1.1.0

Software Factory 0.5.0 includes its package-local run helper and format reference; Setup PentaPRO 1.10.0 includes the run directory guide and host pointers. These are ordinary skill resources, distributed through each existing route without host API changes. No active execution is created at install time. Existing customized projects need reviewed reconciliation rather than automatic replacement. The [persistence validation record](factory-run-persistence.md) covers the new offline controls; the native installation observations above retain their original snapshot and limitations.

## Native SDD bundle 2.0.0

The bundle keeps 24 source skills and six specialist roles for six hosts. The host main session guides exploration and delegates the native change lifecycle. Setup PentaPRO 2.0.0, PentaPRO 4.0.0, Software Delivery 2.0.0 Software Factory 1.0.0 and UI Design 2.0.0 use fixed five-dimensional change records and the default single result-approval gate. No additional SDD executable, schema installation, global agent configuration or automatic project migration is part of packaging. Existing customized projects need reviewed reconciliation and preservation of their historical records; plugin updates do not overwrite them. See the [migration guide](../guides/native-sdd-migration.md).

## Guidance follow-up 2.0.1

The pre-existing local setup-reference heading typo was removed; the published heading was already correct, so Setup PentaPRO remains 2.0.0. Software Factory 1.0.1 clarifies current resume guidance versus historical archive checkpoint instructions. The README specification-only example writes the six active-change files and preserves the baseline until result approval. No agent model, effort, package inventory or helper runtime changes. Earlier versioned observations above retain their original scope.

## Initialization defaults 2.1.0

Setup PentaPRO 2.1.0 merges bundled Git defaults into root `.gitignore` and `.gitattributes`, preserving existing rules and avoiding duplicate additions. Full setup requires the complete permanent motivational manifesto near the beginning of root `AGENTS.md`, including existing instruction files. Editable READMEs receive an experiment note. PentaPRO 4.0.1 preserves the manifesto during template reconciliation. Narrowly scoped requests keep their scope. Updating the plugin alone does not rewrite existing projects; rerun full setup to adopt these outputs. Package inventory and factory role settings are unchanged. Offline helper checks do not measure the motivational experiment's effect on model decisions.

## Invocation history 2.2.0

Software Factory 1.1.0 adds a separate versioned invocation-event ledger and per-run summary helper alongside unchanged run.json schema 1. Setup PentaPRO 2.2.0 and all six-host role assets carry run reuse, invocation identity and orchestrator-only event guidance. Existing projects reconcile guidance while preserving histories and custom role settings; plugin installation/update alone does not rewrite projects. Git defaults and the permanent manifesto remain part of full setup. No hooks, global settings, automatic deletion or model-selection change is included. Native capture completeness and efficiency improvements require separate evidence.

## Installed-profile diagnostics 2.3.0

Setup PentaPRO 2.3.0 adds an optional package-local read-only checker and a reviewed refresh procedure. Matching workflow bodies and custom host metadata are separate outcomes; custom bodies require review and are never deleted or automatically overwritten. Current host syntax/discovery and actual model selection remain separate checks. The bundle also improves sampled scenario coverage and optional SDK smoke diagnostics. No new host, runtime permission or model policy is introduced. These source changes are not published merely by regenerating metadata.

## Receipt closeout bundle 3.1.0

Git Ship 2.2.0, Software Factory 1.3.0 and Setup PentaPRO 2.5.0 coordinate one optional administrative receipt commit after primary delivery. The parent orchestrator owns this stage and freezes its tracked records afterward, using external refs/CI/conversation for the final confirmation. The source validate job has an actual-diff receipt lane; source/mixed changes retain full checks. The packaged checker supports staged local validation and committed CI validation without installing dependencies or executing record text. Read the [bounded procedure](../../skills/software-factory/references/delivery-closeout.md). No consumer workflow, global setting or customized local role is updated automatically. Hosted adoption and publication remain separately observed effects.

## ChuteGo lesson follow-up bundle 3.1.1

Behavior Testing 1.3.1 adds conditional numeric boundary guidance across parsing, calculation, rounding and presentation, with independent expected values and valid controls. Git Ship 2.2.1 obtains the full candidate SHA from Git after commit/hooks and reconciles it with the reviewed commit before using the refspec. Authored matching, ambiguous and nonmatching cases cover these instructions; no new script, host profile or automatic consumer update is introduced. See the [unified development plan](../pentapro-unified-development-plan.md) for the remaining scope and the historical adoption link.

## Final maintenance bundle 3.1.2

Setup PentaPRO 2.5.1 rejects mandatory sections hidden in fenced/commented examples when planning an instruction update; the conservative parser remains read-only. Software Factory 1.3.1 reconciles its retrospective reference with the bounded run-receipt closeout. The README contribution path and current review/publication navigation were corrected. Numeric and Git identity guidance from 3.1.1 is retained. See the [final review](../history/reviews/maintenance-review-2026-11-26.md) for executed tests, local profile refresh and explicit runtime limits.

## Token-reduction template bundle 3.2.0

Setup PentaPRO 2.6.0 renames the instruction template to `assets/AGENTS.md` and adds `assets/CLAUDE.md` as a one-line `@AGENTS.md` import. It removes the prompt-logging rule, the permanent motivational manifesto and their README note, keeps only defensive ignore entries for historical `AGENTS.log` variants, and adds empty `## Project Overview` and `## Coding Styles` sections plus a concise `## Token Efficiency` section. PentaPRO 4.1.1 fills the two project sections during root-instruction reconciliation from the consolidated specification. Existing projects keep their current files until an authorized setup rerun or reconciliation; plugin installation alone rewrites nothing. The legacy prompt-logging hook assets and host recipes were removed from the package; existing installations that still use them must be updated separately.

## Factory reference bundle 3.3.0

Setup PentaPRO 2.7.0 replaces the two inline factory sections in its instruction template with a four-line `## Factory execution` pointer to the installed `software-factory` run-record, invocation-event, role and delivery-closeout contracts. The orchestrator-write authority stays inline. The template drops from 24.5 KB to 22.5 KB; the removed detail already lives in the owning skill references. Existing projects keep their current instructions until an authorized setup rerun or reconciliation.

## Routing and document compression bundle 3.4.0

Setup PentaPRO 2.8.0 compresses `## Skill Selection and Coordination` and `## Project Documents and Resumption` from about 9.6 KB to about 4.5 KB. The template keeps the routing table, one-owner rule, proposal-versus-baseline rule, explicit-approval rule and pillar paths; the detailed procedure remains in the owning skills. The instruction template drops from 22.5 KB to 18.9 KB. PentaPRO 4.1.2 adds the rerun/reconciliation instruction that replaces the older long factory sections with the concise pointer for existing projects. Agent Instructions 1.2.1 adds the instruction-ownership map and the cross-owner duplication check. The template also adds read discipline, verification levels, a generic Definition of Done and a preferred single verification command; token accounting uses the existing optional invocation usage plus host/evaluation metrics. Repository maintenance adds `scripts/verify.sh` and reconciles the README, host checklist and script inventory. Authored routing and placement cases remain part of setup evaluation; a bounded two-model routing trial ran separately, but packaging alone does not prove behavior.

## Scoped factory gates bundle 3.5.0

Software Factory 1.4.0 separates gate evidence by scope. `pro5 run scope` reports whole-project (`all`), implementation (`source`) and active-contract (`change`) hashes; a gate may declare the basis it actually exercised. A contract-only edit then revalidates specification evidence without invalidating unchanged code, test and review gates, while a normative contract or baseline change still requires explicit resets. Gate IDs stay stable across retries, so attempts update one gate instead of accumulating closeout-only history. Read-only roles must return all findings once, separated into blocking and non-blocking; the orchestrator batches corrections and stops after two editorial-only rounds with the notes recorded. Acceptance presents one decision instead of reopening for each editorial detail. The receipt-only lane explicitly requires a completed primary shipper; direct orchestrator delivery uses a full-checked record commit.

Setup PentaPRO 2.9.0 carries the batched-finding guidance in the specification, verifier and reviewer templates and documents optional project-local model/effort selection without shipping a provider default. The collection adds a clean-checkout guard against repository tests resolving helpers from an untracked `.agents/skills` installation, plus explicit CI assertions. The run-state change is mirrored in the Rust engine and both implementations share the same gate basis. Authored scenarios cover scoped edits, retry gates, batched notes, direct-delivery closeout and the existing negative controls; model/host trials were not rerun for this bundle, so instruction-level behavior beyond the deterministic helper tests remains unverified.

## Engine development bundle 3.6.0

The collection adds `pentapro-engine` 1.0.0, a dedicated owner for Engine source, tests, parity ledger, platform portability and release evidence. It routes lifecycle to Software Factory, assessment to Peer Review and security to Cybersecurity, and documents the declared-test-target, Windows-lint, advisory, performance and capability-artifact rules. The inventory is 27 skills. The skill is packaged in the plugin and installed locally; host/model selection remains a separate trial. See the [skill](../../skills/pentapro-engine/SKILL.md) and [parity reference](../../skills/pentapro-engine/references/parity-ledger.md).

## Post-I10 reconciliation bundle 3.6.1

`pentapro-engine` 1.0.1 updates the advisory command to record `--db-commit`, adds an authored evaluation brief and records the `main()`/CLI regression lesson. The plugin patch version follows the skill patch. The reconciliation also fixes the advisory CLI entrypoint, makes the read-only run-events summary tolerate branch drift, extends script-inventory coverage to `scripts/engine/` and synchronizes the I10/collection documents. No new skill, host profile, dependency or Engine command is introduced.

## I11 runtime-hardening bundle 3.6.2

The patch version follows the Software Factory reference change required by the I11 increment: the Windows cleanup qualification in `software-factory/references/run-records.md` now distinguishes the Rust `pentapro receipt exec` journey from the POSIX-only Python helper. No skill, host profile, dependency or Engine command is added, and per-skill versions stay unchanged. The installed project collection (`.agents/skills`, `.agents/plugin`) is refreshed from this source tree.

## I12 documentation sync bundle 3.6.3

The I12 documentation synchronization adds the missing I11/I12 PROOF sections, standardizes hyphenated factory role IDs with the underscore host-name mapping, and adds authored evaluation briefs for `agent-instructions` and `pr-quiz`. No Engine command, dependency or accepted contract changes. The installed project collection is refreshed from the same source tree.

## I12 follow-up bundle 3.6.5

The I12 follow-up stabilizes the Windows journey timing margins, adds authored briefs for the seven Android routes and `technical-research`, records the legacy lesson-schema boundary and the 2026-12-11 host discovery evidence, and includes the I12 follow-up run record. The plugin patch version advances to 3.6.5; no 3.6.4 package was recorded.

## Lessons triage bundle 3.6.6

The 2026-12-11 lessons triage classifies all 33 entries present at review, retires `LL-012` and implements four preventions: count reconciliation in `docs/agents/continuous-improvement.md`, capture CLI controls, the shipper packet's dispatch-event scope, and lesson persistence before acceptance. `software-factory` advances to 1.4.1 and the script inventory to 63 in-scope files. No Engine command, dependency or accepted contract changes.

## I13 reconciliation bundle 3.6.7

`pentapro-engine` 1.1.0 advances the Engine skill guidance to the accepted OpenSpec 2.3.0 facade: resolved-root config parsing, lifecycle validation, referenced-store working sets, read-only `lifecycle actions`, `instructions create` and the 2.3.0 parity ledger/snapshot rules. The plugin patch follows the skill minor bump. The reconciliation also fixes standalone-property duplicate detection in lifecycle configuration, adds regular-root duplicate assertions, and synchronizes the I13 baseline and collection metadata.

## OpenSpec 2.4.1 presets and stores bundle 3.6.8

`pentapro-engine` 1.2.0 updates the Engine skill for the accepted OpenSpec 2.4.1 facade: local preset collections and `preset add|update|extract`, dedicated per-project store checkout bindings and the partial `update --dry-run --json.asks` field. The plugin patch follows the skill minor bump. Repository-backed preset downloads and unsupported prompts remained recorded limits at this bundle; the installed project collection was refreshed from the source tree.

## Local replacement bundle 3.6.9

`pentapro-engine` 1.3.0 updates the Engine skill for the accepted I15 Option A replacement layer: the sibling `openspec` shim, router skill and project skill-set rules, `skillsScope: project` persistence, project-scope update asks and legacy cleanup, `doctor` relationship health, `skip_specs` rendering and explicit-null preset YAML edits. The plugin patch follows the skill minor bump. No new dependency, daemon or global-scope/network surface was included.

## I16–I19 skill reconciliation and collection review bundle 3.6.10

The I16–I19 increments extended `pentapro-engine` guidance through Option B repository presets, global skill scope, network administration/telemetry and editor launch/`config edit` without advancing the skill metadata version at each step. This reconciliation advances `pentapro-engine` 1.4.0, Software Factory 1.4.2 and Setup PentaPRO 2.9.1, and the plugin patch to 3.6.10. Setup PentaPRO adds the missing `## Agent skills` template block and project-CI wording in the run-directory guide; Software Factory makes event summary lock-free/read-only, requires a successfully completed shipper invocation for receipt closeout, and clarifies role-ID and tracked-profile guidance. The review also synchronizes the plugin bundle history, script-inventory generator metadata, root Engine navigation, README privacy/TOC/limits, and the documented historical snapshot in the run-persistence reference. No Engine runtime command, dependency, workflow, release or global host configuration changes.

## Engine CI portability and collection review follow-up bundle 3.6.11

`pentapro-engine` 1.4.1 records the cross-platform fixture and hosted-CI verification rule learned while reconciling the reviewed collection: use shells and utilities present on the declared runner images or Rust std APIs, gate platform-specific assertions, isolate `HOME`/`XDG_*`/Windows AppData in temp fixtures, and inspect hosted CI before treating compile/clippy or local Linux runs as platform evidence. The plugin patch follows the skill patch. The follow-up corrects Linux PTY shell paths, Windows path/classification and I15 test isolation fixtures, and the macOS stale-lock mtime fixture; no Engine runtime command, dependency, workflow, release or global host configuration changes.

## Pro5 utility rename bundle 3.6.12

`pentapro-engine` 1.5.0 updates the engine skill guidance for the Pro5 utility while preserving the skill ID/directory `pentapro-engine`, project/plugin `pentapro`, `pentapro/` specification path and state filenames. The Rust package and primary executable are renamed to `pro5`; the `openspec` shim, CI, release tooling, completions, feedback environment label and current documentation now use Pro5/`pro5`. The plugin bundle advances to 3.6.12 for metadata synchronization. Existing OpenSpec compatibility behavior and the consolidated 2.4.1 harness remain unchanged.

## Sprint-oriented delivery bundle 3.7.0

Software Factory 1.5.0, PentaPRO 4.2.0, Software Delivery 2.2.0 and Setup PentaPRO 2.10.0 define the developer-invoked sprint model: focused discovery before start, autonomous execution after start to delivery ready for human evaluation, linked successor sprints for post-evaluation corrections, five-pillar persistent state and setup kept as separate initial preparation. The plugin bundle advances to 3.7.0 for metadata synchronization; README catalog/descriptions, setup instruction pointer, current guides and authored evaluation cases stay aligned. No new skill, runtime dependency, helper command or host configuration is introduced. Authored scenarios are not model trials; deterministic collection, ownership, packaging and profile checks verify consistency only.

## Sprint review follow-up bundle 3.7.1

Software Factory 1.5.1, PentaPRO 4.2.1 and Software Delivery 2.2.1 add the valid follow-up refinements from the 2026-12-19 reviews: complete sprint readiness checklist (affected users/consumers, constraints/dependencies/risks, delegated decision boundaries), structured decision-record guidance with optional observable scenario formats, explicit test-first expected-failing-check and no-weakening duty, adversarial test-effectiveness/regression review lens, and one executed-sprint validation record with limitations. The plugin bundle advances to 3.7.1 for metadata synchronization. No runtime/Pro5/script, new-role or future-PDP implementation is included.

## Pro5 runtime convergence bundle 3.8.0

Pro5 advances to `1.1.0` with the native runtime families and CLI robustness from convergence Tasks 1–6: `run scope`, closeout `delivery receipt` classification/validation, `host check`, `setup git-templates`, `event` summary fixes, `init` parity, `quiz publish` and `prototype check|build`, plus hardened option parsing and family help. Software Factory 1.6.0, Setup PentaPRO 2.11.0, PentaPRO 4.3.0, PR Quiz 2.1.0, UI Design Web 1.1.0 and UI Design Android 1.0.1 switch active instructions to the Pro5 commands with honest unavailable-binary fallbacks and added authored evaluation cases; `pentapro-engine` 1.6.0 records the current version and modules. The plugin bundle advances to 3.8.0 and the separate installable runtime helpers (`run_state.py`, `run_events.py`, `command_evidence.py`, `check_delivery_receipts.py`, `check_agent_profiles.py`, `merge_git_templates.py`, `init_pentapro.py`, `publish_quiz.py`, `prototype_tools.py`) are removed after their parity tests were replaced by native Rust/CLI controls. Justified exceptions remain `plugin/opencode.mjs`, `skills/pr-quiz/assets/pr-quiz.yml` with its `workflow.cjs` test, `evals/`, collection maintenance/CI scripts under `scripts/`, and Engine release/parity tooling under `scripts/engine/`. Existing projects adopt by installing the updated skills and a Pro5 1.1.0 binary under their own authority; customized profiles, model selectors and records remain preserved. Authored scenarios and deterministic tests are not universal host/model trials.

## Setup template synchronization bundle 3.8.1

Setup PentaPRO 2.11.1 synchronizes its shipped run-directory and PDSA templates with the current project guidance: `run` commands including `status`/`reconcile`, historical-record preservation, and final-output count/version/hash verification in evidence. Regression tests assert the canonical template clauses and track the six tracked GitHub Copilot profiles against their canonical templates; the review history, host-readiness observations and runtime parity reference are reconciled with current evidence. The plugin bundle advances to 3.8.1 for metadata synchronization. No Rust runtime behavior, Engine version, dependency, new skill or host configuration changes are included.


## Factory readiness follow-up bundle 3.8.2

Setup PentaPRO 2.11.2 corrects the remaining six-host scenario label in its packaged evaluations (no instruction behavior change); Software Factory 1.6.1 documents the optional Pro5 transactional closeout route, read-only run audit in retrospectives and task-ledger authority; Behavior Testing 1.3.2 adds optional receipt-backed Pro5 TDD evidence; `pentapro-engine` 1.6.1 aligns its Definition of done with `--locked` and clarifies native push/PR versus release-workflow Windows-target checks. Pro5 root help now lists the task/TDD/change/closeout/delivery/audit families, host metadata recognizes Antigravity `subagent`, and stdout write failures exit 1 as `io_error` rather than panicking; asset capture validates the pinned commit before mutating output and stages output atomically. README adds the 1.0.0-vs-1.1.0 installer warning before the command, quick-start prerequisites/Pro5 source build/session note, complete family tables, OpenCode/Antigravity skill locations and the Claude Code/Cursor skills-only route; current docs and inventory/manifest gain the domain index entry, stale-token fixes, test-path validation and `verify.sh` parity test. The plugin bundle advances to 3.8.2 for metadata synchronization. No dependency, release, skill addition, `PDP-*` implementation or host-global configuration change is included.

## Deterministic factory route follow-up bundle 3.8.3

PentaPRO 4.3.1 and Software Factory 1.7.0 make installed Pro5 the standard deterministic route for applicable factory operations, with explicit unavailable/incompatible fallback recording and the optional Engine approval ledger kept separate for native six-file projects; PentaPRO initializer guidance and authored scenarios follow the same rule. Pro5 root help lists the five native specification commands; `audit report --run` enforces run-ID, path-containment, symlink, regular-file and stored/requested identity checks; the i15 shim test creates Unix executables outside the multithreaded test process to remove the Linux ETXTBSY race; script inventory recognizes `.tsx`/`.bash`; installer tests simulate Linux x86_64/glibc deterministically; plugin export refuses untracked non-ignored skill files and packages Git index membership; and README qualifies local/noninteractive claims with native `receipt exec`/`quiz publish` exceptions and compatibility interactive/editor/network surfaces plus `cargo fetch --locked` offline preparation and the tracked/staged export rule. The plugin bundle advances to 3.8.3 for metadata synchronization. No dependency, release, tag, OpenSpec facade/ledger, new skill or host-global configuration change is included.

## Factory review follow-up bundle 3.9.0

Software Factory 1.8.0, PentaPRO 4.3.2 and Setup PentaPRO 2.12.0 close confirmed review findings without adding skills or runtime dependencies: Pro5 `run save` preserves an identical pre-archive `change`-basis gate across archival while rejecting newly added/changed passed `change` gates when the active change scope is empty, and `delivery receipt` preserves specific revision-history causes; Software Factory/PentaPRO wire `pro5 new|list|show|validate`, name `factory-retrospective`, require delta re-review after substantive corrections, keep `metrics record` orchestrator-only for a read-only retrospective, document post-closeout `run check` drift and active-change stamping; Setup PentaPRO guidance names applicable read-only `host inventory|diagnose` and `bundle inventory|verify` checks; all 36 role templates carry the Pro5 standard-route/fallback rule; active guides align with the standard route; archive/review indexes gain historical snapshot notices and the missing 2026-11-21 report entry; `verify.sh`/CI add untracked-file whitespace and supported host-profile checks; README, AGENTS, runtime references, generated metadata and plugin history are synchronized. The plugin bundle advances to 3.9.0 for metadata synchronization. No tag, release, dependency, new skill or host-global configuration change is included.

## Factory record-sync and Pro5 1.1.0 release bundle 3.10.0

Software Factory 1.9.0 and Setup PentaPRO 2.13.0 add the read-only `pro5 run check-records` gate that cross-checks a run record's tasks/state against its linked active change's `process.md` task checkboxes before archival (an archived linked change is a frozen snapshot; the gate never writes and capability is probed by command availability, not `--version`), and publish Pro5 `1.1.0` as the `v1.1.0` Linux x86_64 release. The installer prefers a complete stable release, so `latest` resolves to `1.1.0`; the earlier `v1.0.0-test.1` pre-release remains immutable. README installer section/quick start, the parity reference, this distribution history, the install-script comment/example and the release-distribution tests are synchronized to the published release. The plugin bundle advances to 3.10.0 for metadata synchronization. No dependency, new skill, OpenSpec facade/ledger, model-selection or host-global configuration change is included; tag/release is a separate authorized distribution step performed at delivery.

## Delivery closeout classifier bundle 3.10.1

Software Factory 1.9.1 clarifies the receipt-only lane eligibility rule: the classifier requires a structurally valid target `run.json` and a valid complete target event history with a finished primary `factory-shipper` invocation, reads both from the index or compared commit (never the working tree), and treats absent `events.jsonl` as valid empty history for a zero-invocation run. A records-only change whose valid record and history lack a finished shipper invocation (direct orchestrator delivery, including a terminated `failed` shipper attempt or an events-only diff) classifies `full`/`receipts_only=false` so the ordinary records commit runs the full checks; malformed, unreadable or unfinished records stay in the receipt lane and fail `--validate` with their specific cause. Pro5 gains staged/committed regression tests for direct delivery, events-only diffs, target-state reads, absent events and malformed/unfinished receipt-lane failures; README, parity reference and version metadata are synchronized. The plugin bundle advances to 3.10.1 for metadata synchronization. No dependency, new skill, OpenSpec facade/ledger, tag/release or host-global configuration change is included.

## Metrics pilot and shared-resource delegation bundle 3.10.2

Software Factory 1.9.2 adds a lightweight metrics pilot using the existing Pro5 `metrics record|summarize` ledger and schema: bounded observed values at representative change completion, orchestrator sole writer, read-only retrospective, exact schema mappings (observed/reported/unknown, complete/partial/none, units, identifiers, timestamps) with a schema-valid example and tests; unavailable values remain unknown/null and no new schema, dashboard, mandatory gate or single-run efficiency claim is added. Delegation guidance now names shared/generated files, fixtures, ports, caches and exclusive resources with one writer at a time and an explicit serial-write/read-only-parallel/isolated-parallel integration rule, referencing software-delivery execution-controls by name without adding packet fields or agents. Authored evaluation scenarios, instruction-ownership/schema tests, README/plugin-distribution, lessons LL-081/LL-082, baseline pillars (including the current bundle statement) and plugin metadata are synchronized; pilot baseline and metrics evidence live in the run record. The plugin bundle advances to 3.10.2 for metadata synchronization. No dependency, new skill, Pro5 runtime change, CI/queue change, tag/release or host-global configuration change is included.
