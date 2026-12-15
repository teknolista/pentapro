# I14 verification report — `i14-verify-04`

- Run: `engine-i14-presets-store`, record version 10 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-04` (role `factory-verifier`, task `i14-t11-verify-review`; no separate invocation-ID field was supplied beyond the run/round context).
- Input source snapshot: `22a5c7eb6590e423bcfe2337f8a519679f7475f824846ad7a2a851ea490e354e`.
- Change-scope hash: `aaf6a86dfdef879b1a6a846937231515e740ac0237574f7a27b003186d3bb3a3`.
- Whole snapshot: `8dfcfa90c72b60104d769a5f0bb22875293d41b6dcc12b49692823376562a348`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md` and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.

Working tree was read-only during verification; only this report file was added. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before the checks and again after them. Probe fixtures and logs are under `/tmp/opencode/i14-verify04/`.

## Verdict

**PASS WITH NOTES** — all four round-3 review blocking findings (R3-01..R3-04) are corrected and independently verified; every round-3 verifier note and test-precision item is addressed as claimed; all named gates pass on this snapshot; no blocking contract deviation or regression was found. Non-blocking residual limits and observations are recorded below.

## Blocking findings

None.

## Round-3 corrections independently verified

### R3-01 — Block-scalar active-change metadata replacement and semantic verification: fixed

- `src/compat/preset_edit.rs:568-653` `replace_setting_scalar` resolves the full top-level setting span, replaces the entire multi-line body (drops `setting[line_end..]` when `span.end > span.start + line_end`), and calls `verify_renamed_scalar` (`:655-714`) before returning. The verifier checks old key absence, exact scalar value for the new key, unchanged values for all other original keys, duplicate/old count (`old_seen == 1`), and rejects new/extra keys.
- Tests `preset_extract_replaces_multiline_schema_metadata_and_keeps_change_valid` (`test/i14.rs:3449-3497`) cover `>-` and `|-`, assert no leftover schema body, preserved `created`, valid preset file, and successful `status --change demo --json`.
- Independent oracle probe (`/tmp/opencode/i14-verify04/probe.py` cases `r301-folded`, `r301-literal`, `r301-folded-comment`; `probe3.py` custom-schema case): engine exit 0, metadata `preset: mine` (or `preset: mine # note`), other fields (`created`, `skip_specs`) preserved, preset `schema: ...` valid, `status --change` valid; oracle also exit 0 with semantically equivalent block-scalar output (`preset: >-\n  mine`, `preset: |-\n  mine`). Engine's plain-scalar rendering satisfies `project.md:112` (`preset: <name>`, other fields preserved).
- Clip-style `schema: |\n  spec-driven` is left untouched by both engine and oracle (parsed value includes newline; `status` then reports `Unknown schema 'spec-driven\n'`), matching oracle behavior; not a defect.

### R3-02 — Top-level span flow-punctuation handling: fixed

- `src/compat/preset_edit.rs:255-258,367-434` enters `FlowState` only when the value after `:` begins with `[` or `{`; plain scalars with unmatched `[`/`{`/`]`/`}` never open flow depth. `FlowState::feed` (`:174-253`) tracks quotes only at token boundaries, comments, and nested depth.
- Test `preset_extract_moves_settings_after_plain_scalars_with_flow_punctuation` (`test/i14.rs:3500-3553`) covers top-level `context: a [ b`, `context: a { b`, and nested plain scalar before `rules`/`operations`, asserting moved keys leave config, appear in preset, and `list --json` succeeds.
- Independent oracle probes (`probe.py` `r302-bracket`, `r302-brace`, `r302-nested`, `r302-closebracket`, `r302-quoted`, `r302-blockliteral`, `r302-blockfolded`, `r302-lifecycle`, `r302-flowrules`) all match oracle config/preset contents, including real multi-line `rules: {\n proposal: [rule]\n}` extraction and preservation of a quoted plain `context`. No swallowed settings were observed.

### R3-03 — `context --json` preset-preparation failure root shape/order: fixed

- `src/compat/context_cmd.rs:185-195` now serializes failure root with shared `root::RootJson` (`path, source, store_id?, binding?`, no `role`); success (`:219-228`, `root_out` `:318-326`) retains `role: "openspec_root"` after `binding`.
- Test `context_failure_root_json_matches_pinned_shape_plain_and_dedicated` (`test/i14.rs:3586-3646`) asserts raw order and absence of `role/store_id/binding` for a plain root, and raw order `path, source, store_id, binding` with no `role` for a dedicated bound root.
- Independent oracle probes (`probe.py` `ctx-plain-failure`; `probe2.py` `ded-fail`, `ded-ok`, plus plain success): engine raw stdout matched oracle field-for-field and byte order for failure (no `role`) and success (with `role`) on both plain and dedicated roots; diagnostics code/target/fix matched.

### R3-04 — Extract target preflight, exclusive creation, undo and metadata/WriteBefore hardening: fixed

- `src/compat/preset_cmd.rs:555-585` `ensure_collection_subdir` preflights `presets`/`schemas` with `symlink_metadata` and canonical containment; symlinked/non-directory/escaping entries are rejected before planning. `:587-596` `ensure_preset_path_free` uses `symlink_metadata`, so dangling preset-file symlinks are rejected as `preset_name_conflict` without unlinking or following them. Schema-dir collision (`:658-673`) uses `symlink_metadata`, so a pre-existing dangling schema symlink is also a collision.
- Preset creation step (`:810-843`) checks parent is a real directory and opens with `create_new(true)`; the `created` atomic is set only after exclusive open succeeds and undo removes the preset file only when set. Config/metadata writes go through `WriteBefore` (`:426-476`): existing symlink/non-regular targets fail before writing; missing targets use `create_new(true)`.
- Active-change metadata handling (`:730-745`) explicitly skips symlink/non-file metadata entries as untouched "other" changes instead of following them.
- Test `preset_extract_rejects_preexisting_symlink_targets_without_changes` (`test/i14.rs:3649-3714`) covers a dangling preset-file symlink and symlinked `presets` folder: exit 1, pinned collision/collection error, no outside write, pre-existing symlink preserved, config bytes unchanged.
- Independent probes (`probe.py` symlink cases; `probe3.py` `metadang`, `symin`): engine rejects dangling preset-file symlink with `There's already a preset named 'mine'` while preserving link and not creating outside target; rejects symlinked `presets`/`schemas` dirs and schema-target symlink without modifying them; skips dangling/symlink metadata untouched (link preserved, outside absent/unchanged, warning emitted); rollback after a `WriteBefore` failure (inside-root config symlink probe) cleaned the new collection folder and left config unchanged (`Nothing was changed.`).
- Rollback tests remain real and pass: config/metadata write failures (`test/i14.rs:2390-2443`), schema-copy/preset-write/final-removal failures (`:2823-2896`) compare file mode+bytes (`tree_bytes` `:2365-2384`), plus ordered-undo and `preset_extract_incomplete` unit tests (`src/compat/preset_cmd.rs:1043-1115`). Evidence wording is accurate ("file mode+byte tree comparison"; directory modes explicitly listed as a remaining limit).

### BOM, tightened assertions and prior fixes

- BOM extract: `test/i14.rs:3556-3583` and probe (`probe.py` `bom`) match oracle exactly (`\uFEFFpresets:...` preserved, context retained, rules moved, preset valid).
- Anchor-loss assertion now requires `Couldn't edit` and rejects `Couldn't read`/`malformed YAML` (`test/i14.rs:3230-3242`); init malformed numeric store-map assertion checks pinned `The store declaration in`, `a store map needs an id`, and `Fix or remove the store: line before running openspec init.` (`:3262-3279`); `context` raw failure root/order tests added (`:3586-3646`).
- Previously accepted residual fail-closed limits were re-probed and remain as recorded: `presets: !!null` rejected `preset_link_invalid` "must be a list" (oracle accepts); `presets: [\n]` rejected `invalid_store_pointer`; `use`-before-`path`, nested indentless `use`, and flow `presets` fail closed `preset_edit_failed` with config unchanged.

## Non-blocking findings / observations

### N1 — Valid multi-line flow YAML with quoted scalars fails strict root parsing (inherited parser limit)

- **Contract/limit**: `production.md:99` allows flow forms to fail closed; prior round-3 note N3-01 recorded multi-line empty flow failing strict YAML parsing. This is the same shared `saphyr` parsing class (`src/compat/yaml.rs:88-101`), surfaced through `src/compat/root.rs:340` `read_store_pointer` as `invalid_store_pointer` "the config file could not be read as YAML".
- **Reproduction**: config `schema: spec-driven\ncontext: [\n  "a ]",\n  'b ['\n]\nrules:\n  proposal: [rule]\n` (valid YAML; PyYAML and oracle parse it). Engine `compat openspec preset extract mine <folder>` exits 1 `invalid_store_pointer`; oracle exits 0 and moves `rules`. Even a quoted simple multi-line flow `context: [\n  "a"\n]` fails; plain-scalar multi-line flow `context: [\n  a\n]` and single-line quoted flows work.
- **Impact**: valid-YAML flow configs fail closed with a store-pointer diagnostic rather than editing; no data loss. Flow editing is explicitly allowed to fail closed, so non-blocking; the recorded limit wording only names "multi-line empty flow collection", narrower than the observed quoted-scalar case.

### N2 — Inside-root `config.yaml` symlink is rejected by extract's `WriteBefore` but followed by `preset add`

- **Location**: `src/compat/preset_cmd.rs:441-446` (`WriteBefore::write` rejects any symlink target) vs `:331-339` (`add` writes with `fs::write` after `read_config_source` allows a symlink resolving inside the root, `:96-129`).
- **Reproduction** (`probe3.py` `cfgsym`): project `openspec/config.yaml -> config-real.yaml` (inside root) with `rules`; extract exits 1 `preset_extract_failed` `... config.yaml is not a regular file. Nothing was changed.`, collection rolled back, real config unchanged; oracle edits the symlink target successfully. `preset add` on the same setup writes through the inside-root symlink.
- **Impact**: conservative fail-closed hardening; no escape or data loss, but inconsistent add/extract behavior and a divergence from oracle for an inside-root symlink. Non-blocking unless the contract is read to require inside-root config symlinks to be editable (it does not mention them).

### N3 — Symlinked `schemas` directory and metadata symlinks are rejected/skipped more strictly than oracle

- Symlinked `<collection>/schemas` directory (`probe.py` `symlink-schemas-dir`; `probe3.py` `symin`) is rejected before any write with `The preset collection can't be used: ... is not a regular folder.` even when the preset uses a built-in schema and oracle succeeds. Symlinked schema target is rejected as collision in both engine and oracle (`symlink-schema-target`, exact pinned message). Safety-conservative; no escape.
- Active-change `.openspec.yaml` symlink (`probe.py` `metadata-symlink`; `probe3.py` `metadang`) is skipped with the "these changes no longer get the project's rules" warning; link and target untouched. Oracle follows the symlink and rewrites the target. Safe behavior, consistent with the evidence's "skipped as unreadable" summary (code checks `symlink_metadata` before reading), though a valid same-schema symlinked change is not updated.

### N4 — Test/evidence precision and residual limits

- `test/i14.rs:3649-3714` tests dangling preset-file and symlinked `presets` dir, but not symlinked `schemas` dir, metadata symlinks, or the `created` flag/exclusive-create failure path; code inspection and probes cover them, so this is coverage breadth, not a demonstrated defect.
- Evidence line 84's residual limits match observed behavior; minor wording nit: `presets: !!null` is rejected with `preset_link_invalid` "must be a list" rather than an "unsupported saphyr node" message, and the parser limit in N1 is broader than "multi-line empty flow collection".
- Prior non-blocking notes remain accurate: `verify_semantics` still compares replaced payloads to the constructed edit text (`src/compat/preset_edit.rs:136-149`); `tree_bytes` records file bytes/modes only, not directory modes (`test/i14.rs:2365-2384`); document-header comment placement/`!!null`/nested-indentless edit limits remain fail-closed.
- `doctor` on config-path-is-directory still omits the oracle's `root_pointer_invalid` warning per accepted `project.md:231-233` I13-D-13 boundary; not re-flagged as a new issue.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 758 passed / 0 failed (225 unit + 23 integration targets; `test/i14.rs` 56 passed) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; registry SHA-256 `17eabe3393c3ab53…` |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify04/assets --record /tmp/opencode/i14-verify04/asset-source.json` then `diff -r`/`diff` | exit 0; 30 embedded assets and `asset-source.json` identical |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; only `std::process::id()` in unit-test temp names, no network/process API |
| Parity/ledger inspection | JSON/hash inspection | 2.3.0 snapshot SHA-256 `ae3d32b8cb4b37ec…`; overlay 71 rows with 71 unique `surface_key`s; base/overlay structure intact |
| Scope control | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=22a5c7eb…`, `change=aaf6a86d…`, `all=8dfcfa90…`, HEAD `192305cf…` before and after checks |
| Isolated oracle probes | `/tmp/opencode/i14-verify04/{probe.py,probe2.py,probe3.py}` plus raw CLI invocations against `/tmp/opencode/openspec-2.4.1` | Verified R3-01 folded/literal/custom-schema metadata, R3-02 plain-scalar/bracket/brace/nested/quoted/block/real-flow shapes, R3-03 plain+dedicated `context` failure/success raw JSON, R3-04 dangling/symlinked targets and config `WriteBefore` rollback, BOM, and residual limits (N1–N3) |

## Coverage and unverified limits

- All round-1/2 corrections remain covered by the full suite and prior reports; this round independently rechecked the round-3 deltas plus the tightened assertions and representative oracle shapes directly. `test/i14.rs` 56 tests include the five newly added round-3 tests.
- Not executed/claimed: full differential harness (previously timed out after identity preflight; not claimed as passed), native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset retrieval, 2.5.x/2.6.x behavior. Windows-target compile/clippy is compile evidence only.
- Accepted divergences (`skip_specs` rendering, `doctor` reference health/`root_pointer_invalid` placement, offline repo policy, partial `asks`, init scope) remain unchanged per contract and existing regression tests.

## PDSA summary and lesson candidate

- **Plan**: Independently verify the corrected snapshot against the I14 contract, pinned 2.4.1 oracle literals/ordering, and all round-3 findings (R3-01..R3-04) plus the round-3 verifier notes, rerunning all named gates and focused oracle probes without editing project artifacts.
- **Do**: Ran diff/fmt/clippy (Linux and Windows target)/check/full `cargo test --locked`/strict parity/`scripts/verify.sh`, asset+registry determinism and dependency scans; read the corrected editor/extractor/context code and tests; ran isolated engine-vs-oracle probes covering metadata block scalars, plain-scalar/flow punctuation, BOM, context failure/success JSON order, symlink/dangling/metadata/WriteBefore cases, and residual YAML limits.
- **Study**: All four round-3 blockers are fixed with effective raw-order/semantic/safety tests and oracle-matching behavior; all 758 tests and gates pass. Remaining differences are conservative fail-closed handling (valid multi-line quoted flow YAML at shared parser, inside-root config symlink, symlinked `schemas`/metadata links), recorded fail-closed editor limits, and expected platform/differential coverage gaps; no blocking deviation found.
- **Act**: Read-only verifier; report PASS WITH NOTES and the non-blocking observations to the orchestrator/implementer. No source, test, contract, `run.json` or `events.jsonl` edits were made.

**Lesson candidate (English, for orchestrator to record)**: Context: round-3 review findings were corrected in `preset extract` metadata rewriting, top-level YAML span tracking, `context` failure-root JSON, and extract target preflight/writes. Evidence: snapshot `22a5c7eb…`/`8dfcfa90…` passes `cargo fmt`, Linux/Windows-target clippy/check, full `cargo test --locked` (758 tests, 56 I14), strict parity, `scripts/verify.sh`, and asset/registry determinism; direct 2.4.1 oracle probes confirm full-span folded/literal metadata replacement with valid `status`, plain-scalar bracket/brace spans, exact no-`role` context failure roots (plain and dedicated), and dangling/symlinked target rejection without escaping writes or removing pre-existing entries. Residual non-blocking: shared `saphyr` root parsing still rejects valid multi-line flow YAML with quoted scalars (`context: [\n "a ]",\n 'b ['\n]`) while plain multi-line flow works; extract's `WriteBefore` rejects an inside-root `config.yaml` symlink that `preset add` follows and the oracle edits; symlinked `schemas` dirs and metadata symlinks are handled more conservatively than the oracle. Cause (medium-high confidence): safety hardening and parser capability are concentrated in shared helpers with partial shape coverage; fixes target reported shapes. Prevention: add a table-driven valid-YAML parser/editor matrix including multi-line flow with quotes/comments, and route `preset add` and `preset extract` through one explicit safe-write helper with a documented symlink policy (inside-root symlink decision) plus tests for both commands. Limits: local Linux deterministic probes against the pinned 2.4.1 oracle; no native Windows/macOS, CI, full differential harness, or host/model trials.

## Tested snapshot

- Source snapshot verified: `22a5c7eb6590e423bcfe2337f8a519679f7475f824846ad7a2a851ea490e354e`.
- Change-scope hash: `aaf6a86dfdef879b1a6a846937231515e740ac0237574f7a27b003186d3bb3a3`.
- Whole snapshot verified: `8dfcfa90c72b60104d769a5f0bb22875293d41b6dcc12b49692823376562a348`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
