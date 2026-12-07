# I6 spec review 13 — G-SPEC-REVIEW reconciliation

- Run: `engine-task-state`, record v27.
- Invocation: `spec-i6-13`.
- Input snapshot: `587634d4fd404f0107a0125984685dc87d8508f4ce8f81a59bc479fa8eb18080`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL**
- G-SPEC-REVIEW is not review-complete on this snapshot.
- Read-only: no repository file, index or Git state changed. `git status --short` had 28 identical entries before and after. `run_state.py check` returned 0 with record v27/snapshot `587634d4`/HEAD `77958ec2`.

## Blocking findings

### B1 — Contract edited after spec-i6-12; unapproved decision added

`pentapro/changes/2026-12-06_engine-task-state/process.md` (mtime 19:25 local / 22:25Z) and `proof.md` (same) were rewritten after review 12 completed (21:40Z). Content proof: the new item 22 cites test names that could not exist at the reviewed snapshot.

- `process.md:89` adds **I6-D-22 "Embedded differential evidence"**, stating I6 differential checks live in Rust integration suites and "supersedes the proof command list".
- Every approval/authority record still bounds approval at **I6-D-01..21** (`change.md:3,6,10`; `process.md:17,46,57,66,93`; `proof.md:21`). The decisions list now contains 22 items. No developer approval for D-22 is recorded in `run.json`; `i6-decisions` cites the original approval only.

Consequence: the contract reviewed at `1c352acf` is not the contract now being gated.

### B2 — Required-command contradiction (`proof.md` vs `production.md`)

`production.md:15` still requires `python3 test/differential_i6.py <engine> <python>`. That file does not exist in `test/` and never existed in Git history. `proof.md:101` says it is not used, and the required-commands block (`proof.md:107-112`) omits it. A verifier following `production.md` is blocked; the contract has two owners for the same evidence command. This is introduced or left unreconciled by the post-review edit, not by the B14-B22 code fixes.

### B3 — Declared contract and governing guide changed post-review with duplicated gate state

`pentapro/process/engine-roadmap.md` (a contract in `run.json`, mtime 19:03 local / 22:03Z) changed the I6 row from `Planejado` to "Ativa — implementação SL1–SL6 concluída; verificação/revisão pendentes". `pentapro/process/index.md:59` (same write) adds an I6 paragraph asserting **"G-SPEC-REVIEW passed"**, implementation complete and "Python differential coverage for run/event/receipt formats". This:

- duplicates gate state outside the authoritative `run.json`, the class review 11 blocked;
- pre-empts `verify-i6-06` with a parity claim that `verify-i6-05` B14 falsified for the prior snapshot;
- is stale the moment reconciliation is pending.

### B4 — Decision text contradicts the approved dependency record (I6-D-07)

`process.md:74` now says "Add `time` 0.3.x … Implementation selected the in-tree `time_util` fallback; the `time` crate was not added." `change.md:10` and `proof.md:21` still list `time` among approved dependencies; `Cargo.toml` contains only `sha2` and target-scoped `libc`. `project.md:334` permits an in-tree alternative, so this may be an allowed selection, but the decision text is self-contradictory and the approval/authority record was not reconciled. As written, the decisions record does not state one coherent requirement.

### B5 — Gate evidence text asserts a false premise

`run.json` spec-review-12 reason ("implementation-only source changes require fresh snapshot reconciliation") and the `spec-i6-13` dispatch reason are contradicted by B1-B3. Per `proof.md:28`, a gate cannot pass on a different fingerprint; `spec-review-12` correctly stays `pending`, but its reason misstates the cause and would mislead the next reviewer.

## Corrections required before G-SPEC-REVIEW can pass on 587634d4

1. Resolve I6-D-22 with explicit developer authority: either (a) record approval for the added decision, update `change.md` authority/approved-decision range and G-DECISIONS evidence, or (b) remove it and restore the reviewed differential-evidence requirement. Then make `proof.md` and `production.md` state one required-command set (create/restore `test/differential_i6.py`, or remove it from `production.md` and point to the embedded suites).
2. Correct `I6-D-07` to a single coherent statement of the selected timestamp implementation and reconcile `change.md`/G-DECISIONS with the actual `sha2`/`libc`/`time_util` state.
3. Remove gate-state and electronic parity assertions from `index.md`/roadmap, or move them to closure and keep them factual and conditional; keep `run.json` the sole gate-state owner.
4. Record a narrow spec review of the corrected contract on the resulting snapshot and have the orchestrator set G-SPEC-REVIEW passed at that snapshot; correct the spec-review-12 reason text.
5. `verify-i6-06` should not be treated as verifying a review-complete contract until 1-4 are resolved (it may still run, but its evidence would target an ungated contract).

## Contract/snapshot evidence checked

- `spec-review-i6-12.md`, `spec-findings-i6-12.md`, `verification-i6-05.md`, `run.json` v27, `events.jsonl` (timeline: review 12 completed 21:40Z; roadmap/index written 22:03Z; process/proof written 22:25Z; verify-i6-01 dispatched 22:04Z).
- Full reads of `change.md`, `process.md`, `proof.md`, `production.md`; targeted reads of `project.md`, `product.md`, `oracle-matrix.md`.
- Unchanged since before review 12: `change.md` (18:38), `product.md` (17:25), `project.md`/`oracle-matrix.md` (18:30), `production.md` (18:25) — requirement IDs, SC01-SC08 and scope text appear unchanged, but no byte-level copy of `1c352acf` exists, so no byte-diff was possible. Post-review edits are proven by timestamps plus content (D-22 references build-time tests).
- B14-B22 fixes: `fix-i6-05` evidence lists only `src/*` and `test/*`; those are not contract text. The contract edits in B1-B4 are not recorded against `fix-i6-05` or any slice — an attribution gap. The fixes themselves did not touch change/product/project/oracle-matrix; the contract writers did.
- No numeric gate status remains in the contract gate cells (review 12's PASS condition still holds for that narrow point).

## Non-blocking notes

- `change.md:12` review history stops at 11 and does not record review 12 (PASS WITH NOTES); pre-existing, truth deferred to `run.json`.
- `process.md` flow steps stop at review 11; reviews 12/13 are not represented (pre-existing note).
- `oracle-matrix.md` status line "draft contract under spec review" is stale after the gate pass.
- `process.md` I6-P6/I6-P7 still `Pending` while implementation is reported complete; reconcile at acceptance/consolidation rather than editing reviewed text now.
- Snapshot contains unrelated working-tree changes (`README.md`, `package.json`, plugin manifests, `skills/software-factory/*`, `skills/software-delivery/*`, `skills/setup-pentapro/references/sources.md`) written 18:49-19:03, outside I6 scope and not part of the contract. Preserve them; do not attribute them to I6 or use them as I6 evidence.
- Did not review Rust quality, run cargo/clippy/tests, `verify.sh`, or the full suite (verify-i6-06 scope). No acceptance authority was inferred.

## PDSA / lesson candidate

Plan: verify the contract matches `1c352acf`, confirm source-only drift, re-affirm the gate. Do: compared snapshots, record, gate reasons, file content and timestamps. Study: three contract surfaces changed after the PASS (process/proof/roadmap, plus index governance text), with an unapproved 22nd decision and a proof/production command contradiction. Act: reported corrections; made no edits.

Lesson candidate: a gate-pass snapshot must be pinned per contract file, not only per whole-tree fingerprint. An appended decision and an implementation-selection amendment appeared after a PASS while `production.md` still required a nonexistent differential script; the whole-tree fingerprint hid which files drifted. Store per-file hashes of contract files with each spec gate and treat any post-gate edit as invalidating the gate. Confidence: high; limits: no stored copy of `1c352acf` allowed a byte-diff.
