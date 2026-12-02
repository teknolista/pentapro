# Review — I3 candidate at snapshot 423a9e41

- Run `engine-openspec-validate`; invocation `review-i3-09`; task `review-i3-01`; attempt 9; role `factory_reviewer`; record version 19.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree; no staged entries.
- Input snapshot `423a9e41efe46d0abdbe4c930cc49fe0d551ccf9dead98f7d43ff026262fa6d8`; `run_state.py snapshot` reproduced it before and after this receipt, and `run_state.py check` exited 0. This receipt is under the helper-excluded `docs/agents/runs/` path. The three gates in `run.json:20-48` are pending and now carry this snapshot; their `evidence` fields still name earlier-round receipts (finding 2).
- Author `opencode/deepseek-v4.1-flash-free` (agent `factory_reviewer`, host `opencode`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**No blocking findings.**

The four corrections from `review-i3-07`/`spec-i3-06` that affect behavior or evidence are real and reproducible: `project.md` now states the `regex` provenance accurately; the captured fixture results and the 45-case/450-case matrices regenerate byte-for-byte from the pinned oracle; `change.md`/`process.md` now defer the final gates correctly; and `test/differential.py` now compares normalized raw stdout bytes (key order, indentation, LF) in addition to parsed JSON, while `test/compat.rs` covers capability-directory EACCES. The Rust suite, the differential under both Node versions, the collection validator and the formatting/lint checks pass on this snapshot. The remaining notes are documentation/record hygiene and carry-over test-precision gaps, not source, fixture, oracle or test regressions.

## Scope reviewed

Read the actual current files: `test/differential.py`, `test/compat.rs`, `src/compat.rs`, `src/main.rs`, `src/spec_parser.rs`, `src/validation_core.rs`, `src/validation_schema.rs`, `test/fixtures/i3-validator-fixtures.json`, `test/fixtures/i3-validator-fuzz.json`, `test/fixtures/generate-i3-fuzz.mjs`, `pentapro/changes/openspec-validation/{change,product,project,production,proof,process}.md`, `validator-fixture-evidence.md`, `validator-fixtures-results.json`, `validator-fixtures-probe.py`, `HANDOFF.md`, `run.json`, `.github/workflows/engine.yml`, and the prior `review-i3-07.md`/`spec-confirm-i3-06.md`. Ran the targeted checks in the table below; did not trust summaries for counts, hashes, or test outcomes.

## Corrections verified

1. **`project.md:7` regex provenance — correct.** `git show 81ba7e4:Cargo.toml` has only `clap`, `serde` and `serde_json`; the working tree adds `regex = "1.12.2"` and the lockfile adds `regex` plus its transitive crates. The sentence is now accurate: `regex` is the only added runtime crate, introduced for I3, not an accepted-I2 dependency.
2. **Fixture evidence — correct and regenerated.** `validator-fixtures-results.json` and `test/fixtures/i3-validator-fixtures.json` are byte-identical, contain 45 cases with `default`/`strict` observations, and a fresh replay of `validator-fixtures-probe.py` produced 45 cases / 90 calls byte-identical to both files. A fresh replay of `generate-i3-fuzz.mjs` produced 450 entries byte-identical to `test/fixtures/i3-validator-fuzz.json`. The recorded Node 26.10.0, CLI, dist and oracle hashes match the actual files; the oracle HEAD is the pinned SHA.
3. **`change.md:10` / `process.md:14` next action — correct.** Both now say the final independent spec-confirmation, verification and review gates for the current snapshot precede developer result acceptance; `run.json:77` says the same and defers gate state to the record.
4. **Exact JSON comparison — real and effective.** `test/differential.py:274-288` and `:378-388` compare raw stdout bytes after replacing the temporary root and normalizing only `durationMs`; key order, indentation and trailing LF are therefore observable, while parsed JSON is still compared separately after removing a type-checked nonnegative duration. A direct raw probe of one valid fixture reproduced identical normalized JSON bytes between Engine and oracle. The full 180-case differential passed under Node 26.10.0 and Node 24.22.3.
5. **`test/compat.rs` capability-directory EACCES — added and passing.** `test/compat.rs:289-303` sets `openspec/specs/alpha` to mode 000 and asserts exit 1, `validate_error`, and an `EACCES ... scandir` message with empty stderr. The test passes, and the differential's capability-directory mode-000 comparison passes against the oracle on both Node versions.

## Findings

### INFORMATIONAL 1 — CI permission wording still under-describes the new Rust test

`HANDOFF.md:17` says "a new Rust test covers selected-file EACCES and the four documented preflight refusals in CI, while capability-directory EACCES parity is asserted only by the differential harness." `proof.md:34` repeats the same subset. The Rust test now also asserts capability-directory EACCES behavior (`test/compat.rs:289-303`), so the first clause under-describes CI coverage. The "parity is asserted only by the differential harness" clause is defensible if "parity" means a live oracle comparison, because the Rust test checks expected Engine output rather than invoking the oracle. Impact: a reader may incorrectly believe CI does not guard the capability-directory branch; no false pass is claimed. Correction: state that CI covers selected-file and capability-directory EACCES behavior plus the documented preflight refusals, while live oracle parity remains a differential-only check.

### INFORMATIONAL 2 — Gate snapshots are rebinding correctly, but gate evidence paths still name older receipts

`run.json:26`, `:35` and `:44` now carry the final snapshot `423a9e41…` (fixing `review-i3-07` finding 2), and all three gates remain `pending`. However, their `evidence` fields at `run.json:27`, `:36` and `:45` still point to `spec-confirm-i3-05.md` (bound to `b242d821`), `verification-i3-06.md` (bound to `df3980e7`) and `review-i3-06.md` (bound to `b242d821`). Impact: as long as the gates stay pending there is no false pass, but the orchestrator must replace these evidence paths with this round's receipts when the final gates land; otherwise a later status update could associate passes with the wrong snapshot. This is orchestrator-only bookkeeping.

### INFORMATIONAL 3 — Collection-count wording is still a forward reference

`proof.md:34` says the collection validator reports zero issues with "exact Markdown/link counts in the current verifier receipt." `verification-i3-06.md:35` recorded 412 Markdown files for the `df3980e7` snapshot; the current tree validates 416 Markdown files, 1513 local links/anchors, 26 version checks and 0 issues. No fixed count is misstated, but the "current verifier receipt" for this final snapshot does not exist yet. Impact: low; a fresh verifier receipt should restate the actual counts so the pillar does not point at an older snapshot. This is the same wording issue noted in `review-i3-07` finding 8.

### INFORMATIONAL 4 — No-BOM twins remain probe-only (prior note persists)

`HANDOFF.md:107` requires "No-BOM controls must emit only the body issue." The 45-case corpus pins `bom`, `bom_first_requirements_with_body` and `bom_first_requirements_no_body`, but not their no-BOM twins; `validator-fixture-evidence.md:24` describes the BOM-first cases and says the no-BOM controls "stay separate," and no such cases are in `test/fixtures/i3-validator-fixtures.json`. Impact: the BOM cases still guard against over-stripping the structural scan (their line-2 structural error would disappear), but the body-only no-BOM control is not durable in CI. Adding the twins would close the note; this remains a coverage gap, not a current behavior defect.

### INFORMATIONAL 5 — RED-before evidence remains self-reported (prior note persists)

`HANDOFF.md:15` and `proof.md:34` report that the BOM cases failed before the correction and passed after it. The post-fix corpus, fuzz matrix, differential and direct probes independently reproduce the corrected behavior, but I did not independently revert the source fix to reproduce the RED observation. Impact: the RED claim is provenance, not independent test evidence; report it as such.

### INFORMATIONAL 6 — Historical `implementation.md` still carries pre-expansion counts

`implementation.md:9` says 43 fixtures, 430 transformed inputs and 16 compatibility tests; the current corpus is 45, the generated matrix is 450 and the compatibility suite is 17. `HANDOFF.md:138` correctly labels this file as the historical `implement-i3-02` receipt. Impact: a reader who opens the old receipt without the handoff banner could mistake it for current evidence; keeping it historical is acceptable but a clearer "historical, superseded" marker would prevent drift.

## Prior notes check

| Note | Status on this snapshot |
|---|---|
| CI permission scope (`review-i3-07` 1) | Partially addressed: the overclaim is gone and the Rust test now covers capability-directory EACCES, but the prose still under-describes that new CI coverage (finding 1). |
| Gate snapshot binding (`review-i3-07` 2 / `spec-i3-06` 1) | Snapshot fields are corrected to `423a9e41…`; evidence paths remain older-round receipts and must be rebound when the final gate receipts land (finding 2). |
| Next-action wording (`review-i3-07` 3) | Addressed: `change.md:10` and `process.md:14` now place the final independent gates before acceptance and defer binding to `run.json`. |
| No-BOM twins (`review-i3-07` 4) | Remains (finding 4). |
| RED-before self-check (`review-i3-07` 5) | Remains (finding 5). |
| Historical `implementation.md` (`review-i3-07` 6) | Remains (finding 6). |
| JSON key-order/formatting coverage (`review-i3-07` 7) | Addressed: raw normalized stdout bytes are compared in addition to parsed JSON (correction 4); direct probe and 180-case run pass. |
| `project.md` regex provenance / 43-vs-45 evidence (`spec-i3-06` 2–3) | Addressed (corrections 1–2); fresh probe reproduces the 45-case result and 450-case matrix byte-for-byte. |
| Node 24 evidence (`spec-i3-06` 4) | Addressed for this snapshot: differential ran successfully under Node 24.22.3 and Node 26.10.0. |

## Checks performed

All commands from the repository root. Rust checks used `CARGO_TARGET_DIR=/tmp/opencode/review-i3-09-target`; the oracle was `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean, with Node `v26.10.0` and `v24.22.3`.

| Check | Result |
|---|---|
| `cargo build --locked --offline` | pass, fresh build in `/tmp/opencode/review-i3-09-target` |
| `cargo test --locked --offline` | pass: 7 unit + 12 native CLI + 17 compatibility = 36 passed, 0 failed |
| `cargo fmt --all --check` | pass, exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass, exit 0 |
| `test/differential.py` (Node 26.10.0) | exit 0; 58 `PASS` lines including `PASS I3 180 validator differential cases`, permission EACCES parity, preflight refusals and six-way concurrency |
| `test/differential.py` (Node 24.22.3) | exit 0; same 58 `PASS` lines |
| `validator-fixtures-probe.py` replay | 45 cases / 90 calls; output byte-identical to `i3-validator-fixtures.json` and `validator-fixtures-results.json` |
| `generate-i3-fuzz.mjs` replay | 450 entries; output byte-identical to `i3-validator-fuzz.json` |
| Node/oracle identity hashes | Node 26 `ab9c8eec…`, Node 24 `a7ec1b37…`, CLI `ca136f0e…`, dist `910f7121…`; oracle HEAD pinned and tracked-clean |
| Direct raw JSON probe (one valid fixture) | normalized stdout bytes, exit and stderr identical between Engine and oracle |
| `scripts/validate_collection.py` | pass: 416 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues |
| `git diff --check` / index check | pass / index empty |
| `run_state.py snapshot` / `run_state.py check` | `423a9e41…a6d8` before and after / exit 0 |

## Limits

- Linux x86_64, UID 1000, Rust/Cargo 1.100.1, Node 26.10.0 and 24.22.3 only. The oracle is a built checkout; byte hashes identify observed files, not source-to-build provenance.
- The corpus, fuzz matrix and differential are finite. I did not independently re-run the 14-comparison BOM probe from `verification-i3-05.md`, the mode-0111 post-preflight EACCES branch, non-owner/group permission variants, both-discovery-failure timing, transient writes, hostile races, hosted CI, or other platforms/locales.
- I ran the collection validator but did not re-run the 20 evaluation cases or the plugin metadata check; those remain the verifier's evidence for their snapshots. I did not re-derive the oracle `dist` build from source.
- This is an independent review receipt, not developer acceptance, not a verification gate, and not consolidation. Only the orchestrator updates `run.json`/`events.jsonl`; no source, test, fixture, contract, `HANDOFF.md`, run record or Git state was modified. The required local `AGENTS.log` entry was appended per repository instructions.
- Provider-side model/effort and token usage are unknown; the requested model is shown above.

## PDSA

- **Plan:** Verify the four claimed corrections against actual diffs, fixtures and executable evidence; re-check the `review-i3-07`/`spec-i3-06` notes; look for weakened assertions, fixture/oracle drift, misleading counts and new overclaims; use targeted probes rather than repeat the verifier's full suite.
- **Do:** Read the current source, tests, pillar documents, handoff and record; regenerated the 45-case corpus and 450-case matrix byte-for-byte from the pinned oracle; ran the Rust suite, fmt, Clippy, the differential under both Node versions, the collection validator and a direct raw-JSON probe; confirmed the capability-directory EACCES test.
- **Study:** All corrected counts, hashes and behaviors reproduced. The unexpected results were documentation-level: the CI sentence under-describes the new Rust capability-directory assertion, gate evidence paths still point to older receipts, and the collection-count sentence still refers to a pending verifier receipt. No source or test regression was found.
- **Act:** Read-only role; no correction was made. Findings 1–6 are for the orchestrator/consolidation. Lesson candidate (English): when a change adds a CI assertion for one row of a differential matrix, update every prose enumeration of CI-covered rows in the same change; "parity only in the differential" must not obscure a new CI guard. Reusable prevention: compare raw serialization bytes separately from parsed objects when key order, indentation or trailing LF is contractual, normalizing only fields that are genuinely nondeterministic.
