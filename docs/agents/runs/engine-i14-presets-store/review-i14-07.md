# Independent code review — I14-T11 round 7 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 14 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`)
- Reviewer role: `factory-reviewer` (independent, read-only except this report)
- Invocation: `i14-review-07` (`events.jsonl` request `e-i14-review-07-request`, dispatch `e-i14-review-07-dispatched`); orchestrator capture of completion metadata is pending.
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before writing this report):
  - Input source snapshot: `70b268e0c6a4c6d670c2027f7b85c87bdc87e3ca6288068832a747e16675b0ca`
  - Change-scope hash: `465cc970499d07004d74dc6b6e9abe7c123136bc03e534e32c929dc1befc029c`
  - Whole snapshot: `293b8f87f67d5bc9f0d8b0ffa4a3b24d6fef3fe6610bccd41c8877a1adcb61a5`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML 6.0.1 for independent parsed-value comparison. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Scope: current uncommitted source/new files (especially `src/compat/preset_edit.rs`, `preset_cmd.rs`, `presets.rs`, `test/i14.rs`) and `implementation-evidence.md` section “T11 round-6 corrections”. Prior reports (`review-i14-05.md`, `verify-i14-06.md`) were context only; current code/tests were inspected and exercised directly. Probes live under `/tmp/opencode/review7/`. No source, test, contract, `run.json` or `events.jsonl` files were modified.
- Oracle availability: `/tmp/opencode/openspec-2.4.1` was absent in this session, so no fresh pinned-oracle comparison was executed. Findings below are independently substantiated against the contract, parser/semantic behavior (saphyr and PyYAML), and engine outputs. Prior oracle observations were not assumed to cover new shapes.

## Verdict

**FAIL** — round-6 fix V6-01 is correct and its new tests are effective; R5-01, R5-02 and N5-04 fixes, new lifecycle CRLF tests and schema/lifecycle symlink-precedence tests are verified, all named gates pass, and block root mappings ending in flow values are not falsely rejected by the new root-flow end-delimiter check. However, independent semantic probes found a remaining blocking silent-data-loss defect in `preset extract`: moved block scalars using keep chomping (`|+`/`>+`) lose trailing empty blank lines (and EOF block scalars without a final newline gain one) while exiting 0. The evidence limits do not disclose this behavior and no repository test covers it.

## Blocking finding

### R7-01 — `preset extract` silently changes moved block-scalar values by collapsing trailing newlines (P1, blocking)

- **Location**: `src/compat/preset_cmd.rs:706-716`, specifically `normalized.trim_end_matches('\n')` followed by unconditional `preset_text.push('\n')` (`:711-714`), acting on moved span text collected at `src/compat/preset_cmd.rs:666-671` from `src/compat/preset_edit.rs:338-374` (`marked_content_end_byte`) and `:397-440` (`top_level_spans`).
- **Contract / expected**:
  - `product.md:18` (I14-R6): `preset extract` “moves exactly the top-level **`rules`, `operations` and `lifecycle`** settings”; “The preset receives the project's top-level ... those moved settings ... preserving all unrelated content/comments and line endings.”
  - `project.md:110-113` extract plan: write the preset file with `schema` plus the moved settings normalized to `\n`; project config loses only the named settings. Normalizing CRLF to LF must not change YAML scalar semantics.
  - `production.md:24`: preserve unrelated bytes/comments/line endings and refuse unsafe YAML rather than silently rewriting.
  - Expected: parsed moved values in the preset equal the original project moved values. For a keep-chomping block scalar, trailing empty lines are scalar content, not removable separator whitespace. With `|+`/`>+`, the trailing line breaks are semantically significant.
- **Observed defect**:
  - Minimal reproduction:
    ```yaml
    # openspec/config.yaml
    schema: spec-driven
    rules:
      proposal:
        - |+
          line1

    context: keep
    ```
    Command: `target/debug/pentapro compat openspec preset extract mine /tmp/.../out`
    - Engine: exit 0; config becomes `presets: ...\n\ncontext: keep\n`; extracted preset is:
      ```yaml
      schema: spec-driven

      rules:
        proposal:
          - |+
            line1
      ```
      Original `rules.proposal` parsed value is `"line1\n\n"`; preset value is `"line1\n"` — one trailing newline silently lost. With two empty blank lines (`line1\nline2\n\n\n`), preset becomes `"line1\nline2\n"` (two newlines lost). Confirmed by both saphyr (`YamlOwned::load_from_str`) and PyYAML `safe_load` on original vs preset, and by a saphyr span probe showing the parser's block-scalar node span/detected `marked_content_end_byte` includes the trailing blank lines up to the next key/EOF.
    - Same loss for `>+` (folded keep), for LF/CRLF input (`orig "line1\n\n\n"` vs preset `"line1\n"`), and for `operations` guidance/lifecycle instructions when the last moved child is a keep-chomping scalar (`lifecycle_keep_last` original `echo build\n# end\n\n\n` vs preset `echo build\n# end\n`; `operations` similar). When a later sibling exists inside the same moved collection (for example a middle lifecycle action), the following sibling's content extends the span and hides the loss; the defect occurs when trailing empty blank lines sit at the end of the moved setting before the next top-level key or EOF.
    - Related EOF-no-final-newline shape: config ending `rules:\n  proposal:\n    - |\n      line1` (or `|+`/`>`) with no final newline parses as `"line1"`, but engine exit 0 writes `line1\n` in the preset and parses as `"line1\n"`. `|-` is unaffected.
    - Cause: saphyr's block-scalar span extends through trailing blank lines to the next key start; `normalized.trim_end_matches('\n')` strips all trailing newlines and the unconditional `push('\n')` restores exactly one, destroying keep-chomping trailing line breaks (and adding a newline at EOF). `verify_semantics`/preset re-read validates only shape/presence, not equality of moved scalar values, so the loss is silent with exit 0.
- **Impact**: Silent semantic data loss/change in valid ordinary block YAML (`rules`, `operations`, `lifecycle` instructions/guidance) on a successful extract, affecting rule text and lifecycle command text. Blank lines containing indentation spaces happen to survive the trim, which makes the loss appear only for ordinary empty blank lines or missing final newline. The evidence claim that block-scalar content is moved verbatim (`implementation-evidence.md:100`) and the residual limits list (`:105`) do not disclose this.
- **Correction direction**: Do not strip semantic trailing line breaks from moved setting text. Normalize CRLF to LF and ensure a file-ending newline without collapsing already-present newlines (or only trim separator lines proven outside scalar content, accounting for block-scalar chomping/EOF semantics; preserve or fail closed for EOF scalars that cannot be represented). Add regression tests that parse original and preset values and assert equality for `|+`/`>+` trailing empty lines (before next top-level key and at EOF, LF/CRLF) and for `|`/`>` EOF without final newline. Update `implementation-evidence.md` limits/proof after fixing.

## Round-6 corrections and prior-fix verification

- **V6-01 — fixed and verified**:
  - `src/compat/preset_edit.rs:68-89` now checks both parsed root mapping span start `{` and span end `}` (recursing through `Tagged`); `validate_editable`/`validate_edited` (`:91-122`) use it plus `first_significant`.
  - Independent engine probes (`/tmp/opencode/review7/probe.py`, `probe2.py`, `probe_noheader.py`) confirm exit 1, pinned `Couldn't edit <metadata> automatically.` / `Edit it by hand.`, unchanged config/metadata bytes and no output folder for: plain/comment/`%YAML`/same-line headers; `!!map`, `!custom`, `&a`, `!!map &a`, `&a !!map` multi-line flow with and without headers/comments/BOM/CRLF; trailing `}` comments and `...` document end; single-line `!!map { schema: spec-driven }`, `&a { ... }`, `&a !!map { ... }`, `!custom { ... }`; no-header multi-line variants. Empty `!!map {}` metadata has no `schema` key and is left untouched/warned (not a flow rewrite).
  - Valid block root mappings ending in flow values were not falsely rejected by the new `}` end check: engine exit 0 and correct extraction for `rules: {proposal: [rule]}` / multiline flow maps / block flow sequences at EOF (with and without final newline), CRLF, BOM, headers/comments, `%YAML`, `...`, `--- !!map`/`--- &root` document-line decorations, and metadata block mappings ending in flow values (`extra: {a: b}`, `skip_specs: [true]`). A root tag/anchor on its own line before a block mapping fails closed without writes (see N7-02).
  - New tests `preset_extract_fails_closed_on_header_flow_metadata` (`test/i14.rs:4285-4348`) assert exit code 1, `Couldn't edit` and `Edit it by hand.`, exact metadata/config bytes unchanged, and absent output folder across plain/comment/directive/same-line/tagged/anchored/tag-anchor/anchor-tag/single-line cases.
- **R5-01 — fixed**: `marked_content_end_byte` (`src/compat/preset_edit.rs:338-374`) preserves block-scalar `#` content; tests `preset_extract_preserves_hash_lines_inside_moved_block_scalars` (`test/i14.rs:4114-4208`) cover rules and lifecycle LF/CRLF and assert no leftover config line plus preset content. Independent semantic probes confirm `#` lines remain in moved scalar values (separate from R7-01 trailing blank-line loss).
- **R5-02 — fixed**: bare `-` detection in `block_item_ranges` (`src/compat/preset_edit.rs:858-889`) handles LF/CRLF; test `preset_add_and_extract_extend_bare_dash_preset_items` (`test/i14.rs:4211-4282`) asserts exact `use: [one, two]` / `[one, mine]`, one path, one bare-dash item, preserved bare-dash form, and extract preset creation. Full suite includes this test.
- **N5-04 — fixed**: `plan_extract` (`src/compat/preset_cmd.rs:672-705`) now validates linked/preset collisions, project settings, default schema, schema-dir collision and lifecycle before `ensure_collection_subdir`. Tests at `test/i14.rs:3911-4007` assert pinned precedence/no writes for linked-name, invalid settings, invalid schema-default and invalid lifecycle with symlinked `presets`: exit 1, expected error text, explicit absence of `not a regular folder`, config bytes unchanged and outside directory empty. New lifecycle CRLF test (`test/i14.rs:4163-4208`) actually asserts LF and CRLF behavior. Lifecycle/schema precedence tests are effective.
- **Prior fixes/regressions**: full 765-test suite (63 `test/i14.rs` tests) passes; no regression observed in prior-round metadata annotation fail-closed, parsed key/span handling, rollback/symlink containment, root-JSON ordering, store/update/gates behavior.
- **Evidence/proof accuracy**: `implementation-evidence.md:111-113` claims about V6-01 tests, LF/CRLF lifecycle hash preservation, bare-dash LF/CRLF assertions and symlink precedence tests match current tests/behavior. `implementation-evidence.md:100,105` do not disclose R7-01 or N7-02; after correction, limits and `proof.md` gate/evidence text should reflect them. Test counts (765 total, 63 I14) match this snapshot.

## Non-blocking findings / observations

### N7-01 — Test coverage gaps around V6-01/root-flow and block-scalar edge cases

- `test/i14.rs:4285-4348` includes header-decorated tagged/anchored flow metadata and no-header single-line tagged flow, but not no-header multi-line decorated shapes (`!!map {\n...}`, `!custom`, `&a`, `!!map &a`, `&a !!map`) or comment-inside variants; independent probes confirm behavior, so add table cases to prevent regression.
- No repository test pins that valid block root mappings ending in a flow value (`rules: { ... }` at EOF, with/without newline/CRLF/BOM) are accepted by `root_is_flow_mapping`; existing multi-line flow extract test has a following `context` key. Adding an acceptance regression protects against future false rejection from the span end-delimiter check.
- R7-01 has no test; add semantic equality tests for moved block scalars with keep chomping/trailing blank lines and EOF newline behavior.

### N7-02 — Root-decorated block mappings on their own line fail closed due to insertion before decoration

- `file_start_len` (`src/compat/preset_edit.rs:444-489`) does not treat a standalone root tag/anchor line (`!!map\n` or `&root\n`) as file-start decoration; `change_settings` (`:552-561`) inserts new top-level `presets:` before that line, producing invalid YAML that fails `verify_semantics` with `Couldn't edit <config> automatically.` / `Edit it by hand.` and no writes (`preset add`/extract on `!!map\nschema: spec-driven\nrules: ...`). This is fail-closed and arguably within the “other unsafe forms fail closed” policy (`production.md:99`), but it is an undisclosed valid-block-YAML edit limitation (not caused by the new root-flow end check; `--- !!map` on the document line works). Document as a residual limit or handle insertion after root properties if desired.

### N7-03 — Evidence/proof limits and oracle environment note

- `implementation-evidence.md:100` “including block-scalar content lines verbatim” overstates preservation because `preset_cmd.rs:711-714` collapses trailing newlines; limits at `:105` omit R7-01 and root-decoration own-line fail-closed behavior. `proof.md` gate/evidence claims should be reconciled after the fix and re-verification.
- The pinned 2.4.1 oracle path `/tmp/opencode/openspec-2.4.1` was unavailable in this session, so this review did not rerun oracle comparisons; prior oracle claims were not re-verified and were not used to excuse R7-01, which is independently established from YAML scalar semantics and engine behavior.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=70b268e0…`, `change=465cc970…`, `all=293b8f87…`, HEAD `192305cf…` before probes and again before writing this report |
| Build | `cargo build --locked --quiet` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked --quiet` | exit 0; 765 passed / 0 failed; `test/i14.rs` 63 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python/Node suites, whitespace) |
| Dependency lockfile | `git diff --quiet Cargo.lock` | unchanged (exit 0) |
| Isolated engine probes | `/tmp/opencode/review7/{probe,probe2,probe3,probe4,probe5,probe6,probe_noheader}.py` using `target/debug/pentapro compat openspec` | V6-01 metadata shapes all fail closed with unchanged bytes/no folder; valid block-flow-ending configs accepted; R7-01 `|+`/`>+`/EOF no-newline value changes reproduced; root decoration own-line fail-closed reproduced |
| Semantic/span probes | `/tmp/opencode/review7/probe_semantics.py`, `probe_keep.py`, `probe_keep2.py`, `probe_eof.py`; temporary saphyr span crate `/tmp/opencode/review7/spanprobe`; PyYAML 6.0.1 comparisons | normal moved settings/rules/operations/lifecycle preserve parsed values; R7-01 confirmed (`orig "line1\n\n"` vs preset `"line1\n"`, etc.); saphyr span extent confirms trailing blank lines are in block-scalar span before trim |

Not executed/claimed this round: fresh oracle-vs-engine probes (oracle binary absent), native Windows/macOS runtime, Windows-target compile/clippy, full differential harness (previously timed out; not a pass), GitHub CI, host/model trials, network-backed presets or 2.5.x behavior.

## PDSA summary and lesson candidate

- **Plan**: Independently re-review snapshot `70b268e0…`/`465cc970…`/`293b8f87…` against the I14 contract, concentrating on V6-01 root-flow detection, R5-01/R5-02/N5-04 and new LF/CRLF/symlink-precedence tests, evidence/limits accuracy, and semantic preservation/data-loss edges on valid YAML.
- **Do**: Read current `preset_edit.rs`, `preset_cmd.rs`, new tests and round-6 evidence; ran build/fmt/diff-check/clippy/full 765-test suite/strict parity/`scripts/verify.sh`/lockfile check/scope reproduction; ran isolated engine probes covering header/tag/anchor/no-header/comment/single-line flow metadata, block root mappings ending in flow values, and semantic comparisons using PyYAML plus a saphyr span probe; R7-01 reproduced with multiple LF/CRLF/EOF/folded/lifecycle/operations cases. Oracle binary unavailable.
- **Study**: V6-01 is fixed correctly with effective tests; valid block root mappings ending in flow values are accepted; R5-01/R5-02/N5-04 and new lifecycle CRLF/symlink precedence tests are effective; all named gates pass. Remaining blocking defect R7-01: `preset extract` exit 0 silently collapses trailing newlines in moved keep-chomping block scalars (and changes EOF no-final-newline scalars) because `preset_cmd.rs:711-714` strips all trailing newlines, while spans include those semantic lines; evidence/limits omit it. Non-blocking coverage/limit notes recorded.
- **Act**: Read-only reviewer; no source/test/contract/run-record/events edits. Report FAIL with R7-01 and notes to the orchestrator/implementer for one-batch correction and re-review of the next snapshot.

**Lesson candidate (English, for orchestrator to record):** Context: round-7 review of snapshot `70b268e0…`/`293b8f87…` after round-6 V6-01 fix; all 765 tests and fmt/clippy/parity/`scripts/verify.sh` pass, and the parser-span fixes preserve `#` lines in block scalars, but valid keep-chomping block scalars still lose content on extract. Evidence: engine `preset extract` on `rules:\n  proposal:\n    - |+\n      line1\n\ncontext: keep\n` exits 0 and writes preset value `"line1\n"` while original parsed value is `"line1\n\n"` (same for `>+`, lifecycle/operations last child, CRLF, and EOF `|`/`>` without final newline adds a newline); root cause is `src/compat/preset_cmd.rs:711-714` `normalized.trim_end_matches('\n')` + unconditional newline when constructing preset text, despite saphyr spans including semantic trailing blank lines. Cause (high confidence): normalization conflates line-ending normalization with scalar trailing-newline trimming; semantic verification does not compare moved values to original. Correction/result: pending implementer fix; V6-01 and earlier R5/N5 fixes verified. Prevention: preserve parser-derived scalar line breaks (only normalize CRLF/ensure file newline without collapsing), add parsed-value equality tests for `|+`/`>+` trailing empty lines and EOF no-final-newline scalars, and update residual-limit evidence. Applicability limits: local Linux deterministic engine/parser probes; pinned oracle binary unavailable this session; no native Windows/macOS runtime, full differential harness, or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `70b268e0c6a4c6d670c2027f7b85c87bdc87e3ca6288068832a747e16675b0ca`
- Change-scope hash: `465cc970499d07004d74dc6b6e9abe7c123136bc03e534e32c929dc1befc029c`
- Reviewed whole snapshot (before this report): `293b8f87f67d5bc9f0d8b0ffa4a3b24d6fef3fe6610bccd41c8877a1adcb61a5`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
