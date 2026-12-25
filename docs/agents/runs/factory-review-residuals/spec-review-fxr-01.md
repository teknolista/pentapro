# Specification review — `fxr-spec-01` (NOT READY)

- Run/task: `factory-review-residuals`, `FXR-T1`, attempt 1; role `factory-spec`; fresh assignment; observed session `ses_d51a9d159ffebRze7TNSq55mL4`.
- Snapshot: HEAD `42e204e93b2edd60e32457703439fae107abc8e1`; aggregate change `c0221b60d99cb229777b8fdf4c2463f593a41307c21a2add06daab8da1cccc10`; source `59e43ae55cc76ac4112d9b3f95a0b31708d29eb948294b05da5be09559c33ae1`; all `206ed3f9a734eda516a6b1924d0b3b139d2bc07f7fd31edb2bb7ea184fee2e84`. Read-only.
- Verdict: **NOT READY** — 3 blocking contract inconsistencies, 6 non-blocking notes. Confirmed the residual defects against source: `test_instruction_ownership.py` failed 23 tests/1 failure listing new untracked files; receipt-only `df255ec..42e204e` classified true/valid while engine CI ran full matrix; mirrors/profile overrides clean manually; all five doc gaps present.

## Blocking findings

1. **B-1 mirror guard suppressed output:** `project.md` pinned `diff -rq ... >/dev/null` despite product/production requiring a clear diff; `set -euo pipefail` would fail without diagnostic.
2. **B-2 mirror-refresh ordering:** contract said refresh after source verification while new `verify.sh` guard fails stale mirrors after canonical skill edits; refresh must precede local `verify.sh`/T3/T4 gates.
3. **B-3 PR/manual-dispatch full matrix conflict:** requirement kept PR/manual dispatch full, but job gate only checked `needs.scope.outputs.receipts_only != 'true'`; push-only classification/fallback must ensure PR/manual dispatch always run full jobs.

## Non-blocking notes

1. Closure proof needs task sync (six tasks/check-records tasks_checked 6), `pro5 run check`, archived contracts path update; active check can pass vacuously with zero tasks.
2. Proof receipt probes need concrete SHAs and expected statuses; malformed `--validate` exit 2 control.
3. Enumerate stale absolute CI statements (README three-target on every push, AGENTS, inventory/manifest, runs README, distribution probe wording).
4. Archived-contract check helper needs root/temp fixture negative controls (missing proof, missing index entry, active same-name) and call-count verification for duplicate `clause_errors` removal.
5. Bound `scope` job timeout (10–15 min).
6. Preserve durable per-claim disposition of attached responses.

Commands run included `pro5 run scope/validate/host/lessons/check-records/delivery receipt`, package/collection/inventory checks, workflow YAML parse, focused Python suites, mirror diffs; no project edits. PDSA: verified each residual and preflighted proof commands; reported inconsistencies; no implementation. Lesson candidate: cross-check new verification command output/ordering/trigger scope against requirements and execute proposed acceptance probes before specification review.
