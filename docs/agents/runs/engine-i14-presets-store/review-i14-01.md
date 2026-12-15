# Independent code review — I14-T11 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 7 (`docs/agents/runs/engine-i14-presets-store/run.json`, state VERIFY)
- Reviewer role: `factory-reviewer` (independent, fresh review; read-only except this report file)
- Governing contract: `pentapro/changes/openspec-presets-store/` (`product.md` I14-R1..R15, `project.md`, `proof.md`, `process.md`, `oracle-matrix.md`)
- Reviewed snapshot:
  - Input source snapshot: `659c7278d523e4200d1bd9142585f146a9f085583f90b5dffcc17587ae354fc4`
  - Whole snapshot: `d93a449bae6564eae0101a36511e47e319726453e6053269bc5e3219b0e14f5e`
  - Base/HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Scope: uncommitted source changes in `src/`, new `src/compat/{presets.rs,preset_cmd.rs,preset_edit.rs}`, `src/compat/store/{binding.rs,bind.rs}`, `test/i14.rs`, asset/registry/parity artifacts and scripts, and affected existing command surfaces. No source, test, contract, `run.json`, or `events.jsonl` files were modified.
- Invocation ID: not supplied in the dispatch packet; shared invocation events were not written (orchestrator owns them).

## Verdict

**FAIL** — 13 blocking findings and 3 non-blocking findings. Existing tests/checks pass, but they do not cover several failing contract paths below.

## Blocking findings

### R-01 — Unindented comments inside `presets:` break span detection and corrupt link order / duplicate same-folder links

- Location: `src/compat/preset_edit.rs:182-239` (`top_level_spans`, specifically lines 209-226), used by `presets_block` (`:464-505`), `edit_add_presets` (`:655-741`) and `edit_extract_config` (`:744-798`).
- Contract: I14-R2/R4/R6; `project.md` Preset commands/add (lines 90-98) and extract (line 112); preservation of unrelated comments/bytes and link order (first linked preset is default; `presets` array uses link order).
- Expected: A top-level `# comment` between sequence entries is part of the surrounding YAML block, not a terminator. `preset add` on an existing same-folder link must append names to that entry while preserving order/default; a new link must append after existing links. `preset extract` must append/merge similarly.
- Observed: `top_level_spans` stops a block setting whenever the next non-blank line has `indent <= base`, including an unindented comment inside the block list. The setting span therefore ends before later list entries.
  - With `presets` having entry `a` then `# between` then entry `b`, `preset add b2 ./collections/b` writes a **second** `- path: ../collections/b` entry (with `use: [b2]`) before the existing `use: [b1]` entry instead of appending `b2` to it.
  - Adding a new folder `c` writes `c` before existing `b` (`a, c, b`), changing link order/default-resolution and lifecycle ordering.
- Evidence (reproduced with `target/debug/pentapro`):
  - Config:
    ```yaml
    schema: spec-driven
    presets:
      - path: ../collections/a
        use: [one]
    # between
      - path: ../collections/b
        use: [b1]
    ```
  - `preset add b2 ./collections/b` output config:
    ```yaml
    presets:
      - path: ../collections/a
        use: [one]
      - path: ../collections/b
        use: [b2]
    # between
      - path: ../collections/b
        use: [b1]
    ```
  - Adding `c` from a third folder produced order `a`, `c`, `b` instead of `a`, `b`, `c`.
- Correction direction: Span detection must follow parsed YAML node ranges / not break on comments inside a block collection, and final edits should verify semantic equivalence against the intended parsed structure (as the upstream `edit-yaml.ts` does), or fail `preset_edit_failed` without writing.

### R-02 — `preset extract` fails on valid `presets: []` / `presets: null` / `presets: ~`

- Location: `src/compat/preset_edit.rs:744-798` (`edit_extract_config`; unlike `edit_add_presets` at `:690-701` it never normalizes the empty/null/flow placeholder header).
- Contract: I14-R2/R6; `project.md` line 14 (missing/null `presets` is an empty list) and extract line 112 (config gains/appends a local `presets` path link); R6 output/error contract.
- Expected: A project config with `presets: []` (or `null`/`~`) is treated as no links and extract appends the new block `- path: ... / use: [name]` while removing/moving requested settings.
- Observed: `edit_extract_config` retains `presets: []`/`null`/`~` and inserts a block sequence line after it, producing invalid YAML; `change_settings` fails validation and extract returns `Couldn't edit ... automatically.` / `Edit it by hand.` with no write.
- Evidence:
  - Config `schema: spec-driven\ncontext: keep\npresets: []\n`; `preset extract foo /tmp/.../extracted` exits 1 with:
    ```
    Error: Couldn't edit .../openspec/config.yaml automatically.
    Fix: Edit it by hand.
    ```
- Correction direction: Normalize placeholder headers to `presets:` as `edit_add_presets` does (and handle comments/line endings).

### R-03 — `preset extract` validates the project's schema/context with the strict preset parser

- Location: `src/compat/preset_cmd.rs:505` calls `presets::validate_project_preset_settings`; implementation `src/compat/presets.rs:1464-1498` calls `parse_preset_settings` on the whole project config mapping, which validates `schema` and `context` too (see `parse_preset_settings` `:701-864`).
- Contract: I14-R6 and I14-R8; `project.md` extract lines 108-111 and preset settings contract (line 72). Extract must move exactly `rules`/`operations`/`lifecycle`, leave `context` in place, and validate project **rules/operations** (and lifecycle separately); it must not reject a large/otherwise-unrelated project `context`, nor mis-prioritize an invalid `schema` value as a preset-settings error.
- Expected: `context` stays in project untouched; `preset extract` succeeds on a project with >50 KiB context as long as project `rules`/`operations`/lifecycle/schema are valid.
- Observed: Project with a 51,201-byte top-level `context` and valid `rules` fails:
  ```
  Error: The project's settings aren't valid: Context too large (50.0KB, limit: 50KB)
  Fix: Fix .../openspec/config.yaml.
  ```
- Evidence: reproduced with `schema: spec-driven\ncontext: <51201 x>\nrules: {proposal: [r]}`; `preset extract foo ...` exits 1. Upstream `extract.js` calls `parsePresetSettings({ rules, operations }, ...)`, not the whole config.
- Correction direction: Extract/validate only `rules` and `operations` from the project mapping (plus lifecycle via the existing strict lifecycle reader), leaving schema resolution to `project_default_schema`.

### R-04 — `preset add`/`preset extract` treat unreadable/non-UTF-8 config as empty and overwrite it

- Location: `src/compat/preset_cmd.rs:229` (`fs::read_to_string(&config_path).unwrap_or_default()` in `add`) and `:497` (`fs::read_to_string(&config_path).unwrap_or_default()` in `plan_extract`), followed by writes at `:252-258` and `:653`.
- Contract: I14-R4/R6; `project.md` add step 6 (preserve unrelated bytes/comments/line endings; unsafe YAML fails `preset_edit_failed`, no write), extract config preservation/rollback; R15 safety.
- Expected: Missing config may be treated as empty; an existing unreadable/non-UTF-8 config must fail `preset_edit_failed` (or equivalent) without writing or losing bytes.
- Observed: Config containing invalid UTF-8 bytes (`schema: spec-driven\n# \xff\xfe invalid utf8\ncontext: keep\n`) is read as `""`; `preset add one ./collections/base` exits 0 and replaces the entire file with only `presets:` link. All prior settings/comments are lost. Same code path exists in `plan_extract`, which then validates/writes against an empty config.
- Evidence: reproduced with `target/debug/pentapro compat openspec preset add one ./collections/base`; resulting config was `presets:\n  - path: ../collections/base\n    use: [one]\n` (exit 0).
- Correction direction: Distinguish `NotFound` from read/UTF-8 errors; fail closed with `preset_edit_failed` and no write for any existing unreadable/invalid-UTF-8 config.

### R-05 — `preset add`/`preset extract` follow a symlinked config outside the project and write there

- Location: `src/compat/preset_cmd.rs:66-69` (`config_path_for`) and writes at `:252`, `:653`; no project-artifact path containment check (upstream `configFilePath` calls `FileSystemUtils.assertProjectArtifactPath(projectRoot, filePath)` in `dist/core/presets/add.js:137`).
- Contract: I14-R4/R6 project-scoped editing; I14-R15 preserves local/project-scoped safety model; `project.md` design says config edits preserve and fail safely. Site symlink containment is also part of the reviewed safety surface.
- Expected: A resolved-root config path that is a symlink resolving outside the project should be refused with `preset_edit_failed` (or equivalent) and no bytes changed; writes stay inside the project root.
- Observed: Project `openspec/config.yaml` symlinked to `/tmp/.../outside-config.yaml`; `preset add one ./collections/base` exits 0 and writes `presets: ...` into the outside file, modifying bytes outside the project.
- Evidence: reproduced (`c20`), outside file changed from `schema: spec-driven\n# outside\n` to include `presets:\n - path...`; symlink remained.
- Correction direction: Assert/canonicalize config path within project root before read/write (and consider similar containment for extraction writes).

### R-06 — Preset template file symlinks can escape the preset collection and leak outside file content

- Location: `src/compat/presets.rs:985-995` (`find_schema_dir` checks only `schemas/<name>`, `schema.yaml`, and the `templates` directory path) and `src/compat/instructions_cmd.rs:378-382` (`fs::read_to_string(schema_dir/templates/<template>)` without containment).
- Contract: I14-R3; `project.md` line 73: "The preset file, schema directory, `schema.yaml` and `templates` must resolve inside the collection after canonicalization. A symlink/junction escaping the collection fails `preset_invalid` (`... outside its preset collection.`)"; acceptance criterion 1 includes escaping symlink handling.
- Expected: A template path that resolves outside the collection (e.g., `templates/t.md` symlink to an outside file, or symlinked subdirectory under `templates`) must fail `preset_invalid` during preparation, before reading content.
- Observed: Collection schema `schemas/x/templates/t.md -> /tmp/.../outside.md`; `prepare_for_root` succeeds and `instructions proposal --change demo --json` returns `"template": "SECRET-OUTSIDE-CONTENT\n"` from outside the collection.
- Evidence: reproduced (`c4`); exit 0, outside content in JSON `template`.
- Correction direction: Resolve/canonicalize the final template file path (and component symlinks) against the collection/schema directory when reading templates, rejecting escapes with `preset_invalid`/outside error; also reject symlinked template subdirectories escaping.

### R-07 — `new change --schema <name>.yaml` succeeds but writes metadata that all readers reject

- Location: `src/compat/new_cmd.rs:101-126` (uses `view::resolve_schema_dir` for validation and stores raw `explicit_schema`/config schema name) and `:419-423` (writes raw name into `.openspec.yaml`); resolver strips suffix in `src/compat/view.rs:1133-1140`, while `read_change_metadata` validates raw name against `list_schema_names` (`view.rs:1050-1060` / status failure).
- Contract: I14-R7; `project.md` line 125 and creation/selection contract; `new change` validates a chosen schema through the full built-in/project/user resolver and writes a usable `schema:`/`preset:` metadata. Upstream `new-change.js` validates `options.schema` without accepting the `.yaml` suffix path, and `change-utils.js` stores the resolved schema name.
- Expected: Either reject `custom.yaml` with `Schema 'custom.yaml' not found...` (upstream behavior) or normalize it to `custom` consistently in metadata and all readers.
- Observed: With project schema `custom`, `new change foo --schema custom.yaml --json` exits 0, returns `"schema": "custom.yaml"`, writes `schema: custom.yaml`; immediately `status --change foo --json` exits 1 with `Unknown schema 'custom.yaml'. Available: custom, spec-driven`. Same mismatch can occur from project config `schema: custom.yaml`.
- Evidence: reproduced (`c1`).
- Correction direction: Normalize suffix-stripped schema name before writing/returning, or reject suffixed names consistently with the pinned resolver/validation contract; ensure `new change` cannot create metadata rejected by `status`/`validate`.

### R-08 — `show`, top-level `validate`, and `archive` misclassify metadata-only scaffolded changes and never resolve their preset

- Location: `src/compat/show_cmd.rs:139-186` (`change_exists = safe_file(proposal.md)`; preset load only in `show_change` `:390`), `src/compat/validate_cmd.rs:392-440` (`is_change` requires `proposal.md`, `specs/`, or `tasks.md` before preset load), `src/compat/archive_cmd.rs:119-134` (requires `proposal.md` or `specs/` before preset load).
- Contract: I14-R7 consumer matrix (`project.md` lines 135-143, `product.md` R7): `validate <change>`, `change validate`, `show <change>`, `change show`, `archive` resolve each change's preset and report `preset_not_linked`/`preset_unreadable` before partial output/writes. `new change` scaffolds a change directory with `.openspec.yaml` only; change identity is directory-based in the pinned consumers (`item-discovery.js`/`validate.js`).
- Expected: For a changes/demo directory containing only `.openspec.yaml` with `preset: gone`, `show demo`, `validate demo`, and `archive demo` should report `preset_not_linked` (with target/fix/JSON shape), not unknown/not-found.
- Observed (reproduced `c10`):
  - `show demo --json` -> exit 1 `{"code":"unknown_item","message":"Unknown item 'demo'. Did you mean: demo?"}`
  - `validate demo --json` -> exit 1 `unknown_item` same message
  - `archive demo --json` -> exit 1 `change_not_found` (`Change 'demo' not found. Available changes: demo`)
  - `status --change demo --json`, `change show demo --json`, `change validate demo --json` correctly return `preset_not_linked`.
- Correction direction: Classify changes by existing non-hidden directory under `openspec/changes` (excluding `archive`), mirroring `getActiveChangeIds`/`getAvailableChanges`; invoke `load_change_preset` before proposal/artifact reads and before archive validation/writes.

### R-09 — `status` no-active-changes behavior violates root/message/human contract

- Location: `src/compat/status_cmd.rs:151-228` (no no-changes early branch; `options.all` loop runs before missing-change handling; missing `--change` always errors).
- Contract: I14-R12; `project.md` line 227 ("Root-emitting JSON consumers: ... `status` with no active changes (and `status --all`)"); `proof.md` line 41 ("`schemas` success and `status` error-without-change stay rootless while status no-active-changes carries root"). Upstream `status.js` early branch returns success `{changes: [], message: "No active changes.", root}` (JSON) / `No active changes. Create one with: ...` (human) with exit 0.
- Expected: With no active changes, `status --json`/`status --all --json` success payload carries `root` (and pinned `changes`/`message` shape); human prints the no-active-changes sentence; exit 0. Only `status` without `--change` when changes exist is the rootless error case.
- Observed (reproduced `c6` with empty `changes/`):
  - `status --json` exits 1 with `{"status":[{"code":"change_error","message":"Missing required option --change ... Available changes:\n  "}]}` (rootless error).
  - `status --all --json` exits 0 with `{"changes":[],"root":{...}}` (missing `message: "No active changes."`).
  - `status` human exits 1 with missing-option error; `status --all` human prints only the status progress line (stdout empty).
- Correction direction: Add the pinned no-active-changes success branch before `--all`/missing-option handling; emit `{changes:[], message:"No active changes.", root}` JSON and human sentence, exit 0.

### R-10 — Preset-failure root JSON includes `store_id: null` / `binding: null` on non-store roots

- Location: `src/compat/status_cmd.rs:326-337` (`preset_failure` uses `serde_json::json!` with raw `Option` values), `src/compat/list_cmd.rs:202-215` (same manual root), `src/compat/schema_cmd.rs:144-155` (same manual root).
- Contract: I14-R12; `project.md` lines 212 and 227 (`ResolvedRoot {path, source, store_id?, binding?}`; root JSON adds `binding` only for dedicated roots and `store_id` for store roots; root-emitting consumers listed). Success `RootOut` structs in `list`/`status`/`schemas` use `#[serde(skip_serializing_if = "Option::is_none")]`, so failure paths must match.
- Expected: On a nearest/non-store root, root JSON is `{path, source}` (no `store_id`/`binding` keys); key order matches the root struct contract.
- Observed (reproduced with repo-backed preset link in a non-store project):
  - `list --json`, `status --all --json`, `schemas --json` all emit:
    ```json
    "root": { "binding": null, "path": "...", "source": "nearest", "store_id": null }
    ```
  - Manually built `json!` objects also reorder keys (serde_json alphabetical) vs struct field order on success.
- Correction direction: Serialize the same `Root`/`RootOut` struct with skip-if-none for these failure paths (or construct with `toRootOutput`-equivalent omission), preserving key order and absence rules.

### R-11 — Archived `list` (and related task-progress consumers) ignore each change's preset schema directory

- Location: `src/compat/list_cmd.rs:379-384` (`if archived { task_counts(&path) }` reads only top-level `tasks.md`), `src/compat/list_cmd.rs:432-449` (`task_counts` only `tasks.md`); same legacy/archive/archived-validation patterns at `src/compat/legacy_cmd.rs:196-198`, `src/compat/archive_cmd.rs:169/758-775`, `src/compat/validate_cmd.rs:710-726/562-570`.
- Contract: I14-R7; `project.md` line 141 ("`view`: task progress uses each change's preset schema directory..."), line 17 ("`view` and `list` task progress use each preset's schema directory"), R7 consumer contract; proof test plan line 35.
- Expected: `list --archived`/`list --all` (and legacy `change list`/archive task status/archived task validation) must resolve the archived change's metadata preset/schema directory and count tasks matching the schema's `generates`/`tracks` glob, not only hard-coded top-level `tasks.md`.
- Observed (reproduced `c9`): archived change with metadata `preset: alpha`, schema with artifact `id: tasks, generates: other.md`, and `other.md` containing one checked + one unchecked task; `list --archived --json` reports `completedTasks: 0, totalTasks: 0, status: "no-tasks"` instead of `1/2`.
- Correction direction: Use the preset-aware `load_change_context`/tracked-tasks resolution for archived entries and other task-progress consumers (list/view/status/legacy/archive/validate), with appropriate fallbacks only when metadata/schema cannot resolve.

### R-12 — `repoUrlProblem` accepts invalid short SSH URL forms

- Location: `src/compat/presets.rs:364-389`.
- Contract: I14-R2; `project.md` link parsing lines 37-38 and pinned `repoUrlProblem` literals (lines 290-293); `proof.md` line 24 specifically calls out "short SSH forms". Pinned 2.4.1 grammar (`dist/core/presets/git.js`): short form requires non-empty `[\w.-]+` user (optional), host `[\w.-]{2,}`, and non-empty path after `:` (`(?!:|\/\/)(.+)`), and user/path character restrictions.
- Expected: Invalid short SSH URLs must fail `preset_link_invalid` with the `repoUrlProblem` / "That isn't a folder..." contract; only valid HTTPS/SSH URLs are treated as repository links/offline refusals.
- Observed: `preset add a <url>` treats all of these as valid repository URLs and returns `preset_download_disabled` instead of `preset_link_invalid`:
  - `github.com:` (empty repository path),
  - `foo@@github.com:acme/presets.git` (multiple `@`),
  - `foo/bar@github.com:acme/presets.git` (invalid user characters),
  - `@github.com:acme/presets.git` (empty user before `@`).
  The same accepts them in `readPresetLinks` (`repo` links), violating R2 invalid repo URL errors.
- Correction direction: Mirror the pinned short-SSH regex/grammar exactly: require non-empty repository path, validate optional user against `[\w.-]+`, disallow embedded `@` outside the separator, and reject `@host:...` without user.

### R-13 — Required rollback/incomplete tests and several contract tests are absent; evidence overstates them

- Location: `test/i14.rs` (23 tests; no extract failure-injection/rollback/incomplete tests), `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md:34` and `pentapro/changes/openspec-presets-store/proof.md:9` (I14-CMD marked Passed claiming "extract/rollback paths and tests"). Specific gaps:
  - `proof.md:33` requires failure injection at each write restoring original tree/bytes/modes and incomplete rollback reporting `preset_extract_incomplete`; `test/i14.rs` has no `preset_extract_failed`/`preset_extract_incomplete`/failure-injection test (searched `test/i14.rs`; only happy-path extract and collision tests).
  - `test/i14.rs:736` is named `preset_consumer_errors_and_list_view_progress` but contains no `view` invocation; only `list` is tested.
  - No tests for: `presets: []`/`null` extract, comment-in-block edits, template-file symlink containment, non-UTF8/symlink config paths, `status` no-active-changes, scaffolded metadata-only change consumers, archived preset task progress, `.local` raw `store_error` message, or the invalid short-SSH URL forms.
  - `implementation-evidence.md:34` claims "comments/CRLF-style safety" and extract plan/rollback coverage; no CRLF or rollback test exists.
- Contract: `proof.md` test plan lines 31-35; acceptance criteria 1-4, 8; I14-CMD/I14-PRESET gate evidence requirements.
- Expected: Add deterministic tests for each contract case, especially extract rollback/incomplete failure injection, and correct evidence/gate claims so passed gates are backed by executed tests.
- Observed: Current `cargo test --locked --test i14` (23 passed), `cargo test --locked --test parity` (5 passed), and `bash scripts/verify.sh` pass, yet the reproduced blocking defects above are invisible to the suite. I manually verified one extract failure path (`chmod 500` changes dir) does roll back, but the incomplete-rollback path is unverified by tests.
- Correction direction: Add the missing tests after fixing findings, including failure injection for each extract step and assertions on rollback/incomplete paths, symlink containment, comment/CRLF preservation, and scaffolded/archived consumers; update `proof.md`/`implementation-evidence.md` claims to match executed evidence.

## Non-blocking findings / notes

### N-01 — `store bind` collapses plain-file `.local` error into a synthetic `store_error` message

- Location: `src/compat/store/bind.rs:250-270,309-313` and `src/compat/store/binding.rs:135-145`.
- Contract: I14-R11; `project.md` line 283 (`store_error`: raw message, no fix, for `.local` as a plain file in upstream shape); `proof.md` line 40/42.
- Observed: With `openspec/.local` a regular file containing `keep\n`, bind returns exit 1, `status[0].code == "store_error"`, original file preserved, but `message` is `"Could not write the store checkout binding."` instead of the raw OS create-directory error. The `Err(error) if error.kind() == AlreadyExists` arm at `bind.rs:264` treats `create_dir_all`'s `AlreadyExists` (from `.local` being a file) as a concurrent bind race and falls through to the generic message at `:309-313`.
- Impact: Safety behavior (no partial binding, original preserved) is correct; exact pinned `store_error` message and concurrent-rebind diagnostics are wrong. Fix by recognizing `EEXIST` only from the exclusive binding file creation (or not catching directory creation errors as concurrency), preserving the raw error string.

### N-02 — Duplicate `store:` pointer parser in integrations/init diverges from root parser for tagged/malformed-lifecycle configs

- Location: `src/compat/integrations/pointer.rs:55-106` vs `src/compat/root.rs:288-390`.
- Contract: I14-R10 ("All pointer consumers must agree: root resolution, `init` pointer guard ..., store setup/register, lifecycle pointer-only detection, and general config reader").
- Observed: `root::parse_store_declaration` unwraps YAML tags via `yaml::scalar_str` and root reading falls back to `forgiving_config_text` when lifecycle YAML is malformed; `integrations/pointer.rs` uses raw `value.as_str()`/`as_mapping()` and `YamlOwned::load_from_str` without tag unwrapping or lifecycle tolerance. A valid tagged pointer (e.g. `store: !<tag:yaml.org,2002:str> team`) or pointer config with a malformed lifecycle alias can resolve in root resolution but be classified `store_pointer_invalid` by init/register/setup checks.
- Impact: Edge-case cross-command disagreement; normalize to one shared classifier (e.g. expose root's `parse_store_declaration` / pointer root facts to integrations).

### N-03 — Root-resolving schema/templates commands bypass preset preparation

- Location: `src/compat/schema_cmd.rs:443-446` (`templates` uses `project_root()`), `:958-975` (`project_root` calls `root::resolve` with no `presets::prepare_for_root`); `schema which/validate/fork/init` use the same `project_root()`.
- Contract: I14-R1 / I14-D-02 command-scoped preparation policy: root-resolving commands using default preparation refuse repo-backed links, with explicit opt-outs only `doctor`, `preset add`, `preset update`, and non-root commands. `project.md` line 59 lists the opt-out/non-root set.
- Observed (reproduced `c14`): With a config-only/planning root containing a repo-backed `presets:` link, `compat openspec templates` succeeds (exit 0) while `schemas` and other preparing commands exit 1 with `preset_download_disabled`. `schema which/validate/fork/init` similarly resolve roots in Engine without preparation.
- Impact: Inconsistent offline policy across root-resolving surfaces; either wire `prepare_for_root` into `project_root()` callers (and accept `--store` selector as appropriate) or explicitly document/record the exemption in the contract. This is listed non-blocking because upstream schema/templates commands are cwd-based and the contract's "default preparation" grouping is arguably ambiguous, but it should be resolved before acceptance.

## Evidence and checks executed

- Read governing contract (`product.md`, `project.md`, `proof.md`, `process.md`, `oracle-matrix.md`, `change.md`), run record v7, implementation evidence, and changed source/tests/scripts. Compared behavior against pinned OpenSpec 2.4.1 build source in `/tmp/opencode/openspec-2.4.1/dist/` where literals/order were ambiguous.
- Ran:
  - `cargo test --locked --test i14 --quiet` -> 23 passed.
  - `cargo test --locked --test parity --quiet` -> 5 passed.
  - `bash scripts/verify.sh` -> exit 0 (collection checks, 237 Python tests with 1 skipped, Node checks).
  - `git diff --check` -> exit 0.
  - Manifest/hash spot checks: completion registry SHA-256 `17eabe33…`, 2.3.0 snapshot `ae3d32b8…`, 2.2.0 snapshot `c58d3c5e…`; integration asset manifest all files/hashes match; no missing/extra assets.
- Reproductions were run with `/home/dever/workspace/teknolista/pentapro/target/debug/pentapro` in `/tmp/opencode/review-repros/` (`c1`..`c20`, including `c1` schema suffix, `c2/c2b` extract, `c3/c3d` comment edits, `c4` template symlink, `c5` non-UTF8, `c6` status no-active, `c7` bind `.local`, `c8` URL forms, `c9` archived list, `c10` scaffolded consumers, `c14` templates policy, `c18` rollback, `c20` config symlink). These paths are local scratch evidence and not repository changes.
- Not verified: native Windows/macOS runtime, full differential harness, host/model trials, CI runners; no claim is made for those. The repo test suite and `scripts/verify.sh` passing does not establish the contract paths above because the suite does not exercise them.

## PDSA summary

- **Plan:** Trace I14 contract requirements against the uncommitted implementation and new files, inspect generated asset/parity artifacts, and run proportional read-only checks and targeted reproductions.
- **Do:** Reviewed source/diffs and upstream pinned behavior; ran tests/verification; built targeted temp-project reproductions for preset editing/extraction/containment, schema resolution, status/consumer shapes, store bind, and URL validation.
- **Study:** Structural checks and existing tests are green, but targeted checks exposed data loss/containment bugs, broken YAML edits, schema/metadata inconsistency, wrong consumer classification/error precedence, status/root JSON shape deviations, and missing required rollback/consumer tests. Several reproduced failures are invisible to `test/i14.rs`.
- **Act:** Report findings here for implementer correction; no source/test/run-record edits made by this read-only reviewer. Re-review is required on the corrected snapshot, including added tests for R-01..R-13 and re-running targeted reproductions.

## Coverage limits

- Reviewed the full changed Rust source surface and new tests; generated JSON assets were hash/manifest-checked and spot-inspected rather than diffed line-by-line.
- Did not run native Windows/macOS or full differential harness; Windows-target compile/clippy claims rely on implementation evidence and were not repeated here.
- Finding corrections require a new snapshot/fingerprint and fresh verification; this report is a verdict on the stated snapshot only.

**Final verdict: FAIL**
