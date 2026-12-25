# Skill ownership and integration

Choose the primary owner from the requested outcome and mode, not from an Android keyword alone. Load relevant platform references inside that owner. Use an implementation/test helper only for its narrower task; do not run two interviews, create competing canonical documents or report two verdicts for the same assessment. A request may contain several different tasks, each with its own owner and existing authorization.

Ordinary backend, CLI or other implementation can proceed under the project's instructions without invoking a skill from this collection. The owners compose according to the requested work and the project’s established workflow. A security defect found during peer review can be reported there; it does not automatically start a second audit. An implementation helper must apply relevant security controls without requiring a full security assessment for every edit.

## Choose the depth of the workflow

Select the owner by outcome. Select the specification depth, agent authority and verification separately. The [change contract guide](../../skills/software-delivery/references/change-contracts.md) defines when to proceed directly, explore in isolation, or establish a material change contract before implementation.

| Request | Route |
| --- | --- |
| Correct copy on one screen without changing meaning or behavior | Apply the local edit and check the affected rendering or content. Use UI Design if the change calls for an interaction or design decision. |
| Try two interaction patterns with synthetic data | UI Design for a visual concept. Technical Research for a bounded feasibility experiment. Capture what the experiment establishes before deciding whether to maintain its output. |
| Add image sharing across an app, API and storage | Use PentaPRO when drafting the requirements. Use Software Delivery to coordinate authorized implementation after the contract establishes permissions, failure behavior and checks. Use specialist guidance at the actual boundaries. |
| Deliver an outcome through an autonomous PentaPRO sprint, including a planned multi-change sequence | Use Software Factory for developer-invoked discovery, specification review, autonomous implementation/verification/review and delivery ready for human evaluation, sequencing announced multi-change plans one active change at a time with default per-change acceptance; use PentaPRO for specification-only work and Software Delivery for direct dependent implementation. |
| Implement a reviewed native PentaPRO SDD change | Confirm which project record governs the behavior. Use the domain owner for a localized implementation or Software Delivery for dependent increments. Trace verification to the accepted scenarios and existing evidence record. |
| Remove one authorization condition | Trace allowed and denied behavior and establish the intended policy before changing it. Use Cybersecurity when threat assessment or hardening is the requested outcome. A short diff can need strong evidence. |

Use an existing issue, specification, schema or contract to record decisions at its owning location. In a combined request, draft and review the scope the user or policy requires before coding. If implementation reveals a material conflict, pause only dependent work and resolve it with the appropriate owner. Keep the actual code, canonical artifacts, tests and evidence aligned through the handoff.

For a first project pilot, follow the [pilot setup](../../README.md#start-a-pilot). Software Delivery has worked examples for [project-native SDD](../../skills/software-delivery/references/change-contracts.md#worked-example-with-project-native-sdd), and [prototype adoption](../../skills/software-delivery/references/change-contracts.md#worked-example-of-adopting-a-prototype).

## Generic owners

| Requested result | Primary owner | Boundary |
| --- | --- | --- |
| A fresh repository to configure for the collection, once per project | [Setup PentaPRO](../../skills/setup-pentapro/SKILL.md) | Configures project instruction files, README and license choices, tracker, domain, native changes and factory roles, and PentaPRO handoff |
| Requirements, architecture proposal, verification plan or review of specification artifacts | [PentaPRO](../../skills/penta-pro/SKILL.md) | Five pillars, including their coherence and implementation readiness |
| Browser screen/flow/accessibility design or authorized implementation | [UI Design Web](../../skills/ui-design-web/SKILL.md) | Browser interaction and rendered task evidence |
| Native Android screen/flow design or authorized implementation | [UI Design Android](../../skills/ui-design-android/SKILL.md) | Native interaction/lifecycle; test authoring remains separate |
| CLI/TUI output, interaction or usability | [UI Design Terminal](../../skills/ui-design-terminal/SKILL.md) | Real viewport, keyboard, structured output and task evidence |
| Read-only source/PR/test-effectiveness assessment or re-review | [Peer Review](../../skills/peer-review/SKILL.md) | Evidence-backed findings; test-authoring is a different implementation task |
| Threat modeling, security audit, authorized hardening or security gate | [Cybersecurity](../../skills/cybersec/SKILL.md) | One threat/control/evidence record, native Android controls loaded conditionally |
| Ambiguous defect, intermittent failure, or performance regression | [Diagnose Defect](../../skills/diagnose-defect/SKILL.md) | Reproduction, cause evidence, and verification of an authorized fix |
| Tests as the primary deliverable or requested test-first implementation outside native Android | [Behavior Testing](../../skills/behavior-testing/SKILL.md) | Executed behavioral checks in the existing runner |
| Concrete HTTP API server changes | [HTTP API](../../skills/http-api/SKILL.md) | Handler and integration implementation against the caller contract |
| Concrete MCP server changes | [MCP Server](../../skills/mcp-server/SKILL.md) | Protocol capabilities, transport, and actual downstream behavior |
| Hosted backend deployment plan, infrastructure/pipeline configuration, authorized rollout, live verification or operational recovery | [Production Operations](../../skills/production-operations/SKILL.md) | Target identity, deployed revision and operational effects |
| Coordinate dependent implementation tasks or increments and verify the integrated result | [Software Delivery](../../skills/software-delivery/SKILL.md) | Execution plan and integration; specification belongs to PentaPRO and lifecycle to Software Factory |
| Deliver an outcome through a developer-invoked PentaPRO sprint or planned multi-change sequence with specification review, implementation, verification, review, archival and authorized publication | [Software Factory](../../skills/software-factory/SKILL.md) | Factory lifecycle, announced multi-change sequencing and role orchestration; specialist skills own their concrete work |
| Resolve a bounded technical uncertainty with primary-source research or a feasibility experiment | [Technical Research](../../skills/technical-research/SKILL.md) | Traceable findings and limits; not product specification or implementation |
| Review, commit, publish or prepare the PR for an authorized Git snapshot | [Git Ship](../../skills/git-ship/SKILL.md) | Authorized delivery only; merge/deploy/release keep separate authority |
| Create or maintain portable skills, agent workflows and project instructions | [Agent Instructions](../../skills/agent-instructions/SKILL.md) | Instruction structure, ownership and evaluation; product documentation has other owners |
| Create or regenerate an explicitly requested PR decision-comprehension quiz | [PR Quiz](../../skills/pr-quiz/SKILL.md) | Educational quiz artifact only; not review approval, security evidence or automatic PR action |
| Implement native Android/Kotlin JVM module boundaries, Gradle conventions and build configuration | [Android module structure](../../skills/android-module-structure/SKILL.md) | Concrete build/module changes; architecture discovery belongs to PentaPRO |
| Implement native Android repositories, networking, database, DataStore and synchronization | [Android data layer](../../skills/android-data-layer/SKILL.md) | Concrete data-layer code; product requirements stay with PentaPRO |
| Implement typed domain, HTTP and storage error handling in native Android | [Android error handling](../../skills/android-error-handling/SKILL.md) | Typed errors and mapping; user-facing error interaction design stays with UI Design |
| Implement Koin bindings, ViewModel ownership and app/worker dependency wiring | [Android DI Koin](../../skills/android-di-koin/SKILL.md) | Dependency graph and lifetimes; independent assessment stays with Peer Review |
| Implement or debug durable WorkManager jobs, constraints, retries and idempotency | [Android background](../../skills/android-background/SKILL.md) | Background-work implementation; product/operating requirements and security audits have other owners |
| Author, run or debug isolated native Android logic tests | [Android unit testing](../../skills/android-unit-testing/SKILL.md) | Test implementation; effectiveness review stays with Peer Review |
| Author, run or debug non-UI native Android boundary tests | [Android integration testing](../../skills/android-integration-testing/SKILL.md) | Room/Ktor/DataStore/DI/WorkManager boundary tests; assessment stays with Peer Review |
| Author, run or debug native device/emulator Compose interaction tests | [Android UI testing](../../skills/android-ui-testing/SKILL.md) | Automated test implementation; visual/interaction critique stays with UI Design |
| Pro5 (PentaPRO Engine skill) source, tests, parity ledger, platform portability, CI or release evidence | [PentaPRO Engine](../../skills/pentapro-engine/SKILL.md) | Engine invariants only; lifecycle stays with Software Factory, assessment with Peer Review and security with Cybersecurity |

The earlier closure round added four portable owners and brought the collection to **21**. Production Operations brought it to **22**, Setup PentaPRO to **23**, and Software Factory to the then-current **24** (historical count). See [upstream dispositions](../history/reviews/COLLECTION-REVIEW.md).

- [Setup PentaPRO](../../skills/setup-pentapro/SKILL.md) — Configure project instruction files, README and license choices, tracker and domain guidance, native changes and factory roles, and a PentaPRO handoff.

- [Software Delivery](../../skills/software-delivery/SKILL.md) — Coordinate dependent implementation tasks or increments and verify their integrated result.
- [Software Factory](../../skills/software-factory/SKILL.md) — Coordinate a developer-invoked PentaPRO sprint or planned multi-change sequence from discovery through specification, implementation, verification/review and authorized publication, archival and retrospective.

- [Technical Research](../../skills/technical-research/SKILL.md) — Resolve technical uncertainty with traceable evidence.
- [PentaPRO Engine](../../skills/pentapro-engine/SKILL.md) — Implement, test, measure and release Pro5, the PentaPRO Engine Rust CLI, with its parity, platform and evidence rules.

- [Git Ship](../../skills/git-ship/SKILL.md) — Review, commit, publish or prepare the PR for the authorized Git snapshot.

- [Agent Instructions](../../skills/agent-instructions/SKILL.md) — Maintain portable software-development agent guidance.

## Every Android source skill and its destination

Source inventory: the 14 entrypoints in the user-supplied local `android-skills` directory on 2026-11-06. The project attributes the Android and PR-quiz source skills to Philipp Lackner and [PL Coding's Claude Code Skills page](https://www.pl-coding.com/claude-skills); see [third-party notices](../../THIRD-PARTY-NOTICES.md#pl-coding-android-and-pr-quiz-skills) for attribution and license limits. The earlier `design` consolidation remains recorded in UI Design; it is absent from this source inventory. Integration copies and adapts the source; it does not delete or install anything in that directory or a user's agent profile.

| Source | Destination | Decision / requested result |
| --- | --- | --- |
| `android-compose-architecture` | [UI Design / Compose architecture](../../skills/ui-design-android/references/android/compose-architecture.md) | Consolidated: screen structure, state, performance and input implementation already fall within UI Design |
| `android-compose-components` | [UI Design / components](../../skills/ui-design-android/references/android/compose-components.md) | Consolidated: component design/implementation, resources and semantics |
| `android-presentation-mvi` | [UI Design / presentation](../../skills/ui-design-android/references/android/presentation-mvi.md) | Consolidated: native screen integration; MVI remains a conditional project choice |
| `android-navigation` | [UI Design / navigation](../../skills/ui-design-android/references/android/navigation.md) | Consolidated: flows and native screen/navigation implementation |
| `android-security` | [Cybersecurity / Android controls](../../skills/cybersec/references/android-controls.md) | Consolidated: security assessment/hardening already has a generic owner |
| `android-module-structure` | [Native module implementation](../../skills/android-module-structure/SKILL.md) | Retained: concrete Gradle/module changes, not PentaPRO architecture discovery/specification |
| `android-data-layer` | [Native data implementation](../../skills/android-data-layer/SKILL.md) | Retained: repository, network, database and synchronization code |
| `android-error-handling` | [Native typed errors](../../skills/android-error-handling/SKILL.md) | Retained: typed-result/transport/storage implementation; UX feedback design stays in UI Design |
| `android-di-koin` | [Native Koin wiring](../../skills/android-di-koin/SKILL.md) | Retained: dependency graph/lifetime implementation, not screen design or independent assessment |
| `android-background` | [Native background work](../../skills/android-background/SKILL.md) | Retained: durable job implementation/debugging, not product planning or security audit |
| `android-unit-testing` | [Unit-test authoring](../../skills/android-unit-testing/SKILL.md) | Retained: write/run/debug isolated tests; effectiveness review stays in Peer Review |
| `android-integration-testing` | [Integration-test authoring](../../skills/android-integration-testing/SKILL.md) | Retained: write/run/debug non-UI boundary tests |
| `android-ui-testing` | [Native UI-test authoring](../../skills/android-ui-testing/SKILL.md) | Retained: automate device/emulator tests; visual/interaction critique stays in UI Design |
| `pr-quiz` | [PR decision quiz](../../skills/pr-quiz/SKILL.md) | Retained, generic: explicitly requested comprehension exercise, not review approval/security evidence |

The Android integration stage brought the collection to **13 discoverable skills**. With the four engineering packages above, that research stage reached **17**. The five consolidated Android names are not separate SKILL.md entrypoints or forwarding aliases, preventing duplicate discovery. Their material remains in conditional references, with local links redirected to the canonical owner.

## Boundaries in common requests

- “Review the requirements, design and handoff in these five pillar files” → PentaPRO. “Review the implementation against those requirements” → Peer Review.
- “Specify an API migration and its recovery plan” → PentaPRO with the service/API profiles. “Review whether old clients survive the migration” → Peer Review with the backend reference. “Assess cross-tenant access in the API” → Cybersecurity with web/API controls.
- “Design and implement the approved browser form” → UI Design with the web reference. The backend behavior stays with the project's existing contract and implementation workflow.
- “Review this Android PR and its tests” → Peer Review with Android/test references. Do not activate a test-writing workflow or modify source from that review request.
- “Implement retry on this Compose screen” → UI Design with its Android presentation/component procedures; use data/background helpers only for actual subordinate code changes.
- “Write a Room migration test” → Android integration testing. “Are these migration tests meaningful?” → Peer Review.
- “Audit login/deep links/WebView” → Cybersecurity with Android controls, not an additional Android security audit.
- “Plan an Android architecture” → PentaPRO. “Add this approved Gradle module” → Android module structure.
- “Find why this Android sync sometimes drops writes” → Diagnose Defect while the cause is unclear. Use the native data helper for the concrete fix when applicable.
- “Add a browser regression for retry after a failed save” → Behavior Testing. A native Compose interaction test uses the native Android UI test owner.
- “Implement this HTTP write endpoint and its regression checks” → HTTP API. “Expose the action as an MCP tool” → MCP Server. An implementation that touches both uses the actual transport and owning service contract at each boundary. Coordinate through Software Delivery when dependent tasks or increments need a shared execution plan.
- “Configure a staging pipeline and deploy the accepted API revision” → Production Operations for infrastructure, release and runtime evidence. PentaPRO owns the intended operating contract when specification is requested. Git Ship owns any separately requested Git publication.
- “Restore service after a failed rollout” → Production Operations for mitigation and recovery. Diagnose Defect owns causal investigation and Cybersecurity handles security assessment where applicable.
- “Create a PR” alone → no quiz. “Add a comprehension quiz to this PR” → PR Quiz. Drafting, publishing, workflow installation and branch-rule changes retain their distinct authorization scopes.
- “Set up this fresh repository for the skills” → Setup PentaPRO. It configures project instruction files, README and license choices, and appropriate tracker/domain setup, and invokes or hands off to `$penta-pro` when specification work is authorized.

The links in this collection-level map help developers find packages. Each installed skill keeps its relative resource links inside its own directory and refers to optional companions by name. An individual installation uses its packaged instructions and the project's commands and contracts. Install a companion when its distinct workflow is useful.

## Carry context between tasks

For a material handoff, carry the requested outcome/mode and existing authority, target repository and snapshot/variant, canonical requirement/contract IDs, decisions versus proposals, changed files, actual checks and remaining gaps. Reopen the affected source if it changed. Keep this in the existing task record or conversation; no new handoff document is required.

For example, “implement retry, then review the change” has an implementation step followed by read-only review of the resulting snapshot. Reuse the screen/data contract; do not restart a product interview. A review finding does not itself authorize unrelated fixes. If the same issue appears in a security and code review, reference the shared root cause and reconcile evidence instead of counting it as two defects or averaging verdicts. Distinct requested assessments may retain their own scoped conclusions.

When contracts disagree, identify the actual conflicting records and status/authority. A mock, test, later file timestamp or confident model statement cannot silently overrule an accepted requirement. Settle routine delegated implementation choices directly; leave only work depending on an unresolved consequential decision pending. Preserve earlier evidence with its tested revision rather than relabeling it as evidence for the new one.

Project-selected specification and tracking tools retain their canonical records. The five PentaPRO pillars may index external requirement/task artifacts instead of duplicating them; the UI contract links the governing behavior rather than defining a competing business policy. A proposed change, an implemented branch and the deployed baseline are distinct states even when they share a capability ID.

## Validation scope

The [skill evaluation procedure](SKILL-EVALUATION.md) defines candidate screening, paired runs, evidence and adoption decisions. The [assessment](../history/reviews/SKILL-ASSESSMENT.md#validation-record) records the initial new-skill trial.

For a model or host comparison, pin the skill revision, fixture and starting state. Use the same task, available tools, permissions and budget for the baseline and skill-assisted runs. Supply both matching and non-matching requests, including a case with a missing reference or a misleading tool result. Keep expected outcomes separate from reviewer inputs. Score the selected owner, observable output, preserved files, actual effects and accuracy of evidence claims. Record runs and failures by model/host, and keep structural checks separate from these results.

Inspect descriptions and entrypoint boundaries against the cases above whenever adding a skill. Structural checks can establish unique names, linked resources and absence of retired entrypoints, but cannot guarantee identical automatic routing across models/hosts. Run representative tasks on the actual intended host/model before claiming reliable activation or comparative quality. The Pro5 quiz publisher and PR quiz workflow have offline behavioral tests; its template is not installed as an active repository workflow by this integration.

Executed integration checks on 2026-11-06: all 13 discoverable packages passed skill-creator validation; local Markdown links/anchors, retired-name absence and README versions were checked. The existing UI prototype helper retained its 20 passing regression tests. The PR publisher passed 8 local regressions, and its actual embedded workflow script passed 9 offline GitHub-API-double scenarios (valid/wrong/duplicate answers, author/outsider rejection, stale/current commit passes and malformed/missing metadata). These are not live GitHub permission, merge-rule or fork-workflow tests. No cross-model activation benchmark or consuming Android app build was executed for this integration.

### Final collection review — 2026-11-06

Reviewed the 13 entrypoints, their ownership contracts, relevant runtime references/examples, output templates, metadata and executable helpers. All entrypoints now preserve canonical contracts and scoped handoff evidence; examples cannot mandate a stack migration. Existing generic platform coverage is retained, while native helpers introduce no KMP targets or workflow. Ordinary implementation and narrow assessments do not trigger a mandatory pipeline.

Concrete corrections: Koin runtime WorkerParameters versus container dependencies; stopped versus cancelled work and future periodic runs; account-partitioned commits versus a stale pre-write session check; pure StateFlow update transformations; built-in Kotlin migration/default targets; version-supported Compose test input configuration; and negative fixtures that actually reach authorization/TLS enforcement. Their primary sources are linked at the relevant procedure.

The PR workflow had a reproduced reflection bug: an editable explanation could insert a pass marker into the bot's failure report, and the earlier substring cache would accept it later. A regression failed before correction. Explanations now render as literal text and only a structured result prefix can supply a cached pass. Ambiguous quiz blocks/keys are rejected, author exclusion is explicit, questions cannot introduce active Markdown/mentions, and the optional action uses an official full-commit pin and narrower token permissions. This does not turn an editable educational quiz into a trusted approval gate.

Executed checks for the resulting collection:

- All **13** packages passed `skill-creator/scripts/quick_validate.py` at that historical snapshot (an upstream validation helper not shipped by this collection; retained as dated evidence); names, README versions, UI metadata, consolidated-entrypoint absence and inactive workflow placement were checked.
- **77 Markdown files / 498 local links and anchors** passed the local resource check. The 21 files in the original local import source retained their recorded hashes.
- `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s skills/ui-design-web/scripts/tests -v`: **20 passed**.
- `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s skills/pr-quiz/scripts/tests -v`: **9 passed**.
- `node skills/pr-quiz/scripts/tests/workflow.cjs`: **19 passed**, executing the actual embedded handler with offline API doubles on local Node 26.10.0. Includes checkbox-event freshness, structured/stale pass caches, author/reviewer eligibility and explanation reflection; no GitHub calls.
- Re-extracted the current typed-result, repository and Notes fake snippets and compiled them with the installed Kotlin compiler and real coroutine library: **7 behavioral groups plus 4 concurrency/fake conditions passed**. This verifies host orchestration, not AndroidX/Ktor imports, database transactions or TLS behavior.
- `git diff --check` and a separate whitespace/final-newline check of untracked text files passed; dedicated README sections and the versioned PentaPRO output template match the current entrypoints.

This was a maintainer review with local regression checks, not a new independent cross-model evaluation. No consuming application, device/assistive-technology session, deployed backend or live GitHub workflow/merge-rule test was run. The pinned action's actual hosted runtime/permissions still need validation when adopted. Existing browser/model trials retain their original scope and are not relabeled as fresh evidence for this review. No claim of exhaustive correctness, certification or identical routing on smaller models follows from these results.

### Closing audit after SDD and layered-review integration — 2026-11-06

Reviewed all 13 current entrypoints and their supporting resources by area, preserving the earlier attribution, Peer Review 1.9.0 and tutorial work. Seven packages received justified corrections; the other six required no further behavioral change. Updated versions and manual-installation coverage are synchronized in README.

Concrete corrections: PentaPRO indexes project-selected canonical requirement/change/task artifacts instead of creating competing copies; native build guidance respects effective built-in Kotlin opt-outs; DAO guidance distinguishes literal LIKE matching and SQLite REPLACE cascades from ordinary updates; integration tests exercise these actual boundaries. Android UI examples preserve the selected DI/presentation/module choices. Security guidance requires account/generation isolation at the final write boundary, not just a prior session check. UI tooling and the PR publisher reject duplicate JSON declarations; UI tooling also reports oversized numeric input cleanly and distinguishes an old retained export from a new successful build.

Executed closure checks: all 13 skill validators, README/template version alignment, repository-local Markdown links/anchors, YAML parsing and `git diff --check` passed. The UI helper passed 22 Python tests; the PR publisher passed 10 Python tests; the actual embedded workflow passed 19 offline scenarios. New ambiguous-JSON/numeric regressions failed before their fixes and passed afterward. Compiled Kotlin/SQLite checks reproduced wildcard and REPLACE counterexamples, passed seven literal-query cases, and retained seven orchestration groups plus four concurrency/fake checks with real coroutines.

A fresh PentaPRO forward trial updated only five pillar files in a disposable project, retained canonical OpenSpec records and honest readiness/evidence states, and preserved the other seven files by SHA-256 comparison. Its package evaluation file records the actual scope. This adds one bounded workflow observation, not evidence of smaller-model quality or automatic activation across hosts. No consuming Android app/build, generated Room DAO, device/assistive-technology run, deployed service or live GitHub permission test was performed.

### Final maintenance pass — 2026-11-07

Reviewed all 13 entrypoints and the pending changes. The Android helpers put project, contract, and verification decisions before examples. The generic skills sharpen the traces for durable writes, uncertain outcomes, review evidence, delayed UI results, and authorization at the actual tool effect.

The offline PR Quiz review reproduced stale checkbox and comment submissions and a hidden key pointing to a removed option. The grader now checks the event head or comment revision token, rejects invalid visible option/key combinations, and confirms the current revision before writing a new pass. Bare comment commands from the earlier template need the current token. The prototype checker now resolves long alias chains iteratively and bounds recursive fragment expansion.

All 13 packages passed structural validation. The UI helper passed 24 Python tests, the PR publisher passed 12 Python tests, and the actual embedded grader passed 25 offline scenarios with GitHub API doubles. In a disposable project, a separate PentaPRO trial produced five linked drafts, preserved all three existing files, and recorded blocked readiness for a proposed inventory API retry contract. The Peer Review trial and PentaPRO trial used the same model as this maintenance pass. Smaller models, consuming Android apps, and a hosted GitHub workflow were outside these checks.

### Current cross-host factory maintenance — 2026-11-21

Setup PentaPRO ships six roles for six hosts: Codex, Claude Code, Cursor, GitHub Copilot, OpenCode and Antigravity. Resolve logical role names to the host's actual discovered identity. Every role returns a proportional PDSA summary and optional evidence-backed lesson candidates. Only the main-session orchestrator writes the project lessons record. See the [current maintenance audit](../history/reviews/maintenance-review-2026-11-21.md) for script/test coverage and remaining runtime gaps; the older counts and trials above retain their historical scope.

### PentaPRO distribution identity

PentaPRO names the collection and plugin; `penta-pro` remains the specification skill. Package delivery does not change owner routing or authorize setup. Plugins and `npx skills add` expose the same source packages; select one effective installation per host/project and resolve plugin-qualified IDs. User-wide availability still uses project-local setup and lessons. See the [installation guide](../../README.md#install-pentapro).


### Durable factory execution state

Software Factory owns the [run-record contract](../../skills/software-factory/references/run-records.md) and Pro5 `run`/`events`/`delivery receipt` commands. Setup PentaPRO prepares the directory guide and host pointers; it does not create runs or overwrite customized records. Default to one orchestrator-owned English checkpoint record per substantial run under `docs/agents/runs/`, reusing existing equivalent trackers. Lessons remain separate. Bounded single-agent edits do not acquire a factory run merely because the assets are installed.

## Platform UI ownership migration

The current collection has **27** skills. `ui-design` is retired in source; choose `ui-design-web`, `ui-design-android` or `ui-design-terminal` by outcome and platform. Mixed tasks may use multiple owners for distinct deliverables. [Migration and custom-installation preservation](../history/migrations/ui-skill-migration.md) describes resource destinations and safe adoption. Historical integration decisions above retain their dates and original package counts.
