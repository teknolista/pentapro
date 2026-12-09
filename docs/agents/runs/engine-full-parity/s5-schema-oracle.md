# S5 schemas/templates parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S5**, units `schemas`, `schema which`, `schema validate`, `templates`.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`.
- Built-in `spec-driven` assets (`schema.yaml` + four templates) were copied from the pinned oracle into `src/compat/schema/assets/spec-driven/`.

## Cases (12/12 PASS, one normalized field)

| Case | Result |
| --- | --- |
| `schemas` / `schemas --json` | PASS |
| `schema which spec-driven` / `--json` | PASS (path normalized) |
| `schema which --all` / `--all --json` | PASS |
| `schema which` without a name | PASS (experimental note + error) |
| `schema validate spec-driven` / `--json` | PASS |
| `schema validate nope` | PASS |
| `templates` / `templates --json` | PASS (path normalized) |

Captured behaviour:

- `schemas` lists project schemas then package schemas with description and artifact order; JSON `{name,description,artifacts,source}`.
- `schema which` prints `Schema/Source/Path`; JSON adds `shadows` (empty for package; package entry when a project schema shadows it).
- `schema validate` checks the schema structure and template presence; JSON `{name,path,valid,issues}`.
- `templates` prints the schema/source and artifact template paths; JSON is an ordered artifact map.
- Every `schema` subcommand prints `Note: Schema commands are experimental and may change.` on stderr.

## Normalization and limits

- The **schema asset path** is the only normalized value: the oracle reports its installation path (`/tmp/opencode/openspec-oracle/schemas/...`), the Engine reports its repository asset path (`src/compat/schema/assets/...`). Name, source, description, artifacts, validity and template mapping are identical. This environment-specific path difference is recorded for G-PARITY review rather than claimed as byte equality.
- Project-local schemas and the global user schema directory were implemented through the existing resolver but not exercised against the oracle in this increment.
- `schema fork`, `schema init` and `instructions` remain in S5.
