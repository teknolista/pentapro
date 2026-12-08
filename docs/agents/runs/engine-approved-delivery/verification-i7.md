# I7 independent verification — 2026-12-08

- Run: `engine-approved-delivery`; frozen source snapshot `05ccf4883b0c7520478f5c104282904b04d910e8b5273d1fe8c369980fc9805f`; change scope `775f3f710834b6ea47a0bc8652decc1afac926d021579e575c5d708a4ae6c480`; all `62a9452e5c62f515325832705e4b571ee69f797ab1ddefc17248174445998f00`.
- Verifier: independent `factory_verifier` dispatch, read-only. It rebuilt the binary, recomputed scope before and after, and executed the required commands and 30 black-box journeys plus focused probes in disposable `/tmp/opencode` projects.
- Final verdict: **PASS WITH NOTES** (no blocking finding; expected boundary gaps explicit).

## Commands executed by the verifier

| Command | Result |
| --- | --- |
| `cargo build --locked --offline` | exit 0 |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0 |
| `cargo test --locked --offline` | 588 tests, 19 suites, 0 failed (35 `closeout`, 2 `delivery`) |
| `bash scripts/verify.sh` | exit 0 — 637 Markdown, 1829 links/anchors, 26 version checks, 0 issues |
| `git diff --check` | exit 0 |

## Behaviour exercised

- Happy path: approve → consolidate (exact staged bytes) → archive (declared moves and incoming-link update) → `delivery plan` (`base_revision`, closeout complete) → confirmed commit → confirmed push with matching `remote_observation` → `delivery verify` true → status 0 → reconcile 0 → rollback restores exact bytes.
- Fail-closed paths: missing approval, stale snapshot, path escape, held lock, missing/incorrect remote observation, non-success CI, missing/invalid usage arguments (exit 2 and JSON `usage_error` envelope), identical retry idempotency, changed plan bytes `plan_conflict`, terminal transitions, blockers on consolidate/archive/plan, symlinked run directory and state subdirectories.

## Findings raised and resolved during the gate

1. `delivery plan` fail-open on run blockers and open ledger operations → fixed with `require_no_blockers` and ledger checks; regression tests.
2. Re-approval followed by re-consolidation broke the effect chain → `latest_complete` selects the latest complete journal; regression test.
3. Plan omitted the base revision → added; cancelled archive skipped approval path scope → `authorize_paths`; both covered.
4. Consolidation and archive ignored run blockers → fixed; regression test.
5. Symlinked run directory allowed an external ledger write → `Ctx::load` rejects unsafe run directories and records; regression test.
6. Symlinked `approvals/`, `plans/` and `transactions/` were followed on read paths → `require_real_dir`; status reports findings, mutations fail `unsafe_path`; regression test.
7. Usage errors ignored `--json` → native `usage_error` envelope; archive accepted duplicate `removed_ids` → `plan_invalid`.

## Residual limits (explicit)

- **TX-09** journal-boundary crash injection is not executed; **TX-07** `recover --action complete` is probe-verified but has no repository regression test.
- TX-01/02/04/05/08/10, ARCHIVE-11, DELIVERY-06/08/12/14, APPROVAL-14 and CONSOL-12 have partial or probe-only coverage; BOUND-02/04 are source-inspection only.
- No real Git commit/push, remote query, CI run, merge, release or deployment was observed by the verifier; delivery evidence is synthetic.
- Linux x86_64 only; no multi-file power-loss or cross-platform certification.
