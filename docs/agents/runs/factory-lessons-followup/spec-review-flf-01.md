# Specification review `flf-spec-01`

- **Task:** `FLF-T1`; **Run:** `factory-lessons-followup`; **Invocation:** `flf-spec-01`
- **Record:** `docs/agents/runs/factory-lessons-followup/run.json` v2, state CONTRACT (inspected only)
- **Input/reviewed snapshot:** `06d1b78655f7af06cf0a909674361678f88826cb34d57a0e4256a529c07db90a` at HEAD `b86fe0f892a4006f0edb53f96da54430ff8cca36` (unchanged)
- **Scope hashes:** all `06d1b786…`; change `36fcf43e…`; source `27f3d92b…`
- **Verdict: NOT READY — 1 blocking finding, 4 non-blocking findings.**

## Blocking

- **B-01 — Living lessons record still says "No lessons recorded yet." despite LL-071–LL-074.** `docs/agents/lessons-learned.md:9` contradicted entries at lines 24–74; `pro5 lessons check` returns 4 entries/0 findings because schema validation does not flag stale empty-state prose. Correction: remove/replace the sentence, add explicit acceptance/proof check for its absence, and rerun validation. (Applied: sentence removed; proof check added; correction batch also records new LL-075 from this candidate.)

## Non-blocking

- **N-01 — README latest-review pointer omits factory-lessons-followup.** Include it at closure (or make pointer explicitly non-exhaustive) and update FLF-R2/proof token.
- **N-02 — Post-delivery script sweep asserted without recorded proof command.** Active docs still mention removed helper names in migration/parity/history tables as provenance; record the sweep command/result or narrow statement to "no active instructions invoke removed helpers."
- **N-03 — Retained working-tree implementation not disclosed; FLF-T2 task state should align.** Note that lessons/README edits predate this change record and align run/process task evidence.
- **N-04 — LL-074/proof evidence partly transient.** Add durable `src/delivery_receipts.rs:299-304` and `e248e48..b86fe0f` closeout diff to LL-074/proof; clarify original error output was ephemeral; fix proof wording "archive-record hash/review-index link checks".

## Verified evidence

Lessons schema 4/4 valid, archive unchanged hash `6619c7f9…`, LL-073 workflow test 6/6 with mutation controls, LL-074 confirmed operation rule verified in `src/delivery_receipts.rs:299-304` and closeout commit `b86fe0f…`, validate_collection 1140 MD/3045 links/0 issues, inventory 55 files, package check pass, git diff check clean, run check v2 CONTRACT exit 0, no archive collision.

## Coverage gaps

Delta recheck, full verify/Cargo/Node, independent verify/review, archive move, baseline/review-index closure, shipper publication/CI observation and receipt closeout remained pending. No files edited by role.

## PDSA summary

Plan: reconstruct post-delivery contract from six files/diff/prior reports. Do/Study: four schema-valid lessons/README validated; found stale empty-state sentence not covered by acceptance, plus scope/evidence/navigation notes. Act: NOT READY; correct file/contract/proof and request focused delta recheck.
