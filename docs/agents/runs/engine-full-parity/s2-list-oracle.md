# S2 list parity — oracle evidence (2026-12-09)

- Change: `engine-full-parity`; slice **S2** (read completion), command `list`.
- Engine binary: `target/debug/pentapro` SHA-256 `193b57252083a8430bc750883210fe67042a3c832184ab549a967092a1d45337`.
- Oracle: `/tmp/opencode/openspec-oracle`, commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean tree; `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`; `dist/` tree SHA-256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`; `pnpm-lock.yaml` SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`; `node bin/openspec.js --version` → `2.2.0`; Node `v26.14.0`; pnpm `10.34.5`; `git status --porcelain` empty.
- Fixture: `openspec init --tools none`, two active changes (`add-search` complete, `update-core` in progress), one archived change, plus later `empty-change`, `no-proposal`, `.hidden` and a skipped symlinked change directory. A separate empty project covered the no-changes messages.

## Method

Both binaries ran in the same fixture with an isolated `HOME`; stdout, stderr and exit status were compared byte-for-byte. No normalization was applied: JSON timestamps matched exactly (the oracle uses the newest top-level file mtime rounded up to the millisecond), and human relative times matched at execution time.

## Result

| Case | Result |
| --- | --- |
| `list`, `--json`, `--changes`, `--archived`, `--all`, `--sort name`, `--all --sort name` (human + JSON) | 12/12 byte-identical |
| `list --specs`, `--specs --json` (accepted I2 surface preserved) | 2/2 byte-identical |
| `list --archived --all` (both flags mean all) | 1/1 byte-identical |
| `list --specs --archived` error message, exit 1, ANSI stderr | 1/1 byte-identical |
| Empty project: `list`, `--all`, `--archived` (human + JSON) | 6/6 byte-identical |
| Partial project (only active or only archived) with `--all` | byte-identical |

**22/22 direct oracle comparisons pass**, zero failures.

Repository tests added in `test/compat.rs` (`list_changes_match_the_pinned_oracle_shape`, `list_reports_empty_groups_like_the_oracle`) lock the shape, archived flag, sort order, empty messages and the `--specs --archived` refusal without depending on wall-clock formatting.

## Behaviour captured

- Default is active changes; `--specs` lists specs; `--changes` is explicit but does not override `--specs`.
- `--archived` lists only archived changes; `--all` merges them, and when both flags are present the result is `--all`.
- Human output groups active and archived sections, omits empty sections, and prints `No active changes found.` / `No archived changes found.` / `No changes found.`
- JSON uses one `changes` array: active-only or archived-only for the single modes; a single globally sorted array for `--all` (archived items carry `archived: true`, active `false`).
- Sort is `recent` (newest top-level file mtime, name tie-break) by default; unknown values fall back to `recent`; `name` is ascending.
- Status is `complete`, `in-progress` or `no-tasks`; task counts come from `tasks.md` checkbox lines.
- Symlinked change directories are skipped; dot directories are listed; directories without `proposal.md` are listed.

## Limits

- `--store`/`--store-path` root selection is inherited from the accepted I4 resolution and covered by existing store tests; a store-specific `list` differential was not rerun here.
- Legacy `change list`/`spec list` aliases (names-only and array JSON shapes) are not yet implemented; they remain in the S2/S3 gap.
- The saved comparison was against this fixture and the pinned oracle only; it is not a universal parity proof.

## Show, validate and legacy aliases (same day, continued)

The same oracle/fixture method covered the rest of the S2 read surface that is integrated without changing accepted spec-path behavior:

| Area | Cases compared byte-for-byte |
| --- | --- |
| `show` change | human, `--json`, `--type change`, ADDED/MODIFIED/REMOVED/RENAMED deltas, `--diff` |
| `validate` change | valid, no-delta ERROR, MODIFIED-missing-target INFO, human/JSON |
| `validate` aggregates | `--all`, `--changes`, `--specs`, `--archived` (task completeness), human/JSON |
| `validate` reports | `--report findings` human/JSON, `--strict`, `--concurrency`, `--no-interactive` |
| Legacy aliases | `change list|show|validate`, `spec list|show|validate`, human/JSON and deprecation warnings |

**41/41 direct comparisons pass** for the delivered paths (durations normalized only in JSON). Accepted I2/I3 spec-path behavior remains on the original implementation; the new change/aggregate path dispatches only for changes and bulk scopes.

Known S2 gaps still open:

- Spec JSON projections (`--requirements`, `--no-scenarios`, `-r`) are only implemented on the new path; the accepted spec path keeps its original behavior, so these flags are not yet parity-complete.
- Unambiguous `show`/`validate` of a spec without `--type` keeps the accepted error instead of the oracle auto-detection.
- Unknown-item suggestions use the full candidate list rather than the oracle's fuzzy ranking.
- Bulk human stderr issue ordering can vary in the oracle because it validates concurrently; JSON is sorted and matches.

## S2 residuals closed (continued)

- **Spec JSON projections** now match the oracle: `--requirements` and `--no-scenarios` empty scenarios, `-r/--requirement N` selects 1-based and errors `Requirement N not found` (including non-numeric values), while `--deltas-only`, `--requirements-only` and `--diff` emit the exact "not applicable to spec" warnings and leave the raw output unchanged.
- **Unambiguous auto-detection**: `show alpha` and `validate alpha` resolve a spec without `--type`; ambiguous item names keep the change/spec error (human text and JSON `ambiguous_item`), and sets without an explicit type still fail with the accepted syntax error.
- **Nearest-name suggestions** are now a port of the pinned `utils/match.ts`: Levenshtein distance, stable sort, top five, candidates ordered changes then specs. Human and JSON (`code: unknown_item`) outputs match the oracle.
- The pre-I9 test that required `--type spec` for single-item validation was updated because I9-R9 explicitly removes that restriction; the new expectation asserts the successful auto-detected validation.
