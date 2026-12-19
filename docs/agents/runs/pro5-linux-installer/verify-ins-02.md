# Verification report `ins-verify-02`

- Invocation: `ins-verify-02` (`factory-verifier`, session `ses_d70859c04ffeX6VmLO916MZeNr`)
- Run: `pro5-linux-installer`, run record version 6, state VERIFY
- Snapshot: source `39278a076d720c4913e8316c357fc22c05dd8518a46c2a9bd7fa6336750d319a`; all `25c16974ce9c4764410fc0a97f8b41a3bb983eabbbcbc6414aa50e50d528d7b0`; head `59053e873a4a37f6dd3e013d6a4bd0f1a0565b2c`
- Outcome: **PASS** (0 blocking findings); INS-R5 live publication unavailable pre-delivery as expected.

| Criterion | Status | Summary |
| --- | --- | --- |
| INS-R1 | PASS | 21 installer tests; fresh install/PATH hints, upgrade, checksum/archive/URL/version refusal, non-regular target refusal, restore/fresh partial cleanup, missing tools; unknown/non-glibc libc fails closed before requests with glibc-required message; musl distinct. |
| INS-R2 | PASS | Pinned/download URL, prerelease-only feed, stable tier first, within-tier feed order, 404 skip, distinct no-valid-tags/no-complete errors, HTTP 500 and closed-connection failures; newline/tab/CR/non-grammar versions, whitespace/control URLs and extra-colon authorities fail before requests; IPv6 loopback covered. |
| INS-R3 | PASS | Deterministic packaging/checksums/metadata/refusal and `--check-tag` verified; real-binary repackage byte-identical; workflow static YAML/order/permission assertions pass; curl/wget loopback 302 fix verified. |
| INS-R4 | PASS | README H3 re-parented after overview before I8; raw URL mapping, sh-side env examples, options, reliable fallback, limits, verification and Contents anchor verified; engine README/inventory updated; verify.sh link/anchor checks clean. |
| INS-R5 | UNAVAILABLE | No tag `v1.0.0-test.1`, hosted workflow run, published prerelease or public raw-URL install yet; local real-binary loopback smoke with redirects passed (not live evidence). |
| INS-R6 | PASS | No `src/`, `test/`, Cargo, parity-ledger, plugin or skill changes; Cargo gates pass; no shell-profile/registry writes; installed shim/compat `--version` report `2.4.1`. |

Executed checks: focused 35 tests OK (5+21+4+5); `sh -n scripts/install/install.sh` rc 0; `bash scripts/verify.sh` rc 0 (1053 Markdown, 2861 links/anchors, 27 version checks, 72 inventory files, 20 eval cases, 307 Python tests OK/14 skipped, nested 14/26/15, Node 27/4); Cargo fmt/clippy rc 0; `cargo test --locked` 30 groups/1131 passed; strict parity 10 passed; Windows-target check/clippy rc 0; adversarial zero-request probes for newline/tab/CR/slash/build versions, newline/tab URLs and extra-colon authority; uClibc/musl PATH-fake refusal; real-binary deterministic repackage and loopback 302 install twice idempotent (`pro5 1.0.0`, `openspec 2.4.1`, compat 2.4.1, `--help` rc 0).

Limits/notes: INS-R5 live delivery pending; Windows-target is compile/lint only; `actionlint` unavailable (PyYAML/static checks only); curl redirect limits use `--max-redirs 3 --proto-redir`, wget uses default redirect behavior (loopback 302 tested, downgrade/loop limits untested); exotic control bytes beyond enumerated checks remain an optional hardening follow-up; prior findings consistent with observed corrected behavior.
