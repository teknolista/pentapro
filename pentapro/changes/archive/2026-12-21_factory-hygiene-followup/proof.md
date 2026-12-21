# PROOF · Change: factory-hygiene-followup

## Criterion-to-check mapping

Final corrected source snapshot at HEAD `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`: `source` = `df0417e499002f2765ca693e505539e7d2829859bcba621eebfe38e81c23d88f` after FHF-REV-01/04 test/docs corrections; `all` = `9296315ea39b67bb0b9b3ed7450da1e48d98156d6c3f60286719603369a08099` before later closure-only record/baseline edits. Earlier verifier/reviewer snapshot was source `e66c834ff80636ac663dd99307de9ce51d702451f1318777d19614330bac3a01` / all `49bdbbbbbe7a1d7de1944e073346858e8c8139969c05913aaca14c2bc19087bc`; closure-only documentation changes are rechecked by final `scripts/verify.sh`.

| Criterion | Planned checks and evidence | Status |
| --- | --- | --- |
| FHF-R1 / FHF-S1 fixture race prevention | Shared child-process helpers in `test/support/mod.rs`; all consumers source-inspected as Windows/non-POSIX gated; i13/i16/i18/i19, version (unix-gated), workset_open, store_setup and worksets use child-process executable fixtures; i18 retry removed; POSIX write-then-exec sweep shows only directories, non-executed fixtures or intentionally non-executable files, with i15's post-copy chmod safe and version's Windows-only copy outside the Linux/POSIX class. Executed: `cargo fmt --all --check`, clippy, full `cargo test --locked` 33 groups/1166 passed, strict parity 10/10, Windows-target check/clippy, 3× focused 8-binary runs (189 tests/run) all passed. | Verified local |
| FHF-R2 / FHF-S2 lessons archive/reset | `pro5 lessons check` active record: 0 entries/0 findings; archive: 70 entries with only legacy `LL-001`–`LL-030` findings. `LL-001`–`LL-068` baseline prefix preserved byte-for-byte; new `LL-069` (corrected sweep-aligned POSIX rule) and `LL-070` (prior late candidates) recorded. Archive SHA-256 `6619c7f99dd5130d47cb7a2685c94b56927cc5b1fd47c86d8b39bbc5820a0703`; unified-plan Section 10/traceability and triage archive pointer validate; next ID `LL-071`. | Verified local |
| FHF-R3 / FHF-S3 manifest relocation | `scripts/script-inventory-manifest.json` equals `git show HEAD:docs/script-inventory-manifest.json` (SHA-256 `4133b8265b53a92b8216b2bb7fa06d2fd808ff705d100a48ce67fe34e1371996`); `python3 scripts/check_script_inventory.py` OK 55 files; inventory/release tests pass; active old-path search clean. | Verified local |
| FHF-R4 / FHF-S4 review-index relocation | `docs/history/reviews/README.md` links resolve under new base; closure entry for this run added at closure; collection validation 0 issues; active old-path search clean. | Verified local; closure index entry added at closure |
| FHF-R5 / FHF-S5 prior review disposition | `review-response-dispositions.md` records PR-01–PR-08; PR-01 archive pointer and PR-05 static engine-workflow test with active non-comment step parsing, exact triggers/actions/strict settings/order and mutation controls pass (`test_release_distribution` 6/6); PR-03 rejected with gating evidence; PR-08 shipping destinations enumerated/included in publication. Dispositions SHA-256 `d68b8ee7404dbd8e4d533b83c77be5502cc7b0baaf57154e9c67b72cbd64b4a8`. | Verified local |
| FHF-R6 / FHF-S6 gates, baseline, archive, publication | Reports: `spec-review-fhf-01.md` (NOT READY corrected), `spec-review-fhf-02.md` (PASS WITH NOTES, 0 blocking reviewed change `f32ddc6d8f34ee7095a32e33ebdd76b269243a0f25e5e4c507a6d7a889233eae`; later NB-02/review/closure editorial sync changes hash only), `verify-fhf-01.md` (PASS WITH NOTES, 0 blocking), `review-fhf-01.md` (PASS WITH NOTES, 0 blocking; FHF-REV-01..04 corrected). Baseline reconciliation, archive at `pentapro/changes/archive/2026-12-21_factory-hygiene-followup/` and final local gates complete; `factory-shipper` publication and bounded receipt-only closeout are recorded in the run record at closure. | Closure-local gates passed; publication pending |

## Local checks executed

- Cargo: fmt/clippy clean; `cargo test --locked` 33 groups/1166 passed/0 failed; strict parity 10/10; Windows-target `cargo check --locked --tests` and clippy; 3× focused `i13/i16/i18/i19/version/workset_open/store_setup/worksets` passed after FHF-REV-01 corrections.
- Collection: `bash scripts/verify.sh` exit 0 at final closure (1134 Markdown/3040 links/27 versions/0 issues; 55 inventory; 20 cases; 242 Python OK/14 skipped; Node 27+4; whitespace clean); earlier after review corrections 1134 Markdown/3026 links before baseline/archive/review-index closure links were added.
- Focused Python: `test_release_distribution` 6/6 including mutation controls; `test_check_script_inventory` 9/9.
- `pro5 lessons check` active 0/0; archive 70 entries/99 legacy findings; `pro5 host check` 18/18 current with three metadata-customized OpenCode profiles; mirrors equal; `git diff --check` clean.

## Independent gates

- `fhf-spec-01`: NOT READY — B-01 (remaining executable writers/LL-069 overclaim), B-02 (archive split/new lessons/hash evidence), B-03 (lifecycle/gates ahead of record), N-01..N-04. Corrected.
- `fhf-spec-02`: PASS WITH NOTES (0 blocking) on reviewed contract change `f32ddc6d…`; B-01..B-03 resolved, N-01..N-04 resolved; NB-01/NB-02 applied. Later editorial sync (NB-02 wording, review corrections, closure status) is non-normative and recorded with both hashes; reviewer corrections are test/doc-only.
- `fhf-verify-01`: PASS WITH NOTES (0 blocking) on source `e66c834f…`; FHF-R1–R5 verified, FHF-R6 closure pending; N-01/N-02 applied in closure batch; post-correction gates rerun on source `df0417e4…`.
- `fhf-review-01`: PASS WITH NOTES (0 blocking) on source `e66c834f…`; FHF-REV-01..04 fixed (workflow test strengthened with mutation controls; active lifecycle/run-record sync; reviewed-vs-final contract hash recorded; two wording inaccuracies corrected) and affected checks rerun.
- `fhf-accept`: developer request 2026-12-21 advance approval recorded; acceptance finalized after gates and baseline reconciliation.

## Gaps and limits

- Native Windows/macOS runtime, live model/host trials, pinned-oracle differential replay, hosted CI on the future commit and tag/release publication are not executed/claimed; branch publication is authorized.
- Historical frozen records remain unchanged except active path/pointer updates explicitly listed; old-path references in frozen records are provenance only.
- Non-blocking observations PR-02 (provenance link), PR-04 (manual differential harness test coverage), PR-06 (usage/cost measurement) and PR-07 (mandatory security gate routing) remain documented limits/future roadmap items.
