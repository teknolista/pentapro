# PROCESS — Harness review follow-up

## Authority and baseline

- Developer request (2026-12-19): review the latest modifications, all skills/agents/subagents/harness, script coverage and all artifacts; make corrections; update the project-local installed PentaPRO collection; invoke `factory-shipper` at the end. Recorded as advance delivery authorization for this bounded maintenance change; the final report still presents result and limits. No merge/tag/release/deploy/force-push/amend is authorized.
- Baseline `main` `ebd1685ef3b4a9aee206d8b0821a6a5365164c5b`, clean and synchronized with `origin/main`.
- Historical records and the archived `collection-harness-review` remain frozen.

## Tasks

- [x] HRF-T1 — Record the six change files and the run record; obtain independent spec review (`hrf-spec-01` PASS WITH NOTES, 0 blocking; notes N1–N12 dispositioned in the contract) and a targeted delta re-review (`hrf-spec-02`, `hrf-spec-03` PASS WITH NOTES, 0 blocking; no further round required).
- [x] HRF-T2 — Correct the workflow pin labels, post-boundary lesson fields, inventory rows/manifest statuses and review-history index. Mixed ownership is explicit: the orchestrator alone appends to `docs/agents/lessons-learned.md` (a delegated implementer returns exact field text and evidence), while other corrections may be delegated. Add current-schema lessons for the boundary-filtering and verbatim-proof-command observations.
- [x] HRF-T3 — Run collection and Cargo gates, lessons schema check, inventory check and targeted diff checks; capture evidence.
- [x] HRF-T4 — Confirm the project-local installed collection is synchronized and profiles remain 18/18 current with preserved OpenCode metadata.
- [x] HRF-T5 — Independent verification and review on the fixed snapshot; correct blocking findings and recheck.
- [ ] HRF-T6 — Consolidate affected baseline records, archive the change, deliver through `factory-shipper` under the recorded authorization, observe hosted CI afterward, and complete bounded receipt closeout.

## Write scope

- `.github/workflows/engine.yml` (comments only), `docs/agents/lessons-learned.md`, `docs/reference/factory-script-inventory.md`, `docs/script-inventory-manifest.json`, `docs/reviews.md`.
- `pentapro/changes/harness-review-followup/*`, `docs/agents/runs/harness-review-followup/*`, the archive destination `pentapro/changes/archive/<date>_harness-review-followup/`, and current baseline pillar reconciliation within closure rules.
- Ignored local installation only if canonical skills change; otherwise verify synchronization.
- No Rust source, Cargo, parity ledger, dependency or workflow job changes.

## Spec notes disposition (`hrf-spec-01`, all non-blocking)

- N1: proof commands are now verbatim-runnable (`cargo run`, `--project .`, `diff -x __pycache__`) and the lessons assertion is a filtered JSON check.
- N2: the lessons range is "every entry after `LL-030` at check time", not a fixed end.
- N3: the orchestrator alone writes the lessons record; delegated roles return exact text.
- N4: `docs/reviews.md` adds the four recent runs and this follow-up at closure.
- N5: exact manifest `test_status` strings are specified in PROJECT and asserted by grep.
- N6: HRF-R1 is narrowed to the checkout pin, with the other pins audited as evidence.
- N7: delivery names `origin/main`, one reviewed primary commit plus the bounded receipt-only closeout commit, and post-push CI observation.
- N8: the archive destination is in the write scope.
- N9: the CI runtime family and the local Node delta are recorded; final counts are re-derived from final output.
- N10: the run record is checkpointed with gates and tasks after this review.
- N11: the boundary wording now distinguishes "no new skill or package" from in-scope inventory corrections.
- N12: reviewed surfaces and clean results are recorded in `change.md`.
- R1–R6 (final delta notes): R1 corrected-assessment assertion added to PROOF; R2 line→ID join stated; R3 primary-commit wording clarified; R4 Node delta scope corrected; R5 CI observation added to HRF-T6; R6 mixed lessons ownership recorded in PROCESS and the run record. No normative contradiction introduced; `hrf-spec-03` confirmed all six resolved.

## Review/resumption

- Spec gate before implementation; independent verify/review before acceptance; ship only under the granted request. Stop on conflicting edits or a failed required check. The I18 event-history gap is preserved and reported, not repaired.
