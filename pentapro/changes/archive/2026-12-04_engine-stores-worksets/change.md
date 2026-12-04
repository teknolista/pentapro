# Change: engine-stores-worksets

- Status: **Archived; developer accepted the reviewed I4 result on 2026-12-04 and authorized consolidation, archive, commit and normal push.** Independent spec/verification/review gates passed (`spec-i4-04`, `verify-i4-02` pass with gaps, `review-i4-02` pass with non-blocking findings).
- Increment: I4 (sequential after I3; I5 starts only after I4 closure).
- Baseline: accepted I3 [openspec-validation](../2026-12-02_openspec-validation/change.md); Engine roadmap [engine-roadmap.md](../../../process/engine-roadmap.md); pinned OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`.
- Authority: developer requested sequential Engine completion (I4→I9) and authorized opening this change on 2026-12-02. The YAML dependency (`saphyr`) and safety/fixture/deferral decisions were approved on 2026-12-04. Developer explicitly accepted the result and authorized consolidation/archive/commit/normal push on 2026-12-04; no merge, deployment or release authority inferred.
- Outcome: implemented the I4 OpenSpec parity increment for stores/worksets, root selection, environment/config paths and preserved legacy layout (ENG-010), with deterministic Rust behavior and differential evidence against the pinned OpenSpec baseline.
- Scope: the noninteractive compatibility surface specified in [product.md](product.md) and [oracle-matrix.md](oracle-matrix.md): global path/config reads; root precedence and `--store`/`--store-path`; `store setup/register/unregister/remove/list/doctor`; `workset create/list/remove`; legacy `project.md`/registry-`repos` preservation; binding to I2/I3 list/show/validate.
- Explicit deferrals: TTY prompts, `workset open`, `context`/root `doctor`/references, `config` writes, `init`/`update` migrations, completions/version/install/update, bulk validation, archive/apply (I5 or later; see [oracle-matrix.md](oracle-matrix.md#9-intentional-divergences-and-deferred-surfaces)).
- Non-goals: full OpenSpec parity outside I4; 1.0/distribution claims; network, telemetry, model calls, background services.
- Next: I5 as a new change after this closure; do not reopen I4.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md), and the normative [behavior/oracle matrix](oracle-matrix.md).
