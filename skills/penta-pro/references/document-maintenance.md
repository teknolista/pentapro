# Maintaining the repository-root PentaPRO specification

The five pillars are PRODUCT, PROJECT, PRODUCTION, PROOF, and PROCESS. Establish the actual project root; when an installed Pro5 binary provides the initializer, use `pro5 --root <repository-root> init` as the standard route, otherwise prepare the same structure with ordinary file tools, record the unavailable/incompatible reason and report unavailable automatic checks. Inspect paths and refuse unsafe symlinks/overwrites, preserving existing records. Prepare changes/archive without inventing an accepted baseline. The initializer supplies topic files and assets/, preserves existing files, and marks missing project facts as Pending. Author proposed change content inside the active change; populate baseline topics only during approved consolidation. Split large baseline topics into linked feature or subsystem records inside their pillar. Use stable IDs and relative links.

| Pillar | Canonical ownership |
| --- | --- |
| product/ | Purpose and scope, domain language and relationships, feature behavior, journeys, screens, accessibility, localization, business permissions, quality and ethical outcomes. |
| project/ | Architecture, contracts, data and integrations, trust boundaries, security and privacy design, dependencies, decisions, delivery constraints and tradeoffs. |
| production/ | Environments, configuration, secrets, distribution, observability, support, capacity and costs, compatibility, migrations, incident response, recovery and retirement. |
| proof/ | Requirement-to-check traceability, test and validation plans, actual revision-bound results, security, privacy, accessibility, performance and recovery evidence, and outcome evaluation. |
| process/ | Specification index, coverage and status, change history, tasks, owners, agent authority, decisions needing human input, reviews, gates and next action. |
| assets/ | Supporting images, icons, styles, diagrams, media and other resources; record source, rights, version and consuming records. |

## Change ownership

The root pillar files own the current consolidated baseline. `pentapro/changes/<name>/` owns proposed or in-progress intent and its verification until explicit result approval. Use [the change specification contract](change-specification.md) and its six packaged templates. Identify the baseline revision and affected stable IDs before changing a contract; link unmodified baseline facts and preserve unrelated content. A pre-implementation specification review is a distinct gate and does not make the proposed change the baseline.

After explicit result approval, reconcile all affected pillars before the orchestrator archives. Compare every changed requirement and scenario to the recorded baseline and intended change; retain unchanged content, record additions/modifications/removals/renames, decisions, migration and check evidence tied to their tested snapshot. Verify links and ownership from both the resulting baseline and the eventual archive location. Record partial consolidation and resume by inspecting actual files. Do not overwrite concurrent edits. A cancelled change remains visibly cancelled, never promotes abandoned intent, and records partial source effects and any separately authorized recovery.

A screen contract can live in product/experience.md or linked screen files within product/. Existing docs/ui-design.md may remain its owner during migration. Product behavior belongs in PRODUCT, design in PROJECT, operating effects in PRODUCTION, verification in PROOF, and authority/tasks in PROCESS. Cross-cutting concerns have one owner per fact.

## Existing projects and migration

Inventory prior five-pillar files, screen specifications, incoming links and accepted change records. Initialize pentapro/. Move each meaningful record to its owning topic file, preserving IDs, status, provenance, decisions and historical evidence. Rewrite relative links and references from callers. Compare old and new material before declaring migration complete. Keep old paths as short redirects when other links may still use them. Until reconciled, mark which original records remain authoritative in process/index.md. An initialized scaffold alone does not make a complete specification. Existing single-file layouts follow the same inventory and reconciliation.

For a first increment, document observable behavior, negative cases, quality criteria, technical constraints, operating needs, feasible checks and authority. Later scope can remain Pending. Exact recreation requires enough concrete assets, environment and dependency versions, algorithms and data contracts to distinguish plausible implementations, followed by verification of the rebuilt product. Do not promise byte-identical artifacts or identical behavior across unverified environments.

### Example with an accepted change

For `tenant-receipts`, the active change's PRODUCT record identifies the baseline replay behavior, the changed tenant-scoping requirement and its success, denial and conflicting-replay scenarios. PROJECT records design and alternatives, PRODUCTION captures migration, PROOF maps each criterion to executed checks and tested revisions, and PROCESS owns implementation tasks. Before result approval these remain proposed change records. On approval, reconcile each affected pillar while preserving unaffected scenarios, then verify the resulting links and let the factory archive the complete history. Planned tests are not executed evidence.

## Reconcile the root instructions

When setup ran, the repository root instruction file (`AGENTS.md`) may contain the packaged template with a `Setup status: temporary` marker and `[FILL IN]` fields. A Claude Code project may also carry a `CLAUDE.md` that only imports `AGENTS.md`; keep the import and edit the source `AGENTS.md`. Reconcile it after the first consolidated specification is saved, because the specification now supplies the facts those fields need.

1. Read the whole instruction file, any `docs/agents/setup-notes.md`, and the saved specification. Merge deferred facts into their owning pillars with status and provenance preserved; mark reconciled notes with canonical links so they are not reimported. Preserve unresolved items and surface conflicts with accepted decisions. Reconcile only after the facts are confirmed; do not infer stack, commands, or authority from a template placeholder.
2. Fill the remaining fields from confirmed pillar records and observed repository files, carrying the same source locator used in the pillars. Replace the `[FILL IN]` text instead of leaving both versions. Fill the single verification command only when the project documents one; keep the generic `## Definition of Done` unless the project has an accepted equivalent with concrete criteria.
3. Remove template sections, rows, and skill-table entries that do not match the project. Keep the `## Agent skills` configuration block and the project's own sections. Fill `## Project Overview` with the confirmed purpose, intended users and current lifecycle status, and `## Coding Styles` with the language, framework, formatting, naming, architecture and design-pattern rules the project actually follows. Derive both from the consolidated specification and observed repository configuration; do not invent conventions. For a project initialized before Setup PentaPRO 2.8.0, replace the older long factory sections with the concise `## Factory execution` pointer when the installed `software-factory` contracts cover them; preserve project-specific additions. The main session/orchestrator writes these sections; a read-only review role may propose text but does not edit project instructions.
4. Preserve user-authored instructions, project-specific commands, and accepted decisions. Do not reformat, reorder, or rewrite unrelated sections.
5. Remove the `Setup status: temporary` marker only when every material field is resolved or deliberately marked `Not applicable` with a reason. Record the reconciliation in `process/index.md` when that file tracks setup completion.

A section that remains useful but unfilled stays visible as `[FILL IN]`; report the gap instead of deleting the concern to make the file look complete.

## Coordinated updates and resumption

1. Read `process/index.md` for current scope, next action, shared status, and any unfinished update. Then inspect the affected pillars and their referenced records. For an existing single-file specification, read its equivalent resume section.
2. Identify the changed canonical records and downstream consequences. A requirement change may affect contracts, verification, tasks, and operating procedures. Update only files whose content or references need to change.
3. Before a material multi-file update, record `In progress` in PROCESS with affected IDs/files and remaining reconciliation. Save changes to the owning records, preserve unrelated edits, and reconcile their references. If concurrent edits are detected, inspect and combine them before writing.
4. Check target files and anchors, cross-file IDs, affected acceptance/check links, evidence applicability, and conflicting statuses. Preserve historical evidence and acceptance scope. Mark changed or unreviewed scope accurately.
5. After successful reconciliation, record the shared revision, change summary, and `Consistent` in PROCESS. Reassess readiness for the affected increment and save the next action. Consistency describes the documents and can coexist with pending questions or unverified software.

File writes may complete only partly. If interrupted, leave a durable record of which files were updated and what remains, and disclose partial saving. Resume by inspecting actual contents before completing the pending update. A partially reconciled set cannot be reported as fully updated or newly accepted. Preserve prior acceptance as history tied to its actual scope and revision.

## Baseline and proposed changes

For a material change to existing software, compare the request with accepted requirements, observed behavior, and related work already in progress. Record the baseline revision or state in the active change PROCESS and link any conflict or overlap that could affect delivery. In PROJECT, summarize the intended additions, modifications, and retirements by canonical PRODUCT ID, with the reason, affected consumers or stored data, and compatibility commitments. Link changes to contracts, planned checks, tasks, and operating procedures in their owning pillars.

Keep each pending proposal in its active change files, not among maintained baseline requirements. After explicit result approval, apply settled changes to the owning records, retaining stable IDs where identity remains the same and recording supersessions or retirements. Preserve previous acceptance and evidence with their original scope. If a compatibility commitment is still undecided, record who can resolve it and which work depends on it.
