# I14 verification report — `i14-verify-11`

- Run: `engine-i14-presets-store`, record version 20 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-11` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-11-dispatched` in `events.jsonl`). Host completion capture is pending; only the orchestrator writes run/event records.
- Input source snapshot: `1ae999a03e341c91e5729ac6969778e47dccf276b935051d1b2cc898e90cb454`.
- Change-scope hash: `eaeec18562a77ae8c68a661b53cb12e070143b59d223479d680f955cf5b380d4`.
- Whole snapshot: `328f96c8d9531465d13f450fccc6be268d9d4eec9856d4fcecb53c163be0369d`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (consolidated correction batch incl. round-10 follow-up bullets `:139-143`), prior report `verify-i14-10.md`; current source/tests were independently inspected and exercised.
- Environment (observed now): Linux `6.8.0-155-generic x86_64`; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML `6.0.1`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was written in the repository. Probe fixtures/logs are under `/tmp/opencode/i14-verify11/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and again before writing this report.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab`, `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, and `dist_tree_sha256` via `capture_integrations_assets.tree_hash` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` match the recorded 2.4.1 identity; working tree status was clean. It was used read-only for exact-byte header/BOM/use comparisons and deterministic asset/registry re-capture.

## Verdict

**PASS WITH NOTES** — B10-01, B10-02, B10-03 and the BOM-first `presets: !!null` defect are fixed and independently verified; all prior N9/R9/R8 fixes and divergences show no regression. All named gates pass on the tested snapshot. No blocking findings remain; the notes below are covariant/format or already-disclosed limits.

## Blocking findings

None.

## Verified items (executed this round)

- **B10-01 — key-indent-aware use-list extension** (`src/compat/preset_edit.rs:976-1076`; key indent via `mapping_key_indent` at `:1047`; loop boundary at `:1059-1066`):
  - Verified add and extract for `- use:` before `path` with an indented block child and an indentless block child, and for `"use"`, `'use'`, and `!!str use` before `path` with indented/indentless children: exit 0, single link/single `path:`, raw key spelling/order preserved, expected `use` order `[one, two]`/`[one, mine]`, path unchanged, `list --json` exit 0. Engine output matches oracle byte-for-byte for all indented-child shapes (plain, double-quoted, single-quoted, tagged).
  - Malformed forms fail closed unchanged with no preset file/folder: block-scalar `use`, block-map `use`, alias `use`, malformed nested flow item, non-string list item, missing `path`, plus the existing scalar/map/alias/flow-presets/quoted-scalar set from the rerun round-10 probe.
  - Tests cover add/extract cross-products at `test/i14.rs:4887-5016` (including `- use:`/quoted/tagged before `path` with block and indentless children).
- **B10-02 — header comment placement exact bytes** (`src/compat/preset_edit.rs:482-548`, `chosen_end` at `:527-531`):
  - Compared engine vs oracle exact bytes for 17 header shapes: `comment-blank`, `comment-noblank`, `blank-comment`, `two-comments-noblank`, `two-comments-blank`, `top-comment+header comment-blank`, `blank-comment-blank`, `comment-blank+comment-noblank`, `header-no-comment-blank`, CRLF `comment-blank`/`comment-noblank`/`blank-comment`, CRLF top-comment, `--- # doc`, indented header comment, no-dash `# c`+blank, and `%YAML` directive header. All 17 matched oracle exit code and exact bytes; comments/directives preserved.
  - Repository test `test/i14.rs:4760-4805` covers the six requested LF shapes with exact expected bytes and passed.
- **B10-03 — directory/file modes on copy and rollback** (`src/compat/preset_cmd.rs:515-531`; `fs::set_permissions(to, root_metadata.permissions())` after recursive copy):
  - Successful extract of a project schema with modes root `0750`, `templates/` `0700`, template file `0640`, `schema.yaml` `0600` produced copied modes `0750/0700/0640/0600` exactly. Test `test/i14.rs:5019-5065` sets non-default modes and asserts them.
  - Rollback failure injection (config read-only after schema copy; `openspec/schemas` read-only during final original removal; preset-write failure) exited 1 with `Nothing was changed.` and restored the full project tree including directory/file modes/bytes (verified with a tree snapshot that includes dir modes and symlinks; harness owns restored the externally changed parent mode). Repository rollback tests `test/i14.rs:2822-2908` now set non-default directory modes (`0750`/`0700`/`0640`) and compare via `tree_bytes` (`test/i14.rs:2365-2390`) which records directory modes.
- **BOM-first `presets: !!null`** (`src/compat/presets.rs:440-452`, `:516`; BOM trim at `:442`):
  - Engine and oracle both accept and preserve BOM for add and extract. Verified `\ufeffpresets: !!null\nschema:...` (also with `# tag`, uppercase `!!NULL`, CRLF, and BOM before `schema:` with later `presets: !!null`) across `list --json`, `preset add`, and `preset extract`: exit 0, BOM retained, valid link with expected `use`, `context` preserved; `# tag` comment preserved by engine (oracle drops that comment; see note). Test `test/i14.rs:2988-3003` covers BOM add.
  - Malformed BOM-first non-null values (`"oops"`, `123`, `{a: b}`, `!!str null`, `!custom x`, unclosed flow `[bad`, alias `*missing`) all fail closed for list/add/extract with config unchanged and no extract output folder.
- **Regression matrix**: reran `/tmp/opencode/i14-verify09/probe_round9.py` adapted to `/tmp/opencode/i14-verify11/round9-cases`: 88/88 expected cases pass (including uniform-indented root fail-closed, CR-only fail-closed, flow-at-EOF acceptance, EOF block-scalar shapes). Reran adapted round-10 probe: all substantive checks pass including N9-01..03, metadata schema comments/annotations, `!!null` matrix, header shapes, use spellings; remaining harness rows were stale/incorrect expectations (indentless append position, hardcoded false copy-mode row, harness restoring `openspec/schemas` to 0755 instead of original 0775) and the corrected B10-03 probe passes. Full Rust suite 772 passed (70 in `test/i14.rs`).

## Non-blocking notes

- **N11-01 — Indentless child list formatting differs from oracle (engine preserves raw bytes)**: for `  - use:\n    - one\n    path: ...` add/extract, engine appends `    - two`/`    - mine` at the existing indentless child indentation and preserves `path`; oracle 2.4.1 re-indents the block to `      - one`/`      - two` (6 spaces). Both parse to identical `use`/`path`, engine satisfies the stated raw-preservation/path/single-link/list requirements, and `list --json` succeeds; exact-byte parity for this indentless shape is not claimed.
- **N11-02 — `!!null # tag` comment handling differs from oracle (engine preserves)**: engine relocates/preserves the trailing comment as `  # tag` under the new link; oracle drops it. This matches the disclosed comment-preservation behavior and existing placeholder tests; not a defect.
- **N11-03 — Metadata comment formatting divergence remains as disclosed**: inline/ between-key schema comments remain valid and status succeeds, but block placement differs from oracle normalization; annotation anchors/aliases/tags fail closed (metadata comment probes in the round-10 rerun all passed). Matches `implementation-evidence.md:152`.
- **N11-04 — Earlier evidence bullet wording is imprecise**: `implementation-evidence.md:147` still describes `file_start_len` as advancing past “blank/comment lines following `---`”, which is broader than the implemented/oracle rule now stated accurately at `:141` and `:152` (comments are consumed only when followed by a blank line). The behavior, tests and follow-up bullet are accurate; this historical bullet could be tightened on a future edit.
- **N11-05 — Inherited limits not re-probed**: full differential harness not run (historical timeout; no full-differential pass claimed); native Windows/macOS runtime, GitHub CI, host/model trials, and 2.5.x behavior not executed; Windows-target clippy/check is compile evidence only; oracle designated path absent with identity-verified reconstruction used read-only.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=1ae999a0…`, `change=eaeec185…`, `all=328f96c8…`, HEAD `192305cf…` before checks and again before writing this report |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | 772 passed / 0 failed across bin + 23 integration targets (24 result blocks); `test/i14.rs` 70 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (Python 237 tests with 1 skip, 14/26/15 Node suites 27+4 tests, whitespace) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; only test `std::process::id()`/`Command::new(CARGO_BIN_EXE_pentapro)`; no runtime network/process API |
| Oracle identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; `capture_integrations_assets.tree_hash(dist)` | HEAD `28818247…`; `dist_tree_sha256 616a102b…`; clean status; matches recorded 2.4.1 identity |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify11/assets --record /tmp/opencode/i14-verify11/asset-source.json`; `diff -r` vs embedded; `diff -q` asset-source | exit 0; 30 assets captured; `diff -r` exit 0; asset-source identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify11/command-registry.json`; `cmp` vs embedded | exit 0; identical |
| Round-11 focused probes | `python3 /tmp/opencode/i14-verify11/probe_round11.py` + corrected B10-03 probe | B10-01 12/12 add+extract shapes pass; B10-02 17/17 header shapes exact-match oracle; B10-03 copy+rollback pass after harness fixes; BOM `!!null` list/add/extract pass; malformed BOM non-null rejected (4 initial probe-harness false failures explained by source mode not set, pre-created folder omitted from baseline, and ignored nested `presets` key; corrected/validated) |
| Round-9 regression probes | `python3 /tmp/opencode/i14-verify11/probe_round9.py` | 88/88 expected cases pass |
| Round-10 regression probes | `python3 /tmp/opencode/i14-verify11/probe_round10.py` | all substantive rows pass; 4 harness-only failure rows analyzed (2 stale indentless expectation, 1 hardcoded false mode row, 1 harness restored parent mode to 0755 instead of recorded 0775) |
| Oracle comparisons | identity-verified reconstruction `/tmp/opencode/i14-verify07/oracle-src` (`node .../bin/openspec.js preset add|extract ...`) | exact-byte header 17/17, indented use-before-path add 4/4, BOM `!!null` add/extract compared; indentless formatting and comment differences recorded as notes |

## Coverage and unverified limits

- Full differential harness was not rerun (history: preflight passes, full run exceeded 120 s timeout); no full-differential pass is claimed.
- Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target clippy/check is compile evidence only.
- Oracle designated path `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction used read-only. Its copy-folder directory-mode behavior intentionally differs from the strengthened engine contract (engine now preserves modes).
- No source, test, contract, run-record or event changes were made by this verification; only this report was added.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `1ae999a0…` / `eaeec185…` / `328f96c8…` after B10-01..B10-03 and BOM-first `!!null` corrections in the developer-authorized consolidated batch, covering the requested cross-products, oracle exact bytes, permission preservation, malformed fail-closed forms, prior regression probes, and all named gates without editing project artifacts.
- **Do**: Inspected `preset_edit.rs`, `preset_cmd.rs`, `presets.rs`, `test/i14.rs`, proof/evidence; verified oracle reconstruction identity; ran scope, diff/fmt/build/clippy Linux+Windows-target, full 772-test suite (70 I14), strict parity, `scripts/verify.sh`, dependency/source scans, deterministic asset/registry capture; ran focused B10/BOM probes, round-9 88-case and round-10 probes, corrected harness runs, and oracle comparisons.
- **Study**: B10-01 key-indent extension handles indented/indentless and quoted/tagged children on add/extract with preserved keys/order/path/list success and malformed fail-closed; B10-02 matches oracle exact bytes on all 17 tested header shapes including CRLF; B10-03 preserves non-default directory and file modes on copy and rollback with non-default-mode tests; BOM-first `!!null` is accepted/preserved and malformed non-null rejected; no regressions. Initial probe failures were traced to test-harness setup/expectation errors (source modes not explicitly set, pre-created folder excluded from baseline, ignored nested key, stale append-position/hardcoded expectation), not product defects; corrected probes pass.
- **Act**: Read-only verifier; report PASS WITH NOTES with no blocking findings. Minor follow-ups are documentation/observation notes only (indentless formatting vs oracle, comment preservation differences, evidence bullet wording). Recommend orchestrator record result and proceed to fresh round-11 review/acceptance.

**Lesson candidate (English, for orchestrator to record):** Context: round-11 verification of snapshot `1ae999a0…` after B10-01..B10-03 and BOM `!!null` fixes in the consolidated preset-edit batch. Evidence: `append_to_use` now computes `use_indent` with `mapping_key_indent` (`preset_edit.rs:1047`) and stops at sibling keys (`:1059`), so `- use:`/quoted/tagged before `path` with indented or indentless block children extends in place with exact oracle bytes for indented shapes and preserved raw indentless bytes; `file_start_len` (`:482-548`) matched oracle exact bytes on 17 header shapes including CRLF; `copy_folder` (`preset_cmd.rs:515-531`) restored `0750/0700/0640/0600` modes on success and tree/modes on three rollback failures; `presets_is_explicit_null` (`presets.rs:442`) trimmed BOM and accepted/preserved BOM-first `!!null` across list/add/extract while rejecting malformed non-null BOM forms. Cause (high confidence): earlier failures came from measuring indent from the dash item instead of the mapping key, approximating the oracle header regex without the comment-then-blank requirement, omitting directory chmod after copy, and not normalizing a leading BOM in explicit-null detection; each fix aligned with the specific oracle/contract edge and added cross-product tests. Prevention: for every syntax variant accepted by the parser, test the cross-product of key placement/decorations and child indentation against oracle exact bytes; when fixing byte-placement logic, copy the oracle regex/state machine and cover comment/blank/CRLF combinations; when a permission dimension is claimed in a comparison helper, add a non-default-mode fixture; and verify focused harness failures before reporting by distinguishing fixture setup from product behavior. Limits: local Linux deterministic engine/PyYAML/oracle-reconstruction probes; designated oracle path absent (identity-verified reconstruction used); no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Tested snapshot

- Source snapshot verified: `1ae999a03e341c91e5729ac6969778e47dccf276b935051d1b2cc898e90cb454`.
- Change-scope hash: `eaeec18562a77ae8c68a661b53cb12e070143b59d223479d680f955cf5b380d4`.
- Whole snapshot verified (before adding this report): `328f96c8d9531465d13f450fccc6be268d9d4eec9856d4fcecb53c163be0369d`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
