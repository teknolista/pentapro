# PRODUCT — Harness review second pass

## Purpose

Keep the PentaPRO collection's maintenance documentation, lessons and review history synchronized so a developer can trace the latest accepted work and the factory's recorded decisions without ambiguity.

## Preserved baseline

No product behavior changes. Pro5/`pro5`, skill `pentapro-engine`, project/plugin `pentapro`, `pentapro/` specification paths, `.pentapro*` state paths, `PENTAPRO_*` variables, OpenSpec 2.4.1 shim and all historical records remain as delivered at `41ce17b`.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| HR2-R1 | **Current-schema lessons recorded.** The reusable lessons from the second-pass review (acceptance-gate practice; link-inert proof snippets) are persisted in the current lesson schema without rewriting frozen entries. | `docs/agents/lessons-learned.md` gains `LL-053` and `LL-054` with every current field; `pro5 lessons check` reports zero post-`LL-030` findings and every finding joins an entry; the pre-change lessons bytes are a prefix of the new file. |
| HR2-R2 | **README maintenance pointer current.** The README's maintenance reference points readers to the current 2026-12-19 maintenance reviews already indexed in `docs/reviews.md`. | `README.md` names the collection harness review and its follow-up as the latest maintenance reviews with resolvable links; no unrelated README content changes. |
| HR2-R3 | **Review index and delivery.** The second-pass review is indexed and the change is verified, archived and delivered under the recorded authorization. | `docs/reviews.md` contains this run's entry linking its verification/review reports once they exist; `scripts/verify.sh` and Cargo gates green; installed collection still synchronized (18/18 profiles current); change archived; `factory-shipper` publishes to `origin/main`; hosted CI observed afterward. |
| HR2-R4 | **This run records its acceptance gate.** The run record represents the developer's advance authorization as a gate before SHIP/DONE, so this change does not repeat the gap it documents. | `docs/agents/runs/harness-review-second-pass/run.json` has a passed gate `hr2-accept` (kind `review`, required, basis `all`, snapshot matching its basis) with evidence quoting the 2026-12-19 developer request and a reason noting the advance-delivery waiver; `run_state.py check` passes before SHIP/DONE. |

## Acceptance boundaries

- Verification is local Linux plus collection checks; no native Windows/macOS runtime or host/model trial is claimed.
- The completed `harness-review-followup` run record and archived changes are not modified; the missing gate is recorded as a lesson, not repaired retroactively.
- No new skill or package is introduced; script-inventory metadata is unchanged.
