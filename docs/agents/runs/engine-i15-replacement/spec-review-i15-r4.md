# Focused specification re-review — round 4 (I15)

Invocation `i15-spec-04` (session `ses_d8130de47ffeU7GxYPmMHm10Rw`, `factory-spec`, read-only), run `engine-i15-replacement`.
Reviewed snapshot: change `df438a28f62a58f3748623a057444e8fcc4529c84a3f72c9eaf2af3ffd5a1812`; run record v6; baseline HEAD `ea6fdfcf5c6f72410113a064bc4d387e911399de`. No repository or run-record edits by reviewer; no implementation.

## Verdict: PASS WITH NOTES (no blocking findings)

B6–B9 and N7–N11 resolved consistently; notes are clarifications/editorial corrections, not blockers to implementation.

### Round-3 findings verification
- B6 resolved (project.md-only 2.4.1 consent/asks/note/warning/prompt/force; project.md+released auto-remove preserving project.md; direct oracle probes match).
- B7 resolved (`{behind,ahead}` raw JSON order pinned everywhere; direct probe matches).
- B8 resolved (hard `store_pointer_invalid` only no-planning-shape; planning-shaped unparseable config proceeds/installs/preserves bytes/exits 0 with exact guidance; direct probes match).
- B9 resolved (`I15-D-11` declares user-owned linked copy preservation divergence; parity current-copy-with-lone-extra distinguished; all seven records, tests, ledger plan consistent; direct probe matches).
- N7 resolved (directory-based dirs/marker-managed vs others/empty vacuous/mixed individual removal/markerless preservation/file-parent retention/init cleanup consistent and match oracle).
- N8 resolved (`done`/`missing` not `pending`; skipped `skipped`; blocked warning/dependency shapes consistent).
- N9 resolved with notes (empty/whitespace-only, LF/UTF-8 comments, multi-comment/blank-line, block maps, flow limit, flow already-project no-op, planning-shaped unparseable, guards; direct probes confirm ordinary outputs; flow limit explicit/ledgered).
- N10 resolved with notes (Engine `sanitize_inline(value,200)` scalar-count/control/trim/never-split pinned; ordinary ASCII/control/long parity, non-BMP/trim-edge limits, fixture intent, divergence-row coverage).
- N11 resolved (doctor full templates pinned in product.md; matrix/proof reference them).

### Non-blocking notes (clarifications applied by orchestrator in one batch)
- N12: `change.md` outcome target wording implied `project.md` could be removed when consented/forced; rephrase edited legacy vs unconditional project.md preservation; production same clarity.
- N13: Flow-style limit vs block-style non-project scalar replacement precedence; qualify block mapping and state any flow-style required write including non-project skillsScope hits flow limit; specify block null/sequence/map skillsScope replaced.
- N14: Planning-shape definition reuse exact `pointer::classify`/oracle (`specs`/`changes` dir exists without `.openspec-store/store.yaml` store metadata); qualify guidance only when save attempted (explicit project scope, ≥1 tool, no failed setup).
- N15: Comment-only boundaries: existing multi-comment/blank-line preserves trailing layout without second blank line; bare `---` rejected valid-mapping reason; fixtures.
- N16: Doctor trim-edge divergence concrete boundary (e.g. leading/trailing U+FEFF BOM: JS trim removes, Engine trim keeps) and divergence-row description covers trim-edge + non-BMP scalar truncation.
- N17: `LinkSpot::User` non-expected-link drift wording: report drift when content/readability differs (edited-copy canonical fixture); don't claim every non-expected link target reports drift if content identical.

## PDSA summary
Plan: recheck seven corrected records for B6-B9/N7-N11, verify direct 2.4.1 behavior and Engine feasibility, check traceability/counts/Option A boundaries. Do: read records/run; read-only oracle probes for project.md-only/force/released, init boundaries, scalar values; compared Engine source/tests. Study: all blocking resolved; remaining notes editorial/precedence/fixture precision. Act: PASS WITH NOTES; no required review round; notes applied as one batch by orchestrator; implementation authorized after gate stamping.

## Lesson candidate (English)
- Context: Final re-review of parity contract after correction batch.
- Evidence: Direct probes confirmed project.md-only consent, init boundaries, drift key order, user-copy overwrite; remaining findings were a leftover "unless consented/forced" summary phrase and edge precedence/fixture gaps.
- Cause confidence: High for probe-backed behaviors; medium whether boundary cases need divergence rows vs fixture wording.
- Correction/result: Read-only review returned non-blocking notes only; no files changed by reviewer.
- Prevention: Cross-check every summary sentence against detailed clauses, especially unless/always/never qualifiers; build a syntax/value classification table for config-save cases with explicit precedence.
- Limits: Pinned OpenSpec 2.4.1 commit `288182470c89874d098609396b98ce129ff4d4ab` and Engine baseline `ea6fdfcf5c6f72410113a064bc4d387e911399de` Linux host only; no Windows/macOS runtime, 2.5.x/2.6.x, implementation builds or full tests executed.
