# S5 `schema fork|init` parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S5**, units `schema fork`, `schema init`.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`.
- Method: paired pristine projects; stdout/stderr/exit compared with root and schema asset paths normalized; created schema trees compared byte-for-byte.

## Cases (12/12 PASS)

| Case | Result |
| --- | --- |
| `schema fork spec-driven` (default `-custom` destination) | PASS |
| duplicate fork without `--force` | PASS |
| `--force` fork | PASS |
| named fork `mine --json` | PASS |
| `schema init custom --description …` (human) | PASS |
| init with all artifacts `--json` | PASS |
| duplicate init without `--force` | PASS |
| `--force` init | PASS |
| subset `--artifacts proposal,tasks --json` | PASS |
| unknown artifact and invalid name errors | PASS |
| `--default` (project `config.yaml` schema update) | PASS |
| resulting `openspec/schemas/**` trees (schema.yaml + templates) | byte-identical |

Captured behaviour:

- Fork copies the resolved schema (package/project) to `openspec/schemas/<name>`, rewrites `name:` to the destination and re-emits inline `requires` lists; progress/check lines go to stderr and are suppressed in `--json`.
- Init writes a project-local schema with the default artifact graph/dependencies, `templates/proposal.md`, `templates/specs/spec.md`, `templates/design.md`, `templates/tasks.md`, and `apply` when tasks are selected.
- `--artifacts` subsets recompute dependencies; `--default` rewrites the project config `schema:` line.
- JSON shapes: fork `{forked,source,sourcePath,sourceLocation,destination,destinationPath}`; init `{created,path,schema,artifacts,setAsDefault}`.

Repository test: `schema_fork_and_init_write_project_local_copies`.

Limits: only non-interactive flows were exercised; concurrent destination swaps and the oracle's full staging/config-preparation edge cases are not reproduced. The Engine stages into a temporary directory and refuses existing destinations without `--force`.
