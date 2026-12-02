# Verification receipt — verify-i3-10

- Invocation ID: `verify-i3-10`
- Task: `verify-i3-01`, attempt 10
- Run: `engine-openspec-validate`; dispatched at record version 21, state `REVIEW` (spec-review and verification pending; review passed). During verification the orchestrator advanced the record to version 22: the spec-review gate is now `passed` on `spec-confirm-i3-10.md`, the verification gate remains `pending` and bound to the earlier snapshot `423a9e41efe46d0abdbe4c930cc49fe0d551ccf9dead98f7d43ff026262fa6d8`, and review remains `passed`. This role did not write the record.
- Role: `factory-verifier`
- Date: `2026-12-02T11:03:11-03:00`
- Verdict: **PASS (bounded)**
- Repository: `/home/dever/workspace/teknolista/pentapro`, branch `main`, base/HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`
- Input snapshot: `f1d0105806e5441ed1763b7bfa12909cb4e884d046c6b2e1084b3a26ed8ffdae`
- Snapshot check: recomputed with the installed `run_state.py` inventory helper (tracked + unignored untracked, excluding `docs/agents/runs/` and root `AGENTS.log*`); it matched the requested snapshot and `run.json` exactly. HEAD matched.
- Immutability: this role wrote only this receipt. No source, test, fixture, product/proof/HANDOFF documentation, `run.json`, `events.jsonl`, or Git index/ref state was changed by this verification. A parallel `factory-spec` invocation wrote `spec-confirm-i3-10.md` and the orchestrator advanced `run.json`/`events.jsonl` to record that result; those are not this role's writes and do not change the source fingerprint. Root `AGENTS.log` was appended once under the repository prompt-logging rule; it is ignored and excluded from the snapshot.

## Candidate and oracle identity

- Engine: built from the current source into an isolated target with `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-10-target cargo build --locked --offline`; binary `debug/pentapro`, SHA-256 `7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995`.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`.
- Oracle: `/tmp/opencode/openspec-oracle`, `git rev-parse HEAD` = `f1cd852f4edce22b8df9548a4df889172ca8ff25`; `git status --porcelain` empty at inspection; CLI `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; `dist` tree SHA-256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`; `pnpm-lock.yaml` SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`.
- Node 26: `/home/dever/.nvm/versions/node/v26.10.0/bin/node`, version `v26.10.0`, SHA-256 `ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da`.
- Node 24: `/home/dever/.nvm/versions/node/v24.22.3/bin/node`, version `v24.22.3`, SHA-256 `a7ec1b37e6ff9d187e4198c5b6df9a4eb1c74dd31804fb3bac55cc4ceca1ac01`.
- Fixtures: `test/fixtures/i3-validator-fixtures.json` and `pentapro/changes/openspec-validation/validator-fixtures-results.json` are byte-identical (SHA-256 `065c4910b32fd1195c59296dd71880534ee405870b98182a3fd28f0b829c738b`); `test/fixtures/i3-validator-fuzz.json` SHA-256 `7d6aa9acad21581941b404ddf459a079669e307850cb5f3f79aed7815622332f`.
- Candidate source hashes: `src/validation_core.rs` `566d2200eb1cbfbce6a47afcd701b96f9a3c89e1a07c25e46ef03713596dbcfa`; `test/compat.rs` `5f1edd5d22881a835318cf00d17733313387727ca76f2f51c6c8c097396fb508`; `test/differential.py` `739f8b643db1f881b0e20dda60a80e9f9cf7e59a6eb9832b374bf8e4ef569313`.

## Commands and results

| # | Command (from repository root) | Result |
|---|---|---|
| 1 | `cargo fmt --all --check` | exit 0, no output |
| 2 | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-10-target cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0, `Finished dev profile`; no warnings |
| 3 | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-10-target cargo test --locked --offline` | exit 0; 7 unit + 12 native CLI + 17 compatibility = **36 passed, 0 failed, 0 ignored** |
| 4 | `python3 test/differential.py /tmp/opencode/verify-i3-10-target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js /home/dever/.nvm/versions/node/v26.10.0/bin/node` | exit 0; identity checks passed; **180 I3 validator comparisons** (45 × normal/strict × human/JSON), 58 `PASS` lines including I2/symlink/EISDIR/invalid-UTF-8/option-order/permission/concurrency controls |
| 5 | same differential with `/home/dever/.nvm/versions/node/v24.22.3/bin/node` | exit 0; same 180 I3 comparisons and 58 `PASS` lines |
| 6 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | exit 0; **419 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues** before the parallel spec receipt and this receipt; final rerun with both present: **421 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues** |
| 7 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | exit 0; `Validated 20 evaluation cases.` |
| 8 | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | exit 0; `PentaPRO plugin metadata checked` |
| 9 | `git diff --check` | exit 0; no whitespace errors |

Differential identity lines (both Node versions): upstream commit `f1cd852f…`; CLI `ca136f0e…`; dist tree `a2d0f750…`; lock `4fa83735…`; engine `7c562304…`. The identity note correctly records that the dist hash measures bytes, not that the build was derived from the checkout.

### Harness identity negative controls (executed)

Temporary `git clone --shared` checkouts were used; the pinned oracle checkout was not modified and remained at `f1cd852f…` with an empty `git status`.

| Control | Setup | Result |
|---|---|---|
| Wrong SHA | clone plus one empty commit, HEAD `e1056785b22e2e1c48731f17d9cc3e34e8e95eca`, clean tree | harness exit 2: `oracle identity preflight failed: upstream SHA mismatch: e1056785…` |
| Dirty checkout | clone at `f1cd852f…`, modified tracked `README.md` | harness exit 2: `oracle identity preflight failed: upstream tracked or untracked source changes present` |
| Missing build | clone at `f1cd852f…` without the ignored `dist` build (`dist/cli/index.js` absent) | harness exit 2: `oracle identity preflight failed: built oracle dist/cli/index.js is missing or unsafe` |
| Non-regular engine path | engine argument `/tmp/opencode` (directory) | harness exit 2: `oracle identity preflight failed: expected regular executable/file: /tmp/opencode` |

These close the previously unexecuted wrong-SHA/dirty-reference negative-control gap in `proof.md` item 4. The missing-build control necessarily used a clone without the ignored build rather than deleting a tracked file, because `dist` is not tracked.

## Independent probes (82/82 passed)

Probe script: `/tmp/opencode/verify_i3_probe.py` (outside the repository; temporary fixture trees and isolated HOME/XDG, no network). Every comparison also snapshotted project/HOME bytes and symlink targets before and after and required no persistent change.

- **A. Option permutations — 24/24.** Generated all `4!` orderings of `alpha`, `--type spec`, `--json`, `--strict` and compared the Engine with the pinned oracle on a warning-bearing strict fixture (human/JSON not varied here because every supported permutation unit set includes `--json` and `--strict`): status, normalized stdout (only `durationMs` and temp roots normalized) and stderr matched for every ordering. `test/compat.rs` itself asserts 24 generated permutations and passes; it asserts the strict-warning exit/valid result rather than oracle bytes.
- **B. BOM boundary — 40/40.** Ten documents × human/JSON × normal/strict, all exact-parity with the oracle: single leading BOM (LF and CRLF), double leading BOM, BOM immediately before the first `## Requirements` (with body and without body, LF and CRLF), double BOM before `## Requirements`, BOM in the middle of Purpose prose, before a `### Requirement:` header, and before a `#### Scenario:` header. This reproduces the corrected single-leading-BOM canonical recovery and confirms the structural finding/line behavior stays separate.
- **C. 45-case corpus / 90 observations — 45 cases, 90 observations, 90/90 matched.** Both corpus files contain 45 cases with `default` and `strict` observation objects (90 CLI observations). For all 90, the Engine matched the live oracle exactly (status, normalized bytes, stderr) and matched the fixture's captured exit/json/stderr; `source_sha` is the pinned SHA. Both corpus files are byte-identical.
- **D. 450-entry generated matrix — 450/450.** `test/fixtures/i3-validator-fuzz.json` has exactly 450 entries, 45 base case IDs × 10 transforms. Each entry's `input` was written as the selected spec and the built binary's `items[0].issues` matched the recorded `issues` array exactly.
- **E. Raw JSON key order/formatting — 7/7.** Top level `items, summary, version, root`; item `id, type, valid, issues, durationMs`; issue `level, path, message` (and a line-bearing structural issue observed as `level, path, line, message` in both Engine and oracle); summary `totals, byType`; totals/byType `items, passed, failed`; root `path, source`; 2-space indentation; LF termination; no CR. Exact normalized bytes matched the oracle, and the combined fixture contained the expected 4 ordered issues.
- **F. EACCES — 2/2.** Running as non-root uid 1000, mode `0000` on `openspec/specs/alpha` (capability-directory readdir EACCES) and on `openspec/specs/alpha/spec.md` (selected-file read EACCES) produced exact normalized parity with the oracle; modes were restored and snapshots were unchanged.

## Negative control — removed BOM strip

A temporary copy of `src`, `test`, `Cargo.toml` and `Cargo.lock` was built at `/tmp/opencode/verify-i3-10-mutant` with the single mutation `let norm = input.strip_prefix('\u{feff}').unwrap_or(input)…` reduced to `let norm = input…`; the repository was not edited. Mutant binary SHA-256 `37fc081e0d8cccaa339f77361d5c1e070cbbb24a49ceab6adc0465c657088c25`.

- Targeted 45-case comparison: exactly **2 mismatches**, both `bom_first_requirements_with_body` and `bom_first_requirements_no_body`; all 43 other cases still matched the oracle, and the unmutated Engine passed all 45.
- Full `test/differential.py` with the mutant: **exit 1**, failing at the BOM-first corpus case with the missing `requirements[0]` body warning (the harness's assertion shows the oracle's warning absent from the mutant). The harness therefore detects the removed normalization specifically, not merely a generic failure.

## Documentation and coverage claims checked

- `test/compat.rs` genuinely generates and exercises all 24 orderings; the test passes. `.github/workflows/engine.yml` runs `cargo test --locked`, so the permission test is part of CI.
- `test/compat.rs::permission_matrix_selected_read_error_and_preflight_refusal` covers selected-file EACCES, capability-directory EACCES, and the four documented preflight refusals (`openspec/specs`, `openspec/changes`, `openspec/config.yaml`, `openspec`), asserting the Engine's documented exit-2 refusal. It does not invoke the oracle.
- `test/differential.py` supplies the live oracle parity for selected-file and capability-directory EACCES, and asserts the four preflight refusals as documented divergences (oracle status envelope vs Engine exit-2 refusal). This matches the "differential-only" live-parity wording.
- `product.md`, `proof.md` and `HANDOFF.md` describe the 24 permutations, the CI permission subset, differential-only live permission parity, and the non-retained 43-case predecessor consistently with the tree. No 43-case artifact remains; `HANDOFF.md` says the predecessor was compared before replacement and is not retained separately, rather than claiming byte identity.

## Mismatches

- Candidate Engine vs pinned oracle: **none** in the 180 differential comparisons, 24 permutations, 40 BOM comparisons, 90 corpus observations, 450 matrix entries, JSON-shape checks, or EACCES checks.
- Negative-control mutant: **2 expected mismatches** (the two BOM-first cases), proving detection; not a candidate failure.

## Limits

- Linux x86_64 only, uid 1000 non-root; no Windows/macOS, non-owner/group permission variants, or other Node/Rust versions certified. Node 26.10.0 and 24.22.3 and Rust 1.100.1 were exercised.
- Finite corpus and matrices; this does not prove complete source-branch equivalence, exhaustive permissions, transient-write absence, hostile-race containment, or full OpenSpec parity. The six-way concurrent-read determinism check is bounded.
- Oracle identity is a pinned checkout plus recorded hashes; the `dist` tree hash identifies bytes, not build provenance. Ignored dependencies and the environment are not authenticated.
- Deliberate documented divergences remain (for example duplicate `--json`, malformed config handling, preflight refusals); they are not parity claims.
- The literal 43-case predecessor and the original RED run are not retained, so those provenance claims cannot be re-derived; the stronger current 45/90 and 450-entry artifacts were reproduced.
- The orchestrator advanced the record to version 22 during verification (spec-review passed on `spec-confirm-i3-10.md`); the verification gate remains pending and bound to the earlier snapshot until the orchestrator binds this receipt. No commit, push, merge, archive, release or deployment was performed, and developer result acceptance remains pending.
- Collection counts grow when receipts are added; the final post-receipt rerun above is authoritative for the final tree.

## PDSA and lesson candidate

- **Plan:** verify the requested snapshot, build the Engine in an isolated target, run the pinned differential under both Node versions, run the repository gates, independently probe permutations/BOM/corpus/matrix/JSON/EACCES, and prove the harness detects a removed BOM strip.
- **Do:** all planned checks ran; no source edits were made.
- **Study:** all candidate checks passed; the only non-zero exits were the intended negative-control refusals (the BOM-strip mutant failed exactly at the two BOM-first cases, and the wrong-SHA/dirty/missing-build/non-regular harness controls refused with exit 2). The collection count rose by two Markdown files after the pre-receipt run (the parallel spec receipt and this receipt), as expected.
- **Act:** no correction was required; the receipt records the evidence and the bounds.
- **Lesson candidate (for the orchestrator, English):** Context: verifying a validator fix that depends on a normalization step. Evidence: removing the single leading-BOM strip from a temporary copy caused exactly the two BOM-first corpus cases to mismatch the pinned oracle, and the full differential failed at that case, while the unmutated Engine passed. Cause confidence: high. Correction/result: use a targeted mutant plus boundary fixtures to prove the harness exercises the normalization, not just the happy path. Prevention: retain a hash of superseded evidence and label it non-retained when replaced. Limits: the mutant proves detection for this normalization only; it does not establish general equivalence or oracle build provenance.
