# Review — I3 final corrections at snapshot f1d0105

- Run `engine-openspec-validate`; invocation `review-i3-10`; task `review-i3-01`; attempt 10; role `factory_reviewer`; record version 20.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree; index empty (`git diff --cached --quiet` exit 0).
- Input snapshot `f1d0105806e5441ed1763b7bfa12909cb4e884d046c6b2e1084b3a26ed8ffdae`; `run_state.py snapshot --project .` reproduced it before this receipt, and `run_state.py check --run-id engine-openspec-validate` exited 0. This receipt is under the helper-excluded `docs/agents/runs/` path.
- Author `opencode/deepseek-v4.1-flash-free` (agent `factory_reviewer`, host `black`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**No blocking findings.**

The three claimed final corrections are accurate and sufficient for their stated purpose. `test/compat.rs` genuinely exercises all 24 orderings of the four supported units and passes; the CI permission wording now describes the Rust test's actual selected-file, capability-directory and preflight coverage; the fixed collection count was removed in favor of a receipt pointer; and the 43-case predecessor is now described as non-retained rather than as a byte-identity claim. Counts for 36 tests, 450 generated entries, 180 differential comparisons, 24 permutations, 20 evaluation cases and the plugin check are consistent with the tree and with the evidence I could re-execute. Remaining items are record/evidence-precision notes, not source, test or documentation overclaims.

## Scope reviewed

Read the actual current files: `test/compat.rs`, `test/differential.py`, `src/{main,compat,spec_parser,validation_core,validation_schema}.rs`, `test/fixtures/{i3-validator-fixtures.json,i3-validator-fuzz.json}`, `.github/workflows/engine.yml`, `pentapro/changes/openspec-validation/{change,product,project,production,proof,process}.md`, `HANDOFF.md`, `run.json`, the prior `review-i3-09.md`, `spec-confirm-i3-08.md`, `verification-i3-08.md`, and `validator-fixture-evidence.md`. File mtimes show that since snapshot `423a9e41` only `test/compat.rs` (2026-12-02 04:40) and documentation (2026-12-02 04:41) changed; `src/*` (2026-11-27/29) and `test/differential.py` (2026-11-30) are unchanged. I did not trust summaries for counts or test outcomes.

## Corrections verified

1. **24-permutation test is genuine, not tautological.** `test/compat.rs:486-540` defines `permute` over four distinct units (`alpha`, `--type spec`, `--json`, `--strict`), asserts `permutations.len() == 24` at `:520`, and runs every ordering at `:521-527`, requiring exit 1 and `items[0].valid == false`. The fixture is warning-only (`SPEC`, `:48`), so `--strict` must be honored in every position; `v` unwraps JSON (`:45-47`), so an ignored `--json` would panic; an ignored `--type` or ID would produce the documented exit-2 syntax refusal. A parser accepting only one order would fail 23 cases. `cargo test --locked --offline` ran the compatibility binary and passed all 17 tests, including `validate_options_permute_and_discovery_precedes_name_guard`. This is engine-level order acceptance; it does not compare per-order output with the oracle, and every permutation includes `--strict` (finding 4).
2. **CI permission under-description is resolved.** `proof.md:34` and `HANDOFF.md:17` now say the Rust test covers selected-file EACCES, capability-directory EACCES and the four documented preflight refusals in CI, with live oracle parity remaining differential-only. `test/compat.rs:263-321` asserts exactly those branches (selected `spec.md` `EACCES ... open`, `openspec/specs/alpha` `EACCES ... scandir`, and exit-2 `unsupported root selection\n` for `specs`, `changes`, `config.yaml`, `openspec`), and `.github/workflows/engine.yml` runs `cargo test --locked` on `ubuntu-24.04`. This is a workflow-configuration claim, not an observed hosted CI pass (`HANDOFF.md:55`).
3. **Count wording is accurate.** `cargo test` reproduced 7 unit + 12 native CLI + 17 compatibility = 36 passed. `src/validation_core.rs:214-238` executes all 450 generated entries through `validate_content`, supporting "450-case generated matrix". `proof.md:34`'s 180 differential comparisons, 24 permutations, 20 evaluation cases, plugin check and `git diff --check` are consistent with the harness, the test, `scripts/run_skill_evals.py --check-cases` (20), `scripts/package_plugin.py --check` (passed) and `git diff --check` (exit 0). The collection validator reports 0 issues.
4. **Non-retained 43-case predecessor is now described honestly.** `HANDOFF.md:14` says the superseded 43-case artifact "was compared before replacement and is not retained separately." This removes the unprovable byte-identity claim from `spec-i3-08` F2 and does not assert that the predecessor remains available. The comparison itself is self-reported provenance (finding 5); the stronger verified property from the prior round (45 current cases byte-identical to a fresh pinned capture) is unaffected.

## Findings — informational, non-blocking

### INFORMATIONAL 1 — Gate snapshot and evidence fields still name the prior round

`run.json:26`, `:35` and `:44` still carry snapshot `423a9e41…`, while the `reason` fields at `:28`, `:37`, `:46` and `next_action` say the final gates are for `f1d0105806e5`. The `evidence` fields at `:27`, `:36`, `:45` still point to `spec-confirm-i3-05.md`, `verification-i3-06.md` and `review-i3-06.md`, not this round's receipts. Impact: the packet's statement that gates are pending "for this snapshot" is not yet reflected in the record; when this round's receipts land the orchestrator must update both the snapshot and the evidence for all three gates. Because the gates remain `pending`, there is no false pass. Orchestrator-only bookkeeping.

### INFORMATIONAL 2 — The "current gate receipt" count pointer is not current

`proof.md:34` says exact Markdown/link counts are "recorded in the current gate receipt and grow as factory receipts are added." The latest verification receipt, `verification-i3-08.md:43`, records 415 Markdown files / 1513 local links/anchors / 26 version checks / 0 issues for `423a9e41`; `run.json:36` still points at `verification-i3-06.md`; at check time the tree validated 418 Markdown files (419 including this receipt) / 1513 links / 26 version checks / 0 issues. No fixed count is misstated and the growth caveat is explicit, so this is a pointer-precision note rather than an overclaim. Naming the latest receipt or stating the current counts would close it.

### INFORMATIONAL 3 — The permutation criterion still reads as pending in the plan section

`proof.md:30` says "During acceptance, generate tests for every supported single-occurrence option permutation…", while `proof.md:34` reports that the compatibility test now covers all 24. The plan/criterion and the evidence are consistent—the criterion is satisfied—but during consolidation the plan wording should be marked satisfied so a reader does not infer the work is still outstanding.

### INFORMATIONAL 4 — The permutation test's scope is engine-level and all-strict

Every one of the 24 sequences in `test/compat.rs:511-527` includes `--strict` and uses one warning-only fixture, so the test asserts order acceptance, JSON emission, strict failure and required ID/type, but not non-strict outcomes per order or per-order oracle equality. This matches the documentation's wording ("covered by the compatibility test") and the prior ad hoc 24/24 oracle probe recorded in `spec-confirm-i3-08` on the unchanged implementation. No defect; the distinction matters only if "covered" is later read as oracle parity.

### INFORMATIONAL 5 — The 43-case comparison remains self-reported

`HANDOFF.md:14` now correctly says the predecessor is not retained, but "was compared before replacement" cannot be independently re-derived from the tree. The prior round proved the stronger property that all 45 current cases are byte-identical to a fresh pinned capture; the literal predecessor comparison should be treated as provenance, not independent evidence.

### INFORMATIONAL 6 — Prior durable-coverage and provenance notes persist

The no-BOM twins required by `HANDOFF.md:107` are still not in the 45-case corpus (`validator-fixture-evidence.md:24` keeps them separate); the RED-before BOM observation is self-reported, now explicitly disclosed at `proof.md:34` as not retained; and `implementation.md` still carries 43-fixture counts, correctly labeled historical at `HANDOFF.md:138`. These are coverage/provenance gaps, not current behavior defects.

### INFORMATIONAL 7 — Hosted CI was not executed

`HANDOFF.md:55` states hosted CI has not run for the uncommitted snapshot. `proof.md:34`'s "in CI" is a statement about the workflow definition, which does run `cargo test --locked`; local `cargo test`, `cargo fmt --all --check` and Clippy passed. Do not read the wording as a hosted CI pass.

## Prior notes check

| Note | Status on this snapshot |
|---|---|
| CI permission under-description (`review-i3-09` 1) | Resolved: `proof.md:34` and `HANDOFF.md:17` now describe both EACCES branches and the four preflight refusals in CI; live parity remains differential-only. |
| 24-permutation coverage (`spec-i3-08` F3) | Resolved: `test/compat.rs:486-540` runs 24 distinct orderings and passes; the docs now claim exactly that. |
| Gate snapshot/evidence binding (`review-i3-09` 2) | Not resolved: `run.json:26,35,44` and `:27,36,45` still name the prior snapshot and older receipts (finding 1). |
| Collection-count wording (`review-i3-09` 3) | Partially resolved: the fixed count is gone and growth is acknowledged, but "current gate receipt" is not the current snapshot's receipt (finding 2). |
| 43-case predecessor (`spec-i3-08` F2) | Addressed in wording: non-retention is stated and byte-identity is no longer claimed; the comparison remains self-reported (finding 5). |
| No-BOM twins (`review-i3-09` 4) | Remains (finding 6). |
| RED-before self-check (`review-i3-09` 5) | Remains, now explicitly disclosed as not retained (finding 6). |
| Historical `implementation.md` counts (`review-i3-09` 6) | Remains, correctly labeled historical (finding 6). |
| Exact JSON bytes/key order/LF (`review-i3-09` 7) | Unchanged and not re-executed this round; `test/differential.py` is unchanged since `423a9e41`. |
| Node 24 evidence (`spec-i3-08` 4) | Prior `423a9e41` evidence; not re-executed this round. |

## Checks performed

All commands from the repository root. Rust checks used `CARGO_TARGET_DIR=/tmp/opencode/review-i3-10-target`. The host restarted during the review; the temporary target directory and the oracle checkout under `/tmp/opencode/openspec-oracle` were no longer present afterward, so the oracle-dependent probe could not be run (see Limits).

| Check | Result |
|---|---|
| `run_state.py snapshot --project .` | `f1d0105806e5…ffdae` at `3ab2841c…`, matching the supplied input |
| `run_state.py check --run-id engine-openspec-validate` | exit 0 |
| `cargo test --locked --offline` | exit 0: 7 unit + 12 native CLI + 17 compatibility = 36 passed, 0 failed; the permutation test passed |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0, no warnings |
| `scripts/validate_collection.py` | exit 0: 418 Markdown files at check time (419 including this receipt), 1513 local links/anchors, 26 version checks, 0 issues |
| `scripts/run_skill_evals.py --check-cases` | exit 0: 20 evaluation cases validated |
| `scripts/package_plugin.py --check` | exit 0: PentaPro plugin metadata checked |
| `git diff --check` / index | exit 0 / index empty |
| Direct 24-permutation Engine-vs-oracle probe | **not run**: `/tmp/opencode/openspec-oracle` was absent after the host restart |

## Limits

- The pinned oracle checkout at `/tmp/opencode/openspec-oracle` (and the temporary Cargo target) disappeared during the host restart. I could not run a fresh Engine-vs-oracle comparison, including the 24-permutation probe. The current documentation's 24-permutation claim is about the compatibility test, which I did execute; the prior `423a9e41` oracle parity for those permutations and the 180-case differential remain prior-receipt evidence on unchanged `src/` and `test/differential.py`.
- I did not re-run the 180-case differential, the corpus/fuzz regeneration, the permission differential, the six-way concurrency control, the wrong-SHA/dirty negative controls or the mode-0111 EACCES probe. `src/` and `test/differential.py` are unchanged since `423a9e41`; only `test/compat.rs` and documentation changed.
- Linux x86_64, uid 1000, Rust/Cargo 1.100.1, Node `v26.10.0` and `v24.22.3` only. Hosted CI, Windows/macOS, non-owner/group permissions, both-discovery-failure timing, transient writes and hostile races were not exercised.
- I did not independently revert the BOM correction to reproduce the RED observation; that claim remains provenance.
- Provider-side model/effort and token usage are unknown; the requested model is shown above.
- This is an independent review receipt, not developer acceptance, not the verification gate and not consolidation. Only the orchestrator updates `run.json`/`events.jsonl`; no source, test, fixture, contract, `HANDOFF.md`, run record or Git state was modified. The required local `AGENTS.log` entry was appended per repository instructions.

## PDSA

- **Plan:** verify the three claimed final corrections against the actual diff and current files; re-check the `review-i3-09`/`spec-i3-08` notes; decide whether the 24-permutation test is genuine; look for stale counts, unprovable predecessor claims and CI overclaims; use targeted checks rather than the verifier's full suite.
- **Do:** read the current tests, source, pillars, handoff, record and prior receipts; ran `cargo test`, fmt, Clippy, the collection validator, eval-case check, plugin check, `git diff --check`, snapshot/check; inspected the permutation generator and the `v` JSON helper; attempted a direct 24-permutation oracle probe.
- **Study:** all re-executable counts reproduced (36 tests, 17 compatibility tests, 450-entry unit matrix, 20 eval cases, 0 collection issues); the 24-permutation test is genuine; the CI wording is resolved; the 43-case wording no longer overclaims. Unexpected result: the host restart removed `/tmp/opencode/openspec-oracle`, so the fresh oracle probe was blocked; prior evidence and the unchanged source were used instead. The gate snapshot/evidence fields and the "current gate receipt" pointer remain the main record-hygiene items.
- **Act:** no repository correction made (read-only role); findings routed to the orchestrator/consolidation. No same-failure retry was needed beyond reporting the missing oracle.

**Lesson candidate (English, for the orchestrator):** Context: a final documentation correction claimed that N option permutations were "covered" after adding a durable test. Evidence: the test genuinely ran all N orderings, but it asserted engine behavior only, and a host restart removed the oracle before a fresh parity probe. Cause (confidence: high): the prose did not distinguish engine-level acceptance coverage from oracle parity, and evidence lived only under `/tmp`. Correction/result: verified the engine-level claim from the test and the prior parity receipt, and reported the missing oracle as a limit rather than inventing a pass. Prevention: state whether "covered" means CI/engine acceptance or live oracle parity, and keep required evidence on a durable path or record its hash before any long review. Limits: does not apply when the implementation or harness changed after the prior parity run.
