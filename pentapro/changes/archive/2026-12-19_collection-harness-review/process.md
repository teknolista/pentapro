# PROCESS — Collection, harness and script coverage review

## Authority and baseline

- Developer request (2026-12-19): review the latest changes, all skills/agents/subagents/harness, script coverage and all project documentation/artifacts; make corrections; refresh the project-local installed PentaPRO collection; invoke `factory-shipper` at the end. This explicit instruction to correct findings and invoke the shipper at the end is recorded as advance delivery authorization/acceptance-gate waiver for this bounded maintenance change; final report still presents the result and limits. No merge/tag/release/deploy/force-push/amend is authorized.
- Baseline `main` `eed9bb62abd5adccd9ece5bcd6dbf64aa85c6b22` clean; archived Pro5 change remains frozen.
- Preserve user customizations in installed host profiles and all historical evidence.

## Tasks

- [x] RVW-T1 — Record six active-change records and run record; complete independent spec review (`rvw-spec-01`/`rvw-spec-02` FAIL corrected; `rvw-spec-03` PASS WITH NOTES, 0 blocking).
- [x] RVW-T2 — Add generator tests and inventory/doc updates; extend existing `test_agent_profiles.py` for exact tracked `.github/agents` set/no-skip/extra rejection (do not duplicate its existing coverage).
- [x] RVW-T3 — Update root AGENTS orientation, README/docs index/plugin distribution/lessons/current process evidence.
- [x] RVW-T4 — Run `bash scripts/verify.sh`, focused/self tests, metadata/link checks, Cargo baseline checks as proportionate; capture evidence.
- [x] RVW-T5 — Sync ignored `.agents/skills`, `.agents/plugin`, `.opencode/agents`, `.agents/agents` from canonical source preserving exact OpenCode metadata; check profiles 18/18 current and tracked `.github/agents` canonical.
- [x] RVW-T6 — Independent verifier/reviewer (`rvw-verify-01` PASS WITH NOTES, `rvw-review-01` changes requested F1–F4 corrected, `rvw-review-02` PASS WITH NOTES; 0 blocking); recorded developer advance-delivery authorization/waiver; baseline proof/process/operations reconciled; archived at `pentapro/changes/archive/2026-12-19_collection-harness-review/`; `factory-shipper` delivery and receipt closeout follow under the same authorization.

## Write scope

- `scripts/tests/test_script_generators.py` (new), `scripts/tests/test_agent_profiles.py`, `docs/script-inventory-manifest.json`, `docs/reference/factory-script-inventory.md`
- `AGENTS.md`, `README.md`, `docs/README.md`, `docs/reference/plugin-distribution.md`, `docs/agents/lessons-learned.md`, `docs/pentapro-unified-development-plan.md`, and current `pentapro/` baseline/process/proof records within closure rules
- `pentapro/changes/collection-harness-review/*`, `docs/agents/runs/collection-harness-review/*`, archive move
- Ignored local installation: `.agents/skills/`, `.agents/plugin/`, `.opencode/agents/`, `.agents/agents/` workflow bodies (preserve exact local metadata values in three `.opencode` files); tracked canonical collection source: `.github/agents/*.agent.md` (no local custom edits).
- No Rust source/Cargo/CI workflow/parity-ledger changes.

## Review/resumption

- Spec gate before implementation; independent verify/review before acceptance/archive; ship only under granted request; update run record and events via orchestrator. No blockers expected; stop on conflicting edits or failed required checks.
