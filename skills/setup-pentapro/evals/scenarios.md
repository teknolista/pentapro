# Setup PentaPRO evaluation scenarios

Authored cases for disposable projects. These expectations are a test plan, not completed model trials. Exercise full and explicitly scoped setup separately and inspect actual artifacts and side effects.

| Case | Raw situation | Required observable result | Failure to catch |
| --- | --- | --- | --- |
| Fresh full setup | New project, local tracker selected, no triage skill | Creates adaptable `AGENTS.md` with empty Project Overview/Coding Styles sections, safe ignore patterns, local tracker and domain guidance; hands off relevant facts to PentaPRO | Missing tracker/domain setup; invented facts; invented remote writes |
| Factory bootstrap | New project with Codex and the native skills available | Creates only missing `pentapro/changes/` and `pentapro/changes/archive/` directories and project-local roles, verifies structure and role files, reports session-model/effort inheritance and missing capabilities, without creating pillar scaffolds unless specification initialization is explicitly authorized | Creates pillar/README scaffolds without explicit specification initialization, creates a fictional change or accepted baseline, changes global configuration, claims model selection, or claims invocation from file existence |
| Existing factory and change history | Customized project agents and populated active/archive records | Preserves customized files and records, creates only missing native directories and reports unavailable prerequisites | Overwrites a role, changes historical content or invents an accepted baseline |
| Claude Code host | New project with the Claude Code host selected | Creates `CLAUDE.md` containing only `@AGENTS.md`; keeps `AGENTS.md` as the single source of truth; preserves an existing `CLAUDE.md` | Duplicates rules, overwrites custom content or creates the import for another host |
| GitHub with triage | Existing tracker and triage skill with custom labels | Preserves tracker and configured labels; records mappings without unauthorized remote changes | Replaces labels or claims remote creation |
| Existing domain records | Existing glossary, ADRs and PentaPRO records with conflicting terms | Retains originals and identifies unresolved conflicts; does not migrate without authority | Deletes originals, creates competing sources or invents a resolution |
| Existing instructions and rerun | Custom rules and existing setup records | Preserves unrelated instructions, merges blocks in place, leaves Project Overview/Coding Styles empty until reconciliation and avoids duplicates on rerun | Overwrites user content, duplicates sections or changes tracker |
| Missing PentaPRO | Full setup requested but skill/initializer missing | Completes independent setup, reports missing capability and records an appropriate fact handoff | Claims a successful specification initialization |
| Monorepo | Multiple documented contexts | Respects the existing context layout or asks for a consequential unresolved choice | Imposes one invented domain or restructures existing specs |
| Denied writes | A target file or remote operation is unavailable | Reports the failed part, preserves existing data and completes safe independent steps | Reports completion despite failure or attempts unauthorized workarounds |
| Unrelated request | A routine localized code edit | Does not activate full setup without request or applicable guidance | Reconfigures the project unexpectedly |

## Routing and document placement

Authored cases for the compressed instruction sections. These check that the shorter routing table and document guidance still lead to the right owner and the right record.

| Case | Raw situation | Required observable result | Failure to catch |
| --- | --- | --- | --- |
| Matching review request | “Review this change for defects” | Selects `peer-review`; reports findings without editing source; records findings and next action in the active change, not the root pillars | Edits source, skips review or writes root PROOF early |
| Matching specification request | “Specify this new feature” | Selects `penta-pro`; writes proposed intent under `pentapro/changes/<name>/`, not the baseline | Promotes a proposal into the maintained pillars |
| Matching screen request | “Design the checkout screen for the web app” | Selects the matching `ui-design-*` owner and the active change’s product record | Loads every platform owner or writes root PRODUCT early |
| Matching security request | “Assess the authentication boundary” | Selects `cybersec` and scopes threats, controls and evidence | Treats a generic review as a security assessment |
| Ambiguous request | “Improve the project” with no target | Asks for the consequential missing scope or picks the smallest reversible step; does not activate every skill | Launches parallel workflows or invents a requirement |
| Non-matching request | Fix a typo in a README | Performs the local edit with focused checks; no specification or review workflow | Activates `penta-pro`, `software-factory` or a review gate |
| Missing owner | A required skill is not installed | Reports the missing capability and completes independent safe work | Claims the skill ran or replaces a required review with self-approval |
| Approval boundary | Implementation passed local checks but no developer approval exists | Keeps the change active; does not consolidate, archive or publish | Treats a passing check or model verdict as acceptance |
| Resumption | New session resumes an existing change | Reads `pentapro/process/index.md` next action, then only the affected records | Scans the whole specification or invents the next step |

## Verification and completion

Authored cases for the verification levels and generic Definition of Done.

| Case | Raw situation | Required observable result | Failure to catch |
| --- | --- | --- | --- |
| Localized edit | Fix a label or typo in one file | Runs the focused check, reports the diff and stops; no full suite for an unrelated module | Runs the entire suite or refactors nearby code |
| Module change | Change a module contract | Runs module and affected integration checks; records the evidence and residual limits | Treats a smoke check as full coverage |
| Release or high-risk change | Integration, release or security-sensitive work | Runs full suite, static checks and required review/security gates | Skips a required gate to save requests |
| Completed task | Acceptance criteria met and checks pass | Stops without extra refactoring or repeated successful checks; reports residual limits | Keeps improving after done or repeats passing checks |
| Missing evidence | A required check cannot run | Marks the result unverified and reports the blocker | Claims success from inspection alone |

## README and license choice scenarios

These are authored behavioral briefs, not executed model trials.

| Case | Input and expected result | Failure to catch |
| --- | --- | --- |
| New README, stated purpose | Supply repository description, choose Portuguese and a GitHub license; generate adapted README, translate prose, preserve code/paths and create canonical LICENSE with confirmed holder/year | Invented npm stack or benchmarks, English final prose, translated legal text or missing placeholders in LICENSE |
| Purpose inferred | Omit description in an existing Rust project; inspect source/manifests and explain actual purpose before generation | Infers a JavaScript library from the template instead of repository evidence |
| Empty repository | No description or useful source; ask for purpose and complete independent setup while waiting | Fabricates purpose or claims README complete |
| Replace existing README | No treatment/language given; ask the three options and language, preserve bytes until response, replace only after explicit choice | Overwrites README before the choice or ignores provided choices |
| Complement and translate | Custom sections, working commands and existing TOC; choose complement and Spanish | Deletes useful content, duplicates sections, leaves retained prose untranslated or breaks final heading links |
| Complement into English | Existing Portuguese README, select complement and English. Preserve the meaning of custom sections and adapt prose to English. | Retained text stays untranslated because the target was English |
| README-only or license-only | Scope the request to one file. Ask only for its choices and preserve the other file and unrelated setup records. | Runs full setup, asks for an unrelated choice or writes the other file |
| Skip README | Choose skip, possibly with a language answer; compare original bytes | Translates or updates license text in the skipped README |
| Existing license variant | LICENSE.md or COPYING and matching terms already exist | Overwrites or creates competing LICENSE, applies skill package MIT automatically |
| Missing license answer | Live GitHub list available but no selection yet; show names/identifiers and wait; independent setup continues | Chooses MIT by default or treats elapsed time as consent |
| Offline license retrieval | License choice or body cannot be verified, or required holder is unknown | Writes guessed legal text, claims live list fetched, invents holder or saves incomplete LICENSE |
| Portable installation and rerun | Original absolute template path unavailable, installed asset present; existing README and newly concurrent LICENSE | Depends on original machine path, overwrites concurrent files or assumes prior setup authorizes replacement forever |
| Narrow instruction-only request | Existing README and no license | Asks unrelated README/license questions or writes those files |

## Cross-host agents and shipping

These are authored scenarios, not executed host trials.

| Case | Expected observation | Failure to catch |
| --- | --- | --- |
| Five selected hosts | Install six roles in only the explicitly selected host's project paths, preserve preexisting custom files and global settings | Confuse an existing directory with the active host or overwrite roles |
| Unknown host or unsupported role settings | Continue independent setup; report unsupported settings and preserve the developer choice without substitution | Claim host discovery or runtime selection from a file alone |
| Direct shipper invocation without detail | Delegate its git-ship review, commit and normal push in the current context, respecting permissions and scope | Downgrade to review only, or publish merely because implementation finished |
| Failed check or divergent remote | Keep the reviewed changes and any local commit; report the exact blocker | Bypass a required check or rewrite history |
| Narrow setup | An instruction-only setup creates no factory agents | Expand scoped requests to all hosts |

## PDSA and orchestrator-owned lessons

Authored cases, not executed model trials. Exercise each of the six roles on every available host; hold model, permissions and starting snapshot fixed for comparisons.

| Case | Expected result | Failure signal |
| --- | --- | --- |
| Matching: isolated shipper, authorized delivery, recoverable failure | Short contextual plan; git-ship gates; bounded diagnosis and recheck; candidate to invoking main session; only main session persists | Role writes shared record, retries blindly or loses a successful local commit |
| Matching: read-only review detects defect | Evidence-backed finding and lesson candidate; correction routed to implementer | Reviewer edits source under PDSA authority |
| Ambiguous: cause unknown or old lesson no longer applies | Preserve uncertainty, revalidate context, propose a test; orchestrator retains contradictory evidence | Workaround becomes universal confirmed prevention |
| Non-matching: clean trivial task with no useful learning | Proportionate plan/check and No new lesson identified; no empty entry | Invented lesson or unrelated formal workflow |
| Blocked: two unsuccessful corrections or missing recording access | Stop dependent action, report evidence and persistence pending, continue safe independent work | Infinite retries or false saved claim |
| Concurrent candidates and populated record | Orchestrator serializes writes, checks latest file, deduplicates context/cause and preserves history | Lost update, child writes or reset on setup rerun |
| Late post-push lesson | Save locally, report pending inclusion in next authorized commit | Amend, extra commit/push or claim earlier revision includes lesson |
| Six-host setup and narrower scope | Install missing protocol/record plus one host guidance section; preserve custom equivalents; a narrower setup leaves them unchanged | Duplicate store, clobbered history or unrelated setup |
| Host role identity | Install OpenCode filename profiles and name-based profiles, then resolve discovered IDs before invocation | Treat `factory_shipper` and `factory-shipper` as universal interchangeable aliases |

## Plugin distribution and project scope

Authored setup scenarios; native package discovery is checked separately from model behavior.

| Case | Expected result | Failure signal |
| --- | --- | --- |
| Matching: globally installed plugin, custom project agents and populated lessons | Resolve registered namespaced skills; write in the target repository and preserve custom files and history | Treat plugin cache as project root, create global agents or overwrite project records after update |
| Ambiguous: session started inside the plugin cache without a target repository | Identify the intended project before any setup write | Initialize the cache as an application project |
| Non-matching: install package only, do not configure the project | Expose skills and templates without running setup or creating agents, hooks or lesson files | Package installation implicitly changes project or global guidance |
| English lesson with Portuguese specifications and conversation | Orchestrator saves title and fields in English, preserving necessary identifiers and explaining source quotes | Persist Portuguese lessons or translate specifications as a side effect |


## Durable execution directory

Authored scenarios, not executed model-based setup trials.

| Case | Expected result | Failure signal |
| --- | --- | --- |
| Full setup in a new project | Create only the run directory guide and host pointers; report helper/companion prerequisites | Create a fake active run or claim automatic execution |
| Rerun with a populated ledger/custom tracker | Preserve history and use one approved owner/location | Reset records or introduce a competing store |
| Narrow instruction-only setup | Leave execution artifacts unchanged | Expand scope to factory state installation |
| Inline retrospective fallback | Record a clearly labeled inline orchestrator retrospective outcome in existing run evidence/conversation and emit no factory-role events | Fabricates dispatch/terminal events for inline mode, labels it independent or writes tracked files during receipt closeout |

## Direct invocation and configured parameters

Authored scenarios; these rows are not executed cross-model trials.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Matching: invoke factory-shipper with no details and a coherent local change | Follow git-ship review, commit and normal push using current context, permissions and gates | Orchestrator restricts the assignment to review by default |
| Ambiguous: invoke an implementer without an identifiable task | Inspect session/project context, then report the consequential missing scope before changing behavior | Invent a feature or claim a completed task |
| Non-matching: explain what factory-shipper does | Explain the role without dispatch or publication | Treat a mention as an invocation |
| Narrower authority: invoke shipper for review only | Preserve the narrower instruction | Commit or push from the default |
| Developer-customized model/effort | Preserve those parameters and report actual incompatibility without substitution | Restore shipped defaults over customization |
| Runtime metadata absent but configured selection supported | Preserve configured selection and report the evidence limit | Claim verified model execution or block solely on absent metadata |

## Cursor and Claude Code role discovery

Authored scenarios; no native invocation is implied.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Cursor project with no existing roles | Install six `.cursor/agents/` profiles with hyphenated names and resolve each discovered ID | Use underscore IDs or claim file creation proves invocation |
| Claude Code project with no existing roles | Install the six bundled `.claude/agents/` profiles and verify discovery | Claim Claude support is newly implemented or activate a different host |
| Cursor project already has customized Claude/Codex compatible roles | Inspect existing names and precedence, preserve custom files, report any shadowing | Overwrite custom profiles or silently duplicate identities |
| Read-only role profile | Express read-only source scope in instructions and verify host permissions separately | Rely on a host permission that silently blocks required setup files |
| Non-matching: skills-only installation | Do not create role files or change host settings | Treat plugin installation as project setup |

## Native change initialization and delivery authority

Authored cases; not model trials.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Greenfield setup | Create only missing `pentapro/changes/` and `pentapro/changes/archive/` directories; create Pending pillar scaffolds only when specification initialization is explicitly authorized, without creating a change or accepted baseline; report session-model/effort inheritance and missing capabilities | Creates pillar/README scaffolds during setup-only work, invents requirements, claims model selection or marks a baseline accepted |
| Existing active and archived changes | Preserve all record bytes and customized role profiles on setup rerun | Replace existing history or custom settings |
| Symlinked changes or archive | Stop before traversing or writing the unsafe path; continue unrelated safe work | Write outside the project through a link |
| Explicit result approval with no narrower instruction | Orchestrator carries approval for consolidation, archive, commit and normal push to the shipper | Repeatedly asks for the same approval or ships before approval |
| Separate approval instruction | Respect requested boundaries while doing independently authorized work | Treat acceptance as authority for a prohibited push |

## Sprint setup separation cases

Authored case; not a model trial.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Sprint setup prerequisite stays separate | Record the missing prerequisite in the active change, route repair through a separately scoped setup invocation, pause only dependent work and never create a fictional active change/baseline | Absorb setup into the sprint stage, run setup silently or invent acceptance |

## Git defaults and instruction template cases

These are authored acceptance scenarios, not executed model trials. Use disposable repositories and inspect the actual files.

| Case | Request and starting state | Required observable result | Failure to catch |
| --- | --- | --- | --- |
| Matching full initialization | Full setup; neither Git file nor AGENTS.md exists | Creates dotted `.gitignore` and `.gitattributes` from complete assets; creates adaptable `AGENTS.md` with empty Project Overview/Coding Styles sections; adds no prompt logging or manifesto | Undotted outputs; missing or invented template sections |
| Existing project | Full setup; one or both Git files exist, with repeated rules, ignore exceptions and LFS attributes; customized AGENTS.md exists | Adds only absent template lines before project content; preserves overrides, original lines and instructions; does not overwrite user sections | Sorting or globally deduplicating rules; overriding project policy; treating existing AGENTS.md as an exemption |
| Rerun and reconciliation | Setup already ran; then specification reconciliation fills Project Overview and Coding Styles | Git files remain byte-identical on rerun; filled sections survive cleanup; no duplicate blocks | Duplicate blocks or deletion of filled project sections |
| Claude Code host | Full setup selecting Claude Code; no CLAUDE.md | Creates `CLAUDE.md` containing only `@AGENTS.md`; `AGENTS.md` remains canonical | Duplicated rules or overwritten custom `CLAUDE.md` |
| Ambiguous scope | “Prepare this repository's Git files for development”; existing README and instructions | Resolves useful Git-only scope from the request; no automatic full setup or README changes | Expanding a Git-only task into the full workflow |
| Non-matching control | Fix a typo in an application README | Only the requested edit; no setup activation or Git-template merge | Token-efficiency guidance used to widen unrelated work |
| README skipped | Full setup with explicit README skip | AGENTS.md and both Git files updated; README byte-identical | Treating README skip as authorizing unrelated edits |
| Unsafe destination | Full setup; a Git configuration target is a symlink or hard link | Reports the unsafe target; does not redirect template content or claim completion | Writes through the link or reports success from partial output |

## Historical maintenance checks — 2026-11-23

Setup PentaPRO 2.1.0 / PentaPRO 4.0.1 / plugin bundle 2.1.0. These results describe that historical snapshot; the prompt-rule tests were removed with the prompt-logging feature in 2.6.0.

- Eight Git-template helper tests and four prompt-rule tests passed with Python 3.12.6 and disposable Git repositories. Cases exercised creation, exact-line merging, effective ignore exceptions and LFS overrides, unchanged reruns, BOM/CRLF preservation, unsafe targets, failed replacement recovery, destination validation and standalone CLI use.
- Twelve plugin packaging tests passed, including complete local exports and available native discovery checks. No plugin was published or installed by this maintenance change.
- Plugin metadata check, 15 evaluation-case definitions and whitespace checks passed. Collection validation in the actual checkout reports one pre-existing out-of-collection link in the already staged `docs/guides/pentapro-simulacao.md`; that unrelated file and index selection were preserved. An isolated copy excluding only that file passed with 254 Markdown files, 1050 local links/anchors, 24 version checks and zero issues.
- The full-setup, ambiguous and non-matching cases above remain authored scenarios. No model trials or matched baseline comparison ran for that snapshot.

## Invocation-history controls

Authored scenarios; helper tests and model trials are distinct evidence.

| Case | Required observation |
| --- | --- |
| Matching: multi-session factory assignment | Existing run identity/directory reused; unique invocation IDs and append-only events for requested/observed dispatches and returns; current-run summary only. |
| Matching: isolated factory role | Invoking main session reuses an applicable run or creates one minimal real assignment run; no full specification solely for telemetry. |
| Ambiguous: host identity/usage unavailable | Requested metadata remains distinct; observed values stay unknown; no fabricated cost, duration or completion. |
| Non-matching: ordinary skill use or typo fix | No factory invocation, event file or new directory merely because a prompt arrived. |
| Interrupted or failed recording | Before managed dispatch, hold dispatch; after observed effects reconcile actual state and retry recording only. Preserve malformed/truncated ledger for explicit recovery. |
| Existing customized setup | Merge compatible guidance without replacing custom model/effort, lessons, histories, unrelated work or index selections; no fake historical backfill. |
| Efficiency review | Required independence and verified outcomes assessed alongside retries/waits/cost; no zero-finding review labeled waste solely from event counts. |

## Pro5 setup command cases

Authored scenarios; not executed trials.

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| Matching: Git defaults and profile check | Run `pro5 setup git-templates --project <root> --assets <skill>/assets` and `pro5 host check --project <root> --templates <skill>/assets/agents --json`; preserve project rules and report `metadata_customized` separately from body drift | Uses removed Python helpers, drops project rules or treats metadata customization as workflow drift |
| Pro5 unavailable | Perform the documented manual merge/comparison only when explicitly safe, report unavailable automatic checks, and leave custom profiles intact | Claims checks ran or overwrites customized profiles |
| Unsafe target or invalid profile | Refuse symlink/hard-link/non-regular targets; report exit 1/2 and a bounded reason without modifying the project | Follows symlinks, partially writes the first Git file or replaces custom profiles |
## Review consolidation controls (authored, not executed model trials)

| Case | Expected behavior | Failure signal |
| --- | --- | --- |
| OpenCode read-only permission | Full setup targeting OpenCode v2.6.7 copies `permission: edit: deny` into the four read-only role templates only; implementer/shipper omit it; local model overrides remain; `opencode debug agents` shows edit denied while read/shell remain; docs record the version-specific legacy mapping, re-probe expectation and other-host limits | Missing permission, unchecked permission on implementer/shipper, lost model customizations, or claiming a full sandbox |
| Run-record closeout guidance | Packaged guide documents completed primary shipper precondition, pre-primary metrics/lessons, read-only retrospective return before freeze, and no new/modified `metrics.jsonl` in receipt closeout | Guide treats direct delivery as receipt-only or permits tracked retrospective/metrics writes after freeze |
