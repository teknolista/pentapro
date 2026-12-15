# I14 verification report — `i14-verify-10`

- Run: `engine-i14-presets-store`, record version 19 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-10` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-10-dispatched` in `events.jsonl`). Host completion capture is pending; only the orchestrator writes run/event records.
- Input source snapshot: `c885c206db028b7e85fc325e6495aa3aeec954d395b9dc355f47886072c9a39e`.
- Change-scope hash: `c39339e13219f08e852cbb7cfff230b6d9eb597c44735b3ca126a255db621b6d`.
- Whole snapshot: `527fba7870ff40147c846202239b7fbb26988d3dc65fdf82cdf26336e22194c1`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (consolidated correction batch, 2026-12-15), and prior reports `verify-i14-09.md`, `review-i14-09.md` as context; current source/tests were independently inspected and exercised.
- Environment (observed now): Linux `6.8.0-155-generic x86_64`; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML `6.0.1`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was written in the repository. Probe fixtures/logs are under `/tmp/opencode/i14-verify10/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and again before writing this report.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab` and `dist_tree_sha256` `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` match the recorded 2.4.1 identity. It was used read-only for edge comparisons, warning/header/metadata outputs, and deterministic asset/registry re-capture.

## Verdict

**FAIL** — N9-01, N9-02, N9-03, the metadata-comment/annotation matrix, required `presets: !!null` variants, single-feature quoted/tagged/use-before-path/indentless list edits, prior-round probes, and all named gates pass. However, `use:` before `path` combined with a block-sequence `use` child silently corrupts the link `path` on both `preset add` and `preset extract` (exit 0, broken config), the header-comment change still diverges from 2.4.1 exact bytes on valid comment shapes (and regresses the no-blank shape), and rollback/schema-copy does not restore non-default directory modes despite the strengthened tree comparison.

## Blocking findings

### B10-01 — `use:` before `path` with a block-sequence child silently corrupts `path` on add/extract (P1, blocking)

- **Location**: `src/compat/preset_edit.rs:939-1035` (`append_to_use`; block-sequence loop at `:1009-1030`). The loop compares line indentation to `use_indent = indent_width(&line)`. For `  - use:`, that is 2, while the sibling `path:` key is at indent 4. The loop never breaks at `path:`, advances `insert_at` past it, and inserts the new item at `child_indent` after `path:`. When `child_indent > indent_width(path line)`, the inserted `- name` line is parsed as a YAML plain-scalar continuation of `path`, silently changing its value. With an indentless child (`    - one` at indent 4), the resulting text fails semantic verification and returns `preset_edit_failed`. Both add and extract share `append_to_use`.
- **Contract / expected**: `implementation-evidence.md:145` claims `- use:` before `path` and indentless child block sequences extend while preserving raw keys, order, single path/link and list order; `product.md:16,18` (I14-R4/R6) require preserving unrelated config bytes and an executable link path. Oracle 2.4.1 accepts the valid input and produces (add):
  ```yaml
  schema: spec-driven
  presets:
    - use:
        - one
        - two
      path: ../collections/base
  ```
  and extract analogously with `- one` / `- mine` (oracle run exit 0; observed output).
- **Observed silent corruption (exit 0)**:
  - Minimal reproduction config (`openspec/config.yaml`):
    ```yaml
    schema: spec-driven
    presets:
      - use:
          - one
        path: ../collections/base
    ```
    with collection `collections/base/presets/{one,two}.yaml` (`schema: spec-driven`).
  - Command (cwd = project): `target/debug/pentapro compat openspec preset add two ./collections/base`
  - Engine: **exit 0**, stdout `Linked two from ...`; written config:
    ```yaml
    schema: spec-driven
    presets:
      - use:
          - one
        path: ../collections/base
          - two
    ```
    PyYAML parses `presets[0] == {'use': ['one'], 'path': '../collections/base - two'}`; `list --json` then exits 1 (`preset_link_invalid`/invalid collection path). `use` did not receive `two` and the path is corrupted.
  - Same corruption for `preset extract mine collections/base` (exit 0; preset written; config path becomes `../collections/base - mine`; `list --json` exit 1). Also observed with `"use":` and `!!str use:` before `path` with block children (same corruption).
  - Indentless variant (`  - use:\n    - one\n    path: ...`) exits 1 with `Error: Couldn't edit ... automatically. / Fix: Edit it by hand.` and leaves config unchanged (fail-closed, but valid input oracle accepts).
  - Reproduction artifacts: `/tmp/opencode/i14-verify10/final-repro/{add,extract}` and `/tmp/opencode/i14-verify10/extra2/`.
- **Test gap**: `test/i14.rs:4811-4868` covers `use-before-path` only with a flow list (`- use: [one]`) and `indentless-block-add` only with `path:` before `use:`; the cross-product `- use:` before `path` + block child is untested. Oracle comparison output for the valid combined shape is above.

### B10-02 — Header insertion placement does not match 2.4.1 exact bytes for valid comment-after-`---` shapes (criteria gap)

- **Location**: `src/compat/preset_edit.rs:465-499` (`file_start_len`, specifically `:485-499` skipping every blank/comment line after `---`). Oracle 2.4.1 `FILE_START` regex (`dist/core/presets/edit-yaml.js`) consumes after `---` only comment lines followed by at least one blank line; a lone comment before `schema:` is not part of the header and is left for the inserted text to move below `presets`, and a blank line before a comment is not skipped.
- **Expected / observed (engine vs oracle, `preset add one ./collections/base`)**: the repository's exact row `---\n# c\n\nschema: spec-driven\n` matches oracle byte-for-byte (`---\n# c\n\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n`), and the test at `test/i14.rs:4721-4741` passes. Other valid header shapes diverge:
  - Input `---\n# c\nschema: spec-driven\n`
    - Engine: `---\n# c\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n`
    - Oracle: `---\npresets:\n  - path: ../collections/base\n    use: [one]\n\n# c\nschema: spec-driven\n`
  - Input `---\n\n# c\nschema: spec-driven\n`
    - Engine: `---\n\n# c\npresets:\n  - path: ../collections/base\n    use: [one]\n\nschema: spec-driven\n`
    - Oracle: `---\npresets:\n  - path: ../collections/base\n    use: [one]\n\n# c\nschema: spec-driven\n`
  - Same divergence for `---\n# c1\n# c2\nschema`, `# top\n---\n# c\nschema`, `---\r\n# c\r\nschema`, and `---\n\n# c\n\nschema` (6 shapes observed in `/tmp/opencode/i14-verify10/probe_round10.py`).
  - The no-blank shape previously placed `presets` directly after `---` like oracle; the batch's blanket skip regressed that shape while fixing the blank-line shape. Output remains valid YAML with comments preserved, and the batch's literal test row matches oracle, but `implementation-evidence.md:142`'s claim that the change matches 2.4.1 placement is not true for general comment-after-`---` inputs and the requested oracle/expected exact-bytes check does not hold across header variants.

### B10-03 — Rollback/copy does not restore non-default directory modes despite directory-mode tree comparison (contract “modes” gap)

- **Location**: `src/compat/preset_edit.rs` unaffected; `src/compat/preset_cmd.rs:515-530` (`copy_folder` creates directories with `create_dir_all`/default umask and never copies directory permission bits; `fs::copy` preserves file modes). New helper `test/i14.rs:2365-2390` now records directory modes at `:2377-2379`, and rollback assertions use it, but repository tests create only default-mode directories so the new comparison does not exercise a non-default directory mode.
- **Contract / expected**: `proof.md:33` says failure injection at each write “restores original tree/bytes/modes”; the batch added directory modes to the tree helper, so directory modes are part of the compared tree. Oracle 2.4.1 `copyFolder` has the same directory-mode omission, but the repository proof/coverage now claims directory-mode comparison.
- **Observed**: project schema with nested `openspec/schemas/custom/templates` mode `0700`; make `openspec/schemas` `0555`, run `target/debug/pentapro compat openspec preset extract mine <out>` (exit 1, `Nothing was changed.`), restore parent mode. Tree comparison before/after shows `openspec/schemas/custom/templates/ 0o700 -> 0o775` (also oracle same). On successful extract, copied schema directories also reset source modes (`custom/` 0750→0775, `templates/` 0700→0775; template file mode 0640 was preserved). Repro: `/tmp/opencode/i14-verify10/extra/rollback-mode`, `/tmp/opencode/i14-verify10/cases/copy-dirmode-success`.
- **Minimal correction direction**: either preserve directory permission bits in `copy_folder` (on copy and rollback) and add a non-default directory-mode assertion/probe to rollback tests, or explicitly narrow contract/proof wording to file modes and document directory-mode behavior as a non-blocking limit.

## Non-blocking notes

- **N10-01 — Indentless `use` before `path` fails closed**: `  - use:\n    - one\n    path: ...` exits 1 with pinned `preset_edit_failed`, config unchanged; valid YAML accepted by oracle. This is the same `use_indent` loop issue as B10-01 (`preset_edit.rs:1010-1029`); fixing B10-01 should address it.
- **N10-02 — First-line BOM `presets: !!null` rejected**: `\ufeffpresets: !!null\nschema: spec-driven\n` fails `list`/`add` with `presets ... must be a list` (`presets_is_explicit_null` compares the raw first line including BOM at `presets.rs:440-459`). Required variants without BOM, with comment, uppercase tag and CRLF all pass; BOM-before-schema with `presets: !!null` on a later line passes. Minor edge/precision note only.
- **N10-03 — Metadata comment placement differs from oracle but preserves comments/status**: engine inline row yields `preset: mine # note\ncreated: ...` (LF/CRLF) and between-key row yields `  # about schema\npreset: mine\ncreated: ...`; oracle normalizes both to block form `preset:\n  # note\n  mine\n...` / `preset:\n  # about schema\n  mine\n...`. This matches the disclosed remaining limit (`implementation-evidence.md:147`); comments/status are valid and annotation fail-closed (anchor/alias/tag/custom-tag) is intact.
- **N10-04 — Evidence/proof counts and deterministic capture match current snapshot**: full suite observed 771 passed, 69 in `test/i14.rs` (24 targets, 0 failed); strict parity 5 passed; `scripts/verify.sh` exit 0; asset re-capture against identity-verified reconstruction produced identical 30 assets/asset-source.json and completion registry identical (`cmp` 0); `implementation-evidence.md:22,142-147` and `proof.md:14,73` counts/claims checked.
- **N10-05 — Inherited limits not re-probed**: full differential harness not run (historical timeout; no full-differential pass claimed); native Windows/macOS runtime, CI, host/model trials, and 2.5.x behavior not executed; Windows-target check/clippy is compile-only. Prior-round regression covered by 771-test suite plus rerun of `/tmp/opencode/i14-verify09/probe_round9.py` (88/88 expected cases passed, fail-closed residual rows unchanged/no folder).

## Verified items (executed this round)

- **N9-01**: `src/compat/preset_cmd.rs:903-908` computes `moved_settings` by filtering canonical `MOVED = ["rules","operations","lifecycle"]` while `:666-669` still collects spans in source order; `test/i14.rs:4694-4716` covers reversed config warning. Independent reversed-config probe: engine stderr `Warning: these changes no longer get the project's rules, operations, lifecycle: other`; oracle same literal. Normal order probe also matches.
- **N9-02**: `test/i14.rs:4546-4594` runs reversed `operations`-before-EOF-`rules` and empty inline `lifecycle: {}` before EOF operations under LF and CRLF; `implementation-evidence.md:140` matches. Independent CRLF probes assert parsed moved equality, separate keys, exact EOF endings and no glued text.
- **N9-03**: `test/i14.rs:4597-4678` parses original/preset with saphyr and asserts moved `rules` equality plus `# tail` retention for `trailing-comment`; independent probe confirms parsed equality, comment retained in config, `rules:` removed, `list --json` success.
- **Metadata schema comments**: inline `schema: # note` (`preset: mine # note`, keeping separating space) and between-key comment-only lines preserved under LF/CRLF; `status --change --json` exits 0; metadata annotation fail-closed probes (anchor/tag/custom tag; alias with anchor defined earlier) exit nonzero with metadata/config unchanged and no collection folder. (Oracle formatting difference noted above.)
- **`presets: !!null`**: `read_preset_links` (`presets.rs:480-530`) treats `!!null`/case-insensitive/comment/CRLF placeholders as empty; add and extract succeed for all 5 required variants with `use` list and `context` preserved (`# tag` comment retained); malformed non-null forms (`"oops"`, `123`, `{a: b}`, unclosed flow, `!!str null`, `!custom x`, alias, scalar list, duplicate `presets`, nested/block-scalar `presets: !!null` with non-null top-level) all fail closed unchanged/no preset folder.
- **Use lists (single-feature shapes)**: quoted double/single, tagged `!!str use`, `- use:` before path with flow list, path-before indentless block, tagged/quoted use-before-path flow all add/extract correctly with raw key spelling/order preserved, one path/link, expected `use` order, and `list --json` success. Malformed scalar/map/alias/flow-presets/quoted-scalar forms fail closed unchanged/no preset file. Combined `- use:` before path + block child is B10-01.
- **Prior fixes/divergences**: rerun of round-9 probe script 88/88 pass; uniform-indented root mapping fails closed unchanged/no folder; CR-only fail-closed; flow-at-EOF acceptance still passes; no regressions observed in existing 771 tests.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=c885c206…`, `change=c39339e1…`, `all=527fba78…`, HEAD `192305cf…` before and again before writing this report |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | 771 passed / 0 failed across bin + 23 integration targets (24 result blocks); `test/i14.rs` 69 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (Python 237 tests with 1 skip, 14/26/15 suites, Node 27+4 tests, whitespace) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; only `std::process::id()` in tests and `Command::new("git")` in `store/setup.rs` unit tests; no runtime network/process API |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify10/assets --record /tmp/opencode/i14-verify10/asset-source.json`; `diff -r` vs embedded; `cmp` asset-source | exit 0; 30 assets captured; `diff -r` exit 0; asset-source identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify10/command-registry.json`; `cmp` vs embedded | exit 0; identical |
| Round-10 probes | `python3 /tmp/opencode/i14-verify10/probe_round10.py` plus focused `extra`/`final-repro` runs | 68/78 script expectations passed; 10 failures = B10-01 (5 rows), B10-02 (6 header shapes; header exact row passes), B10-03 rollback/copy mode; all other rows pass |
| Round-9 regression probes | `python3 /tmp/opencode/i14-verify09/probe_round9.py` | 88/88 expected cases pass; residual fail-closed rows unchanged/no folder |
| Oracle comparisons | identity-verified reconstruction `/tmp/opencode/i14-verify07/oracle-src` (`node .../bin/openspec.js preset add|extract ...`) | warning order, header shapes, `!!null`, metadata comments, use-before-path block shape compared; exact outputs recorded in findings/notes |

## Coverage and unverified limits

- Full differential harness was not rerun (history: preflight passes, full run exceeded 120 s timeout); no full-differential pass is claimed.
- Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target clippy/check is compile evidence only.
- Oracle designated path `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction used read-only. Reconstructed oracle copy/dir-mode behavior matches engine on B10-03; other oracle comparisons are exact.
- No source, test, contract, run-record or event changes were made by this verification; only this report was added.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `c885c206…` / `c39339e1…` / `527fba78…` after the developer-authorized consolidated correction batch (N9-01..N9-03, header placement, `!!null`, metadata comments, use keys/indentless lists, rollback tree modes, prior fixes) and all named gates without editing project artifacts.
- **Do**: Inspected `preset_cmd.rs`, `preset_edit.rs`, `presets.rs`, `test/i14.rs` and evidence/proof; ran scope, diff/fmt/build/clippy Linux+Windows-target, full 771-test suite (69 I14), strict parity, `scripts/verify.sh`, dependency/source scans, deterministic asset/registry capture; ran round-9 88-case regression probes, 78-case round-10 probe plus focused oracle/rollback reproductions; compared outputs against identity-verified 2.4.1 reconstruction.
- **Study**: N9-01..N9-03, required `!!null`/metadata/use single-feature matrix, annotation fail-closed, prior fixes and all gates pass. Found one silent corruption on valid `- use:` before `path` with block sequence child (B10-01), remaining header comment placement divergence from oracle on valid header shapes (B10-02), and directory-mode loss on copy/rollback despite new tree comparison (B10-03).
- **Act**: Read-only verifier; report FAIL with blocking findings and minimal reproductions to orchestrator/implementer for correction and a fresh round; no repository artifacts edited. Recommended fixes: make `append_to_use` distinguish the `use` key indent from block-item start (`- use:` key at entry_indent+2) and stop at sibling keys / insert directly after the last `use` sequence item; emulate oracle `FILE_START` header-comment rule or explicitly document/limit; preserve directory modes in `copy_folder` or narrow proof wording and add non-default-dir-mode coverage.

**Lesson candidate (English, for orchestrator to record):** Context: round-10 verification of snapshot `c885c206…` after a consolidated preset-edit batch. Evidence: (1) `append_to_use` (`preset_edit.rs:1010-1029`) measured indent from the `  - use:` line (2) instead of the key/sibling indent (4), so `- use:` before `path` with an indented block child inserted the new item after `path:` and YAML parsed it as a plain-scalar continuation, silently changing `path` to `../collections/base - two` on exit-0 add/extract while leaving `use` unextended; the indentless variant failed closed; repository tests covered each feature separately but not the cross-product. (2) `file_start_len` (`preset_edit.rs:485-499`) skipped all post-`---` comments/blanks, whereas oracle `FILE_START` consumes comments only when followed by blank lines, producing exact-byte divergences on valid header shapes. (3) `copy_folder` (`preset_cmd.rs:515-530`) preserved file modes but not directory modes; new `tree_bytes` directory-mode comparison passed because tests only used default-mode dirs, while a 0700 nested dir restored as 0775. Cause (high confidence): cross-product input shapes and oracle byte-placement/edge permission semantics were not modeled; tests assumed feature isolation and default modes. Correction/result: report FAIL with reproductions; fixes must account for entry/key indent, mirror oracle header regex/placement, and preserve or explicitly scope directory modes. Prevention: test the cross-product of every accepted YAML representation (flow/block, key-before/after, quoted/tagged, indented/indentless) against oracle outputs; when strengthening a comparison helper (directory modes), add a fixture with non-default values so the helper exercises the new dimension; compare post-marker header edits to oracle exact bytes for comment/no-blank/blank-comment combinations. Limits: local Linux deterministic engine/PyYAML/oracle-reconstruction probes; designated oracle path absent (identity-verified reconstruction used); no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Tested snapshot

- Source snapshot verified: `c885c206db028b7e85fc325e6495aa3aeec954d395b9dc355f47886072c9a39e`.
- Change-scope hash: `c39339e13219f08e852cbb7cfff230b6d9eb597c44735b3ca126a255db621b6d`.
- Whole snapshot verified (before adding this report): `527fba7870ff40147c846202239b7fbb26988d3dc65fdf82cdf26336e22194c1`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: FAIL**
