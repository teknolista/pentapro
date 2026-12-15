# Independent code review — I14-T11 round 13 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 22 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Reviewer role: `factory-reviewer` (independent, read-only except this report).
- Invocation: `i14-review-13` (request/dispatched events present in `events.jsonl`; host session `ses_d8427744effehpxf99r4jUc7NV`; host completion capture pending, orchestrator owns run/event records).
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before adding this report):
  - Input source snapshot: `96b053d05433c884146ebb4ab725c49b9544d31f7b39f82b7a0f4686e4f008bf`
  - Change-scope hash: `29c69c2f5cdfb73563c86c25b21023e5034e265b61b30df47ab8a8ea7e642a5c`
  - Whole snapshot: `3fb61161429633d6bb7b62db8391be839babd077bf4b7d55f2a3737e6c64d072`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux `6.8.0-155-generic`; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML `6.0.1`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); host reasoning effort/token usage were not reported.
- Scope: current uncommitted diff/new files, especially the round-13 changes (`src/compat/preset_edit.rs:811-846`, `test/i14.rs:4917-4983`, `implementation-evidence.md:139-159`, `proof.md:73`), plus regression verification of B11/B10/N9 and prior fixes. Round-12 changes were confined to these five files; the earlier B11/B10/N9 code was re-exercised read-only. Probe fixtures/logs are under `/tmp/opencode/review13/`; no source, test, contract, `run.json` or `events.jsonl` files were modified; only this report was added.
- Oracle availability: designated `/tmp/opencode/openspec-2.4.1` was absent. `/tmp/opencode/i14-verify07/oracle-src` was identity-verified before use: HEAD `288182470c89874d098609396b98ce129ff4d4ab`, clean status, and `dist_tree_sha256` via `capture_integrations_assets.tree_hash` = `616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`, matching the recorded 2.4.1 identity in `asset-source.json`/`registry-source.json`. It was used read-only for exact-byte/error/parse comparisons.

## Verdict

**PASS WITH NOTES** — no blocking findings. B12-01 is fixed and independently verified across LF/CRLF, quoted, comment-only, block-scalar and mixed-line-ending EOF shapes: preserved comment lines are newline-terminated, comments are retained once without gluing or invalid YAML, and semantic verification/`status --change --json` succeed. B11-01..B11-03, B10-01..B10-03, N9 and prior fixes remain verified across the prior probe matrices; all named gates, test counts, strict parity, `verify.sh`, and deterministic 2.4.1 asset/registry capture pass on the assigned snapshot. Non-blocking notes are limited to two inaccurate limit statements in `implementation-evidence.md` (lone-CR metadata, alias-to-null wording) and the corresponding `proof.md` Limits summary.

## Blocking findings

None.

## Non-blocking notes

### N13-01 — "lone-CR line endings fail closed" overstates metadata behavior

- **Location**: `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md:159` (`lone-CR line endings fail closed`).
- **Expected reference**: accurate disclosed limits; contract metadata rewrite (`product.md:18` I14-R6; `project.md:112` plan step 5).
- **Observed**: Config edits with lone-CR line endings do fail closed (`openspec/config.yaml` `schema: spec-driven\rrules:\r  proposal: [rule]\r`, `preset add`/extract exit 1 unchanged). Metadata with additional top-level fields (`schema:\r  spec-driven # note\rcreated: 2026-01-01\r`) also fails closed (exit 1, unchanged). However single-key lone-CR metadata succeeds (exit 0) and rewrites:
  - `schema:\r  spec-driven # note\r` -> `preset: mine # note` (valid YAML, `status --change demo --json` rc 0, comments preserved).
  - `schema:\r  spec-driven\r  # tail` -> `preset: mine \r  # tail` (valid YAML, status rc 0, comment preserved).
  - The identity-verified oracle exits 0 but leaves these metadata files unchanged (with the moved-settings warning).
  - Evidence: `/tmp/opencode/review13/crprobe/` and byte-level probe output; no data loss, duplication, gluing or invalid write was observed in the single-key rewrite.
- **Impact**: Documented limit is imprecise and the single-key lone-CR oracle divergence is not described. Behavior is safe/semantically valid, so non-blocking; update the limit wording (config and multi-field metadata fail closed; single-key metadata may rewrite to a valid preset) or fail closed consistently if full oracle parity is required.

### N13-02 — Alternate explicit-null limit misclassifies alias-to-null as "read as empty"

- **Location**: `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md:159` ("alternate valid explicit-null spellings (`presets:\n  !!null`, full URI null tag, alias-to-null) are read as empty but fail closed on editing where oracle may add/extract").
- **Expected reference**: accurate disclosed parity limits for valid explicit-null spellings; `product.md:18`, `project.md` config preset-link reading.
- **Observed** (independent engine vs identity-verified oracle, `/tmp/opencode/review13/null.log`, `/tmp/opencode/review13/nullcmp`):
  - `schema: spec-driven\npresets:\n  !!null\n` and `presets: # c\n  !!null # d\n`: engine `list --json` rc 0 (no links); `preset add` rc 1 `Couldn't edit ... automatically.` unchanged; oracle add rc 0 writes link. Matches "read as empty but fail closed on editing".
  - `presets: !<tag:yaml.org,2002:null>`: same list-ok/edit-fail pattern; oracle add rc 0.
  - `a: &a !!null\npresets: *a\n`: engine `list --json` rc 1 `preset_link_invalid` (`presets in ... must be a list.`), not read as empty; `preset add` rc 1 same read error unchanged; oracle `list --json` rc 0 (empty) and oracle `preset add` rc 1 edit failure — neither engine nor oracle adds/extracts.
  - Uppercase `!!NULL`/`!!Null`: engine accepts (`list` rc 0; add succeeds, BOM/comment/CRLF preserved), oracle rejects uppercase with `preset_link_invalid` while accepting lowercase; the existing disclosure is accurate.
- **Impact**: The alias-to-null row is described with the opposite read behavior and overstates an oracle add/extract divergence. No false write/data loss; non-blocking documentation accuracy fix: distinguish alias-to-null read rejection (`preset_link_invalid`) from next-line/URI null read-as-empty/edit-fail, and note uppercase acceptance.

### N13-03 — `proof.md` Limits section still omits the newly disclosed batch limits

- **Location**: `pentapro/changes/openspec-presets-store/proof.md:75-77` (Limits) versus `proof.md:73` and `implementation-evidence.md:159`.
- **Expected reference**: prior N12-01 asked proof/limits to reflect the batch matrix and N12-02 limits; evidence owner is now `implementation-evidence.md`.
- **Observed**: `proof.md:73` now records the B12-01 fix/tests and points to `implementation-evidence.md` for updated evidence/limits, but the `proof.md` Limits paragraph itself still lists only the generic non-parity limits and does not mention alternate-null edit asymmetries, uppercase `!!NULL`, lone-CR, read-only-file rollback, or metadata formatting/placement. Combined with N13-01/N13-02, a reader of `proof.md` alone does not see the corrected/precise limits.
- **Impact**: Documentation completeness only; non-blocking.

## Verified fixes (executed this round)

- **B12-01 fixed** (`src/compat/preset_edit.rs:811-846`, verified at `:855`): preserved-comment lines now append the source line ending or document fallback (`fallback_ending` from `line_ending`, default `\n`) before concatenating `new_line`. Independent byte-level engine-vs-oracle probe matrix (`/tmp/opencode/review13/probe_meta13.py`/`meta13.log`, `/tmp/opencode/review13/mixed/`):
  - LF/CRLF inline continuation comment at EOF without newline: engine rc 0, output `  # note\npreset: mine\n` / `  # note\r\npreset: mine\r\n`, valid YAML, comment once, no gluing, `status --change demo --json` rc 0; oracle writes inline `preset: mine # note` but exits 0.
  - Quoted double/single continuation comment at EOF: engine rc 0, comment line + `preset: mine` with correct newline; oracle exits 0.
  - Comment-only EOF after scalar/comment lines and multi-comment EOF: comments retained exactly once (before or after preset as source span placement dictates), no duplication/gluing, status rc 0.
  - Block-scalar shapes: `schema: |` (with comment content inside the scalar) has a parsed value not equal to moved `spec-driven`, so both engine/oracle leave metadata unchanged; `schema: |- # keep\n  spec-driven` edits to valid `preset: mine # keep\n` (oracle `preset: |- # keep\n  mine\n`), comment retained, no `# inside block` leak.
  - Mixed line endings (first line CRLF vs LF, continuation LF/CRLF/lone CR/EOF): engine exits 0, output is valid YAML with per-line source ending or fallback preserved on new comment lines, comments not gluing/duplicating, status rc 0. Original repro `schema:\n  spec-driven # value note` now succeeds (`preset: mine\n` plus `  # value note\n`), matching oracle exit 0.
  - Tests added at `test/i14.rs:4917-4983` cover LF/CRLF inline-comment EOF, quoted-continuation EOF and comment-only EOF with comment/`preset: mine` assertions and valid `status --json`; they would fail on the prior glued output. Tests match the evidence wording for those four shapes.
- **B11 fixes re-verified**:
  - B11-01 explicit-null: adapted 42-case engine-vs-oracle matrix (`/tmp/opencode/review13/probe_null.py`, `null.log`) has 38 PASS; the four expected mismatches are exactly the disclosed alternate-null spellings (next-line `!!null`, comment-next-line, full URI tag, alias-to-null) — decoys (`!!int/!!bool/!!float` with block/nested/comment/BOM/multibyte/different-key decoys), duplicate keys, malformed YAML, `!!unknown`, `"!!null"`, block scalar and `!!null junk` all reject unchanged matching oracle; valid BOM/lowercase/comment/CRLF/later-line/quoted/tagged keys/root-tag/`!!null` placeholders match oracle list/add behavior; uppercase `!!NULL` accepted as disclosed.
  - B11-02 `FILE_START`: 99 exact-byte add/extract header cases (`/tmp/opencode/review13/probe_header.py`, `header.log`) pass with zero failures, including no-header multi-blank, trailing-space/whitespace-only-without-newline, BOM, `---` tab/comment/CRLF/EOF, non-markers `----`/`---foo`, post-header comment/blank variants and removals. Wording at `implementation-evidence.md:143,154` now matches `marker_line_end`/oracle regex (`---` boundary rejects following non-whitespace, accepts whitespace/tab/EOF).
  - B11-03 cleanup/modes: `/tmp/opencode/review13/probe_modes.py` (`modes.log`) and `probe_modes2.py` (`modes2.log`) confirm read-only copied schema roots/nested/deep directories roll back cleanly (`Nothing was changed.`, no leftover copies/output, project tree modes+bytes exact) for preset/config/metadata write failures and final-removal failure with read-only directories/writable files; success with read-only files in writable dirs preserves `0750/0700/0444` modes and `schema.yaml 0444`. The 4 expected probe rows that still report `preset_extract_incomplete`/success match the disclosed read-only-file-inside-read-only-directory boundary (engine and oracle both report `preset_extract_incomplete`; oracle deep variant loses a file; engine keeps copies and project unchanged), and `finalfail-schemafile-ro` succeeds because unlink is permitted in a writable directory.
- **B10/N9 and prior fixes re-verified**:
  - `probe_round9.py` adapted to current binary: **88 pass / 0 fail** (`/tmp/opencode/review13/round9.log`), covering R8-01 source-order/EOF block scalars, CRLF variants, flow-at-EOF parsed equality, header/use/null metadata edges; `cr-only-lines` and `cr-only-reversed` fail closed unchanged as disclosed.
  - `probe_use_extract.py`: **20/21 pass**; sole `child-comment` failure is the harness's missing `three` preset fixture where the oracle also exits 1 (`/tmp/opencode/review13/use_probe.log`).
  - B10-01/B10-03 directory modes and `use`-before-`path` shapes covered by the above; B10-02 header shapes covered by 99-case header matrix; N9 canonical warning order/parsed tests unchanged and passing in `cargo test`.
- **Gates on this snapshot** (`/tmp/opencode/review13/gates/gates.log`):
  - `git diff --check` rc 0; `cargo fmt --all --check` rc 0.
  - `cargo clippy --locked --all-targets --quiet -- -D warnings` rc 0; Windows-target `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` rc 0; Windows-target clippy same flags rc 0.
  - `cargo test --locked --quiet`: 24 result blocks, **774 passed / 0 failed**, including **72 tests in `test/i14.rs`** (matches evidence).
  - `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet`: 5 passed, rc 0.
  - `bash scripts/verify.sh`: rc 0 (collection metadata 844 Markdown/2549 links/27 version checks; 20 eval cases; Python 237 tests with 1 skip; 14/26/15 suites; Node 27+4; whitespace).
  - `git diff --quiet Cargo.lock` rc 0; `Cargo.toml` only adds the `i14` test target.
  - Deterministic capture against identity-verified oracle: 30 assets `diff -r` identical to `src/compat/integrations/assets`; manifest sha256 `b93db6059064aaac5d2778f8bcf11d47dd04e7aacd2d12a1e007fcc57e12ca29` matches `asset-source.json`; regenerated completion registry `cmp` identical to `src/compat/completion/assets/command-registry.json` and registry record matches `registry-source.json` (`17eabe3393c3ab533ac7557a85638e14d71328c0c493d5f90f4921724def9912`).
  - `run_state.py scope` reproduced assigned source/change/whole-snapshot/HEAD before probes and before writing this report.
- **Test effectiveness**: the new B12-01 rows assert comment line endings, `preset: mine`, and `status --change demo --json` success; they exercise the prior failing glued-output path. Minor coverage observation: the `comment-only-eof` row's trailing comment lies after the rewritten setting span (preserved by raw tail) rather than exercising a preserved-loop comment-only line with no newline; independent mixed/lone-CR probes exercised the inline fallback and comment preservation branches directly. Block-scalar EOF behavior was verified by probe rather than a dedicated B12 test row; no defect found.

## Coverage and unverified limits

- Designated `/tmp/opencode/openspec-2.4.1` absent; identity-verified reconstruction `/tmp/opencode/i14-verify07/oracle-src` (`28818247…`, tree `616a102b…`) used read-only for byte/error/parse comparisons.
- Full differential harness was not rerun (historical 120 s timeout; no full-differential pass claimed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset repositories, and 2.5.x/2.6.x behavior were not executed; Windows-target check/clippy is compile evidence only.
- Probe artifacts: `/tmp/opencode/review13/` (`probe_meta13.py`/`meta13.log`, `probe_meta2r.py`/`meta2r.log`, `probe_null.py`/`null.log`, `probe_header.py`/`header.log`, `probe_modes.py`/`modes.log`, `probe_modes2.py`/`modes2.log`, `probe_round9.py`/`round9.log`, `probe_use_extract.py`/`use_probe.log`, `gates/gates.log`, `mixed/`, `crprobe/`, `cfgcr/`, `weird/`, `nullcmp/`, `assets_cap/`, `asset-record.json`, `registry-record.json`).
- No source/test/contract/run/event changes were made by this review; only `docs/agents/runs/engine-i14-presets-store/review-i14-13.md` was added.

## PDSA summary and lesson candidate

- **Plan**: Independently review snapshot `96b053d0…` / `29c69c2f…` / `3fb61161…` (record v22) after the B12-01 newline-termination fix, checking all EOF comment shapes, semantic verification/status, B11/B10/N9 regressions, evidence/proof limits accuracy and every named gate, without editing project artifacts.
- **Do**: Inspected `preset_edit.rs`, `i14.rs`, evidence/proof, and oracle `edit-yaml.js`; verified oracle reconstruction identity; ran scope, fmt/diff-check, Linux+Windows-target clippy/check, full 774-test suite (72 I14), strict parity, `scripts/verify.sh`, deterministic 30-asset/registry capture, 38-case byte/mixed-line metadata matrix, 42-case null matrix, 99-case header matrix, 19+8 mode/rollback probes, 88-case round-9 probe and 21-case use/extract probe.
- **Study**: B12-01 is fixed with no comment loss/duplication/gluing or invalid rewrites across LF/CRLF/quoted/comment-only/block-scalar/mixed endings; all gates/counts match evidence; no blocking defects found. Found two inaccurate limit phrases in `implementation-evidence.md:159` (single-key lone-CR metadata succeeds though limit says fails closed; alias-to-null is rejected at read with `preset_link_invalid`, not read as empty) and the corresponding `proof.md` Limits summary gap — all non-blocking.
- **Act**: Read-only reviewer; return PASS WITH NOTES. No source/test/contract/run/event edits; only this report was written. Developer acceptance (I14-ACCEPT) remains the next gate.

**Lesson candidate (English, for orchestrator to record):** Context: round-13 review of snapshot `96b053d0…` / `29c69c2f…` / `3fb61161…` after B12-01 metadata EOF comment-termination fix. Evidence: (1) `replace_setting_scalar` (`preset_edit.rs:811-846`) now terminates preserved inline/comment-only lines with source line ending or document fallback; byte-level probes across LF/CRLF/quoted/comment-only/block-scalar/mixed endings produced valid YAML, single retained comments, `preset: mine`, and status rc 0, while all prior 88-case/99-case/42-case/19+8 mode probes and full gates (774 tests/72 I14, strict parity, verify.sh, fmt/clippy/check, deterministic 30-asset/registry capture) passed. (2) Two limit statements remained inaccurate: `implementation-evidence.md:159` says lone-CR line endings fail closed, but single-key lone-CR metadata rewrites successfully to valid preset metadata (oracle leaves unchanged), and includes alias-to-null in spellings "read as empty" though engine `list`/`add` reject it with `preset_link_invalid` (oracle list succeeds, add fails edit). Cause (high confidence): limits prose summarized grouped behavior without re-probing each spelling/shape; evidence updates focused on the B12 blocker. Correction/result: report PASS WITH NOTES; no source change required; correct the limit wording by distinguishing config/multi-field metadata fail-closed from single-key metadata success and alias-to-null read rejection from next-line/URI null read-as-empty/edit-fail, and reflect updated limits in `proof.md`. Prevention: when adding or revising a limits sentence, run a minimal probe per named shape/spelling and state the exact command/exit/read behavior; link the owning evidence section rather than duplicating divergent prose. Limits: local Linux deterministic engine/PyYAML and identity-verified oracle reconstruction probes; designated oracle path absent; no full differential harness, native Windows/macOS runtime, CI or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `96b053d05433c884146ebb4ab725c49b9544d31f7b39f82b7a0f4686e4f008bf`
- Change-scope hash: `29c69c2f5cdfb73563c86c25b21023e5034e265b61b30df47ab8a8ea7e642a5c`
- Reviewed whole snapshot (before adding this report): `3fb61161429633d6bb7b62db8391be839babd077bf4b7d55f2a3737e6c64d072`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: PASS WITH NOTES**
