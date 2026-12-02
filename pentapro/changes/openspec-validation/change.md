# Change: openspec-validation

- Status: Implemented candidate. The reviewed contract is implemented and its evidence is recorded; independent gate status and snapshot binding are authoritative in `run.json`. Developer result acceptance has not been granted.
- Baseline: accepted I2 [reader](../archive/2026-11-27_openspec-reading/change.md); primary commit `81ba7e454d41ba40be9ce2f24038f719c04ef617` and delivery receipt `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`.
- Authority: developer requested full Engine development and continued increments after I2 acceptance. This authorizes specification and dependent implementation after its review. Developer result acceptance remains required before consolidation, archive, commit and normal push; merge, deployment and release need separate authority.
- Outcome: an offline, read-only, explicitly typed single-main-spec validator compatible with the selected OpenSpec baseline, including strict warnings, reports and diagnostics.
- Reference: OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, MIT; [initial recovery](research.md). The evidence is preliminary, not an exhaustive executable parity demonstration.
- Scope: one command family in a staged delivery. Other OpenSpec features and deterministic factory automation stay in the full product roadmap. Native `pentapro validate`, skills, agents, plugin packaging and unrelated repository work must continue unchanged.
- Consumers/data: interactive humans, shell automation and agents reading existing `openspec/` project files. No writes, migration, subprocesses, model calls or network in this command.
- Next: final independent spec-confirmation, verification and review gates for the current snapshot, then developer result acceptance. After acceptance: reconcile final wording, archive, commit and normal push under the granted scope; merge, release and deployment need separate authority. Final disposition and archive path: Pending; gate status and snapshot binding are authoritative in `run.json`.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md).
