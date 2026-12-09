# S4 delta/archive edge parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S4** (delta/archive edge semantics).
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f…`, `bin/openspec.js` `ca136f0e…`, `2.2.0`.
- Method: paired fixtures per case; stdout/stderr/exit and the whole `openspec/` tree compared; only the `--no-validate` timestamp was normalized.

## Cases

| Case | Result |
| --- | --- |
| Archive destination collision (dated dir pre-created) | PASS — refused before the spec plan, change untouched |
| Duplicate ADDED requirement | PASS — abort, no writes, exact “already exists” diagnostic |
| REMOVED target missing | PASS — warning, zero totals, “Specs already in sync; no files changed.”, change archived |
| Retire last requirement without flag | PASS — validation block, retire guidance, abort |
| Retire with `retire_capabilities: true` | PASS — spec file and empty capability directory removed, totals/hint exact |
| `--no-validate --skip-specs` | PASS — validation-skip warning, timestamp, affected path, no spec edit |
| RENAMED with a prose reference to the old name | PASS — heading changes; prose reference unchanged (as observed) |
| ADDED new capability / MODIFIED existing (regression) | PASS |
| Archive journal/crash/recover tests after the Option-based staged/deletion journal change | PASS |

## Behaviour captured

- Collision message: `Archive '<YYYY-MM-DD-name>' already exists.`
- ADDED duplicate: `<spec> ADDED failed for header "### Requirement: <name>" - already exists`.
- REMOVED missing is a non-blocking warning; no file is rewritten when nothing changed.
- Retiring the last requirement is refused unless the change's `.openspec.yaml` sets `retire_capabilities: true`; then the spec and empty capability directory are deleted with a git-restore hint.
- `--no-validate` suppresses proposal warnings and prints the skip warning/timestamp/affected path; the timestamp is the only normalized value.
- RENAMED only rewrites the requirement heading; cross-references in prose are not updated (matching the oracle).

## Limits

- Empty existing main specs with non-retire MODIFIED deltas, capability path nesting and the oracle's full staging/concurrency edge cases were not exhaustively exercised.
- Journal deletion recovery is covered by the existing crash tests using the updated Option-based after-state; no multi-file power-loss atomicity is claimed.
