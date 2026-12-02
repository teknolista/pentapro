# PRODUCT — I4 stores/worksets/root/env/migration

## Intent

Deliver the I4 OpenSpec compatibility increment: deterministic handling of stores/worksets and environment/root/migration behavior (ENG-010), aligned with the pinned OpenSpec 2.2.0 baseline where in scope.

## Target capabilities (to be finalized in spec review)

- Root selection and precedence behavior compatible with the pinned upstream contract for supported forms.
- Config/data path handling, including XDG fallback semantics, within the supported Linux/declared scope.
- Store/workset/marker behavior and preserved legacy layout where applicable.
- Migration commands/flows covered by the increment, with explicit non-destructive behavior.
- Stable machine-readable and human-readable diagnostics for supported/unsupported cases.

## Constraints

- No LLM/network/subprocess in runtime validation/execution paths except where an explicit, reviewed contract says otherwise (default: none).
- Preserve native `pentapro` behavior and existing I1–I3 compat behavior.
- Unsupported/ambiguous cases fail explicitly; no silent fallback that claims parity.
- Every externally observable behavior included in scope must have fixture/differential evidence or be explicitly marked out of scope.

## Open questions (resolve before implementation)

- Exact OpenSpec command/option subset for I4 vs deferred to I5+.
- Precise config precedence matrix and which env/XDG cases are supported in Linux-first scope.
- Migration semantics that are read-only/diagnostic vs mutating; any mutating command requires explicit safety contract.
- Compatibility facade surface (`pentapro compat openspec ...`) for this increment.
