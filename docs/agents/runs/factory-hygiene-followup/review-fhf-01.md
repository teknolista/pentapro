# Fresh independent review `fhf-review-01`

- **Task:** `FHF-T4-REVIEW`; **Run:** `factory-hygiene-followup`; **Invocation:** `fhf-review-01`
- **Record:** `docs/agents/runs/factory-hygiene-followup/run.json` v3, state `VERIFY`
- **Input/tested snapshot:** `49bdbbbbbe7a1d7de1944e073346858e8c8139969c05913aaca14c2bc19087bc` at HEAD `6bc0390c98e471bcc14c32c6d21c92ba3cdd56fc`; source `e66c834ff80636ac663dd99307de9ce51d702451f1318777d19614330bac3a01`; change `1ce41ebdfd50793c01c668574583db56a26505f0e26fafdd52c64b206c47b203`; unchanged before/after checks.
- **Environment:** Linux 6.8.0-155-generic x86_64; Cargo/rustc 1.100.1; Python 3.12.6; Node v26.15.1; pro5 1.1.0.
- **Verdict: PASS WITH NOTES — 0 blocking findings, 4 non-blocking findings.**

## Blocking

None. No product/runtime change; existing tests intact; local Cargo, parity, Windows-target, collection, archive-preservation, link and evidence checks passed.

## Non-blocking findings

- **FHF-REV-01 (P2, non-blocking) — Engine-workflow static test false-green/incomplete for mutation/security/order claims.** In-memory YAML mutations all passed: removing `Test CLI` still matched `cargo test --locked` as substring of parity command; commenting out formatting passed because raw text included comments; removing `workflow_dispatch`, macOS strict-parity env, `persist-credentials: false`, changing checkout SHA, or reordering steps passed. Correction: parse active non-comment step commands; require exact standalone commands; assert triggers including `workflow_dispatch`, exact pinned checkout action + `persist-credentials: false`, strict-parity settings all jobs, required step order; add mutation controls like `test_verify_sh.py`.
- **FHF-REV-02 (P2, non-blocking) — Active contract/process records still report `fhf-spec-02` pending / `FHF-T1` incomplete.** `change.md`/`process.md` lag passed `fhf-spec` gate, events and `run.json`; align lifecycle/tasks/next-action before closure and resave record/spec evidence per protocol.
- **FHF-REV-03 (P3, non-blocking) — `fhf-spec` gate snapshot newer than actually reviewed contract.** `spec-review-fhf-02.md` reviewed change `f32ddc6d…`; gate snapshot `1ce41ebd…` after NB-02 editorial edits. Record reviewed hash and exact editorial delta in gate reason/proof or run delta spec on final contract; retain only if protocol permits editorial resync.
- **FHF-REV-04 (P3, non-blocking) — Two active docs misdescribe prior state.** `docs/reference/factory-script-inventory.md:3` says "compiled runtime helpers" instead of previous Python helpers; `docs/pentapro-unified-development-plan.md:534` says lessons LL-063/066/068 "não foram implementadas" although LL-066/068 had implemented corrections and only residual follow-ups were deferred. Restore accurate wording.

## Verified scope and prior dispositions

Executable-fixture sweep and gating hold; archive active 0/0, archive 70 entries/99 legacy findings in boundary, prefix identical to baseline, LL-069/070 new, hash matches proof; manifest identical/moved/55 files; review-index links resolve/old path absent/closure entry pending; plan/triage present; PR-01 fixed; PR-02 observation unchanged; PR-03 rejected with gating evidence; PR-04 manual harness limitation unchanged; PR-05 test exists but effectiveness gap is FHF-REV-01; PR-06/07 limits documented; PR-08 destinations enumerated/publication pending.

## Checks executed

`pro5 run scope`, `run check` exit 0 v3 VERIFY, `events summary` (4 invocations, 2 accepted spec, 2 open verify/review), lessons active 0/0 and archive 70/99, host check 18/18 current, inventory OK 55, validate_collection 1133 MD/3026 links/27 versions/0 issues, `bash scripts/verify.sh` exit 0 (1132 MD/3026 links/55 inventory/20 cases/242 Python OK/14 skipped/Node 27+4/whitespace clean), cargo fmt/clippy/test 33 groups/1166 passed, parity 10/10, Windows check/clippy, focused Python 15 OK, hash/prefix/old-path/mirror/git-diff checks, in-memory workflow mutation probe. No files edited.

## Gaps/limits

Native Windows/macOS runtime, hosted CI, pinned-oracle differential replay, live host/model trials, archive move, shipper publication/closeout not executed; Windows compile/lint only. Verify report appeared concurrently (run artifacts excluded from fingerprints); source/change/all hashes unchanged.

## PDSA summary

Plan: inspect full diff/untracked artifacts, validate hashes/counts/links/dispositions, run safe gates and adversarial workflow mutations. Do/Study: source/test/collection/archive/path checks pass; found weak static workflow guard, lagging active records, spec-gate hash provenance gap and two wording inaccuracies. Act: PASS WITH NOTES, 0 blocking; route four non-blocking corrections before closure/archive.
