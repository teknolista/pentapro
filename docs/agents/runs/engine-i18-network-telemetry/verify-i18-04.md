# I18 independent verification `i18-verify-04`

- Run: `engine-i18-network-telemetry`; invocation `i18-verify-04`; record_version 14; input snapshot `1a3475a4a61d0861316fbcd2cb6a7cd7484d462c3096e42270cd2ef5a9909715`; source snapshot `35fda52746e2f019137f51ee94354fe6fb521e7e79096168367aaccbe68066f0`; contract snapshot `667cb9e30d2dfc60e03a084c611722510c7f0e0d9877ab92b9a9c71bcbf06ae5`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings; 3 non-blocking observations. Read-only; no project/run-record edits/commits/pushes. Snapshot scope/check exit 0 and match supplied identity.

## Non-blocking observations

- **N-1 [P3 R5] Path-like custom `OPENSPEC_INSTALL_NAME` outcome line** (`version_check.rs:918-932`): `default_name_matches` checks resolved `file_name()` instead of configured target name; `OPENSPEC_INSTALL_NAME=sub/openspec` printed default-name outcome line despite custom name (outcome-only deviation; collision/refusal safe). Derive default-name flag from configured target name and add test.
- **N-2 [P3 R1/N1] Container assignment under `--allow-unknown`** (`config_cmd.rs:614-645`): exact runtime keys rejected, but `config set telemetry '{"anonymousId":"injected","noticeSeen":true}' --allow-unknown` writes nested runtime fields via whole-container assignment. Validate reserved fields against resulting object shape or reject reserved fields in known-container object assignment; test. Safety low (config itself writable).
- **N-3 [P3 evidence] Markdown count drift:** proof/process/impl-04 say 951 Markdown; fresh `scripts/verify.sh` printed 952 Markdown/2658 links/27 version checks 0 issues exit 0 (extra untracked run-evidence Markdown; source/contract hashes unchanged). Reconcile evidence wording/count.

## Review-03 retest

- **B1 resolved:** symlink+`..` Engine/shim and symlinked dir+`../` probes exit 1 exact resolved refusal, zero sh/curl spawns; root clamp unit tests pass.
- **B2 resolved source/compile:** `test/version.rs` derives engine/shim names from CARGO_BIN_EXE_pentapro/EXE_SUFFIX, removes installer env, localhost-only source; exact refusal asserted; native Windows run unavailable.
- **B3 resolved:** version_check unit fixtures use host temp paths/Platform::host, POSIX assertions gated, pure windows join tests; Windows-target checks pass; native runtime unavailable.
- **N1/N2/N3/N4 resolved:** exact runtime key allow-unknown rejections + arbitrary unknown accepted; strict UTF-8 config bytes preserved across config/telemetry/PTY tip; feedback tautology removed; token-wise active-path rejection/mixed negative controls pass.
- **Review-02 P3 resolved:** preset help anywhere/option-like and early validation failures skip hooks with exact output/zero notice/config/curl/tip/proxy side effects.

## Requirement matrix

R1 PASS (N-2 residual) | R2 PASS | R3 PASS | R4 PASS | R5 PASS (N-1 note) | R6 PASS | R7 PASS.

## Checks actually run

- `run_state.py check` exit 0; `cargo fmt --all --check` pass; Linux clippy/check `--all-targets` pass; Windows-target clippy/check-tests pass.
- `cargo test --locked` — 29 results, **1092 passed / 0 failed / 0 ignored** (284 bin, 76 i18, 9 parity, existing suites).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` 9 passed; targeted Rust i18 overlay test pass.
- `python3 -m unittest discover -s scripts/tests` 258 OK/skipped=6; targeted Python i18 overlay tests pass.
- `bash scripts/verify.sh` exit 0 — 952 Markdown/2658 links/27 version checks/0 issues, 66 inventory, 20 cases, suites/diff clean.
- `python3 -m py_compile test/differential.py` exit 0; `git diff --check` clean; Cargo.lock empty.
- Isolated independent probes: all symlink/collision/config allow-unknown/invalid UTF-8/preset-early-hook/PTY cases pass.

## Limits

Native Windows/macOS unavailable; Windows symlink/junction/PowerShell/where behavior source/compile-traced only. No live network/real gh/installer; full Node differential not run; requested py_compile wrote gitignored cache. Acceptance/docs/ledger/archive/commit/push remain orchestrator/developer scope.

## PDSA / lessons

- Plan: read contract/overlay/reports; full gates + independent probes for review-03 findings.
- Do: ran gates/probes with isolated temp fixtures/no live network.
- Study: all review-03 blocking findings resolved/gates green; residual P3 custom-name outcome, container object runtime fields, Markdown count drift.
- Act: read-only PASS WITH NOTES.
- Lessons: derive semantic custom/default name flags from configured name not resolved basename; validate reserved fields after container-object merge; keep dynamic lint/file counts out of static evidence or update at final.
