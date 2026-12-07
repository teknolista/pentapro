# I6 spec review 01 — finding resolutions

- Review: `spec-i6-01`, verdict FAIL.
- Revised contract snapshot: captured by `run.json` version 4 after these edits.
- All blocking findings and applicable non-blocking findings were addressed in the contract; none was silently waived.

## Blocking

| ID | Resolution and location |
| --- | --- |
| B1 | Explicit authority in `product.md` I6-R7, `project.md#plan-run-and-task-authority`, `production.md`, matrix `PLAN-22`; no auto-projection, `run save` does not read the plan, `DONE` is run-level only. |
| B2 | Receipt evidence now has a required `observed` object (exit, timeout, interruption, fingerprint, HEAD) in `project.md#plan-v1`; matrix `EVID-02`, `EVID-08`. |
| B3 | Overlap is an eligibility diagnostic, not structural: `product.md` R9–R11, `project.md` update/validator/DAG, matrix `PLAN-08`, `PLAN-14`, proof `SC02`. |
| B4 | `receipt exec` is an explicit exit-class exception: `product.md` R27, `project.md` interface, matrix `BOUND-03`/`RECEIPT-19`. |
| B5 | Negative/signal exit semantics defined; RED rejects negative exits: `project.md` receipt/TDD, `product.md` R23, matrix `RECEIPT-09`, `TDD-06`. |
| B6 | `tdd verify` no longer reports an unpersisted environment status; environment failures are record-time errors: `product.md` R25, matrix `TDD-14`. |
| B7 | Detached HEAD is accepted by `run snapshot`/`receipt exec`; branch checks moved to run init/check/save and run-scoped commands: `product.md` R1, `project.md` fingerprint, matrix `RUN-02`/`RUN-35`. |
| B8 | Event creation mode is 0600; existing mode is not validated: `product.md` R15, `project.md` storage/events, matrix `EVENT-02`. |
| B9 | `outcome` is free text; only `event_type` is enumerated: `product.md` R16, `project.md` events, matrix `EVENT-21`. |
| B10 | No-effect guarantee scoped to Engine code paths; `receipt exec` child effects are caller-owned and outside a sandbox: `product.md` R29, `project.md` security, matrix `BOUND-07`. |
| B11 | OpenSpec wording changed to “do not parse/interpret/write”; fingerprint may read bytes: `product.md` R26, `production.md`, matrix `BOUND-02`, proof `SC07`. |
| B12 | Explicit required `--record-id` with idempotency/conflict rules: `product.md` R22, `project.md` TDD/interface, matrix `TDD-01`/`TDD-17`. |
| B13 | Matrix deferrals renamed to `I6-DEF-01..05`; decisions remain `I6-D-01..18`. |

## Non-blocking

| ID | Resolution |
| --- | --- |
| N1 | Pinned Python `fromisoformat` subset with required offset and normalization; matrix `EVENT-05`/`EVENT-22`. |
| N2 | Python surrogateescape rules for fingerprint paths and receipt argv; matrix `RUN-36`, `RECEIPT-18`. |
| N3 | Candidate member order preserved by the strict ordered reader; re-emitted with Python-compatible formatting; matrix `RUN-36`. |
| N4 | Dependency claims reworded: no audit claim, possible dependency `unsafe`/FFI, RustSec/cargo-audit required; matrix `BOUND-16`. |
| N5 | Read-only status/reconcile/validate/next/verify take no lock; summary reads without lock; matrix `RUN-33`, `PLAN-19`. |
| N6 | `task next` adds `in_progress` with responsible IDs; matrix `PLAN-15`. |
| N7 | RED before GREEN and GREEN before refactor enforced; matrix `TDD-19`. |
| N8 | Plan update allowed fields, new-task defaults and done immutability specified; matrix `PLAN-24`. |
| N9 | Identical status/evidence updates are no-ops and do not advance `plan_version`; matrix `PLAN-24`. |
| N10 | `--project`/`--json` declared global; `receipt exec` output defined; matrix `BOUND-14`. |
| N11 | Compat router narrowed to a leading token (I6-D-18); matrix `BOUND-13`, proof regression. |
| N12 | Owner is a text value, not a validated role; write-enforced immutability is distinguished from tamper evidence; matrix `PLAN-25`, `ERR-15`. |
| N13 | Error-code catalogue added; matrix `ERR-13`. |
| N14 | `plan_missing`/invalid-plan recovery and diagnostics covered; matrix `PLAN-23`, `ERR-14`. |
| N15 | Engine-foundation ADR-005 qualified and target-specification sections cited; matrix `BOUND-17`. |
| N16 | Slices renamed `SL1–SL6`, scenarios `SC01–SC07`; matrix `BOUND-18`. |
| N17 | Verify data shapes, filters, snapshot meaning and exits defined; matrix `BOUND-15`. |
| N18 | Evidence and receipt path-kind rules unified; matrix `EVID-11`, `RECEIPT-20`. |
| N19 | `run init` defaults and initial content specified; matrix `RUN-15`. |
| N20 | TDD canonical serialization/mode specified; matrix `TDD-18`. |
| N21 | G-SPEC-REVIEW split from G-DECISIONS in proof/process. |
| N22 | Negative/parity rows added and overlapping rows cross-labelled where they test different surfaces. |
