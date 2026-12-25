# Documentation index

Entry point for the guides, current owner documents and historical evidence in `docs/`. The
[repository README](../README.md), the [routing map](reference/SKILL-ROUTING.md) and each skill's
`SKILL.md` own current behavior; historical records describe their own snapshot and never override
those owners.

## Current documentation

- [Unified development plan](pentapro-unified-development-plan.md) — the prioritized remaining proposals after the delivered Pro5 engine, skills and agents; the single planning entry point.
- [Skill routing map](reference/SKILL-ROUTING.md) — which skill owns each requested outcome and where the boundaries are.
- [Skill evaluation procedure](reference/SKILL-EVALUATION.md) — how to run matching, ambiguous and non-matching trials.
- [Evaluation coverage](reference/evaluation-coverage.md) — authored briefs and registered executable cases per skill.
- [Script and test inventory](reference/factory-script-inventory.md) — file-level classification and test status for every in-scope script.
- [Factory capability matrix](reference/factory-capability-matrix.md) — host/tool capabilities a factory run depends on.
- [Host readiness checklist](reference/host-readiness-checklist.md) — go/no-go checks before claiming host readiness.
- [Factory run persistence](reference/factory-run-persistence.md) — execution-record storage and recovery controls.
- [Pro5 runtime helper parity](reference/pro5-runtime-parity.md) — nine-helper cutover matrix, preserved formats/contracts, test owners and declared residual limits.
- [Plugin distribution](reference/plugin-distribution.md) — supported host routes, exported bundles and generated metadata.

## Guides

- [Guia da fábrica para changes](guides/guia-fabrica-changes.md) — Portuguese checklist for setting up a project and requesting a change.
- [Greenfield and brownfield scenarios](guides/pentapro-cenarios-sdd.md) — Portuguese guide covering the native lifecycle with authority and recovery examples.
- [Factory usage simulation](guides/pentapro-simulacao.md) — Portuguese guide with worked scenarios for setup, changes, interruption, cancellation and review.
- [Native SDD migration](guides/native-sdd-migration.md) — adoption of the native change lifecycle in existing projects.

## Engine

- [Pro5 (Engine) baseline](../pentapro/README.md) — the accepted five-pillar baseline for the collection.
- [Pro5 (Engine) roadmap](../pentapro/process/engine-roadmap.md) — the living increment sequence (I1–I19) and accepted identity rename.
- [Consolidated parity ledger](../pentapro/proof/parity-ledger.json) — machine-readable parity status for the pinned OpenSpec target.
- [I1–I3 conformance audit](history/audits/engine-conformance-i1-i3.md) — historical static file/status review.

## History

Historical records are preserved for provenance and audit; they are not current runtime guidance.

- [Reviews](history/reviews/README.md) — review history index for dated maintenance, harness, collection and skill assessments.
- [Audits](history/audits/) — conformance and traceability audits.
- [Design records](history/design/) — earlier factory design and comparison documents.
- [Migrations](history/migrations/) — native SDD, skill-directory and UI migration records.
- [Source notes](history/source/) — [raw requirements](history/source/requisitos-de-software.md), [SDD walkthrough notes](history/source/SDD_step-by-step.md) and the retired planning fixture.
- [PDFs](history/pdf/) — historical teaching editions and case studies.

## Agents

- [Agents directory](agents/) — project instruction records, lessons and factory execution records.
- [Domain guidance](agents/domain.md) — project domain terminology and guidance.
- [Run records](agents/runs/README.md) — execution-record contract and retention guidance.
- [Continuous improvement](agents/continuous-improvement.md) — PDSA protocol for factory roles.
- [Lessons learned](agents/lessons-learned.md) — the living project lessons record.
- [Archived lessons (LL-001–LL-070)](agents/lessons-learned-archive-2026-12-21.md) — previous living record preserved as historical evidence before the 2026-12-21 reset.
- [Lessons triage (2026-12-11)](agents/lessons-triage-2026-12-11.md) — validity review of the lessons present at that date.

## Technical manifests

- [Script inventory manifest](../scripts/script-inventory-manifest.json) — machine-readable classification consumed by `scripts/check_script_inventory.py` and maintained beside the checker in `scripts/`.

## Subdirectories

- [reference/](reference/) — current reference documents.
- [guides/](guides/) — current developer guides and worked scenarios.
- [history/](history/) — archived reviews, audits, design, migrations, notes and PDFs.
- [agents/](agents/) — project process records and execution evidence.
