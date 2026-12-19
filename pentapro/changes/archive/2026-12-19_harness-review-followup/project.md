# PROJECT — Harness review follow-up

## Findings and design

- **Workflow pin label drift:** `.github/workflows/engine.yml` repeats `# v7.1.0` for `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1`, but the GitHub tag API resolves that SHA to `v7.0.1`, which `validate.yml` already states. Correct only the comments so a maintainer does not audit against the wrong release.
- **Post-boundary lessons incomplete:** the lessons record documents a 2026-12-11 boundary freezing `LL-001`–`LL-030`, with `LL-031` onward required to carry every current field. `LL-036`–`LL-038` (2026-12-15) omit `Status` and `Next verification or supersession reference`, producing six findings in `pro5 lessons check` inside the non-legacy zone. Append the missing fields with honest, evidence-based values; do not rewrite their prose or the legacy entries.
- **Inventory understates test coverage:** `docs/reference/factory-script-inventory.md` says `evals/check_receipts.py` is only indirectly covered and cites only `test_run_skill_evals.py` for `scripts/eval_isolation.py`. Direct owners exist: `scripts/tests/test_receipt_oracle.py` imports the oracle and tests its pure contract functions, and `scripts/tests/test_eval_isolation.py` is explicitly a dedicated unit suite for the isolation helper. Correct both rows and set the manifest `test_status` exactly to `direct: scripts/tests/test_receipt_oracle.py; isolated grading via scripts/tests/test_run_skill_evals.py` for check_receipts and `direct: scripts/tests/test_eval_isolation.py; containment controls in scripts/tests/test_run_skill_evals.py` for eval_isolation (asserted by grep in proof).
- **Review index behind:** `docs/reviews.md` is the dated review entry point but stops at I19. Add `collection-harness-review`, `pro5-cli-rename`, `collection-review-2026-12-18` and `collection-final-review`, linking each run record or its final report; add this follow-up at closure once its verification/review reports exist.
- **Historical I18 event gap (report only):** `run_events.py summary` rejects `engine-i18-network-telemetry` events because implementer attempt `1` appears after attempt `2` for the shared task `i18-t7-verify-review`. The invocation history is append-only accepted evidence; a fabricated missing event would violate the contract. Preserve it, record the limit in this change's proof and report, and use monotonic attempts in the new run.
- **No source/runtime change:** no Rust, Cargo, parity ledger, dependency or workflow job changes.

## Risks and mitigations

- Editing lessons risks touching frozen history: the orchestrator alone writes the record; change only the post-boundary entries, appending the two required fields, and add new entries in the current schema.
- Inventory wording must stay consistent with the machine-readable manifest: update both in the same change and rerun `check_script_inventory.py`.
- Review-index links must resolve: run `validate_collection.py` after the edit.
- Do not attribute pre-existing user edits to this change: inspect `git status` before and after.

## Evidence available for reuse

- Pinned oracle `/tmp/opencode/openspec-2.4.1` at commit `288182470c89874d098609396b98ce129ff4d4ab`, clean and built, permits non-destructive replay checks:
  - `capture_integrations_assets.py --out /tmp/...` regenerated 30 assets byte-identical to `src/compat/integrations/assets`;
  - `generate_completion_registry.mjs --oracle … --check` matched the embedded registry;
  - `generate-i3-fuzz.mjs` replay was byte-identical (`7d6aa9ac…`) to `test/fixtures/i3-validator-fuzz.json`.
- These are recorded in proof as executed evidence; they are not new automated coverage.
