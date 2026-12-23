# Focused final delta specification review `fsr-spec-04`

- **Task:** `FSR-T1`; **Run:** `factory-sync-release` (run record v5, `CONTRACT`); **Invocation:** `fsr-spec-04`, attempt 4
- **Reviewed snapshot:** `2c9a754f76563826af40910da84d5f89e9efd48e9811cde2d76f9386af578512` at HEAD `34b223099bc63e6e439475728634553386d6926a`; `change` hash `fff97980bb01903db62e0171eb17f39e6bd6cdfa22386e3e2c17b6ee20a70314`
- **Verdict:** **READY WITH NOTES** — 0 blocking findings, 2 non-blocking findings.
- **Prior round status:** `fsr-spec-03` B-01 (record hard-link error code) and N-01–N-04 corrections verified present and consistent across the six records.

## Non-blocking findings

- **N-01 — Stale lifecycle status and PROOF report index.** `change.md:3` mentioned `fsr-spec-03` pending while lifecycle named `fsr-spec-04`; `proof.md` report index omitted `spec-review-fsr-04.md`. Applied in the implementation bookkeeping batch.
- **N-02 — Define `<date>_<name>` archive matching predicate.** Pin the accepted archive naming pattern (`YYYY-MM-DD_<name>` with ASCII digits or exact `<name>`) and add a positive real-archive naming test plus a non-matching suffix collision test. Applied in contract/bookkeeping and tests.

## Verification of `fsr-spec-03` corrections

- Record-path codes match existing `record_path`/`single_link_path` behavior.
- Archive fallback matching entries fail closed (`unsafe_path` symlink, `invalid_content` non-directory) with zero/one/multiple non-symlink directory outcomes pinned.
- Active `change.md`/`process.md` require non-symlink regular single-link files with no-follow UTF-8 reading and exact codes.
- Pure archived vs archived+missing summary consistent with matrix.
- Prior corrections (resolution matrix, parser/fences, finding schema/order/message, CLI option/error envelope, Setup PentaPRO 2.13.0 guide, pre/post-T5 split, installer tokens, authored scenarios, closure/disposition wording, capability probing) remain consistent.

## Checks performed (read-only)

- `pro5 run scope --project . --json` matched the supplied snapshot; re-read six contract files; inspected `src/run_state.rs` (`record_path`, option/help paths), `src/platform.rs` (`single_link_path`, `open_read_nofollow`, `link_count_file`), archive naming, README/test/version locations.
- Did not run full `verify.sh`, Cargo/parity, hosted release/CI or model trials (spec-review scope).

## PDSA summary

- **Plan:** Verify all `fsr-spec-03` corrections in the six records for consistency/feasibility.
- **Do/Study:** All blocking and non-blocking prior findings resolved; only two non-blocking bookkeeping/precision notes remain.
- **Act:** READY WITH NOTES; proceed to implementation without another specification round.
