# I14 verification report — `i14-verify-02`

- Run: `engine-i14-presets-store`, record version 8 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-02` (role `factory-verifier`, task `i14-t11-verify-review`).
- Input source snapshot: `9c5f3d13e9a9fdb97aeecb51db803d8e837e6e5648c3d4dbb010c42309c34dd0`.
- Whole snapshot: `c060711042b62c7f152f08ec4245a487fb1313fa9bcfb8dfa917454ff8b0ebeb`.
- Change-scope hash: `bcd61f00e28888e23a434d359fc2963c7e41e1349f6e8b1369024cd87766be68`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`.
- Host/model metadata: Linux 6.8.0-155-generic x86_64, `cargo/rustc 1.100.1`, `node v26.15.0`, `Python 3.12.6`; observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); effort and token usage were not reported by the host.

Working tree was read-only during verification; only this new report file was added. `run_state.py scope` on this tree reproduced the supplied source, change and whole-snapshot fingerprints above. Temporary fixtures/logs live under `/tmp/opencode/i14-verify02/`. Oracle probes used the pinned 2.4.1 checkout `/tmp/opencode/openspec-2.4.1` (`dist_tree_sha256 616a102b…`).

## Verdict

**FAIL** — three blocking contract/gate deviations plus one comment-preservation edge deviation are listed below. Most round-1 implementation findings are fixed and verified; no source, test, contract, run-record or event files were modified.

## Blocking findings

### B1 — `cargo fmt --all --check` fails on the reviewed snapshot (gate/evidence claim false)

- **Contract**: `proof.md` regression/gates (`cargo fmt --all --check`), acceptance criteria 7–8; implementation evidence claims `cargo fmt --all --check` exit 0.
- **Location**: `test/i14.rs:870-873`.
- **Command / observed**:
  ```text
  $ cargo fmt --all --check
  Diff in /home/dever/workspace/teknolista/pentapro/test/i14.rs:867:
  -    assert!(
  -        dashboard.matches("└─ [shared]").count() >= 2,
  -        "{dashboard}"
  -    );
  +    assert!(dashboard.matches("└─ [shared]").count() >= 2, "{dashboard}");
  exit 1
  ```
- **Expected**: exit 0, or corrected formatter output and truthful evidence. `implementation-evidence.md:18` and `proof.md:14/73` claim the format gate passed on this snapshot; it does not.

### B2 — Root-resolving `schema` subcommands omit the pinned dedicated-store root banner

- **Contract**: `project.md:227` / R12: human store roots print `Using OpenSpec root: <id> (<path>)` and, when bound, `Bound in: <binding>` to stderr **for every store-selected command including `show`**. `schema which|validate|fork|init|templates` resolve the OpenSpec root through `schema_cmd::project_root()`, prepare presets, and operate on/write into the selected checkout.
- **Location**: `src/compat/schema_cmd.rs:953-979` (`project_root` resolves and returns only `resolved.path`, never calls `root::emit_banner`); callers at `src/compat/schema_cmd.rs:240,339,438,526,670` (which/validate/templates/fork/init). Top-level `schemas` does emit the banner (`schema_cmd.rs:143`); preset commands now do too (`preset_cmd.rs:46`).
- **Minimal reproduction**: dedicated store project (`store: {id: team, checkout: dedicated}`) bound to a separate `team` checkout. Run `compat openspec schema which demo` (project schema `demo` in the checkout):
  - stdout: `Schema: demo\nSource: project\nPath: <checkout>/openspec/schemas/demo`
  - stderr: only `Note: Schema commands are experimental and may change.` — no `Using OpenSpec root: team (<checkout>)` and no `Bound in: <project>/openspec/.local/store-checkout.yaml`.
  - `compat openspec templates` likewise prints no banner; `compat openspec schema fork demo copy` writes into `<checkout>/openspec/schemas/copy` with no banner. `compat openspec schemas` prints both banner lines.
- **Expected**: same stderr banner as `schemas`/`show`/preset commands for every human store-selected root.

### B3 — Dedicated-store preset-failure root JSON reorders keys alphabetically (`binding` first)

- **Contract**: `project.md:212` (`ResolvedRoot {path, source, store_id?, binding?}`), `project.md:309` (“tests assert exact lines and JSON key order”); R10/R12 root JSON shape; prior finding R-10/V6 required matching success `Root` field order and omitting absent optionals.
- **Location**: `src/compat/list_cmd.rs:206-210`, `src/compat/status_cmd.rs:363-373`, `src/compat/schema_cmd.rs:148-152`. `root::RootJson` is embedded in `serde_json::json!`, which converts it into a map and sorts keys alphabetically; success payloads serialize the struct directly in field order.
- **Minimal reproduction**: config-only dedicated project bound to a healthy checkout whose `openspec/config.yaml` contains `presets: [{path: ./missing, use: [one]}]` (and same project without the broken preset for success):
  - `list --json` success root key order: `path, source, store_id, binding`.
  - `list --json` / `status --all --json` / `schemas --json` failure root key order:
    ```json
    "root": {
      "binding": ".../openspec/.local/store-checkout.yaml",
      "path": ".../ded",
      "source": "declared",
      "store_id": "team"
    }
    ```
- **Expected**: failure root object uses the same documented field order and optionality as success (`path, source, store_id, binding`); non-dedicated root null omission already passes.

### B4 — Normalizing empty `presets` drops an inline header comment

- **Contract**: R4/R6 (`project.md:16,18,97,112`; acceptance criterion 3): editing preserves unrelated bytes/comments/line endings. Upstream 2.4.1 preserves the comment.
- **Location**: `src/compat/preset_edit.rs:463-477` (`empty_presets_value` / `reset_presets_header` rewrites `lines[0]` to only `<key>:`), used by `edit_add_presets` and `edit_extract_config`.
- **Minimal reproduction**: config `schema: spec-driven\npresets: [] # keep\ncontext: keep\n`; run `compat openspec preset add one <abs-collection>` or `compat openspec preset extract mine ./extracted`.
  - Observed config: `presets:\n  - path: ...\n    use: [...]\ncontext: keep\n` — `# keep` is deleted.
  - Oracle: retains the comment (`  # keep` after the new entry).
- **Expected**: the comment survives (relocated or kept on the header), preserving user bytes.

## Non-blocking findings / observations

- **N-01 — Uppercase/other YAML null spellings fail add/extract editing.** `presets: Null` (valid YAML null; also `NULL`) is read as empty by `list`/`read_preset_links`, but `empty_presets_value` (`preset_edit.rs:463-465`) only matches lowercase `null`/`~`, so `preset add`/`preset extract` fail `Couldn't edit ... automatically.` while oracle succeeds. Lowercase `null`, `~`, `[]`, `[ ]` work identically to oracle. `presets: !!null` also fails parsing. Edge YAML-null spelling; fix by testing parsed null rather than literal text.
- **N-02 — Pointer consumers still disagree on flow-style malformed lifecycle and non-string map keys.** Contract R10 requires root, init, store register/setup, lifecycle and config reader to agree.
  - Config-only project config `{schema: spec-driven, store: team, lifecycle: *missing}` with registered `team`: `list --json` resolves the store root (`exit 0`), while `init --tools none` fails `Error: The store declaration in <config> is invalid (the config file could not be read as YAML)` (store pointer malformed). Cause: `src/compat/integrations/pointer.rs:84-122` only strips line-oriented `lifecycle:` blocks; root uses `project_config::forgiving_config_text` (`project_config.rs:809-817`) which also handles flow mappings. The added test covers tags and block-style malformed lifecycle only.
  - Config `store:\n  id: team\n  1: x\n`: `list --json` resolves the store (`root.rs:317-320` ignores non-string keys), while `init --tools none` rejects `invalid_map` (`pointer.rs:138-162` treats the numeric key as invalid). Both are malformed/edge shapes; block/tag agreement passes.
- **N-03 — Non-string YAML keys bypass unknown-field checks in preset links/preset files.** `src/compat/presets.rs:582-587`, `:1030-1035`, `:869-873` use `filter_map(scalar_str)`. Config link with numeric field `1: x` and preset file with `123: x` are accepted by the Engine (`list --json` exit 0) while oracle rejects `has an unknown field: 1.` / `preset_invalid`. The config link case was previously noted as N2; still untested/unfixed.
- **N-04 — Strict `operations` unknown-field literal still omits the upstream suffix.** `src/compat/presets.rs:875-879` emits `Unknown field(s) in 'operations.<op>': <fields>` without `. Supported fields: guidance` (prior N1; strict failure behavior is correct).
- **N-05 — Malformed-YAML `presets` detection regex remains looser than upstream.** `src/compat/presets.rs:445-450` allows leading indentation and mismatched quote characters vs upstream `^(['"]?)presets\1\s*:` (prior N3; malformed-YAML edge only).
- **N-06 — Extract suppresses oracle config warnings for invalid context/schema.** Oracle 2.4.1 prints `Invalid 'context' field in config (must be string)` / `Invalid 'schema' field in config (must be non-empty string)` on stderr during extract; Engine succeeds silently. Product R8 wording (“I13 warnings remain except during extract”) does not clearly require them; recorded as an oracle observation, not counted blocking.
- **N-07 — Test coverage limits.** Rollback/incomplete behavior is now tested: `test/i14.rs` has config/metadata/schema-copy/final-removal rollback tests and `preset_cmd.rs` unit tests cover ordered undo and `preset_extract_incomplete` kept paths; all pass. However `tree_bytes` compares bytes only (not modes), and the incomplete-rollback test uses synthetic steps rather than a real filesystem undo failure. My independent chmod probes confirmed content/mode restoration on new-metadata, existing-metadata, config-write and final-removal failures, plus content restoration on schema-copy failure. Full differential harness and native Windows/macOS/CI runtime were not rerun here.

## Round-1 findings rechecked

- **V1/R-12 repo URL grammar**: fixed. Engine and oracle agree on the tested invalid forms (`bad/user@github.com:…`, multiple `@`, empty path, `@host:…`, `https://user@…`, `ssh://user:pass@…`, scheme case, leading `-` host, `://`) and valid HTTPS/SSH/short-SSH forms; `preset add` invalid URL returns `preset_link_invalid` and valid URL returns `preset_download_disabled`.
- **V2/R-02 `presets: []`/null/~**: fixed for `[]`, `[ ]`, lowercase `null`, `~`, empty header, add and extract; residual uppercase `Null`/inline comment are B4/N-01.
- **V3/R-03 extract validation scope**: fixed. Invalid/non-string/large `context` and invalid `schema` types remain untouched with success; malformed `rules`/lifecycle still fail with `preset_invalid`; order matches oracle.
- **V4 `skip_specs` POSIX normalization**: fixed. `./specs/spec.md`, `specs/`, `specs/a/`, `specs//a.md`, `.//specs/a`, `specs/./a` classify as spec artifacts; `Specs/a.md` sets `skip_specs: true`; invalid `..`/absolute paths fail schema validation identically to oracle.
- **V5 preset-command banners**: fixed for `preset add|update|extract` under dedicated bound store; residual schema-subcommand banner is B2.
- **V6/R-10 root JSON optionals**: null/absent key omission fixed for non-store failures and dedicated success; dedicated failure key order is B3.
- **V7 non-string `use` literal**: fixed and matches oracle for number, boolean, null, nested list, mapping (`'123'`, `'true'`, `'null'`, `'a,b'`, `'[object Object]'`).
- **V8/R-13 rollback/incomplete tests**: added and passing (see N-07).
- **R-01 comment-in-block/link order**: fixed; comment inside block, same-folder flow/block `use` append and CRLF preservation match oracle/contract (Engine keeps comment indentation bytes; oracle re-indents it).
- **R-04/R-05 config safety**: fixed; non-UTF-8, unreadable (`chmod 000`), dangling symlink, directory and symlink-outside configs fail closed without writes for add and extract.
- **R-06 template containment**: fixed; escaping file symlink and symlink directory under `templates/` fail `preset_invalid` with outside-collection message; inside-collection symlink is allowed and read.
- **R-07 schema suffix**: fixed for `new change --schema custom.yaml`, `instructions create --schema custom.yaml`, and project config `schema: custom.yaml` (all reject consistently; metadata never written).
- **R-08 scaffolded metadata-only consumers**: fixed for `show`, `validate`, `archive`, `change show`, `change validate`, `status --all`, `validate --changes` (all report `preset_not_linked`); `list` lists the change.
- **R-09 status no-active-changes**: fixed and matches oracle exactly for `status --json`, `status --all --json`, human `status`, human `status --all` (exit 0, `{changes:[], message:"No active changes.", root}`, human hint).
- **R-11 archived/legacy/view progress**: fixed; archived `list`, `list --all`, legacy `change list`, `validate --archived` report 1/2 tasks from the preset schema file, and `view` reports `Task Progress: 1/2 (50% complete)` with the preset schema.
- **N-01 plain-file `.local`**: fixed; returns `store_error` with raw `File exists (os error 17)`, no `fix`, target `store.checkout`, original file preserved, no binding. Unbind unreadable binding returns `path:null, removed:true`; symlinked binding is `store_bind_unsafe_path` for bind and unbind.
- **N-02 pointer tags/block lifecycle**: fixed for tags and block malformed lifecycle; flow-mapping and numeric-key residuals are N-02 above.
- **N-03 schema/templates preparation**: fixed for preset preparation under repo-backed links (`templates`, `schema which` fail `preset_download_disabled`); banner residual is B2.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | **exit 1** (`test/i14.rs:867-873`) — B1 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 743 passed / 0 failed across bin + 23 integration targets; `test/i14.rs` 41 passed; 3 `preset_cmd` rollback unit tests passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, 237 Python tests with 1 skipped, Node/other suites, whitespace check) |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify02/assets --record …` + `diff -r`/`diff` | exit 0; assets and `asset-source.json` identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; matches recorded 2.4.1 module |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | Cargo.lock unchanged; Cargo.toml only adds `[[test]] i14`; only `std::process::id()` in unit-test temp names; no spawn/network API |
| Parity/ledger inspection | JSON inspection | Base ledger 363 rows; overlay 71 rows with required keys; 2.3.0 registry snapshot SHA-256 `ae3d32b8…`; parity tests pass |

Focused isolated probes in `/tmp/opencode/i14-verify02/` exercised oracle parity for URL grammar, empty/null presets, extract scope, `skip_specs`, comment/CRLF edits, metadata rewrite, status no-active, config safety, template containment, scaffolded consumers, archived/legacy/view progress, store bind/unbind/banner/root JSON, pointer lifecycle/tags, and extract rollback/incomplete paths. Reproductions for findings above are stored in `/tmp/opencode/i14-verify02/probe*.out` (scratch only).

## Coverage and unverified limits

- Round-1 V1–V8 and R-01–R-13 are resolved except residual B2/B3/B4 and N-01–N-03; new tests meaningfully exercise the corrected paths and pass.
- Full differential harness was not rerun (implementation evidence records preflight passed but full run timed out; not claimed as pass). Native Windows/macOS/CI runtime, host/model trials, network-backed preset retrieval and 2.5.x/2.6.x behavior remain unverified; Windows-target compile/clippy is compile evidence only.
- No claim is made for semantic agent compliance, Windows junction runtime behavior, or platforms not executed.

## PDSA summary and lesson candidate

- **Plan**: independently verify the corrected I14 snapshot against R1–R15, pinned diagnostics/output/order, and round-1 findings; rerun proportionate gates and targeted oracle probes.
- **Do**: ran fmt/clippy/check/test/parity/verify, asset/registry determinism and dependency scans; inspected corrected source/tests; reproduced edge cases against the pinned 2.4.1 oracle in isolated projects.
- **Study**: almost all round-1 findings are fixed with effective tests (41 I14 tests + 3 unit tests, 743 total), but the snapshot still fails `cargo fmt --check`; dedicated-store root banner is missing on `schema` subcommands; dedicated failure root JSON reorders keys; and empty-list header comments (plus uppercase YAML null spellings) are not preserved/normalized. Residual pointer/non-string-key edge disagreements remain.
- **Act**: no source/test/contract/run-record edits made (read-only verifier); report blocking findings B1–B4 and notes N-01–N-07 to the orchestrator/implementer; re-verify on the next corrected snapshot.

**Lesson candidate (English, for orchestrator to record)**: Context: compatibility implementation claimed all gates green after round-1 fixes. Evidence: `cargo test`/clippy/verify passed, yet `cargo fmt --all --check` failed on the new test; struct-wrapped root JSON still reordered keys inside `serde_json::json!`; new root-preparing schema subcommands skipped the shared store banner; empty-flow placeholder rewrite dropped header comments. Cause (high confidence): checks and evidence were updated selectively, and tests asserted only non-store root key order and standard placeholder forms rather than deriving each edge from the pinned oracle/contract. Correction/result: pending implementer fixes; two attempted probe categories (CRLF/block-use preservation, rollback content/modes) confirmed corrected behavior. Prevention: run every gate named in proof/evidence directly on the final snapshot; add table-driven tests for empty/null placeholder comments and YAML null spellings, dedicated failure key order, banner symlinks across every root-resolving command, and flow/non-string-key pointer cases; derive expected outputs from upstream parser/shape code. Limits: local deterministic oracle probes; no native Windows/macOS or full differential harness.

## Tested snapshot

- Source snapshot verified: `9c5f3d13e9a9fdb97aeecb51db803d8e837e6e5648c3d4dbb010c42309c34dd0`.
- Whole snapshot verified: `c060711042b62c7f152f08ec4245a487fb1313fa9bcfb8dfa917454ff8b0ebeb`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: FAIL**
