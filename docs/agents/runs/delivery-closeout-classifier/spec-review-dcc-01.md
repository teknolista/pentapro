# Specification Review — `delivery-closeout-classifier` (`dcc-spec-01`)

- **Run / task / invocation:** `delivery-closeout-classifier` / `DCC-T1` / `dcc-spec-01`
- **Role:** `factory-spec` (read-only; no files modified)
- **Reviewed baseline:** `HEAD` = `d32fe980574a2f3bb5bda44288ccb5ac679ec219`
- **Reviewed contract snapshot** (`./target/debug/pro5 run scope --project . --json`):
  - **`change` hash:** `6805cfd7aa1baf117316ca61b56a0e5329b403b2aea6522ee29bad80876d4eec`
  - `source`: `2fdf1a62a1a818c0f9ffd07cacf45a5ef78451b4e1732284ccf52b9613a6970f`
  - `all`: `15c8ab05505deb18a5f6342457c05703ed5e183b27cda7c0f73951686e7896a9`
- **Verdict:** **READY WITH NOTES**
- **Blocking findings:** **None**

## Evidence verified

- **Real defect reproduced on baseline.** `git diff-tree` for `d32fe98` shows only `M docs/agents/runs/factory-sync-release/run.json`. The target `events.jsonl` (`d32fe98:docs/agents/runs/factory-sync-release/events.jsonl:26-28`) has a `factory-shipper` invocation ending in `failed` (valid terminal transition, no successful shipper). Current `./target/debug/pro5 delivery receipt --base 847a65f... --head d32fe98...` reports `mode: receipts`; `--github-output` prints `receipts_only=true`; `--validate` exits 2 with `Missing finished primary shipper invocation`. This confirms the contract's diagnosis and that the proposed eligibility rule maps the real history to `mode: full`.
- **Contract structure valid.** `./target/debug/pro5 validate delivery-closeout-classifier --json` → `valid: true`, no diagnostics.
- **Baseline sync facts checked.** Current versions are Software Factory `1.9.0` / bundle `3.10.0`; README, plugin-distribution and instruction-ownership tests match; `package_plugin.py --check`, `validate_collection.py` (`27 version checks, 0 issues`), `check_script_inventory.py` (`55 files`), Node suites (`27 + 4`) and `host check` (`18/18 current`) pass now. Lessons validate 9 entries (`LL-071`–`LL-079`), so adding `LL-080` yields 10/0. The untracked-file whitespace probe fails only on the two unrelated developer documents.
- **Requirement/design consistency.** DCC-R1/R2/R3 map coherently to the design, compatibility constraints (no new flags/fields/formats, read-only, exit 2 preserved), version/doc sync and process authority/write scope. Existing completed-shipper fixtures support the planned positive control.

## Findings

### Blocking

None.

### Non-blocking

- **N-01 — Malformed/unreadable history test is claimed but not planned; requirement wording is broader than the design.** `change.md`, `product.md` and `proof.md` claim malformed/unreadable handling, while `project.md` only specifies an unfinished fixture and the design only reads `events.jsonl` during classification (malformed `run.json` with valid no-shipper history would classify `full`). Suggested correction: make the classifier validate the target `run.json` structurally too (so malformed record stays `receipts` and fails validation), narrow/align the wording, and name a malformed/transition-invalid events fixture asserting `mode: receipts`/`receipts_only=true` and exit 2 with its specific error.
- **N-02 — Staged/committed target-state read invariant is not exercised by the planned tests.** `project.md` requires reading `events.jsonl` from `git show :<path>` for `--staged` and `git show <head>:<path>` for committed comparisons, never the working tree, but planned tests only use clean states. Add staged cases where dirty working-tree events differ from the index in both directions, plus a committed `--head` case where the working tree differs from the target commit.
- **N-03 — Preserving `event_list`'s `Missing finished primary shipper invocation` message for `--validate` is ambiguous and largely defensive-only.** Valid no-shipper comparisons classify `full` first and fail `--validate` with the full-lane reason; retaining the old text is defensive/internal consistency only. State that explicitly in the design.
- **N-04 — Test plan does not pin the failed-shipper real defect fixture or an events-only diff.** Require a terminal `failed` `factory-shipper` fixture for staged and committed classification (the exact real history shape, proving a finished-but-unsuccessful shipper is not eligible), plus at least one records-only diff that modifies `events.jsonl` only.
- **N-05 — Runs with no `events.jsonl` remain unspecified.** `pro5 run init` creates only `run.json` and some existing runs have no `events.jsonl`. Clarify whether absent event history is intentionally fail-closed (`receipts`, failing validation) or valid empty history (no finished shipper → `full`).

## PDSA summary

- **Plan:** Review all six change files against `HEAD d32fe98`, the real `847a65f..d32fe98` defect, the current Rust classifier/tests and planned docs/version/process evidence.
- **Do:** Read the contract, `src/delivery_receipts.rs`, `src/events.rs`, `test/factory_primitives.rs`, guidance and version owners; ran read-only `pro5 validate`, `run scope`, real `delivery receipt` comparisons, packaging/collection/inventory checks, Node suites, host check, lessons check and whitespace probes.
- **Study:** Requirements are feasible and the design fixes the reproduced defect without format/CLI changes. Baseline counts/version claims check out. No blocking contradictions; five non-blocking precision/test-coverage notes identified (N-01..N-05 applied in the contract bookkeeping batch and implementation test plan).
- **Act:** Proceed as **READY WITH NOTES**; apply N-01..N-05 during contract bookkeeping and implementation. No further spec round required. No files modified by this review.
