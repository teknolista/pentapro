# Specification review — frr-spec-01

- Invocation: `frr-spec-01` (role `factory-spec`, read-only)
- Reviewed snapshot: `084d7891d9b51b28bc61ccd680a9a3dcba198c8627682aa38cb84459259a9684`
- Contract basis at review: active change `pentapro/changes/factory-review-reconciliation/` (change hash `4fca9658…` at baseline)
- Verdict: **NOT READY** until B-01–B-03 are corrected; seven non-blocking notes.

## Blocking findings

- **B-01 — leading global `--json` dropped for `quiz`, `prototype`, `audit`; `src/main.rs` omitted from scope.** `src/main.rs` normalization removes leading `--json`/`--project` and only re-appends them for a fixed family list that omits those three. Baseline probes confirmed `pro5 --json quiz`, `pro5 --json prototype` and `pro5 --json audit` lose the flag. Fix: include `src/main.rs` in the contract/write scope and define leading-option routing (extend list / preserve unrecognized leading options); add leading-global regression probes including help/usage.
- **B-02 — pre-scan conflicts with `receipt exec -- <command> [args...]`.** Literal help/`--json` scanning across all arguments would intercept child argv after `--`. Fix: stop option/help pre-scan at `--`; arguments after `--` belong to the child; test `receipt exec --help` and child args `--help`/`--json` after delimiter.
- **B-03 — error classification/exit-code boundaries underspecified.** Existing `run` missing `--objective`/`--input`/`--expect-version` return `invalid_content`/exit 1; `delivery receipt` uses `invalid_content`/exit 2 for both usage and validation; `audit` no-args/unknown/missing-run currently behavior; `task --json` message precedence; bare vs `--json` quiz/prototype no-action behavior. Fix: add explicit usage-vs-validation/operational classification table with codes/exits and regression cases.

## Non-blocking findings

- **N-01:** annotate remaining stale statements in `pentapro/product/features.md:126,140` and `pentapro/project/architecture.md:108,112` (and consider README plan link wording), not only SPR-R6.
- **N-02:** evaluation record should explicitly cover `task --json` message precedence, entry-point ownership split (`pentapro` vs `software-factory`+`penta-pro`), dispersed session-resumption protocol, and residual parser/NaN semantics.
- **N-03:** proof should cover leading-global options, `receipt exec`, additional run/task/prototype actions, and `quiz --json`/`prototype --json` no-action behavior (family-level matrix or explicit coverage statement).
- **N-04:** parity doc should include all archived residual limits: repeated subtable header rejection, lone CR acceptance, CSS baseline regex, NaN metadata equality, output symlink behavior, Windows compile-only, historical differential/no release.
- **N-05:** specify fixture assertion method (assert `git ls-files` tracks `sub/AGENTS.log` plus exact hash); prefer a explicitly created empty excludes file over `.git/info/exclude`.
- **N-06:** either limit audit JSON-error change to usage errors or define operational codes/exit behavior with tests; raw success shape preserved.
- **N-07:** staged whitespace check must cover newly added untracked files before shipper handoff (`git diff --cached --check` or equivalent).

## Checks performed and limits

Read-only review of contract, evaluation draft, affected source modules, archived predecessors, baseline docs and run record; targeted CLI/hash probes in disposable `/tmp/opencode` fixtures. Full Cargo/collection gates were not run pre-implementation. Host-exposed model metadata: requested model/effort/usage unknown; observed model not independently verified. No files modified by the reviewer.
