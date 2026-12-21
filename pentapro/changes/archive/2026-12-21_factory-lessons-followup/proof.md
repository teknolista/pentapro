# PROOF · Change: factory-lessons-followup

## Criterion-to-check mapping

| Criterion | Planned checks and evidence | Status |
| --- | --- | --- |
| FLF-R1 / FLF-S1 lessons persisted and placeholder removed | `pro5 lessons check --lessons docs/agents/lessons-learned.md --json` reports 6 entries `LL-071`–`LL-076`, all fields valid/status `validated in context`, findings 0; anchored `grep -n '^No lessons recorded yet\.$' docs/agents/lessons-learned.md` exit 1/no match; archive SHA-256 unchanged `6619c7f99dd5130d47cb7a2685c94b56927cc5b1fd47c86d8b39bbc5820a0703`; evidence mapping LL-071–LL-074 cite hygiene reports and durable `src/delivery_receipts.rs:299-304`/`e248e48..b86fe0f` proof, LL-075 cites `spec-review-flf-01.md`, LL-076 cites `spec-review-flf-02.md`/`review-flf-01.md`. | Verified local |
| FLF-R2 / FLF-S2 README pointer | README maintenance paragraph contains "2026-12-21 factory determinism, hygiene and lessons follow-ups"; targeted token check passes and collection validator reports 0 issues. | Verified local |
| FLF-R3 / FLF-S3 gates/archive/publication | Spec/verify/review/accept gates recorded; baseline/archive/review index reconciled; `factory-shipper` primary publication and bounded receipt-only closeout recorded in run record. | Closure records/gates reconciled; publication pending |

## Local checks

- Executed on final closure snapshot: `pro5 lessons check` living reports 6 entries LL-071–LL-076/0 findings; anchored placeholder grep exit 1/no match; archive SHA-256 unchanged `6619c7f9…`; `bash scripts/verify.sh` exit 0 (1145 Markdown/3060 links/27 versions/0 issues; 55 inventory; 20 cases; 242 Python OK/14 skipped; Node 27+4); full nine-name single-escape script sweep command copied from contract/proof exited 1/no matches under `skills/`; `git diff --check` clean; final task/gate evidence recorded in run record.
- Review-history/archive link checks refer to archive-record hash and review-index links, not a separate archive manifest.

## Independent gates and limits

- Reports under `docs/agents/runs/factory-lessons-followup/`: `spec-review-flf-01.md` (NOT READY — B-01 empty placeholder; N-01..N-04 corrected), `spec-review-flf-02.md` (PASS WITH NOTES, 0 blocking; reviewed change `03d3359d…`; later NB-01/NB-02/LL-076 editorial sync recorded), `verify-flf-01.md` (PASS WITH NOTES, 0 blocking), `review-flf-01.md` (changes requested: blocking FLF-REV-01 abbreviated recorded command corrected; FLF-REV-02..06 record-sync/provenance corrections applied), `review-flf-02.md` (delta review no blocking findings; residual record-sync corrections applied in closure batch). Reviewed-vs-final contract mapping: spec-02 reviewed change `03d3359d…` → final pre-archive `5899e9fc…` → archived active scope `e3b0c442…`.
- Limits: documentation/lessons-only change; no runtime, model or host trial; tag/release unexecuted.
