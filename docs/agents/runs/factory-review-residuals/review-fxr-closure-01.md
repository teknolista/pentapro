# Closure review — `fxr-review-closure-01` (CHANGES REQUESTED)

- Run/task: `factory-review-residuals`, `FXR-T4-review`, attempt 1; role `factory-reviewer`; fresh assignment; observed session `ses_d517586e9ffe4pmTYZI6IK84Ml`.
- Snapshot: HEAD `42e204e93b2edd60e32457703439fae107abc8e1`; source `3d8bcf0a4bc17c3378a510f673b9fed71b92dafe2869b37e3b4510c6ecf31b23`; all `ac998da4b6bb89644efcd594019f6d94a51cab28a945e31c4c45810ecb2ff1df`; archived change; run record v5 ARCHIVE. Read-only.
- Verdict: **CHANGES REQUESTED** — 1 blocking, 2 non-blocking.

## Findings

- **B-1 blocking:** `skills/pentapro-engine/SKILL.md:34` still stated the push/PR Engine workflow exercises Linux/macOS/Windows natively without receipt-lane qualification, conflicting with FXR-R3/SC-FXR-4 and the qualified README/AGENTS/inventory/distribution text; `.agents/skills` mirror carried the same line. Correction: qualify the sentence for non-receipt pushes/PR/manual dispatch vs validated receipt-only push closeouts, refresh the mirror and pin the clause in documentation tests.
- **NB-1:** `pentapro/proof/verification.md:198` said no Pro5 source/dependency/skill/tag/release change though skill description/link/version changed; use `skill-inventory`.
- **NB-2:** `run.json` task `FXR-T1` evidence cited reviewed hash `72cf4d57...` while stable pre-archive gate snapshot was recaptured to `e1bb3c39...`; clarify both hashes.

Checks run: snapshot/scope/check/check-records/events summary/receipt probes/host/validate/lessons/package/inventory/link/whitespace checks; archived/baseline/index/mirrors/tests/dispositions otherwise consistent. PDSA: fresh closure review found skill-claim gap; no edits. Lesson candidate: sweep maintained skill entrypoints/references for affected absolute claims when adding a CI exception and pin qualified wording.
