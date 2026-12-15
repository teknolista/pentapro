# Independent code review — I14-T11 round 5 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 11 (`docs/agents/runs/engine-i14-presets-store/run.json`, state VERIFY)
- Reviewer role: `factory-reviewer` (independent, read-only except this report)
- Invocation: run event `i14-review-05` dispatch (`docs/agents/runs/engine-i14-presets-store/events.jsonl:54-56`); the dispatch packet supplied no separate invocation-ID field beyond the run/round context
- Governing contract: `pentapro/changes/openspec-presets-store/` (`product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`
- Assigned and reproduced reviewed snapshot:
  - Input source snapshot: `a867eac8c88bf861ee49f187c0a495e022139acc062851b5575ae1277e8184c3`
  - Change-scope hash: `52f1a0c8506711241169fe03c46eecf3edb31970d95052692094fa09e92833f1`
  - Whole snapshot: `3d13624a622c6e2b6639a1ebb47da4e99037c2c6ac222afbb778b315b7f0e4b8`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort and token usage were not reported by the host.
- Scope: current uncommitted source diff and new files (`src/compat/preset_edit.rs`, `preset_cmd.rs`, `presets.rs`, `context_cmd.rs`, `root.rs`, affected command surfaces, `test/i14.rs`, asset/registry/parity artifacts) and `implementation-evidence.md` section “T11 round-4 corrections”. Round-4 reports and pinned 2.4.1 oracle were used as context but current code/tests were verified directly. Temporary probes live under `/tmp/opencode/review5/`; no source, test, contract, `run.json` or `events.jsonl` files were modified.

## Verdict

**FAIL** — the specific round-4 fixes R4-01/R4-02 (reported tagged/escaped key and tagged/anchored quoted flow-scalar shapes), R4-03 (metadata anchor/alias/tag/block-anchor fail-closed), and the actionable N4-01/N4-02 changes are present and verified, and all named gates pass on this snapshot. Three blocking defects remain in the editor/span logic: valid block-scalar content ending with a line starting `#` is silently dropped from moved settings (R5-01), bare `-` preset-list items are not recognized and preset add/extract changes the first-linked default/order (R5-02), and flow-style active-change metadata with a document header bypasses flow fail-closed and is silently rewritten (R5-03). Additional non-blocking observations and coverage/evidence gaps are recorded below.

## Blocking findings

### R5-01 — Block-collection span trimming misclassifies block-scalar content lines starting with `#` as comments and silently truncates moved settings (P1, blocking)

- Location: `src/compat/preset_edit.rs:293-313` (`trim_trailing_blank_or_comment_lines`: strips any trailing line whose `trim_start_matches([' ', '\t']).trim_end()` is empty or starts with `#`, without YAML scalar context), called for every non-flow block collection at `src/compat/preset_edit.rs:362-376` (`top_level_spans`), consumed by `src/compat/preset_cmd.rs:666-671` (moved span text) and `:706-716` (preset text). The same trimmed span is used for `presets` block editing (`preset_edit.rs:770-807`).
- Contract: `product.md` I14-R6 (extract moves exactly top-level `rules`, `operations`, `lifecycle` into the preset; the preset receives those moved settings; project config loses only the moved settings and preserves all unrelated content/comments); `production.md:24,99` (preserve unrelated bytes/comments; unsafe forms fail closed instead of silently rewriting).
- Observed defect: saphyr block collection spans include the newline and any trailing lines up to the next key, and `trim_trailing_blank_or_comment_lines` blindly drops trailing lines that look like comments. A literal/folded block scalar is not a comment, even when its final content line begins with `#` (common in Markdown rules/guidance/instructions). The engine exits 0 but both the preset value and the project config are altered: the line is missing from the preset scalar and is left behind in config as an indented comment.
- Minimal reproductions (engine binary `target/debug/pentapro`, pinned oracle via `node /tmp/opencode/openspec-2.4.1/bin/openspec.js`):
  - `rules` (same result with CRLF):
    ```yaml
    schema: spec-driven
    rules:
      proposal:
        - |
          keep me
          #notcomment
    context: keep
    ```
    Engine exit 0; config becomes `presets: ...\n\n#notcomment\ncontext: keep\n`; preset `rules.proposal[0]` is `"keep me\n"` instead of `"keep me\n#notcomment\n"` (the `#notcomment` line is lost from the rule and remains as a config comment). Pinned 2.4.1 exits 0 and moves the full scalar including `      #notcomment` into the preset, leaving config without it. CRLF input reproduces identically (`/tmp/opencode/review5/w3`).
  - `lifecycle` instructions:
    ```yaml
    schema: spec-driven
    lifecycle:
      actions:
        build:
          instructions: |
            echo build
            # end of build
    context: keep
    ```
    Engine exit 0; preset lifecycle `instructions` becomes `"echo build\n"` and `# end of build` remains as a config comment; pinned 2.4.1 preserves `"echo build\n# end of build\n"` in the preset (`/tmp/opencode/review5/w5`, `/tmp/opencode/review5/o5`).
  - Span probe (`/tmp/opencode/review5/spanprobe`) confirms the parser node span includes the `#notcomment` line and the truncation happens entirely in `trim_trailing_blank_or_comment_lines`.
- Impact: silent data loss/behavior change on valid ordinary YAML with exit 0; semantic verification does not detect it because `verify_semantics` checks only the requested changed-key parsed values in config and the preset payload is validated only for non-empty/schema validity, not preservation of the moved scalar text. Affects `rules`, `operations`, `lifecycle`, and any moved block collection whose last content line is a block-scalar line starting `#`.
- Correction direction: do not classify trailing lines by text shape without scalar ownership; either avoid trimming parsed collection spans (use parser node extent / detect trailing lines outside child nodes), or preserve all scalar content lines and only trim lines proven to be YAML comments/blank lines outside any scalar. Add tests with block scalar values ending in `#...` for `rules` and `lifecycle`, LF and CRLF, asserting exact preset scalar values and config bytes.

### R5-02 — Bare `-` preset-list items are not recognized; same-folder add/extract inserts a duplicate entry before the existing item and changes the first-linked default/order (P2, blocking)

- Location: `src/compat/preset_edit.rs:810-841` (`block_item_ranges`: `item_indent` filter uses `trimmed.starts_with('-')`, but start detection at `:828` requires `trimmed == "-" || trimmed.starts_with("- ")` on `split_inclusive('\n')` lines; a bare dash line is `"-\n"`/`"-\r\n"` so it fails both tests), consumed by `edit_add_presets` (`:981-1035`) and `edit_extract_config` (`:1057-1117`).
- Contract: `product.md` I14-R4 (append to an existing same-folder entry preserving its original path and first-default order; success output/new-default semantics), I14-R7 (first linked preset is the default for new changes); `project.md:95-98,108-112` (same-folder link extension and ordering).
- Observed defect: when an existing `presets` entry uses a valid block YAML item written with the dash alone on its line and fields on following lines, `block_item_ranges` returns no ranges even though the parsed link exists and `existing_index` points at it. `edit_add_presets`/`edit_extract_config` fall into the “no ranges” append path, insert the new entry at line 1 (before the existing item), and create a second link entry for the same folder instead of extending `use`. The new preset becomes the first linked preset, silently changing the default for new changes.
- Minimal reproduction (`/tmp/opencode/review5/p1` vs `/tmp/opencode/review5/po1`):
  ```yaml
  schema: spec-driven
  presets:
    -
      path: ../collections/base
      use: [one]
  ```
  With `presets/one.yaml` and `presets/two.yaml`, run `preset add two ./collections/base`. Engine exits 0 and writes:
  ```yaml
  schema: spec-driven
  presets:
    - path: ../collections/base
      use: [two]
    -
      path: ../collections/base
      use: [one]
  ```
  Pinned 2.4.1 exits 0 and writes `use: [one, two]` in the existing item, preserving `one` as first/default. CRLF (`"-\r\n"`) has the same failure. `preset extract` using the same-folder path uses the same fallback and can likewise insert `use: [mine]` before the existing entry.
- Impact: valid ordinary block YAML edits alter link ordering/default selection and create duplicate same-folder links; semantic verification passes because it only compares the edited config against the constructed replacement text.
- Correction direction: trim line endings (and BOM/whitespace) before comparison in `block_item_ranges` (`trimmed.trim_end_matches(['\r','\n']) == "-"` or `starts_with("- ")`), or derive item ranges from parsed spans; add tests for bare-dash items with LF/CRLF for both add-extension and extract same-folder extension asserting preserved first-default order and exact config bytes.

### R5-03 — Flow-style metadata with a document header bypasses `validate_editable` flow refusal and is silently rewritten instead of failing closed (P2, blocking)

- Location: `src/compat/preset_edit.rs:40-57` (`first_significant` strips `---`/`...` but does not trim or continue scanning after the marker; `rest` becomes `"\n{..."`, so the next loop returns `'\n'` instead of `'{'`), used by `validate_editable` (`:67`) and `validate_edited` (`:83`). Multi-line flow root keys on indented lines then pass `top_level_spans` prefix check (`:340-353`), and `replace_setting_scalar` rewrites the `schema` span.
- Contract: `production.md:99` (“anchors/aliases/flow/duplicate keys or other unsafe forms fail closed with `preset_edit_failed` instead of being silently rewritten”); `project.md:97` unsafe YAML behavior; pinned 2.4.1 oracle fails closed for this metadata shape.
- Minimal reproduction (`/tmp/opencode/review5/mf` vs `/tmp/opencode/review5/of`): project config `schema: spec-driven\nrules:\n  proposal: [rule]\n`; active change metadata:
  ```yaml
  ---
  {
    schema: spec-driven
  }
  ```
  Engine `preset extract mine ./out` exits 0 and rewrites metadata to:
  ```yaml
  ---
  {
    preset: mine
  }
  ```
  Pinned 2.4.1 exits 1 with `Couldn't edit .../.openspec.yaml automatically.` / `Fix: Edit it by hand.` and leaves metadata/config unchanged. The same bypass occurs with `%YAML`/comment headers before `---` because the marker branch never trims/loops. (If the flow mapping has another key with a comma, the rewrite usually fails later in verification, but a single-key flow mapping at the end of the mapping succeeds as shown.)
- Impact: explicit fail-closed invariant for flow YAML is violated on active-change metadata; semantic verification only checks parsed values and passes the rewritten flow mapping. No semantic value corruption was observed in this single-key shape, but the contract requires `preset_edit_failed` with no writes, matching the oracle.
- Correction direction: after consuming `---`/`...` (and header/comment lines) trim and continue the loop in `first_significant` so a following `{` is returned; add a metadata test with header + multi-line flow mapping asserting `preset_edit_failed`, `Edit it by hand.`, and unchanged bytes/no preset folder.

## Non-blocking findings / observations

### N5-01 — Evidence wording still overstates explicit/decorated-key fail-closed coverage (anchored key accepted)

- Location: `implementation-evidence.md:90` (“explicit/decorated top-level keys and non-string keys fail closed”); `src/compat/preset_edit.rs:336-353` checks only text before `key_node.span.start`, while saphyr includes a key anchor in the key span.
- Observed: config `schema: spec-driven\n&k rules:\n  proposal: [rule]\ncontext: keep\n` extracts with exit 0; `&k rules:` moves intact into the preset (valid preset/list), `context` remains. Pinned 2.4.1 also exits 0 (with different anchor placement). Unreferenced anchors are preserved; alias references to a moved anchor fail closed (`Couldn't edit`). Same-line and multiline moved explicit keys fail closed (`? rules` / `?` + key), while an untouched multiline explicit `extra` key is preserved and both engine and oracle accept `preset add`/extract matching byte output.
- Impact: no data loss or invalid YAML observed; only the blanket evidence/doc wording is broader than behavior. Either document anchored/untouched explicit keys as accepted/preserved or reject node-property decorations explicitly if fail-closed is required.

### N5-02 — Metadata comment between `schema` and its scalar value is dropped; comment after `schema:` with empty first line fails closed

- Location: `src/compat/preset_edit.rs:580-668` (`replace_setting_scalar` emits the replacement line and drops the rest of a multi-line span; `setting_has_yaml_annotations`/comment scanning; suffix construction when first line is `schema: # note` produces `preset: mine# note` and verification fails).
- Reproductions (`/tmp/opencode/review5/meta_v1_engine`, `meta_v2_engine`, oracle counterparts): metadata `schema:\n  # about schema\n  spec-driven\ncreated: 2026-01-01\n` — engine exits 0 and writes `preset: mine\ncreated: 2026-01-01\n` (comment lost); oracle exits 0 and writes `preset:\n  # about schema\n  mine\ncreated: 2026-01-01\n`. Metadata `schema: # note\n  spec-driven\n...` — engine exits 1 `Couldn't edit ... automatically.`; oracle succeeds preserving `# note`.
- Impact: comment text inside the replaced schema setting is lost or the edit fails closed on a valid supported shape; no field/value corruption or annotation loss observed. Evidence’s residual limits should note these metadata formatting cases if not fixed; preserving comment lines when replacing a multi-line schema span would match the oracle.

### N5-03 — Nested `use` key spelling remains text-heuristic; quoted `"use"` fails closed while oracle extends the list

- Location: `src/compat/preset_edit.rs:843-943` (`append_to_use` searches literal `use:`/`use :` prefixes only), called from `edit_add_presets`/`edit_extract_config`.
- Reproduction (`/tmp/opencode/review5/p2` vs `po2`): existing config `presets:\n  - path: ../collections/base\n    "use": [one]\n`; `preset add two ./collections/base` exits 1 `Couldn't edit ... automatically.` with config unchanged; pinned 2.4.1 exits 0 and extends to `"use": [one, two]`. Engine fails closed (no corruption) because it appends a duplicate `use:` line and semantic verification rejects the duplicate-key YAML. Tagged/escaped `use` keys behave similarly; nested key spellings were not migrated to parsed key names in round 4.
- Impact: valid ordinary block YAML link editing fails closed rather than extending; no write/data loss. If broader YAML key support is desired, derive the `use` line from parsed key spans or normalize key parsing; otherwise document as a residual limit.

### N5-04 — Residual preflight precedence and coverage/evidence precision

- `src/compat/preset_cmd.rs:672-705`: `ensure_collection_subdir` still precedes `project_default_schema` and lifecycle validation, so a symlinked target collection can still mask `Can't use the project's default schema: ...` or `The project's lifecycle actions aren't valid: ...` (same class as prior N4-01, now fixed only for linked-name and project-settings precedence; also noted by `verify-i14-05.md` N2). No writes/escape occur; diagnostic precedence only.
- Round-4 tests `test/i14.rs:3714-4071` cover the reported R4 shapes and directly assert effects (metadata symlink untouched+warning, symlinked `schemas` rejection, inside-root config symlink rollback/no folder, exact metadata bytes at `:3445-3493`, tightened rollback error assertions at `:2413,2433`, `context` failure root/path order at `:3582-3643`), but none cover the three blocking shapes above: block-scalar content ending `#`, bare-dash `presets` items, or header+flow metadata. `implementation-evidence.md:90` wording “block collections through their last non-comment content line” does not account for `#`-prefixed block-scalar content, and the residual limits list at `:94` does not disclose these three behaviors.
- The round-4 observed comment-placement divergence (`rules` trailing indented comment left in config vs oracle moving it into preset) remains a placement-only divergence when the line is a real comment (`verify-i14-05.md` N3); R5-01 is the content-loss case of the same trim logic.

## Round-4 corrections and prior blockers rechecked

- **R4-01/R4-02 reported shapes — fixed as claimed; new edges R5-01..R5-03 remain**: `top_level_spans` now derives node spans from `MarkedYamlOwned` with char-to-byte mapping (`preset_edit.rs:272-394`), parsed key names via `marked_scalar_string`, prefix rejection for explicit/decorated keys outside the node span and non-string keys, and flow/block/scalar end handling; `plan_extract` cross-checks parsed known top-level keys against spans (`preset_cmd.rs:646-665`). Probes confirm tagged/anchored quoted flow scalars (including `context` flow, CRLF, BOM), tagged/escaped keys, explicit `?` keys, Unicode values/comments, block/flow/multiline/EOF/BOM configs extract matching oracle (except R5-01 trim). Cross-check is present; same parser is used for both names-sets so no mismatch path was observed in tested shapes.
- **R4-03 — fixed**: `scan_annotation_tokens`/`setting_has_yaml_annotations` (`preset_edit.rs:519-576`) rejects metadata alias/anchor/tag/block-anchor forms before writes; tests `test/i14.rs:3865-3908` assert exit 1, `Couldn't edit`/`Edit it by hand.`, exact metadata/config bytes unchanged and no preset folder. Own probes confirmed alias, anchor, tag, block-anchor fail closed; comment containing `& * !` is preserved and succeeds (`preset: mine # & * ! comment`); non-targeted annotations are preserved. Semantic verification compares parsed values only, so the token scan remains the effective guard; no remaining annotation-loss false negative was found for the targeted `schema` setting (including quoted/single-quoted escapes, CRLF, block-scalar header/content, and key decorations).
- **N4-01/N4-02 — fixed as scoped**: `plan_extract` runs linked-name collision, existing preset-path check and strict project-settings validation before target collection subdir preflight (`preset_cmd.rs:613-674`); test `test/i14.rs:3911-3967` asserts pinned precedence/no writes for linked-name conflict and invalid project rules with symlinked `presets`. Direct tests `:3970-4071` cover metadata symlink skip/warning (symlink/target unchanged), symlinked `schemas` rejection (no outside write/config change), and inside-root config symlink rejection with `config.yaml is not a regular file.`/`Nothing was changed.` and rollback (symlink/target unchanged, folder absent). Exact metadata bytes, tightened rollback assertions and `context` root/path ordering are present and effective.
- **Prior round-1/2/3 blockers and accepted divergences**: full suite includes all prior regression tests and passes (762 tests, 60 in `test/i14.rs`); no regression observed in tested behavior. Disclosed residual fail-closed limits (`presets: !!null`, multi-line empty flow parser failure, nested indentless/flow `presets` edits, document-header comment placement, inside-root config symlink strictness, semantic verification of constructed preset payloads, directory modes not compared) remain as recorded, with the additional undisclosed edges above.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked --quiet` | exit 0; 762 passed / 0 failed (225 unit + 23 integration targets; `test/i14.rs` 60) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python/Node suites, whitespace) |
| Scope control | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | reproduced `source=a867eac8…`, `change=52f1a0c8…`, `all=3d13624a…`, HEAD `192305cf…` before and after probes |
| Isolated engine-vs-oracle probes | `target/debug/pentapro compat openspec ...` and `node /tmp/opencode/openspec-2.4.1/bin/openspec.js` under `/tmp/opencode/review5/` | R5-01 block scalar `#` rules/lifecycle LF/CRLF; R5-02 bare-dash presets add; R5-03 header+flow metadata; R4 flows/tagged/escaped keys, Unicode, EOF/BOM/CRLF, metadata annotations/comment, anchored key, quoted `use`, metadata comment cases |
| Span probe | temporary crate `/tmp/opencode/review5/spanprobe` using `saphyr 0.4.1` | inspected `MarkedYamlOwned` spans for block scalar/collection/tagged/flow/empty/explicit/CRLF shapes |

Not executed/claimed this round: native Windows/macOS runtime, Windows-target compile/clippy (verified in `verify-i14-05.md`, not rerun here), full differential harness (previously timed out; not a pass), GitHub CI, host/model trials, network/2.5.x behavior.

## PDSA summary and lesson candidate

- **Plan**: Independently re-review snapshot `a867eac8…`/`52f1a0c8…`/`3d13624a…` against the I14 contract and pinned 2.4.1 oracle, concentrating on R4-01/R4-02 parsed spans/keys/cross-check, R4-03 metadata annotation fail-closed, N4-01/N4-02 precedence/tests/evidence, and prior-round regression; read-only except this report.
- **Do**: Read current `preset_edit.rs`, `preset_cmd.rs`, relevant tests and round-4 evidence; ran fmt, clippy, build, full 762-test suite, strict parity and `scripts/verify.sh`; built a temporary saphyr span probe and ran isolated engine-vs-oracle probes covering block scalars/collections, tagged/escaped/explicit keys, flow punctuation/quotes, metadata annotations/comments, presets block edits, and symlink/rollback tests.
- **Study**: Reported round-4 flows and metadata annotation fail-closed are fixed, N4-01/N4-02 are fixed with effective tests, and all gates pass. Adversarial valid YAML still finds three blocking defects: text-based trailing comment trimming inside block collections silently drops `#`-prefixed block-scalar content (R5-01); bare-dash preset items are missed and reorder/duplicate same-folder links changing the default (R5-02); and a document header lets flow-style metadata bypass the flow refusal (R5-03). Non-blocking wording/comment/nested-key/precedence gaps remain.
- **Act**: Read-only reviewer; report all findings and test/evidence gaps to the orchestrator/implementer for one-batch correction and re-review of the next snapshot.

**Lesson candidate (English, for orchestrator to record):** Context: round-4 replaced top-level flow heuristics with parsed `MarkedYamlOwned` spans and added metadata annotation rejection; snapshot `a867eac8…`/`3d13624a…` passes all 762 tests plus fmt/clippy/strict parity/`scripts/verify.sh`. Evidence: independent oracle probes against pinned 2.4.1 still show (1) `rules`/`lifecycle` block scalars whose final content line starts `#` lose that line from the preset while exit 0 leaves it as a config comment because `trim_trailing_blank_or_comment_lines` classifies trailing lines by text without scalar ownership; (2) a valid `presets` item written with bare `-` on its own line is not recognized by `block_item_ranges`, so `preset add`/extract inserts a new entry before the existing one, changing first-default order and duplicating the link while oracle extends `use`; (3) active-change metadata `---\n{\n  schema: spec-driven\n}` bypasses `first_significant`’s `{` check because marker stripping does not trim/continue, so flow metadata is silently rewritten with exit 0 while oracle fails closed. Cause (high confidence): parser-derived spans are paired with residual text heuristics (line-shape trimming, line-prefix item detection, header character inspection) that lack YAML scalar/position context. Correction/result: pending implementer fixes; all round-4 reported shapes, R4-03 annotation fail-closed, and N4-01/N4-02 tests/evidence verified fixed. Prevention: keep extents/ownership from parsed nodes or only trim lines proven outside scalars, strip line endings in item detection or parse item spans, and normalize document-header scanning; add table-driven adversarial oracle cases for block scalars ending in `#...`, bare-dash/CRLF preset items, and header/comment plus flow metadata. Applicability limits: local Linux deterministic probes against pinned OpenSpec 2.4.1; no native Windows/macOS runtime, CI, full differential harness, or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `a867eac8c88bf861ee49f187c0a495e022139acc062851b5575ae1277e8184c3`
- Change-scope hash: `52f1a0c8506711241169fe03c46eecf3edb31970d95052692094fa09e92833f1`
- Reviewed whole snapshot: `3d13624a622c6e2b6639a1ebb47da4e99037c2c6ac222afbb778b315b7f0e4b8`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
