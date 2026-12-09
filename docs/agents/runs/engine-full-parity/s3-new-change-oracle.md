# S3 `new change` parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S3** (delta/lifecycle), first unit `new change`.
- Engine binary: `target/debug/pentapro` (rebuilt during this step).
- Oracle: `/tmp/opencode/openspec-oracle`, commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`, clean tree.
- Fixtures: two pristine copies of an `openspec init --tools none` project, one per binary.

## Compared byte-for-byte

| Case | Result |
| --- | --- |
| `new change add-feature` (human; progress on stderr, result on stdout) | PASS |
| `new change json-feature --description "A feature" --goal "Ship it" --json` (paths normalized) | PASS |
| Duplicate name (human; progress then error, exit 1) | PASS |
| Invalid names: uppercase, underscore, consecutive hyphens, dot, space | PASS (exact diagnostics) |
| Missing name (`error: missing required argument 'name'`) | PASS |
| Unknown schema (`Schema 'nope' not found. Available schemas: spec-driven`) | PASS |
| Resulting tree (`.openspec.yaml`, optional `README.md`) | identical |

Captured behavior:

- Creates only `.openspec.yaml` with `schema`, `created` (UTC date) and optional `goal`; `README.md` only when a non-empty description is supplied.
- Name rules: lowercase, numbers and hyphens; specific diagnostics for uppercase, underscores, spaces, consecutive hyphens and other characters.
- Human progress goes to stderr; stdout has `Created change '<id>' at openspec/changes/<id>/`, `Schema: …`, `Next: openspec status --change <id>`.
- JSON shape: `{change:{id,path,metadataPath,schema},root:{path,source}}`; errors use `{change:null,status:[…]}`.
- Unknown schema lists available schemas (built-in `spec-driven` plus project-local names).

Repository test: `new_change_matches_the_pinned_oracle_shape` in `test/compat.rs`.

## Limits

- Project-local custom schemas were not created in the fixture; only the built-in and the unknown-schema path were exercised.
- `new change` flag rows are not yet in the parity ledger because the completion registry exposes `new` only as a command group with no flags; the ledger records `new` and the `new change` subcommand.
- Archive, delta application and recovery remain the rest of S3.
