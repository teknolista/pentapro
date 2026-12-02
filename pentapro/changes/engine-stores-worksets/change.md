# Change: engine-stores-worksets

- Status: Specification in preparation. No spec review, implementation, acceptance, consolidation, archive or publication has been performed.
- Increment: I4 (sequential after I3; I5 starts only after I4 closure).
- Baseline: accepted I3 [openspec-validation](../archive/2026-12-02_openspec-validation/change.md); Engine roadmap [engine-roadmap.md](../../process/engine-roadmap.md).
- Authority: developer requested sequential Engine completion (I4→I9) and authorized opening this change on 2026-12-02. Spec review and implementation remain separate steps in the recorded flow.
- Outcome target: implement the I4 OpenSpec parity increment for stores/worksets and environment/root/migration behavior, as defined by ENG-010 in the I1 roadmap, with deterministic Rust behavior and differential evidence against the pinned OpenSpec baseline.
- Scope: recover and implement the selected ENG-010 surface (stores/worksets, filesystem/git workspace markers, config precedence, root selection, XDG fallback, migration commands, preserved legacy layout) through a reviewed contract. Exact command/option/output matrix is finalized in PRODUCT/PROOF before dependent implementation.
- Non-goals: full OpenSpec parity outside I4; interactive/PTY/completions/integrations (I5); factory task DAG/state/events/receipts (I6+); 1.0 parity/distribution claims.
- Consumers/data: interactive humans, shell automation and agents using existing OpenSpec projects. Preserve user files, existing native PentaPRO behavior, and unrelated repo work.
- Next: complete 5-pillar contract, run spec review (`factory_spec`), resolve findings, then implement in Rust with RED/GREEN and differential evidence.

## Five dimensions

[PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md), [PROOF](proof.md), [PROCESS](process.md).
