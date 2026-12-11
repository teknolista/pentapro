# PROCESS — tasks, decisions and authority

## Decisions

| ID | Decision |
| --- | --- |
| I12-D-01 | Crash reconciliation compares observed target hashes with the journal's `before`/`after`; no journal field, status or action state is added. |
| I12-D-02 | New targets publish through a deterministic temp plus atomic `hard_link`; existing targets publish through temp plus `rename`. New-target publication never overwrites; hard-link-unsupported filesystems fail closed. |
| I12-D-03 | The publication state machine distinguishes temp-written (nlink 1), linked (nlink 2, same inode), published (nlink 1 target, no temp) and external interference. An identity-aware cleanup runs before reconciliation, link verification and rollback. |
| I12-D-04 | Managed transaction reads open once with no-follow/nonblocking semantics and verify the handle; `read_absolute` for general inputs is unchanged, and setup target reads adopt the hardened reader. |
| I12-D-05 | Publication, journal writes and removals sync the parent directory on Unix; non-Unix is a documented no-op and no Windows directory-entry durability claim is made. |
| I12-D-06 | A debug-only `PENTAPRO_TX_TEST_CRASH` seam provides named boundaries; release builds contain no new crash path. |
| I12-D-07 | `recover complete` owns move source removal and archive empty-directory cleanup; completion and rollback are idempotent and derive from observed bytes. |
| I12-D-08 | Setup `create` uses the existing `created` flag as plan-created intent: a pending observed `after` with `created=true` is recorded applied; with `created=false` it is a pre-existing skip and is preserved. Setup `recover complete` checks `before` before rewriting `ensure_lines`. |
| I12-D-09 | No multi-file atomicity, empirical power-loss claim, stale-lock aging, new CLI flag, output field, schema value or runtime dependency. |
| I12-D-10 | The compat OpenSpec archive transaction, its crash hook and the parity facade are out of scope. |
| I12-D-11 | For crash recovery, an observed `after` target is treated as the Engine's effect only when the journal does not record it as `skipped`. A recorded `skipped` target is pre-existing and is never removed or rewritten by rollback; an unrecorded `pending` write follows the planned path plus exact `after` hash argument, with the external-identical-file risk recorded. |
| I12-D-12 | Stale publication temps are Engine-owned transient artifacts removed only by explicit recovery with expected-hash and identity gating; journal/backup retention (I7-TX-08) is unchanged. |
| I12-D-13 | I12 consolidation updates the I7/I8 mechanism descriptions affected by I12. The missing I11 baseline consolidation and the stale "only Linux" sentences in `features.md` and `operations.md` are separate documentation corrections. |
| I12-D-14 | Normal and recovery paths both ensure planned target parents with `create_dir_safe` before publication; completion cannot depend on a pre-crash `create_dir_safe` call. |

## Tasks

- [x] I12-T1 — complete the five pillars and behavior/oracle matrix. Owner: orchestrator. Evidence: `pentapro/changes/archive/2026-12-11_engine-transaction-assurance/change.md` and the six linked records.
- [x] I12-T2 — independent spec review; record every finding and apply accepted corrections; mark `I12-SPEC` passed. Owner: `factory-spec`. Evidence: `docs/agents/runs/engine-transaction-assurance/spec-review-i12.md` (`i12-spec-04` PASS WITH NOTES).
- [x] I12-T3 — implement the open-once transaction reader, identity helper and directory-sync helpers (`src/platform.rs`, `src/closeout/mod.rs`, `src/run_state.rs`).
- [x] I12-T4 — implement deterministic no-clobber/replace publication, the two-link state machine and stale-temp cleanup.
- [x] I12-T5 — implement closeout reconciliation, move/empty-directory completion and the completion/rollback matrix (`src/closeout/transaction.rs`, `archive.rs`, `consolidation.rs`).
- [x] I12-T6 — implement setup target reads, observed-hash reconciliation, I8 create idempotency and pre-write preconditions (`src/setup.rs`).
- [x] I12-T7 — add the debug-only fault seam and the closeout/setup crash matrices, including two-link and rollback stages.
- [x] I12-T8 — add publication/read unit tests, Windows-target coverage and durability evidence.
- [x] I12-T9 — run local and cross-target gates and fix in-scope failures; CI is tracked separately as `i12-ci`. Evidence: `docs/agents/runs/engine-transaction-assurance/implementation-evidence.md`.
- [x] I12-T10 — independent verification and review on the fixed snapshot. Evidence: `docs/agents/runs/engine-transaction-assurance/verify-i12-06.md` and `review-i12-06.md` (rounds 1–6 recorded alongside them).
- [x] I12-T11 — present acceptance, consolidate and archive as authorized, including the affected mechanism documentation. Evidence: this archived change and the run record; commit/push state is owned by the run operations.

Implementation evidence for I12-T3–T9 is recorded in `docs/agents/runs/engine-transaction-assurance/implementation-evidence.md`; the run record owns the gate stamps.

## Spec-review gate

`I12-SPEC` is **passed** on the revised contract. Rounds `i12-spec-01` (5 blockers), `i12-spec-02` (4 blockers) and `i12-spec-03` (2 blockers) returned FAIL and their findings were corrected. Round `i12-spec-04` returned **PASS WITH NOTES** with no blocking finding; the ten non-blocking notes were applied as wording/test clarifications without changing a normative requirement. The reviewed contract snapshot was `3df74ee8…`; later edits to this directory were status, evidence and wording clarifications only, re-checked in verification/review round 6 and recorded in the run gate reason. Evidence: `docs/agents/runs/engine-transaction-assurance/spec-review-i12.md`. Implementation was authorized for this increment.

The reviewer verified the cleanup read path, publication/two-link state machine, staged-path index, namespace stages, skip-vs-write state precedence, parent creation, `created` plan-intent compatibility, read/mode assertions, durability limits and platform scope. Remaining limitations are recorded in PRODUCT/PROOF and do not block implementation.

## Stop conditions

Stop and report if:

- the design needs a new dependency, CLI flag, output field or journal field without explicit approval;
- no-clobber publication cannot be implemented portably without weakening the fail-closed behavior;
- the crash matrix cannot distinguish a missed boundary from a correct recovery;
- an external change can still be overwritten before the conflict is reported;
- the two-link cleanup cannot prove same-identity ownership before removing a temp;
- a journaled `skipped` target can be removed or rewritten by rollback;
- completion from `after-journal`/`after-begin` cannot create the planned target parents;
- the durability ordering cannot be established on the certified Unix targets;
- the debug seam changes release behavior;
- a spec reviewer or independent reviewer raises a blocking finding.

## Authority

The developer authorized opening I12, writing the contract and running spec review on 2026-12-10. Implementation authority begins only after `I12-SPEC` passes. Commit/push and publication keep their normal scoped authority; no tag, release, deployment or merge is authorized by this change.

## Run record and task mapping

Execution state is recorded in `docs/agents/runs/engine-transaction-assurance/run.json`. Task IDs map one-to-one to `i12-t1-contract`, `i12-t2-spec`, `i12-t3-read-dur`, `i12-t4-publish`, `i12-t5-closeout`, `i12-t6-setup`, `i12-t7-fault`, `i12-t8-tests`, `i12-t9-gates`, `i12-t10-review`, `i12-t11-close`.

## Readiness

Implementation is complete, accepted by the developer on 2026-12-11, consolidated and archived. Independent verification and review passed on `source 7826e4d4` (`i12-verify-07`/`i12-review-07`; round 6 on `94c2b965` preceded it). CI passed on the published commit in runs 48780891534 and 48780891443. Publication was a normal push only; tag, release, deployment and merge remain separate authority.
