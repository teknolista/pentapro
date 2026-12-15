# I14 verification report — `i14-verify-07`

- Run: `engine-i14-presets-store`, record version 14 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-07` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-07-request` / `e-i14-verify-07-dispatched` in `events.jsonl`). Orchestrator completion capture is pending.
- Input source snapshot: `70b268e0c6a4c6d670c2027f7b85c87bdc87e3ca6288068832a747e16675b0ca`.
- Change-scope hash: `465cc970499d07004d74dc6b6e9abe7c123136bc03e534e32c929dc1befc029c`.
- Whole snapshot: `293b8f87f67d5bc9f0d8b0ffa4a3b24d6fef3fe6610bccd41c8877a1adcb61a5`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (round-6 corrections) and prior verification reports `verify-i14-01.md`..`verify-i14-06.md`.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was added. Probe fixtures/logs are under `/tmp/opencode/i14-verify07/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before the checks and again after the probes.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` was absent at start (environment cleanup). The pinned 2.4.1 oracle was reconstructed read-only under `/tmp/opencode/i14-verify07/oracle-src` from commit `288182470c89874d098609396b98ce129ff4d4ab` and built with the pinned toolchain; independently computed `dist_tree_sha256` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` matches the recorded identity (`upstream_cli_sha256 ca136f0e…`, `lock_sha256 1b609820…`, Node `v26.15.0`). All oracle comparisons below used this identity-verified reconstruction.

## Verdict

**PASS WITH NOTES** — V6-01 is fixed and independently verified: tagged/anchored root flow metadata (with or without document headers/comments, including single-line and no-header forms) fails closed with `preset_edit_failed` before writes, while valid block root mappings ending in flow values are not falsely rejected and match the pinned oracle. The added coverage tests assert effects, R5-01/R5-02/R5-03/N5-04 and prior-round behavior remain verified, and all named gates pass. No blocking findings remain; non-blocking coverage/precision notes are recorded below.

## Blocking findings

None.

## V6-01 independently verified

- **Source**: `src/compat/preset_edit.rs:68-89` (`root_is_flow_mapping` recurses through `Tagged` and checks the parsed root `Mapping` span start byte `{` or span end byte `}`); used by `validate_editable`/`validate_edited` (`:91-122`), consumed by targeted edits and metadata rewrite. The end-delimiter check catches decorated flow mappings whose span start is a tag/anchor rather than `{`.
- **Independent engine-vs-oracle probes** (`/tmp/opencode/i14-verify07/compare.py` and `compare2.py`, engine `target/debug/pentapro compat openspec ...` vs `node /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js`):
  - Metadata flow shapes (28 cases): plain header; `!!map`, `!custom`, `&a`, `!!map &a`, `&a !!map` with header and without header; leading comment/trailing comment; document end `...`; CRLF; BOM; tag/tag-comment on a separate line; comment between tag and `{`; `--- !!map {...}`; single-line tagged/custom/anchored/tag-anchor; `%YAML` directive + tag; and no-newline variants. Engine and oracle agree: exit 1, `Error: Couldn't edit <metadata>/.openspec.yaml automatically.` with `Fix: Edit it by hand.`, metadata and config bytes unchanged, no preset folder created. (Oracle additionally prints a Node `[TAG_RESOLVE_FAILED] YAMLWarning` on stderr for unresolved `!custom`; exit/error lines/effects match — runtime warning artifact, not a contract literal.)
  - Empty flow metadata with no `schema` field (`{}`, `!!map {}`) matches the oracle: exit 0, metadata untouched, config/preset written; no metadata edit is attempted because the change is not schema-matched.
  - Config flow shapes for `preset add` (13 cases, including tagged/anchored no-header/single-line/comment/`...`/CRLF/BOM and `!!map {}`): engine and oracle agree on exit 1 `Couldn't edit <config>/config.yaml automatically.` / `Edit it by hand.` with config unchanged and no preset link written.
- **Valid block root mappings ending in flow values are not falsely rejected** (engine-vs-oracle matrices: 15 block config extracts, 9 block metadata extracts, plus `preset add`/extract edge shapes):
  - Multi-line and inline flow mapping/sequence values at the end of a block root (`rules: { proposal: [rule] }`, `context: [a, b]`), with and without trailing newline, trailing comment, CRLF, BOM, document end `...`, quoted brace scalars, and block scalars containing `}` or `#notcomment`.
  - Engine exit 0; config, metadata, preset folder and preset bytes match the oracle exactly; no span-end false rejection observed. Empty flow values at EOF (`extra: {}`, `rules: {}`) also match oracle success.
- **Tests**: `preset_extract_fails_closed_on_header_flow_metadata` (`test/i14.rs:4284-4348`) asserts exit 1, both error strings, exact unchanged metadata/config bytes and absent folder for plain/comment/directive/same-line headers plus the tagged/custom/anchored/tag-anchor/anchor-tag and tagged-single-line cases. The repository test does not include multi-line no-header tagged/anchored or trailing-comment/BOM/CRLF/comment-between variants (independently verified above) — non-blocking note N7-01.

## Coverage additions and prior-round regressions

- **Lifecycle `#` block-scalar CRLF**: test `preset_extract_preserves_hash_lines_inside_moved_block_scalars` (`test/i14.rs:4163-4207`) now loops `lf`/`crlf` for lifecycle instructions ending `# end of build`, asserting exit 0, no leftover config `lifecycle:`/hash line, `context: keep` retained with matching newline, and exact preset lines (`instructions: |`, indented `# end of build`). Independent oracle compare (`r501-lifecycle-hash-lf/crlf`) produced identical config/preset bytes and exit 0.
- **Schema-default/lifecycle precedence over symlinked target**: `preset_extract_symlink_preflight_preserves_pinned_error_precedence` (`test/i14.rs:3910-4007`) now asserts the linked-name, project-settings, `schema: missing-default` and invalid-lifecycle cases against a symlinked target `presets` directory: exit 1, expected pinned error prefix, absence of `not a regular folder`, config unchanged, outside target empty. Independent oracle compare (`n504-symlink-invalid-schema`, `n504-symlink-invalid-lifecycle`) produced the exact pinned full diagnostics (`Can't use the project's default schema: Schema 'missing-default' not found...`; `The project's lifecycle actions aren't valid: Unknown key(s)...`) with no changed files and no folder.
- **R5-01/R5-02/R5-03 and prior surfaces**: full suite (63 `test/i14.rs` tests, 765 total) passes; independent probes for rules block-scalar `#` lines (LF/CRLF) matched oracle exactly; bare-dash add/extract (LF/CRLF) exits 0, extends `use: [one, two]`/`[one, mine]` in place preserving first-default order and single path/item (engine preserves the input bare-dash formatting while oracle normalizes it to inline `- path:`, as previously disclosed). Disclosed residual limits in `implementation-evidence.md:114-117` remain unchanged/not re-probed.

## Non-blocking findings / observations

### N7-01 — Repository test matrix omits some no-header/comment/decorated-flow metadata variants

- **Location**: `test/i14.rs:4284-4348`.
- **Observed**: tests cover header-tagged/anchored and single-line shapes; independent probes confirm behavior for multi-line no-header `!!map`/`!custom`/`&a`/tag-anchor/anchor-tag, trailing `}` comments, CRLF/BOM, and comment between tag and `{`. Adding these rows to the table-driven test would prevent regression; no behavior gap found.

### N7-02 — Symlink-precedence test checks prefixes rather than exact pinned literals

- **Location**: `test/i14.rs:3956-4000`.
- **Observed**: the new schema/lifecycle precedence cases assert expected prefixes and absence of the symlink error rather than the full `Error: ...`/`Fix: ...` lines; independent oracle probes matched the full pinned text exactly. `implementation-evidence.md:112` wording ("pinned error text") is acceptable but slightly broader than the assertions; exact-literal assertions would be stronger. No behavior gap found.

### N7-03 — Designated oracle path absent in this environment

- **Observation**: `/tmp/opencode/openspec-2.4.1` was not present at invocation; reconstruction at `/tmp/opencode/i14-verify07/oracle-src` reproduced the recorded `dist_tree_sha256` exactly before probes. No repository artifact was missing, and no probe result depends on an unverified oracle build.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target tests check | `cargo check --locked --tests --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 765 passed / 0 failed across bin (225) + 23 integration targets (540), including `test/i14.rs` 63 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python suites 237 with 1 skipped, Node 27+4, whitespace) |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/i14-verify07/oracle-src --out src/compat/completion/assets/command-registry.json --check` | exit 0; matches recorded 2.4.1 oracle module |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify07/assets --record /tmp/opencode/i14-verify07/asset-source.json` + `diff -r`/`diff` | exit 0; 30 assets and `asset-source.json` identical |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; no network/process API in runtime code (only `std::process::id()` in unit-test temp names); URL text in preset validation is local grammar only |
| Snapshot hashes | `sha256sum` of parity registry snapshots | 2.3.0 `ae3d32b8…`, 2.2.0 `c58d3c5e…` as recorded |
| Oracle reconstruction identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; tree hash of `dist`; CLI/lock hashes | HEAD `28818247…`; `dist_tree_sha256 616a102b…`; CLI `ca136f0e…`; lock `1b609820…`; clean status |
| Scope control | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=70b268e0…`, `change=465cc970…`, `all=293b8f87…`, HEAD `192305cf…` before/after probes |
| Isolated engine-vs-oracle probes | `/tmp/opencode/i14-verify07/{probe.py,compare.py,compare2.py}` using `target/debug/pentapro compat openspec ...` vs reconstructed pinned oracle | V6-01 metadata/config flow shapes (with/without headers/comments/tags/anchors/single-line/CRLF/BOM/EOF), valid block-root-ending-in-flow positive controls, lifecycle `#` block-scalar LF/CRLF, bare-dash add/extract, schema/lifecycle symlink precedence; all engine/oracle exit codes, changed files and folder effects matched (aside from disclosed bare-dash formatting and Node `!custom` stderr warning) |

## Coverage and unverified limits

- Full differential harness was not rerun (historically timed out; not claimed as passed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset retrieval and 2.5.x behavior were not executed/claimed; Windows-target compile/clippy is compile evidence only.
- Prior-round regression coverage relies on the full passing 765-test suite plus focused probes above; not every previously disclosed residual limit (`presets: !!null`, multi-line empty flow parse, nested indentless `use` edits, explicit `?` keys, trailing comment placement, etc.) was re-probed.
- No source, test, contract, run-record or events changes were made.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `70b268e0…`/`465cc970…`/`293b8f87…` against the I14 contract and pinned 2.4.1 oracle, focusing on V6-01 fail-closed flow roots versus valid block roots, new coverage tests/evidence, and prior-round regressions; rerun all named gates without editing project artifacts.
- **Do**: Reconstructed the missing pinned oracle and verified its recorded `dist_tree_sha256`; ran diff/fmt, Linux and Windows-target check/clippy, full 765-test suite, strict parity, `scripts/verify.sh`, registry/asset determinism and dependency/scope scans; read current `preset_edit.rs`, new tests and round-6 evidence; ran independent engine-vs-oracle matrices for decorated flow metadata/config, positive block-ending-flow shapes, lifecycle hash CRLF, bare-dash items and symlink precedence.
- **Study**: V6-01 is fixed by the span-start-or-end detection; all decorated/tagged/anchored flow roots fail closed identically to the oracle and valid block mappings ending in flow values (including EOF/no-EOL/comments/CRLF/BOM) are accepted identically. New tests assert exit codes, errors, unchanged bytes and absent folders; coverage notes N7-01/N7-02 are non-blocking. All gates pass. Reused lesson LL-010/LL-011 (verify parser semantics with isolated pinned-oracle fixtures, including positive controls) directly guided the block-ending-flow matrix.
- **Act**: Read-only verifier; report PASS WITH NOTES to orchestrator/implementer.

**Lesson candidate (English, for orchestrator to record):** Context: round-6 fixed a tagged/anchored root flow mapping bypass by also checking the parsed root mapping span end delimiter in `preset_edit.rs`. Evidence: independent probes on snapshot `70b268e0…` show all decorated/anchored flow roots with/without headers/comments/CRLF/BOM fail closed with oracle-identical exit/error/unchanged bytes, while positive block root mappings ending in flow maps/sequences (inline, multi-line, no trailing newline, trailing comments, BOM/CRLF, empty flow values) are accepted with oracle-identical bytes; the designated oracle path was absent, so the pinned commit was rebuilt and its recorded `dist_tree_sha256 616a102b…` verified before probes. Cause (high confidence): checking both start and end delimiters catches decorated flow roots without matching block roots whose last child is flow, provided span-end semantics are tested on EOF/comment/CRLF variants. Prevention: when adding span/delimiter heuristics, pair negative decorated cases with positive block-root-ending-in-flow controls at EOF/comments/BOM/CRLF, and if a pinned oracle path is missing, reconstruct from the pinned commit and assert the recorded tree hash before comparing. Limits: local Linux deterministic probes against reconstructed OpenSpec 2.4.1; no native Windows/macOS runtime, CI, full differential harness or host/model trials.

## Tested snapshot

- Source snapshot verified: `70b268e0c6a4c6d670c2027f7b85c87bdc87e3ca6288068832a747e16675b0ca`.
- Change-scope hash: `465cc970499d07004d74dc6b6e9abe7c123136bc03e534e32c929dc1befc029c`.
- Whole snapshot verified: `293b8f87f67d5bc9f0d8b0ffa4a3b24d6fef3fe6610bccd41c8877a1adcb61a5`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
