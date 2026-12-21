# Lessons triage — 2026-12-11

Review of the 33 entries present at review time (`LL-001`–`LL-033`) in [lessons-learned.md](lessons-learned.md) (the original record is preserved in [lessons-learned-archive-2026-12-21.md](lessons-learned-archive-2026-12-21.md); the living record was reset on 2026-12-21) for validity and implementability. `LL-034` (coupled test-timing constants) and `LL-035` (five-pillar consolidation) were persisted after this review and are not part of the matrix. Read-only against the code and artifacts listed; no historical entry was rewritten. The legacy boundary (`LL-001`–`LL-030`) remains frozen, and the four actionable preventions were implemented in this maintenance.

## Method

For each entry: re-read the trigger, evidence and prevention against the current tree; classify whether it still holds; identify the artifact type that would implement it (instruction, check, test, process guidance); locate the implementing artifact or record why it stays guidance; and assign a disposition. "Covered" means an existing automated or contractual control implements the prevention; "guidance" means no automation is proportionate and the entry stays as process advice.

## Summary

| Disposition | Count |
| --- | --- |
| Implemented in this maintenance | 4 (`LL-018`, `LL-026`, `LL-030`, `LL-033`) |
| Covered by an existing control | 22 |
| Process guidance only | 6 |
| Superseded / retired | 1 (`LL-012`) |

Validity: 29 hold, 3 hold with a narrowed scope (`LL-008`, `LL-023`, `LL-029`), 1 superseded (`LL-012`). No entry was found to be demonstrably wrong.

## Matrix

| ID | Validity | Type | Implementation / evidence | Disposition |
| --- | --- | --- | --- | --- |
| LL-001 | Holds | Check | `command_evidence.py` separates spawn failures from helper exits; `test_command_evidence.py` | Covered |
| LL-002 | Holds | Instruction | Ownership and caller-inventory rule in `agent-instructions`; review practice | Guidance |
| LL-003 | Holds | Contract/check | `closure.md` separates disposition from links; `run_state.py` gates vs `validate_collection.py` | Covered |
| LL-004 | Holds | Test | `test_setup_pentapro_template.py` insertion controls | Covered |
| LL-005 | Holds | Check | `package_plugin.py --check`, `test_package_plugin.py`, `test_clean_checkout_paths.py` | Covered |
| LL-006 | Holds | Check | `check_agent_profiles.py`, `test_agent_profiles.py` (bodies plus package bytes) | Covered |
| LL-007 | Holds | Check | `validate_collection.py` owner/link checks; `test_instruction_ownership.py` | Covered |
| LL-008 | Holds (narrowed) | Test | `test_command_evidence.py` timeout/descendant cases; Windows journeys now execute in CI | Covered |
| LL-009 | Holds | Test | Safe-join/canonicalization regression tests in closeout and setup | Covered |
| LL-010 | Holds | Test | `test/differential.py` corpus practice; preflight test | Covered |
| LL-011 | Holds | Test | `test_differential_preflight.py` identity/dirty-ref refusals | Covered |
| LL-012 | Superseded | — | Host/model metadata is now observable (`host inventory\|diagnose`, event model fields), so the dispatch gate no longer depends on unavailable metadata | Retired |
| LL-013 | Holds | Process | Whitespace policy for authored Markdown; `git diff --check` is advisory there | Guidance |
| LL-014 | Holds | Process | Keep token-sweep lists in the change record | Guidance |
| LL-015 | Holds | Check | `run_state.py` scope hashes; docs-only reuse practice | Covered |
| LL-016 | Holds | Check | `capability_matrix.py` artifact/ancestry check; `test_capability_matrix.py` | Covered |
| LL-017 | Holds | Test | Regression practice: negative test in the exact trigger state | Guidance |
| LL-018 | Holds | Instruction | Added to `docs/agents/continuous-improvement.md` (derive counts from final output) | Implemented now |
| LL-019 | Holds | Contract | Exception inventory used in the I12 contract; keep at the spec gate | Guidance |
| LL-020 | Holds | Check | Parity ledger schema and ancestry checks; strict parity gate | Covered |
| LL-021 | Holds | Test | I7/I12 lock, journal, backup and crash matrices | Covered |
| LL-022 | Holds | Check | `validate_collection.py`, `run_state.py`, post-edit sweeps | Covered |
| LL-023 | Holds (narrowed) | Process | `platform.rs` boundary; native runners now executed by CI | Covered |
| LL-024 | Holds | Process | Do not widen documented grammar for a fixture | Guidance |
| LL-025 | Holds | Check | Strict parity gate fails on honest gaps | Covered |
| LL-026 | Holds | Test | New `scripts/tests/test_capture_integrations_assets.py` (help and refusal); inventory updated | Implemented now |
| LL-027 | Holds | Check | `run_state.py` gate/source binding; round-6/7 rebinding in I12 | Covered |
| LL-028 | Holds | Test | `test/windows_journeys.rs` keeps delay 30 s > timeout 20 s with a 20 s readiness deadline and a 60 s post-termination wait (2× the delay) | Covered |
| LL-029 | Holds (narrowed) | Check | CI executes macOS/Windows; cross-target checks stay buildability-only | Covered |
| LL-030 | Holds | Instruction | Added to `references/roles.md`: shipper packet includes this invocation's dispatch events | Implemented now |
| LL-031 | Holds | Test | I12 closeout crash matrices assert stage × direction × property | Covered |
| LL-032 | Holds | Test | Setup refusal tests assert journal `failed` plus bytes/mode | Covered |
| LL-033 | Holds | Instruction | Added to `SKILL.md` step 6: persist reviewed lessons before acceptance; stays `in test` until the next increment verifies | Implemented now |

## What changed in this maintenance

- `docs/agents/continuous-improvement.md`: derive counts/versions/hashes from the final command output and re-read the evidence before delivery (`LL-018`).
- `scripts/tests/test_capture_integrations_assets.py`: CLI help and missing-oracle refusal controls; script inventory updated (`LL-026`).
- `skills/software-factory/references/roles.md`: the shipper packet names `run.json` and `events.jsonl`, including this invocation's dispatch events (`LL-030`).
- `skills/software-factory/SKILL.md`: persist reviewed long-lived lessons before presenting acceptance (`LL-033`).
- `LL-012` retired because its premise (unavailable host/model metadata) no longer holds.

## Limits

"Covered" is an artifact-level judgment that the control exists and targets the prevention; it is not mutation testing or proof that the control cannot regress. Process-guidance entries remain unautomated by choice. `LL-033` stays `in test` until a following increment confirms the checkpoint. Legacy entries keep their original prose; this review does not rewrite or renumber history.
