# Specification review `frf-spec-01`

- Invocation: `frf-spec-01`; run: `factory-readiness-followup`.
- Reviewed contract snapshot: HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`; six files at `change.md e2bf845a…`, `process.md d4b31d99…`, `production.md 8668198a…`, `product.md 89796f5c…`, `project.md 0b9b588e…`, `proof.md 0e4698b2…`.
- Verdict: **NOT READY as saved** (`frf-spec-01`). No project files were edited by the role.

## Blocking findings

1. **B-01 — Invalid baseline full SHA.** `change.md` cited `132b5eded7f8d5e10a3d9e2ad2a67f61f8dfbe43`; the actual commit is `132b5ed81956686a6745d1c89caf1bdb02e21375`.
2. **B-02 — Write scope omitted required owners.** Missing `docs/script-inventory-manifest.json`, `scripts/tests/test_release_distribution.py`, `docs/reviews.md`, `AGENTS.md`, `pentapro/changes/archive/README.md`, `test/factory_primitives.rs` (and subsequent accepted-consolidation owners).
3. **B-03 — Verify/CI parity criterion imprecise.** The contract said "matches validate.yml except clean-checkout" without defining excluded setup/receipt steps, unittest `-v`, or whitespace base-diff normalization.
4. **B-04 — Dependent implementation began before spec verdict.** Tracked files changed while review ran; contract still said Draft/no implementation.

## Non-blocking findings

- N-01 root-help wording contradicted "help remains unchanged"; define family set and clarify only additions.
- N-02 Antigravity proof must use a temporary fixture (ignored `.agents/agents` absent in clean checkout), state `subagent` rendering, and note diagnose shares parser.
- N-03 define `--record` write failure preservation and temp cleanup.
- N-04 proof needs exact runnable commands/assertions (lessons filtered post-LL-030; delivery receipt needs base/head).
- N-05 current baseline version owners (`operations.md`, `architecture.md`) need sync/dating; clarify whether Setup PentaPRO eval label requires version bump.
- N-06 dispositions must be self-contained in archived record and not depend on external attachment path; include deferred items.
- N-07 production tense and exact `Copyleft` defect; capture honest baseline verify timing.

## Disposition

Corrections applied in the six contract files; `frf-spec-02` delta review requested on the corrected contract. See `review-response-dispositions.md` and archived `proof.md` for executed evidence.
