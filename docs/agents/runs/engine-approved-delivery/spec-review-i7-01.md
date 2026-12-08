# I7 spec review — spec-i7-01

- Run: `engine-approved-delivery`, record v2.
- Invocation: `spec-i7-01` (task `i7-spec-review`), role `factory_spec`, read-only.
- Input snapshot: `c06f950b286cc5be8493e3f4acb028ac9fd220ab4c6b44f4be95d3d2966743fd`
- HEAD: `dafa06dd9c5dbd239c7638a243de66dbc01cc0d3`
- Verdict: **FAIL** — two blocking schema gaps; the five-pillar contract is otherwise coherent, traceable and well-scoped.

## Blocking findings

**B1 — Cancellation metadata has no defined storage location.**
`change cancel` is specified to carry reason, partial effects, recovery decision and disposition (`product.md` I7-R21, `process.md` I7-D-13, `production.md`, `proof.md` SC08). `project.md` says it writes an approval record with `decision: cancelled` and no effects, but the strict approval schema has none of those fields; `I7-APPROVAL-02` says unknown fields fail. An implementer must invent a schema or a second record.

Correction: define exactly where the cancellation metadata lives (e.g., an optional `cancellation` object on the approval record for `decision: cancelled`, or a distinct strict cancellation record) and add a matrix row/anchor.

**B2 — `remote_unverified` cannot be detected from the strict delivery schema.**
I7-R15 and I7-DELIVERY-09 require reporting `remote_unverified` when a push observation lacks a remote query reference, but the delivery record schema has only free-text `observation` and `expected_revision`; there is no structured remote-query field. The example observation is a local `git rev-parse`.

Correction: add a structured `remote_observation` field (remote, ref, revision, observed time) and state that a confirmed push without it is `remote_unverified`; update the schema, rules and matrix.

## Non-blocking findings

- **N1 — Traceability anchors.** `I7-TX-05/06/09` cite `I7-R15`/`#status-interface-and-safety`; recover scope, rollback and crash boundaries belong to I7-R7/R8/R12 and `project.md#transaction-journal-and-recovery`.
- **N2 — Consolidation example contradicts the ID rule.** The example pattern matches `REQ/SC/ENG/I7` but `base_ids` lists only `ENG-017/018`; use a narrower pattern or list the full match set.
- **N3 — Approval paths omit `pentapro/changes/`.** Archive moves need it; clarify whether archive/change paths are gated by `paths` and fix the example.
- **N4 — `approve` rejected/cancelled overlaps `cancel`.** Define which command records rejected vs cancelled.
- **N5 — Supersession with identical snapshots is undefined.** Define the authoritative approval and how a superseded one is refused.
- **N6 — `ci` record kind is under-specified.** Define terminal/verification semantics or defer it.
- **N7 — Missing error codes** for approval/plan ID conflicts (`approval_conflict`, `plan_conflict`).
- **N8 — `remote_unverified` wording** should explicitly fail/report with exit 1.

## Verified correct

- I7-R1..R21 map to SC01–SC10, project design, production operation, proof checks and matrix rows; ENG-017/018 are covered without claiming I8/I9.
- Approval semantics, effect chain, denied/missing/cancelled authority, loss-aware consolidation, archive collision/link handling, delivery ledger, journal/recovery and safety requirements are internally consistent.
- Decisions I7-D-01..17 are explicitly Proposed; G-SPEC-REVIEW and G-DECISIONS are Pending; no implementation/commit/push/merge/release/deploy authority is inferred.
- Existing dependencies cover the design; no new dependency is introduced.
- Traced internal anchors/links resolve; the six required change records are present.

## Coverage and limits

Inspected all seven I7 artifacts, the accepted I6 baseline, the four software-factory contracts, the penta-pro specification-review reference, target-spec §5.5/§6.4 and ENG-017/018/027/028, current root pillars, `Cargo.toml` and the run record. Did not run `scripts/verify.sh`, build or run Rust/Python checks, or the run helper; relied on the reported collection check and spot-checked links/records. No files edited; run record/events untouched.
