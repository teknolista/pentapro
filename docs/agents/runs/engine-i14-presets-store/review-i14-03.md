# Independent code review — I14-T11 round 3 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 9 (`docs/agents/runs/engine-i14-presets-store/run.json`, state VERIFY)
- Reviewer role: `factory-reviewer` (independent, read-only except this report file)
- Governing contract: `pentapro/changes/openspec-presets-store/` (`product.md` I14-R1..R15, `project.md`, `proof.md`, `process.md`, `oracle-matrix.md`)
- Assigned snapshot:
  - Input source snapshot: `1370f0daec64d7bf55174b7434a68178357279c2bb145a32c8bb1ffb9b8f6330`
  - Whole snapshot: `1863098dcc8946dac8cafe510d1bd99e4e66c0e77c98f2eee8a672b534de15e3`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Scope: current uncommitted source diff/new files (`src/compat/presets.rs`, `preset_cmd.rs`, `preset_edit.rs`, `store/{bind,binding}.rs`, affected command surfaces, `test/i14.rs`, asset/registry/parity artifacts and scripts). No source, test, contract, `run.json`, or `events.jsonl` files were modified by this review.
- Invocation ID: not supplied in the dispatch packet; the run event labels this dispatch `i14-review-03`. Shared invocation events were not written (orchestrator owns them).
- Prior context read: `review-i14-01.md`, `review-i14-02.md`, `verify-i14-02.md`, `implementation-evidence.md`; round-2 fixes and remaining risks were rechecked directly against current source/tests and the pinned 2.4.1 oracle instead of being accepted from those reports.
- Snapshot freshness: `run_state.py scope` on the working tree before and after review reproduced the assigned source/whole fingerprints exactly (`source=1370f0…`, `all=1863098…`). Temporary oracle probes live under `/tmp/opencode/review3/`.

## Verdict

**FAIL** — four blocking findings remain on the reviewed snapshot: metadata corruption during `preset extract`, silent partial extract on valid plain-scalar flow punctuation, an extra `role` field in `context` preset-failure JSON, and an extract target-symlink containment/rollback defect. Round-2 blockers R2-01..R2-05 and verify-02 B1..B4 are substantially fixed; residual YAML edge cases and test/evidence precision issues are listed as non-blocking notes.

## Blocking findings

### R3-01 — `preset extract` corrupts active-change metadata for block-scalar `schema` values (P1, blocking)

- Location: `src/compat/preset_edit.rs:519-600` (`replace_setting_scalar` rewrites only the first line of the setting, then appends `setting[line_end..]` at `:597`; only `validate_edited` is called at `:599`, never semantic equivalence), called from `src/compat/preset_cmd.rs:645-653` after `uses_only_schema` (`preset_cmd.rs:747-757`).
- Contract: `product.md` I14-R6 (`schema` replaced by `preset: <name>`, other fields preserved); `project.md:112` (metadata rewrite), `project.md:309` (exact output/behavior).
- Trigger/repro (`/tmp/opencode/review3/p10b`): project config `schema: custom`, project schema `custom`, active change `demo` with metadata:
  ```yaml
  schema: >-
    custom
  created: x
  ```
  `compat openspec preset extract mine <folder>` exits 0, prints `Changes that now use it: demo`, and leaves:
  ```yaml
  preset: mine
    custom
  created: x
  ```
  YAML folds this to `preset: "mine custom"`; subsequent `status --change demo --json` / `show demo --json` exit 1 with `preset_not_linked` for preset `'mine custom'` (linked presets: `mine`). Oracle 2.4.1 emits `preset: >-\n  mine\ncreated: x\n` (exit 0, change remains valid). A block-literal `|−` schema value behaves the same.
- Impact: extract reports success while writing broken active-change metadata that all change-reading consumers reject; not a safe fail-closed error.
- Confidence/evidence: confirmed by direct source trace and oracle comparison; reproduced with both engine and oracle fixtures.
- Correction direction: do not treat a multi-line/block scalar as a one-line replacement. Replace the whole setting span (preserving a valid block/folded scalar or emitting a quoted scalar with the remainder removed), and run expected-vs-actual semantic verification before returning edited metadata (or fail with `preset_edit_failed` before any write). Add block-scalar (`>-`, `|-`) metadata tests asserting the resulting preset still resolves.

### R3-02 — Plain-scalar `[`/`{` in an earlier config setting swallows later top-level settings; extract silently moves nothing (P1, blocking)

- Location: `src/compat/preset_edit.rs:174-214` (`FlowState::feed` counts `[`/`{` anywhere in a line, including YAML plain scalars) and `src/compat/preset_edit.rs:323-385` (`top_level_spans` consumes all following lines while `flow.depth > 0` at `:354-358`); consumed by `src/compat/preset_edit.rs:387-392` (`setting_text`) and `src/compat/preset_cmd.rs:558-570` (extract's moved-setting discovery).
- Contract: `product.md` I14-R6 (moves exactly `rules`, `operations`, `lifecycle`); `project.md:112` (extract plan/moved settings); `project.md:33` (valid YAML editing).
- Trigger/repro (`/tmp/opencode/review3/p8-unbalanced_bracket`):
  ```yaml
  schema: spec-driven
  context: a [ b
  rules:
    proposal: [rule]
  ```
  (`context: a [ b` is valid YAML; oracle accepts it.) `compat openspec preset extract mine <folder>` exits 0 and reports success, but the created preset is only `schema: spec-driven`, while `rules:` remains in the project config:
  ```yaml
  presets:
    - path: /tmp/.../out
      use: [mine]

  context: a [ b
  rules:
    proposal: [rule]
  ```
  Oracle 2.4.1 moves `rules` into the preset and removes it from config. The same defect applies to `operations`/`lifecycle` after such a setting, and to an unmatched `{` in a plain scalar.
- Impact: silent partial extraction and wrong preset/config semantics on valid YAML, with no diagnostic. This is the same editor-span heuristic class as R2-02; the added semantic check does not catch missing moved keys because the moved-key list is derived from the same bad spans.
- Confidence/evidence: reproduced with engine and oracle on identical fixtures; source trace confirms the span swallow.
- Correction direction: derive top-level setting spans and moved-setting text from parsed YAML node ranges (preferred), or only enter flow depth when the value after `:` starts a flow collection and reset quote/comment state per line per YAML rules. Also compare extraction results against parsed top-level config keys so a configured `rules`/`operations`/`lifecycle` cannot be silently left behind. Add tests with plain scalars containing unmatched `[`/`{` before moved settings.

### R3-03 — `context --json` preset-preparation failure root includes an extra `role` key not in the pinned 2.4.1 output (P2, blocking)

- Location: `src/compat/context_cmd.rs:23-31` (`RootOut` has `role`), `:184-195` (prepare failure emits `root: Some(root_out(&resolved))`), `:318-326` (`root_out` always sets `role: "openspec_root"`).
- Contract: `project.md:227` (root-emitting JSON consumers include `context`), `project.md:309` ("tests assert exact lines and JSON key order"); oracle root output for failures is `{path, source, store_id?, binding?}` without `role`.
- Trigger/repro (`/tmp/opencode/review3/p12-eng`): project config with broken local preset link (`presets: [{path: ./missing, use: [one]}]`); run `compat openspec context --json`:
  - Engine root object: `{"path":"…","source":"nearest","role":"openspec_root"}` (with dedicated root: `path, source, store_id, binding, role`).
  - Oracle 2.4.1: `{"path":"…","source":"nearest"}` (or `path, source, store_id, binding` for dedicated).
  - All other preset-preparation failures (`list`, `status --all`, `schemas`, `archive`, `instructions`, `new change`, `validate`, `lifecycle`) matched the oracle in this probe.
- Impact: exact raw JSON output and key order contract regression on the new preset-preparation failure path; tests only assert the diagnostic fields for `context`, not its root shape (`test/i14.rs:3360-3383`).
- Confidence/evidence: direct raw-output diff against pinned 2.4.1; `test/i14.rs:3005-3064` covers only `list`/`status`/`schemas` failure root order.
- Correction direction: serialize the `context` failure root with the shared `RootJson`/no-role shape (success `context` keeps `role` as pinned), and add a raw field-order/absence assertion for `context --json` preset failure (plain and dedicated/bound root).

### R3-04 — `preset extract` writes outside the chosen collection and removes a pre-existing symlink through a dangling preset-file symlink (P1/P2, blocking)

- Location: `src/compat/preset_cmd.rs:555` (`preset_path.exists()` follows symlinks, so a dangling symlink is not detected as an existing entry), `:702-714` (`fs::write(&path, …)` follows the symlink; undo `remove_file_force(&path)` unlinks the symlink, not the target file it just created). No preflight `symlink_metadata`/containment check on `preset_path` or `folder/presets`.
- Contract: `product.md` I14-R3 (preset files must resolve inside the collection after canonicalization; escaping links fail), I14-R6 and `project.md:112-113` (never remove pre-existing files/folders; rollback restores the tree), plus the Engine's accepted local safety model.
- Trigger/repro (`/tmp/opencode/review3/sym-eng`): create target folder with `folder/presets/mine.yaml -> outside/leak.yaml` (dangling symlink), then run `compat openspec preset extract mine <folder>`:
  - Exit 1 with `Error: Couldn't create the preset: Preset 'mine' … can't be read: Path is outside the allowed directory: … Nothing was changed.`
  - `outside/leak.yaml` now exists containing `schema: spec-driven` (the preset write escaped the collection); the pre-existing `folder/presets/mine.yaml` symlink has been deleted; the error claims nothing changed.
  - Oracle 2.4.1 shows the same edge behavior, but the contract's containment/never-remove-pre-existing rules make this a safety/rollback defect in the Engine.
- Impact: an untrusted/pre-existing symlink in the extraction target causes a write outside the selected collection and removes a pre-existing filesystem entry despite the "Nothing was changed" rollback report. A symlinked `folder/presets` directory has the same write-follows-link path (file is removed on undo, but the write still escapes).
- Confidence/evidence: reproduced directly on the assigned snapshot; source confirms `exists()` follows symlinks and `fs::write`/`remove_file` are no-follow-unaware.
- Correction direction: before writing, use `symlink_metadata` on `folder`, `presets`, and `preset_path` and reject any symlink/non-regular escape with the pinned collision/containment error (`There's already a preset named …` or `preset_invalid` outside collection) without touching the entry; verify canonical parent containment; create the preset exclusively (`create_new`/temp+rename without following links) and make undo remove only files actually created by this run. Add dangling-symlink and symlinked-`presets` tests.

## Round-2 findings recheck (independently verified)

- **R2-01 doctor structural health**: fixed. `context_cmd.rs` calls `inspect_openspec_root`, sets `healthy` from inspection, renders `ok|unhealthy`, emits structural diagnostics in `root.status` with `severity,code,message,target?,fix?` order, keeps pointer warnings in `root.status` per the recorded I13-D-13 boundary, and emits doctor failure in `root,store,references,status` order. Probes matched 2.4.1 for missing config, config-not-file, `.yml` healthy, specs/changes/archive non-directories, and healthy roots; dedicated/shared doctor human/binding lines match contract.
- **R2-02 editor spans/semantic equivalence**: partially fixed. Indentless `presets` add/extract, multi-line flow rules extraction, anchor-loss fail-closed, and empty-placeholder comments (including `[] # keep`, `Null # note`) work and semantic verification rejects mismatches; however R3-01/R3-02 above remain (block-scalar metadata replacement and unmatched flow punctuation in plain scalars).
- **R2-03 non-string strict keys**: fixed for tested surfaces. Link/preset unknown fields, numeric `operations` keys/unknown fields, and non-string store-map keys are rejected consistently by root, pointer/init, doctor, and register; operation-key literal differs only for YAML null key (see N3-01).
- **R2-04 `status --all --json`**: fixed. Success `Status` fields and failure `{changeName,status}` order match oracle raw output; human failures print on stdout with `✗`. Probe diff against 2.4.1 matched except the recorded skip_specs human rendering divergence.
- **R2-05 diagnostic/error JSON ordering**: fixed for preset/root/change-load/bind/doctor diagnostics; raw-order probes match oracle for list/status/schemas/context diagnostic fields, bind/unbind, doctor failure, and `status --all`. Only the `context` failure root extra `role` remains (R3-03).
- **Verify B1..B4**: `cargo fmt --all --check` exit 0; schema subcommands emit dedicated banner; dedicated failure root key order fixed; empty `presets` header comment relocation and uppercase `Null` add/extract fixed (but see N3-01 for `!!null`/BOM).
- **Round-2 notes**: quoted block lifecycle and init/root agreement fixed; extract forgiving config warnings emitted and tested; `config --help` profile wording fixed; malformed-`presets` key detection matches matching-quote/no-indent rules. Residual YAML/evidence notes below.

## Non-blocking findings

### N3-01 — Residual valid-YAML/parser edge deviations (P3)

- **UTF-8 BOM config extract fails**: `src/compat/preset_edit.rs:330-341` decodes the first key from the raw line (including BOM), so `schema` is not found even though `file_start_len` (`:394-439`) handles BOM. Config `\uFEFFschema: spec-driven\nrules:\n  proposal: [rule]\ncontext: stay\n` + `preset extract mine <folder>` exits 1 `Couldn't edit … automatically.` while 2.4.1 succeeds (probe `/tmp/opencode/review3/e-eng` vs `e-ora`). Add path works for BOM configs.
- **`presets: !!null`** is read as a non-list (`preset_link_invalid` `must be a list`) by `read_preset_links` (`src/compat/presets.rs:500` + `src/compat/yaml.rs:150-155` only recognizes `null`/`~` representation), while 2.4.1 treats it as empty and `preset add` succeeds (probe `/tmp/opencode/review3/f-*`). Uppercase `Null` works; `!!null` remains broken.
- **Multi-line empty flow `presets: [\n]`** fails the YAML parser/root resolution as `invalid_store_pointer … the config file could not be read as YAML` (`src/compat/root.rs:340` `read_store_pointer`), while 2.4.1 parses it and `preset add` succeeds (probe `/tmp/opencode/review3/ml-*`). Same parser gap may affect other multi-line empty flow collections.
- **Uniformly indented root YAML** (`  schema: …\n  rules: …`): extract returns `preset_extract_failed` with an invalid-preset parse message from the run step instead of oracle's `preset_edit_failed` (`Couldn't edit … automatically.`); nothing is changed, but the error code/message is misleading because indentation is carried into the generated preset (`/tmp/opencode/review3/p7-indented_root`).
- **Document-header comment placement**: with `---\n# c\n\nschema: …`, `preset add` inserts the new `presets` block immediately after `---` before `# c` (comments preserved but ordered differently from 2.4.1, which keeps `# c` above presets); `file_start_len:414-420` returns at `---` instead of consuming header comments/blank lines.
- **YAML null operation key literal**: preset `operations: { null: { guidance: [x] } }` rejects correctly but reports `Unknown operation ID 'null'` where 2.4.1 reports `Unknown operation ID ''` (`src/compat/presets.rs:669-675,853-861`).

### N3-02 — Tests and evidence precision (P3)

- `test/i14.rs:3272-3275` init assertion accepts `contains("store_pointer_invalid") || contains("invalid") || contains("Error:")`, which would pass on any error/partial output; actual init output matches oracle (`store_pointer_invalid` message), but the test does not assert it.
- `test/i14.rs:3236-3240` anchor-loss assertion accepts either `Couldn't edit` or `Couldn't read` despite its comment claiming an edit error; current behavior is `Couldn't edit`, but the test would conceal a regression to a read error.
- `test/i14.rs:3360-3383` asserts only diagnostic field order for `context --json`, not its failure root shape/order (would have caught R3-03); `tree_bytes` (`:2365-2384`) records file bytes/modes only, not directory modes, so the evidence phrase "mode+byte tree comparison" overstates coverage of directory modes.
- `implementation-evidence.md:66-71` lists round-2 corrections accurately for tests that exist, but no test covers the metadata block-scalar corruption (R3-01), unmatched flow punctuation in plain scalars (R3-02), or dangling target symlinks (R3-04); the anchor test remains permissive.
- Schema subcommand observation: `src/compat/schema_cmd.rs:966` now calls `prepare_for_root` for `schema which|validate|fork|init|templates`, so a broken local preset link makes these commands exit 1 (`preset_collection_missing`) where 2.4.1 schema commands use cwd and succeed; with `--json` they print human `Error:/Fix:` on stderr and empty stdout. This follows the round-1/2 contract interpretation that root-resolving schema commands prepare presets, so it is recorded as an oracle divergence/observation rather than a blocker.

## Checks executed

- On the assigned snapshot (`source=1370f0…`, `all=1863098…`, HEAD `192305c…`):
  - `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` -> reproduced exact assigned source/whole/HEAD/change fingerprints.
  - `cargo fmt --all --check` -> exit 0; `git diff --check` -> exit 0.
  - `cargo build --locked --quiet` -> exit 0; `cargo test --locked --test i14 --quiet` -> 51 passed; `cargo test --locked --quiet` -> exit 0 (all targets passed); `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` -> 5 passed.
  - `bash scripts/verify.sh` -> exit 0.
  - Targeted engine-vs-oracle probes under `/tmp/opencode/review3/` using pinned `/tmp/opencode/openspec-2.4.1` (`probe1`–`probe15`): doctor shapes; indentless/flow/comment/CRLF/BOM/header/placeholder edits; unbalanced flow punctuation; extract metadata block scalars; preset error matrix; update asks truth table/error document; preset-preparation failure raw JSON across list/status/schemas/context/archive/instructions/new/validate/lifecycle/show; context failure root shape; dedicated bind/doctor/banner; non-string key strictness; extract symlink containment.
- Not executed/claimed in this round: full differential harness (prior evidence records preflight pass and timeout, not a pass), native Windows/macOS runtime, CI, Linux/Windows-target clippy/check, host/model trials, or semantic agent compliance. Test/verify script pass does not cover R3-01..R3-04.

## PDSA summary

- **Plan:** Re-review the corrected round-3 snapshot `1370f0…` against contract R1–R15, round-2 findings, and pinned 2.4.1 oracle, focusing on editor semantics, exact raw JSON order/shape, doctor health, strict non-string keys, safety containment, rollback/evidence accuracy, and test effectiveness.
- **Do:** Read changed/new source and tests, re-ran formatting/full Rust suite/strict parity/verify.sh, and ran isolated engine-vs-oracle probes covering all round-2 fixes plus adversarial YAML/JSON/symlink shapes.
- **Study:** Round-2 blockers and verify-02 findings are largely fixed with meaningful raw-order tests, but four blocking defects remain: metadata block-scalar corruption and silent partial extract on plain-scalar flow punctuation (valid YAML, successful exit), an extra `role` key in `context` preset-failure JSON, and target-symlink write escape/pre-existing symlink removal during extract. Additional valid-YAML parser/editor edges and weak assertions remain.
- **Act:** No source/test/contract/run-record/events edits made; report findings to orchestrator/implementer. Re-review the next corrected snapshot and verify raw outputs plus the new edge tests in one batch.

**Lesson candidate (English, for orchestrator to record):** Context: round-2 editor and JSON-order fixes were added with new tests and evidence claiming all round-2 findings resolved. Evidence: assigned snapshot `1370f0…`/`1863098…`, `cargo fmt`, full `cargo test --locked` (51 I14), strict parity, and `scripts/verify.sh` all pass, yet valid YAML shapes still fail or produce wrong output (`schema: >-` active-change metadata corrupted to `preset: "mine custom"`; plain scalar `context: a [ b` makes extract silently skip `rules`; dangling `presets/mine.yaml` symlink leaks a write outside the chosen folder while reporting nothing changed), and `context --json` failure root carries an extra `role` field versus the oracle. Cause (high confidence): line/state heuristics (`FlowState`, first-line-only `replace_setting_scalar`) were patched at reported trigger shapes without deriving spans from the YAML AST or semantically verifying replaced values, and tests assert parsed JSON values/flexible substrings rather than exact raw documents and pre-existing symlink states. Correction/result: pending implementer fixes; round-2 doctor health, non-string keys, status entry order, and diagnostic order verified fixed. Prevention: derive editor ranges from parsed YAML node ranges or reject unsupported shapes before any write; make failure-path raw JSON tests assert full root key sets/order (including absence of fields); add adversarial fixtures for block scalars, flow punctuation in plain scalars, dangling symlinks, BOM/tagged nulls, and assert exact pinned diagnostics. Applicability limits: local Linux deterministic probes against pinned 2.4.1; no native Windows/macOS, CI, differential harness, or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `1370f0daec64d7bf55174b7434a68178357279c2bb145a32c8bb1ffb9b8f6330`
- Reviewed whole snapshot (before this report): `1863098dcc8946dac8cafe510d1bd99e4e66c0e77c98f2eee8a672b534de15e3`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
