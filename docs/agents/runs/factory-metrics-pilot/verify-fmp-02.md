# Delta Verification — `factory-metrics-pilot` (`fmp-verify-02`)

- **Run / task / invocation:** `factory-metrics-pilot` / `FMP-T3` / `fmp-verify-02`
- **Role:** `factory-verifier` (read-only; no project/Git/mirror/record changes)
- **Verdict:** **PASS WITH NOTES** — 0 blocking findings
- **Baseline:** `HEAD` `0f8a4690cfb65e1f73582cf8f349c0925c4e29ed` + corrected uncommitted working tree
- **Scope hashes exercised (unchanged before/after):** `source` `f145787eeaa161e7e8bf0ff1376b0e8364d197cd014a2062a2feb124a21aabbb`, `change` `90846f03748de562b34a7f33600143becee18781c15837d1b20595b42e6557f6`, `all` `949c3a8df9b41fab9a4f3e40d44ca7b568df3296839732921d4c010345f29d7e`, `head` `0f8a4690…`
- **Host/metadata:** Linux; observed provider `opencode-go`, model `deepseek-v4.1-flash`; effort/usage unknown; `pro5` `1.1.0`.

## Findings resolution

| Finding | Result | Evidence |
| --- | --- | --- |
| B-01 baseline count/timing error | **Resolved** | `pilot-baseline.md` separates invocation_count 7/8/6 from event lines 28/28/24; timing/usage column lists 7/7 durations 190–1253, 8/8 54–1901, 6/6 95–853, usage null all, project wall time null; summary corrected; fresh summaries/hashes match; no-efficiency-claim retained. |
| N-01 identifier precision | **Resolved** | `retrospective.md` states leading lowercase ASCII letter/≤64 for metric_id (underscore/hyphen) and metric (underscore only); contracts and tests aligned. |
| N-02 stronger schema controls | **Resolved** | `test_instruction_ownership.py` checks details scalar/≤16/≤8192, calendar timestamps via `fromisoformat`, negative controls for metric_id/run_id/role/phase/metric/source/unit/recorded_at/value/details and placeholder note; 10 tests pass. |
| N-03 reported mapping | **Resolved** | guidance/scenario/contracts map `reported` to host/CI/developer-supplied values; no stale host/CI-only wording. |
| N-04 post-review metrics/LL-081 | **Resolved** | 6 records incl. fmp-005 verification_review_invocations=2 and fmp-006 blocking_findings=1 appended after reports; summarize records 6, 5 numeric groups, unknown_count 1, coverage partial; LL-081 accurate. |
| N-05 README grammar | **Resolved** | README:1129 comma/conjunction fixed. |
| summarize placeholder note | **Resolved** | retrospective/product/project note `numeric_count: 0` `sum: 0` placeholder is not observed. |

## Commands and outcomes

- Rust: `cargo fmt --all --check` clean; clippy clean; `cargo test --locked` **33 groups / 1179 passed / 0 failed**; strict parity 10/10; Windows-target check/clippy clean.
- Python: full `scripts/tests` **251 tests OK, 14 skipped**; focused ownership 10 OK; Node 27+4; `package_plugin.py --check`; inventory 55; eval cases 20; journey PASS; host 18/18 (3 customized); lessons 12/0; `pro5 validate` valid; `run check-records` active 5 tasks 0 findings; `metrics summarize` records 6/unknown 1/partial; `audit report` read-only; baseline summaries/hashes match; `git diff HEAD --check` clean; untracked whitespace only preserved developer docs (`4d12eb61…`, `968c0b72…`).
- `validate_collection.py` exit 1 with only 6 expected future archive links; `verify.sh` stops there as expected.

## Remaining non-blocking items

1. Six expected closure-pending archive links (resolved by T4 archive move); proof planned status pending T4 update.
2. Run record remains v2/CONTRACT with stale snapshot/`fmp-spec` gate after contract/precision edits; orchestrator must reconcile/save record at T4 (lifecycle bookkeeping, not implementation defect).
3. T4/T5 acceptance, archive, shipper publication, closeout, mirror/local Pro5 refresh pending; persist this report expected.

## Coverage gaps and limits

Delta checks ran read-only on corrected working tree; no hosted CI/pushed revision, native macOS/Windows runtime, model/host trials, archive/publication/closeout or mirror/local refresh executed here.

## PDSA summary

- **Plan:** Independently verify B-01/N-01..N-05 and placeholder note corrections with affected checks.
- **Do:** Inspected corrected baseline/guidance/tests/contracts/metrics/reports; reran Rust/Python/Node/metadata/inventory/eval/host/lessons/Pro5/baseline commands and scope hashes.
- **Study:** All corrections confirmed; baseline/metrics accurate; no new implementation defect; only expected T4/T5 lifecycle actions remain.
- **Act:** PASS WITH NOTES (0 blocking); persist report and proceed to T4/T5.
