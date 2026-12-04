# Fresh code and test review — I4 integrated implementation

- Invocation: `review-i4-01`
- Run: `engine-stores-worksets` (record version 13, input fingerprint `d70e683c…`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`)
- Review role: `factory_reviewer` (read-only)
- Observed tree: HEAD `5003a266…` with the I4 implementation uncommitted/modified in the working tree (`src/compat.rs`, `src/main.rs`, `src/compat/`, new/updated tests, change artifacts, run records). Engine binary inspected: `target/debug/pentapro`, sha256 `2db55754e2d68fcf1cae3b85fd736b887a78f3e532ddc2619b871a949a793e27`.
- Oracle: `/tmp/opencode/openspec-oracle`, `git rev-parse HEAD` = `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `git status --porcelain=v1 --untracked-files=all` empty at inspection; Node `v26.14.0`.

## Verdict

**changes required**

The integrated snapshot is structurally strong: all Rust gates pass, the full differential harness reproduces 295 PASS lines with 0 failures, the safety guards are broadly implemented and well tested, and most matrix rows have real evidence. However, targeted oracle probes found two clear, user-visible parity failures that the current differential corpus does not cover, plus a small family of adjacent malformed-config/permission cases that diverge. One repository test (`test/worksets.rs::create_validates_tool_configuration_only_when_named`) currently asserts one of those divergences as if it were contract behavior, so the test suite would keep the defect green.

## Blocking findings

### B1. `workset list --json` reads the opener config and fails where upstream succeeds

- **Where**: `src/compat/workset/cli.rs:345-352` (`needs_table` is computed before the `json` branch and loads the opener table even for `--json`); `src/compat/workset/cli.rs:119-122`.
- **Contract**: `oracle-matrix.md` I4-ENV-04 ("Reading an invalid `openers` value for a tool-bearing workset operation fails with `invalid_opener_config` … unrelated reads do not fail on it") and I4-WS-05 (JSON list is `{worksets:[...],status:[]}`).
- **Reproduction** (temp HOME/XDG):
  1. `workset create alpha --member app --tool code --json` (valid config) — succeeds.
  2. Replace `<config>/openspec/config.json` with `{"openers":"invalid"}`.
  3. `workset list --json`.
- **Observed**: upstream exits 0 and returns the saved workset; Engine exits 1 with `{worksets:[],status:[{code:"invalid_opener_config",…}]}`.
- **Cause**: upstream `WorksetCommand.list` returns the JSON payload before reading the opener table; the table is only consulted for human tool labels (`src/commands/workset.ts:298-332` in the oracle). The Engine computed `needs_table` without regard to `json`.
- **Test integrity**: `test/worksets.rs:417-421` asserts the Engine's failure for this exact case (`list --json` with invalid openers after a tool-bearing create) and therefore **encodes the divergence**. The differential "invalid openers ignored by list" case (`test/differential.py:1908`) only covers an empty state with no saved tool, so it cannot catch this.

### B2. `validate` accepts multi-document YAML configs where upstream reports `unparseable_config`

- **Where**: `src/compat/yaml.rs:105-109` (`check_parseable` calls `YamlOwned::load_from_str` but ignores the document count); used at `src/compat/root.rs:652`.
- **Contract**: I4-ROOT-12 ("`validate` additionally rejects an unreadable or unparseable project config **before** discovery: `unreadable_config` / `unparseable_config`").
- **Reproduction**: put `schema: spec-driven\n---\nschema: spec-driven\n` in `openspec/config.yaml`, add a valid spec, run `validate alpha --type spec --json`.
- **Observed**: upstream exits 1 with `unparseable_config` ("Source contains multiple documents; please use YAML.parseAllDocuments()…"); Engine exits 0 and validates the spec, because the config pre-check treats the multi-document stream as parseable.
- **Cause**: upstream's single-document `yaml.parse` rejects multiple documents; the Engine's pointer loader correctly rejects them (`load_optional_document`) but the validate pre-check uses the weaker `check_parseable`.
- **Coverage gap**: the differential "unparseable config validate" cases use a broken single document; no multi-document case exists.

## Non-blocking findings and risks

### N1. Unreadable store metadata is classified with the Rust OS text (and, on root selection, the wrong fallback)

- **Where**: `src/compat/store/inspect.rs:535-540` maps `MetadataReadError::Io` to `invalid_store_metadata`; root resolution consumes that at `src/compat/root.rs:386-387`; `src/compat/store/inspect.rs:393-405` is the doctor fallback message.
- **Reproduction**: metadata `store.yaml` chmod 000; `list --specs --store team --json`.
- **Observed**: upstream falls through to the command fallback with `code:"list_error"` and `message:"EACCES: permission denied, open '<path>/store.yaml'"`; Engine returns `code:"invalid_store_metadata"`, `message:"Invalid store metadata state: Permission denied (os error 13)"`, with a "Repair…" fix.
- **Note**: the implementer explicitly fixed the analogous unreadable-*registry* path (I4-ROOT-13), but the metadata I/O path still wraps raw I/O as a structural schema error. The matrix I4-ROOT-02 literally lists `invalid_store_metadata` as a failure, so this needs a contract decision; either way the current oracle mismatch is undeclared.
- **Doctor**: same chmod-000 metadata produces `store_metadata_invalid` on both sides, but the upstream message is the Node `EACCES: permission denied, open '<path>'`; the Engine emits `Permission denied (os error 13)` (`src/compat/store/inspect.rs:400-405`). Worksets-file/other managed reads have the same Rust-vs-Node OS text pattern.

### N2. Invalid-JSON warning is dropped whenever the workset opener table is loaded

- **Where**: `src/compat/workset/cli.rs:119-122` (`load_opener_table` discards `GlobalConfig::warning`; `global_config.rs:35-43` returns it as data for the caller to print).
- **Reproduction**: global `config.json` = `{invalid json`; save a tool-bearing workset, then run `workset list` (human), or run `workset create beta --member app --tool code`.
- **Observed**: upstream prints `Warning: Invalid JSON in <path>, using defaults` to stderr (once); Engine prints no warning. Contract I4-ENV-03 requires the warning; the differential only checks the root-resolution path.
- **Impact**: stderr-only, but it breaks exact-parity scripts and the "warn once per process" contract.

### N3. `store list --help` / `store doctor --help` are syntax errors

- **Where**: `src/compat/store/cli.rs:255-265` (`json_only` rejects `--help`) and `src/compat/store/cli.rs:267-280`/`362-368` (`parse_doctor` returns `None` for `--help`).
- **Observed**: `store list --help`, `store ls --help`, `store doctor --help` → Engine exit 2, stderr `unsupported compatibility syntax`; upstream prints usage and exits 0. `store --json --help` is treated as a group failure (exit 1) instead of help. `store --help --json` works.
- **Contract**: I4-STORE-15 / I4-D-10 ("`--help` is an incremental supported-subset usage"). The differential only exercises `workset --help` (`test/differential.py:1840-1845`); no `store list`/`doctor` help case exists.

### N4. Missing named differential cases / weak matrix-to-evidence traceability

- `i4-store-registry-changed` is named in I4-STORE-10/11/12 but absent from `test/differential.py`; only Rust unit tests exercise it (`src/compat/store/registry.rs:437-517`). The behaviour looks correct, but the matrix's named differential evidence does not exist.
- `i4-store-git-probe-timeout` is named in I4-STORE-14 but is absent from the harness, and the Engine has no degraded-probe warning. Upstream emits `OpenSpecGitProbeWarning` on a probe resource failure; `src/compat/git.rs:114-119` silently returns `Probe::Failed`. A fake hanging/oversized `git` shim would expose this.
- The matrix has no per-row evidence/status column, even though `proof.md:129` says "implementation must mark each row's evidence". Several rows therefore rely only on unit tests or on broad family proof.
- The canonical-emitter byte-fidelity claim (I4-STORE-01) is differential-tested only with simple ids/paths; quoting/escaping/anchors/merge keys are covered by authored Rust expectations (e.g. `src/compat/store/mod.rs:652-660`, `src/compat/workset/mod.rs:355-365`), not by oracle-captured bytes.

### N5. Stale contract/status rows contradict the implementation and the recorded gates

- `product.md:61` still says mode-zero `openspec/specs` yields "empty specs list/exit 0"; the oracle and `test/compat.rs:316-328` prove `list_error`/exit 1 (`EACCES: permission denied, scandir`). `proof.md:90` repeats the stale claim.
- `process.md:20-29,35-40` still marks I4-P4..P8 `Pending`, I4-P3 `In progress`, and every gate `Pending`, while `change.md:3` says implementation complete and `run.json` records G-SPEC passed. `oracle-matrix.md:3` still says "pending spec review".
- `project.md:24-40,79` describes a non-existent `compat/cli.rs`, a single `workset.rs`, and an `Env.git_location` field; the implementation is `src/compat.{rs,/*}`, `src/compat/workset/`, and no `git_location` field.
- `change.md:3` claims 215 tests; `cargo test --locked --offline` reports 214 (115+12+28+28+19+12). Minor count drift, but the status line should be accurate.
- `store/cli.rs:1-4` still says "Mutating store commands belong to a later slice and fail explicitly here; nothing in this module writes", although it dispatches setup/register/unregister/remove.

### N6. Residual safety/quality observations

- **Final-component-only managed-state checks**: the D-09 contract deliberately checks the final managed file, not its parent directory. A symlinked `<store>/.openspec-store/`, `stores/`, or `worksets/` directory still redirects a write outside the store/data tree (`store/operations.rs:104-127`, `store/registry.rs:241-272`, `workset/file_state.rs:171-202`). This matches the written contract ("final component"), but it is a detectable write-boundary residual and worth a recorded note/follow-up.
- **TOCTOU in `store register` metadata write**: `write_metadata` checks the final path with `symlink_metadata`, then `fs::write`s it (`store/operations.rs:104-127`). A symlink swapped in between is followed; setup's `create_new` writer does not have this window. Local-attacker model is limited, but the D-09 intent is weaker here.
- **`path_kind` swallows non-ENOENT stat errors** as `Other`/`Missing` (`setup.rs:165-173`, `operations.rs:36-44`, `inspect.rs:36-44`), whereas upstream rethrows `EACCES` to the command fallback; a permission-denied target root is reported as `*_path_not_directory`/`store_root_not_directory` rather than a raw EACCES error.
- **Git URL normalization**: `.git` stripping is case-sensitive/trailing-slash-limited in `git.rs:390-427`, while upstream uses `/\.git\/?$/i`; an uppercase `.GIT` or `.git//` origin can produce a different hint suggestion. Only the hint is affected.
- **Opener map iteration order**: `serde_json::Map` is a `BTreeMap` here, while upstream `z.record` iterates JSON insertion order (`openers.rs:136`). The known-tool list and first-error precedence can differ for multi-row custom configs. Not covered.
- **Non-string `defaultStore`**: upstream treats `{"defaultStore":5}` as a truthy store id and emits `Global defaultStore '5': Unknown store '5'…`; Engine's `global_config.rs:47-51` filters to strings and falls through to `no_openspec_root`. Malformed config edge; confirm intended divergence.
- **`allow(dead_code)` / dead helpers**: `StoreRegistry::is_empty`, `WorksetsState::is_empty`, `Diagnostic::info`, and test-only seams are annotated `allow(dead_code)`; acceptable for small helpers but worth pruning or `cfg(test)`.
- **`cargo audit`/RustSec**: required by `project.md:60,62` and `yaml-evaluation.md:62` at G-IMPL, but `cargo audit` is not installed (`error: no such command: audit`) and no audit evidence was found. This is an unrun evidence item, not a code defect.

## What the tests actually prove (and do not)

- The differential harness is genuinely strong for the cases it contains: exact exit/stdout/stderr comparison after only the two temp roots, full tree bytes/modes/link targets for I4 mutations, write-boundary assertions, read-only no-write assertions, and oracle identity preflight. I reproduced 295 PASS (234 I4, 61 I1–I3), rc 0, 21 `NORMALIZE I4` lines (one header + 20 parser/OS-detail cases). The normalizers are narrow in practice: root substitution, `durationMs`, and the declared parser/OS technical detail.
- The four superseded I2/I3 tests were updated as claimed and no unrelated assertions were removed; `git diff -- test/compat.rs` only removes the retired preflight expectations.
- The Rust suites are meaningful (rollback, Git index preservation, D-09 final-component symlink refusal, remove normalization/symlink/`..`/home/nested guards, lock contention, permission-denied managed dirs), not over-mocked. The main test-integrity defect is the workset-list assertion in B1; the main coverage holes are the cases in B1/B2/N1/N2/N3/N4.
- `test/worksets.rs:457-499` correctly asserts the read-follows/write-refuses split for a symlinked worksets file; `test/store_mutate.rs:845-1230` covers the remove safety order against a real filesystem, including trailing slash and broken symlink.

## Commands and results (actually executed)

From the repository root, current working tree:

```text
cargo fmt --all --check                                  -> rc 0
cargo clippy --locked --offline --all-targets -- -D warnings -> rc 0, no warnings
cargo test --locked --offline                            -> rc 0
  115 unit + 12 cli + 28 compat + 28 store_mutate + 19 store_setup + 12 worksets = 214 passed, 0 failed
python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"
                                                         -> rc 0; 295 PASS (234 I4, 61 I1–I3); 21 NORMALIZE I4
                                                         -> identity: oracle f1cd852f…, CLI ca136f0e…, dist a2d0f750…, lock 4fa83735…, Node v26.14.0
git diff --check                                         -> rc 0
```

Focused oracle probes (temporary HOME/XDG/project trees under `/tmp/opencode`, no repository writes):

| Probe | Upstream | Engine |
|---|---|---|
| tool-bearing `workset list --json` with invalid `openers` | rc 0, saved worksets | rc 1 `invalid_opener_config` |
| `workset create --tool code` / human `workset list` with invalid JSON config | stderr warning | no warning |
| `validate` with multi-document `config.yaml` | rc 1 `unparseable_config` | rc 0, validates |
| `list --specs --store team` with chmod-000 metadata | `list_error` + Node EACCES | `invalid_store_metadata` + Rust OS text |
| `store doctor --json` with chmod-000 metadata | Node EACCES message | `Permission denied (os error 13)` |
| `store list --help`, `store ls --help`, `store doctor --help` | usage, rc 0 | `unsupported compatibility syntax`, rc 2 |
| `store --json --help` | usage, rc 0 | group failure JSON, rc 1 |
| `{"defaultStore":5}` with no root | `no_registered_stores` for `'5'` | `no_openspec_root` |

Not run / unavailable: `cargo audit` (not installed), Windows/macOS runtime, model trials, collection validators (not applicable to this code change). The full differential was run once on the current dirty working tree; the binary hash above identifies it.

## PDSA

- **Plan**: read the five-pillar contract and matrix, inspect the full diff and all new modules, run the repository gates and the full differential, then probe matrix-adjacent negative/permission combinations that the harness may have skipped.
- **Do**: ran fmt/clippy/test/differential/`git diff --check`; wrote temporary oracle/engine fixtures for workset openers, invalid JSON, multi-document config, unreadable metadata, help routes, and non-string `defaultStore`.
- **Study**: gates and the advertised differential are green, but source review plus the probes found two blocking parity defects (`workset list --json` openers, multi-document validate) and four non-blocking divergence families. One probe attempt was invalid because the shell (zsh) did not word-split a `$args` string; I detected the all-in-one argument error and re-ran the help probes with an explicit array/split, which changed the result and confirmed N3. No source changes were made.
- **Act**: reported the findings here; no fixes attempted (read-only role). The implementer should fix B1/B2, correct the B1 test assertion, then add differential cases for the findings above and reconcile the stale contract rows.

## Lesson candidate (English)

**Context**: The I4 differential claimed 295 PASS/0 failures, and that claim reproduced exactly, yet targeted oracle probes found uncovered divergences in adjacent negative cases.

**Evidence**: `workset list --json` with invalid openers (rc 0 vs 1), multi-document `validate` config (unparseable vs success), unreadable metadata fallback code/message, and missing invalid-JSON warnings. Existing tests either omitted these combinations or (for the workset list) asserted the Engine behavior.

**Cause confidence**: high. The harness covered the named happy/labeled matrix rows and a curated security set, but not the "adjacent malformed field type / multi-document / permission" combinations; one unit test was written from the implementation rather than from the oracle.

**Correction/result**: document and fix the four families; replace the workset-list assertion with the oracle expectation; add differential cases for each; keep the matrix's evidence column populated with the case ID.

**Prevention**: for every config/state reader, require at least one negative adjacency probe (invalid type, multi-document/duplicate key, EACCES, help route), and treat a passing in-repo test as insufficient unless it cites an oracle capture. Keep matrix-row → case-ID traceability explicit.

**Limits**: these are edge/permission/config cases, not a claim that the main store/workset/root paths are broadly wrong; the full differential and Rust suites are otherwise green.
