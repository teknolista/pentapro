# Review conv-review-01

Read-only `factory-reviewer` assessment of run `factory-pro5-convergence` on assigned source snapshot `c014c1578cf65ce15e8a8e8a6529969db24440668e2c31135bb573912497fbba` (observed later docs/run-record correction at source `a703f01be4b7962461b739860b87ea43ea6ccdc31364b654adf412fee16f3a15`; no reviewed source/test file changed during review), 2026-12-19.

Verdict: **NOT READY** — four blocking defects and four non-blocking findings. Declared deterministic gates were genuinely green, but did not cover the reproduced defects.

Blocking:
- R-01: prototype build failed on valid bare relative output files and panicked on `..` output paths (with directory side effect).
- R-02: prototype package/template overwrite protection was bypassable via relative discovered templates/equal template output, falsely rejected external templates, and created parent directories before refusal.
- R-03: TOML profile parser reported truncated unterminated Codex profiles as `current` and rejected valid table headers with comments; metadata comparison did not normalize TOML semantics.
- R-04: prototype markup scanner rejected valid HTML with quoted `>` attributes and literal `<`/`<=` text accepted by the baseline helper.

Non-blocking: N-01 predictable/symlink-following staging file; N-02 unbounded fragment read before size check; N-03 undocumented raw `host check --json` output/error channels; N-04 weaker replacement test coverage than deleted helper suites.

Corrections recorded in this revision: canonical output resolution and pre-side-effect validation; input/package-boundary protection with canonical template in consumed set; bounded reads and exclusive randomized 0600 staging; strict TOML parser with semantic metadata equality plus valid/malformed unit and integration tests; quote-aware HTML scanner preserving `<`/`<=` text with active/malformed rejection; README compatibility note; added native regression tests for R-01–R-04 and unconfirmed receipt refusal. Re-review required on the corrected snapshot. See run record and `events.jsonl`.
