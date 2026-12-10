# PRODUCT — Engine 1.0 readiness closure

## Purpose

Close the three 1.0-readiness rows that I9 left open and supply the independent verification/review that I9 disclosed as missing, so the Engine can be declared a **1.0.0 candidate** without overstating parity, security or distribution evidence.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| RR-1 | Archive planning on a medium change is measured and recorded (`I9-PERF-07`). | Given the release binary and a fixture change with 50 added requirements, when the performance harness runs, then it records p50/p95 planning milliseconds with a named method and no new CLI or environment surface. |
| RR-2 | The approved dependency set is reviewed against a pinned advisory database (`I9-BOUND-12`). | Given `Cargo.lock` and an advisory-database checkout, when the review runs, then it reports the database revision, matching advisories and findings, and any affected version is upgraded or explicitly dispositioned. |
| RR-3 | Each certified target has an install, upgrade, remove and rollback smoke (`G-DIST`). | Given a release artifact on the target runner, when the smoke runs, then the binary executes, is replaced by the verified previous artifact, is removed, and project data survives. |
| RR-4 | Independent verification and review exist on a fixed snapshot (`G-VERIFY`, `G-REVIEW`). | Given the fixed implementation snapshot, when the verifier and reviewer run, then each returns findings labelled blocking or non-blocking with commands and coverage. |
| RR-5 | The native version may report `1.0.0` only after RR-1..RR-4 and the I9 gates pass (`I9-REL-01`). | Given all gates passing, when the version gate is closed, then `Cargo.toml`, `Cargo.lock` and `pentapro --version` report `1.0.0`, and the compatibility facade still reports `2.2.0`. |
| RR-6 | The parity ledger, matrix, capability matrix and performance record reflect the closed rows. | Given the new evidence, when the parity test and capability-matrix check run, then zero required matrix rows remain unreferenced and the generated artifacts are current. |
| RR-7 | Accepted I1–I9 behavior and records are unchanged. | Given the full suite, when it runs, then all previously accepted tests pass and no accepted format changes. |
| RR-8 | Release publication remains separate. | Given the accepted 1.0 candidate, when delivery completes, then only a normal commit and push occur; no tag, release, deployment or registry publication is performed. |

## Acceptance criteria

1. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `scripts/verify.sh` pass.
2. `cargo test --test parity` reports 287+ ledger rows, 92/92 registry surfaces and **zero** unreferenced matrix rows; strict mode passes.
3. `scripts/engine/advisory_review.py` reports `status: pass` for the locked set and the review record names the database revision.
4. The performance record contains an `archive_planning` scenario with iterations and p50/p95.
5. CI is green on Linux x86_64, macOS arm64 and Windows x86_64, including the per-target install/upgrade/remove smoke.
6. Independent verifier and reviewer reports exist on the fixed snapshot and no blocking finding remains.
7. `pentapro --version` prints `pentapro 1.0.0` and `compat openspec version` still prints `2.2.0`.

## Limits

- Timing remains specific to the recorded Linux reference environment; CI timing is a smoke guardrail.
- The advisory review covers the RustSec database revision recorded at review time; it is not a legal or exploitability ruling.
- The install smoke proves artifact handling on each runner, not an OS package manager integration.
- A 1.0 candidate is not a released 1.0: tag, release and deployment stay unauthorized until separately granted.
