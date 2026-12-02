# I3 discovery, permission and syntax oracle observations

## Scope and reproduction

On Linux x86_64, effective UID 1000, ran 27 actual OpenSpec 2.2.0 invocations at pinned checkout SHA `f1cd852f4edce22b8df9548a4df889172ca8ff25` with Node 26.10.0. The self-contained synthetic setup and exact commands are in a temporary synthetic probe; output is [captured results](oracle-discovery-results.json). Script arguments `--upstream`, `--node`, `--output` allow reuse after installing/building the pinned checkout separately. It checks Git HEAD but does not authenticate source cleanliness or build provenance; final tests must retain the stronger I2 oracle checks. `NO_COLOR=1`, closed stdin, telemetry/update controls, separate synthetic fixture and HOME/XDG per invocation, no intended network; command executed in restricted environment.

Each JSON case includes args, fixture description/actual alpha spec content, stdout, stderr, exit, effective UID and before/after file/link snapshots. Temporary project/HOME/fixture absolute paths alone were normalized. No persistent fixture or HOME changes were observed; unreadable subtrees are not exhaustively snapshot-readable and `os.walk` can skip EACCES, so no claim excludes transient effects, contents of unreadable directories, or outside writes. Node 24, other OSes, comprehensive permissions, races, and full OpenSpec parity are not established. Outputs include real nondeterministic `durationMs`; comparison should verify nonnegative numeric and normalize it only after type/range checking.

## Source and observed discovery priority

`src/commands/validate.ts:241–245` uses `Promise.all([this.listChangeIds(root), getSpecIds(root.path)])` before `validateByType`, even if `--type spec` was explicitly supplied. `listChangeIds` delegates to `src/commands/workflow/shared.ts:155–171` `getAvailableChanges`: `readdir(...withFileTypes)` catches **only ENOENT**, not EACCES or ENOTDIR; it filters immediate directory entries but does not parse each change's `.openspec.yaml`. `getSpecIds` in `src/utils/item-discovery.ts:29–32` delegates to `src/utils/spec-discovery.ts`: ENOENT is empty, other traversal errors propagate, file symlinks checked for containment, dangling ENOENT skipped, directory symlinks skipped.

These calls use `Promise.all` concurrently: they are started before spec validation, but when **both** discovery branches fail, which rejection becomes the top-level error can depend on observed completion order. Do not specify an unconditional change-before-spec ordering without a fixture proving it. Compare each single failure separately; both-fail requires separate observed/declared nondeterminism policy.

| Fixture (synthetic `alpha` valid) | JSON command exit / stdout status | Human stderr / exit | Evidence |
|---|---|---|---|
| Missing `openspec/changes` | 0, valid item | stdout `Specification 'alpha' is valid\n`, exit 0 | `changes_missing-json`, `changes_missing-human` |
| `changes` regular file | 1, `status[0]` severity error, code `validate_error`, message `ENOTDIR: not a directory, scandir '<PROJECT>/openspec/changes'` | `✖ Error: ENOTDIR: not a directory, scandir '<PROJECT>/openspec/changes'\n`, exit 1 | `changes_file-*` |
| `changes` mode 000, UID 1000, actual readdir EACCES verified | 1, `validate_error`, `EACCES: permission denied, scandir '<PROJECT>/openspec/changes'` | `✖ Error: EACCES: permission denied, scandir '<PROJECT>/openspec/changes'\n`, exit 1 | `changes_mode000-*` |
| `changes` dangling directory symlink | 0, valid item | stdout success, exit 0 | `changes_dangling-*` |
| `changes` symlink to an accessible external empty directory | 0, valid item | stdout success, exit 0 | `changes_dir_symlink-*` |
| `changes/bad/.openspec.yaml` contains malformed YAML | 0, valid item | stdout success, exit 0 | `invalid_change_metadata-*` |
| unrelated `specs/beta/spec.md` symlink to external file | 1, `validate_error`, message `Path is outside the allowed directory: <PROJECT>/openspec/specs/beta/spec.md` | `✖ Error: Path is outside the allowed directory: <PROJECT>/openspec/specs/beta/spec.md\n`, exit 1 | `unrelated_spec_symlink-*` |
| unrelated `specs/beta/spec.md` dangling symlink | 0, valid item | stdout success, exit 0 | `unrelated_dangling-*` |

All error cases above returned **command-level** JSON `{ "status": [{ "severity": "error", "code": "validate_error", "message": ... }] }`, empty stderr; not an `items` report for `alpha`. Human form has empty stdout. This is the actual reference, not a claim that the I3 Engine must reproduce cases rejected by inherited I2 preflight. If preflight sees `changes` non-directory, symlink or marker metadata EACCES and intentionally rejects early, it should produce its explicitly documented unsupported-root exit 2 instead. Mark that output as divergence from the upstream cases above; don't assert both incompatible outcomes for the same fixture.

I2's spec-discovery and root checks cannot replace the validation-specific concurrent change discovery without equivalent tests. Separate `changes/` from change metadata: a malformed per-change metadata file is irrelevant to getting immediate IDs in this path; a malformed *project config* is independently rejected earlier by `readConfigParseError`.

## Flag and selection observations

Cases `flags-order-a/b/c`: `--json`, `--strict`, `--type spec`, and ID appeared in three positions; all produced valid reports, exit 0. `flags-repeat` repeated `--json` and succeeded. `flags-duplicate-type` supplied `--type change --type spec` and succeeded; last Commander value wins in this fixture. `flags-uppercase-type` (`--type SPEC`) succeeded because `normalizeType` lowercases it. `flags-bad-type` used `--type frog`; upstream normalized it to undefined and found the existing unique `alpha` via auto-detection, so this valid fixture **succeeded**, contrary to a blanket 'unknown type always errors' assumption. An earlier absent-alpha probe yielded `unknown_item`, because detection found no match. These observations do not expand the planned I3 interface: PRODUCT permits explicit typed `spec` and may reject uppercase/duplicates/auto-type deliberately; define exact adapter grammar and ensure unsupported forms fail before project access. An ambiguous ID matching both spec and change is a separate fixture, not tested here.

Upstream `flags-unsupported-flag`: exit 1, empty stdout, stderr `error: unknown option '--banana'\n`. `flags-missing-type`: exit 1, stderr `error: option '--type <type>' argument missing\n`. `flags-no-id` with `--json`: exit 1, empty stdout and human `Nothing to validate...` hint on stderr. `flags-bad-report`: upstream JSON status `invalid_validation_report_request`, exit 1, before ordinary validation. Current I3 planned adapter rejects unsupported command/flags/missing operands with exit 2 and stderr, and must document this as an incremental divergence, not call it upstream parity.

## Root/config evidence from prior direct probes

The prior `/tmp/i3-gap-results.json` cases `none-list-json` and `bare-root-json` establish upstream typed `validate` with no qualifying project uses `{path:'<PROJECT>',source:'implicit'}` and returns an item-level ENOENT report, not list's no-root status. `malformed-json` and `malformed-yml-json` demonstrate project YAML parse errors `unparseable_config` before discovery. I3's inherited nonexact/config.yml refusal is intentionally more conservative. The composed capability-directory/final-file-link fixture `/tmp/i3-symlink-results.json` demonstrates upstream `show` rejects while upstream typed `validate` follows and can report valid; I3's adopted explicit stricter refusal must be tested as divergence.

## Corrections before review

1. In PRODUCT/PROOF make change/spec discovery failure handling precise for *admissible* roots and explicit I2-preflight refusal precedence for unsupported `changes` entries. Cases `changes_missing`, `invalid_change_metadata`, `unrelated_spec_symlink` and `unrelated_dangling` should be executable differential controls; mode000/file/symlink are especially useful divergence controls if blocked earlier.
2. Explicitly specify exact allowed option positions, repeat/uppercase handling and exit2 adapter refusals. Preserve upstream examples above as observations, not promise to accept all flags. Assert preflight/unsupported flags produce no writes and no status pretending successful validation.
3. Source rules remain normative and acceptance fixture coverage must include exact command-level vs item-level errors, both output modes, warning order, strict mode, UTF-16 boundaries, parser/code-fence cases and changed-tree snapshots. Keep untested unusual OS and simultaneous errors Pending; 27 examples and source inspection are not complete parity.
