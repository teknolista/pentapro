# S5 `status` parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S5**, unit `status`.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`, Node `v26.14.0`.
- Method: same fixture for both binaries; stdout, stderr and exit status compared byte-for-byte (no normalization).

## Cases (9/9 PASS)

| Case | Result |
| --- | --- |
| `status --change add-search` (human) | PASS |
| `status --change add-search --json` | PASS |
| `status --change empty-change --json` (ready/blocked + missingDeps) | PASS |
| `status --change bad-delta --json` | PASS |
| `status --change no-proposal --json` | PASS |
| `status --all` (human blocks separated by blank line) | PASS |
| `status --all --json` (per-change objects without `root`, top-level `root`) | PASS |
| `status --change nope` (available changes list) | PASS |
| `status` without `--change`/`--all` | PASS |
| `status --change add-search --schema spec-driven --json` | PASS |

Captured behaviour:

- Loading progress goes to stderr only in human mode.
- JSON includes `planningHome`, `artifactPaths` as an ordered object, `artifactPaths[id].existingOutputPaths`, `isPlanningComplete`, `isComplete`, `applyRequires`, `nextSteps`, `actionContext`, per-artifact `status`/`requires`/`missingDeps` and `root`.
- Statuses are `done`, `ready`, `blocked`, `skipped`; blocked artifacts list only the unmet dependencies.
- Human output prints one block per change with `[x]`, `[ ]`, `[-] (blocked by: …)` and the exact `Next:` command.

Repository test: `status_reports_artifacts_like_the_pinned_oracle`.

Limits: only the built-in `spec-driven` schema and its project override path were exercised; custom project schemas and `skipped` artifacts are not covered yet. `instructions`, `templates`, `schemas`, `schema which|validate|fork|init` remain in S5.
