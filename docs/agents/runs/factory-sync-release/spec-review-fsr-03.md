# Focused delta specification review `fsr-spec-03`

- **Task:** `FSR-T1`; **Run:** `factory-sync-release` (run record v4, `CONTRACT`); **Invocation:** `fsr-spec-03`, attempt 3
- **Reviewed snapshot:** `3b032f4fdb27234abf91288ecb9aed286cbd1fc8a0a475068ff342835cce86c6` at HEAD `34b223099bc63e6e439475728634553386d6926a`; `change` hash `b336a8439104fb24b91b30cedc959359cad9740f943fdcb88568a0ef55c8b26d`
- **Verdict:** **NOT READY** — 1 blocking finding (`B-01`), 4 non-blocking findings (`N-01`–`N-04`). Prior `fsr-spec-02` DB-01, DN-01–DN-06 substantively resolved.
- **Scope:** Read-only; no files modified by the reviewer.

## Blocking finding

- **B-01 — Pinned hard-link record error code contradicts existing `record_path` and PROJECT.** `product.md:15` mapped hard-link refusal to `unsafe_path`, but existing `read_record`/`record_path` rejects non-regular/hard-linked/symlinked records through `require` → `invalid_content` (`src/run_state.rs:723-750`, `src/platform.rs:33-42,102-116`); only a platform single-link query error maps to `unsafe_path`. Correction: align PRODUCT/PROJECT/PROOF to `invalid_content` for symlinked/non-regular/hard-linked record paths and reserve `unsafe_path` for a single-link query failure; add exact-code assertions.

## Non-blocking findings

- **N-01:** `change.md` summary should qualify archived links as pure archived (no missing references) exit 0; archived+missing yields `change_missing` findings and exit 1 per the matrix.
- **N-02:** Define handling of active-form archive fallback candidates that exist as symlink/non-directory (prefer fail-closed `unsafe_path`/`invalid_content`) and test both.
- **N-03:** PROOF safety test text must pin exact expected error code per fixture and include non-regular active files.
- **N-04:** Decide whether hard-linked active `change.md`/`process.md` are refused; recommend refusing with a pinned code and test.

## Checks performed (read-only)

- `pro5 run scope` matched the supplied snapshot; re-read all six contract files and inspected existing `src/run_state.rs` (`record_path`, parser/CLI error paths), `src/platform.rs` single-link behavior, `test/windows_journeys.rs` hard-link coverage, and installer/test/version locations.
- Did not run full `verify.sh`, Cargo/parity, hosted release/CI or model trials (spec-review scope).

## PDSA summary

- **Plan:** Verify all `fsr-spec-02` corrections and check new exact error-code claims against existing helper behavior.
- **Do/Study:** Prior corrections confirmed; found one error-code contradiction and four precision/coverage notes.
- **Act:** Read-only return; correct in one batch and run a focused snapshot check before implementation.
