# I14 verification report — `i14-verify-06`

- Run: `engine-i14-presets-store`, record version 12 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-06` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-06-request` in `events.jsonl`). The report itself is not an invocation-event write; orchestrator capture of completion metadata is pending.
- Input source snapshot: `ca0c8e730f89074616fec7f517416e0efae7fcebbe37af216514da452f1866e9`.
- Change-scope hash: `57d3c0c924b8c8de67bb1a1a5be545122a3fe99c6e06321b9b8eda679f5e1084`.
- Whole snapshot: `776830407ad3089f9d65b39161778a1a2fa1480f54afb173dc2fb229a09a0cd6`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md` and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report was added. Probe fixtures/logs are under `/tmp/opencode/i14-verify06/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before the checks and again after the probes.

## Verdict

**FAIL** — round-5 corrections R5-01, R5-02, N5-04 behavior, and the N5-01/N5-02/N5-03 wording/limits are verified, and all named build/test/parity/collection gates pass. R5-03 is only partially fixed: root flow mappings decorated with a YAML tag or anchor (for example `!!map`, `!custom`, `&a`, with or without a document header) still bypass the flow refusal and are silently rewritten on valid active-change metadata with exit 0, contrary to the fail-closed contract and pinned oracle. One blocking finding remains; coverage notes are non-blocking.

## Blocking finding

### V6-01 (R5-03 remaining) — Tagged/anchored root flow metadata bypasses flow refusal and is silently rewritten (P1, blocking)

- **Location**: `src/compat/preset_edit.rs:68-87` (`root_is_flow_mapping` checks only whether the parsed `Mapping`/recursed `Tagged` child span starts at byte `{`); `:89-120` (`validate_editable`/`validate_edited` rely on `first_significant(...) == Some('{') || root_is_flow_mapping(source)`); consumed by `replace_setting_scalar` (`:626-714`) through `verify_renamed_scalar` (`:716-775`) and by the extract metadata rewrite at `src/compat/preset_cmd.rs:772`.
- **Contract / expected**:
  - `production.md:99`: anchors/aliases/flow/duplicate keys or other unsafe YAML forms fail closed with `preset_edit_failed` instead of being silently rewritten.
  - `product.md` I14-R6 / `project.md:97` extract metadata edits preserve unrelated bytes and refuse unsafe YAML without writing.
  - Expected pinned diagnostic: exit 1, `Error: Couldn't edit <metadata>/.openspec.yaml automatically.` with fix `Edit it by hand.`, metadata/config unchanged, no preset folder. The pinned 2.4.1 oracle produces exactly this.
  - Claimed correction: `implementation-evidence.md:103` says parsed root mapping spans reject flow-style root mappings even with headers/tags; `verify-i14-06` task scope specifically requires root flow mapping refusal with headers/tags.
- **Observed**: `first_significant` returns `!`/`&` (or the header is skipped and then `!`/`&` is seen), while `root_is_flow_mapping` returns false because a decorated flow mapping's recorded span start is not the `{` byte. The targeted `schema:` line contains no YAML annotation token, so `setting_has_yaml_annotations` passes and the edit is written. Engine exits 0 and rewrites metadata and config.
- **Minimal reproduction** (`/tmp/opencode/i14-verify06/probes3/r503-tagged-flow-header-engine` and `/tmp/opencode/i14-verify06/probes5/`):
  ```yaml
  # openspec/config.yaml
  schema: spec-driven
  rules:
    proposal: [rule]
  ```
  ```yaml
  # openspec/changes/demo/.openspec.yaml
  ---
  !!map {
    schema: spec-driven
  }
  ```
  Command: `target/debug/pentapro compat openspec preset extract mine ./out`
  - Engine (observed): exit 0; metadata rewritten to `---\n!!map {\n  preset: mine\n}\n`; config gets `presets: ... use: [mine]`; `out/presets/mine.yaml` created; stdout reports `Changes that now use it: demo`.
  - Oracle (expected/observed): exit 1, `Couldn't edit .../.openspec.yaml automatically.` fix `Edit it by hand.`, metadata and config bytes unchanged; no `out` folder.
- **Additional failing shapes** (all engine exit 0 and rewrite `schema:` to `preset: mine`; oracle exit 1 unchanged):
  - `---\n!custom {\n  schema: spec-driven\n}\n`
  - `---\n!!map\n{\n  schema: spec-driven\n}\n`
  - `---\n# c\n!!map {\n  schema: spec-driven # note\n}\n` (rewrites to `preset: mine # note`)
  - `---\n&a {\n  schema: spec-driven\n}\n`
  - `---\n&a !!map {\n  schema: spec-driven\n}\n`
  - `!!map {\n  schema: spec-driven\n}\n` and `&a {\n  schema: spec-driven\n}\n` (anchor/tag without any document header)
  - `!!map &a {\n  schema: spec-driven\n}\n`
  Plain bare flow mappings (`{\n ... }`, with or without `---`/comments/`%YAML`) and single-line tagged flow (`!!map { schema: spec-driven }`) do fail closed; the bypass is specifically multi-line decorated flow mappings where the key line has no annotation token.
- **Impact**: explicit fail-closed invariant for flow YAML on active-change metadata is violated; the Engine silently rewrites metadata/config and creates a preset where the pinned oracle refuses. A single-key flow mapping succeeds as shown; no semantic value corruption was observed, but contract fail-closed behavior and no-write guarantees are broken.
- **Correction direction**: detect flow roots from the actual flow token after skipping tag/anchor decorations and document markers (not the decorated mapping span start), or reject any root mapping whose source contains `{`/flow style independent of decoration; apply the same refusal in `validate_editable`/`validate_edited`. Update `implementation-evidence.md:103` wording and add table-driven tests for tagged/anchored multi-line flow metadata with/without headers/comments and single-line variants asserting `preset_edit_failed`, `Edit it by hand.`, unchanged bytes and absent folder.

## Round-5 corrections independently verified

### R5-01 — Block-scalar `#` content preserved: fixed

- `src/compat/preset_edit.rs:330-372` computes recursive `marked_content_end_byte` from parsed leaf content ends (block/plain scalar leaves extend through their line ending; flow collections through the closing line); trailing comment/blank trimming by text shape is gone.
- Tests `preset_extract_preserves_hash_lines_inside_moved_block_scalars` (`test/i14.rs:4073-4145`) cover rules LF/CRLF ending `#notcomment` and lifecycle LF ending `# end of build`; assertions check config lacks the hash line, preset contains the indented line verbatim, context remains, and `list --json` succeeds.
- Independent oracle probes (`/tmp/opencode/i14-verify06/probe.py`, `probe4.py`):
  - Rules block scalar ending `#notcomment` (LF and CRLF): engine exit 0; preset bytes and config bytes match pinned oracle exactly (`schema: spec-driven\n\nrules:\n...\n      #notcomment\n`); no leftover config line.
  - Lifecycle instructions ending `# end of build` (LF and CRLF): engine preset/config match oracle exactly.
  - Multi-line flow sequence `rules.proposal: [\n    a,\n    b\n  ]` extracts intact with closing `]` moved and matches oracle; nested block collections plus flow with inline comment and block scalar `#hash` match oracle; EOF block scalar without trailing newline, `|+` form, and plain scalar with inline comment all match oracle.
  - Trailing real comment/blank lines outside scalar content remain in config (not moved) as required; oracle moves an indented trailing comment into the preset, which is the disclosed placement divergence (`implementation-evidence.md:105`, see N6-02).

### R5-02 — Bare-dash preset items recognized and extended in place: fixed

- `src/compat/preset_edit.rs:856-887` trims line endings/trailing whitespace before dash detection (`trimmed == "-" || trimmed.starts_with("- ")`), so `-`/`-\r\n` items are recognized.
- Test `preset_add_and_extract_extend_bare_dash_preset_items` (`test/i14.rs:4146-4219`) covers LF/CRLF, add and extract, asserts exact `use: [one, two]` / `use: [one, mine]` with matching line ending, one path, one bare-dash item, and extract preset creation.
- Independent probes (`/tmp/opencode/i14-verify06/probe2.py`, `probe4.py`):
  - Bare-dash same-folder add and extract under LF/CRLF with the target link first and second: engine exit 0, `use` extended in place, first-default link order preserved, one path/entry, no duplicate; engine preserves the input bare-dash form (`-\n` / `-   \n`), whereas oracle normalizes to inline `- path:` — formatting only, engine matches the byte-preservation requirement.
  - Block-style `use:` list extension and `- # entry` comment form extend correctly with no duplicate and preserve comment.

### R5-03 — Document-header/bare-flow refusal: partially fixed; decorated-flow bypass remains V6-01

- `src/compat/preset_edit.rs:36-66` boundary-aware header/marker scanning (`strip_document_marker`, loop over markers/comments/directives) and `root_is_flow_mapping` catch plain/comment/`%YAML`/same-line headers and plain root flow mappings.
- Test `preset_extract_fails_closed_on_header_flow_metadata` (`test/i14.rs:4220-4263`) asserts exit 1, `Couldn't edit` + `Edit it by hand.`, exact unchanged metadata/config bytes and absent folder for plain/comment/directive/same-line headers.
- Independent probes (`probe3.py`, `probe4.py`, `probe5`): all four plain header variants, between-header comment, tilde header, single-line tagged flow, config header flow (`preset add`), and BOM header flow fail closed with unchanged files/no folder and match oracle failure. Multi-line tag/anchor-decorated flow metadata (with or without header) still rewrites (V6-01).
- Normal document headers on block metadata (`---`, `%YAML 1.2\n---`, trailing `...`) succeed with metadata matching oracle bytes.

### N5-04 — Extract target symlink preflight moved after schema-default/lifecycle validation: fixed behavior; test coverage gap

- `src/compat/preset_cmd.rs:672-705` order: project settings validation → `project_default_schema` → schema-dir collision → lifecycle validation → `ensure_collection_subdir("presets")` / `("schemas")`.
- Independent probes (`probe3.py`):
  - `schema: nonexistent` + target `presets` symlink to outside: exit 1 `Can't use the project's default schema: Schema 'nonexistent' not found...`, not the symlink error; config and outside unchanged.
  - Invalid top-level `lifecycle: - id: x` + target `schemas` symlink to outside: exit 1 `The project's lifecycle actions aren't valid: ...`, not the symlink error; config and outside unchanged.
  - Invalid project `rules` + target `presets` symlink: settings error wins, config/outside unchanged; linked-name collision was already covered by tests.
- Non-blocking coverage note N6-01: `preset_extract_symlink_preflight_preserves_pinned_error_precedence` (`test/i14.rs:3910-3967`) only asserts the linked-name and project-settings precedence pairs; the newly moved schema-default and lifecycle precedence pairs are not asserted by a repository test (independently verified by probe). Evidence line 104 does not claim new tests for those two, but adding regression assertions would prevent recurrence.

### N5-01/N5-02/N5-03 — Evidence wording and disclosed limits match behavior; new tests assert effects

- Anchored top-level key `&k rules:` extracts exit 0, moves `&k rules:` raw bytes into a valid preset, leaves `context`, and oracle also accepts (probe3 `n501-anchored-key`); explicit `? rules` and non-string integer key fail closed `Couldn't edit` with config unchanged. `implementation-evidence.md:90` wording now states this distinction accurately.
- Metadata comment between `schema:` and value is dropped (`preset: mine\ncreated...`), `schema: # note` first line fails closed `Couldn't edit`, and quoted `"use"` key fails closed with config unchanged while oracle accepts/extends; all are disclosed in `implementation-evidence.md:105`. Trailing real indented comment placement differs from oracle as disclosed (`probe.py` r501-trailing-comment: comment preserved in config at col 0; oracle puts it indented in preset).
- New tests inspected at `test/i14.rs:4073-4145` (R5-01), `:4146-4219` (R5-02), `:4220-4263` (R5-03): they assert exit codes, exact config/preset content or unchanged bytes, and folder absence — not merely permissive substrings. Notes: R5-01 lifecycle test covers LF only (independent CRLF probe matches oracle); R5-02 test uses a single link (independent two-link probes cover first-default order); R5-03 tests omit decorated tag/anchor shapes (V6-01).

### Prior fixes and regression surface

- Full suite (including all prior round-1..5 tests; `test/i14.rs` 63 tests) passes; no regression observed in prior R4/R3/R2/R1 corrected behaviors or accepted divergences.

## Non-blocking findings / observations

### N6-01 — Extract symlink-precedence tests omit schema/lifecycle pairs

- `test/i14.rs:3910-3967` asserts linked-name collision and invalid project settings precedence over symlinked target collections, but not `project_default_schema` or lifecycle errors that were moved ahead of `ensure_collection_subdir` in this round. Independent probes confirm behavior (above); add the two missing regression cases.

### N6-02 — Trailing indented real comment placement still differs from oracle (disclosed)

- Config `rules:\n  proposal: [rule]\n\n  # real-trailing-comment\n\ncontext: keep\n`: engine leaves `\n# real-trailing-comment\n\n` in config (indentation stripped by `change_settings`), oracle moves `  # real-trailing-comment` into the preset. Comment text is preserved and `implementation-evidence.md:105` discloses that trailing real indented comment placement can differ from the oracle; no data loss, non-blocking.

### N6-03 — Minor test/evidence precision

- R5-01 lifecycle test is LF-only (`test/i14.rs:4115-4145`) though the corrected behavior and probes cover CRLF; R5-02 test has one link only though first-default ordering with multiple bare-dash links is verified by probe. Evidence test count (765 total, 63 I14) and gate results match this snapshot.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target tests check | `cargo check --locked --tests --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 765 passed / 0 failed across bin + 23 integration targets (`test/i14.rs` 63 passed) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python/Node suites, whitespace) |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; matches recorded oracle module |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify06/assets --record /tmp/opencode/i14-verify06/asset-source.json` then `diff -r` and `diff` | exit 0; 30 assets and `asset-source.json` identical |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep diff/new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; no network/process API in runtime code (only `std::process::id()` in unit-test temp names); URL text in preset validation is local grammar only |
| Parity snapshot hashes | `sha256sum` of `parity-registry-2.3.0.json` / `2.2.0.json` | `ae3d32b8…` / `c58d3c5e…` as recorded |
| Scope control | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=ca0c8e73…`, `change=57d3c0c9…`, `all=77683040…`, HEAD `192305cf…` before gates/probes and after probes |
| Isolated engine-vs-oracle probes | `/tmp/opencode/i14-verify06/{probe.py,probe2.py,probe3.py,probe4.py}` and inline probe5, engine `target/debug/pentapro compat openspec ...` vs `node /tmp/opencode/openspec-2.4.1/bin/openspec.js` | R5-01 rules/lifecycle # lines LF/CRLF, EOF/`|+`/inline-comment/multiline-flow/nested; R5-02 bare-dash add/extract LF/CRLF first/second link, block-use, dash comment, indentless/trailing spaces; R5-03 headers/plain flow vs tagged/anchored flow; N5-04 schema/lifecycle/settings symlink precedence; N5-01/02/03 anchored key, explicit/int key, metadata comment cases, quoted use, trailing comment |

## Coverage and unverified limits

- Independent probes exercised the round-5 corrected shapes directly against pinned 2.4.1; prior-round regression coverage relies on the passing full suite plus the probes above (not every previously disclosed residual limit was re-probed).
- Full differential harness was not rerun (previously timed out; not a pass). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed preset retrieval and 2.5.x behavior were not executed/claimed; Windows-target compile/clippy is compile evidence only.
- `implementation-evidence.md:103` overstates root flow refusal for tags/anchors (V6-01); residual limits at `:105` are otherwise accurate. No source, test, contract, run-record or events changes were made.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `ca0c8e73…`/`57d3c0c9…`/`77683040…` against the I14 contract, pinned 2.4.1 oracle and the round-5 claims R5-01..R5-03/N5-01..N5-04; rerun all named gates and targeted engine-vs-oracle probes without editing project artifacts.
- **Do**: Ran diff/fmt, Linux and Windows-target check/clippy, full 765-test suite, strict parity, `scripts/verify.sh`, registry/asset determinism, dependency/scope scans; read current `preset_edit.rs`, extract preflight, new tests and evidence; ran isolated oracle probes covering block-scalar `#` content, bare-dash items, headers/tags/anchors plus flow metadata, symlink precedence, and N5 wording/limits.
- **Study**: R5-01, R5-02, N5-04 behavior, N5 wording/limits and new tests are corrected as claimed; all gates pass. R5-03 remains incomplete: decorated (tagged/anchored) multi-line root flow mappings bypass `root_is_flow_mapping`/`first_significant` because decoration makes the mapping span start not `{`, and the targeted key line has no annotation token, so metadata is silently rewritten with exit 0 while oracle fails closed. Reused lessons LL-010/LL-011 (verify parser semantics against pinned oracle with isolated fixtures) directly supported finding this counterexample; outcome confirms continuing applicability.
- **Act**: Read-only verifier; report FAIL with V6-01 and non-blocking notes to orchestrator/implementer for correction and re-verification.

**Lesson candidate (English, for orchestrator to record):** Context: round-5 attempted to make document-header and root flow mapping refusal fail closed, and fixed plain headers via `first_significant`, but snapshot `ca0c8e73…`/`77683040…` still silently rewrites valid YAML metadata. Evidence: independent pinned 2.4.1 probes show `---\n!!map {\n  schema: spec-driven\n}\n` (also `!custom`, `&a`, `&a !!map`, and `!!map {\n...}` without a header) causes `preset extract` exit 0 rewriting `schema` to `preset: mine` and writing config/preset, while the oracle exits 1 with `Couldn't edit ... automatically.` / `Edit it by hand.` and leaves files unchanged; plain `{\n...}` and single-line tagged flow do fail closed. Cause (high confidence): `root_is_flow_mapping` tests whether the parsed Mapping/Tagged child span starts at byte `{`, which is false when a tag/anchor decorates the mapping and the span starts at the decoration; `first_significant` only recognizes a literal leading `{`, and `setting_has_yaml_annotations` sees no annotation on the separate key line. Correction/result: pending implementer fix; other round-5 corrections (block-scalar `#` lines, bare-dash items, schema/lifecycle symlink precedence, wording/limits) verified fixed. Prevention: detect flow root from the source token after skipping tags/anchors/headers (or reject any root flow style independent of span decoration), and add table-driven oracle tests for flow mappings decorated with tags, anchors, headers, comments, single-line and multi-line forms asserting fail-closed error, unchanged bytes and no preset folder. Applicability limits: local Linux deterministic probes against pinned OpenSpec 2.4.1; no native Windows/macOS runtime, CI, full differential harness, or host/model trials. Next verification: rerun the decorated-flow metadata matrix and affected `preset extract`/`preset add` checks on the corrected snapshot.

## Tested snapshot

- Source snapshot verified: `ca0c8e730f89074616fec7f517416e0efae7fcebbe37af216514da452f1866e9`.
- Change-scope hash: `57d3c0c924b8c8de67bb1a1a5be545122a3fe99c6e06321b9b8eda679f5e1084`.
- Whole snapshot verified: `776830407ad3089f9d65b39161778a1a2fa1480f54afb173dc2fb229a09a0cd6`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: FAIL**
