# PRODUCT — Sprint follow-up refinements

## Purpose

Close the valid in-scope observations from the two 2026-12-19 read-only reviews of `sprint-delivery` without reopening the archived predecessor. Preserve the accepted sprint workflow and distinguish real sprint-contract gaps from broader future proposals already tracked in the unified plan.

## Baseline relation

Preserve `REQ-SDD-1`–`REQ-SDD-10` and accepted `SPR-R1`–`SPR-R7`. Add refinements:

| ID | Relation | Requirement and observable acceptance |
| --- | --- | --- |
| SFR-R1 / SC-SFR-1 | Refine `SPR-R1`/`SPR-R2` | **Complete sprint readiness and decision boundary.** Discovery establishes the result, affected users/consumers, scope/non-goals, constraints/dependencies/risks, authority and what may be decided autonomously, observable acceptance criteria/scenarios and verification approach, asking only consequential gaps. The canonical readiness checklist in `skills/penta-pro/assets/process.md` (`Increment readiness, authority, and completion`) names these conditions, and its template version matches `penta-pro` 4.2.1. Routine technical choices remain delegated; non-trivial decisions are recorded in the owning change record. Direct/small/exploration-only routes remain exempt from sprint ceremony. |
| SFR-R2 / SC-SFR-2 | Refine `SPR-R3` | **Structured decision and observable-scenario guidance.** The change `project.md` template includes a concise decision-record section (context/constraints, alternatives, decision/rationale, consequences/risks, affected IDs/components, reconsideration trigger; routine choices need not expand it). Specification guidance permits observable Given/When/Then or equivalent structured examples without mandating one format. |
| SFR-R3 / SC-SFR-3 | Refine `SPR-R2`/`SPR-R3` | **Test-first and adversarial review integrity.** When test-first is requested, required or risk-warranted and an automated check can demonstrate behavior, the implementer records the expected failing check/reason before the fix and never weakens, skips or removes tests merely to pass. Reviewer guidance applies an adversarial lens for false-green checks, weakened/skipped/removed tests, boundary/failure cases and base-versus-changed behavior where regression is suspected; findings are blocking when they invalidate the acceptance evidence. |
| SFR-R4 / SC-SFR-4 | Refine `SPR-R7` | **Recorded executed-sprint validation and synchronized guidance.** `software-factory` evaluations include a dated validation record from the executed `sprint-delivery` run: specification review rounds and corrections, independent verify/review and correction batch, pre-commit whitespace recovery, archive, shipper primary delivery, bounded receipt closeout and precisely observed CI statuses with timing caveat (frozen run recorded collection success and Pro5 in progress; later observation showed primary/receipt runs success), plus explicit limits (single repository/session/agent-driven maintenance task, no cross-model comparison, no controlled replay of every journey, no model/host behavioral trial). Affected skill versions (`software-factory` 1.5.1, `penta-pro` 4.2.1, `software-delivery` 2.2.1), template version 4.2.1, README catalog, plugin bundle 3.7.1 history/metadata, mirrors and deterministic checks remain synchronized. |

## Future/out-of-scope observations

The reviews' statements about risk classification/taxonomy (`PDP-04`), sandbox/credential isolation (`PDP-08`/`PDP-13`), periodic metrics/review (`PDP-12`/`PDP-16`), dedicated architecture/security/QA roles, mandatory Gherkin/TDD-everywhere, full host/model behavioral trials and Pro5 Tasks 1–6 are accurate as scope differences, not defects of the accepted sprint workflow. They remain future propositions or later tasks; this change does not implement them. The archived `process.md` checkbox for SPR-T7 is an archive-time checkpoint superseded by the run record, not a live inconsistency.
