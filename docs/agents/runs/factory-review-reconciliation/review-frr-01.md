# Independent review — frr-review-01

- Invocation: `frr-review-01` (role `factory-reviewer`, fresh read-only context)
- Run: `factory-review-reconciliation` (`record_version 5`)
- Snapshot exercised: full `11be30a9d2e5a4342de7064363ba377a04db922ac03a336bc3624d18d4315f65`; source `82c56cc33bdcb20ee7bea43f0f495254c819788113396baeba027ab16a158859`; change `e3b0c442…`; head `88a0d7f…`.
- Verdict: **NOT READY** — two blocking findings and four non-blocking findings.

## Blocking findings

- **FRR-REV-01 — non-UTF8 child argv loss through leading-option normalization.** `src/main.rs` converted raw argv through `to_string_lossy` before normalization; only direct-first `receipt` used raw `OsString`. Probe: direct `receipt exec` preserved 0xFF child arg (`arg-\xff`, receipt hash canonical surrogate-escape `1f03e5da…`), while `--json receipt exec` changed it to U+FFFD (child rc 7 vs 0). Fix: preserve `OsString` through leading-option normalization for `receipt`, pass to `receipts::cli_os`; add non-UTF8 regression with leading `--json`.
- **FRR-REV-02 — unsupported leading `--project` rejection scanned `--json` after `receipt exec --`.** `src/main.rs` computed JSON mode from all args including child argv after delimiter; probe `pro5 --project /tmp receipt exec -- --json` emitted JSON instead of human. Fix: compute JSON mode only in Pro5 option positions before first `--`; add delimiter rejection regression.

## Non-blocking findings

- **FRR-REV-03:** PROOF overstates encoded regression/manual-probe coverage; no manual matrix artifact; missing cases for accepted leading `--project`, invalid numeric options, unknown-action JSON paths, help precedence; narrow proof or add tests/artifact.
- **FRR-REV-04:** parity reference omitted raw `audit report --json` success shape, referenced active change proof and historical plan as current owner; align wording.
- **FRR-REV-05:** archived successor `change.md` still Draft/stale next action; baseline features present-tense publication before shipper; alignment needed at acceptance gate.
- **FRR-REV-06:** unspecified precedence between `--help` and unsupported leading `--project` (`pro5 --project /tmp quiz --help` returns error); decide/document/test (contract now sets help precedence and adds tests).

## Checks executed

Targeted `cargo test --test cli_robustness --test run_state` (9+18 passed), git diff --check clean, snapshot/scope hashes confirmed, multiple CLI probes reproduced above. Read-only review did not rerun full gates; no files edited; temporary files under `/tmp/opencode` removed. PDSA: identified high-confidence source defects/tests coverage gaps; lesson candidate on preserving OsString through argv normalization and option-region-only scans plus non-UTF8 boundary tests.
