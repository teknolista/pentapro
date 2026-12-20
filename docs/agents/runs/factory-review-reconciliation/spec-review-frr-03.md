# Final delta specification review — frr-spec-03

- Invocation: `frr-spec-03` (role `factory-spec`, read-only, delta after `frr-spec-01`/`02`)
- Reviewed snapshot: `864f94888ac3d1d9c966ce38a70d0cc5c37082a1cff7fe9588602546fc76dc63`
- Change-scope hash reviewed: `fa98adda25cb88f9576d7c34d75d5fc66e69ccbfd3c76f9b78a152127bba99f0`
- Verdict: **PASS WITH NOTES** — contract is reviewable; implementation may proceed; 0 blocking findings; 2 editorial notes (N-11 scope summary wording, N-12 closeout helper wording).

## Verified resolutions

- **B-04 resolved:** per-consumer leading-option routing is explicit and feasible in `src/main.rs`: leading `--json` normalized for listed custom runtime families including `quiz`/`prototype`/`audit` and inserted before `--`; leading `--project` normalized only for parsers that accept it; unsupported leading `--project` before `quiz`/`receipt`/`audit` classified `usage_error`/exit 2 (JSON envelope when JSON mode active); non-runtime/top-level routes (`compat`, `archive recover`, Clap) preserve baseline behavior and facade human output; `receipt exec` option scan stops at `--` and child argv is untouched, including leading `--json` before `receipt exec`.
- **N-08 resolved:** PROOF FRR-R4 row enumerates `features.md:126,140`, `architecture.md:108,112`, `README.md:100`, root `AGENTS.md` and archive checks.
- **N-09 resolved:** PRODUCTION compatibility summary records `run` required-option moves, `events summary --input`, audit usage exit-2 reclassification, delivery receipt split, audit `audit_error`/exit 1, quiz/prototype `invalid_content`/exit 1, unsupported leading `--project`, and unchanged non-runtime behavior.
- Earlier B-02/B-03/N-01–N-07 resolutions confirmed. `pro5 run check` returned rc 0 with reconciled snapshot before this final review.

## Non-blocking notes (recorded, no normative change)

- **N-11:** `change.md` scope summary can name the specific SFR/architecture/README targets during consolidation wording sync.
- **N-12:** `project.md` closeout-helper wording could distinguish `closeout`'s own `usage_error` helper from `factory::usage_fail`; behavior is unchanged.

## Limits

Read-only verification; no files modified; full Cargo/collection suites were not run pre-implementation. No new lesson identified by reviewer.
