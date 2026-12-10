# Change: engine-i10-reconciliation

- Status: **Accepted and archived (2026-12-10); publication pending.** The developer authorized correcting the findings of the read-only review of I10 and updating the project-installed PentaPRO collection.
- Increment: post-I10 reconciliation (not a new Engine increment).
- Baseline: accepted/archived/published I10 [2026-12-10_engine-release-readiness](../2026-12-10_engine-release-readiness/change.md); repository baseline `adea54073a37d0f021783a5e1211d2a15e366662`. I1–I10 behavior and evidence remain authoritative.
- Authority: the 2026-12-10 developer instruction authorized the recommended corrections, the installed-collection update, and normal commit/push through `factory-shipper`. Tag, release and deployment remain separate.
- Problem and value: the I10 review found two blockers — the advisory CLI crashes at the final snapshot, and the independent reports cover `b91ba57` rather than the final code — plus stale collection documentation and several harness gaps. Without correction, the published acceptance overstates the evidence and a documented Engine command fails.
- Outcome target: a working advisory CLI with regression tests, independent verification/review on the corrected snapshot, consistent I10/collection records, complete script inventory coverage, and an installed collection that supports Engine work.
- Scope: `scripts/engine/advisory_review.py` and its tests; the factory `run_events.py` read-only summary; I10 archive status pointers and run-record pointers; README, root pillars, routing, distribution, host-readiness, evaluation and script-inventory documents; the `pentapro-engine` skill (advisory command, scenario brief, version) and plugin metadata; the local `.agents/` installation.
- Non-goals: no Engine command, flag, output or compatibility change; no new runtime dependency; no rewrite of accepted I10 decisions, gates, fingerprints, event history, evidence bytes or publication history. The frozen I10 `run.json` is not edited; a dated errata note and this reconciliation run own later corrections. No tag, release, deployment or force push.
- Final evidence: the corrected source and tests, a fresh advisory review at the pinned `b6bd079d` revision, independent verifier/reviewer reports naming the base HEAD and source-scope hash, `scripts/verify.sh`, `cargo test`, strict parity, plugin/collection validation, CI, and the published reconciliation revision (pending).
- Next action: Publish through `factory_shipper` and record the shipped commit, push observation, CI runs and receipts. Only then claim publication.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md).
