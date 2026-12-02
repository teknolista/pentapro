# PRODUCTION — I4 operation and safety

## Runtime

- Offline, local, deterministic CLI behavior.
- No telemetry, no model calls, no network required for supported commands.
- Any mutating migration operation (if in scope) must be explicit, scoped to selected root, and have preflight/rollback or refusal behavior documented.

## Safety

- Reject unsupported/ambiguous root/config/store states with explicit diagnostics.
- Do not overwrite user files silently.
- Preserve path/symlink containment rules already established; document any intentional compatibility boundary.

## Observability

- Human-readable stderr/stdout per command contract; JSON mode where defined.
- Exit codes stable and tested.
- Evidence artifacts (fixtures, differential outputs) stored in change/test paths, not in temp-only locations for accepted claims.
