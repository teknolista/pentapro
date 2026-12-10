# PRODUCT — Engine development skill

## Purpose

Give the collection an owner for PentaPRO Engine work so agents use the Engine's parity, test, evidence and release rules instead of generic Rust habits.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| CSE-1 | A `pentapro-engine` skill exists with a precise activation description covering Engine source, tests, parity ledger, platform portability and release tooling. | Given an Engine task, when an agent selects skills by outcome, then `pentapro-engine` is selected and `software-factory`/`peer-review` remain the lifecycle and review owners. |
| CSE-2 | The skill states the parity rules: one ledger row per surface, pinned registry hash, strict gate, no invented rows or extra CLI surface. | Given a new Engine flag or surface, when the agent follows the skill, then it checks the pinned oracle before adding a divergence. |
| CSE-3 | The skill states the platform test rules: declare every `[[test]]`, lint the Windows target for `cfg(windows)` files, and never cite an unexecuted journey. | Given a new integration test under `test/`, when the agent finishes, then the target is declared and the matching platform lint runs. |
| CSE-4 | The skill names the evidence tooling and commands for performance, advisories, release artifacts and capability artifacts. | Given a release-readiness task, when the agent follows the skill, then it regenerates evidence from the final build instead of reusing a pre-change artifact. |
| CSE-5 | The plugin inventory, generated metadata, README catalog and installed collection include the new skill exactly once. | Given the collection checkout, when validation runs, then plugin metadata, catalog, version checks and script inventory pass. |

## Acceptance criteria

1. `python3 scripts/package_plugin.py --check` (or the repository equivalent) reports no stale metadata.
2. `bash scripts/verify.sh` exits 0 with the new skill counted.
3. `.agents/skills/pentapro-engine/SKILL.md` exists in the project installation.
4. No existing skill content changes.

## Limits

The skill documents process; it does not replace the change contract, the independent review gate or the release authority.
