# I14 verification report — `i14-verify-05`

- Run: `engine-i14-presets-store`, record version 11 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: round-5 task `i14-verify-05` (role `factory-verifier`, task `i14-t11-verify-review`; no separate invocation-ID field was supplied beyond the run/round context).
- Input source snapshot: `a867eac8c88bf861ee49f187c0a495e022139acc062851b5575ae1277e8184c3`.
- Change-scope hash: `52f1a0c8506711241169fe03c46eecf3edb31970d95052692094fa09e92833f1`.
- Whole snapshot: `3d13624a622c6e2b6639a1ebb47da4e99037c2c6ac222afbb778b315b7f0e4b8`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md` and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Working tree was read-only during verification; only this report file was added. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before and after the checks. Probe fixtures/logs are under `/tmp/opencode/i14-verify05/`.

## Verdict

**PASS WITH NOTES** — all round-4 blocking findings R4-01, R4-02 and R4-03 are corrected and independently verified on this snapshot; the actionable N4-01/N4-02 corrections are present with direct tests and match observed behavior; all named gates pass; no blocking contract deviation or regression was found. Non-blocking wording/precedence/comment-placement observations are recorded below.

## Blocking findings

None.

## Round-4 corrections independently verified

### R4-01/R4-02 — Parsed-node top-level spans, key discovery and extract cross-check: fixed

- `src/compat/preset_edit.rs:319-394` `top_level_spans` now loads `MarkedYamlOwned`, converts character spans to byte offsets (`:272-283`), derives top-level key names from `marked_scalar_string` (`:255-262`), rejects explicit/decorated keys outside the node span (`:340-353`) and non-string keys (`:337-339`), and computes block/flow/scalar spans from parsed node ranges (including block collections through the last non-comment content line and flow collections through their closing line).
- `src/compat/preset_cmd.rs:646-665` cross-checks parsed known top-level keys (`schema`, `presets`, `rules`, `operations`, `lifecycle`) against span names and fails closed `preset_edit_failed` before planning writes on mismatch; moved-key collection (`:666-671`) uses those spans.
- Independent oracle probes (`/tmp/opencode/i14-verify05/probe.py`, `probe2.py`; raw engine and `node /tmp/opencode/openspec-2.4.1/bin/openspec.js`):
  - Tagged/anchored quoted scalars in earlier flow settings (`extra: { a: !!str "x { y" }`, `&q`, `context` flow, CRLF and BOM variants): engine exit 0, `rules` moved out of config and into preset with `proposal: [rule]`, surrounding config bytes preserved — config/preset contents match oracle exactly.
  - Tagged key `!!str rules:` and escaped quoted key `"rul\u0065s":`: engine exit 0, moved/removed from config; preset contains the raw key spelling and parses/validates (`list --json` succeeds); oracle likewise extracts `rules` (preset cleans key spelling). No silent partial extraction.
  - Explicit key `? rules`, multiline explicit key `?\n  rules`, non-string integer key `1: keep`, and sequence key `? [a, b]` all fail closed before writes (`Couldn't edit ... automatically.` with `Edit it by hand.`); config and folder unchanged. Oracle rejects explicit extract; engine is stricter for non-string keys (allowed fail-closed behavior).
  - Block/no-trailing-newline/Unicode/BOM/CRLF/comment/indentation shapes: `context: |` folded/block context, Unicode comments/values, BOM+CRLF+Unicode, multiline quoted/plain context, flow collections with inline/trailing comments, settings at EOF without trailing newline, and nested block collections all extract matching oracle config/preset bytes and pass `list --json`.
  - Anchor loss referenced elsewhere (`rules: &shared ...` + `extra: *shared`) still fails closed with `Couldn't edit` (not `Couldn't read`/malformed YAML); unreferenced flow anchor moves with its key matching oracle.
  - Evidence wording precision (non-blocking): an anchored key `&a rules:` is accepted and moved with its anchor (`src/compat/preset_edit.rs:336-353` detects prefix text only, and saphyr includes the key anchor in the node span); explicit keys and non-string keys do fail closed. The moved preset validates and unreferenced anchors are preserved; alias references fail closed. See N1.

### R4-03 — Metadata anchor/alias/tag/block-anchor fail closed: fixed

- `src/compat/preset_edit.rs:519-576` scans the targeted setting for `&`/`*`/`!` annotation tokens outside quotes/comments (skipping block-scalar body content when the value begins with `|`/`>`), and `replace_setting_scalar` (`:580-595`) returns `cannot_edit` before any edit/verification; `plan_extract` computes metadata rewrites before building/running any write steps (`preset_cmd.rs:746-783,792-878`).
- Tests `preset_extract_fails_closed_on_metadata_annotations` (`test/i14.rs:3865-3908`) cover alias, anchor, tag and block-scalar anchor with exit 1, `Couldn't edit`/`Edit it by hand.`, unchanged config/metadata bytes and absent preset folder.
- Independent probes (`probe.py`/`probe2.py`): alias (`base: &s ...; schema: *s`), anchor (`schema: &s spec-driven`), tag (`schema: !!str spec-driven`), block+anchor (`schema: &s >-`/`&s |-`) all exit 1 `Couldn't edit .../.openspec.yaml automatically.` / `Edit it by hand.`, with metadata/config bytes unchanged and no preset folder created (oracle succeeds preserving annotation for anchor/tag/block forms; engine fail-closed matches the contract decision). Comment containing `& * !` is preserved and succeeds (`preset: mine # & * ! comment`, matching oracle); non-targeted annotations (`base: &b`, `created: *b`) are preserved and match oracle; block-scalar metadata without annotations rewrites to `preset: mine`, including CRLF and BOM variants.

### N4-01/N4-02 — Error precedence and direct symlink/rollback/metadata tests: fixed as scoped

- `src/compat/preset_cmd.rs:613-674` now performs linked-name collision and existing preset-file checks before target collection subdir preflight, and strict project-settings validation before `ensure_collection_subdir`; direct test `preset_extract_symlink_preflight_preserves_pinned_error_precedence` (`test/i14.rs:3911-3967`) asserts linked-name collision and invalid project rules win over symlinked `presets` with no writes. Independent probe confirmed identical messages and untouched trees.
- `test/i14.rs:3969-4071` directly covers active-change metadata symlink skip/warning (`Warning: these changes no longer get the project's rules: demo`, symlink and target unchanged), symlinked `schemas` directory rejection, and inside-root `config.yaml` symlink rejection with `config.yaml is not a regular file.` / `Nothing was changed.` and rollback (`folder` absent, link/target unchanged). Independent probes reproduced all three plus `preset_extract_rejects_preexisting_symlink_targets_without_changes`.
- N4-02 precision fixes verified in source: block-scalar metadata exact bytes and no `schema:`/`spec-driven` (`test/i14.rs:3445-3493`); permissive rollback error disjunction removed (`:2413,2433` assert `Couldn't create the preset:` and `Nothing was changed.`); dedicated `context` failure root assertion now checks `root < path < source < store_id < binding < members < status` (`:3624-3640`).

### Prior R3/R2/R1 fixes and accepted divergences

- Full suite (762 tests, including 60 `test/i14.rs` tests) passes, covering prior round-1/2/3 fixes: block-scalar metadata replacement, plain-scalar/flow punctuation, `context` failure/success root JSON raw shapes, symlink containment/undo/rollback, extract rollback modes/bytes, BOM configs, and accepted divergences (`skip_specs` rendering, doctor I13-D-13 boundary, offline repo policy, partial `asks`, init scope). No regression observed in code inspection or tests.

## Non-blocking findings / observations

### N1 — Evidence wording: anchored top-level key is accepted, not rejected as a decorated key

- **Location**: `src/compat/preset_edit.rs:336-353`; claim at `implementation-evidence.md:90` (“explicit/decorated top-level keys and non-string keys fail closed”).
- **Observed**: config `schema: spec-driven\n&a rules:\n  proposal: [rule]\ncontext: keep\n` extracts with exit 0; `&a rules:` moves intact into the preset (valid parse/list), `context: keep` remains, config bytes otherwise preserved. Oracle also exits 0 (with a different anchor placement in config). Explicit keys (`? rules`, multiline explicit) and non-string keys fail closed; alias references to the moved anchor fail closed (`Couldn't edit`/root parse error).
- **Impact**: no data loss or invalid YAML observed; only the blanket evidence wording is broader than behavior. Either document anchored keys as accepted/preserved or add an explicit node-property rejection if fail-closed is required for anchors on keys.

### N2 — Remaining extract symlink-preflight precedence for schema/lifecycle validation errors

- **Location**: `src/compat/preset_cmd.rs:672-705` (`ensure_collection_subdir` at `:673-674` precedes `project_default_schema` at `:675-676` and lifecycle validation at `:694-705`); same class as prior N4-01, which is fixed for linked-name and project-settings errors.
- **Reproduction** (`/tmp/opencode/i14-verify05/probe3.py`): config `schema: nonexistent\nrules:\n  proposal: [rule]\n` with symlinked `<target>/presets` reports `The preset collection can't be used: .../presets is not a regular folder.` instead of `Can't use the project's default schema: ...`; config with invalid top-level lifecycle (`lifecycle:\n  - id: x`) and symlinked `<target>/schemas` reports the symlink collection error instead of `The project's lifecycle actions aren't valid: ...`.
- **Impact**: no writes and no escaped files; only diagnostic precedence on a specially constructed unsafe target. Pinned linked-name/project-settings precedence is preserved as claimed.

### N3 — Minor comment-placement byte divergence for an indented trailing comment inside a moved block

- **Location**: `src/compat/preset_edit.rs:293-313` trims trailing comment lines from block collection spans; `change_settings` (`:504-514`) reinserts added settings before the remaining text and strips leading indentation of the remaining first line.
- **Reproduction**: config `schema: spec-driven\nrules:\n  proposal: [rule]\n  # inside\ncontext: keep\n`; engine leaves `# inside` in `openspec/config.yaml` at column 0 before `context: keep`, while oracle moves `  # inside` into the preset. Comment text is preserved (not lost) and config/preset parse successfully; divergence is placement/indentation only. Evidence documents document-header comment placement as a residual limit; this is another small comment-placement case.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 762 passed / 0 failed across bin + 23 integration targets (`test/i14.rs` 60 passed) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python/Node suites, whitespace check) |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; matches recorded 2.4.1 oracle module |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify05/assets --record /tmp/opencode/i14-verify05/asset-source.json` then `diff -r` and `diff` | exit 0; 30 embedded assets and `asset-source.json` identical |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep preset/store new files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; only `std::process::id()` in unit-test temp names; no network/process API |
| Parity ledger inspection | JSON/hash inspection | 2.3.0 snapshot SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`, 363 base rows; I14 overlay present |
| Scope control | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=a867eac8…`, `change=52f1a0c8…`, `all=3d13624a…`, HEAD `192305cf…` before and after checks |
| Isolated engine-vs-oracle probes | `/tmp/opencode/i14-verify05/{probe.py,probe2.py,probe3.py}` plus raw CLI invocations against `/tmp/opencode/openspec-2.4.1` | Verified R4-01/R4-02 flow/tagged/anchored/escaped/explicit/key/block/multiline/CRLF/BOM shapes, R4-03 metadata annotation fail-closed plus comment/non-target preservation, N4-01/N4-02 symlink precedence/metadata/schemas/inside-root config rollback, EOF/Unicode/comment shapes |

## Coverage and unverified limits

- Round-4 corrections and newly added direct tests were inspected in source and exercised by the full suite; independent probes directly checked the corrected shapes against the pinned oracle. Prior round-1/2/3 corrections and accepted divergences are covered by the passing 762-test suite and prior reports; not every previously disclosed residual limit (e.g. `presets: !!null`, multi-line empty flow parser failure, nested indentless/flow `presets` edit limits) was individually re-probed this round.
- Not executed/claimed: full differential harness (previously timed out; not a pass), native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset retrieval, 2.5.x/2.6.x behavior. Windows-target compile/clippy is compile evidence only.
- `implementation-evidence.md` commands/results match this snapshot for test counts (762/60), formatter/clippy/check, strict parity, `scripts/verify.sh`, registry/asset determinism, dependency scan and scope; the minor wording overstatement in N1 and residual limits above are non-blocking.

## PDSA summary and lesson candidate

- **Plan**: Independently verify the round-4 corrected snapshot `a867eac8…`/`52f1a0c8…`/`3d13624a…` against the I14 contract, pinned 2.4.1 oracle and R4-01..R4-03/N4-01/N4-02 claims, rerunning all named gates and focused engine-vs-oracle probes without editing project artifacts.
- **Do**: Ran diff/fmt, Linux and Windows-target clippy/check, full `cargo test --locked`, strict parity, `scripts/verify.sh`, registry/asset determinism and dependency/scope scans; read `preset_edit.rs`, `preset_cmd.rs` extract path and new tests; ran isolated probes for tagged/anchored quoted flow scalars, tagged/escaped/explicit/anchored/non-string keys, block/multiline/CRLF/BOM/Unicode/comment shapes, metadata alias/anchor/tag/block-anchor, symlink precedence, metadata/schemas/config-symlink rollback.
- **Study**: R4-01/R4-02 silent partial extraction paths are fixed via parsed node spans, parsed key names and extract cross-check; R4-03 annotation forms fail closed before writes with unchanged trees; N4-01/N4-02 corrections and tests match claims; all 762 tests and gates pass. Remaining observations are non-blocking wording (anchored key accepted), symlink preflight precedence for schema/lifecycle errors, and minor comment-placement divergence.
- **Act**: Read-only verifier; report PASS WITH NOTES and observations to orchestrator/implementer. No source, test, contract, `run.json` or `events.jsonl` edits were made.

**Lesson candidate (English, for orchestrator to record)**: Context: round-4 fixes derived YAML edit spans from parsed `MarkedYamlOwned` nodes and added a parsed-key cross-check plus metadata annotation rejection. Evidence: snapshot `a867eac8…`/`3d13624a…` passes all gates (762 tests, 60 I14, strict parity, `scripts/verify.sh`, registry/asset determinism), and independent 2.4.1 oracle probes confirm tagged/anchored quoted flow scalars, tagged/escaped keys, block/multiline/CRLF/BOM extraction, metadata alias/anchor/tag/block-anchor fail-closed with untouched trees, and symlink precedence/rollback tests. Residual non-blocking: an anchored top-level key (`&a rules:`) is accepted and moved with its anchor rather than rejected, because the prefix check only sees text before the node span while saphyr includes key anchors in that span; extract symlink preflight still precedes schema/lifecycle validation errors; an indented trailing comment inside moved `rules` remains in config at column 0 while oracle moves it (comment preserved). Cause (high confidence): node-span property decorations are not uniformly distinguished from accepted key spellings, and safety preflight insertion points are chosen per reported error pair rather than full source-order validation. Prevention: add adversarial table-driven cases for every YAML node-property position (key/value anchors, tags, aliases) to either reject or explicitly preserve/document each; reorder preflight after all pinned validation or document extra safety precedence; include trailing/indented comment cases in byte-preservation tests. Limits: local deterministic probes against pinned 2.4.1; no native Windows/macOS runtime, CI, full differential harness, or host/model trials.

## Tested snapshot

- Source snapshot verified: `a867eac8c88bf861ee49f187c0a495e022139acc062851b5575ae1277e8184c3`.
- Change-scope hash: `52f1a0c8506711241169fe03c46eecf3edb31970d95052692094fa09e92833f1`.
- Whole snapshot verified: `3d13624a622c6e2b6639a1ebb47da4e99037c2c6ac222afbb778b315b7f0e4b8`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
