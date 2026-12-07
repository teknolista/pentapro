# PROCESS — reconciliation flow and authority

## Flow

1. Review the post-acceptance observations against the accepted I6 contract and delivery records.
2. Separate genuine consolidation/text gaps from accepted inherited limits and historical facts.
3. Implement the documentation corrections without touching source, tests or the frozen run record.
4. Verify links, collection rules and whitespace.
5. Archive this change and publish it by normal commit/push through `factory_shipper`.

## Authority

The developer requested this reconciliation on 2026-12-07 and pre-approved the reviewed set for consolidation, archive, commit and normal push. No merge, release or deployment authority was granted. The orchestrator performs the work; `factory_shipper` reviews and delivers the authorized revision.

## Decisions

- **REC-D1** — Consolidate I6 into the four root pillars, matching the I1–I5 convention.
- **REC-D2** — Treat the frozen fingerprint as a historical working-tree capture; document its provenance instead of rewriting `run.json`.
- **REC-D3** — Record `verify-i6-01` as an open capture gap; never fabricate a terminal event.
- **REC-D4** — Keep the accepted inherited limits as accepted; do not expand the reconciliation into behavioral fixes.
- **REC-D5** — Treat the archived I6 module sketch as historical design text; record the delivered flat layout in PROJECT.

## Tasks

| ID | Task | State |
| --- | --- | --- |
| REC-1 | Assess the six review reports and classify findings | Done |
| REC-2 | Consolidate I6 in the four root pillars | Done |
| REC-3 | Correct stale README/index/change text | Done |
| REC-4 | Record fingerprint and open-invocation provenance | Done |
| REC-5 | Verify, archive and publish | Done |

## Gates

| Gate | Requirement | Status |
| --- | --- | --- |
| G-RECONCILE | Genuine gaps classified; no accepted limit silently “fixed” | Passed 2026-12-07 |
| G-VERIFY | Collection checks and link/whitespace checks | Passed 2026-12-07 |
| G-ACCEPT | Developer pre-approval for archive/commit/push | Passed 2026-12-07 |
| G-SHIP | `factory_shipper` reviewed delivery | Published 2026-12-07 — `2496d3a8521ba1ebc3ac5cd4a7d40931991e31b9`; remote and CI verified (Rust 47925209785, collection 47925209800). No durable `run.json`/`events.jsonl` was created for this invocation; see the dated note. |
