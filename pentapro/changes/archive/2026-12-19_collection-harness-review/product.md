# PRODUCT — Collection, harness and script coverage review

## Purpose

Verify the delivered Pro5 rename and the reusable PentaPRO collection/process/harness are synchronized, tested and ready for a developer to use the project-local PentaPRO collection while developing the Pro5 Rust engine.

## Preserved baseline

No product behavior changes. Pro5/`pro5`, skill `pentapro-engine`, project/plugin `pentapro`, PentaPRO brand, `pentapro/` specification paths, `.pentapro*` state paths, `PENTAPRO_*` variables, OpenSpec 2.4.1 shim behavior and historical records remain as delivered. The only new executable behavior is test-only coverage of maintenance generators and a test enforcing tracked profile synchronization.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| RVW-R1 | **Pro5 delivery review.** Confirm the committed Pro5 rename matches its archived contract and green hosted CI; fix any concrete discrepancy found in current docs/artifacts without reopening the frozen change. | Review diff/log/CI and allowed references; README, plugin-distribution history, engine skill/catalog/versions and archived baseline records are consistent; current docs use Pro5/`pro5`, preserved identities remain; CI runs for the shipped commits are green. |
| RVW-R2 | **Harness/profile consistency.** Retain existing `scripts/tests/test_agent_profiles.py` tracked-profile checks and extend coverage for the residual gap: exactly the six tracked `.github/agents/factory-*.agent.md` profiles exist with no extras/skip and match canonical metadata/body; clarify root guidance for Pro5 and project-local installed collection sync, including explicit verification that local OpenCode custom metadata is preserved. | `scripts/tests/test_agent_profiles.py` fails on tracked Copilot metadata/body drift, missing/extra tracked profiles, and does not silently skip github-copilot; `AGENTS.md` explains Pro5 naming and installed collection refresh; `check_agent_profiles.py --project .` reports all 18 installed profiles current with `metadata_customized` true for the three expected OpenCode profiles and identical model values before/after sync. |
| RVW-R3 | **Script coverage audit and generator tests.** Audit every in-scope executable/test entry; add direct tests for `scripts/engine/generate_completion_registry.mjs` and `test/fixtures/generate-i3-fuzz.mjs`; keep accepted oracle-dependent limits documented. | New `scripts/tests/test_script_generators.py` covers missing-oracle refusal, deterministic registry write/`--check`, record identity with a synthetic module, and I3 generator missing-argument/unexpected-revision refusals; inventory manifest/docs list the new test and updated coverage; `check_script_inventory.py` and full suites pass. |
| RVW-R4 | **Documentation/artifact synchronization.** Reconcile stale wording/version labels in current documentation, including README/doc index/plugin distribution/lessons/process evidence and developer orientation; preserve historical snapshots. | `validate_collection.py` reports zero link/anchor/version issues; README/plugin metadata/documents describe current Pro5/3.6.12 state; no current doc claims an obsolete executable or stale version; historical archive/run records stay untouched. |
| RVW-R5 | **Installed collection synchronization and delivery.** Refresh the ignored project-local PentaPRO installation from canonical source after changes and deliver reviewed maintenance changes through the factory flow under the developer's explicit advance authorization and final-shipper instruction. | `.agents/skills/` matches `skills/` and `.agents/plugin/` matches `plugin/`; ignored `.opencode/agents` and `.agents/agents` workflow bodies match templates and the three OpenCode metadata customizations (`model` values) remain exact; tracked `.github/agents` stays canonical; verification/review pass; change archived; `/tmp` artifacts not committed; `factory-shipper` commits and pushes normally with receipt closeout. |

## Acceptance boundaries

- Verification is local Linux plus static/collection checks and CI observation; no native Windows/macOS runtime or host model trial is claimed for this docs/test-only change.
- Oracle-dependent generators are tested through synthetic fixtures for their deterministic logic/refusals, not by rebuilding the pinned OpenSpec oracle; real replay remains a documented manual maintenance operation.
- No new skill, package inventory change, runtime dependency, or release/merge authority is introduced.
