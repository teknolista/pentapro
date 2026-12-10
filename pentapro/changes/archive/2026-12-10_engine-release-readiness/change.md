# Change: engine-release-readiness

- Status: **Accepted and archived (2026-12-10).** The developer authorized resolving the open 1.0-readiness items reported after I9 and updating the installed collection. This change covers only the remaining readiness work; accepted I1–I9 behavior, formats and records stay authoritative.
- Increment: I10 (sequential after accepted, archived and published I9; the developer explicitly authorized continuing).
- Baseline: archived I9 [2026-12-10_engine-full-parity](../2026-12-10_engine-full-parity/change.md); repository baseline `2b9d9897285c8073923ca42eddfa8240639b4414` (2026-12-10). Accepted I1–I9 behavior, formats and records remain authoritative.
- Authority: the 2026-12-10 developer instruction authorized correcting the reported pending items (`I9-PERF-07`, `I9-BOUND-12`, `I9-REL-01`, missing independent verification/review), then publishing through `factory-shipper`, and updating the project-installed PentaPRO collection. Tag, release and deployment remain separate.
- Problem and value: I9 delivered parity, cross-platform certification and distribution evidence, but three 1.0-readiness rows stayed open and no independent verification/review existed. Without closing them, the Engine cannot honestly become a 1.0 candidate.
- Outcome target: measured archive planning, a completed dependency advisory review with remediation, per-target install/upgrade/remove/rollback evidence, independent verification and review on a fixed snapshot, and a `1.0.0` candidate version whose release publication stays separately authorized.
- Scope: `scripts/engine/perf.py` archive-planning measurement; `scripts/engine/advisory_review.py` plus the advisory review record; CI install/upgrade/remove smoke per certified target; version bump in `Cargo.toml`/`Cargo.lock` and the affected test; parity ledger, capability matrix, performance record and run record reconciliation.
- Non-goals: no new runtime dependency, no network dependency in the Engine, no telemetry, no release, tag, deployment or merge beyond an authorized normal push, and no change to accepted I1–I9 behavior.
- Final evidence: the five-pillar records, the parity ledger rows, the advisory-review output, the performance record, CI runs for the three targets, the independent verifier/reviewer reports and explicit developer acceptance.
- Post-acceptance reconciliation: the 2026-12-10 [engine-i10-reconciliation](../2026-12-10_engine-i10-reconciliation/change.md) repair is implemented and the final-snapshot recheck and collection synchronization are owned by the reconciliation. The original evidence and decisions in this archived change remain evidence for the snapshot they name; the reconciliation owns later corrections. Gate outcomes, fingerprints and publication history are preserved; the stale closure status is explained in the run-directory `ERRATA.md`, not rewritten.
- Next action: **None.** The correction and final recheck are recorded in the reconciliation change and its run record.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md).
