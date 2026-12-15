# Independent code review — I14-T11 round 2 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 8 (`docs/agents/runs/engine-i14-presets-store/run.json`, state VERIFY)
- Reviewer role: `factory-reviewer` (independent, read-only except this report file)
- Governing contract: `pentapro/changes/openspec-presets-store/` (`product.md` I14-R1..R15, `project.md`, `proof.md`, `process.md`, `oracle-matrix.md`)
- Assigned snapshot:
  - Input source snapshot: `9c5f3d13e9a9fdb97aeecb51db803d8e837e6e5648c3d4dbb010c42309c34dd0`
  - Whole snapshot: `c060711042b62c7f152f08ec4245a487fb1313fa9bcfb8dfa917454ff8b0ebeb`
  - Base/HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Scope: uncommitted source changes in `src/`, new `src/compat/{presets.rs,preset_cmd.rs,preset_edit.rs}`, `src/compat/store/{binding.rs,bind.rs}`, `test/i14.rs`, asset/registry/parity artifacts and scripts, and affected command surfaces. No source, test, contract, `run.json`, or `events.jsonl` files were modified by this review.
- Invocation ID: not supplied in the dispatch packet; the run event labels this dispatch `i14-review-02`. Shared invocation events were not written (orchestrator owns them).
- Prior context read: `review-i14-01.md`, `verify-i14-01.md`, `implementation-evidence.md`; each round-1 claim below was rechecked against current code/tests rather than accepted from those reports.

## Snapshot freshness note (important)

The working tree changed **during** this review. Another session modified `src/compat/list_cmd.rs`, `schema_cmd.rs`, `status_cmd.rs`, `preset_edit.rs`, `integrations/pointer.rs`, `presets.rs`, and `test/i14.rs` at 19:21–19:23 local time (after this review was dispatched at 19:04). The concurrent snapshot observed at the end of the review was:

- Observed source snapshot: `1c282b2bafd9392e10635eeddf163f0074f507eb08268454e4aabe48b6a4f560`
- Observed whole snapshot: `29a948099903ff660eb3583699d64a27ead645512e8c7452162550a57e8a2925` (before this report was added)
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

The concurrent edits appear to address verify-02 findings B1–B4/N-01/N-02(flow)/N-03(link and preset fields)/N-04(operations suffix). They did **not** resolve R2-01..R2-05 below; those were rechecked on both the assigned snapshot and the concurrent tree. This report's verdict is for the assigned snapshot as required, with the concurrent-tree status called out explicitly.

## Verdict

**FAIL** — five remaining blocking findings on the assigned snapshot, all still reproducible on the concurrent tree (except where noted), plus non-blocking residuals and evidence gaps. The assigned snapshot also had the four blocking findings reported independently by `verify-i14-02` (B1 formatting, B2 schema-command dedicated banner, B3 dedicated-failure root key order, B4 empty-placeholder comment/uppercase-null); those were present when reviewed and were concurrently addressed after dispatch (see the note before "Checks executed").

## Blocking findings

### R2-01 — `doctor` hardcodes `healthy: true` and never performs the resolved-root inspection (P1, blocking)

- Location: `src/compat/context_cmd.rs:500-534` (`DoctorRoot { healthy: true, status: root_status.clone() }`; `root_status` contains only pointer warnings), `src/compat/context_cmd.rs:551` (human always prints `  OpenSpec root: ok`). `compat/store/inspect.rs` already provides `inspect_openspec_root`, but `cli_doctor` never calls it.
- Contract: `project.md:231` ("`healthy` comes from the resolved root inspection"; `root.status` diagnostics shape `{severity,code,message,target?,fix?}`), `project.md:233` (human `OpenSpec root: ok|unhealthy`), I14-R12.
- Trigger/repro (`/tmp/opencode/review2/d2`): directory has `openspec/changes/` and no config file. `compat openspec doctor --json` returns:
  ```json
  {"root":{"path":".../d2","source":"nearest","healthy":true,"status":[]},"store":null,"references":[],"status":[]}
  ```
  exit 0. Oracle 2.4.1 returns `healthy:false`, `root.status:[{"severity":"error","code":"openspec_config_missing","message":"Missing openspec/config.yaml or openspec/config.yml.","target":"openspec.config"}]`. Human mode prints `OpenSpec root: ok` instead of `unhealthy`; no structural diagnostic is rendered.
- Impact: `doctor` gives false health for incomplete/broken roots (missing config, mis-shaped `openspec/`, missing/unhealthy structural fields) despite the contract explicitly requiring resolved-root inspection. This is not the recorded I13-D-13 reference-health divergence (that divergence covers `store`/`references`/pointer-warning placement only).
- Confidence/evidence: confirmed by direct probe against the pinned 2.4.1 build; source clearly hardcodes `true`/`ok`.
- Correction direction: compute `(healthy, diagnostics)` from `compat::store::inspect::inspect_openspec_root(&resolved.path)`; serialize diagnostics in contract field order; append the existing pointer warning to `root.status` per the recorded divergence; derive the human line from `healthy`; add tests for missing config, non-directory openspec paths, and healthy roots.
- Regression check: `doctor --json`/human on a project with only `openspec/changes`, one with `openspec/config.yaml` as a directory, and a healthy project; ensure existing pointer-warning placement and store metadata/binding lines remain.

### R2-02 — Preset config editor still fails valid indentless sequences and multi-line flow settings; lacks semantic-equivalence validation (P1, blocking)

- Location: `src/compat/preset_edit.rs:182-234` (`top_level_spans` stops a setting at the first non-comment line with `indent <= base`, so a valid indentless block sequence under `presets:` is excluded), `:530-553` (`block_item_ranges` requires item indent `> key_indent`), `:58-73` (`validate_editable` only checks parseability/mapping/flow-root), `:293-364` (`change_settings` only reparses the result; no upstream expected-vs-actual semantic comparison), `:678-760` (`edit_add_presets`), `:762-829` (`edit_extract_config`).
- Contract: `project.md:9` (`flow/anchors/aliases/duplicate keys -> preset_edit_failed`), `:97` (append to an existing same-folder entry preserving order; existing bytes/comments/unrelated keys survive; unsafe YAML fails with pinned `Couldn't edit <file> automatically.` / `Edit it by hand.` or YAML-fix variant), `:112` (extract edits); I14-R4/R6; R-01 correction direction explicitly asked for semantic-equivalence verification.
- Trigger/repro A (indentless valid YAML, `/tmp/opencode/review2/p2`):
  ```yaml
  schema: spec-driven
  presets:
  - path: ../../coll
    use: [one]
  ```
  `compat openspec preset add two ../coll` exits 1:
  ```text
  Error: Couldn't read .../openspec/config.yaml: malformed YAML: while parsing a block mapping, did not find expected key at byte 67 line 5 column 3
  Fix: Fix the YAML in .../openspec/config.yaml.
  ```
  The config is unchanged. Oracle 2.4.1 exits 0 and rewrites `use: [one, two]` preserving the indentless sequence/order. `preset extract` on the same shape (`p2b`) fails identically.
- Trigger/repro B (multi-line flow setting, `/tmp/opencode/review2/p5`):
  ```yaml
  schema: spec-driven
  rules: {
    proposal: [rule]
  }
  context: keep
  ```
  `compat openspec preset extract mine <folder>` exits 1 with `Couldn't read ... malformed YAML: misplaced bracket ...` / `Fix the YAML ...`; oracle exits 0 and extracts `rules` into the preset. The contract permits refusing unsupported flow syntax, but expects the `preset_edit_failed` `Couldn't edit ... automatically.` / `Edit it by hand.` variant, not a parse error claiming the original file is unreadable (the edit produced invalid YAML because the span excluded the closing brace).
- Impact: valid simple YAML configurations cannot be linked or extracted; diagnostics are misleading; the missing semantic check leaves line-heuristic edits dependent only on reparsing and is the same defect class as round-1 R-01 (only comments inside block lists were fixed).
- Confidence/evidence: both reproduced on the assigned snapshot and rechecked on the concurrent tree; source confirms no semantic comparison.
- Correction direction: derive setting/item spans from parsed YAML node ranges (or handle indentless sequences and multi-line flow nodes) and add upstream-style expected-vs-actual comparison before returning edited text; return the pinned cannot-edit error for unsupported shapes; add tests for indentless add/extract, multi-line flow extraction/refusal, and semantic mismatch rejection.
- Regression check: `preset add`/`extract` on indentless `presets`, comments/CRLF, block/flow `use`, multi-line `rules`/`operations`/`lifecycle`, and a config where an edit would drop an anchor used elsewhere (must fail closed).

### R2-03 — Non-string YAML keys still bypass strict preset and store-map validation (P1/P2, blocking)

- Location: `src/compat/presets.rs:848-855` (operation key loop does `let Some(operation) = yaml::scalar_str(key) else { continue; };`, silently skipping numeric/non-string operation IDs); `src/compat/root.rs:297-331` (unknown-key check at `:317-320` uses `filter_map(scalar_str)`, so non-string unknown map keys are ignored); `src/compat/integrations/pointer.rs:294-335` (concurrent tree changed non-string map keys to `continue`, so init now accepts the same invalid map).
- Contract: `product.md` R2/R3/R10; `project.md:32-44` (strict link keys), `:70-72` (preset allowed fields only; strict preset parser), `:157-170` (store map: object with any key besides `id`/`checkout` -> `invalid_map`), proof test plan lines 24/39; oracle strict behavior.
- Trigger/repro 1 (preset operation key, `/tmp/opencode/review2/p14`): preset `presets/badop.yaml`:
  ```yaml
  schema: spec-driven
  operations:
    1:
      guidance: [x]
  ```
  linked from config; `compat openspec list --json` exits 0 and returns no error (operation skipped), while oracle exits 1 `preset_invalid`: `Preset 'badop' from ... isn't valid: Unknown operation ID '1'. Supported operation IDs: apply, archive`.
- Trigger/repro 2 (store map non-string key, `/tmp/opencode/review2/c6`): config `store:\n  id: team\n  1: extra\n` (a config-only project). On assigned snapshot, `list --json` accepted the map and tried `no_registered_stores` while `init --tools none` rejected `invalid_map` (cross-consumer disagreement); after the concurrent pointer edit, both accept the invalid map (`list --json` reaches `no_registered_stores`, `init --tools none` succeeds). Oracle 2.4.1 rejects both with `invalid_store_pointer` / `a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'`.
- Impact: invalid preset/store declarations are accepted instead of failing with pinned diagnostics; strict unknown-key/operation checks are incomplete (the new concurrent test `preset_non_string_keys_are_strict_unknown_fields` covers link/preset top-level fields only and misses operations and store maps).
- Confidence/evidence: reproduced on assigned snapshot and rechecked on concurrent tree; oracle comparison confirmed.
- Correction direction: apply JS-equivalent key stringification (`js_string`) to operations keys and all map unknown-key checks (including store map keys in root and pointer), rejecting non-string/unknown keys as `preset_invalid` / `invalid_map`; add numeric-key tests for operations and `store` maps across root/init/register/setup.
- Regression check: link entry numeric unknown key, preset file numeric field, `operations` numeric key, `operations.apply` numeric unknown field, `store` map numeric key through `list`, `init`, `store register`, and `doctor`.

### R2-04 — `status --all --json` success entries reorder every Status field alphabetically (P2, blocking)

- Location: `src/compat/status_cmd.rs:195-215`; specifically `entries.push(serde_json::to_value(&status).expect(...))` at `:202`. The base implementation serialized `Vec<Status>` directly; I14 changed `AllStatus.changes` to `Vec<Value>` to hold failure entries, and `to_value` converts the struct into a `serde_json::Map` (BTreeMap without `preserve_order`), sorting keys alphabetically.
- Contract: `project.md:309` ("tests assert exact lines and JSON key order"), I14-R7 (`status --all` per-change resolution); oracle status entry property order `changeName, schemaName, preset?, planningHome, changeRoot, artifactPaths, ...`.
- Trigger/repro (`/tmp/opencode/review2/p20`, one active change):
  - `compat openspec status --all --json` first change object begins `"actionContext"`, `"applyRequires"`, `"artifactPaths"`, `"artifacts"`, `"changeName"`, ... (alphabetical).
  - Oracle 2.4.1 begins `"changeName": "demo"`, `"schemaName": "spec-driven"`, `"planningHome"`, `"changeRoot"`, ... .
- Impact: exact JSON output contract regression introduced by the I14 `status --all` change; tests parse into `serde_json::Value` (sorted maps) and only assert codes, so this is invisible to the suite.
- Confidence/evidence: directly reproduced against oracle; `serde_json` is compiled without `preserve_order`.
- Correction direction: define a serializable entry type that preserves success `Status` field order and failure `{changeName,status}` order (or stream/untagged enum), rather than converting to `Value`; add a raw-text or ordered-key test for `status --all --json`.
- Regression check: `status --all --json` with one valid change, one preset-error change, and mixed success/failure; verify key order and exit 1 on failure.

### R2-05 — Error/diagnostic JSON key order is still alphabetical across preset and root errors (P2, blocking)

- Location:
  - `src/compat/presets.rs:48-61` (`PresetError::diagnostic()` builds with `serde_json::json!`, sorting keys to `code, fix, message, severity, target`).
  - `src/compat/view.rs:132-145` (`ChangeLoadError::status_value()` same pattern).
  - Root-error entries via `json!` in `src/compat/list_cmd.rs:176-194`, `schema_cmd.rs:118-136`, `status_cmd.rs:333-343`, `context_cmd.rs:80-95`, `legacy_cmd.rs:76-92`, `instructions_cmd.rs:1097-1112`, `lifecycle_cmd.rs:200-213`.
  - `src/compat/store/bind.rs:47-60` (`BindError::diagnostic`).
  - `src/compat/context_cmd.rs:482-487` (doctor failure payload outer keys serialize `references, root, status, store` instead of contract `root, store, references, status`).
- Contract: `project.md:255,309` (diagnostic field shape/order; "tests assert exact lines and JSON key order"), I14-R10/R12; oracle order is `severity, code, message, target?, fix?` for preset/root/store diagnostics and doctor failure order `root, store, references, status`. (Concurrent edits fixed only the embedded root `RootJson` order in list/status/schemas preset failures, not diagnostic objects or root-resolution failures.)
- Trigger/repro:
  - Current `compat openspec list --json` with `presets: [{path: ./missing, use: [one]}]` emits status keys `code, fix, message, severity, target`; oracle emits `severity, code, message, target, fix`. Same for `status --all --json`, `schemas --json`, `context --json`, legacy `change list/show/validate`, `instructions` failures, lifecycle failures, store bind/unbind failures.
  - Current `compat openspec doctor --json` outside a root emits keys `references, root, status, store`; oracle/contract order is `root, store, references, status`.
  - New test `schema_commands_print_dedicated_store_banner_and_dedicated_failure_key_order` checks only the root substring order; status/diagnostic order remains untested because tests decode into `serde_json::Value`.
- Impact: pinned JSON output order is wrong across many new preset/store/doctor error paths; consumers/tests relying on ordered output see different documents. Round-1 R-10 fixed root key serialization for success paths; its failure-path counterpart was only partially addressed concurrently and diagnostic ordering was missed.
- Confidence/evidence: source plus current raw-output probes; oracle raw outputs compared.
- Correction direction: replace `json!`-built diagnostic objects with a shared `Serialize` struct in field order (`severity, code, message, target?, fix?, recovery?`) for `PresetError`, `ChangeLoadError`, `RootError` entries, `BindError`, and pointer/doctor diagnostics; serialize doctor failure payload with a struct in `root, store, references, status` order; add raw-text key-order tests.
- Regression check: ordered-key assertions for list/status/schemas/context/legacy/instructions/lifecycle/store doctor and bind errors, doctor failure JSON, and `status --all` entries.

## Additional assigned-snapshot blocking findings (concurrently addressed after dispatch)

These were present on assigned snapshot `9c5f…` and were independently confirmed from its source/behavior; the concurrent edits at 19:21–19:23 appear to address them in the working tree. They are not counted as remaining blockers on the concurrent tree, but they are part of why the assigned snapshot itself is FAIL:

- **Schema `which`/`validate`/`templates`/`fork`/`init` omitted dedicated-store banner** (`schema_cmd::project_root()` returned only `resolved.path` in assigned snapshot): matches verify-02 B2. Current source adds `root::emit_banner(&resolved, json)` in `schema_cmd.rs:972` and a test; current tree recheck was constrained by an unrelated bind setup error in my probe, but source/test indicate fixed.
- **Preset-failure root JSON reordering (`list`/`status`/`schemas`)** on assigned snapshot (`RootJson` embedded in `json!` sorted `binding,path,source,store_id`) — matches verify-02 B3. Current source adds `PresetFailure`/`PresetAllFailure`/`SchemasFailure` structs preserving `path,source,store_id,binding`; R2-05 diagnostics still remain.
- **Empty `presets: [] # comment` header comment loss and uppercase `Null` placeholder rejection** — reproduced on assigned snapshot (`P3`/`P11`: `preset add one ../coll` / `extract` dropped `# keep`; oracle retained `  # keep`). Current `preset_edit.rs:463-489` preserves the comment and normalizes case-insensitively; the new `test/i14.rs:2890` test passes on the current tree (44 I14 tests).
- **`cargo fmt --all --check` failure** on assigned snapshot's `test/i14.rs` formatting — reported by verify-02 B1; the assigned source at `test/i14.rs:870-873` had the multi-line assertion layout. Not independently rerun before the concurrent edits; current tree `cargo fmt --all --check` exits 0.

## Non-blocking findings

### N2-01 — Duplicate store-pointer parser still disagrees with root resolution for quoted block malformed lifecycle (P3, non-blocking)

- Location: `src/compat/integrations/pointer.rs:233-281` (`forgiving_without_lifecycle` still uses `trimmed.starts_with("lifecycle:")` at `:270`, only handling unquoted line-oriented keys; concurrent edit added flow-mapping handling but not quoted block keys).
- Contract: I14-R10 ("All pointer consumers must agree: root resolution, `init` pointer guard, store setup/register pointer refusal, lifecycle pointer-only detection, and general config reader").
- Repro (`/tmp/opencode/review2/c7`, registered `team` store): config `store: team\n"lifecycle": *missing\n`. `compat openspec list --json` resolves the store (exit 0, `root.store_id=team`), while `compat openspec init --tools none` exits 1 `The store declaration ... is invalid (the config file could not be read as YAML)`. Oracle 2.4.1 `init --tools none` succeeds. Flow-mapping variant `{schema: spec-driven, store: team, lifecycle: *missing}` now succeeds on the concurrent tree after the pointer edit.
- Impact: an `init`/pointer consumer rejects a config shape that root resolution accepts; malformed-lifecycle tolerance is not shared. Previously noted as verify N-02; fix was partial.
- Correction direction: reuse one shared forgiving-config classifier (expose `project_config::forgiving_config_text`/root classifier) instead of a second line-oriented implementation; handle quoted/`?`/spaced lifecycle keys; add quoted block lifecycle test.

### N2-02 — `status --all` human failure output goes to stderr with a different marker; no-active `--schema` validation differs from oracle (P3, non-blocking)

- Location: `src/compat/status_cmd.rs:219-222` prints per-change failures via `eprintln!("\u{1b}[31m\u{2716}\u{1b}[39m {name}: ...")`; oracle prints `✗ <name>: ...` on stdout within the status sequence (`printStatusText` loop uses `console.log`, marker U+2717).
- Repro `/tmp/opencode/review2/s11`: one change with `preset: gone`; `compat openspec status --all` exits 1 with stdout empty and stderr containing the colored `✖ demo: ...`; oracle exits 1 with stdout containing `✗ demo: ...` and only the loading line on stderr. Mixed success/failure human output also splits blank lines across streams.
- Adjacent inherited difference: `compat openspec status --all --schema bogus --json` with no active changes returns exit 0 `{changes:[],message:"No active changes.",root}` (branch at `status_cmd.rs:170-192` runs before any `--all` schema validation), while oracle exits 1 with `change_error` `Schema 'bogus' not found...`. This ordering existed in the base I13 implementation as well, so it is not counted as an I14 blocker, but it is still an observable status contract difference.
- Correction direction: print human failures on stdout with oracle marker/order, and if parity is desired, move the no-active branch after `--all --schema` validation; add channel/marker assertions.

### N2-03 — Extract forgiving-config warnings and evidence/test claims exceed executed coverage (P3, non-blocking)

- `preset extract` with invalid `context`/`schema` project fields succeeds silently, whereas oracle 2.4.1 prints the I13 forgiving warnings to stderr (`Invalid 'context' field in config (must be string)`, `Invalid 'schema' field in config (must be non-empty string)`) — probe `/tmp/opencode/review2/w14`. Contract I14-R8 says project settings keep I13 forgiving warning behavior outside strict extract validation; wording is arguable, so non-blocking, but align with oracle or document.
- `implementation-evidence.md:34` claims tests cover "context-and-schema non-overvalidation"; `test/i14.rs:2153` `preset_extract_ignores_invalid_context_and_schema_types` only tests `context: 123`, >50 KiB context, and malformed rules; it never asserts an invalid `schema` type/name (probe13 confirms behavior matches oracle apart from warnings).
- `implementation-evidence.md:34` claims "extract rollback after config, metadata, schema-copy and final-removal write failures"; `test/i14.rs:2802` (`preset_extract_rolls_back_schema_copy_and_original_removal_failures`) actually injects a preset-file write failure (read-only `presets/`) after a successful schema copy, and a final-removal failure; there is no schema-copy-step failure injection. `preset_extract_incomplete` is only tested with synthetic `Step` markers in `preset_cmd.rs:913-965`, not a real filesystem undo failure, and `tree_bytes` (`test/i14.rs:2343-2366`) compares bytes only, not modes despite `proof.md:33` requiring "tree/bytes/modes".
- `implementation-evidence.md:55` claims N-02 pointer lifecycle tolerance matches root resolution; quoted block lifecycle still differs (N2-01).

### N2-04 — Minor stale/looser exact-output edges (P3, non-blocking)

- Top-level `config --help` (`src/compat/config_cmd.rs:1021`) still prints `profile [core]   Select a workflow profile`, while 2.4.1 (and `config profile --help` at `:835-837`) uses `profile [name]` / `Configure workflow profile (interactive picker, or by name)`. The completion registry/asset data were updated; the parent help text was not.
- Malformed-YAML `presets` detection regex (`src/compat/presets.rs:445-450`) still accepts leading indentation and mismatched quotes versus upstream `^(['"]?)presets\1\s*:`, so a malformed document with a nested `presets:` line can produce `preset_link_invalid` where upstream returns no links (prior N-03/N-05 residual).

## Round-1 recheck (assigned snapshot, independently verified)

- **R-01..R-13**: R-01 comment-in-block/link order fixed (comment inside block, same-folder append, order/default; CRLF preserved); R-02 lowercase `[]`/`[ ]`/`null`/`~` add/extract fixed (uppercase/case/null spellings fixed concurrently); R-03 extract validates only `rules`/`operations` + lifecycle and leaves context/schema untouched; R-04/R-05 unreadable/non-UTF-8/symlink-escaping configs fail closed with no writes; R-06 template file/directory symlink containment enforced during preparation; R-07 `.yaml` suffix rejected consistently in `new change`, `instructions create`, and project config schema; R-08 metadata-only scaffolded changes resolve presets across `show`/`validate`/`archive`/legacy; R-09 status no-active-changes success root/message/human fixed; R-10 non-store root optionals omitted (dedicated failure root order was assigned-snapshot B3, fixed concurrently; diagnostic order remains R2-05); R-11 archived/legacy/list/view task progress uses preset schema dir; R-12 repo URL grammar matches pinned 2.4.1 short-SSH/HTTPS/credentials rules; R-13 rollback/incomplete tests added (coverage caveats N2-03).
- **V1–V8**: independently rechecked URL grammar, empty presets editing, extract strict validation scope, `skip_specs` POSIX normalization (`specs/.` matches Node normalize -> `"specs"`), preset-command dedicated banner, root optionals omission, non-string `use` literal, and rollback/incomplete tests. Schema subcommand banner and dedicated root field order were assigned-snapshot residuals fixed concurrently (verify-02 B2/B3); formatting gate was fixed concurrently (B1); header comment loss fixed concurrently (B4).

## Checks executed

- On assigned snapshot (`9c5f…`) before the concurrent edits:
  - `cargo build --locked` -> exit 0.
  - `cargo test --locked --test i14 --quiet` -> 41 passed.
  - Targeted CLI probes against `/home/dever/workspace/teknolista/pentapro/target/debug/pentapro` in `/tmp/opencode/review2/` and pinned oracle `/tmp/opencode/openspec-2.4.1` (scripts `review2-probe*.sh`, including P1–P20): comments/empty placeholders, indentless/flow edits, URLs, extract scope, config safety, template symlinks, scaffolded consumers, archive/list/status shapes, store pointer/register/bind/doctor flows, update asks, version/registry. Key assigned-snapshot reproductions: `P2/P2b` indentless add/extract failures, `P5` flow rules extract failure, `P14` numeric operation key accepted, `P17` diagnostic key ordering, `P11` status --all human channel, `C6` root/pointer map disagreement, `C7` pointer quoted-lifecycle disagreement, `D2` doctor healthy true, `P3/P11` header comment deletion.
- On concurrent working tree (`1c282b2b…` / `29a948…`, after 19:23, source mtimes stable):
  - `cargo fmt --all --check` -> exit 0; `git diff --check` -> exit 0.
  - `cargo build --locked --quiet && cargo test --locked --test i14 --quiet` -> 44 passed (new comment/banner-key-order/non-string-key tests included).
  - `cargo test --locked --quiet` -> exit 0; all 24 targets passed (746 tests total).
  - `bash scripts/verify.sh` -> exit 0.
  - Rechecked remaining blockers on this tree: `D2` still `healthy:true`; `P2/P2b` indentless add/extract still fail; `P5` multi-line flow extract still fails; `P17` diagnostic key order still alphabetical; `P14` numeric operation key still accepted; `C6` store map numeric key accepted by root and init; `P20` status --all keys still alphabetical; `C7` quoted block lifecycle still makes `init` fail.
- Not executed/claimed: full differential harness, native Windows/macOS runtime, CI, host/model trials, semantic agent compliance. `scripts/verify.sh`/Cargo tests passing do not cover R2-01..R2-05.

## PDSA summary

- **Plan:** Assess assigned snapshot `9c5f…`/`c060…` against contract R1–R15, prior round-1 findings and pinned 2.4.1 oracle; independently verify fixes, exact outputs/errors, safety/containment, cross-command consistency, and test/evidence claims.
- **Do:** Read changed source/new files and concurrent diff, ran assigned-snapshot build/tests and targeted oracle probes, then observed concurrent tree changes and reran fmt/diff/tests/verify and targeted probes.
- **Study:** Round-1 implementation findings are substantially fixed; assigned snapshot still failed on formatting/banner/root-order/comment loss (concurrently addressed), and both snapshots still fail on doctor structural health, editor span/semantic handling, non-string strict keys, `status --all` JSON entry ordering, and diagnostic/error JSON ordering. Evidence excludes some claimed modes/schema-type coverage.
- **Act:** No source/test/contract/run-record/events edits made; report findings to orchestrator/implementer. Re-review the next stable snapshot after fixes and verify exact raw outputs against the oracle.

**Lesson candidate (English, for orchestrator to record):** Context: compatibility implementation reviewed in parallel with independent verification; another session edited source mid-review. Evidence: assigned snapshot `9c5f…`/`c060…`, concurrent tree `1c282b…`/`29a948…`; `cargo test`/verify green while probes still found doctor's hardcoded `healthy:true`, editor failures on valid indentless/flow YAML, numeric-key strictness gaps, and alphabetical JSON field order from `serde_json::to_value`/`json!`; evidence claimed schema-type/rollback-mode coverage not present in tests. Cause (high confidence): tests parse JSON into unordered `Value` maps and exercise only happy-path/standard-placeholder shapes, while relying on shared `json!`/heuristic spans instead of serializable structs and parser-range checks. Correction/result: pending implementer fixes; concurrent fixes resolved formatting, schema banner, root field order, and header-comment/null-spelling edges. Prevention: for each output claim add raw-text key-order/field-order assertions and derive edge fixtures from oracle parser/edit branch cases; keep one shared classifier/editor helper instead of duplicated heuristics; freeze the reviewed snapshot/fingerprint before dispatching independent reviewers so concurrent edits cannot make assigned reports stale. Applicability limits: local Linux oracle probes and structural/behavior tests; no native Windows/macOS, CI or full differential run.

## Reviewed snapshot / final

- Assigned source snapshot reviewed: `9c5f3d13e9a9fdb97aeecb51db803d8e837e6e5648c3d4dbb010c42309c34dd0`
- Assigned whole snapshot: `c060711042b62c7f152f08ec4245a487fb1313fa9bcfb8dfa917454ff8b0ebeb`
- Observed concurrent source/whole snapshot at final check (before this report): `1c282b2bafd9392e10635eeddf163f0074f507eb08268454e4aabe48b6a4f560` / `29a948099903ff660eb3583699d64a27ead645512e8c7452162550a57e8a2925`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
