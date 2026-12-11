# I12 independent review — round 4

Invocation: `i12-review-04`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree; `source` `c802b5d8b3bfbb11964f69503dae7f4e12f728d57870683a213e0474c96e4785`; `change` `812856c0f26e2d514ab51c941cd3856e160dd94922a0983d1a9f14d4dab4bfd9`; `all` `69fe6102c9f6e74f8cb734f8ab2fcac6fd93124d03fe7e8907e3afec2f796a57`.

Verdict: **NOT PASS — two blocking evidence/status findings.** The implementation, guards, recovery paths and tests passed every local gate; no functional regression was found. The blocking set was documentation and test-evidence accuracy.

## Checks executed

`cargo fmt --all --check`, Linux clippy, Windows-target check/clippy, `cargo test --locked` (678 passed; unit 221, closeout 43, i8 41), strict parity, `scripts/verify.sh` (756 Markdown at that snapshot), `validate_collection.py`, and `run_state.py check`; full `src/` and test diff inspection.

## Blocking findings

1. **B1 — Status text claimed final verification/review were recorded or passed while the run record kept both gates pending.** `change.md`, `oracle-matrix.md`, `proof.md`, `process.md`, roadmap and index were ahead of the gate stamps.
2. **B2 — The claimed multi-file second recovery was absent** from `closeout_multi_file_crash_converges`; the test called each direction once.

## Non-blocking findings

- Consolidation/modify matrices omitted per-case link and mode assertions promised by the proof plan.
- The apply-path hard-link half was refused by `managed_target` before reaching the handle reader; the sparse half did reach it.
- Setup recovery refusal did not assert the journal status.
- Two lesson details were inaccurate (a round label and a nonexistent closure task).
- Oversized apply refusal occurs after transaction staging artifacts exist, though before any target write.
- The two-link different-identity cleanup branch was untested.

## Result

The orchestrator corrected the batch: neutral status wording, real second recovery in the multi-file test, mode/link assertions, setup refusal journal status, foreign-identity cleanup unit, lesson corrections and narrowed evidence wording. Round 5 re-checked the corrections.

## Limits

Windows and macOS runtime, power loss, unsupported-hard-link filesystems, the pre-I12 non-terminal setup journal and CI run IDs remain unverified. The reviewer made no source change and wrote no shared record at the time of this round.
