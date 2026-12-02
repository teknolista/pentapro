# Verification receipt · verify-i3-08

- Invocation: `verify-i3-08` (task `verify-i3-01`, attempt 8, role `factory_verifier`)
- Run: `engine-openspec-validate`, record `docs/agents/runs/engine-openspec-validate/run.json`, record version 19, state `VERIFY`
- Input snapshot: `423a9e41efe46d0abdbe4c930cc49fe0d551ccf9dead98f7d43ff026262fa6d8`
- HEAD: `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e` (branch `main`, uncommitted working tree)
- Host: Linux `black` 6.8.0-151-generic x86_64, uid 1000 (nonroot)
- Author: `opencode/deepseek-v4.1-flash-free` (agent `factory_verifier`, host `opencode`). The packet named no model or effort; provider-side model identity, reasoning effort and token usage were not independently observed.
- Prior dispatch note: the previous final-round dispatch failed on the host free-usage limit before any role work and left no receipt; this receipt is the first independent result for this snapshot.
- Verdict: **PASS** for the candidate checks in scope. No candidate mismatch or failure was found. Two deliberately mutated negative controls failed exactly as intended and are reported separately.

## Identity and artifacts

| Artifact | Identity |
|---|---|
| Engine binary | `/tmp/opencode/verify-i3-08-target/debug/pentapro`, SHA-256 `7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995` |
| Engine build | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-08-target cargo build --locked --offline`, exit 0, 33.00s, fresh target |
| Engine binary equality | Byte-identical to the `verify-i3-06`/`verify-i3-07` binary hashes (`7c562304…e995`), consistent with `src/` being unchanged since `df3980e7`; the `423a9e41` delta is fixtures/tests/docs only |
| Oracle CLI | `/tmp/opencode/openspec-oracle/bin/openspec.js`, SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6` |
| Oracle commit / status | `f1cd852f4edce22b8df9548a4df889172ca8ff25`; `git status --porcelain=v1 --untracked-files=all` returned 0 lines |
| Oracle dist tree | SHA-256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d` |
| Oracle lockfile | SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28` |
| Node 26 | `/home/dever/.nvm/versions/node/v26.10.0/bin/node`, `v26.10.0`, SHA-256 `ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da` |
| Node 24 | `/home/dever/.nvm/versions/node/v24.22.3/bin/node`, `v24.22.3`, SHA-256 `a7ec1b37e6ff9d187e4198c5b6df9a4eb1c74dd31804fb3bac55cc4ceca1ac01` |
| Toolchain | `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` |

The harness itself prints that these hashes bind tested bytes but do not authenticate oracle build provenance. The Engine hash binds the binary built from the current working tree in this invocation; it is not a source-provenance proof. The oracle preflight re-checked the pinned SHA, clean tracked/untracked tree, `dist/cli/index.js` and Node version.

## Commands and results

All commands from `/home/dever/workspace/teknolista/pentapro` unless noted.

| Check | Command | Result |
|---|---|---|
| Snapshot | `python3 skills/software-factory/scripts/run_state.py --run-id engine-openspec-validate snapshot` | `423a9e41…fa6d8` at `3ab2841c…`, matching the supplied input |
| Build | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-08-target cargo build --locked --offline` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Clippy | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-08-target cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0, no warnings |
| Tests | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-08-target cargo test --locked --offline` | exit 0: 7 unit + 12 CLI + 17 compatibility = **36 passed**, 0 failed |
| Focused permission test | `cargo test --locked --offline --test compat permission_matrix_selected_read_error_and_preflight_refusal -- --exact` | exit 0, 1 passed |
| Differential Node 26 | `python3 test/differential.py /tmp/opencode/verify-i3-08-target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js /home/dever/.nvm/versions/node/v26.10.0/bin/node` | exit 0; **58 `PASS`** records; log `/tmp/opencode/verify-i3-08-diff26.log` |
| Differential Node 24 | same with `.../v24.22.3/bin/node` | exit 0; **58 `PASS`** records; log `/tmp/opencode/verify-i3-08-diff24.log` |
| Collection | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | exit 0: **415** Markdown files, 1513 local links/anchors, 26 version checks, **0 issues** |
| Eval cases | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | exit 0: **20** evaluation cases validated |
| Plugin metadata | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | exit 0: PentaPRO plugin metadata checked |
| Whitespace | `git diff --check` | exit 0 |
| Index | `git diff --cached --quiet` | exit 0 (index empty) |

Both differential runs produced identical 58-line `PASS` lists (`diff` of the lists: no differences). Each run printed identity lines for the oracle commit, CLI hash, dist tree hash, lockfile hash, Node path/version/hash and Engine path/hash, and the harness's non-authentication note.

## Counts and reproduced behavior

Per Node version, the differential exercised:

- **180** I3 corpus comparisons: 45 cases × {human, JSON} × {normal, strict}, comparing exact normalized stdout/stderr bytes (including JSON key order, indentation and trailing LF) plus parsed issue arrays and exit status.
- **12** targeted I3 comparisons: 3 implicit-root/lexical-name, 2 composed external-directory/final-file symlink, 2 unrelated external discovered link, 2 EISDIR selected `spec.md`, 3 invalid-UTF-8/option-order cases.
- **4** permission parity pairs: `openspec/specs/alpha/spec.md` mode `0000` and `openspec/specs/alpha` mode `0000`, each in human and JSON.
- **4** documented conservative preflight refusals: `openspec/changes`, `openspec/specs`, `openspec/config.yaml`, `openspec`, each mode `0000`.
- **6** concurrent Engine validations (determinism check).
- Plus the inherited I2 reader controls (43 comparison pairs and the intentional mixed-depth refusal) and persistent-file/link snapshot checks after every comparison.

The candidate Engine matched the pinned oracle on all of the above under both Node versions, including exact stdout/stderr channels, exit status, issue arrays/order/fields, and JSON report shape after removing only `durationMs` following type/range validation.

## Independent probes (authored for this receipt, not the provided harness)

Probe scripts live under `/tmp/opencode`; none touches repository source.

### BOM boundary (`## Requirements`)

`/tmp/opencode/verify-i3-08-bom-probe.py`: eight fixtures in isolated equivalent project/HOME roots, compared Engine versus oracle in human and JSON modes: **16 comparisons, 0 mismatches**. Observed Engine results (oracle identical):

| Fixture | Exit | Issues |
|---|---|---|
| BOM + `## Requirements` first line, non-keyword body | 1 | `ERROR file` line 2 + `WARNING requirements[0]` |
| BOM + `## Requirements` first line, no body | 1 | `ERROR file` line 2 + `ERROR requirements[0]` |
| No-BOM control, same non-keyword body | 0 | `WARNING requirements[0]` only |
| Two leading BOMs + `## Requirements` first line | 1 | `ERROR file` “Spec must have a Requirements section…” (only one BOM stripped) |
| BOM + ordinary title, normal sections | 0 | `[]` |
| Two BOMs + ordinary title, normal sections | 0 | `[]` |
| BOM in the middle before `## Requirements` | 1 | `ERROR file` missing Requirements (middle BOM not stripped) |
| BOM + CRLF `## Requirements` first line | 1 | `ERROR file` line 2 + `WARNING requirements[0]` |

This directly exercises the corrected single-leading-BOM recovery in `src/validation_core.rs:62-63` while confirming `src/validation_schema.rs` structural normalization remains BOM-free (matching `spec-structure.ts`), and that the parser (`src/spec_parser.rs:143`) and block scan each strip exactly one leading BOM (matching `markdown-parser.ts` and `requirement-blocks.ts`). The no-BOM control emitting only the body issue is the direct evidence that the BOM strip is what recovers the body finding.

### Corpus and 450-entry matrix relationship

`/tmp/opencode/verify-i3-08-corpus-probe.py`:

- Structural check: 45 corpus cases; 450 matrix entries; 450 unique IDs; every entry ID is `<case-id>--<transform>` in corpus order; every `input` equals the corresponding transform of the corpus `fixture_utf8` (JavaScript first-occurrence `String.replace` semantics for `meta`, `double_req`, `add_fence`, `sep`; replace-all for the others); each `--unmodified` entry equals its corpus fixture and its corpus default issue array; default and strict corpus issues are identical for all 45 cases. **PASS**.
- Oracle re-derivation: imported the pinned `dist/core/validation/validator.js` and recomputed `validateSpecContent('alpha', input)` for all 45 corpus fixtures (default and strict) and all 450 matrix inputs. **540/540 issue arrays matched the stored expectations; 0 mismatches.**

### Regenerated fixture results (45 cases / 90 observations)

- `pentapro/changes/openspec-validation/validator-fixtures-results.json`: **45 cases**, **90 observations** (`sum(len(c["observations"])) == 90`), case IDs identical to the corpus in order, and the file is byte-identical to `test/fixtures/i3-validator-fixtures.json` (both SHA-256 `065c4910b32fd1195c59296dd71880534ee405870b98182a3fd28f0b829c738b`).
- Re-ran `validator-fixtures-probe.py --upstream /tmp/opencode/openspec-oracle --node <Node 26> --output /tmp/opencode/verify-i3-08-fixtures-regen.json`: printed `Captured 45 fixtures 90 actual calls`, exit 0, output SHA-256 `065c4910…c738b`, `cmp`-identical to both the results file and the corpus.
- Regenerated the fuzz matrix with `test/fixtures/generate-i3-fuzz.mjs` to `/tmp/opencode/verify-i3-08-fuzz-regen.json`: 450 entries, SHA-256 `7d6aa9acad21581941b404ddf459a079669e307850cb5f3f79aed7815622332f`, `cmp`-identical to `test/fixtures/i3-validator-fuzz.json`.
- **43 pre-existing cases unchanged:** the literal 43-case predecessor results file was overwritten during regeneration and is not retained anywhere I could locate, so it could not be diffed directly. Compensating evidence: (a) every one of the 45 case entries in the current results file is byte-identical to the independent `df3980e7` regeneration artifact `/tmp/opencode/review-i3-07/corpus-regen.json`; (b) the corpus file `test/fixtures/i3-validator-fixtures.json` has mtime 2026-11-29 13:24:42, i.e. unchanged since the two BOM cases were added, and its hash matches that artifact; (c) the regenerated results file equals a fresh live oracle probe byte-for-byte. The 43 non-BOM-first entries are therefore preserved; only the two `bom_first_requirements_*` cases are new relative to the 43-case capture.

### Raw JSON key order and formatting

`/tmp/opencode/verify-i3-08-rawjson-probe.py`: for valid, warning-only and invalid specs × human/JSON × normal/strict (**12 comparisons**), exact normalized bytes (only temp root and `durationMs` changed) matched the oracle. Additional assertions on the Engine JSON: trailing LF present; every indented line uses a multiple of 2 spaces; top-level key order `items, summary, version, root`; item key order `id, type, valid, issues, durationMs`; issue objects begin `level, path`. **0 failures.**

### Capability-directory EACCES

Independent probe with uid 1000 and `openspec/specs/alpha` mode `0000`: Engine and oracle both exit 1 with a status-only report (`keys == ["status"]`) carrying `severity: error`, `code: validate_error`, message `EACCES: permission denied, scandir '<ROOT>/project/openspec/specs/alpha'`, in human and JSON modes. **2/2 matched.** The Rust regression `permission_matrix_selected_read_error_and_preflight_refusal` (`test/compat.rs:264-321`) now asserts this capability-directory `validate_error`/`scandir` EACCES in addition to selected-file EACCES and the four preflight refusals; the focused run above passed, and the workflow `.github/workflows/engine.yml` runs `cargo test --locked`, so the assertion is CI-resident (hosted CI itself was not executed).

### Negative-control mutant (intentional, not a candidate failure)

- Copied the tree to `/tmp/opencode/verify-i3-08-mutant-src`, removed only the `.strip_prefix('\u{feff}').unwrap_or(input)` step from `src/validation_core.rs`, and built with `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-08-mutant-target` (mutant binary SHA-256 `ac5af6cf548c45f520261e7782df2ea78ef9a4494f26ac200514ec8bafe3fdc3`). The repository source was not modified.
- The independent BOM probe then reported **6 mismatches out of 16**, all on the BOM-first cases (`bom_first_req_with_body`, `bom_first_req_no_body`, `bom_crlf_first_req`, human and JSON), each missing the recovered `requirements[0]` finding.
- The same mutant run through `test/differential.py` failed with `AssertionError` at the first affected corpus case (`bom_first_requirements_with_body`), showing the reference `WARNING requirements[0]` absent from the mutant. This proves the harness and the independent probe detect a removed BOM strip rather than silently passing.

## Corrected items since the `df3980e7` round

| Item | Observed state |
|---|---|
| `project.md` regex provenance | `project.md:7` now states `regex` is the only added runtime crate, introduced by I3 and not a dependency of the accepted I2 reader. Verified against `git show 3ab2841…:Cargo.toml` (no `regex`) and `Cargo.lock` (0 `regex` packages) — accurate. |
| Fixture results regeneration | 45 cases / 90 observations; byte-identical to the corpus and to a fresh live probe; fuzz matrix 450 entries, byte-identical to the generator output. |
| `validator-fixture-evidence.md` | Updated to “45 synthetic UTF-8 spec fixtures … 90 actual CLI invocations” and “All 45 default/strict pairs”. Matches measured counts. |
| `HANDOFF.md` CI-permission wording | `HANDOFF.md:17` now says the Rust test covers selected-file EACCES and the four preflight refusals, while capability-directory EACCES parity is asserted only by the differential harness. Matches `test/compat.rs` and the workflow. |
| `change.md` / `process.md` next action | Both now name the final independent spec-confirmation, verification and review gates for the current snapshot before developer result acceptance. Consistent with `run.json.next_action`. |
| `test/differential.py` exact bytes | `compare_validation`/`compare_validation_with_mode` now retain and compare raw stdout after normalizing only `durationMs`; the 180-case run passes, so key order, indentation and LF parity are asserted and reproduced. |
| `test/compat.rs` capability EACCES | `permission_matrix_selected_read_error_and_preflight_refusal` asserts capability-directory `validate_error`/`scandir` EACCES plus the four preflight refusals; focused test passed. |

## Run-record state observed

- `run_state.py snapshot` independently returned `423a9e41efe46d0abdbe4c930cc49fe0d551ccf9dead98f7d43ff026262fa6d8` at `3ab2841c…`, matching the supplied input. A post-receipt recheck returned the same fingerprint (this receipt is under the helper-excluded `docs/agents/runs/` path).
- `run.json` is record version 19, state `VERIFY`; the three gates are `pending` and their `snapshot` fields already name `423a9e41…fa6d8`. Gate status, evidence binding and result recording are the orchestrator's actions; this receipt does not modify `run.json` or `events.jsonl`.

## Mismatches

None on the candidate. The only failing executions were the two deliberate negative controls (mutant BOM probe and mutant differential), reported above.

## Limits

- The corpus is finite: 45 authored cases plus 10 deterministic transforms (450 entries). It is not exhaustive source-branch, helper, option-permutation or locale coverage, and passing it is not a semantic-completeness proof.
- Linux x86_64 only, nonroot uid 1000 only. Windows/macOS, other kernels/filesystems, non-owner/group permission variants and mode-`0111` execute-only `openspec/specs` discovery EACCES were not exercised; only mode-`0000` refusals/parity were.
- Both-discovery-failure timing, transient writes, hostile concurrent replacement, races and post-snapshot filesystem changes are not proven. Snapshots cover persistent files and symlink targets, not directory modes, empty directories or all possible transient effects.
- `durationMs` is intentionally nondeterministic and was normalized after type/range checking; the harness does not compare its value.
- Oracle `dist` provenance and runtime dependency authenticity are not proven by hashes; a hash binds bytes only. The Engine binary hash likewise does not prove it was built from the tested source, although it reproduces the prior round's hash exactly.
- The literal 43-case predecessor fixture-results file was not retained, so the “prior 43 cases byte-identical” claim rests on the compensating evidence above rather than a direct file diff.
- `git diff --check` covers tracked diffs only; the new untracked I3 source/fixture/doc files are not covered by that command (they are covered by `cargo fmt`, compilation, Clippy, the tests and the byte-level probe comparisons).
- Hosted CI was inspected (`.github/workflows/engine.yml`, Rust 1.100.0) but not executed; the snapshot is uncommitted and local Rust is 1.100.1.
- No developer acceptance, consolidation, archive, commit, push, merge or release is implied by this receipt.

## PDSA

- **Plan:** Verify the final corrected candidate at `423a9e41` against the governing I3 criteria by building from current source in an isolated target, rerunning the pinned differential under both supplied Node versions and all repository gates, and independently probing the BOM boundary, corpus/matrix relationship, raw JSON bytes, capability-directory EACCES and a BOM-removal mutant rather than trusting prior receipts.
- **Do:** Executed every command above; authored four probe scripts and the mutant under `/tmp/opencode`; left repository source, tests, fixtures, pillar documents, `HANDOFF.md`, `run.json`, `events.jsonl` and the Git index untouched.
- **Study:** Every candidate check passed under both Node versions; the regenerated fixtures reproduce byte-for-byte; 540 oracle issue arrays re-derived with 0 mismatches; the mutant failed exactly at the BOM behavior under test. The only unexpected result was the absence of the literal 43-case predecessor file, handled with compensating evidence and reported as a limit rather than assumed.
- **Act:** Report PASS with the record-state and coverage limits above. No source correction was needed or made. Lesson candidate for the orchestrator: when regenerating a superseded evidence artifact, retain the prior revision (or record its hash) so “pre-existing entries unchanged” can be proven by direct diff rather than reconstruction.

No new lesson beyond the candidate above; persistence is pending because this role cannot write the shared lessons record.
