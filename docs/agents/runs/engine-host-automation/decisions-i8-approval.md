# I8 decisions approval — 2026-12-08, confirmed 2026-12-09

- Run: `engine-host-automation`; change: `pentapro/changes/archive/2026-12-09_engine-host-automation/`.
- Developer decision (2026-12-08): **approved I8-D-01..15 and authorized implementation of the I8 increment** in answer to the explicit approval question.
- Developer decision (2026-12-09): after reviewing the independent reviews and the reconciliation report, the developer **approved the reconciled contract** (the post-review clarifications listed below) and **authorized implementation**.
- Approved scope: the contract in this change and implementation slices SL1–SL6 plus regression, up to the independent verification/review gates.
- Not authorized by this decision: result acceptance, consolidation, archive, commit, push, merge, release or deployment. Those remain separate explicit gates.
- Basis: independent spec review `spec-i8-01` FAIL → `spec-i8-02` PASS WITH NOTES; blocking findings resolved; no remaining blocking finding. The developer's approval is of the reviewed contract and approved decisions, not of an unimplemented result.

## Post-review clarifications covered by the 2026-12-09 approval

The 2026-12-09 approval explicitly covers these recorded clarifications, which were made after the reviewed snapshot `185c8f73…`:

1. `I8-SETUP-20` and the terminal `rolled_back` rule: re-apply requires a new plan/transaction ID; the rolled-back transaction is never reused.
2. Any non-terminal journal (`applying` or `failed`, including a crash that leaves `applying`) blocks a new apply for that plan until explicit recovery.
3. Bundle manifest and inventory share one schema; `version`/`license`/`origin` are optional and `null` when unknown, so inventory output is directly usable as `--manifest`.
4. Host metadata: a scalar sequence for `tools`/`permission` is reported as declared names; a Markdown profile without frontmatter covers the whole body for instruction hash/length.
5. `lessons check` accepts the combined label aliases present in the existing record (`ID and date`, `Observation/cause/confidence`, `Proposed prevention and applicability limits`, `Limits/status`).
6. ENG-020 disposition corrected to S for the bounded scope and Partial for mandatory instruction merge/README complementing, which remain manual by I8-D-07.
7. I8-D-15 re-deferral of the receipt-only Git diff classifier to I9 or the existing Python helper: the developer confirmed this change of target.

## Decisions approved

I8-D-01..15 as listed in [process.md](../../../../pentapro/changes/archive/2026-12-09_engine-host-automation/process.md#decisions-approved-before-implementation). The developer approved the set as a whole; no decision was individually modified in the answer.

## Recorded deviations

None at approval time. Any later normative contract change invalidates affected gates and requires explicit re-approval or a recorded decision.

## Result acceptance — 2026-12-09

After reviewing the delivered result, the four read-only verification reports and the corrected reconciliation pendencies, the developer accepted the whole implemented set and authorized consolidation, archive, commit and normal push through the factory shipper. Merge, release and deployment remain unauthorized.
