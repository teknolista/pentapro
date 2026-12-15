# Independent code review — I14-T11 round 9 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 17 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`)
- Reviewer role: `factory-reviewer` (independent, read-only except this report)
- Invocation: `i14-review-09` (dispatch event `e-i14-review-09-dispatched` in `events.jsonl`; orchestrator completion capture pending)
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before writing this report):
  - Input source snapshot: `06fa287bb2fee73ba021df803f62139f1602f31371deb1e802b4f07bdc64508d`
  - Change-scope hash: `3acc17dd00201c0f353ab42dbf2ea56d4acee02a2573dacc729d565df9338c3f`
  - Whole snapshot: `e92c768ba8abdf964ed272bd93caccc3daaff8a9b8c089eeefe4f3950c1f9a59`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML used for independent parsed-value/raw checks. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Scope: current uncommitted source/new files (especially `src/compat/preset_cmd.rs:666-747`, `src/compat/preset_edit.rs`, `test/i14.rs:4371-4650`) and `implementation-evidence.md` section “T11 round-8 corrections”, `proof.md:73`. Prior reports (`review-i14-08.md`, `verify-i14-08.md`) were context only; current code/tests were inspected and independently exercised. Probe fixtures/logs live under `/tmp/opencode/review9/`. No source, test, contract, `run.json` or `events.jsonl` files were modified; only this report was added.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent. The prior read-only reconstruction `/tmp/opencode/i14-verify07/oracle-src` was identity-verified in this session: HEAD `288182470c89874d098609396b98ce129ff4d4ab` and `dist_tree_sha256` `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` match the recorded 2.4.1 identity. It was used read-only for one warning-output comparison; no fresh oracle build, registry/asset capture check, or full differential run was performed.

## Verdict

**PASS WITH NOTES** — R8-01 is fixed and independently verified. Moved spans are collected in parsed source order, concatenated with a single blank separator only before the first moved setting, guarded against a non-last span lacking a trailing newline, and checked for original-vs-preset moved-value equality before any planning write. Previously corrupting/fail-closed reversed source-order EOF shapes now succeed with parsed moved values equal to the original and separate top-level keys; ordinary YAML shapes showed no new false rejection, and verification failures left config unchanged with no created folder. N8-01's uniformly indented root-mapping limitation is documented and matches fail-closed behavior in both `preset add` and `preset extract`; N8-02's CRLF EOF and flow-at-EOF test rows are present and assert success/removal/preset/BOM/list effects. All named gates pass on this snapshot (767 Rust tests, strict parity 5, `scripts/verify.sh`, fmt, Linux/Windows-target check and clippy). No blocking findings remain. Non-blocking notes record a source-order side effect on the extract warning's `<moved>` list order versus 2.4.1, plus minor test/evidence precision gaps and oracle availability.

## Blocking findings

None.

## R8-01 independently verified

- **Source-order collection**: `src/compat/preset_cmd.rs:666-671` now iterates `top_level_spans` in parser/file order and filters membership with `MOVED`, instead of iterating fixed `MOVED` order. `MOVED` is still the canonical membership list at `:645`.
- **Construction and guards**: `src/compat/preset_cmd.rs:706-720` emits `schema: <quoted>\n`, pushes the blank line only before the first moved span (`index == 0`), normalizes CRLF to LF (`text.replace("\r\n", "\n")`), rejects a non-last normalized span that lacks a trailing `\n` (`:715-717`), and concatenates exact normalized span text without trimming or adding trailing newlines.
- **Pre-write semantic check**: `src/compat/preset_cmd.rs:720-739` parses the original config and the constructed preset, finds each moved key in both mappings, and returns `config_edit_failed` on any missing key or `YamlOwned` inequality. This runs before `edit_extract_config` (`:747`), active-change planning/replacement (`:751-819`), and `ExtractPlan` step execution. `ensure_collection_subdir` (`:555-585`, called at `:704-705`) only validates existing paths and creates nothing. `edit_extract_config`/`change_settings` are pure string transformations and semantic validation.
- **No-write failure placement**: an independent uniformly indented root config that reaches the preset-parse/equality check exits 1 with `Couldn't edit <config> automatically.` / `Edit it by hand.`, leaves config bytes unchanged, creates no output folder, and leaves no partial preset; `preset add` does the same with config bytes unchanged. Cross-anchor and duplicate-key fail-closed inputs likewise leave config unchanged and no folder.
- **Independent probes** (`/tmp/opencode/review9/{probe,probe_focus,probe_extra}.py`; `target/debug/pentapro compat openspec preset extract mine <folder>` with PyYAML parsed equality + raw-byte/config assertions):
  - The exact prior silent-corruption shape (`schema: spec-driven\nlifecycle: {...}\noperations: ... guidance: - |\n line1` with no final newline) now exits 0, preserves separate `lifecycle:` and `operations:` keys, has parsed moved values equal to the original, and raw preset ending `line1` with no added newline.
  - All two-key orders and all three-key permutations with an EOF no-final-newline moved setting succeed under LF and CRLF for `|`, `|+`, `>`, `>+`, including inline or empty `lifecycle: {}` before EOF `operations`/`rules`, `operations` before EOF `rules`, `rules`/`operations`/`lifecycle` in reversed order, and `schema` after moved settings. Parsed values equal original; raw endings preserve `line1`; no glued key text; config loses moved keys and preserves `context`/unrelated content.
  - Extended shapes also pass: comments/blank lines before/between/after and inline comments, flow collection followed by EOF block scalar, multiline quoted scalars, tagged values/keys, anchored top-level keys, anchored/aliased values contained within moved settings, BOM+CRLF+reversed order, BOM-first moved key, document header/footer, trailing-comment flow at EOF, mixed EOL, and keep-chomping whitespace lines.
  - `preset_text` verification is not blindly passing: cross-context anchors fail closed, duplicate top-level/nested keys fail at parse/validation, CR-only line endings fail closed, and custom `%TAG` directive tags fail closed; all leave config unchanged/no folder. Uniformly indented root mappings remain fail-closed and are documented at `implementation-evidence.md:128-129`.
  - Repository test `preset_extract_preserves_block_scalar_trailing_newlines_semantically` (`test/i14.rs:4371-4579`) now covers reversed source order with EOF `|`/`|+`/`>`/`>+` no-final-newline scalars, parsed top-level equality via saphyr, separate key checks, raw `line1` endings, and absence of `line1lifecycle`/`line1operations` glued text. Assertions are effective and match runtime behavior.

## N8-01 / N8-02 and evidence/proof verification

- **N8-01 — uniformly indented root mappings**: `implementation-evidence.md:128-129` now discloses that uniformly indented root block mappings fail closed in `preset add`/`preset extract` without data loss. Independent probe confirmed both commands exit 1 with pinned `Couldn't edit <path> automatically.` / `Edit it by hand.`, unchanged config, and no folder/preset for extract. Fail-closed behavior in extract now occurs during pre-write preset construction/verification rather than after preset creation, still with no writes.
- **N8-02 — CRLF EOF and flow-at-EOF tests**: `test/i14.rs:4444-4459` covers LF/CRLF `|+` EOF and CRLF `>+` EOF trailing blank lines with parsed equality and exact normalized raw ending `line1\n\n`; independent CRLF probes pass. `test/i14.rs:4582-4650` adds `multiline-nonl` and `trailing-comment` acceptance rows; the loop asserts success, BOM expectation, removal of `rules:` from config, presence of `rules:`/`proposal: [rule]` in preset, and `list --json` success. Independent probes confirm parsed values are equal and `# tail comment` remains in config, though the repository test does not assert those two effects (N9-03).
- **Evidence / proof**: `implementation-evidence.md:123-129` accurately describes source-order collection, first-only separator, non-last newline guard, pre-write value equality, new semantic/CRLF/flow cases, and the indented-root residual limit. The claim that both reversed-order shapes were tested “under LF/CRLF” is slightly broader than the repository rows (N9-02). Counts at `:22` (767 total, 65 `test/i14.rs`) match the executed suite; `proof.md:73` accurately records round-8 findings/fix and that full differential timed out rather than passing, with round-9 verify/review/accept pending before this report.

## Prior fixes, regressions and gates

- Full Rust suite: **767 passed / 0 failed** across 24 test targets, including 65 `test/i14.rs` tests. Strict parity `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`: 5 passed.
- `cargo fmt --all --check`, `git diff --check`, Linux `cargo clippy --locked --all-targets --quiet -- -D warnings`, Windows-target `cargo check --locked --target x86_64-pc-windows-msvc --all-targets`, and Windows-target clippy all exit 0.
- `bash scripts/verify.sh` exit 0: plugin metadata, collection links/anchors, 20 evaluation cases, Python 237 tests (1 skipped) plus 14/26/15 suites, Node 27+4 tests, whitespace check.
- `Cargo.lock` unchanged; `Cargo.toml` adds only the `[[test]] i14` target; new preset/store runtime files have no network/process APIs (only `std::process::id()` in unit-test temp names). Scope reproduction matched assigned source/change/whole-snapshot/HEAD before and after probes.
- Prior round fixes (metadata annotation fail-closed, parsed spans/keys, rollback/symlink containment, root JSON field ordering, store/update behavior, strict parity/gates) show no regression in the full suite and focused probes.

## Non-blocking findings / notes

### N9-01 — Source-order moved collection changes the extract warning's `<moved>` list order versus 2.4.1 on noncanonical config order

- **Location**: `src/compat/preset_cmd.rs:666-671` (`moved` collected in source span order), `:903` (`moved_settings` derived from that Vec), `:1030-1034` (`moved.join(", ")` in stderr warning).
- **Expected reference**: 2.4.1 `dist/core/presets/extract.js:17,32-36` builds the moved map by iterating fixed `MOVED_SETTINGS = ['rules', 'operations', 'lifecycle']`; `dist/commands/preset.js:50` prints `plan.movedSettings.join(', ')`; the 2.4.1 test (`test/commands/preset-extract.test.ts:325`) expects `rules, operations, lifecycle`.
- **Observed**: with config order `lifecycle: {}`, `rules: ...`, `operations: ...` and a losing active change (`.openspec.yaml` `schema: other`), engine stderr is `Warning: these changes no longer get the project's lifecycle, rules, operations: other`; the identity-verified 2.4.1 reconstruction prints `Warning: these changes no longer get the project's rules, operations, lifecycle: other`. With reversed `operations`, `rules` config, engine prints `operations, rules` versus oracle `rules, operations`. Engine preset raw key order also follows source order (`lifecycle`, `rules`, `operations`) versus oracle canonical order; the preset difference is semantically inert and consistent with the R8-01 source-order correction direction, but the warning text order changed as an unintended side effect.
- **Impact / classification**: low, user-visible stderr wording order only on configs whose moved keys are not in canonical order; no data loss or behavioral decision difference. Non-blocking, but a parity regression relative to 2.4.1 and prior engine behavior. Minimal correction: keep `moved` source order for preset construction, but derive `moved_settings` for the warning from canonical `MOVED.iter().filter(...)` order, and add a reversed-config warning assertion.

### N9-02 — Reversed `operations`-before-EOF-`rules` and empty-lifecycle test rows are LF-only; evidence wording can read as both reversed orders under LF/CRLF

- **Location**: `test/i14.rs:4515-4541` (lifecycle-before-operations loop runs LF/CRLF) vs `:4542-4566` (`.join("\n")` only) and `:4567-4578` (LF only); `implementation-evidence.md:127`.
- **Observed**: `implementation-evidence.md:127` says reversed source order (`lifecycle` inline before EOF `operations` guidance; `operations` before EOF `rules`) with `|`/`|+`/`>`/`>+` EOF no-final-newline scalars “under LF/CRLF”. Only the first reversed shape runs both EOLs; the second and empty-lifecycle rows run LF only. Independent probes confirm CRLF variants of both shapes pass with parsed equality and separate keys.
- **Impact**: no behavioral gap; wording or additional CRLF rows would tighten provenance/regression strength. Non-blocking.

### N9-03 — Flow-at-EOF acceptance test asserts containment rather than parsed moved values or trailing-comment retention

- **Location**: `test/i14.rs:4633-4648`.
- **Observed**: the loop asserts config BOM expectation/no `rules:`, preset contains `rules:`/`proposal: [rule]`, and `list --json` success, but for the new `trailing-comment` row it does not assert that `# tail` survives in config, and it does not parse preset values for equality (the prior N8-02 recommendation). Independent probes confirm parsed `rules` equality and config retention of `# tail comment`.
- **Impact**: extraction behavior is correct; optional test strengthening by parsing preset moved values and asserting unrelated comment bytes. Non-blocking.

### N9-04 — Designated oracle path absent; identity-verified prior reconstruction used only for one comparison

- **Observation**: `/tmp/opencode/openspec-2.4.1` was absent this session. `/tmp/opencode/i14-verify07/oracle-src` matched recorded 2.4.1 HEAD `28818247…` and `dist_tree_sha256` `616a102b…`; it was used read-only for the N9-01 warning comparison. No repository artifact was missing; primary R8-01 findings were independently substantiated with engine/PyYAML probes and saphyr tests.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=06fa287b…`, `change=3acc17dd…`, `all=e92c768b…`, HEAD `192305cf…` before probes and again before writing this report |
| Build | `cargo build --locked --quiet` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked --quiet` | exit 0; 767 passed / 0 failed across 24 targets; `test/i14.rs` 65 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection metadata/links/inventory, 20 evaluation cases, Python 237 tests with 1 skip + 14/26/15 suites, Node 27+4 tests, whitespace) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files | `Cargo.lock` unchanged (exit 0); `Cargo.toml` only adds `[[test]] i14`; no runtime network/process API (only `std::process::id()` in unit-test temp names) |
| Oracle reconstruction identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; dist tree SHA-256 computation | HEAD `28818247…`; tree hash `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` matches recorded 2.4.1 identity |
| Independent extract probes | `/tmp/opencode/review9/{probe,probe_focus,probe_extra,probe_warning}.py` using `target/debug/pentapro compat openspec` + PyYAML | All ordinary/reversed/EOF/CRLF/BOM/comment/flow cases passed expected parsed equality/raw/config checks; fail-closed cases (indented root, cross-anchor, duplicate keys, CR-only, `%TAG` custom directive) left config unchanged/no folder; 3 harness rows were excluded/adjusted for PyYAML custom-tag constructor or intentionally invalid alias settings shape; warning-order comparison reproduced N9-01 |
| Indented-root add/extract probe | Direct engine invocation with uniformly indented config | both exit 1, pinned `Couldn't edit`/`Edit it by hand.`, config bytes unchanged, no folder |

Not executed/claimed this round: fresh pinned-oracle build, registry/asset determinism against 2.4.1, full differential harness (previous timeout not a pass), acceptance-merge simulation rerun, native Windows/macOS runtime, GitHub CI, host/model trials, network-backed presets or 2.5.x behavior.

## PDSA summary and lesson candidate

- **Plan**: Independently re-review snapshot `06fa287b…` / `3acc17dd…` / `e92c768b…` against the I14 contract and round-8 review/verify findings, concentrating on source-order moved-span construction, newline guard/separators, pre-write moved-value equality, reversed/EOF block-scalar shapes, N8-01/N8-02 evidence and test assertions, warning-output parity, and all named gates.
- **Do**: Read current `preset_cmd.rs`, `preset_edit.rs`, `test/i14.rs:4371-4650`, `implementation-evidence.md`, `proof.md` and prior reports; ran diff/fmt/build/Linux clippy/Windows-target check+clippy/full 767-test suite/strict parity/`scripts/verify.sh`/dependency and scope checks; executed focused PyYAML/raw-byte probes over reversed two/three-key source orders, all chomp styles LF/CRLF, comments/blank lines/BOM/flow/anchors/duplicates/indented root, and compared reversed-config extract output with the identity-verified 2.4.1 reconstruction.
- **Study**: R8-01 is fixed with source-order spans, first-only separator, non-last newline guard, and pre-write equality; no corruption/data loss or partial writes reproduced on prior failures or ordinary YAML shapes; N8-01/N8-02 changes are present and effective; all gates pass. Two minor wording/coverage gaps remain, and an unintended non-blocking parity side effect was found: warning `<moved>` order follows source order rather than oracle canonical `rules, operations, lifecycle` when config keys are reordered.
- **Act**: Read-only reviewer; no source/test/contract/run-record/events edits. Report PASS WITH NOTES with N9-01..N9-04 non-blocking notes; no blocking correction round required.

**Lesson candidate (English, for orchestrator to record):** Context: round-9 review of snapshot `06fa287b…`/`e92c768b…` after the R8-01 source-order moved-span fix in `preset extract`. Evidence: `preset_cmd.rs:666-747` gathers moved spans in source order, adds a blank separator only before the first span, rejects non-last spans without trailing newline, and parses original vs constructed preset for moved-value equality before planning writes; independent probes over reversed two/three-key orders, `|`/`|+`/`>`/`>+` EOF no-final-newline LF/CRLF, comments/BOM/flow/anchors/indented-root fail-closed all behaved as expected; full 767 tests, strict parity, `scripts/verify.sh`, fmt, and Linux/Windows-target check/clippy pass. Cause (high confidence): collecting spans by source order fixed concatenation corruption but the same Vec also feeds the stderr `Warning: ... <moved>` list (`preset_cmd.rs:903,1030-1034`), while 2.4.1 builds its warning list in fixed `MOVED_SETTINGS` order; reversed configs now output `operations, rules` instead of `rules, operations` (identity-verified prior reconstruction). Correction/result: no blocking defect; recommended decouple warning list from source-order construction by filtering canonical `MOVED` order and adding a reversed-config warning test. Prevention: when changing collection order for serialization/safety, audit every consumer of that collection for output-order contracts (warnings, messages, raw files) and keep canonical/display order separate from byte-preserving source order. Applicability limits: local Linux deterministic engine/PyYAML probes; designated 2.4.1 oracle path absent, identity-verified prior reconstruction used for the warning comparison; no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `06fa287bb2fee73ba021df803f62139f1602f31371deb1e802b4f07bdc64508d`
- Change-scope hash: `3acc17dd00201c0f353ab42dbf2ea56d4acee02a2573dacc729d565df9338c3f`
- Reviewed whole snapshot (before this report): `e92c768ba8abdf964ed272bd93caccc3daaff8a9b8c089eeefe4f3950c1f9a59`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: PASS WITH NOTES**
