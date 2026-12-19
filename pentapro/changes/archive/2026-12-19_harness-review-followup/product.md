# PRODUCT — Harness review follow-up

## Purpose

Keep the reusable PentaPRO collection, its factory harness and its documentation internally consistent and trustworthy after the delivered Pro5 rename and collection review, so a developer can rely on the installed collection while developing the Pro5 engine.

## Preserved baseline

No product behavior changes. Pro5/`pro5`, skill `pentapro-engine`, project/plugin `pentapro`, `pentapro/` specification paths, `.pentapro*` state paths, `PENTAPRO_*` variables, the OpenSpec 2.4.1 shim and all historical records remain as delivered.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| HRF-R1 | **Workflow pin accuracy.** Every pinned `actions/checkout` comment names the revision actually identified by its commit SHA (the other action pins are audited and already correct). | The `actions/checkout` SHA `3d3c42e5…` is labeled `v7.0.1` in both workflows; no action version changes. |
| HRF-R2 | **Lessons schema boundary.** Every entry after the documented legacy boundary at check time satisfies the current lesson schema without rewriting frozen legacy entries. | A filtered `pro5 lessons check` JSON result reports zero findings for entries after `LL-030` (currently `LL-031` onward, including any entry added by this change); `LL-001`–`LL-030` remain untouched and the boundary note still explains their informational findings. |
| HRF-R3 | **Inventory accuracy.** The script inventory names the actual direct test owner for each in-scope helper. | `evals/check_receipts.py` cites `scripts/tests/test_receipt_oracle.py`; `scripts/eval_isolation.py` cites `scripts/tests/test_eval_isolation.py`; the manifest carries the specified test-status strings; `check_script_inventory.py` still classifies all 67 files. |
| HRF-R4 | **Review index synchronization.** The review-history index points to the recent maintenance reviews instead of stopping at I19. | `docs/reviews.md` lists `collection-harness-review`, `pro5-cli-rename`, `collection-review-2026-12-18` and `collection-final-review` with resolvable links; this follow-up is added at closure when its reports exist; `validate_collection.py` reports zero issues. |
| HRF-R5 | **Installed collection and delivery.** Confirm the local PentaPRO installation matches canonical source and deliver the reviewed change through the factory process. | `diff -rq -x __pycache__` is empty for `skills` vs `.agents/skills` and `plugin` vs `.agents/plugin`, 18/18 profiles current, `scripts/verify.sh` and Cargo gates green, change archived, one reviewed primary commit pushed to `origin/main` by `factory-shipper` plus the bounded receipt-only closeout commit, and hosted CI observed afterward. |

## Acceptance boundaries

- Verification is local Linux plus collection checks; no native Windows/macOS runtime or host/model trial is claimed.
- The invalid I18 event history is reported as a preserved historical gap; it is not repaired by inventing a missing event.
- No new skill or package is introduced; script-inventory corrections are in scope.
