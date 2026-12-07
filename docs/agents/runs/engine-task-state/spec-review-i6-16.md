# I6 spec review 16 — final reconciliation

- Run: `engine-task-state`, record v41.
- Invocation: `spec-i6-16` (task `i6-spec-review-16`), role `factory_spec`.
- Input snapshot: `ae3ce291f32b3e3eb4aa2c27b80a5f2edc5cbdabd2981f6bc9d56898ca7a1344`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — G-SPEC-REVIEW can pass on this snapshot.
- Blocking findings: none. The contract text is unchanged since `spec-i6-15`; the only non-run drift is source/test code from `fix-i6-07`/`fix-i6-08`.
- Read-only: no repository, index or Git state changed.

## Contract-change finding

No contract change found. Evidence:

- `find . -newermt "2026-12-06 21:13:20"` (excluding `.git/`, `target/`, `docs/agents/runs/`) returned exactly ten paths: `src/{events,plan,receipts,run_state,tdd}.rs` and `test/{events,plan,receipts,run_state,tdd}.rs`. No contract, index or roadmap file is newer than the `spec-review-i6-15` report (21:13:20).
- All seven contract files, `index.md` and `engine-roadmap.md` have mtimes between 17:25 and 20:59:58, before the `2e67320e` review.
- `fix-i6-07.md`/`fix-i6-08.md` state no contract changes; their snapshot chain is `2e67320e → 26421213 → ae3ce291` from source/test edits.
- Review-15 quoted strings still match byte-for-byte: `index.md:28` "under final spec re-review"; `process.md:47` `I6-P6 … Pending`; `process.md:58`/`proof.md:22` `G-IMPL … Pending`; `process.md:89` D-22 wording; `change.md:12` attribution split. `process.md` has exactly 22 numbered decisions; no current `I6-D-01..21`; no `I6-D-23+`.

Limit: no stored per-file byte snapshot of `2e67320e` exists (the gap review 13 recorded). The conclusion rests on path inventory, mtimes, report content and unchanged quoted text, not a cryptographic per-file diff. Current hashes were recorded for future pinning:

```
1aff4152… change.md        641fcc60… oracle-matrix.md   a5c65e7f… process.md
36d6b689… production.md    c6244813… product.md        38a03dee… project.md
f9be661b… proof.md         c9c38545… index.md          6fea51b4… engine-roadmap.md
```

## Confirmations

| Check | Result |
| --- | --- |
| Requirements/decisions/authority unchanged since spec-i6-15; drift only source/test | PASS |
| I6-D-01..22 approval range | PASS — all current authority text uses D-01..22; exactly 22 decisions; D-22 labelled developer-approved |
| D-07 coherence | PASS — approved `time` preference and selected in-tree fallback recorded; no `time` in `Cargo.lock`; `src/time_util.rs` exists; `Cargo.toml` has only `sha2` and target-scoped `libc` added |
| Proof/production command consistency | PASS — overlapping commands identical; `production.md:17` resolves to `proof.md#required-commands-fixed-snapshot`; only negative mentions of `differential_i6.py`; `test/differential.py` exists with matching usage |
| Gate-state ownership | PASS — process/proof/change/index/oracle-matrix defer G-SPEC-REVIEW to `run.json`; no "G-SPEC-REVIEW passed" claim elsewhere |
| Links/anchors | PASS — 83 internal links across nine files, 0 broken files, 0 missing anchors |
| Unapproved requirement / new decision | PASS — none; D-22 is the only post-review decision and is developer-approved |
| Duplicated gate state | PASS for G-SPEC-REVIEW (single owner); stale non-spec gate cells noted below |

## Run-record consistency

`run_state.py check` rc 0, v41, snapshot equal to actual. `verify-i6-09` passed on `ae3ce291` (report exists, PASS, SL6 explicit partial); `review-i6-03` passed on `ae3ce291` (report exists, PASS WITH NON-BLOCKING NOTES). Both match the record snapshot and each other. Pending spec gate (`spec-review-12`, snapshot `2e67320e`, evidence `spec-review-i6-15.md`) was truthful. No gate row overstated a pass; every gate snapshot matched its report input. `blockers` and `next_action` matched the evidence; `state: VERIFY`, `i6-accept-close` pending.

## Non-blocking notes (orchestrator action)

1. Stale execution-status text conflicts with the record: `process.md:47` (`I6-P6 Pending`), `process.md:58-60`/`proof.md:22-24` (`G-IMPL`/`G-VERIFY`/`G-REVIEW` Pending), `index.md:59` and `engine-roadmap.md:28` ("verification/review pending") remain unchanged, while v41 records implementation done, `verify-i6-09` passed and `review-i6-03` passed. Inherited, conservative rather than a false pass; must not remain silently contradictory at acceptance. Sequencing caution: `index.md`/`engine-roadmap.md` are inside the snapshot, so editing them after recording the gate pass invalidates that pass under `proof.md:42`/run-state validation. Reconcile before the final gate snapshot, or label the cells "tracked in `run.json`" and re-gate.
2. Gate ID/evidence pairing: `spec-review-12` carries `spec-review-i6-15.md`; there is no gate row for reviews 13-16, and this invocation exists only as the running task/event `spec-i6-16`. When recording, prefer a `spec-review-16` row (snapshot `ae3ce291`, evidence `spec-review-i6-16.md`) over reusing `12`. Helper validation passes either way.
3. Stale task/reason pointers: task `i6-review` is `done` but evidenced by the failed `review-i6-01.md`; later `i6-review-02/03` carry the passes. Historical gate reasons still say "verify-i6-08 pending"/"review-i6-03 pending". Bookkeeping only.
4. Narrative lag: `change.md:12` links reviews 01-13 only (not 14/15/16); `process.md` flow stops at review 11/12. Pre-existing.
5. Inherited notes remain valid and unchanged (not blockers): `test/differential.py` unrun (no pinned OpenSpec `f1cd852f…`), SL6 partial; human non-`--json` output compact JSON vs `I6-R28`/`I6-BOUND-05`; summary invocation-array order differs from Python (contract does not mandate order); `receipt verify --repo` unused; deterministic receipt temp name; recursive `strict_json`; Linux-only assumptions. Acceptance must record any divergence rather than claim full conformance.

## Checks performed

Full reads of the seven contract files, `index.md`, `engine-roadmap.md`, `run.json` v41; `spec-review-i6-14/15`, `review-i6-02/03`, `verification-i6-09`, `fix-i6-07/08`, `spec-review-i6-13` header. `run_state.py snapshot` → `ae3ce291`, HEAD `77958ec2`; `run_state.py check` rc 0, v41, history monotonic 1→41, contracts and gate evidence paths exist, no passed gate off-snapshot or without evidence. Inventory/mtime drift sweep after 21:13:20 → only the ten `src/`/`test/` files. Link/anchor checker → 83 links, 0 bad. Greps for decision count/range, `D-23+`, `differential_i6`, gate-status phrases, approval/authority, parity claims. `Cargo.toml`/`Cargo.lock`/`src/time_util.rs` inspection; D-22 test-name existence. Gate/report snapshot cross-check → all 21 gate rows matched. `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty; `git diff --check` rc 0.

Not performed: no cargo build/test/clippy/fmt, `verify.sh`, differential run or implementation-quality review; no independent revalidation of the D-22 approval beyond the assignment/record; no byte-level copy of `2e67320e`.

## No file changes

Start/end fingerprint identical (`ae3ce291`); HEAD unchanged; working-tree status identical at 28 entries; Git index untouched.

## PDSA / lesson candidate

Plan: prove contract identity unchanged since `2e67320e`, then recheck D-01..22/D-07, command ownership, links, gate claims and record consistency on `ae3ce291` read-only. Do: full contract reads, helper snapshot/check, mtime/inventory sweep, hashes, link/anchor scan, range greps, gate/report matrix. Study: no contract edit after review 15; all confirmations hold; the record's passed gates align with evidence; residual issues are inherited stale execution-status text and gate bookkeeping. Act: no edits; returned PASS WITH NOTES with the re-gate sequencing constraint.

Lesson candidate: a spec re-gate caused only by source changes still needs cryptographic proof that contract files did not change; the whole-tree fingerprint cannot separate them, and mtime/inventory alone is strong but not tamper-proof. Prevention: persist a SHA-256 manifest of the contract files in the gate report/reason at every pass, so a later reconciliation can assert unchanged bytes and immediately detect post-gate contract edits. Confidence: high; limits: single-run observation, no adversarial mtime manipulation tested.
