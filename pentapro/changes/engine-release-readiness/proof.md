# PROOF — evidence and gates

| Gate | Scope | Meaning | State |
| --- | --- | --- | --- |
| RR-SPEC | Contract | Requirements RR-1..RR-8 and scenarios are reviewable and cover the requested closure | Pending |
| RR-PERF | 1.0 readiness | `archive_planning` measured with iterations and p50/p95; method recorded | **Passed** (2026-12-10) |
| RR-SEC | 1.0 readiness | Advisory review over the pinned database reports no applicable finding | **Passed** (2026-12-10) |
| RR-DIST | 1.0 readiness | Install/upgrade/remove/rollback smoke green on the three certified runners | Pending CI |
| RR-PARITY | 1.0 readiness | Strict parity passes with zero unreferenced matrix rows | Pending `I9-REL-01` |
| RR-VERIFY | Result acceptance | Independent verifier report on the fixed snapshot | Pending |
| RR-REVIEW | Result acceptance | Independent reviewer report on the fixed snapshot | Pending |
| RR-VERSION | 1.0 readiness | `1.0.0` candidate in manifest, lock and `--version`; facade still `2.2.0` | Pending |
| RR-ACCEPT | Consolidation | Explicit developer acceptance | Pending |
| RR-CLOSE | Programme closure | Consolidation, archive and publication receipts | Pending |

## Evidence expected

- `docs/agents/runs/engine-release-readiness/advisory-review.json` and `advisory-review.md` with the database revision.
- `docs/agents/runs/engine-release-readiness/performance.json` and `performance.md` with the planning scenario.
- CI runs for Linux x86_64, macOS arm64 and Windows x86_64 showing the install smoke.
- `docs/agents/runs/engine-release-readiness/verification.md` and `review.md`.
- Parity test output and the regenerated capability matrix.

## Limits

Structural checks and recorded evidence do not prove semantic correctness. Independent means a separate review context, not a different human or model.
