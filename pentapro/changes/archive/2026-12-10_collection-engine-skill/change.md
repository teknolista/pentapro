# Change: collection-engine-skill

- Status: **Accepted and archived (2026-12-10).** The developer asked for the project-installed PentaPRO collection to be updated so the collection itself supports developing the PentaPRO Engine.
- Increment: collection maintenance (not an Engine increment).
- Baseline: PentaPRO plugin `3.5.0` with 26 skills; accepted Engine increments I1–I10 remain authoritative for Engine behavior.
- Authority: the 2026-12-10 developer instruction authorized adding skills, agents and related assets to the project-installed collection.
- Problem and value: the collection ships generic engineering skills and six factory roles, but no skill owns the Engine's specific invariants (parity ledger, declared test targets, platform-gated lint, release evidence). Contributors rediscover them from run records.
- Outcome target: a maintained `pentapro-engine` skill that routes Engine work correctly, registered in the plugin metadata and catalog, exported into the project-installed collection, with collection validation green.
- Scope: `skills/pentapro-engine/` (SKILL.md, reference, LICENSE), `plugin.json` inventory and version, generated plugin metadata, README catalog, and the local `.agents/skills/` installation.
- Non-goals: no new Engine command or behavior, no change to existing skills, no host configuration change, no plugin publication or registry upload.
- Final evidence: collection validators, plugin metadata check, script inventory, and a smoke that the installed skill is discoverable.
- Next action: **None.** The skill is registered, exported and installed; delivery is commit `74269eb9f3eb08d7846ee64286a986bf3f75f0a4` and collection CI is green.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md).
