# I6 spec review 15 — final contract gate

- Run: `engine-task-state`, record v32.
- Invocation: `spec-i6-15` (task `i6-spec-review-15`), role `factory_spec`.
- Input snapshot: `2e67320e84c1d6c9ca15d6d179eb1fe28a5bac3dae090e55be9da4f933f35e4a`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS** — G-SPEC-REVIEW can pass on this snapshot.
- Read-only: no repository file, index or Git state changed. `git status --porcelain` had the same 28 entries before and after.

## Confirmation

1. Gate-state ownership — PASS. `index.md:28` says I6 is open, records the developer-approved `I6-D-01..22` set, records SL1–SL6 as implemented, and states "Gate state is tracked only in the run record." `index.md:59` and `engine-roadmap.md:28` record implementation and remaining re-review/verification/review without asserting a passed review. No "G-SPEC-REVIEW passed" or "reviewed contract" claim remains in the current I6 index/roadmap text. `run.json` v32 is the authoritative spec-gate state.
2. D-22 range and D-07 coherence — PASS. Current records consistently use `I6-D-01..22` (`change.md:3,6,10,12`; `process.md:17,46,57,66,89,93`; `proof.md:21`). `process.md` has exactly 22 numbered decisions; no `I6-D-23+` exists. The only `I6-D-01..21` references are historical findings reports. D-07 correctly records the approved `time` 0.3.x preference, the permitted in-tree fallback, and that `time` was not added. Actual state matches: `Cargo.toml` has `sha2 = "0.10"` and target-scoped `libc = "0.2"`, no `time`; `src/time_util.rs` exists; `project.md:334` permits the in-tree alternative.
3. Required-command set — PASS. `production.md:9-17` and `proof.md:103-113` use the same required commands; `production.md:17` points to `proof.md#required-commands-fixed-snapshot` for the complete set. `test/differential.py` exists and its usage is `ENGINE_BIN OPENSPEC_BIN NODE_BIN`, matching both blocks. No `test/differential_i6.py` gate remains; only negative/historical mentions. D-22 supersedes only that separate-script expectation.
4. B2-B5 attribution — PASS. `change.md:12` separates the developer-approved `I6-D-22` from "the remaining drift was corrected as review-driven fixes." `process.md:89` labels D-22 as developer-approved. `G-DECISIONS` in `process.md:57` and `proof.md:21` remains scoped to `I6-D-01..22`/`I6-X-02`/dependencies and does not present the review-driven B2-B5 corrections as developer requirements.
5. Links, anchors, requirements, contradictions — PASS. A link/anchor check over all seven contract files plus `index.md` and `engine-roadmap.md` found 0 broken links or invalid anchors. D-22's named tests exist (`test/run_state.rs:261`, `test/events.rs:247`, `test/receipts.rs:186`). No unapproved requirement or new decision was introduced. `oracle-matrix.md:3` is conditional and defers gate state to `run.json`. The B23 source fix is consistent with the existing evidence rule (`project.md:155`, `I6-EVID-11`, `I6-RECEIPT-20`, SC03).

## Non-blocking notes

- Inherited execution-status drift: `process.md:47` (`I6-P6 ... Pending`) and `process.md:58` / `proof.md:22` (`G-IMPL ... Pending`) still conflict with `run.json` (`i6-implement`/`i6-sl*` done) and the index/roadmap "SL1–SL6 implemented" text. Reviews 13/14 recorded this as a pre-existing flow gap; reconcile at acceptance/consolidation or label those cells "tracked in `run.json`." It is not a G-SPEC-REVIEW pass claim.
- `run.json` gate labeling: `spec-review-12` carried review-14 evidence and a failed status; there was no explicit gate row for reviews 13/14; `spec-review-15` was a running task, not a gate. Orchestrator-owned bookkeeping; the record remains authoritative but the ID/evidence pairing can mislead.
- Review-history lag: `change.md:12` links reports 01-13 and does not link review 14; `process.md` flow steps stop at review 11. Not contradictory, but the narrative lags the run record.
- Phase wording in the index: `index.md:28` "under final spec re-review" is a phase restatement. It is true now and is not a passed-review claim, but it will go stale at gate closure; prefer linking `run.json` without restating the phase.
- Build-block scope: `production.md`'s build/check block is a subset of `proof.md`'s required set (no per-target tests, `verify.sh` or `git diff --check`). It cross-references proof, so it is not contradictory; verifiers should use proof's full block.
- Design-text drift: `project.md:15-50` still shows a planned module tree (`clock.rs`, nested `run/` modules) that differs from the actual flat `src/run_state.rs`/`src/time_util.rs` layout. Behavior is governed by the matrix; this is inherited design text, not a new requirement.
- B23 scope: only spot-checked here. `src/plan.rs` now rejects a final symlink with `symlink_metadata` before `canonicalize`, and `test/plan.rs:642,674` covers receipt/document final symlinks. Full Rust verification remains `verify-i6-07` scope.
- The snapshot still contains unrelated working-tree changes (plugin manifests, `README.md`, `package.json`, some skills files); preserve them and do not attribute them to I6.

## Checks performed

- Full reads of `change.md`, `product.md`, `project.md`, `production.md`, `proof.md`, `process.md` and `oracle-matrix.md`; targeted reads of `index.md`, `engine-roadmap.md`, `run.json` v32, `spec-review-i6-13.md` and `spec-review-i6-14.md`.
- `run_state.py check`: rc=0, record v32; `run_state.py snapshot`: fingerprint `2e67320e…`, HEAD `77958ec2…`.
- Link/anchor script across the nine relevant Markdown files: 0 bad links, 0 bad anchors.
- Range/ID greps: 22 decisions; no current `I6-D-01..21` outside historical findings; no `I6-D-23+`; no positive `test/differential_i6.py` requirement.
- `Cargo.toml`/`Cargo.lock`/`src/time_util.rs` inspection; D-22 test-name and B23 source/test spot-checks.

## Not performed

No cargo build/test/clippy/fmt, `verify.sh`, differential run, or deep Rust-quality review. No independent validation of the developer's D-22 approval beyond the assignment and run-record evidence. No byte-level diff of prior snapshots. No acceptance, commit, push or publication authority inferred.

## PDSA / lesson candidate

Plan: confirm the B3 residual correction, B2-B5 attribution, D-22/D-07, command ownership and link/anchor integrity on `2e67320e` without editing. Do: full pillar reads, record/snapshot checks, range greps, link/anchor validation and targeted B23 consistency checks. Study: all five gate confirmations hold; the only material status inconsistency is the inherited `I6-P6`/`G-IMPL` drift, previously accepted as a flow gap. Act: no edits; returned this gate report.

Lesson candidate: a living process index that restates the current review phase ("under final spec re-review") remains a latent stale-state source even after an explicit "passed" claim is removed. Prevention: in process indexes, name the change and link the run record without describing the current gate phase. Confidence: high; limits: single-run observation; no behavioral test.
