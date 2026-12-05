# Change: engine-extended-parity

- Status: **Accepted/archived (2026-12-05).** Developer approved the reviewed decision set on 2026-12-05. S1–S8 are implemented with tests and S9 evidence (differential families, security/permission cases, docs); the full suite, clippy and the pinned differential pass. No publication yet.
- Increment: I5 (sequential after I4; I6 starts only after I5 closure).
- Baseline: accepted I4 [engine-stores-worksets](../2026-12-04_engine-stores-worksets/change.md); Engine roadmap [engine-roadmap.md](../../../process/engine-roadmap.md); pinned OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`.
- Authority: developer requested sequential Engine completion (I5→I9), authorized opening I5 on 2026-12-04, and required a five-pillar contract plus spec review before dependent implementation. Opening the change does not authorize implementation, dependencies, publication, merge, release or deployment.
- Outcome target: complete the remaining pinned-2.2.0 surfaces owned by I5 (ENG-011, ENG-007, ENG-006/012) and the interactive surfaces I4 deferred: static `view`, shell completions and `__complete`, local `version` plus explicit network refusal, `install` refusal, global `config`/profile operations, skills-only `init`/`update` integrations and the supported-tools catalog, interactive store/workset prompts, and real `workset open`/`.code-workspace` generation.
- Scope: the noninteractive and interactive compatibility surface specified in [product.md](product.md) and [oracle-matrix.md](oracle-matrix.md), delivered in independently verifiable slices. Native I1 commands and accepted I2–I4 behavior remain unchanged.
- Proposed explicit divergences (require developer approval before implementation): no registry upgrade check or self-upgrade; no standalone `install` download; project-scoped skills only (default global refused); no telemetry or first-run completion tip; host-dependent prompt rendering not byte-identical; engine-native completions (no byte-equality); version standalone mapping; atomic 0600 global config; `config edit` refusal; Windows/macOS runtime modeled only. Init/update bounded global side effects (`projects.json`, profile migration) are in scope.
- Non-goals: full OpenSpec parity outside I5; 1.0/distribution claims; network, telemetry, model calls, background services; merge, release or deployment.
- Approval set for G-SPEC: **I5-D-01..15**, the `globset` dependency, pinned asset capture, the bounded global side effects (`projects.json` best-effort + extend-mode/update profile migration), and the confirmation that I4-D-01/02 remain in I5 scope. None is authorized yet.
- Next: capture pinned assets, then implement S2/S1/S3/S6/S7/S8/S9; close the interactive `config profile` picker within S5. The normative contract is frozen at the `spec-i5-07` snapshot; implementation and status metadata do not change it.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md), and the normative [behavior/oracle matrix](oracle-matrix.md).
