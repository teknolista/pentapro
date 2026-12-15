# I14 verification report — `i14-verify-09`

- Run: `engine-i14-presets-store`, record version 17 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-09` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-09-dispatched` in `events.jsonl`). Host completion capture is pending.
- Input source snapshot: `06fa287bb2fee73ba021df803f62139f1602f31371deb1e802b4f07bdc64508d`.
- Change-scope hash: `3acc17dd00201c0f353ab42dbf2ea56d4acee02a2573dacc729d565df9338c3f`.
- Whole snapshot: `e92c768ba8abdf964ed272bd93caccc3daaff8a9b8c089eeefe4f3950c1f9a59`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (round-8 corrections), and prior reports `verify-i14-08.md`, `review-i14-08.md` as context; current source/tests were inspected and independently exercised.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML 6.0.1. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was added. Probe fixtures/logs are under `/tmp/opencode/i14-verify09/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and again before writing this report.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent. The prior read-only reconstruction `/tmp/opencode/i14-verify07/oracle-src` was identity-verified: HEAD `288182470c89874d098609396b98ce129ff4d4ab` and `dist_tree_sha256` `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` (via `capture_integrations_assets.tree_hash`) match the recorded 2.4.1 identity; one comparison probe used it. Independent semantics otherwise used PyYAML and the repository's saphyr tests.

## Verdict

**PASS WITH NOTES** — R8-01 is fixed and independently verified: moved spans are collected in source order, concatenated with only the first-span blank separator, guarded against a non-last missing newline, and checked for original-vs-preset moved-value equality before writes; previously failing reversed-source-order EOF shapes all succeed with equal parsed values and separate keys. Uniformly indented root mappings remain documented fail-closed, N8 test additions are present and effective, evidence/proof counts and prior fixes hold, and all named gates pass. No blocking findings. Minor non-blocking coverage/wording notes are below.

## Blocking findings

None.

## R8-01 independently verified

- **Source implementation**:
  - `src/compat/preset_cmd.rs:666-673`: moved settings are collected by iterating parsed `top_level_spans` in source order (`for (name, span) in &spans`) instead of fixed `MOVED` order; the only use of `MOVED` is membership.
  - `src/compat/preset_cmd.rs:706-720`: preset starts with `schema: <quoted>\n`; only the first moved span gets a preceding blank line; each span is CRLF->LF normalized; a non-last normalized span lacking a trailing `\n` fails closed with `config_edit_failed` before any write.
  - `src/compat/preset_cmd.rs:721-742`: parses the constructed preset and compares every moved top-level value against the parsed original config before `edit_extract_config`/`ExtractPlan` writes (`src/compat/preset_cmd.rs:747`). `ensure_collection_subdir` (`:555-585`) is read-only validation, not a write.
- **Independent probes** (`/tmp/opencode/i14-verify09/probe_round9.py`, 88/88 expected outcomes): using `target/debug/pentapro compat openspec preset extract mine <folder>` and PyYAML parsed-value/raw-byte assertions:
  - Previously failing variants now succeed with parsed moved values equal to the original and separate top-level keys: `lifecycle` inline before EOF `operations` guidance and `operations` before EOF `rules`, for `|`, `|+`, `>`, `>+` EOF no-final-newline block scalars under both LF and CRLF; `empty lifecycle: {}` and non-empty inline lifecycle before EOF operations; rules-before-EOF operations; operations-before-EOF lifecycle; all three moved settings in reversed order (`lifecycle`, `operations`, EOF `rules`); and the prior non-block-scalar fail-closed shapes (`rules` plain/`|-` at EOF, inline operations after lifecycle). Raw presets end at `line1`/`echo build` without an added newline and contain no glued text (`line1lifecycle`, `line1operations`, `line1rules` absent). Configs lose moved keys, retain `context`/schema/presets behavior, and `list --json` succeeds.
  - Source-order concatenation with comments/blank lines/unrelated settings between moved settings did not corrupt settings: root comments before/between/after moved keys, blank lines, inline comment after an inline moved value, indented root comments, `context` between moved settings, and `schema` between moved settings all pass with parsed moved equality and no glue.
  - Direct edge probes (`/tmp/opencode/i14-verify09/alias-cases`, `mid-cases`): alias-to-non-moved-anchor and moved-anchor-used-by-context fail closed with unchanged config and no preset file; moved-anchor-only succeeds; the non-last newline guard is verified by source inspection (ordinary valid-YAML spans include their line newline; CR-only line endings fail closed before writes with unchanged config and no folder).
- **Repository tests**: `test/i14.rs:4371-4579` (`preset_extract_preserves_block_scalar_trailing_newlines_semantically`) now includes reversed source order (lifecycle inline before EOF operations under LF/CRLF; operations before EOF rules under LF), empty inline lifecycle before EOF operations, parsed top-level equality via saphyr, separate-key and raw-ending assertions, and no-glued-text checks. The assertions are effective and match observed runtime behavior. Test count remains 65 in `test/i14.rs` (new cases added inside existing tests).

## N8-01 / N8-02 independently verified

- **Uniformly indented root mapping residual limit**: `implementation-evidence.md:128,129` documents that uniformly indented root block mappings fail closed in `preset add`/`preset extract` without data loss. Probe on a valid uniformly indented root mapping (`  schema: spec-driven` / `  rules:` … `context: keep`): both extract and add exit 1 with pinned `Couldn't edit <path> automatically.` / `Edit it by hand.`, config bytes unchanged, no collection/preset folder left by extract. Fail-closed behavior matches the disclosure (extract now fails in construction/equality validation rather than at preset read, still with no writes).
- **CRLF EOF keep-chomping/folded tests**: `test/i14.rs:4424-4450` includes `|+` LF/CRLF and `>+` CRLF at EOF with trailing blank lines and parsed/raw assertions; independent CRLF `|+`/`>+` EOF and before-key probes pass with exact normalized endings and equal values.
- **Flow-at-EOF cases**: `test/i14.rs:4581-4650` includes LF with/without final newline, CRLF, BOM, multiline-no-final-newline and trailing-comment cases, asserting success, BOM expectation, moved-key removal from config, preset match, and `list --json` success. Independent probes on those plus CRLF multiline/no-final-newline, same-line trailing comment, BOM+CRLF, and flow-after-inline-lifecycle confirm parsed moved values equal the original and separate keys.
- **Evidence/proof wording**: `implementation-evidence.md:127-129` matches the code and observed behavior; `pentapro/changes/openspec-presets-store/proof.md:73` round-8 summary matches the executed evidence and does not overclaim full differential execution. Counts claimed earlier (`767` total, `65` I14) remain accurate.

## Non-blocking notes

### N9-01 — Reversed `operations`-before-EOF-`rules` repository test rows are LF-only; evidence wording can read as both orders under LF/CRLF

- **Location**: `test/i14.rs:4542-4566` (`.join("\n")` only) vs `implementation-evidence.md:127` (“reversed source order (...) with `|`/`|+`/`>`/`>+` EOF no-final-newline scalars under LF/CRLF”) and `test/i14.rs:4567-4578` (empty lifecycle LF only).
- **Observed**: the lifecycle-before-operations loop (`:4515-4541`) runs both LF and CRLF; the operations-before-EOF-rules loop is LF only, and the empty-lifecycle case is LF only. Independent CRLF probes for both orders and all four block-scalar headers pass with parsed equality and separate keys.
- **Expected contract/impact**: no behavioral gap. Wording could be tightened or CRLF rows added for the second reversed-order loop. Non-blocking provenance/regression-strength observation.

### N9-02 — Flow-at-EOF acceptance test asserts containment rather than parsed moved values

- **Location**: `test/i14.rs:4639-4648`.
- **Observed**: the test asserts config lacks `rules:`, preset contains `rules:`/`proposal: [rule]`, and `list --json` succeeds, but does not parse the preset and compare moved values (the round-8 review suggested parsing preset values). Independent PyYAML probes confirm all listed cases preserve parsed `rules` values exactly.
- **Expected contract/impact**: extraction behavior is correct; no data-loss or contract gap found. Optional test strengthening: reuse `assert_moved_preserved`-style parsed equality in that test. Non-blocking coverage note.

### N9-03 — Designated oracle path absent; identity-verified prior reconstruction used for one comparison

- **Observation**: `/tmp/opencode/openspec-2.4.1` was absent; `/tmp/opencode/i14-verify07/oracle-src` matched the recorded 2.4.1 commit/tree identity and was used for one R8-01 comparison. The oracle exited 0 and wrote separate `operations`/`lifecycle` keys; the engine now also preserves separate keys and parsed values (raw placement/order differs per contract). No repository artifact was missing.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=06fa287b…`, `change=3acc17dd…`, `all=e92c768b…`, HEAD `192305cf…` before checks and again before writing this report |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 767 passed / 0 failed across 24 targets, including `test/i14.rs` 65 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (metadata/links/inventory, 20 evaluation cases, Python 237 tests with 1 skip plus 14/26/15 suites, Node 27+4 tests, whitespace) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; no network/process API in runtime code (only `std::process::id()` in unit-test temp names) |
| Snapshot hashes | `sha256sum pentapro/proof/parity-registry-2.3.0.json pentapro/proof/parity-registry-2.2.0.json` | 2.3.0 `ae3d32b8…`, 2.2.0 `c58d3c5e…` as recorded |
| Oracle reconstruction identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; `capture_integrations_assets.tree_hash(dist)` | HEAD `28818247…`; `dist_tree_sha256` `616a102b…` matches recorded identity |
| Focused extract probes | `python3 /tmp/opencode/i14-verify09/probe_round9.py` (PyYAML equality + raw endings + config/folder checks) | 88/88 expected cases passed; 4 fail-closed residual/CR-only probes unchanged/no folder; plus 3 mid-setting and 4 alias/edge probes |
| Oracle comparison | `node /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js preset extract mine ...` on the R8-01 lifecycle+EOF-operations case | oracle exit 0, separate `operations`/`lifecycle` keys; engine now passes the same case |

## Coverage and unverified limits

- Full differential harness was not rerun (historically timed out; not claimed as passed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed presets and 2.5.x behavior were not executed/claimed; Windows-target check/clippy is compile evidence only.
- Prior-round regression evidence relies on the full passing 767-test suite plus the focused probes above; unchanged earlier residual limits in `implementation-evidence.md:129` were not all individually re-probed this round.
- No source, test, contract, run-record or events changes were made by this verification; only this report was added.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `06fa287b…` / `3acc17dd…` / `e92c768b…` after R8-01/N8 corrections, focusing on source-order moved-span construction, separator/newline guard, pre-write moved-value equality, reversed-order/EOF and comment/blank-line cases, N8 residual-limit/test/evidence accuracy, and all named gates without editing project artifacts.
- **Do**: Inspected current `preset_cmd.rs:666-747`, `preset_edit.rs:331-442`, `test/i14.rs:4371-4650`, evidence/proof and prior reports; ran diff/fmt/build/clippy (Linux + Windows-target check/clippy), full 767-test suite (65 I14), strict parity, `scripts/verify.sh`, dependency/snapshot scans and scope reproduction; ran 88 focused PyYAML/raw-byte extract probes plus mid-setting/alias/residual probes and one identity-verified oracle comparison.
- **Study**: R8-01 fixed as claimed: source-order spans, first-only separator, non-last newline guard, and pre-write parsed equality all present; all previously failing reversed-order EOF shapes now succeed with equal parsed values/separate keys; comments/blank lines and interleaved unrelated settings do not corrupt settings; uniform-indented mappings fail closed unchanged/no folder as documented; N8 test cases are present and prior gates pass. Minor non-blocking precision notes N9-01..N9-03 only; no blocking finding.
- **Act**: Read-only verifier; report PASS WITH NOTES to orchestrator/implementer; no correction round required. Optional future tightening: add the missing CRLF rows for operations-before-EOF-rules/empty-lifecycle and parse preset values in the flow-at-EOF acceptance test.

**Lesson candidate (English, for orchestrator to record):** Context: round-9 verification of snapshot `06fa287b…` after the R8-01 fix in `preset extract`. Evidence: collecting moved spans in parsed source order, inserting only a first-span blank separator, guarding non-last spans for a trailing newline, and parsing original vs constructed preset for moved-value equality before writes eliminated all R8-01 corruptions; independent 88-case PyYAML/raw-byte probes covering reversed source orders (`lifecycle`/`operations`/`rules`), `|`/`|+`/`>`/`>+` EOF no-newline LF/CRLF, empty inline lifecycle, comments/blank lines/interleaved settings all pass, and all named gates (767 tests, strict parity, `scripts/verify.sh`, fmt/clippy) pass. Cause (high confidence): fixed key-order concatenation had no line-boundary guarantee and semantic validation only checked preset shape, so a later top-level key could be glued to an EOF scalar. Correction/result: source-order spans + line-boundary guard + original-vs-preset value equality before writes; fail-closed residual uniformly indented root mappings documented and re-verified unchanged/no folder. Prevention: serialize parser-derived spans in source order, enforce explicit separators/newline boundaries without altering scalar chomping, and compare parsed moved values against original before any write; include reversed-order/EOF-no-newline and comment/blank-line semantic tests. Limits: local Linux deterministic engine/PyYAML probes; designated 2.4.1 oracle path absent (identity-verified prior reconstruction used for one comparison); no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Tested snapshot

- Source snapshot verified: `06fa287bb2fee73ba021df803f62139f1602f31371deb1e802b4f07bdc64508d`.
- Change-scope hash: `3acc17dd00201c0f353ab42dbf2ea56d4acee02a2573dacc729d565df9338c3f`.
- Whole snapshot verified (before adding this report): `e92c768ba8abdf964ed272bd93caccc3daaff8a9b8c089eeefe4f3950c1f9a59`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
