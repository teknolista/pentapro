# Third-Party Notices

This repository's newly written instructions and templates were informed by the public methods listed in the [PentaPRO](skills/penta-pro/references/sources.md), [Peer Review](skills/peer-review/references/sources.md), and [UI Design](skills/ui-design-web/references/sources.md) source notes. No implementation from those public research collections is bundled. The separately supplied local Android/PR-quiz import below contains source files and has its own provenance record, and the `setup-pentapro` package redistributes adapted upstream text from one upstream skill (see [Setup PentaPRO](#setup-pentapro)). These notices preserve source attribution and the common MIT permission notice for the MIT-licensed works consulted. Cybersecurity's article attribution and UI Design research attributions appear separately after that notice.

| Work | Copyright notice | License |
| --- | --- | --- |
| [Superpowers](https://github.com/obra/superpowers/blob/main/LICENSE) | Copyright (c) 2025 Jesse Vincent | MIT |
| [Matt Pocock Skills](https://github.com/mattpocock/skills/blob/main/LICENSE) | Copyright (c) 2026 Matt Pocock | MIT |
| [Blueprint](https://github.com/owainlewis/blueprint/blob/main/LICENSE) | Copyright (c) 2026 Owain Lewis | MIT |
| [Addy Osmani Agent Skills](https://github.com/addyosmani/agent-skills/blob/main/LICENSE) | Copyright (c) 2025 Addy Osmani | MIT |
| [BMAD-METHOD](https://github.com/bmad-code-org/BMAD-METHOD/blob/main/LICENSE) | Copyright (c) 2025 BMad Code, LLC | MIT; upstream also includes a trademark notice. |
| [OpenSpec](https://github.com/Fission-AI/OpenSpec/blob/main/LICENSE) | Copyright (c) 2024 OpenSpec Contributors | MIT |
| [Spec Kit](https://github.com/github/spec-kit/blob/v1.3.0/LICENSE) | Copyright GitHub, Inc. | MIT |
| [Hollowtest](https://github.com/jeffev/hollowtest/blob/29995ce12bf40757055b2b406f15439cb9d480b2/LICENSE) | Copyright (c) 2026 Jefferson Valandro | MIT |
| [Awesome Skills Code Review](https://github.com/awesome-skills/code-review-skill/blob/main/LICENSE) | Copyright (c) 2025 awesome-skills | MIT |
| [pstack in cursor/plugins](https://github.com/cursor/plugins/blob/2776ddd2355d6d6c8747d3964600f28daf62f049/pstack/LICENSE) | Copyright (c) 2026 Lauren Tan | MIT |

Rust crate licenses for the distributed Pro5 binaries are enumerated from `Cargo.lock` by `scripts/engine/release_manifest.py` into release artifacts (`dependency-licenses.json`, CycloneDX SBOM and a generated `THIRD-PARTY-NOTICES.md`); this root notice covers the research and imported skill material above.

The PERFECT gist by keskinonur was consulted conceptually. No explicit license was visible in the inspected gist, and its text is not reproduced in this package.

BMAD's upstream notice reserves its trademarks; attribution here grants no trademark rights or affiliation. The source repository also credits community contributors. Refer to its original license and contributor/trademark notices for that work.

Additional MIT works consulted for UI/UX methods (original conceptual synthesis; no upstream implementation or substantial text bundled):

| Work | Copyright notice in inspected source | License |
| --- | --- | --- |
| [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | Copyright (c) 2024 Next Level Builder | [MIT](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/b7d5353e0130feb8c5574ef1251f8a1db1873ccb/LICENSE) |
| [Bencium design skills](https://github.com/bencium/bencium-claude-code-design-skill) | Copyright (c) 2026 bencium.io | [MIT](https://github.com/bencium/bencium-claude-code-design-skill/blob/5de46a39b4640fa419560cd0b67e4c4b50dac802/LICENSE) |
| [Platform Design Skills](https://github.com/ehmo/platform-design-skills) | Copyright (c) 2026 (no holder named on that line) | [MIT](https://github.com/ehmo/platform-design-skills/blob/dc2be825d8b439caea78e9eaa8fb3ac23b0ff3e9/LICENSE) |
| [UI Skills](https://github.com/ibelick/ui-skills) | Copyright (c) 2026 Julien Thibeaut | [MIT](https://github.com/ibelick/ui-skills/blob/00db7d656719c399c091f3ea138c6f42a7fa4d98/LICENSE) |

## MIT permission notice for the works above

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Cybersecurity: original article and related reading

- **Author:** Silva97.
- **Original title:** [Bem-vindo ao ciberapocalipse](https://www.tabnews.com.br/Silva97/bem-vindo-ao-ciberapocalipse).
- **Publisher/date:** TabNews, 2026-10-26; reviewed on 2026-10-26 through the site's public content API.
- **Use:** contextual inspiration for deep system understanding, design-level threat analysis, supply-chain trust, critical evaluation, reduced blast radius, and layered defenses. The original article's opinions are not adopted as normative standards or security guarantees.

Accessible related readings by the author include [AppSec learning guidance](https://www.tabnews.com.br/Silva97/82bae07a-ca41-4655-b7ee-dc699e807b7f), [Você deveria aprender a ouvir críticas](https://www.tabnews.com.br/Silva97/voce-deveria-aprender-a-ouvir-criticas), [Threat modeling](https://www.tabnews.com.br/Silva97/threat-modeling), and [Dividir para proteger](https://www.tabnews.com.br/Silva97/dividir-para-proteger). The original article also links [Cibersegurança para desenvolvedores](https://blog.freedev.com.br/ciberseguran%C3%A7a-para-desenvolvedores-a37385cf5d23) and [Como sobreviver a um RCE](https://blog.freedev.com.br/como-sobreviver-a-um-rce-833d5c6bc1f1); their full text was unavailable during this review and is not claimed as verified support.

Cybersecurity is an original English synthesis; no article text, code, or illustrations are redistributed. The MIT permission notice above concerns the identified MIT-licensed works, not these articles. Article rights and any source terms remain with their owners. [Cybersecurity source notes](skills/cybersec/references/sources.md) identify primary technical references, adaptations, and access limitations. Attribution does not imply endorsement or affiliation.

## UI Design: researched skills, standards and discovery sources

[UI Design source notes](skills/ui-design-web/references/sources.md) record the 2026-11-05 survey of all nine previously cited skill repositories, their pinned revisions, relevant entrypoints, additional design collections, adoption decisions and limits. The guidance added from that survey was independently written. The later Android references have a separate [import record](#pl-coding-android-and-pr-quiz-skills). Linked external materials retain their own terms.

Additional primary sources consulted conceptually:

- [Anthropic Skills](https://github.com/anthropics/skills/tree/ca45fc496a3436251f191354091d557da31c15b5/skills): frontend-design, canvas-design, algorithmic-art, brand-guidelines, theme-factory and web-artifacts-builder. The inspected [frontend-design license](https://github.com/anthropics/skills/blob/ca45fc496a3436251f191354091d557da31c15b5/skills/frontend-design/LICENSE.txt) is Apache-2.0; upstream licenses are per package. No Anthropic brand assets or theme data are included.
- [Anthropic Knowledge Work Plugins: Design](https://github.com/anthropics/knowledge-work-plugins/tree/d900840716eb262e1feb17c6f4406c9ce0e06bcf/design): seven design/research/accessibility/handoff/copy skills; repository [Apache-2.0 license](https://github.com/anthropics/knowledge-work-plugins/blob/d900840716eb262e1feb17c6f4406c9ce0e06bcf/LICENSE).
- [Impeccable](https://github.com/pbakaus/impeccable/tree/c8891a9ae865d6ee311836ae5199bfce0fe115b1): Paul Bakaus's design workflow and selected references; [Apache-2.0 license](https://github.com/pbakaus/impeccable/blob/c8891a9ae865d6ee311836ae5199bfce0fe115b1/LICENSE) and [upstream notices](https://github.com/pbakaus/impeccable/blob/c8891a9ae865d6ee311836ae5199bfce0fe115b1/NOTICE.md), including its attribution to Platform Design Skills. No launcher, hooks, detector or source files included.
- [Vercel Agent Skills](https://github.com/vercel-labs/agent-skills/tree/1a2c79d4e6c4a2283dc2c614b6538cbe1ed5ca62) and [Web Interface Guidelines](https://github.com/vercel-labs/web-interface-guidelines): browser semantics, forms, interaction and verification. No license file was found in the inspected agent-skills tree; no upstream text/code is reproduced and no license is inferred from directory/article labels.
- [AccessLint marketplace](https://github.com/accesslint/claude-marketplace/tree/2e9d7336678302d0bc08848e92542560295b34d3): accessibility audit/scan/inspection/diff/fix workflows. No license file was found in the inspected tree; conceptual use only, without copying instructions or assuming that a directory's license label grants reuse rights.
- [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/) and [WAI-ARIA APG](https://www.w3.org/WAI/ARIA/apg/), [Android Developers](https://developer.android.com/develop/ui/compose), and [web.dev responsive design](https://web.dev/learn/design): primary technical references; linked guidance rather than redistributed manuals.

Discovery readings supplied by the user, opened during this research:

- [Kimi: UI/UX design skills for agents](https://www.kimi.ai/resources/ui-ux-design-skills-for-agents).
- [Snyk: Top Claude skills for UI/UX engineers](https://snyk.io/articles/top-claude-skills-ui-ux-engineers/).
- [Zima: AI design skills and tools](https://shop.zimaspace.com/blogs/tech-ai-hub/10-best-ai-design-skills-tools-for-better-ui-ux).
- [AgenticSkills: Design and UI/UX category](https://agenticskills.io/category/design).

These articles/directories were discovery aids, not normative standards or evidence of comparative quality. Store-only packages and additional tools mentioned only in those pages are not claimed as fully inspected. Article text and illustrations are not reproduced. Attribution grants no trademark rights, endorsement or affiliation.

## PL Coding Android and PR-quiz skills

The project's maintainer identifies **Philipp Lackner** as the author of the Android and PR-quiz skills in the supplied bundle, obtained from PL Coding's [Claude Code Skills page](https://www.pl-coding.com/claude-skills). The page, consulted on 2026-11-06, presents a collection of AI agent skills for Android, Kotlin Multiplatform and development workflows. This attribution reflects the provenance provided for this import; it does not imply affiliation or endorsement.

The 2026-11-06 source inventory records 14 supplied entrypoints. Eight native Android implementation/testing skills and the generic PR Quiz are retained as nine standalone skills; four Android UI procedures and Android security guidance were consolidated into UI Design and Cybersecurity. See [skill routing and source disposition](docs/reference/SKILL-ROUTING.md) for the mapping. The Android material in this repository was scoped to native Android/JVM development; the PR Quiz remains platform-generic.

The earlier local bundle inspected on 2026-11-05 contained 20 entrypoints covering Android, Kotlin Multiplatform, design and PR comprehension. At that research stage, only independently written conceptual guidance was added, without redistributing source text or tooling. Those historical records precede the source attribution and subsequent imports and retain their original scope.

The repository maintainer confirmed permission to redistribute all imported material in this repository under the MIT License. This confirmation covers the standalone imports and the embedded references listed below. The [repository license](LICENSE) and the copies included in each skill retain the attribution to Philipp Lackner and PL Coding.

The affected package directories are the eight `android-*` packages and `pr-quiz`, plus `ui-design` and `cybersec`. Comparison against the local bundle confirmed substantial matching text or examples in these embedded references:

| Repository file | Local bundle source |
| --- | --- |
| [Compose architecture](skills/ui-design-android/references/android/compose-architecture.md) | `android-compose-architecture/SKILL.md` |
| [Compose components](skills/ui-design-android/references/android/compose-components.md) | `android-compose-components/SKILL.md` |
| [Navigation](skills/ui-design-android/references/android/navigation.md) | `android-navigation/SKILL.md` |
| [Presentation and MVI](skills/ui-design-android/references/android/presentation-mvi.md) | `android-presentation-mvi/SKILL.md` |
| [Android security controls](skills/cybersec/references/android-controls.md) | `android-security/SKILL.md` |

## Peer Review: review-coordination article

Centelha's [Mais agentes, mais PRs: como organizar a revisão](https://www.tabnews.com.br/Centelha/mais-agentes-mais-prs-como-organizar-a-revisao), published on TabNews on 2026-11-06, was consulted through the public content API on the same date. It informed independently written guidance on change maps, related-change review, integration evidence and reviewer capacity. No article text, code or illustrations are redistributed. Article rights remain with their owners; this repository's MIT license does not relicense it. Attribution implies no affiliation or endorsement. [Peer Review source notes](skills/peer-review/references/sources.md#review-coordination--version-170) record the adaptation and its limits.


## Cursor pstack research

On 2026-11-06, screened all 58 skill entrypoints in [pstack/skills](https://github.com/cursor/plugins/tree/2776ddd2355d6d6c8747d3964600f28daf62f049/pstack/skills) at commit `2776ddd2355d6d6c8747d3964600f28daf62f049`. Names/descriptions were screened across the complete tree; relevant architecture, testing, verification, state-model, measurement and writing bodies and selected references were read in detail. The browser's cached directory listing differed from the current tree; the pinned non-truncated Git tree determined this inventory. Supporting resources were retrieved for inspection, not all audited. No upstream code or automation was executed.

The useful methods informed [PentaPRO](skills/penta-pro/references/sources.md#pstack-synthesis--version-250), [Peer Review](skills/peer-review/references/sources.md#pstack-synthesis--version-180), [Cybersecurity](skills/cybersec/references/sources.md#pstack-synthesis--version-140), and [UI Design](skills/ui-design-web/references/sources.md#pstack-synthesis--version-130). General explanation, catch-up, personalization, setup, orchestration and style workflows did not warrant new dependencies or separate skills. Many principles were already covered and were not repeated merely to enlarge the packages.

The synthesis retains task authority and proportionality. It does not adopt mandatory named models, parallel agents, scripts for every nontrivial edit, run-only findings, unconditional trust of internal types, automatic Git integration, blanket compatibility removal, hard-coded host tooling, or fixed prototype/benchmark counts. Formal verification and measurements remain conditional on the actual risk and evidence needs.

The inspected pstack license is MIT, copyright 2026 Lauren Tan; its notice is preserved in the table and common permission text above. All additions use original wording, without upstream implementation, templates, model artifacts or substantial passages. Attribution implies no affiliation or endorsement. No reliability, security, performance or productivity benchmark is claimed from this research.


## Local design-skill consolidation — 2026-11-06

At the user's request, inspected all 18 files of the local `android-skills/design` package and consolidated its relevant lessons into UI Design 1.4.0. [The transfer inventory](skills/ui-design-web/references/design-consolidation.md) records existing coverage, original additions and deliberate exclusions before retirement of the local source skill. Its source text, Python implementation, viewer, styles, templates, palettes and token data are not redistributed here. The optional prototype checker/builder, examples and tests added to UI Design are newly written for this repository. They implement general token-checking and local gallery concepts without a runtime dependency on the source package.

A bounded source experiment reproduced upstream token-checker omissions; it is recorded as source investigation, not an endorsement or a claim of full source-tool validation. The local source folder is removed only after destination validation, with a recovery copy outside the repositories. Historical research and trial records retain their original dates and scope. The repository license does not grant rights to external source material or imply affiliation.


## Native Android and PR-quiz integration — 2026-11-06

The user subsequently requested import of the supplied local `android-skills` collection, consolidating overlapping objectives into the four generic owners first. [Skill routing and the source inventory](docs/reference/SKILL-ROUTING.md) map all 14 supplied entrypoints: four native UI procedures were incorporated into UI Design, Android security controls into Cybersecurity, and eight native implementation/test packages plus PR Quiz were imported as separate packages with narrower activation boundaries.

This import includes source-derived local instructions, Kotlin examples, supporting references, and the PR-quiz Python helper/GitHub Actions template, with changes to routing, validation, author eligibility and head-commit-bound pass behavior. The attribution and maintainer confirmation of MIT redistribution permission are recorded in [PL Coding Android and PR-quiz skills](#pl-coding-android-and-pr-quiz-skills). Earlier research dates, source inspections and trial results retain their original scope.

The PR-quiz workflow is an inactive asset. No remote PR, comment, status, workflow or repository rule was changed by this integration. Its grading key is public and its educational status is separate from code review, security assessment and genuine branch protection.

## Elephant & Goldfish Model research

On 2026-11-07, reviewed the seven [Elephant & Goldfish Model skill entrypoints](https://github.com/google/elephant-goldfish-model/tree/e9e1f06aa4e26e95cd4ed37210a0632202c429e9/skills) and relevant reviewer prompts and standards at `e9e1f06aa4e26e95cd4ed37210a0632202c429e9`. The project is published by Google under [Apache License 2.0](https://github.com/google/elephant-goldfish-model/blob/e9e1f06aa4e26e95cd4ed37210a0632202c429e9/LICENSE). This repository uses independently written adaptations of the methods. No EGM instructions, code, templates or assets are redistributed, and the plugin was not installed or run.

Brainstorm and Draft informed PentaPRO's hypothesis challenge and reuse of decision rationale. Review, Review Loop and Resolve informed reconstruction from saved artifacts, scoped review evidence, finding disposition and rechecking. Drift Report informed targeted comparisons between current claims and the selected source revision. Bootstrap's baseline mapping was assessed against the existing canonical artifact guidance. Its recursive document generation and separate repository contracts did not fit the five-pillar output. This collection uses its existing artifact layout and permission rules rather than adopting EGM's required agent orchestration, reports or fixed loop controls.

See the [PentaPRO](skills/penta-pro/references/sources.md#elephant--goldfish-model--260), [Peer Review](skills/peer-review/references/sources.md#elephant--goldfish-model--191), and [UI Design](skills/ui-design-web/references/sources.md#elephant--goldfish-model--153) source notes for the adaptations. Cybersecurity already separates threat models, intended controls, source and deployed evidence. The Android implementation/test helpers and PR Quiz keep their existing narrower roles. No independent model comparison or production result is claimed by this research.

## Peer Review: Claude Code engineering article

[How the Claude Code team does code review](https://claude.dev/blog/solving-code-review-at-anthropic/), by Addy Osmani, Morgan Westlee Lunt, and Qing Wang, informed original guidance on follow-up review, recovery evidence and reviewer evaluation. The repository redistributes no article prose, illustrations or code. Attribution implies no affiliation or endorsement. See the [Peer Review source notes](skills/peer-review/references/sources.md#claude-code-review-process--1100).

## Software factory skill research

The [software factory assessment](docs/history/reviews/SKILL-ASSESSMENT.md#detailed-source-decisions) identifies inspected upstream skill files, revisions, technical standards, and decisions for each local owner. The four new skills and changes to existing owners are original adaptations. The repository redistributes no upstream skill prose, scripts, or templates from this review. The linked works retain their respective rights and licenses. No external skill, plugin, or hook is installed by these packages.

## Blueprint follow-up

The [Blueprint skills](https://github.com/owainlewis/blueprint/tree/9a73756a1f0dddd526aab89d2600e487ce6880ff/skills) and [verification guide](https://github.com/owainlewis/blueprint/blob/9a73756a1f0dddd526aab89d2600e487ce6880ff/guides/verification.md) informed focused changes to Software Delivery's task slicing and acceptance evidence, and PentaPRO's pre-implementation design challenge. These are original instructions integrated into the existing owners; no Blueprint code, templates, or skill text is bundled. Its separate `improve`, `test`, `review`, and `architecture-review` entrypoints overlap existing collection responsibilities, so this follow-up did not add duplicate skills or require its orchestration workflow.

## Matt Pocock and Superpowers closure review

The [complete disposition map](docs/history/reviews/COLLECTION-REVIEW.md#upstream-coverage) records 39 Matt Pocock and 15 Superpowers entrypoints at their inspected revisions. New workflow instructions use original wording and do not bundle upstream code, scripts, templates or substantial prose. The original works retain their licenses and notices. No plugin, hook or external orchestration is installed. Exclusions are explicit rather than represented as imported capabilities. The later Setup PentaPRO adaptation is recorded separately below.

## Production Operations

[Production Operations](skills/production-operations/SKILL.md) uses original workflow instructions and templates based on the primary technical references in its [source notes](skills/production-operations/references/sources.md). OpenAI's Skill Creator and Matt Pocock's [Writing for Agents](https://github.com/mattpocock/skills/tree/main/skills/productivity/writing-for-agents) informed the authoring structure. The Matt Pocock license is listed above. No external skill, provider code, deployment template or connector is redistributed. Linked works and services retain their respective terms.

## Setup PentaPRO

[Setup PentaPRO](skills/setup-pentapro/SKILL.md) is an adaptation of Matt Pocock's [setup-matt-pocock-skills](https://github.com/mattpocock/skills/blob/59db609eb1e18aaf59b63284d0e52255aff0c63c/skills/engineering/setup-matt-pocock-skills/SKILL.md), inspected on 2026-11-18 at commit `59db609eb1e18aaf59b63284d0e52255aff0c63c`. Matt Pocock's skills repository is MIT-licensed, Copyright (c) 2026 Matt Pocock (see the table and the common permission notice above).

Unlike the rest of this collection, Setup PentaPRO redistributes **adapted upstream text and templates**, not only independently written work. The adapted files are `skills/setup-pentapro/SKILL.md` and the packaged templates `skills/setup-pentapro/assets/issue-tracker-github.md`, `issue-tracker-gitlab.md`, `issue-tracker-local.md`, `triage-labels.md` and `domain.md`. The packaged `skills/setup-pentapro/assets/AGENTS.md` and `skills/setup-pentapro/assets/CLAUDE.md` are original to this collection, not upstream adaptations. The upstream copyright and permission notice are reproduced above; the package ships under the repository's [MIT license](skills/setup-pentapro/LICENSE) and records [source notes](skills/setup-pentapro/references/sources.md) with the upstream revision, each file's adaptation, and the reasons for the deviations.

The main adaptations are:

- The domain-documentation section is rewritten for this collection: the domain glossary is PRODUCT specification material and decision records are PROJECT material; the skill never creates root-level `GLOSSARY.md`, `GLOSSARY-MAP.md`, `CONTEXT.md`, `CONTEXT-MAP.md` or a parallel `docs/adr/` tree, and offers to migrate legacy files with `git mv` plus links.
- A new section ("Other project facts") requires every fact gathered during setup to be evaluated for inclusion in the PentaPRO specification (`pentapro/`), with the developer deciding when pillar ownership is unclear. Facts are labelled `Confirmed` / `Proposed` / `Pending` and carry sources.
- The `triage` label section is retained only for projects that also install an upstream `triage` skill; no `triage` skill ships in this collection.
- Upstream `wayfinder` references remain only when the project also installs upstream `wayfinder`; this collection does not ship it.
- The upstream `disable-model-invocation` flag is not used; this collection selects skills by description and explicit invocation.
- Attribution retargeting: "never file issues into mattpocock/skills" now references `teknolista/pentapro`.

Setup is the first skill run per new project, so the whole collection documents it as the required opening step. No upstream plugin, script or hook is installed by the package, and the adaptation grants no trademark rights, endorsement or affiliation.

The project README template bundled by Setup PentaPRO was supplied by the maintainer. Its provenance is recorded with the [setup source notes](skills/setup-pentapro/references/sources.md#readme-and-project-licensing--2026-11-20).

## Targeted upstream refresh — 2026-11-20

The approved refresh uses original English adaptations of the pinned [OpenSpec apply](https://github.com/Fission-AI/OpenSpec/blob/0c737dc1b543249b38b0f4716816fcf493d894dd/skills/openspec-apply-change/SKILL.md) and verify procedures, [Anthropic MCP Builder](https://github.com/anthropics/skills/blob/e4bb5d960d87126ff3b3a8af1a104b7db67560ba/skills/mcp-builder/SKILL.md), [BMAD triage](https://github.com/bmad-code-org/BMAD-METHOD/blob/e435a22574fe55722841086e5566420178b98df3/skills/method/bmad-code-review/step-03-triage.md), [Trail of Bits differential review](https://github.com/trailofbits/skills/blob/149d7b21f4067765b82e67029730b42d228ef4b4/plugins/differential-review/skills/differential-review/methodology.md), [Addy Osmani observability](https://github.com/addyosmani/agent-skills/blob/8c99fa36d90068c82d547f7c12a9d67a3e95f4ee/skills/observability-and-instrumentation/SKILL.md), [UI/UX Pro Max IME guidance](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/blob/2de1134dc4d1cfe112934611ae5803ae17a1bd7e/docs/ime-composition.md), and [Superpowers writing-skills](https://github.com/obra/superpowers/blob/22f0b463e7a5e579904dd6211a520321035526f7/skills/writing-skills/SKILL.md). Trail of Bits is [CC BY-SA 4.0 licensed](https://github.com/trailofbits/skills/blob/149d7b21f4067765b82e67029730b42d228ef4b4/LICENSE); its methods were consulted conceptually, with no source text or code redistributed. Other original sources retain the terms recorded above and in the assessment; attribution does not relicense external material. No upstream implementation, scripts or substantial instruction passages are bundled by this refresh.

Historical Bencium and AccessLint URLs remain provenance records. Their canonical repositories are now [bencium/bencium-marketplace](https://github.com/bencium/bencium-marketplace/tree/5de46a39b4640fa419560cd0b67e4c4b50dac802) and [AccessLint/skills](https://github.com/AccessLint/skills/tree/2e9d7336678302d0bc08848e92542560295b34d3); those inspected heads matched the recorded snapshots. The PL Coding bundle refresh remains unverified because a comparable current versioned bundle was unavailable. The adoption record is in [the maintenance review](docs/history/reviews/FINAL-SKILL-REVIEW.md#approved-targeted-upstream-refresh--2026-11-20).

## Native SDD process research

PentaPRO used [OpenSpec](https://github.com/Fission-AI/OpenSpec) and its MIT-licensed workflow skills and artifact templates as references when designing its native change process. Adaptations cover motivation/scope, observable requirements and scenarios, before/after change intent, design rationale and verifiable tasks. Current execution uses PentaPRO agents and ordinary project tools; no upstream SDD CLI or schema engine is required. Existing source attribution and historical evidence above remain applicable to their snapshots.

## Platform UI source reorganization — PentaPRO 3.0.0

The retired `ui-design` package's web prototype resources now belong to `ui-design-web`; the native Android procedures and worked example belong to `ui-design-android`. Applicable common guidance and research/source notices remain package-local. `ui-design-terminal` is original collection guidance informed by the documented ChuteGPT retrospective; no third-party terminal library or source is bundled. Existing licenses and upstream attribution above remain applicable to the redistributed Android/common material. Each new standalone package includes the repository MIT notice. This reorganization claims no new upstream refresh or runtime certification.
