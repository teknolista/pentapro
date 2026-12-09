# S6 `context`/`doctor` parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S6**.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`.
- Method: same fixture for both binaries; stdout/stderr/exit compared; workspace file bytes compared.

## Cases

| Case | Result |
| --- | --- |
| `context` / `context --json` | PASS |
| `doctor` / `doctor --json` | PASS |
| `context --code-workspace` first write (stdout, stderr `Wrote …`, file body) | PASS |
| existing workspace without `--force` (stderr refusal/fix, exit 1) | PASS |
| `--force` overwrite | PASS |

Captured behaviour:

- Human context names the root and prints the OpenSpec root plus “No references declared…”.
- JSON context: `{root:{path,source,role:"openspec_root"},members:[],status:[]}`.
- Human doctor: `Root` health and `References (none declared)`.
- JSON doctor: `{root:{path,source,healthy,status},store:null,references:[],status:[]}`.
- Workspace file is pretty JSON `{folders:[{name,path}]}`; `Wrote` and overwrite errors go to stderr.

## Safety divergence and limits

- **Outside-root `--code-workspace`:** the oracle accepts an absolute path outside the root; I9-R22 deliberately refuses it (`--code-workspace must be inside the OpenSpec root`) before writing. This is the documented safety divergence, covered by the integration test; no outside file is created.
- Store/reference-driven contexts and unhealthy doctor states were not exercised in this increment; the default repo-local shape is exact.
