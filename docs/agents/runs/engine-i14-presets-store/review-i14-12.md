# Independent code review — I14-T11 round 12 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 21 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Reviewer role: `factory-reviewer` (independent, read-only except this report).
- Invocation: `i14-review-12` (request/dispatched events present in `events.jsonl`; host session `ses_d8447d846ffe0fyL0fCg8GXKAs`; host completion capture pending, orchestrator owns run/event records).
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before adding this report):
  - Input source snapshot: `2387dfc083c3d5a12b671e0577903d830217415c953f46912ee96c2f377e2be7`
  - Change-scope hash: `29be200c909b6181dbca146901e01518067ff639b864e61fbeefcb07aac2a11b`
  - Whole snapshot: `945ac00735db453fdf5ef3b7a138ec1e60a0d369efb00ade72e5c44c3bece5e1`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux `6.8.0-155-generic`; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML `6.0.1`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Scope: current uncommitted diff/new files, especially `src/compat/presets.rs`, `src/compat/preset_edit.rs`, `src/compat/preset_cmd.rs`, `test/i14.rs`, `implementation-evidence.md` consolidated correction batch (`:135-157`), `proof.md:73`. Prior reports (`review-i14-11.md`, `verify-i14-11.md`) were context only; current source/tests were independently inspected and exercised. Probe fixtures/logs are under `/tmp/opencode/review12/`; no source, test, contract, `run.json` or `events.jsonl` files were modified; only this report was added.
- Oracle availability: designated `/tmp/opencode/openspec-2.4.1` was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab`, clean status, and `dist_tree_sha256` via `capture_integrations_assets.tree_hash` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`, matching the recorded 2.4.1 identity. It was used read-only for exact-byte/error/parse comparisons.

## Verdict

**FAIL** — B11-01, B11-02 and B11-03 are fixed and independently verified across the requested edge matrices; all named gates pass on this snapshot. One blocking regression remains: the N11-01 metadata comment-preservation fix fails `preset extract` with `preset_edit_failed` on valid active-change metadata whose inline-commented continuation `schema` scalar is at EOF without a trailing newline, a shape the oracle (and the pre-fix engine) edits successfully. Non-blocking notes cover evidence wording/limits, alternate-null read/edit asymmetries and read-only-file rollback limits.

## Blocking findings

### B12-01 — Metadata continuation inline-comment preservation fails `preset extract` when the commented scalar is at EOF without a trailing newline

- **Location**: `src/compat/preset_edit.rs:807-846` (`replace_setting_scalar`); specifically the inline-comment branch sets `ending = ""` for a final line without `\n` (`:824-830`), appends indent+comment without a terminator (`:831-835`), then concatenates `preserved_comments` directly before `new_line` (`:839-842`). `verify_renamed_scalar` (`:847`) then rejects the glued YAML.
- **Expected reference**: `product.md:18` (I14-R6: active changes whose metadata has the moved schema and no preset get `schema` replaced by `preset: <name>`, other fields preserved), `project.md:112` (same metadata rewrite), and pinned 2.4.1 `dist/core/presets/edit-yaml.js:20-73` (`changeSettings`/`replaceSetting`). Valid YAML metadata without a final newline is accepted by the oracle and was accepted by this engine before the N11-01 change.
- **Observed defect**: For metadata `schema:\n  spec-driven # value note` (no final newline), the new preservation path emits `preserved_comments = "  # value note"` without a newline, producing the candidate `  # value notepreset: mine\n`; semantic verification sees no `preset` scalar and returns `preset_edit_failed`, leaving metadata unchanged. The same failure occurs with:
  - CRLF document without final newline (`schema:\r\n  # about\r\n  spec-driven # value note`) and quoted continuation (`schema:\n  "spec-driven" # value note`).
  - By contrast, the same shapes with a trailing newline (including `created:` after) succeed and preserve the comments; plain EOF without a comment (`schema:\n  spec-driven`) also succeeds. The failure is specifically the new preserved-comment line lacking a terminator at EOF.
- **Minimal reproduction** (fresh fixture under `/tmp/opencode/review12/repro-noeol/`):
  - `openspec/config.yaml`: `schema: spec-driven\nrules:\n  proposal: [rule]\n`
  - `openspec/changes/demo/.openspec.yaml`: `schema:\n  spec-driven # value note` (no final newline)
  - Engine: `target/debug/pentapro compat openspec preset extract mine out` -> exit 1, stderr `Error: Couldn't edit .../openspec/changes/demo/.openspec.yaml automatically.` / `Fix: Edit it by hand.`; metadata unchanged.
  - Identity-verified oracle: `node .../bin/openspec.js preset extract mine out` -> exit 0, writes `preset: mine # value note\n` and links the preset.
  - Broader probe artifacts: `/tmp/opencode/review12/meta2/` and `meta2.log` (`scalar-noeol`, `crlf-comment-noeol`, `quoted-noeol` all E_rc=1 / O_rc=0; `plain-noeol-nocomment` both rc 0).
- **Impact**: Any active change with a valid multi-line `schema` scalar carrying an inline comment and no final newline blocks `preset extract` entirely (fails during metadata planning before any step), whereas the oracle succeeds; this is a regression introduced by the N11-01 correction (previous engine dropped the inline comment but completed the edit).
- **Test gap**: `test/i14.rs:4852-4960` covers only metadata ending with `created: 2026-01-01\n`/`\r\n` after the commented scalar; no EOF-without-newline continuation-comment row exists. `implementation-evidence.md:143` therefore overstates the verification.
- **Minimal correction direction**: Ensure each preserved comment line is newline-terminated before `new_line` is appended (when the source line has no terminator, append the document's newline style, e.g. `line_ending`/`newline`), so preserved comments cannot glue onto `preset:`. Add LF/CRLF/quoted EOF-no-newline metadata tests asserting exit 0, parsed `preset: mine`, preserved comments, and `status --change --json` success.

## Non-blocking notes

### N12-01 — Evidence/proof wording and limits are imprecise after the batch

- `implementation-evidence.md:141` describes the `---` marker boundary as "`---` followed by any non-whitespace or EOF (including tab)" — inverted: `marker_line_end` and the pinned regex accept only a non-whitespace-rejecting boundary (whitespace/tab or EOF) and reject a following non-whitespace character.
- `implementation-evidence.md:143` says inline continuation comments are preserved and LF/CRLF tests assert both comments and valid status; it does not disclose B12-01's EOF-no-final-newline failure (nor are such tests present at `test/i14.rs:4917-4928`).
- `implementation-evidence.md:152` still says `file_start_len` "advances past blank/comment lines following `---`", contradicting the actual/oracle rule implemented at `:499-551` (comments following `---` are consumed only when followed by blank line(s); blank lines alone are not consumed). Carried from verify-11 N11-04.
- `implementation-evidence.md:157` limits mention metadata comment formatting/placement differences "while preserving comments/status" but not B12-01's fail-closed EOF shape or the alternate-null edit asymmetries in N12-02.
- `proof.md:73` describes "full FILE_START-equivalent scanning" and "new exact-byte/decoy/read-only tests"; B11 probes support that behavior, but the matrix omits the B12-01 EOF/no-newline shape and the limits do not mention N12-02.

### N12-02 — Alternate valid explicit-null spellings are accepted for reading but fail closed for editing (and alias-to-null is rejected)

Observed with engine vs identity-verified oracle:
- `schema: spec-driven\npresets:\n  !!null\n`: `list --json` succeeds (empty links) in both; `preset add two ./collections/base` exits 1 `Couldn't edit ... automatically` in engine while oracle exits 0 and writes `presets:\n  - path: ../collections/base\n    use: [two]\n`.
- `schema: spec-driven\npresets: !<tag:yaml.org,2002:null>\n`: same list-accept/add-fail pattern (oracle add succeeds).
- `a: &a !!null\npresets: *a\n`: engine `list --json` rejects `preset_link_invalid` (`presets ... must be a list.`) while oracle treats it as empty; both fail `preset add` (oracle `Couldn't edit`).
No false accept, data loss or invalid write was observed; these are conservative fail-closed divergences in the disclosed "complex noncanonical forms fail closed" class. If oracle parity for these valid null spellings is required, `presets_block`/`empty_presets_value` and alias handling need extension; otherwise record them explicitly in the limits.

### N12-03 — Final original-schema removal rollback with read-only files inside read-only original directories reports `preset_extract_incomplete` (contract/oracle-consistent limit)

- With read-only schema directories and writable files (root `0555`, templates `0700`, files `0640`; nested/deep variants), final-removal failure rolls back cleanly: exit 1, `Nothing was changed.`, no `preset_extract_incomplete`, no output folder, exact project tree/modes/bytes restored.
- With files also `0444` inside `0555` original directories, final removal fails and the undo `copy_folder(new_schema_dir, original)` cannot overwrite existing read-only files (`EACCES`), so engine reports `preset_extract_incomplete` and keeps `out` copies (project tree unchanged). The identity-verified oracle reports `preset_extract_incomplete` for the same case as well (and in the deep nested variant loses a file). This matches the contract's failed-rollback rule (`preset_extract_incomplete` keeps new copies), but `implementation-evidence.md:142` should qualify its "read-only schema roots or nested directories ... no `preset_extract_incomplete`" claim as tested with writable files (or add the read-only-file limit).

## Verified fixes (executed this round)

- **B11-01 fixed** (`src/compat/presets.rs:440-496`, used at `:558-562`): `presets_is_explicit_null` now parses with `MarkedYamlOwned`, unwraps root tags, matches the top-level `presets` key, and accepts only a `BadValue` whose raw span trims to `!!null` case-insensitively. Independent 42-case engine-vs-oracle matrix (`/tmp/opencode/review12/probe_null.py`, `null.log`):
  - Valid: BOM, uppercase, CRLF, trailing comment, later-line, space-before-colon, quoted/single-quoted/tagged keys, `--- !!map` and tag-line root, multibyte comment before key, BOM+multibyte comment, `~`/`null`/`NULL`/`[!!null]` — engine/oracle list/add exit parity.
  - Rejected without write or `new change` acceptance (matching oracle): `!!int`/`!!bool`/`!!float` malformed values with block-scalar, nested-map, comment, different-key, BOM, root-tag and multibyte decoy lines; `!!unknown`, `!!null junk`, quoted `"!!null"`, block-scalar `|`, alias; duplicate `presets` keys (null-then-bad, bad-then-null, null-then-list, quoted duplicate variants); malformed YAML with decoy lines. No decoy false accepts found.
- **B11-02 fixed** (`src/compat/preset_edit.rs:499-551,614-624`): 99 exact-byte engine-vs-oracle comparisons (`/tmp/opencode/review12/probe_header.py`, `header.log`) all passed: no-header comment/blank/multi-blank/whitespace/tab/CRLF/BOM/EOF/trailing-space shapes; pre-header comments/directives/blanks; `---` with space/tab/multi-space/CRLF/trailing-comment/EOF/`---\t# doc`; post-header comment+blank vs no-blank vs multiple blanks vs blank-then-comment; non-markers `----`/`---foo`; combined extract additions/removals with header/no-header, first/middle/last removals, CRLF, BOM and trailing whitespace. All exit codes and config bytes matched oracle.
- **B11-03 fixed** (`src/compat/preset_cmd.rs:502-568,873-877`): permission-aware cleanup is scoped to newly created/copied schema dirs (`remove_created_dir_force`), skips symlinks in `make_created_dirs_writable`, and keeps final original-project-schema removal strict (`remove_dir_force`). Independent probes (`/tmp/opencode/review12/probe_modes.py`, `modes.log`, `modes2.log`) verified:
  - Preset-write failure with read-only copied schema root/nested/deep/file modes and pre-existing `out/presets` `0555`: exit 1 `Nothing was changed.`, no `preset_extract_incomplete`, no `out/schemas/custom` leftover, pre-existing `out/presets` mode/content unchanged, project tree modes+bytes exact.
  - Config-write and metadata-write failures with read-only copied roots/nested/deep: clean rollback, output removed, project tree modes+bytes exact.
  - Final-removal failure with read-only dirs and writable files (root/nested/deep): clean rollback, no leftover output, tree/modes exact; success with read-only files in writable dirs preserves copied modes (`0750/0700/0444`, `schema.yaml 0444`); read-only `out`/`out/schemas` parents fail cleanly without touching pre-existing dirs.
  - Windows-target compile/clippy passed (compile evidence only; native Windows runtime not executed).
- **N11-01 ordinary cases fixed** (`src/compat/preset_edit.rs:811-838`): independent metadata matrix (`/tmp/opencode/review12/probe_meta.py`, `probe_meta2.py`) verified LF/CRLF inline-first + continuation comments, between-key comments, prior-key placement, comment quotes, multiple comments, blank-between, quoted continuation values (`"spec-driven"`, `'spec-driven'`), single-line quoted comments, folded/literal block scalar cases, tab-separated comment, and `status --change --json` success with valid YAML; comments retained and `preset: mine` correct. Only the EOF-no-newline continuation-comment shape fails (B12-01). Metadata annotation fail-closed behavior remains as disclosed.
- **Prior fixes/regressions**: adapted round-9 88-case probe `/tmp/opencode/review12/probe_round9.py` -> 88 pass / 0 fail (`round9.log`); adapted round-11 use/key-spelling add/extract probe -> all 20 substantive shapes pass, sole failure is the harness's missing `three` preset fixture where oracle also exits 1 (`/tmp/opencode/review12/use_probe.log`).
- **Gates on this snapshot**:
  - `git diff --check` exit 0; `cargo fmt --all --check` exit 0.
  - `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0; Windows-target `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` exit 0; Windows-target clippy same flags exit 0.
  - `cargo test --locked --quiet`: 24 result blocks, **774 passed / 0 failed**, including 72 tests in `test/i14.rs` (matches evidence).
  - `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet`: 5 passed, exit 0.
  - `bash scripts/verify.sh`: exit 0 (Python 237 tests with 1 skip; 14/26/15 suites; Node 27+4; collection/whitespace).
  - Deterministic capture against identity-verified oracle: 30 assets `diff -r` identical to `src/compat/integrations/assets`, `asset-source.json` `cmp` identical; regenerated completion registry `cmp` identical.
  - `git diff --quiet Cargo.lock` exit 0; `Cargo.toml` only adds `[[test]] i14`; new preset/store runtime files contain no network/process API (only `std::process::id()` in unit tests).
  - `run_state.py scope` reproduced assigned source/change/whole-snapshot/HEAD before probes and before writing this report.

## Coverage and unverified limits

- Designated `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction `/tmp/opencode/i14-verify07/oracle-src` (`28818247…`, tree `616a102b…`) used read-only for byte/error/parse comparisons.
- Full differential harness was not rerun (historical 120 s timeout; no full-differential pass claimed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only.
- Probe artifacts: `/tmp/opencode/review12/` (`probe_null.py`/`null.log`, `probe_header.py`/`header.log`, `probe_modes.py`/`modes.log`, `probe_modes2.py`/`modes2.log`, `probe_meta.py`/`meta.log`, `probe_meta2.py`/`meta2.log`, `repro-noeol/`, `probe_round9.py`/`round9.log`, `probe_use_extract.py`/`use_probe.log`, `gates/`).
- No source/test/contract/run/event changes were made by this review; only `docs/agents/runs/engine-i14-presets-store/review-i14-12.md` was added.

## PDSA summary and lesson candidate

- **Plan**: Independently review snapshot `2387dfc0…` / `29be200c…` / `945ac007…` (record v21) after the B11-01..B11-03 and N11-01 fixes in the developer-authorized consolidated batch, focusing on explicit-null span detection and decoys, full `FILE_START` semantics and removals, permission-aware copied-directory cleanup/rollback and mode preservation, metadata inline-comment preservation correctness/validity, evidence/proof accuracy, regression probes and all named gates, without editing project artifacts.
- **Do**: Inspected current `presets.rs`, `preset_edit.rs`, `preset_cmd.rs`, `test/i14.rs`, evidence/proof and oracle sources; verified oracle reconstruction identity; ran scope, fmt/diff-check, Linux+Windows-target clippy/check, full 774-test suite (72 I14), strict parity, `scripts/verify.sh`, deterministic asset/registry capture, dependency/source scans, round-9 and use-spelling regression probes, and independent engine-vs-oracle matrices for null detection (42 cases), FILE_START add/extract (99 exact-byte cases), read-only mode rollback (19+8 cases), metadata comments (30+12 cases) plus a clean minimal repro.
- **Study**: B11-01, B11-02, B11-03 and ordinary N11-01 cases are fixed; gates/counts match evidence. Found blocking B12-01: the new comment-preservation branch emits an unterminated `  # comment` at EOF and glues it to `preset:`, causing valid metadata with a commented continuation scalar and no final newline to fail `preset_edit_failed` while the oracle succeeds (pre-fix engine also succeeded). Evidence wording/limits and alternate-null/read-only-file nuances remain non-blocking notes.
- **Act**: Read-only reviewer; report FAIL with minimal reproduction and correction direction for B12-01. No source/test/contract/run/event edits; only this report was written. A fresh corrected snapshot and re-review are required before acceptance.

**Lesson candidate (English, for orchestrator to record):** Context: round-12 review of snapshot `2387dfc0…` / `29be200c…` / `945ac007…` after B11-01..B11-03 and N11-01 fixes. Evidence: (1) `presets_is_explicit_null` (`presets.rs:440-496`) now uses `MarkedYamlOwned` spans, and a 42-case matrix showed valid BOM/CRLF/case/comment/root-tag/key-spelling null shapes match oracle while all decoy/duplicate/malformed bad-value cases reject, with only fail-closed edit asymmetries for next-line/full-tag null; (2) 99 exact-byte add/extract cases and 19+8 mode/rollback probes confirmed FILE_START parity and permission-aware cleanup; (3) however `replace_setting_scalar` (`preset_edit.rs:824-842`) preserves a continuation inline comment with `ending=""` when the source line lacks a final newline, concatenating it directly with `new_line` (for example `schema:\n  spec-driven # value note` -> candidate `  # value notepreset: mine\n`), so `verify_renamed_scalar` fails `preset_edit_failed` on valid metadata where the oracle exits 0 and writes `preset: mine # value note\n`; the new tests all include `created: ...\n` so the EOF shape was missed. Cause (high confidence): constructing a multi-piece string from split lines assumed every captured comment line retained its terminator, and test fixtures all ended with a newline. Correction/result: report blocking B12-01; the fix should append the document newline style when a preserved comment line lacks one and add LF/CRLF/quoted EOF-no-newline metadata tests with valid-YAML/status checks. Prevention: whenever a text editor extracts lines into a new position, test the EOF/no-final-newline variants for each captured line class (inline comment, comment-only, scalar, quoted) under LF and CRLF, and update evidence wording/limits to match the actual tested shapes (including read-only directory vs read-only file rollback boundaries). Limits: local Linux deterministic engine/PyYAML and identity-verified oracle reconstruction probes; designated oracle path absent; no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `2387dfc083c3d5a12b671e0577903d830217415c953f46912ee96c2f377e2be7`
- Change-scope hash: `29be200c909b6181dbca146901e01518067ff639b864e61fbeefcb07aac2a11b`
- Reviewed whole snapshot (before adding this report): `945ac00735db453fdf5ef3b7a138ec1e60a0d369efb00ade72e5c44c3bece5e1`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
