# I14 verification report — `i14-verify-13`

- Run: `engine-i14-presets-store`, record version 22 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-13` (role `factory-verifier`, task `i14-t11-verify-review`, host session `ses_d84277452ffeN2n8iW7m9MIcIv` per dispatch event; host completion capture pending, only the orchestrator updates `run.json`/`events.jsonl`).
- Input source snapshot: `96b053d05433c884146ebb4ab725c49b9544d31f7b39f82b7a0f4686e4f008bf`.
- Change-scope hash: `29c69c2f5cdfb73563c86c25b21023e5034e265b61b30df47ab8a8ea7e642a5c`.
- Whole snapshot (tested, before adding this report): `3fb61161429633d6bb7b62db8391be839babd077bf4b7d55f2a3737e6c64d072`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` consolidated correction batch incl. round-12 follow-up `:139-145` and limits `:159`, prior report `review-i14-12.md`; current source/tests were independently inspected and exercised.
- Environment (observed now): Linux `6.8.0-155-generic x86_64`; uid 1000 (`dever`); `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML available. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was written in the repository. Probe fixtures/logs are under `/tmp/opencode/i14-verify13/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and before writing this report.
- Oracle availability: designated `/tmp/opencode/openspec-2.4.1` was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab`, working tree clean, `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, `dist_tree_sha256` via `capture_integrations_assets.tree_hash` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371` (matches recorded 2.4.1 identity). Used read-only for exact-byte/error/capture comparisons.

## Verdict

**PASS WITH NOTES** — B12-01 is fixed and independently verified across LF/CRLF/quoted/comment-only/tab/BOM EOF-without-newline metadata shapes; prior B11/B10/N9 fixes, probes and metadata-edit behavior show no regressions; all named gates pass on the tested snapshot. No blocking findings. Non-blocking notes cover two minor evidence-wording nuances and inherited verification limits.

## Blocking findings

None.

## Verified items (executed this round)

- **B12-01 — metadata continuation/comment-only EOF-without-newline preservation** (`src/compat/preset_edit.rs:807-845` `replace_setting_scalar`):
  - Comment-only preserved lines push the raw line and append `fallback_ending` when it lacks `\n` (`:815-823`); inline continuation comments compute `ending` from the source line ending (`\r\n`, `\n`) or `fallback_ending` (`:825-839`); `fallback_ending` is the setting's first-line ending or `\n` (`:813-818`). Preserved comments are concatenated before `new_line`, so no comment can glue onto `preset:` at EOF.
  - Independent probe (`/tmp/opencode/i14-verify13/probe_meta_r13.py`, `meta13.log`): 29 metadata cases; 27/29 pass as expected. All B12-01 shapes now succeed (`preset extract` rc 0, valid YAML parsed `preset: mine`, `schema` absent, other fields and comments retained, `status --change demo --json` rc 0, CRLF preserved, no glued line):
    - LF inline continuation comment EOF (`schema:\n  spec-driven # value note` -> `'  # value note\npreset: mine\n'`).
    - CRLF comment+inline continuation comment EOF (`'  # about\r\n  # value note\r\npreset: mine\r\n'`).
    - Quoted double/single continuation comment EOF, LF tab-before-comment EOF, inline-first + continuation comment EOF, multiple comment-only/inline comments EOF, blank-between EOF, prior-key/created-before EOF, BOM EOF, plain EOF, folded EOF.
    - Comment-only EOF LF/CRLF (`schema:\n  spec-driven\n  # trailing` -> preset + trailing comment preserved; valid status).
  - Additional CRLF/BOM combinations (`/tmp/opencode/i14-verify13/extra13b` probe): `schema: # note\r\n  spec-driven # value` -> `'  # value\r\npreset: mine # note\r\n'`; BOM+CRLF inline EOF, CRLF multi-comment EOF, CRLF blank-between EOF all rc 0, valid YAML/status, CRLF-only newlines, comments retained.
  - Remaining 2 probe cases are not defects: `annotation-anchor` (`schema: &a spec-driven`) intentionally fails closed (`Couldn't edit ... automatically.`, metadata unchanged) where oracle accepts — disclosed metadata-annotation fail-closed behavior, re-confirmed by round-12 probe's 5 annotation fail-closed cases; `annotation-alias` (`schema: *a`) is untouched by both engine and oracle (not eligible schema).
  - Metadata edit regressions: different-schema, quoted-different-schema, literal-block schema, null schema with inline/comment-only, existing `preset` metadata and annotation-alias cases all left metadata byte-identical (matching oracle where oracle edits nothing); LF/CRLF ordinary metadata with comments (`schema: # note`, between comments) still succeed with comments and valid status.
  - Repository test `test/i14.rs:4852-4960` (`preset_extract_preserves_metadata_schema_comments`) includes LF/CRLF inline-comment EOF, quoted-continuation EOF and comment-only EOF rows with status assertions; `cargo test --locked` passes all 72 I14 tests.

- **Prior fixes/probes (no regressions on this snapshot)**:
  - Round-12 focused probe (`/tmp/opencode/i14-verify13/probe_round12.py`): **155/155 pass** (B11-01 86 null/decoy/valid checks, B11-02 51 exact-byte header/no-header cases, B11-03 7 read-only mode/rollback cases, N11-01 11 metadata/annotation cases).
  - Round-9 regression probe (`probe_round9.py`): **88/88 pass** (uniform-indented fail-closed, CR-only fail-closed, flow-at-EOF, EOF block scalars, etc.).
  - Round-10 regression probe (`probe_round10.py`): 74/78 pass; 4 failures are probe-expectation artifacts, not engine defects: `use-before-path-indentless add/extract` assert text omitting pre-existing `one` while parsed result is `use: [one, two]`/`[one, mine]` and `list` rc 0; `copied schema preserves dir modes` record call is hardcoded `False` while printed modes are correct `0o750/0o700/0o640`; `rollback default modes tree equal` harness restores parent to `0o755` instead of original `0o775` (changed entry shows only that harness chmod).
  - Round-11 regression probe (`probe_round11.py`): 99/104 pass; 5 failures match known harness expectations: `B10-03 success copy` hardcodes schema file `0644` while fixture relies on umask `0664` (dirs/file preserved `0750/0700/0640`); `preset-readonly` baseline captured before pre-creating `out/presets`; `bom-null-nested-only` stale rejection expectation (config has only nested `note.presets`, no top-level links; accepted by both).
  - Read-only mode probes (`probe_modes.py`, `probe_modes2.py`): writable/read-only directory rollback cases pass; the only failing shapes are read-only files inside read-only original schema directories, which produce contract/oracle-consistent `preset_extract_incomplete` with kept copies (matched by oracle's `EACCES`/`Then couldn't put everything back`), while read-only directories with writable files roll back cleanly (`Nothing was changed.`, no `preset_extract_incomplete`, no `out`). `finalfail-schemafile-ro` is a POSIX fixture expectation issue (read-only file in writable dir is deletable).

- **Evidence/proof wording and limits**:
  - `implementation-evidence.md:143` now correctly describes the `FILE_START` marker boundary as `---` followed by whitespace/tab or EOF (rejecting a following non-whitespace character), post-header comments consumed only when followed by blank lines, and newline-terminated blank handling.
  - `implementation-evidence.md:154` now states comments following `---` are consumed only when followed by blank line(s) and no-header blocks include consecutive newline-terminated blank lines (prior contradictory "advances past blank/comment lines" wording removed).
  - `:140` and `:145` accurately describe B12-01 EOF comment tests; repository tests match the claimed LF/CRLF/quoted/comment-only EOF matrix.
  - `:159` records alternate-null edit asymmetries, read-only-file `preset_extract_incomplete` boundary, metadata formatting/placement differences, uppercase-null divergence and oracle-availability caveat; `:144` combined with `:159` states the read-only directory vs read-only file boundary (minor inline qualification note below).
  - `proof.md:73` records the B12-01 fix and EOF tests, points to updated evidence/limits, and states the full differential preflight/timeout limit honestly; no false oracle-availability or full-differential claim found.

- **Alternate explicit-null asymmetry spot-check** (`/tmp/opencode/i14-verify13/probe_null_alt.py`): `presets:\n  !!null` and full URI null tag are accepted for `list --json` (both engine and oracle rc 0) and fail closed on `preset add` (engine rc 1 vs oracle rc 0) as disclosed; alias-to-null (`a: &a !!null\npresets: *a`) engine `list --json` rc 1 (`presets ... must be a list.`) vs oracle rc 0 while both fail add rc 1 — see N13-01 wording note.

## Non-blocking notes

- **N13-01 — `implementation-evidence.md:159` grouping of alias-to-null as "read as empty" is slightly imprecise**: the bullet groups `presets:\n  !!null`, full URI null tag, and alias-to-null as "read as empty but fail closed on editing". Minimal repro (`/tmp/opencode/i14-verify13/probe_null_alt.py`): config `schema: spec-driven\na: &a !!null\npresets: *a\n`; engine `list --json` exits 1 with `presets in <file> must be a list.` (`preset_link_invalid`) whereas oracle `list --json` exits 0 (read as empty); both `preset add` exit 1. Behavior is conservative fail-closed with no false accept/data loss and is disclosed; only the "read as empty" wording applies to the first two spellings, not the alias spelling.
- **N13-02 — `implementation-evidence.md:144` read-only rollback bullet could state "with writable files" inline**: the round-11 bullet says "read-only schema roots or nested directories now roll back cleanly ... exact tree/mode restoration" without inline qualification; the consolidated limit at `:159` explicitly says read-only files inside read-only original schema directories can produce `preset_extract_incomplete` while read-only directories with writable files roll back cleanly. No behavioral or evidenced claim is actually false when both lines are read; clarity only.
- **N13-03 — inherited limits not re-probed**: designated `/tmp/opencode/openspec-2.4.1` absent (identity-verified reconstruction used read-only); full differential harness was not rerun (historical preflight pass, full run exceeded 120 s timeout; no full-differential pass claimed); native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only. `run.json`/`events.jsonl`/`proof.md` verification/review status remain for the orchestrator to update after this report and review-13.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=96b053d0…`, `change=29c69c2f…`, `all=3fb61161…`, HEAD `192305cf…` before checks and before writing this report |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked --quiet` | exit 0; 24 result blocks, **774 passed / 0 failed**, `test/i14.rs` **72 passed** |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (Python collection/checks incl. 1 skipped, Node 27+4 tests, collection/whitespace checks) |
| Oracle identity | `git -C /tmp/opencode/i14-verify07/oracle-src status --short`; `rev-parse HEAD`; `sha256sum bin/openspec.js`; `capture_integrations_assets.tree_hash(dist)` | clean; HEAD `28818247…`; bin SHA-256 `ca136f0e…`; dist tree `616a102b…`; matches recorded 2.4.1 |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify13/assets --record /tmp/opencode/i14-verify13/asset-source.json`; `diff -r` vs `src/compat/integrations/assets`; `cmp` asset-source | exit 0; assets identical; asset-source identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify13/command-registry.json`; `cmp` vs embedded | exit 0; command-registry identical |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for `std::process`/`std::net`/network/Command APIs | `Cargo.lock` unchanged; `Cargo.toml` only adds `[[test]] i14`; only test-module `std::process::id()`; no runtime network/process API |
| B12-01 focused probe | `python3 /tmp/opencode/i14-verify13/probe_meta_r13.py` (`meta13.log`) | 27/29 pass; 2 expected non-defects (known annotation-anchor fail-closed divergence, annotation-alias untouched by both); extra CRLF/BOM probe 4/4 pass |
| Round-12/9 probes | `probe_round12.py` (`round12.log`); `probe_round9.py` (`round9.log`) | 155/155 pass; 88/88 pass |
| Round-10/11 probes | `probe_round10.py` (`round10.log`); `probe_round11.py` (`round11.log`) | 74/78 (4 harness-expectation artifacts analyzed above); 99/104 (5 known harness-expectation artifacts analyzed above) |
| Mode probes | `probe_modes.py` (`modes.log`); `probe_modes2.py` (`modes2.log`) | read-only dirs with writable files clean rollback; read-only files in read-only dirs match contract/oracle `preset_extract_incomplete`; our fixture-expectation failure only |
| Alternate null probe | `python3 /tmp/opencode/i14-verify13/probe_null_alt.py` | list/add behavior matches disclosed asymmetry except alias-to-null wording (N13-01) |

## Coverage and unverified limits

- Full differential harness was not rerun (history: preflight passes, full run exceeded 120 s timeout); no full-differential pass is claimed.
- Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only.
- Oracle designated path `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction used read-only. Its copy-folder directory-mode behavior remains an intentional contract divergence.
- Probe artifacts: `/tmp/opencode/i14-verify13/` (`probe_b12.py`, `probe_meta_r13.py`, `probe_null_alt.py`, `probe_round9/10/11/12.py`, `probe_modes.py`, `probe_modes2.py`, logs, `cargo-test.log`, `parity.log`, `verify-sh.log`, `capture.log`, `registry.log`). No source/test/contract/run/event changes were made by this verification; only this report was added. Orchestrator must update run/event records and proof status separately.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `96b053d0…` / `29c69c2f…` / `3fb61161…` (record v22) after the B12-01 EOF continuation-comment fix and evidence/limits updates in the developer-authorized consolidated batch; confirm B12-01 across LF/CRLF/quoted/comment-only/BOM shapes, metadata-edit regressions, prior B11/B10/N9 fixes and probes, evidence/proof wording accuracy, all named gates, deterministic assets/registry and dependency/source scans without editing project artifacts.
- **Do**: Inspected `preset_edit.rs` comment-preservation branches and `test/i14.rs` EOF cases, evidence/proof and oracle; verified oracle reconstruction identity; ran scope, diff-check/fmt/build, Linux+Windows-target clippy/check, full 774-test suite (72 I14), strict parity, `scripts/verify.sh`, deterministic asset/registry capture, dependency/source scans, independent B12-01 metadata probe plus CRLF/BOM extras, round-9/10/11/12 and mode/alternate-null probes.
- **Study**: B12-01 is fixed: preserved comment lines are always newline-terminated with source/fallback ending, producing valid YAML with `preset: mine`, retained comments and successful status across all tested EOF shapes; no regressions or gate failures. Initial probe failures were traced to probe expectations (YAML date parsing, untouched non-project schemas, hardcoded/umask/baseline expectations) except one minor wording nuance (alias-to-null not "read as empty").
- **Act**: Read-only verifier; report PASS WITH NOTES with no blocking findings. Recommend orchestrator record this result, obtain fresh round-13 review, then explicit developer acceptance (T12). No source/test/contract/run/event edits; only this report was written.

**Lesson candidate (English, for orchestrator to record):** Context: round-13 verification of snapshot `96b053d0…` after the B12-01 metadata EOF comment newline-termination fix in `preset_edit.rs`. Evidence: preserved metadata comment lines now append the source line ending or document fallback ending before concatenating `preset:`, verified by a 29-case engine-vs-oracle metadata probe plus CRLF/BOM extras (LF/CRLF inline continuation, quoted, comment-only, tab, multi-comment, blank-between, prior-key/created-before, BOM EOF all rc 0 with valid YAML, `preset: mine`, retained comments, status rc 0, CRLF preserved); 155/155 round-12, 88/88 round-9 probes and all 774 tests/gates pass; the documented alternate explicit-null edit asymmetries and read-only-file rollback boundary were reproduced, with only a minor wording imprecision grouping alias-to-null as "read as empty" (engine list rejects; oracle accepts). Cause (high confidence): the fix added explicit terminator fallback to every preserved comment path and tests for the previously missing EOF-without-newline shapes. Prevention: when a text-processing fix preserves line fragments across relocation, encode the terminator rule explicitly per branch and cover EOF-without-newline shapes for every comment/scalar class and newline style; when documenting residual divergences, keep each listed input's exact read/edit behavior distinct instead of grouping shapes with different read behavior. Limits: local Linux deterministic engine/PyYAML and identity-verified oracle reconstruction probes; designated oracle path absent; no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Tested snapshot

- Source snapshot verified: `96b053d05433c884146ebb4ab725c49b9544d31f7b39f82b7a0f4686e4f008bf`.
- Change-scope hash: `29c69c2f5cdfb73563c86c25b21023e5034e265b61b30df47ab8a8ea7e642a5c`.
- Whole snapshot verified (before adding this report): `3fb61161429633d6bb7b62db8391be839babd077bf4b7d55f2a3737e6c64d072`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
