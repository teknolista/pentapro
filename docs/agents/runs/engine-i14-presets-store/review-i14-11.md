# Independent code review — I14-T11 round 11 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 20 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Reviewer role: `factory-reviewer` (independent, read-only except this report).
- Invocation: `i14-review-11` (dispatch request/dispatched events present in `events.jsonl`; host completion capture pending, orchestrator owns run/event records).
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before adding this report):
  - Input source snapshot: `1ae999a03e341c91e5729ac6969778e47dccf276b935051d1b2cc898e90cb454`
  - Change-scope hash: `eaeec18562a77ae8c68a661b53cb12e070143b59d223479d680f955cf5b380d4`
  - Whole snapshot: `328f96c8d9531465d13f450fccc6be268d9d4eec9856d4fcecb53c163be0369d`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux `6.8.0-155-generic x86_64`; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML used for independent parsed-value checks. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Scope: current uncommitted diff/new files, especially `src/compat/preset_edit.rs`, `src/compat/presets.rs`, `src/compat/preset_cmd.rs`, `test/i14.rs:2355-5065`, `implementation-evidence.md` consolidated correction batch (`:135-152`) and `proof.md:73`. Prior reports (`review-i14-09.md`, `verify-i14-10.md`) were context only; current code/tests were independently inspected and exercised. Probe fixtures/logs are under `/tmp/opencode/review11/`; no source, test, contract, `run.json` or `events.jsonl` files were modified; only this report was added.
- Oracle availability: designated `/tmp/opencode/openspec-2.4.1` was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab` and `dist_tree_sha256` `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` match the recorded 2.4.1 identity. It was used read-only for exact-byte/error/capture comparisons.

## Verdict

**FAIL** — B10-01 (mapping key indent/list extension) is fixed and independently verified across quoted/tagged/bare-dash/0-indent/multiple-space/block/indentless add and extract cross-products. The tested B10-02 header/DOM cases and B10-03 writable non-default directory/rollback modes also pass, and all named gates pass. Three blocking defects remain on this snapshot: explicit-null BadValue detection still falsely accepts malformed `presets` values via an indented/block-scalar decoy line; `file_start_len` still diverges from pinned `FILE_START` on valid non-header multi-blank/trailing-space inputs and a tab after `---`; and preserving read-only directory modes makes rollback cleanup fail, leaving new copies and reporting `preset_extract_incomplete` where clean rollback/`Nothing was changed` is expected.

## Blocking findings

### B11-01 — `presets: !!null` line-scanning fallback falsely accepts malformed `BadValue` presets values with nested/block-scalar decoy lines

- **Location**: `src/compat/presets.rs:440-453` (`presets_is_explicit_null`), used at `:515-517` for any top-level `YamlOwned::BadValue`.
- **Expected reference**: `product.md:14` (I14-R2) and `project.md:30-32`: malformed `presets` values must fail `preset_link_invalid` (`presets in <file> must be a list.`); BOM-first `!!null` support must treat only the actual top-level `presets` value as explicit null. `proof.md:24,31` negative link/config matrix.
- **Observed defect**: `presets_is_explicit_null` scans every line of the file (after stripping a leading BOM and whitespace), matches `line[..colon].trim() == "presets"`, and accepts `!!null` with no check that the line is a top-level key/value outside block scalars or nested mappings. It is called whenever the parsed top-level `presets` node is `BadValue`, which saphyr produces for failing core-schema tags such as `!!int foo`, `!!bool nope`, and `!!float nope`. Any decoy line containing `presets: !!null` (for example a `context: |` block-scalar line or a nested `note:\n  presets: !!null` mapping) causes the malformed top-level value to be accepted as an empty preset list.
- **Minimal reproduction**: `openspec/config.yaml`:
  ```yaml
  schema: spec-driven
  context: |
    presets: !!null
  presets: !!int foo
  ```
  - `target/debug/pentapro compat openspec list --json`: engine **exit 0** with a healthy `root`; identity-verified oracle 2.4.1 exits 1 with `preset_link_invalid` message `presets in <file> must be a list.` (`target: config.presets`).
  - `target/debug/pentapro compat openspec new change demo --json`: engine **exit 0** and writes `openspec/changes/demo/.openspec.yaml` with `schema: spec-driven` instead of failing preset preparation.
  - Same false accept with BOM-prefixed config (`\ufeffschema...`) and nested-map/decoy variants; `presets: !!int foo` without a decoy line is rejected, confirming the line-scan is the cause.
  - Repro artifacts: `/tmp/opencode/review11/final/null-e` and `/tmp/opencode/review11/final/null-o`; broader cases `/tmp/opencode/review11/cases/nullbad-*` and `/tmp/opencode/review11/probe.log`.
- **Test gap**: `test/i14.rs:2948-3004` covers the valid BOM-first `presets: !!null` shape and non-null malformed values, but not a `BadValue` value paired with a nested/block-scalar `presets: !!null` line. `implementation-evidence.md:143` claims explicit-null detection fixed, but the fallback is not top-level-aware.
- **Minimal correction direction**: derive explicit-null acceptance from a top-level parsed/span-aware check of the `presets` key and its scalar value (accept only actual top-level `presets: !!null`, optionally with comment/CRLF/case), not a whole-file line scan; reject other `BadValue` nodes. Add decoy-block-scalar, nested-mapping, BOM, comment/case/CRLF, and malformed non-null tests.

### B11-02 — `file_start_len` still diverges from pinned `FILE_START` on valid non-header and tab-header inputs

- **Location**: `src/compat/preset_edit.rs:482-556` (`file_start_len`); header marker test at `:496`, no-header fallback at `:538-555`.
- **Expected reference**: 2.4.1 `dist/core/presets/edit-yaml.js:97` `FILE_START` (`^\uFEFF?(?:(?:(?:[ \t]*#.*|%.*|[ \t]*)\r?\n)*---(?!\S).*(?:\r?\n|$))?(?:(?:[ \t]*#.*\r?\n)+(?:[ \t]*\r?\n)+)?`). Contract `project.md:9,97` / I14-D-05 and `oracle-matrix.md` I14-PRESET-12 require preserving unrelated bytes/comments/line endings; `implementation-evidence.md:141` says the function mirrors the pinned `FILE_START` header rule with exact-oracle tests.
- **Observed defects** (all with `preset add one ./collections/base`, no pre-existing `presets` setting; engine bytes vs identity-verified oracle bytes):
  1. **No-header leading comment + multiple blank lines**:
     - Input `# c\n\n\nschema: spec-driven\n`
     - Engine: `# c\n\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n` (loses one blank line)
     - Oracle: `# c\n\n\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n`
     - Same divergence for 3+ blanks, CRLF, whitespace-only blank lines, BOM+comment+multi-blank, and multiple comment lines. The fallback loop returns after the first blank line (`:547-550`) instead of consuming the regex's `(?:blank)+\n` run.
  2. **Trailing whitespace-only line after comment**:
     - Input `# c\n\n   ` -> engine output ends `...use: [one]\n` and drops the trailing `   ` bytes; oracle preserves `...\n\n   `. Input `# c\n   ` (comment + whitespace line without final newline) makes engine exit 1 `preset_edit_failed`, while oracle exits 0 and inserts the preset before the comment. The fallback treats a whitespace-only line without a terminating newline as a blank line (`line.trim()` empty), unlike `[ \t]*\r?\n`.
  3. **Tab after document marker before inline comment**:
     - Input `---\t# doc\nschema: spec-driven\n`
     - Engine: exit 1 `Couldn't edit ... automatically.` / `Edit it by hand.`, bytes unchanged.
     - Oracle: exit 0, output `---\t# doc\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n`.
     - Same under CRLF. Header marker check at `:496` only accepts `"---"` or `"--- "`; the regex `---(?!\S).*` accepts any whitespace separation after `---`.
  - The six repository rows (`test/i14.rs:4759-4816`) and additionally tested BOM/CRLF/directive/single-blank-header shapes pass; the defects are the remaining `FILE_START` cases.
  - Repro artifacts: `/tmp/opencode/review11/final/hdr-*`, `/tmp/opencode/review11/header_edge/*`, `/tmp/opencode/review11/probe.log`.
- **Minimal correction direction**: model the regex explicitly in `file_start_len` for the no-header fallback (consume one or more newline-terminated comment lines followed by one or more newline-terminated blank lines, preserving trailing whitespace after the match), require newline termination for comment/blank consumption, and accept `---` followed by any `(?!\S)` whitespace/tab/EOF boundary. Add exact-byte oracle tests for the no-header multi-blank/whitespace and `---\t` shapes.

### B11-03 — Preserved read-only directory modes block rollback cleanup and leave new copies with `preset_extract_incomplete`

- **Location**: `src/compat/preset_cmd.rs:515-531` (`copy_folder` sets destination directory permissions to source modes after copying), `:494-500` (`remove_dir_force`), rollback/final steps `:836-840` (schema-copy undo removes new schema dir) and `:894-902` (final project-schema removal + undo copy), `run_extract` `:943-991`. Tests only use owner-writable directories (`test/i14.rs:2821-2912` uses 0750/0700; `:5018-5065` success uses 0750/0700/0640).
- **Expected reference**: `product.md:18` (I14-R6), `project.md:112`, `proof.md:33` (failure injection at each write restores original tree/bytes/modes; failed rollback reports `preset_extract_incomplete` and keeps copies only when undo actually fails), and `oracle-matrix.md` I14-PRESET-17. Mode preservation must not prevent undo cleanup of directories this run created/copied; a clean failure should report `preset_extract_failed` / `Nothing was changed.` and remove the new output folders/copies as the oracle does.
- **Observed defect**: when a copied project schema directory (or nested `templates` directory) is read-only, e.g. `openspec/schemas/custom` mode `0555` with `templates` mode `0700` and files, `copy_folder` mirrors `0555` onto `<out>/schemas/custom`. The step undo then calls `remove_dir_force` on the new copy; `remove_dir_all` cannot unlink children from the read-only copied directory, so undo fails and `preset_extract_incomplete` is reported. The new copy remains under the output folder even though the project tree was unchanged.
  - **Injected preset-write failure** (`out/presets` mode `0555`, schema source `custom` mode `0555`): engine exit 1 with `Couldn't create the preset: Permission denied (os error 13). Then couldn't put everything back: Permission denied (os error 13). Fix: Undo the rest by hand...` and leaves `out/schemas/custom` (0555/0700); oracle exit 1 with `Couldn't create the preset: EACCES... Nothing was changed.` and removes the copied schema (only pre-existing `out/presets` remains).
  - **Final project-schema removal failure** (writable `out`, schema source mode `0555`): engine exit 1 `preset_extract_incomplete` and keeps `out/schemas/custom` (out exists); oracle exit 1 `Couldn't create the preset: EACCES, Permission denied: '.../openspec/schemas/custom'. Nothing was changed.` and `out` is absent.
  - Nested read-only directory (`custom` 0750, `templates` 0555 with files) reproduces the same incomplete/leftover behavior on preset-write failure. Pre-existing project prompt `Fix: Undo the rest by hand. Check ... out and the project's openspec folder.` is emitted even though the project tree is intact.
  - Repro artifacts: `/tmp/opencode/review11/final/mode-e`, `/tmp/opencode/review11/final/mode-e2`, `/tmp/opencode/review11/engine_modes/*`; oracle comparison `/tmp/opencode/review11/oracle_modes/*`.
- **Minimal correction direction**: make undo cleanup of newly created/copied schema directories permission-aware (e.g. restore owner write/execute on copied directories before removal, or preserve source modes only for final retained copies while using a writable cleanup path), and add injected-failure tests with read-only schema root/nested directories asserting clean removal and `preset_extract_failed` (no kept copy) or documented incomplete behavior only if genuinely unavoidable.

## Non-blocking notes

### N11-01 — Metadata inline comment on a continuation scalar value is still dropped; evidence wording overclaims comment preservation

- **Location**: `src/compat/preset_edit.rs:778-798` (`replace_setting_scalar` collects only comment-only continuation lines starting with `#`; replacement drops the scalar continuation line and its inline comment).
- **Observed**: metadata
  ```yaml
  schema: # note
    spec-driven # value note
  created: 2026-01-01
  ```
  becomes `preset: mine # note\ncreated: 2026-01-01\n` (engine), dropping `# value note`; for `schema:\n  # about\n  spec-driven # value note\n` it becomes `  # about\npreset: mine\n`, also dropping `# value note`. The identity-verified oracle preserves the comment in block form (`preset:\n  # note\n  mine # value note\n` / `preset:\n  # about\n  mine # value note\n`). `schema:\n  spec-driven\n  # trailing\n` retains `# trailing` but moves it to `preset: mine\n  # trailing\n` (oracle inlines it). Status remains valid and `preset` field is correct.
- **Classification**: low, earlier-round metadata-comment residual class; comment-only inline/between-key shapes from `test/i14.rs:4819-4884` pass. However `implementation-evidence.md:152` says metadata comment formatting can differ "while preserving comments/status", which is inaccurate for inline comments on the continuation value line. Fix or explicitly document this remaining comment loss; add a test if preserving it is required.

### N11-02 — Evidence/test coverage notes for the fixes above

- `implementation-evidence.md:141` ("mirrors the pinned `FILE_START` header rule") and `:152` (limits) do not mention B11-02's no-header multi-blank/trailing-whitespace and `---\t` divergences; `test/i14.rs:4759-4816` covers six header shapes but no non-header multiple-blank/whitespace rows.
- `implementation-evidence.md:143`/`proof.md:73` do not mention B11-01's `BadValue` decoy false accept; `test/i14.rs:2948-3004` lacks a decoy-line negative test.
- `implementation-evidence.md:142`/`proof.md:73` claim directory-mode preservation and rollback restoration without documenting B11-03's read-only copied-directory cleanup failure; tests use only writable non-default modes.
- B10-01 cross-product coverage in `test/i14.rs:4887-5016` exercises main shapes; independent probes additionally verified bare-dash, 0-indent, multiple-space, quoted/tagged block-child, child-comment, multi-name and other-entry-first add/extract shapes (all passed semantics/path/use order/`list --json`). Repository tests do not cover every one of those variants, but no behavioral defect was found there.

## Verified fixes and prior items (executed this round)

- **B10-01 fixed**: `append_to_use` uses `mapping_key_indent` (`src/compat/preset_edit.rs:277-292,1047-1075`), so `  - use:` yields key indent 4; loop breaks at sibling `path:` indent 4 and extends indented/indentless children in place. Independent add/extract probes (`/tmp/opencode/review11/probe.py`, `probe_use_extract.py`) passed quoted double/single, `!!str use`, `- use:` before `path` with block and indentless children, path-before block/indentless, 0-indent entries, multiple spaces after dash, bare-dash entries, comments on/inside lists, multiple new names, and other-entry-first ordering; no path corruption, single path/link, expected use order, `list --json` success. Exact round-10 corruption shape now produces valid `use: [one, two]`/`[one, mine]` and intact path.
- **B10-02 named cases fixed**: header `---\n# c\n\n`, `---\n# c\n`, `---\n\n# c\n`, two-comment no-blank, `# top\n---\n# c\n\n`, `---\n\n# c\n\n`, BOM/CRLF, directives, trailing-comment header, and single-blank no-header rows match oracle exact bytes. Remaining cases are B11-02.
- **B10-03 writable modes verified**: successful schema copy preserves source root/nested directory and file modes (0750/0700/0640) and removes original project schema; rollback after final-removal failure with non-default modes restores exact tree/bytes/modes and removes output folder (`/tmp/opencode/review11/probe.py`; repository tests `:2821-2912,5018-5065` pass). Read-only source/nested directory cleanup is B11-03.
- **BOM-first `!!null` valid variants pass**: `\ufeffpresets: !!null`, uppercase/comment/CRLF, later-line null, and `presets : !!null` with add/extract preserve BOM/comment/CRLF and link entry; malformed non-null values (`"oops"`, `123`, map, unclosed flow, `!!str null`, custom tags, alias, scalar list, duplicate, nested/block decoys without BadValue trigger) reject unchanged. BadValue decoy false accept is B11-01.
- **N9-01/N9-02/N9-03 and prior**: canonical moved warning order on reversed config matches oracle exact literal (`rules, operations, lifecycle`); reversed/empty LF+CRLF rows present in `test/i14.rs:4480-4614`; flow-at-EOF rows include parsed `rules` equality and `# tail` retention (`:4600-4678`); prior round-9 88/88 probe cases pass; metadata annotation fail-closed, flow/header-flow fail-closed, symlink/rollback/preparation tests pass in suite.
- **Gates on this snapshot**:
  - `cargo fmt --all --check` exit 0; `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; Windows-target `cargo check` and clippy exit 0.
  - `cargo test --locked --quiet`: 24 result blocks, **772 passed / 0 failed**, including **70** `test/i14.rs` tests; matches `implementation-evidence.md:22`.
  - `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet`: 5 passed, exit 0.
  - `bash scripts/verify.sh`: exit 0 (Python 237 tests with 1 skip; 14/26/15 suites; Node 27+4; collection/whitespace checks).
  - `git diff --check`: exit 0; `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; new preset/store runtime files contain no network/process API (only `std::process::id()` in unit-test temp names and test harness `Command::new(env!("CARGO_BIN_EXE_pentapro"))`).
  - Determinism against identity-verified oracle reconstruction: captured 30 assets `diff -r` identical to `src/compat/integrations/assets` and `asset-source.json` `cmp` identical; completion registry regenerated `cmp` identical.
  - Scope reproduction via `run_state.py --project . --run-id engine-i14-presets-store scope` matched assigned source/change/whole-snapshot/HEAD before probes and before writing this report.

## Coverage and unverified limits

- Designated `/tmp/opencode/openspec-2.4.1` absent; identity-verified `/tmp/opencode/i14-verify07/oracle-src` used read-only for exact-byte/error/hash comparisons.
- Full differential harness was not rerun (historical 120 s timeout; no full-differential pass claimed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only.
- Probe artifacts are under `/tmp/opencode/review11/` (`probe.py`, `probe_use_extract.py`, `probe.log`, `probe_use_extract.log`, `final/`, `cases/`, `engine_modes/`, `oracle_modes/`). No source/test/contract/run/event changes were made by this review.

## PDSA summary and lesson candidate

- **Plan**: Independently review snapshot `1ae999a0…` / `eaeec185…` / `328f96c8…` (record v20) after B10-01..B10-03 and BOM `!!null` corrections, concentrating on mapping key indent/use extension cross-products, `file_start_len` vs oracle `FILE_START` (including non-header/BOM/CRLF/comments/blanks/directives), directory mode preservation/rollback cleanup/read-only paths, explicit-null BadValue safety, metadata comments, warning/flow fixes, evidence/proof accuracy, and all named gates without editing project artifacts.
- **Do**: Inspected current `preset_edit.rs`, `presets.rs`, `preset_cmd.rs`, `test/i14.rs`, `implementation-evidence.md`, `proof.md`, contracts and oracle sources; ran scope, diff/fmt/build/Linux+Windows-target clippy/check, full 772-test suite (70 I14), strict parity, `scripts/verify.sh`, dependency/source scans, asset/registry determinism, round-9 88-case probe, round-10 probe and independent 145+21-case probes plus focused exact-byte/oracle/read-only-mode reproductions.
- **Study**: B10-01 and named B10-02/B10-03 writable cases are fixed; gates/counts/evidence match. Found remaining blocking B11-01 (BadValue decoy false accept), B11-02 (`file_start_len` non-header multi-blank/trailing-space and `---\t` divergences), and B11-03 (read-only copied dirs break undo cleanup/incomplete error); metadata inline value-comment loss is a non-blocking note with evidence-wording correction.
- **Act**: Read-only reviewer; report FAIL with minimal reproductions and correction directions to orchestrator/implementer for a fresh corrected snapshot and round; no source/test/contract/run/event edits.

**Lesson candidate (English, for orchestrator to record):** Context: round-11 review of snapshot `1ae999a0…` / `eaeec185…` / `328f96c8…` after the consolidated preset-edit batch. Evidence: (1) `presets_is_explicit_null` (`presets.rs:440-453`) scanned every line after trimming BOM/whitespace and accepted any `BadValue` top-level `presets` node when a nested/block-scalar line contained `presets: !!null`; `list --json` exited 0 and `new change` created a schema change for `presets: !!int foo` with a `context: |` decoy, while oracle returned `preset_link_invalid`. (2) `file_start_len` (`preset_edit.rs:482-556`) returned after the first blank in the no-header fallback and did not require newline termination, losing blank lines/trailing spaces relative to oracle `FILE_START` (`edit-yaml.js:97`), and rejected valid `---\t# doc` headers because it only matched `"--- "`; exact-byte oracle comparisons exposed all three. (3) `copy_folder` (`preset_cmd.rs:515-531`) preserved read-only source directory modes on new copies, so rollback `remove_dir_all` failed, reporting `preset_extract_incomplete` and leaving `out/schemas/custom` where oracle cleanly reported `Nothing was changed` and removed the copy. Cause (high confidence): pattern/line approximations and mode preservation were tested on the happy-path variants but not on decoy-line negative inputs, full regex edge semantics (including non-header fallback), or self-cleanup of read-only copied trees. Correction/result: report FAIL with reproductions; fixes should use parsed/spanned top-level detection (not whole-file line scans), implement the full `FILE_START` semantics for header and no-header paths, and make undo cleanup permission-aware for copied read-only directories. Prevention: for any parser/fallback heuristic add adversarial decoy inputs inside block scalars/nested mappings and BOM/CRLF/comment variants; compare header/no-header byte edits against the pinned oracle regex across whitespace/termination matrices; whenever preserving permissions on created artifacts, add failure-injection tests whose source contains read-only directories/files to prove undo can remove what it created. Limits: local Linux deterministic engine/PyYAML and identity-verified oracle reconstruction probes; designated oracle path absent; no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `1ae999a03e341c91e5729ac6969778e47dccf276b935051d1b2cc898e90cb454`
- Change-scope hash: `eaeec18562a77ae8c68a661b53cb12e070143b59d223479d680f955cf5b380d4`
- Reviewed whole snapshot (before adding this report): `328f96c8d9531465d13f450fccc6be268d9d4eec9856d4fcecb53c163be0369d`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
