# Review — `factory-metrics-pilot` (`fmp-review-01`)

- **Run / task / invocation:** `factory-metrics-pilot` / `FMP-T3-REVIEW` / `fmp-review-01`
- **Role:** fresh `factory-reviewer`, read-only
- **Baseline:** `HEAD` `0f8a4690cfb65e1f73582cf8f349c0925c4e29ed` + uncommitted working tree
- **Scope hashes exercised:** `source` `dab8eeefbdd56840ab37e207441b95570d105b717724909b15adbb5b79db9002`, `change` `b392e12ace6b8ddbe4b761b7e155941dd63f1f0c74778452608818825f20c62e`, `all` `cd0dc42e41118c679207421363a2674c675f4c38a1b9d53ff4c0d3cb71fb1813`
- **Verdict:** **CHANGES REQUESTED** — 1 blocking finding, 5 non-blocking findings

## Blocking findings

- **B-01 — Pilot baseline misstates event counts and omits available timing (FMP-R3 evidence).** `pilot-baseline.md` labeled invocation counts 6–8 as "event counts" (actual `events.jsonl` lines are 28/28/24) and stated "no wall time/project timing" while `events summary` exposes per-invocation `duration_seconds` for every invocation (ranges 190–1253, 54–1901, 95–853 s) though `usage` and `project_wall_time_seconds` are null. Required correction: add available timing/usage column, correct count wording/claim, retain no-efficiency-claim limitation and unchanged frozen hashes.

## Non-blocking findings

- **N-01:** Guidance identifier constraints slightly imprecise (metric/metric_id must start with lowercase letter, max 64; metric_id allows underscore/hyphen). Clarify and pin.
- **N-02:** Python schema test is a local mirror; strengthen details scalar/byte and metric_id/run_id/timestamp/value negative controls; Pro5 remains authoritative schema. (The example was accepted by actual Pro5 in temp probe.)
- **N-03:** `source: reported` used for developer intervention while guidance maps reported to host/CI; broaden documented mapping to developer-supplied or align record.
- **N-04:** LL-081 says post-review metrics recorded while only initial 4 exist; reconcile after appending.
- **N-05:** README review pointer lost conjunction/comma before 2026-12-23 delivery correction.

## Test-quality and inspection summary

Tests are meaningful and non-fragile; existing assertions preserved (only expected `3.10.1`→`3.10.2` updates); scenarios cover positive/negative metrics pilot and shared-resource delegation; guidance adds no runtime/schema/gate behavior; versions/docs synchronized (Software Factory 1.9.2, bundle 3.10.2, stale operations 3.9.0 fixed); no `src/`, `test/`, `Cargo.*`, `.github/` or new skill/script/role change; frozen records and user documents untouched. Reviews limits: no full Rust/Python/Node/verify rerun, no hosted CI/native non-Linux/trials.

## PDSA summary

- **Plan:** Adversarially inspect contract vs guidance, delegation wording, tests/scenarios, pilot evidence, versions/sync and scope.
- **Do:** Read diff/source/tests/evidence, ran focused checks, exact read-only baseline summaries, hashes and temp Pro5 probes.
- **Study:** Guidance/delegation/versions coherent; pilot baseline accuracy/column defect (B-01) plus precision/test/editorial notes.
- **Act:** CHANGES REQUESTED; correct B-01 and batch notes, then delta re-review before acceptance.
