# Specification review `ffa-spec-01` — NOT READY

- **Invocation:** `ffa-spec-01` (`FFA-T1`, attempt 1, run `factory-final-audit`)
- **Context:** `fresh assignment`; observed session/agent ID `ses_d568dd498ffe0KsNyCK096TvKf` (matches `ffa-spec-01-dispatched`); host/model `opencode-go` / `deepseek-v4.1-flash`; effort/usage unavailable.
- **Exercised snapshot:** contract change hash `3eacc630ba0679dc9705d96b49723b30de94d3ebd4d24d9cf256f7a7fc434cef`; source `c8935c4e3570fe9cf101ef484bc2f2d0e1dab301cbd12174439c3d7121c6f46b`; all `2f23de7c39aed76b613f728533d7d5b521b7b91a99f67f5bed9b66c963f7f30d`; HEAD `fee1803a55a7d33076ecaa4b2bf462ee8b2439cf`; run record v2, state `CONTRACT`.
- **Verdict:** **NOT READY** — 3 blocking and 5 non-blocking findings. No tracked files, Git index or shared records were modified by this read-only review.

## Blocking findings

1. **B-01 — Stale README premise and no-op fix requirement.** The contract claimed the "Stale Pro5 state" bullet still omitted `.pentapro-tx-*.tmp`/`.pentapro/`, but baseline `README.md:1133` already names all four paths (blame `bca34fb`). Only the separate interrupted-operation paragraph at `README.md:33` remains partial and is not that bullet. Correction: remove the false "omits"/"fix" premise, require preserving and regression-asserting the existing bullet, and name the line-33 paragraph explicitly if that is the intended doc change.
2. **B-02 — Stale CI acceptance fact; CI has completed successfully.** The contract required recording macOS/overall as pending from the prior `18:08:42Z` observation. A read-only query at `2026-12-24T19:09:58Z` showed `Validate skill collection` run `51639782132` (commit `bca34fbf…`) completed/success at `18:03:35Z`, and `Validate Pro5` run `51639782247` (commit `bca34fbf…`) completed/success at `18:19:58Z` with `rust`, `windows` and `macos` all completed/success. Correction: record latest observed run IDs/status/time; label the earlier pending observation historical; remove overall-pending as a current acceptance requirement.
3. **B-03 — Acceptance command omits mandatory `--run-id` for `pro5 run check-records`.** Bare `pro5 run check-records --project . --json` exits 2 (`--run-id required`); with `--run-id factory-final-audit` it exits 0. Correction: use the exact active and archived command forms in acceptance/proof records and record per-command exit status.

## Non-blocking findings

1. **N-01 — Exact Pro5 metrics and audit-report commands not specified.** Name `pro5 metrics record --project . --run factory-final-audit --input <tmp.json> --json`, `pro5 metrics summarize --project . --run factory-final-audit --json`, `pro5 audit report --run factory-final-audit --root . --json` and optionally prior-run `pro5 audit report --run factory-followup-review --root . --json` (note `audit report` takes `--run`/`--root`, not `--project`).
2. **N-02 — Path typo.** `project.md:21` said `eval/check_mcp_sdk.py`; actual path is `evals/check_mcp_sdk.py`.
3. **N-03 — PTY failure causality unproven.** The `test/i17.rs:4898` failure was observed while another role was active; isolated/full reruns passed, but the underlying race/cause is unconfirmed. Qualify the contract, audit report and LL-097 accordingly.
4. **N-04 — Separate closure-report provenance from post-closure facts.** `verify-ffr-02.md`/`review-ffr-02.md` cover the archived closure snapshot (`c8935c4e…`, PASS WITH NOTES / NO BLOCKING FINDINGS), while primary `bca34fbf…`, receipt closeout `fee1803a…`, local refresh/hashes and CI observations are owned by the follow-up run record/events/operations and external Git/CI. State these separately.
5. **N-05 — "Mirrors diffs clean" ambiguous.** `.opencode/agents` necessarily differs from canonical by three preserved `model:` overrides. Say skills/plugin/agents mirrors match canonical source, `.opencode/agents` differs only by those three expected overrides, and host check reports 18/18 current with 3 metadata customizations.

## Verified claims and coverage limits

Supported baseline facts: 48 archive directories; 27 skills; 25 lessons ending at `LL-095`; 59 manifest entries/59 inventory rows; `check_script_inventory.py` exit 0; `package_plugin.py --check` exit 0; `validate_collection.py` 1257 Markdown/3300 links/27 versions/0 issues; focused ownership tests 14 OK. Closure reports lack post-closure facts; follow-up events lines 1–2 show `15:00:00Z` request vs `17:15:44Z` dispatch; `docs/agents/runs/README.md` lacks the timestamp-gap exception; README line 1133 already covers the four state paths; `test_instruction_ownership.py` remains largely phrase-based. Version owners (`3.11.3`/`1.9.6`) are complete; `plugin/catalog.json` is versionless; Pro5 source `1.1.2` and tags `v1.0.0-test.1`/`v1.1.0` match. Ordering remains consistent when metric cutoff/coverage and exact commands are explicit.

Read-only specification review; no implementation edits, full verify/Cargo/parity gates, publication, install, host/model trials or external effect tests were executed. Script coverage was verified at inventory/test-reference level, not by executing every referenced test or measuring line coverage. CI status was observed read-only at `2026-12-24T19:09:58Z`; later state is unverified.

**PDSA:** Plan — review the six-file contract against baseline, current files/run evidence, CLI help and CI. Do — inspected records/docs/scripts/tests and ran read-only Pro5, validator, inventory, package, lessons, host, archive, commit, receipt and CI checks. Study — scope/counts/metadata/lifecycle supported, but README residual premise, CI status and one acceptance command were stale/invalid. Act — NOT READY with corrections; no edits.

**Lesson candidate:** Re-check alleged residuals, external status and exact CLI help before freezing a contract; record observation timestamps/run IDs and probe mandatory options with minimal read-only commands. Not persisted in this review.
