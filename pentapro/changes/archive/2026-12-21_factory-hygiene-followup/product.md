# PRODUCT · Change: factory-hygiene-followup

## Intent

Consolidate the uncommitted maintenance improvements from the preceding session into a reviewed, archived and publishable native change, close the valid documentation/test gaps identified by the prior review response, and preserve all accepted behavior and deferred proposals.

## Requirements and scenarios

| ID | Change intent | Observable acceptance |
| --- | --- | --- |
| FHF-R1 / FHF-S1 | Modify | `test/i13.rs`, `test/i16.rs`, `test/i18.rs`, `test/i19.rs`, `test/version.rs`, `test/workset_open.rs`, `test/store_setup.rs` and `test/worksets.rs` create executable fixtures through child-process helpers instead of in-process writes; i18 no longer needs an `ETXTBSY` retry; a source sweep finds no remaining in-process executable writer followed by execution; all original assertions remain and repeated focused plus full Cargo suites pass without weakening tests. |
| FHF-R2 / FHF-S2 | Add | `docs/agents/lessons-learned.md` has zero entries, valid empty entry-format guidance and an archive pointer; `LL-001`–`LL-068` survive byte-for-byte from the baseline prefix in `lessons-learned-archive-2026-12-21.md`; `LL-069` (sweep-aligned) and `LL-070` (prior late candidates) are newly recorded with source/evidence; next ID starts at `LL-071`; deferred `LL-063`/`LL-066`/`LL-068` are in unified-plan Section 10 and mapped to the owning `PDP-*` items; `lessons-triage-2026-12-11.md` points readers to the archived record. |
| FHF-R3 / FHF-S3 | Move | `scripts/script-inventory-manifest.json` exists with byte-identical content to the former `docs/script-inventory-manifest.json`; checker and tests consume the new path; active docs reference it; no active reference to the old path remains; `check_script_inventory.py` and collection validation pass. |
| FHF-R4 / FHF-S4 | Move | `docs/history/reviews/README.md` is the review-history index with all internal links resolved relative to its new location; `README.md`, `docs/README.md` and active baseline references point there; `docs/reviews.md` is absent; no active reference to the old path remains; the index includes this run at closure. |
| FHF-R5 / FHF-S5 | Modify | The prior review response's `PR-01`–`PR-08` are explicitly dispositioned against evidence; `PR-01` triage pointer and `PR-05` engine-workflow structural test are implemented; invalid `PR-03` is rejected with source evidence; non-blocking observations remain documented limits or roadmap items; `PR-08` packaging risk is covered by including untracked archive/moved files in publication. |
| FHF-R6 / FHF-S6 | Add | Contract review, independent verification and fresh review are recorded with gate snapshots/evidence; baseline owners and archive index are reconciled; the change is archived on 2026-12-21 and published via `factory-shipper` with exact remote SHA, applicable CI observation and one bounded receipt-only closeout. |

## Preserved behavior

- All prior accepted Rust production behavior, Pro5, OpenSpec facade, skill, agent and plugin behavior remains unchanged. Maintenance checker/manifest paths, test coverage and lessons/plan/documentation are updated only as scoped in FHF-R1–FHF-R5.
- Frozen run records, archived changes, historical reviews and archived lesson entries `LL-001`–`LL-068` are not rewritten; `LL-069`/`LL-070` are new entries recorded by this maintenance and frozen with the archive.
- Deferred `PDP-*` propositions remain proposals; no new authority or release is implied.
