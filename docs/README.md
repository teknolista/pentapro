# Documentation index

Entry point for the guides, current owner documents and dated evidence in `docs/`. The
[repository README](../README.md), the [routing map](SKILL-ROUTING.md) and each skill's
`SKILL.md` own current behavior; dated reviews and planning snapshots describe their own
source snapshot and never override those owners.

## Current owner documents

- [Skill routing map](SKILL-ROUTING.md) — which skill owns each requested outcome and where the boundaries are.
- [Skill evaluation procedure](SKILL-EVALUATION.md) — how to run modern matching, ambiguous and non-matching trials.
- [Evaluation coverage](evaluation-coverage.md) — authored briefs and registered executable cases per skill.
- [Script and test inventory](factory-script-inventory.md) — file-level classification and test status for every in-scope script.
- [Factory capability matrix](factory-capability-matrix.md) — host/tool capabilities a factory run depends on.
- [Host readiness checklist](host-readiness-checklist.md) — go/no-go checks before claiming host readiness.
- [Factory run persistence](factory-run-persistence.md) — execution-record storage and recovery controls.
- [Plugin distribution](plugin-distribution.md) — supported host routes, exported bundles and generated metadata.
- [Software factory workflow](software-factory-workflow.md) — design context for the reusable factory skill.
- [Factory quality maintenance](factory-quality-maintenance.md) — proposal dispositions and the pilot maintenance record.

## Engine

- [Engine roadmap](../pentapro/process/engine-roadmap.md) — the living increment sequence (I1–I12).
- [I1–I3 conformance audit](engine-conformance-i1-i3.md) — static file/status review, no re-executed builds.
- [Initial Rust specification](pentapro-engine-especificacao-inicial-rust.md) — the original Engine proposal and scope.

## Setup and process guides

- [Guia da fábrica para changes](guia-fabrica-changes.md) — Portuguese checklist for setting up a project and requesting a change.
- [Greenfield and brownfield scenarios](pentapro-cenarios-sdd.md) — the native lifecycle with authority and recovery examples.
- [Native SDD contract](native-sdd-contract.md) and [migration](native-sdd-migration.md) — the accepted process contract and its migration.
- [SDD step-by-step notes](SDD_step-by-step.md) — working drafts for product discovery and project constitutions.
- [Software factory v1 comparison](software-factory-v1-comparison.md) — the portable package versus the original factory.
- [Skill directory migration](skill-directory-migration.md) and [UI skill migration](ui-skill-migration.md) — path and layout changes for existing installations.
- [Development with agents](guia-consolidado-desenvolvimento-com-agentes.pdf) — Portuguese teaching edition (November 2026).

## Reviews and dated evidence

- [Review history index](reviews.md) — entry point for dated review reports.
- [Lessons triage (2026-12-11)](agents/lessons-triage-2026-12-11.md) — validity and implementability review of all 33 lessons; four preventions implemented and one retired.
- [Maintenance review (2026-11-26)](maintenance-review-2026-11-26.md) and [earlier final follow-up](maintenance-final-follow-up-2026-11-21.md).
- [Harness assessment (2026-11-25)](harness-review-2026-11-25.md) and [earlier assessment (2026-11-23)](harness-review-2026-11-23.md).
- [Closing audit (2026-11-21)](maintenance-review-2026-11-21.md), [review follow-up (2026-11-22)](review-followup-2026-11-22.md) and [native SDD review](native-sdd-review.md).
- [Collection review](COLLECTION-REVIEW.md), [final skill review](FINAL-SKILL-REVIEW.md), [review report](REVIEW-REPORT.md) and [skill assessment](SKILL-ASSESSMENT.md).
- [Anthropic adoption plan](ANTHROPIC-ADOPTION-PLAN.md), [Chutego lessons adoption](chutego-lessons-adoption-2026-11-26.md) and [pilot retrospective](retrospectiva-piloto-fabrica-2026-11-19.md).
- Historical planning snapshots: [evolution proposal](1-pentapro-evolution-proposal-2026-11-27_artigos-TabNews.md), [Tiny Software Factory plan](2-pentapro-next-improvement-plan-2026-11-27_video-Tiny-Software-Factory.md), [high-impact changes plan](3-pentapro-future-plan-2026-11-27_mudancas-muito-impactantes.md), [research plan](4-pentapro-research-improvement-plan-2026-11-28.md), [product-discovery plan](<5-pentapro-product-discovery-improvement-plan_(requisitos-de-software)_2026-11-28.md>), [governance proposals](6-pentapro-governance-improvement-proposals.md), [future plan](pentapro-future-plan.md), [future plan review](pentapro-future-plan_software-factory-review.md), [improvement plan](pentapro-improvement-plan-2026-11-25.md) and [simulation](pentapro-simulacao.md).
- [Requirements notes](requisitos-de-software.md) — raw requirement notes kept as source material.

## Subdirectories

- [agents/](agents/) — project instruction records, lessons and factory execution records (`runs/`).
- [history/2026-11-22-retired-planning](history/2026-11-22-retired-planning/) — preserved retired planning fixture.
