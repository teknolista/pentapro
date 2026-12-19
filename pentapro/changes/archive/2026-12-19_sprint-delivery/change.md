# Change: sprint-delivery

- Status: Accepted under recorded advance delivery authorization; consolidated and archived 2026-12-19 (`sprint-spec-03` PASS WITH NOTES; `sprint-verify-02` PASS; `sprint-review-02` no blocking findings; residual non-blocking REV-04R wording corrected before closure)
- Type: feature (workflow and instruction behavior; no runtime code)
- Baseline revision: `main` `1f56fd9` (2026-12-19), clean tree, synchronized with `origin/main`
- Owner and decision authority: developer request in the 2026-12-19 session, including the recorded instruction “O trabalho segue o fluxo nativo e ao final deve acionar o `factory-shipper`.” Recorded as advance delivery authorization and acceptance-gate waiver for this bounded change, limited to the native lifecycle, consolidation/archive, primary commit/normal push and the final `factory-shipper` invocation. No merge, tag, release, deploy, force-push or history rewrite is authorized.
- Problem and value: PentaPRO already supports autonomous implementation between verified gates, but its skills do not state the sprint model explicitly. When the developer invokes the factory for a requested outcome, one request should begin with focused discovery, continue autonomously through specification, implementation, verification, review and delivery preparation, stop only for critical blockers, and preserve the result for human evaluation. A correction request after human evaluation begins a linked new sprint rather than silently reopening an evaluated result. The requested six-task Pro5 convergence plan must also be saved without starting that later implementation.
- Scope and non-goals:
  - Define the sprint model in the owning workflow skills/references/templates (`software-factory`, `penta-pro`, `software-delivery`) while preserving `setup-pentapro` as separate initial preparation.
  - Keep sprint state and evidence in the existing five PentaPRO pillars/change records and existing run records; no sixth dimension, new orchestrator skill or parallel state store.
  - Update change authoring templates, setup project guidance, current developer guides, README catalog references, package/skill version metadata, plugin bundle history and authored evaluation cases.
  - Save the six-task Pro5 convergence plan in `docs/pentapro-unified-development-plan.md`; do not implement those tasks in this change.
  - Non-goals: no Rust/Pro5 CLI, Cargo, parity-ledger, schema or runtime-helper changes; no script migration or deletion; no host global/configuration changes; no change to unrelated skills, archived records or historical evidence.
- Affected IDs: additive `SPR-R1`–`SPR-R7` with scenarios `SC-SPR-1`–`SC-SPR-3`, `SC-SPR-4a`/`SC-SPR-4b`, and `SC-SPR-5`–`SC-SPR-7`, mapped to preserved baseline `REQ-SDD-1`–`REQ-SDD-10` / `SC-SDD-1`–`SC-SDD-10`; existing IDs are not removed, renamed or renumbered.
- Overlapping changes: none active; archive and active changes inspected before choosing this identity.
- Lifecycle: Spec reviewed (`sprint-spec-03` PASS WITH NOTES) → Implementing → Verifying/Reviewing (verify 01/review 01 corrections applied; `sprint-verify-02` PASS; `sprint-review-02` no blocking findings; REV-04R wording correction rechecked deterministically) → Accepted under recorded advance authorization → Consolidating → Archived 2026-12-19.
- Disposition and archive path: completed and archived at `pentapro/changes/archive/2026-12-19_sprint-delivery/`; publication receipts are recorded separately in the run record.
- Records: [product](product.md) · [project](project.md) · [production](production.md) · [proof](proof.md) · [process](process.md).
- Next action: deliver through `factory-shipper` under recorded authority, observe remote CI, and complete bounded receipt closeout.
