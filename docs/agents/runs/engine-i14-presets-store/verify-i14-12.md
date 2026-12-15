# I14 verification report — `i14-verify-12`

- Run: `engine-i14-presets-store`, record version 21 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-12` (role `factory-verifier`, task `i14-t11-verify-review`; host completion capture pending; only the orchestrator updates `run.json`/`events.jsonl`).
- Input source snapshot: `2387dfc083c3d5a12b671e0577903d830217415c953f46912ee96c2f377e2be7`.
- Change-scope hash: `29be200c909b6181dbca146901e01518067ff639b864e61fbeefcb07aac2a11b`.
- Whole snapshot (tested, before adding this report): `945ac00735db453fdf5ef3b7a138ec1e60a0d369efb00ade72e5c44c3bece5e1`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (consolidated correction batch incl. round-11 follow-up bullets `:139-143`), prior report `verify-i14-11.md`; current source/tests were independently inspected and exercised.
- Environment (observed now): Linux `6.8.0-155-generic x86_64`; uid 1000 (`dever`, non-root, needed for read-only permission probes); `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML available. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was written in the repository. Probe fixtures/logs are under `/tmp/opencode/i14-verify12/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and again before writing this report.
- Oracle availability: designated `/tmp/opencode/openspec-2.4.1` was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab`, `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, `dist_tree_sha256` via `capture_integrations_assets.tree_hash` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`, working tree clean. Used read-only for exact-byte/error/capture comparisons.

## Verdict

**PASS WITH NOTES** — B11-01, B11-02, B11-03 and N11-01 are fixed and independently verified; all prior B10/N9/R8/R7/etc fixes, divergences and regressions show no new defect. All named gates pass on the tested snapshot. No blocking findings; notes below are documentation/observation or inherited limits.

## Blocking findings

None.

## Verified items (executed this round)

- **B11-01 — parsed top-level `presets` BadValue raw-span detection** (`src/compat/presets.rs:476-497`, used at `:534`):
  - `presets_is_explicit_null` parses the document with `MarkedYamlOwned`, walks the root mapping (`marked_mapping`/`marked_key_string`), and accepts only a top-level `presets` `BadValue` whose raw span trims to `!!null` case-insensitively. No whole-file line scanning remains.
  - Probe (`/tmp/opencode/i14-verify12/probe_round12.py`): 5 valid shapes (BOM lowercase, BOM uppercase `!!NULL` with comment/CRLF, later-line lowercase, later-line `!!Null # x`, BOM+comment+later-line) accepted for `list --json`, `preset add` (BOM/comment/CRLF preserved, one link `use: [one]`) and `preset extract` (preset file created): 15/15 pass.
  - 17 malformed shapes × 4 operations (`list --json`, `new change demo --json`, `preset add`, `preset extract`) = 68/68 pass: block-scalar before/after decoys, nested mapping before/after decoys, list/flow/nested decoys, BOM variants, CRLF block decoy, comment-line/comment-after decoys, quoted decoy string, and plain `!!int`/`!!bool`/`!!float` values all exit 1 with `preset_link_invalid`, target `config.presets`, exact message `presets in <file> must be a list.`, config bytes unchanged, `new change` creating no change directory, and extract creating no output folder.
  - Oracle comparisons: decoy case matched oracle exit/status/message (`2/2` lowercase-valid parity passed for BOM lowercase and BOM lowercase + comment; uppercase-tag divergence noted below). Repository tests `test/i14.rs:5144-5205` cover valid BOM/case/CRLF/later-line and block/nested/BOM decoys plus `new change` block.
- **B11-02 — `FILE_START` equivalence and trailing whitespace preservation** (`src/compat/preset_edit.rs:486-554`, `change_settings` `:556-622`):
  - 46 exact-byte `preset add` cases compared engine vs identity-verified oracle: 46/46 matched exit code and exact config bytes. Coverage includes header/pre-header/post-header/no-header paths; multiple blank lines (2/4); whitespace-only trailing lines with and without newline (`# c\n\n   `, `# c\n   `, CRLF); BOM multi-blank; BOM+header+CRLF; CRLF comment/blank/whitespace shapes; comments/directives before and after `---`; `---` followed space/tab/inline comment/EOF/blank; `---\t# doc` LF/CRLF; indented comments; multiple comment+blank runs; leading blank/whitespace-only lines with and without comments; plain `# c\n`; blank-only and whitespace-only files.
  - 5 `preset extract` cases with trailing whitespace/no-newline/whitespace blank lines compared after normalizing case-path prefix: 5/5 exact bytes matched, proving trailing whitespace bytes are preserved by `change_settings`.
  - Repository test `test/i14.rs:4760-4850` covers the requested no-header multi-blank, trailing-space, trailing-whitespace-no-newline, BOM multi-blank, `---\t# doc` LF/CRLF and prior six header shapes with exact expected bytes.
- **B11-03 — read-only copied-directory cleanup and mode preservation** (`src/compat/preset_cmd.rs:502-536` `make_created_dirs_writable`/`remove_created_dir_force`; copy at `:552-565`; schema-copy undo `:875`; final removal remains strict `remove_dir_force` at `:936`):
  - Probe 7/7 pass with exact tree snapshot including directory/file modes, bytes and symlinks:
    1. Successful extract with writable non-default modes (`0750`/`0700`/`0640`) preserves copied root/templates/file modes and removes original schema.
    2. Successful extract with nested empty read-only `0555` templates directory preserves `0555` and removes original schema.
    3. Read-only schema root `0555` + preset-write failure (`out/presets` `0555`): exit 1, `Nothing was changed.`, no `preset_extract_incomplete`, no `out/schemas/custom`, `out/presets` empty, project tree/modes/bytes identical.
    4. Nested read-only `templates` `0555` (root `0750`) + preset-write failure: same clean rollback, no leftovers.
    5. Read-only schema root `0555` final-removal failure: exit 1, `Nothing was changed.`, no incomplete, output folder absent, project tree restored exactly.
    6. Metadata-write failure after schema copy with read-only source root: clean rollback, no output folder, tree/modes/bytes restored.
    7. Writable non-default final-removal failure (injected read-only `openspec/schemas` parent): clean rollback, no output folder, tree including original parent mode restored (injected parent mode restored by harness before comparison).
  - Repository tests `test/i14.rs:5095-5142` (mode preservation) and `:5206-5312` (read-only root/nested/final-removal failures) pass.
- **N11-01 — metadata continuation inline comments and annotation fail-closed** (`src/compat/preset_edit.rs:674-712` `inline_comment_start`, `:724-833` `replace_setting_scalar`):
  - 6 metadata cases pass: `schema: # note` + continuation `spec-driven # value note` (LF/CRLF), comment-only between line + continuation inline comment (LF/CRLF), quoted continuation scalar with inline comment, comment-only trailing line. Both comments are preserved as standalone comment lines, `schema:` is absent, `preset: mine`/`created` parse correctly with YAML and `status --change demo --json` exits 0; CRLF endings preserved.
  - 5 annotation cases (exact repository shapes: alias, anchor, tag, block-scalar anchor, flow-anchor) fail closed with `Couldn't edit ... automatically.` / `Edit it by hand.`, metadata/config bytes unchanged, no output folder. Repository tests `test/i14.rs:4852-4960` and `:3909-3951` pass.
- **Prior fixes/divergences/regressions**:
  - Round-9 regression probe rerun: 88/88 expected cases pass (including uniform-indented fail-closed, CR-only fail-closed, flow-at-EOF acceptance, EOF block scalar shapes).
  - Round-10 regression probe rerun: all substantive rows pass; remaining 4 failure rows are known harness-expectation issues only (indentless append expectation omits prior `one`, pre-created output not in baseline, hardcoded mode row, harness restoring parent to `0755` instead of `0775`/schema file mode not chmodded).
  - Round-11 regression probe rerun: 99/104 pass; 5 failures are harness-only: schema file `0644` expectation while fixture relies on umask `0664`; rollback preset-readonly baseline captured before pre-creating `out/presets`; and `bom-null-nested-only` old expectation wrongly rejects a config with only nested `note.presets` (correct behavior is no top-level `presets` link, accepted). Direct corrected B11-03 probe above covers the mode/rollback behavior.
  - Writable mode success/rollback and B10-01/B10-02 cross-product coverage remain passing via repository tests and prior probe reruns.

## Non-blocking notes

- **N12-01 — Historical evidence bullet wording** (`docs/agents/runs/engine-i14-presets-store/implementation-evidence.md:152`): the older “Document header comments” bullet still says `file_start_len` advances past “blank/comment lines following `---`”, broader than the corrected rule now stated accurately at `:141` and implemented/tested (comments are consumed only when followed by blank lines). Behavior, tests and the B11-02 bullet are accurate; only this historical wording could be tightened on a future edit.
- **N12-02 — Uppercase `!!NULL` oracle divergence**: engine accepts uppercase `!!NULL`/`!!Null` as explicit null (required assigned criterion and covered by repository tests/review B11-01 “case” wording), whereas the identity-verified 2.4.1 oracle rejects uppercase `!!NULL` as `preset_link_invalid` (`must be a list`) and accepts lowercase `!!null`. This is a deliberate engine case-insensitive acceptance noted for transparency; lowercase BOM/comment/CRLF parity matches oracle.
- **N12-03 — Lone-CR line endings outside LF/CRLF matrix**: additional exploratory probes show pre-existing differences from oracle on lone-`\r` inputs (`---\r# c\n...`: engine adds preset while oracle rejects config as unreadable; `# a\rb\n\n...`: engine rejects config while oracle inserts at start). CR-only extraction already fail-closes and is documented; LF/CRLF/BOM scope required by B11-02 passes all 51 comparisons.
- **N12-04 — Inherited limits not re-probed**: full differential harness was not rerun (historical preflight pass, full run exceeded 120 s timeout; no full-differential pass claimed); native Windows/macOS runtime, GitHub CI, host/model trials, network-backed repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only; designated oracle path absent with identity-verified reconstruction used read-only. `proof.md:15-16` and `implementation-evidence.md` still describe round-12 verification/review/acceptance as pending until the orchestrator records this report and the review result.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=2387dfc0…`, `change=29be200c…`, `all=945ac007…`, HEAD `192305cf…` before checks and again before writing this report |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | 774 passed / 0 failed across 24 result blocks (bin + 23 integration targets); `test/i14.rs` 72 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (Python 237 tests with 1 skip, 14/26/15 test runs, Node 27+4 tests, collection/whitespace checks) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; only test `std::process::id()`/test-harness `Command::new(CARGO_BIN_EXE_pentapro)`; no runtime network/process API |
| Oracle identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; `sha256sum bin/openspec.js`; `capture_integrations_assets.tree_hash(dist)`; `git status --short` | HEAD `28818247…`; bin SHA-256 `ca136f0e…`; `dist_tree_sha256 616a102b…`; clean status; matches recorded 2.4.1 identity |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify12/assets --record /tmp/opencode/i14-verify12/asset-source.json`; `diff -r` vs embedded; `diff -q` asset-source | exit 0; assets identical; asset-source identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/i14-verify07/oracle-src --out /tmp/opencode/i14-verify12/command-registry.json`; `cmp` vs embedded | exit 0; identical |
| Round-12 focused probes | `python3 /tmp/opencode/i14-verify12/probe_round12.py` (`probe_round12d.log`) | 155/155 pass: B11-01 86, B11-02 51, B11-03 7, N11-01 11 |
| Round-9 regression probe | `python3 /tmp/opencode/i14-verify12/probe_round9.py` | 88/88 pass |
| Round-10/11 regression probes | adapted `probe_round10.py`, `probe_round11.py` | substantive rows pass; residual failures analyzed as harness expectations only (noted above) |

## Coverage and unverified limits

- Full differential harness was not rerun (history: preflight passes, full run exceeded 120 s timeout); no full-differential pass is claimed.
- Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target clippy/check is compile evidence only.
- Oracle designated path `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction used read-only. Its copy-folder directory-mode behavior intentionally differs from the strengthened engine contract.
- Probe artifacts are under `/tmp/opencode/i14-verify12/` (`probe_round12.py`, `probe_round12d.log`, `probe_round9.py`, `probe_round10.py`, `probe_round11.py`, logs, `cases/`). No source, test, contract, run-record or event changes were made by this verification; only this report was added.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `2387dfc0…` / `29be200c…` / `945ac007…` (record v21) after the round-11 B11-01..B11-03 and N11-01 corrections, covering the assigned exact checks (parsed top-level null, FILE_START exact bytes, read-only rollback cleanup/modes, metadata comments/annotations), all prior probes/regressions, gates, evidence/proof accuracy, and deterministic assets/registry without editing project artifacts.
- **Do**: Inspected current `presets.rs`, `preset_edit.rs`, `preset_cmd.rs`, `test/i14.rs`, evidence/proof/contracts and oracle sources; verified oracle reconstruction identity; ran scope, diff/fmt/build/clippy Linux+Windows-target, full 774-test suite (72 I14), strict parity, `scripts/verify.sh`, dependency/source scans, asset/registry determinism, 155 focused round-12 probes, and adapted round-9/10/11 regression probes.
- **Study**: All four round-11 fixes satisfy the criteria: parsed BadValue span detection rejects all decoys/blocks new change while accepting valid/case/CRLF/later-line null; `FILE_START` matches oracle exact bytes on 46 add cases and preserves trailing whitespace on 5 extract cases; permission-aware undo removes read-only copied trees with clean `Nothing was changed.` and exact tree/mode restoration while success preserves non-default modes; continuation inline comments are preserved LF/CRLF with annotation fail-closed intact; no regressions or gate failures. Initial probe failures were traced to fixture/expectation issues (invalid schema fixture missing `version`, date parsing, annotation code/message literal, path normalization, baseline/tree ordering, stale old expectations) and corrected probes/results are reported.
- **Act**: Read-only verifier; report PASS WITH NOTES with no blocking findings. Minor follow-ups are documentation/observation notes only. Recommend orchestrator record the result, obtain fresh round-12 review, then developer acceptance.

**Lesson candidate (English, for orchestrator to record):** Context: round-12 verification of snapshot `2387dfc0…` after B11-01..B11-03 and N11-01 fixes in the consolidated preset-edit batch. Evidence: `presets_is_explicit_null` (`presets.rs:476`) now derives null acceptance from `MarkedYamlOwned` top-level key/value spans, passing 86/86 null/decoy/list/add/new-change/extract checks; `file_start_len`/`change_settings` (`preset_edit.rs:486-622`) matched identity-verified oracle exact bytes on 46 header/pre-header/post-header/no-header cases and preserved trailing bytes on 5 extract cases; `make_created_dirs_writable`/`remove_created_dir_force` (`preset_cmd.rs:502-536`) produced clean rollback with no leftovers and exact tree/mode restoration across 7 read-only/writable mode probes; metadata continuation inline comments are preserved LF/CRLF with annotation fail-closed intact. Cause (high confidence): fixes moved from line/text heuristics to parsed spans, mirrored the full oracle regex semantics including no-header fallback and newline-terminated blank rules, and made cleanup of self-created directories permission-aware while keeping final original-schema removal strict. Prevention: when a verification round finds heuristic/parser or permission-cleanup defects, lock in (a) adversarial decoy inputs inside block scalars/nested mappings and BOM/CRLF variants, (b) exact-byte oracle matrices covering header/no-header fallback and newline-termination boundaries, and (c) failure-injection fixtures with read-only root/nested directories that assert both clean `Nothing was changed.`/no incomplete output and exact tree/mode restoration; validate probe fixtures first (schema validity, baseline ordering, date parsing, path normalization) before classifying failures. Limits: local Linux deterministic engine/PyYAML/oracle-reconstruction probes; designated oracle path absent (identity-verified reconstruction used); no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Tested snapshot

- Source snapshot verified: `2387dfc083c3d5a12b671e0577903d830217415c953f46912ee96c2f377e2be7`.
- Change-scope hash: `29be200c909b6181dbca146901e01518067ff639b864e61fbeefcb07aac2a11b`.
- Whole snapshot verified (before adding this report): `945ac00735db453fdf5ef3b7a138ec1e60a0d369efb00ade72e5c44c3bece5e1`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: PASS WITH NOTES**
