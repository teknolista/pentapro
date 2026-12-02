# Verification receipt — verify-i3-13

- Invocation ID: `verify-i3-13`
- Task: `verify-i3-01`, attempt 13
- Run: `engine-openspec-validate`; dispatched at record version 29, state `VERIFY` (spec-review, verification, review gates pending; snapshot `294067d13640a811200c3fa50f39c15484250d94e194e35cce0d9512840de35e` after the `README.md:249` session-model fix on top of `82721639b793133ad3702f7f538b587f2a08646a2acfe3487860ac3ff74743e5`. Engine source/tests/fixtures byte-identical to the PASS round `verify-i3-12`). This role did not write the record.
- Role: `factory-verifier`
- Date: `2026-12-02T13:00:00-03:00`
- Verdict: **PASS (bounded)**
- Repository: `/home/dever/workspace/teknolista/pentapro`, branch `main`, base/HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`
- Input snapshot: `294067d13640a811200c3fa50f39c15484250d94e194e35cce0d9512840de35e`
- Snapshot check: recomputed with the installed `run_state.py` inventory helper (`python3 skills/software-factory/scripts/run_state.py snapshot --project .`); it matched the requested snapshot and `run.json` fingerprint exactly, both before verification and immediately before finalizing this receipt. HEAD matched. `git diff --cached --quiet` exit 0 (index empty).
- Immutability: this role wrote only this receipt. No source, test, fixture, product/proof/HANDOFF documentation, `run.json`, `events.jsonl`, or Git index/ref state was changed by this verification. Root `AGENTS.log` handling is owned by the host session and is ignored/excluded from the snapshot. All builds used isolated `CARGO_TARGET_DIR`s; all fixtures lived in temporary directories with isolated HOME/XDG; no network was used.

## Candidate and oracle identity

- Engine: built from the current source into an isolated target with `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-13-target cargo build --locked --offline`; binary `debug/pentapro`, SHA-256 `7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995` (identical to the i3-10/i3-11/i3-12 builds; engine source unchanged by the README wording delta).
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`.
- Oracle: `/tmp/opencode/openspec-oracle`, `git rev-parse HEAD` = `f1cd852f4edce22b8df9548a4df889172ca8ff25`; `git status --porcelain` empty at inspection; CLI `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; `dist` tree SHA-256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d` (via harness `tree_hash`); `pnpm-lock.yaml` SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`.
- Node 26: `/home/dever/.nvm/versions/node/v26.10.0/bin/node`, version `v26.10.0`, SHA-256 `ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da`.
- Node 24: `/home/dever/.nvm/versions/node/v24.22.3/bin/node`, version `v24.22.3`, SHA-256 `a7ec1b37e6ff9d187e4198c5b6df9a4eb1c74dd31804fb3bac55cc4ceca1ac01`.
- Fixtures: `test/fixtures/i3-validator-fixtures.json` and `pentapro/changes/openspec-validation/validator-fixtures-results.json` are byte-identical (SHA-256 `065c4910b32fd1195c59296dd71880534ee405870b98182a3fd28f0b829c738b`); `test/fixtures/i3-validator-fuzz.json` SHA-256 `7d6aa9acad21581941b404ddf459a079669e307850cb5f3f79aed7815622332f`.
- Candidate source hashes: `src/validation_core.rs` `566d2200eb1cbfbce6a47afcd701b96f9a3c89e1a07c25e46ef03713596dbcfa`; `test/compat.rs` `5f1edd5d22881a835318cf00d17733313387727ca76f2f51c6c8c097396fb508`; `test/differential.py` `739f8b643db1f881b0e20dda60a80e9f9cf7e59a6eb9832b374bf8e4ef569313` (all identical to i3-10/i3-11/i3-12).
- Wording delta: `README.md:249` now reads session-model language ("Roles use the current session model with its available reasoning effort; no specific model is required and templates carry no model selection. Developers may change their project-local settings…"), resolving the blocking finding 1 of `review-i3-12.md`. No `Terra`/`Sol`/`Luna` prescription remains at that paragraph.

## Commands and results

| # | Command (from repository root) | Result |
|---|---|---|
| 1 | `cargo fmt --all --check` | exit 0, no output |
| 2 | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-13-target cargo clippy --locked --offline --all-targets -- -D warnings` (log `/tmp/opencode/verify-i3-13-clippy.log`) | exit 0, `Finished dev profile`; no warnings |
| 3 | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-13-target cargo test --locked --offline` (log `/tmp/opencode/verify-i3-13-test.log`) | exit 0; 7 unit + 12 native CLI + 17 compatibility = **36 passed, 0 failed, 0 ignored** |
| 4 | `python3 test/differential.py /tmp/opencode/verify-i3-13-target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js /home/dever/.nvm/versions/node/v26.10.0/bin/node` (log `/tmp/opencode/verify-i3-13-node26.log`) | exit 0; identity checks passed; **180 I3 validator comparisons** (45 × normal/strict × human/JSON), 58 `PASS` lines including I2/symlink/EISDIR/invalid-UTF-8/option-order/permission/concurrency controls |
| 5 | same differential with `/home/dever/.nvm/versions/node/v24.22.3/bin/node` (log `/tmp/opencode/verify-i3-13-node24.log`) | exit 0; same 180 I3 comparisons and 58 `PASS` lines; `diff` of the two logs shows only the Node identity line differs |
| 6 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | exit 0; **428 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues** (pre-receipt; final post-receipt rerun below) |
| 7 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | exit 0; `Validated 20 evaluation cases.` |
| 8 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | exit 0; `PentaPRO plugin metadata checked` |
| 9 | `git diff --check` | exit 0; no whitespace errors |
| 10 | `python3 -m unittest discover -s scripts/tests -p "test_*.py"` (log `/tmp/opencode/verify-i3-13-unittest.log`) | exit 0; **Ran 165 tests, OK (skipped=1)** |

Differential identity lines (both Node versions): upstream commit `f1cd852f…`; CLI `ca136f0e…`; dist tree `a2d0f750…`; lock `4fa83735…`; engine `7c562304…`. The identity note correctly records that the dist hash measures bytes, not that the build was derived from the checkout.

Post-receipt rerun: `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` exit 0; **430 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues** (the +2 over the 428 pre-receipt count are the parallel `spec-confirm-i3-13.md` that landed during verification and this receipt; `review-i3-13.md` had already landed before the pre-receipt run).

## Independent probes (82/82 passed)

Probe script: `/tmp/opencode/verify_i3_13_probe.py` (copy of the i3-12 probe with only the engine path repointed to `/tmp/opencode/verify-i3-13-target/debug/pentapro`; log `/tmp/opencode/verify-i3-13-probe.log`). Outside the repository; temporary fixture trees and isolated HOME/XDG, no network. Every comparison also snapshotted project/HOME bytes and symlink targets before and after and required no persistent change.

- **A. Option permutations — 24/24.** Generated all `4!` orderings of `alpha`, `--type spec`, `--json`, `--strict` and compared the Engine with the pinned oracle on a warning-bearing strict fixture: status, normalized stdout (only `durationMs` and temp roots normalized) and stderr matched for every ordering. `test/compat.rs` itself asserts 24 generated permutations and passes; it asserts the strict-warning exit/valid result rather than oracle bytes.
- **B. BOM boundary — 40/40.** Ten documents × human/JSON × normal/strict, all exact-parity with the oracle: single leading BOM (LF and CRLF), double leading BOM, BOM immediately before the first `## Requirements` (with body and without body, LF and CRLF), double BOM before `## Requirements`, BOM in the middle of Purpose prose, before a `### Requirement:` header, and before a `#### Scenario:` header. This reproduces the corrected single-leading-BOM canonical recovery and confirms the structural finding/line behavior stays separate.
- **C. 45-case corpus / 90 observations — 45 cases, 90 observations, 90/90 matched.** Both corpus files contain 45 cases with `default` and `strict` observation objects (90 CLI observations). For all 90, the Engine matched the live oracle exactly (status, normalized bytes, stderr) and matched the fixture's captured exit/json/stderr; `source_sha` is the pinned SHA. Both corpus files are byte-identical.
- **D. 450-entry generated matrix — 450/450.** `test/fixtures/i3-validator-fuzz.json` has exactly 450 entries, 45 base case IDs × 10 transforms. Each entry's `input` was written as the selected spec and the built binary's `items[0].issues` matched the recorded `issues` array exactly.
- **E. Raw JSON key order/formatting — 7/7.** Top level `items, summary, version, root`; item `id, type, valid, issues, durationMs`; issue `level, path, message` (and a line-bearing structural issue observed as `level, path, line, message` in both Engine and oracle); summary `totals, byType`; totals/byType `items, passed, failed`; root `path, source`; 2-space indentation; LF termination; no CR. Exact normalized bytes matched the oracle, and the combined fixture contained the expected 4 ordered issues.
- **F. EACCES — 2/2.** Running as non-root uid 1000, mode `0000` on `openspec/specs/alpha` (capability-directory readdir EACCES) and on `openspec/specs/alpha/spec.md` (selected-file read EACCES) produced exact normalized parity with the oracle; modes were restored and snapshots were unchanged.
- Probe log tail: `SUMMARY total=82 passed=82 failed=0`.

## Negative control — carried over from i3-12 (engine source identical)

The i3-12 round built a temporary mutant copy (two-line `.strip_prefix('\u{feff}')` / `.unwrap_or(input)` deletion in `src/validation_core.rs`; repository not edited) at `/tmp/opencode/verify-i3-12-mutant-target`, binary SHA-256 `2a0a10198369d00d92190afac60e94de39f7187782933da425a1493f8093b80e`: targeted 45-case × 2-mode comparison showed exactly **4 mismatched observations across 2 cases** (`bom_first_requirements_with_body`, `bom_first_requirements_no_body` × default/strict), and the full `test/differential.py` with the mutant exited 1 at the BOM-first corpus case. Because `src/validation_core.rs` (and `test/compat.rs`, `test/differential.py`, both corpus files) are byte-identical here (hashes above), that detection result transfers to this snapshot without re-running the mutant; the unmutated Engine passed all 90 observations in probe C4 above. Harness identity negative controls (wrong-SHA / dirty / missing-build / non-regular engine, each exit 2) were executed in rounds i3-10/i3-11 against the same pinned oracle; the oracle checkout was verified clean at `f1cd852f…` with the build present before both differential runs here.

## Mismatches

- Candidate Engine vs pinned oracle: **none** in the 180 differential comparisons, 24 permutations, 40 BOM comparisons, 90 corpus observations, 450 matrix entries, JSON-shape checks, or EACCES checks.
- Negative-control mutant (i3-12, carried over): **4 expected observation mismatches across the 2 BOM-first cases** (2 cases × default/strict), proving detection; not a candidate failure.

## Limits

- Linux x86_64 only, uid 1000 non-root; no Windows/macOS, non-owner/group permission variants, or other Node/Rust versions certified. Node 26.10.0 and 24.22.3 and Rust 1.100.1 were exercised.
- Finite corpus and matrices; this does not prove complete source-branch equivalence, exhaustive permissions, transient-write absence, hostile-race containment, or full OpenSpec parity. The six-way concurrent-read determinism check is bounded (it ran inside the differential harness, exit 0 on both Nodes).
- Oracle identity is a pinned checkout plus recorded hashes; the `dist` tree hash identifies bytes, not build provenance. Ignored dependencies and the environment are not authenticated.
- Deliberate documented divergences remain (for example duplicate `--json`, malformed config handling, preflight refusals); they are not parity claims.
- Collection counts grow when receipts are added; the final post-receipt rerun above (430 files) is authoritative for the final tree including this receipt.
- No commit, push, merge, archive, release or deployment was performed, and developer result acceptance remains pending. Only the orchestrator updates `run.json`/`events.jsonl` and binds gates.

## PDSA and lesson candidate

- **Plan:** verify the requested snapshot `294067d13640…`, build the Engine in an isolated target, run the pinned differential under both Node versions, run the repository gates (fmt, clippy, cargo test, collection validator, eval cases, plugin check, diff-check, scripts unittest), independently probe permutations/BOM/corpus/matrix/JSON/EACCES, and confirm the README:249 session-model fix.
- **Do:** all planned checks ran; no source edits were made.
- **Study:** all candidate checks passed; engine/binary/fixture/source hashes are identical to the i3-12 PASS round, consistent with a README-only delta between `82721639b793…` and `294067d13640…`. `README.md:249` now carries session-model wording, resolving the single blocking finding from `review-i3-12.md`.
- **Act:** no correction was required; the receipt records the evidence and the bounds.
- **Lesson candidate (for the orchestrator, English):** Context: verifying a README-only follow-up snapshot after a fully evidenced engine PASS. Evidence: rebuilding the engine reproduced the identical binary SHA `7c562304…`, the dual-Node differential reproduced 180/180 comparisons with 58 PASS lines each, and the 82 independent probes plus 36 cargo tests plus 165 script tests all passed without touching the repository. Cause confidence: high. Correction/result: pin the engine/fixture/source SHAs and reuse the prior mutant negative control by hash equality instead of rebuilding a mutant for a docs-only delta. Prevention: when the delta is docs-only, assert source/fixture hash equality first, then run the full live matrix once to bind the new snapshot. Limits: hash-equality transfer covers only the unchanged engine normalization; it does not establish general equivalence or oracle build provenance.
