# I14 verification report — `i14-verify-03`

- Run: `engine-i14-presets-store`, record version 9 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-03` (role `factory-verifier`, task `i14-t11-verify-review`; the dispatch packet supplied no separate invocation-ID field beyond the run/round context).
- Input source snapshot: `1370f0daec64d7bf55174b7434a68178357279c2bb145a32c8bb1ffb9b8f6330`.
- Whole snapshot: `1863098dcc8946dac8cafe510d1bd99e4e66c0e77c98f2eee8a672b534de15e3`.
- Change-scope hash: `2cd904c06aff46f6dc8987fd10a86a177bd0811020ad58c7fa0c8dbfee3b625b`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md` and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.

Working tree was read-only during verification; only this report file was added. `run_state.py scope` reproduced the supplied source/change/whole-snapshot fingerprints before and after the checks. Probe fixtures and logs are under `/tmp/opencode/i14-verify03/`.

## Verdict

**PASS WITH NOTES** — all round-2 blocking findings (verify B1–B4; review R2-01..R2-05) are corrected and independently verified, the gates pass on this snapshot, and no blocking contract deviation was found. Four non-blocking residual/coverage notes are recorded below.

## Blocking findings

None.

## Non-blocking findings / observations

### N1 — Explicit tagged YAML null (`presets: !!null`) is still rejected as a non-list instead of an empty list

- **Contract**: `product.md` I14-R2 / `project.md:18` (“missing/null `presets` is an empty list”); `project.md:97` editing preserves bytes and handles empty placeholders. Upstream 2.4.1 accepts `!!null`.
- **Location**: `src/compat/presets.rs:500` (`yaml::is_null_node(raw)` does not unwrap a tagged null); contrast `src/compat/preset_edit.rs:614-619` which already lists `!!null` as an empty placeholder.
- **Reproduction** (`/tmp/opencode/i14-verify03/probe/editor/null_tagged_eng`): config `schema: spec-driven\npresets: !!null # note\ncontext: stay\n`; `compat openspec preset add one ./ools/coll` exits 1 with `preset_link_invalid`: `presets in ... must be a list.` Oracle exits 0, links the preset and drops the placeholder. Lowercase/uppercase `null`, `~`, `[]`, `[ ]` with inline comments all pass.
- **Impact**: obscure but valid explicit YAML-null spelling only; no write occurs. Ordinary uppercase `Null` placeholder fixed.

### N2 — Valid ordinary block YAML field-order/nested-indentless shapes fail closed with the pinned edit error

- **Contract**: `project.md:97,112`, I14-R4/R6, `production.md:99` (“targets ordinary block YAML; anchors/aliases/flow/duplicate keys or other unsafe forms fail closed with `preset_edit_failed`”). Upstream edits these valid block shapes.
- **Location**: `src/compat/preset_edit.rs:714-815` (`append_to_use` only finds a line starting `use:` after trimming, not `- use:`, and its block child scan stops on an indentless child sequence at `use` indent).
- **Reproductions** (`/tmp/opencode/i14-verify03/probe/editor*`; all leave config unchanged and emit `Couldn't edit ... automatically.` / `Edit it by hand.`, exit 1):
  - `presets:\n  - use: [one]\n    path: ../ools/coll\n` + `preset add two ./ools/coll` → engine `preset_edit_failed`; oracle rewrites `use: [one, two]`.
  - `presets:\n  - path: ../ools/coll\n    use:\n    - one\n` (nested indentless `use` block sequence) + `preset add two ./ools/coll` → engine `preset_edit_failed`; oracle normalizes to a block list with both names.
  - Multi-line flow `use: [\n one,\n]` and flow `presets: [...]` / `- {path: ..., use: ...}` also fail closed with `preset_edit_failed`; oracle edits them. Flow forms are expressly allowed to fail closed under `production.md:99`; the two block cases above are valid ordinary block YAML but no data loss occurs. The specific round-2 indentless top-level `presets:` and multi-line flow setting (`rules: {...}`) cases are fixed.

### N3 — Semantic verification for replaced settings compares edited output with the edit text itself

- **Location**: `src/compat/preset_edit.rs:91-173` (`verify_semantics`) with `edit_add_presets`/`edit_extract_config` passing the constructed replacement/combined text as the expected value (`:829-1000`).
- **Observation**: unrelated keys and removed keys are genuinely compared against the original document, and parse/duplicate/anchor-loss failures are caught. For the changed `presets` value, however, the “expected” value is parsed from the same replacement text spliced into the output, so the comparison mainly re-checks parseability plus removal/unrelated preservation rather than checking “original + intended names”. Behavioral tests and oracle probes match on the exercised shapes; recording this as an implementation-coverage limit, not a demonstrated behavior defect.

### N4 — Coverage / optional-oracle limits

- `test/i14.rs:2365` `tree_bytes` compares file bytes and file mode bits but not directory modes; `preset_cmd.rs:938` tests `preset_extract_incomplete` with synthetic steps rather than an actual filesystem undo failure (schema-copy, preset-write and final-removal rollback are real-filesystem tests with file mode+byte comparison and passed).
- `doctor` on a config path that is a directory reports `openspec_config_not_file` but omits the oracle’s extra top-level `root_pointer_invalid` warning, because `root.rs:298-304` resolves only regular config files. Contract `project.md:231-233` says doctor “may report” the malformed-pointer warning and records the I13-D-13 placement divergence; non-blocking.
- Full differential harness, native Windows/macOS runtime, CI and host/model trials were not rerun (Windows-target check/clippy is compile evidence only); full differential timeout remains recorded as not passed in implementation evidence. The accepted I13-D-19 `skip_specs` human progress difference remains visible against the oracle and is not an I14 regression.

## Round-2 findings independently rechecked

- **Verify B1 / formatting**: `cargo fmt --all --check` exit 0; `git diff --check` exit 0.
- **Verify B2 / schema dedicated banner**: bind dedicated checkout + project schema; `schema which`, `schema validate`, `templates --schema`, `schema fork`, `schema init` all emit `Using OpenSpec root: team (<checkout>)` and `Bound in: <binding>` on stderr. Test `schema_commands_print_dedicated_store_banner_and_dedicated_failure_key_order` also passed.
- **Verify B3 / dedicated failure root JSON**: `list --json`, `status --all --json`, `schemas --json` with broken preset in bound checkout emit root fields in exact order `path, source, store_id, binding`, followed by status diagnostics ordered `severity, code, message, target, fix`.
- **Verify B4 / N-01 placeholders**: `presets: [] # keep`, `presets: [ ] # keep`, `presets: Null # note` add/extract preserve the comment and unrelated keys; uppercase/null/~ work. Residual `!!null` is N1.
- **Review R2-01 / doctor**: `doctor --json`/human match oracle for missing config (`healthy:false`, `openspec_config_missing`, target `openspec.config`), config-path-is-directory (`openspec_config_not_file`), and healthy root (`healthy:true`, empty status); diagnostic order `severity, code, message, target`; human `OpenSpec root: unhealthy|ok` and diagnostic/fix lines. Malformed-pointer warning placement in `root.status` matches the recorded contract divergence.
- **Review R2-02 / preset editor**: top-level indentless `presets:` add preserves indentless bytes and appends `use: [one, two]`; extract converts it correctly; multi-line flow `rules: {\n proposal: [rule]\n}` extracts cleanly and leaves `context`; anchor removal still referenced elsewhere fails with pinned edit/read error (not malformed-YAML); all pass with semantic reparse. Residual shapes are N2/N3.
- **Review R2-03 / non-string keys**: numeric link field, numeric preset top-level field, numeric `operations` key and numeric `operations.apply` field all reject with exact oracle messages/targets/fixes; store map numeric key rejects `invalid_store_pointer` consistently across `list`, `doctor`, `init` and `lifecycle actions`, matching oracle.
- **Review R2-04 / `status --all`**: raw success entry order begins `changeName, schemaName, planningHome, changeRoot, artifactPaths, ...`; failure entry order `changeName, status` with diagnostic order; mixed good/bad project matches oracle; human failure is on stdout with oracle `✗` marker and `- Loading change status...` on stderr.
- **Review R2-05 / error + diagnostic ordering**: raw key order verified across `list`, `status --all`, `schemas`, `context`, `instructions create/apply`, `lifecycle actions`, `change list/show`, `validate --changes`, `show`, `new change`, `archive`, `store bind`, `store unbind`, and `doctor` failure. Diagnostic objects are `severity, code, message, target?, fix?, recovery?`; doctor failure payload is `root, store, references, status`; store bind failure payload is `store, project, path, binding, status`. Unbound dedicated root diagnostics include `recovery:"agent"` after `fix`.
- **Review N2-01 / pointer tolerance**: quoted block lifecycle, flow-mapping lifecycle and YAML-tagged store pointer agree across `list`/`init`/`lifecycle actions` and match oracle; numeric store map rejects consistently.
- **Review N2-03 / extract coverage + warnings**: invalid/large `context` and invalid `schema` type extract successfully with stderr warnings matching oracle (`Invalid 'context' field in config (must be string)`, `Invalid 'schema' field in config (must be non-empty string)`); strict invalid `rules` fails `preset_invalid`; real config/metadata/schema-copy/final-removal rollback tests compare file bytes+modes and pass; schema-copy failure assertion passes; ordered undo and `preset_extract_incomplete` kept-path unit tests pass.
- **Review N2-04**: `config --help` now prints `profile [name]   Configure workflow profile (interactive picker, or by name)` matching oracle; malformed `presets:` key detection line-start/matching-quote rule is in source. Note the malformed-config probe can be intercepted earlier by root store-pointer parsing when the directory lacks planning shape; not an I14 regression.
- **Config/template safety**: non-UTF-8, escaping-config-symlink and template file/dir symlink containment tests pass (escaping symlink rejected `preset_invalid` outside collection; inside-collection template symlink allowed and read by `instructions --json`).
- **Acceptance criteria regression**: full suite (753 tests, including 51 `test/i14.rs` and 3 `preset_cmd` unit tests), strict parity, 2.4.1 version/assertions, update `asks` ordinary/no-`--force`/`--force` and non-OpenSpec `.windsurf` truth table, and recorded divergences behave as claimed. `Cargo.lock` unchanged; `Cargo.toml` adds only the `i14` test target; no new network/process API in new source (only `std::process::id()` in unit-test temp names).

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 753 passed / 0 failed (225 unit + 24 integration targets; `test/i14.rs` 51 passed) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection metadata/links, 20 eval cases, 237 Python tests with 1 skipped, 14/26/15 test suites, Node checks, whitespace) |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify03/assets --record /tmp/opencode/i14-verify03/asset-source.json` then `diff -r` embedded assets and `diff` recorded source | exit 0; 30 assets identical; `asset-source.json` identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; registry SHA-256 `17eabe33…`, 26 top-level commands, matches recorded source |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files | `Cargo.lock` unchanged; only `[[test]] i14` added; no network/process API |
| Parity/ledger inspection | JSON/hash inspection | base 2.3.0/363 rows; overlay 2.4.1/71 rows with unique `surface_key`s; 2.3.0 registry SHA-256 `ae3d32b8…`/25 commands; 2.2.0 retained; 4 probes updated |
| Isolated oracle probes | `/tmp/opencode/i14-verify03/probe_editor.py`, `probe_editor2.py`, `probe_store.py` and raw CLI commands | Dynamically verified banner, root/status/diagnostic ordering, doctor shapes, editor forms, non-string keys, pointer agreement, extract warnings, rollback/warning tests and `!!null` residual |

## Coverage and unverified limits

- All round-1 V1–V8 and R-01–R13 corrections remain verified by the full suite and prior reports; this round rechecked the round-2 deltas and representative oracle behavior directly.
- Not executed/claimed: full differential harness (timed out previously after identity preflight, not claimed as pass), native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset retrieval, 2.5.x/2.6.x behavior. Windows-target compile/clippy is compile evidence only. Windows junction behavior remains platform-gated/unavailable locally.

## PDSA summary and lesson candidate

- **Plan**: Independently verify the corrected snapshot against the I14 contract, pinned 2.4.1 oracle literals/ordering, and every round-2 blocking fix; rerun all named gates and targeted oracle probes without editing project artifacts.
- **Do**: Ran fmt/diff-check/clippy/Windows-target check/clippy/full tests/strict parity/`scripts/verify.sh`, asset+registry determinism, source/dependency scans, and isolated oracle comparison probes covering banners, root/error/status JSON order, doctor health, editor shapes, non-string keys, pointer tolerance, warnings and extraction safety.
- **Study**: All round-2 blocking findings are fixed with effective evidence; 753 tests and all gates pass. Remaining differences are fail-closed/edge shape limits (explicit `!!null`, nested indentless/field-order block editing), a tautological portion of semantic verification for replaced settings, and expected coverage/platform limits; no blocking deviation found.
- **Act**: Read-only verifier; report PASS WITH NOTES and these non-blocking observations to the orchestrator/implementer. No source, test, contract, `run.json` or `events.jsonl` edits were made.

**Lesson candidate (English, for orchestrator to record)**: Context: round-2 verifier/reviewer findings were fixed selectively in a config editor and YAML-null reader. Evidence: `cargo test` (753), fmt/clippy/Windows-target/verify, parity and asset/registry determinism all pass; direct oracle probes confirm the claimed top-level indentless/multi-line-flow/comment/uppercase-null fixes, while `presets: !!null` still fails because `presets.rs:500` tests `is_null_node` without unwrapping a tag even though `preset_edit.rs:614` lists `!!null`, and `use`-before-`path` / nested indentless `use` block shapes fail closed because `append_to_use` only scans `use:`-prefixed lines and stops on equal-indent child sequences. Cause (high confidence): fixes matched the exact repro strings/line heuristics rather than one parsed-node predicate/span model shared by reader and editor. Correction/result: no blocking behavior change required now; fail-closed paths preserve files with pinned diagnostics. Prevention: add table-driven oracle-differential cases for YAML tag/comment/field-order/nested-indentless shapes and derive detection from parsed nodes rather than literal text patterns. Limits: local Linux oracle probes and structural/behavior tests; no native Windows/macOS, CI or full differential harness.

## Tested snapshot

- Source snapshot verified: `1370f0daec64d7bf55174b7434a68178357279c2bb145a32c8bb1ffb9b8f6330`.
- Change-scope hash: `2cd904c06aff46f6dc8987fd10a86a177bd0811020ad58c7fa0c8dbfee3b625b`.
- Whole snapshot verified: `1863098dcc8946dac8cafe510d1bd99e4e66c0e77c98f2eee8a672b534de15e3`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
