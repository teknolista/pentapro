# PROCESS — I7 execution, decisions and authority

## Flow (required)

1. Open change, complete five pillars and the behavior/oracle matrix — done 2026-12-08.
2. Run independent **spec review** on the saved contract — done 2026-12-08 (`spec-i7-01` FAIL, `spec-i7-02`/`spec-i7-03` PASS WITH NOTES; editorial notes recorded).
3. Present **I7-D-01..17** for explicit developer approval — approved 2026-12-08. Implementation starts only after G-SPEC-REVIEW passes and decisions are approved.
4. Implement in Rust in bounded, verified slices with real RED/GREEN where behavior changes.
5. Independent verification and review on a fixed snapshot; fix and re-gate.
6. Request explicit developer acceptance of the reviewed result.
7. Consolidate, archive, commit and push only under the accepted authority; record receipts.

No implementation starts before G-SPEC-REVIEW and G-DECISIONS. A spec-review verdict is not developer acceptance. Passing tests are not acceptance. I8 does not start before I7 is accepted, consolidated, archived and published unless the developer explicitly changes the order.

## Scope size and slices

| Slice | Scope | Depends | Matrix families |
| --- | --- | --- | --- |
| SL1 | Approval record, effect-chain snapshot validation, read-only closeout status/reconcile, CLI/error plumbing | — | `i7-approval-*`, `i7-status-*` |
| SL2 | Consolidation plan validation, staged files, ID/link checks, journal, apply/rollback/complete | SL1 | `i7-consol-*`, `i7-tx-*` |
| SL3 | Archive plan, move/update actions, date/collision, link resolution, journal/recovery | SL2 | `i7-archive-*`, `i7-tx-*` |
| SL4 | Delivery plan/record/verify, append-only ledger, effect-chain and uncertainty handling | SL1, SL3 | `i7-delivery-*` |
| SL5 | Black-box/negative/fault-injection journeys, I1–I6 regression, security/path sweep | SL1–SL4 | `i7-bound-*`, all negatives |

Each slice is not done because unit tests pass; its matrix rows need targeted evidence. A slice that changes a shared format updates all affected fixtures.

## Tasks

| ID | Task | State | Evidence |
| --- | --- | --- | --- |
| I7-P1 | Open change, five-pillar contract and behavior/oracle matrix | Done (2026-12-08) | This package plus [oracle-matrix.md](oracle-matrix.md) |
| I7-P2 | Independent spec review and finding resolution | Done (2026-12-08) | `docs/agents/runs/engine-approved-delivery/spec-review-i7-*.md` |
| I7-P3 | Developer approval of I7-D-01..17 | Done (2026-12-08) | Explicit developer decision; run gate |
| I7-P4 | Implement SL1–SL5 | Done (2026-12-08) | Rust tests, fixtures, black-box evidence; developer-review and independent-review corrections with regression tests |
| I7-P5 | Verification and independent review | Done (2026-12-08) | [verification](../../../../docs/agents/runs/engine-approved-delivery/verification-i7.md), [review](../../../../docs/agents/runs/engine-approved-delivery/review-i7.md) |
| I7-P6 | Developer acceptance, consolidation, archive and publication | Done (2026-12-08) | Explicit acceptance; primary `63dd8a2…` and receipt `1dbcb9c…` pushed to origin/main |

## Gates

| Gate | Required before | Evidence required | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Five pillars complete; ENG-017/018 mapped; matrix reviewed; findings resolved; reviewed contract snapshot | **Passed** |
| G-DECISIONS | Dependent implementation | Explicit developer approval of I7-D-01..17 and any dependency change | **Passed** |
| G-IMPL | Verification/review | SL1–SL5 with RED/GREEN; fixture/black-box evidence; no unapproved dependency | **Passed** |
| G-VERIFY | Developer acceptance | Required checks on a fixed snapshot; independent verifier report; gaps explicit | **Passed** (2026-12-08) |
| G-REVIEW | Developer acceptance | Fresh independent reviewer on the same snapshot; blocking findings resolved | **Passed** (2026-12-08) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed** (2026-12-08) |
| G-CLOSE | I8 start | Archive/publication receipts per authority; roadmap/index updated | **Passed** (2026-12-08) |

G-IMPL note (2026-12-08): behavioural tests were authored with the implementation; a RED-first capture was not preserved. The deviation is recorded in [implementation evidence](../../../../docs/agents/runs/engine-approved-delivery/implementation-i7.md) and was accepted by the developer with the result review. The tests still exercise failure paths, tampered records and exact round trips.

## Decisions approved before implementation

These decisions were **explicitly approved by the developer on 2026-12-08**. They are not implied by opening the change, by a spec-review verdict or by passing tests.

1. **I7-D-01 — Separate immutable approval records.** Store each approval as `docs/agents/runs/<run-id>/approvals/<approval-id>.json`; keep `run.json` v1 unchanged. `change approve` records `accepted` or `rejected`; `change cancel` records `cancelled` with the required cancellation object. An approval is never inferred from a review verdict, test, role return, silence or elapsed time. An accepted approval for a change with an active **accepted** record must set `supersedes` to that record, otherwise it fails `approval_conflict`; if an active **cancelled** record exists the change identity is closed and a new accepted approval fails `approval_conflict`. A cancelled record must name the prior active accepted record (if any) in `supersedes`, is terminal and cannot itself be superseded; a rejected record is not active. The latest active record is authoritative and a superseded record is evidence only.
2. **I7-D-02 — Effect-chain snapshots.** Bind the approval to the reviewed snapshot and record the result snapshot after consolidation and after archive. Each subsequent effect must match the previous result (or the reviewed snapshot when no prior effect ran). A mismatch is stale; the Engine never re-stamps.
3. **I7-D-03 — Consolidation plan with staged files and declared IDs.** Use a v1 plan with per-file base/final hashes, staged paths, a bounded ID pattern and base/final/removed ID sets. The Engine applies staged bytes; it does not semantically rewrite Markdown. Every base ID must survive or be explicitly removed with a reason; added/duplicate/undeclared IDs fail.
4. **I7-D-04 — Archive plan with move/update actions and explicit local date.** Use a v1 plan with `move` entries for the active change and `update` entries for declared incoming-link files. The caller supplies link-corrected staged content; the Engine verifies hashes, destination links and collision safety. The date is explicit `YYYY-MM-DD`, never inferred from UTC. No overwrite or invented suffix.
5. **I7-D-05 — Journaled per-file transactions.** Apply consolidation/archive per file through same-directory temp, fsync and rename after writing a journal, backups and staged copies. A failure leaves inspectable/uncertain state; `closeout recover` acts only on the exact transaction. No automatic repair, cleanup or multi-file atomicity claim.
6. **I7-D-06 — Delivery is plan/record/verify, not Git execution.** The Engine derives the authorized plan and validates recorded commit/push/CI evidence, but never runs Git mutation, network or a model. Actual delivery remains with the authorized `git-ship`/`factory_shipper` route.
7. **I7-D-07 — Append-only delivery ledger.** Store delivery records in canonical `delivery.jsonl` with unique record IDs, status transitions, idempotency/conflict rules and revision/ref consistency. A confirmed push requires a structured `remote_observation`; a confirmed CI record requires `ci_observation` with a defined conclusion. A local commit is not a push; missing remote evidence fails `remote_unverified`.
8. **I7-D-08 — Fail closed on authority, staleness and uncertainty.** Missing/rejected/cancelled/out-of-scope authority fails `authority_denied`/`approval_missing`; a changed snapshot fails `approval_stale`/`snapshot_stale`; an unconfirmed effect is `uncertain` and blocks dependents. The Engine never retries or confirms automatically.
9. **I7-D-09 — Read-only status/reconcile.** `closeout status` exits 0 with findings; `closeout reconcile` exits 1 on findings; both are read-only, take no lock and accept a detached HEAD.
10. **I7-D-10 — Shared run lock for mutations.** Reuse the I6 `.run.lock` for approve/consolidate/archive/cancel/record/recover. Do not add a second lock. A held/stale lock is reported and never removed automatically.
11. **I7-D-11 — No new runtime dependency.** Reuse `sha2`, `regex`, `serde_json`/`strict_json` and the standard library. If `regex` were unavailable, the already-accepted I3 dependency is the fallback; no silent addition.
12. **I7-D-12 — Bounded Markdown ID/link grammar.** Validate a documented subset of inline/reference links and caller-supplied ID regexes; skip fenced/inline code, URLs, anchors and data URLs. Do not rewrite links, parse HTML or claim full Markdown equivalence. Exotic syntax is deferred.
13. **I7-D-13 — Cancellation disposition.** Record cancellation through `change cancel` with a required `cancellation` object: `reason`, `partial_effects`, `recovery_decision` and `resolution` (`pending` or `resolved`). Never consolidate abandoned intent as delivered; a resolved cancelled change may archive as `cancelled`; `pending` or unresolved effects block archival.
14. **I7-D-14 — Defer the receipt-only Git diff classifier.** I7 validates approval scope and recorded operations; the lightweight receipt-only lane and Git diff classification remain with the existing Python helper/I8. This is `I7-DEF-01`.
15. **I7-D-15 — Structured records over free-text lifecycle.** Validate run gates and structured approval/plan/ledger records; do not parse lifecycle headings from `change.md`/`process.md`. Those remain human records; acceptance is the explicit approval record.
16. **I7-D-16 — Exit and error taxonomy.** Every I7 command uses 0 success, 1 operational/validation/findings, 2 usage/configuration, with stable error codes (including `approval_conflict`, `plan_conflict`, `transaction_conflict`, `remote_unverified`) and the native envelope. `closeout status` 0 with findings; `reconcile`/`delivery verify` 1 on findings.
17. **I7-D-17 — Platform and authority limits.** Linux is the exercised platform; macOS/Windows behavior is modeled only. No merge, release, deployment, remote authentication or 1.0 claim. The Engine records authority references; it does not authenticate a human.

## Matrix deferrals

- **I7-DEF-01 — Receipt-only Git diff classifier/lightweight CI.** Deferred to I8 or the existing Python helper. I7 records delivery evidence without classifying a Git diff.
- **I7-DEF-02 — Automatic link rewriting and full Markdown/HTML parsing.** Deferred; I7 validates caller-supplied corrected content against a bounded subset.
- **I7-DEF-03 — Automatic recovery/cleanup and multi-file power-loss transactions.** Deferred; I7 provides explicit journaled recovery.
- **I7-DEF-04 — Remote/CI authentication and network verification.** Deferred to the shipping route/I9; I7 records observations and reports unverified.
- **I7-DEF-05 — Cross-platform certification.** Deferred to I9.

## Authority

- The developer authorized opening I7, writing the contract and matrix, and running spec review on 2026-12-08. The same request explicitly says not to implement before spec review.
- I7-D-01..17 require explicit developer approval before implementation. A spec-review verdict does not approve them.
- Result acceptance, consolidation, archive, commit, push, merge, release and deployment are separate; none is inferred from this request, review, tests, task completion or elapsed time.
- The orchestrator alone writes the run record/events. Roles return evidence and invocation IDs; they do not write shared state.
- No historical run, event, timestamp, approval or remote observation is fabricated. A missing capture is reported as a gap.

## Review history

- `spec-i7-01` — FAIL: B1 cancellation metadata storage and B2 structured remote observation.
- `spec-i7-02` — PASS WITH NOTES: B1/B2 and N1–N8 resolved; N9–N13 raised.
- `spec-i7-03` — PASS WITH NOTES: N9–N13 resolved; N14–N16 editorial.
- 2026-12-08 delta correction: N14 supersession/terminal cancellation clarified; N15 CI fallback added; N16 `delivery_incomplete` exit wording aligned; archive consolidation precondition and `removed_ids` reason representation made explicit. Developer approved the corrected set and authorized implementation.
- 2026-12-08 result review: developer observations about the push-without-observation code, usage exit class, consolidation plan-byte conflict and CI revision verification were reproduced and corrected with regression tests; `closeout status` head handling and the recoverable archive window were assessed as contract-conformant and left unchanged.
- `spec-i7-04` — FAIL: one normative contradiction in I7-D-01 plus stale acceptance/status text. I7-D-01 aligned with the corrected N14 rule and the status text reconciled; editorial notes dispositioned.
- Independent code review — FAIL: `delivery plan` failed open on run blockers and open ledger operations (B1); re-approval/re-consolidation made the effect chain unusable (N1); plan omitted the base revision (N2); cancelled archive skipped path scope (N3). B1–N3 corrected with regression tests; N4/N5 assessed as contract-conformant.
- Independent verification — PASS WITH NOTES after correcting blockers on consolidation/archive and symlinked run/state directories; final residual gaps are TX-07/TX-09 and limited boundary coverage, recorded in `verification-i7.md`.
- Independent review — final PASS at `05ccf488…`; no blocking defect remains.

## Next action

I7 is closed and published at `63dd8a27648c83cf14f25cdbce9cda7c69767181` (receipt `1dbcb9c39997bcab685006171b9a14e860ed097c`). I8 starts only as a new change after the developer decides. Merge, release and deployment remain unauthorized.
