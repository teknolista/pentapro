# Independent code review — I14-T11 round 8 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 16 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`)
- Reviewer role: `factory-reviewer` (independent, read-only except this report)
- Invocation: `i14-review-08` (round-8 independent review; orchestrator completion capture pending)
- Governing contract: `pentapro/changes/openspec-presets-store/` (`change.md`, `product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and accepted prior-round evidence/decisions.
- Assigned and reproduced reviewed snapshot (before writing this report):
  - Input source snapshot: `dfd349e2647f36f057e08cfe1ab041e9f6067bb302534dc001bcce3956dae8d5`
  - Change-scope hash: `47ffd9b59f1a6102e5eed8340388d368c94ae78b1629c7da8ed11e0ff334e06d`
  - Whole snapshot: `478d60f18b20583498fc9df8e857c2612f692e5cead9a4c6f085d015d5573877`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Environment: Linux x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`; PyYAML `6.0.1` for independent parsed-value comparison. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Scope: current uncommitted source/new files (especially `src/compat/preset_cmd.rs`, `preset_edit.rs`, `test/i14.rs`) and `implementation-evidence.md` section “T11 round-7 corrections”. Prior reports (`review-i14-07.md`, `verify-i14-07.md`) were context only; current code/tests were inspected and independently exercised. Probes live under `/tmp/opencode/review8/`. No source, test, contract, `run.json` or `events.jsonl` files were modified.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent in this session, so no fresh pinned-oracle comparison was executed. Findings are independently substantiated against the contract, parser/semantic behavior (saphyr tests and PyYAML probes), current engine outputs, and prior recorded oracle observations where context is relevant.

## Verdict

**PASS WITH NOTES** — R7-01 is fixed and independently verified: `preset extract` no longer strips moved span text, normalizes CRLF to LF, preserves keep-chomping trailing empty lines and EOF no-final-newline semantics, and keeps parsed `rules`/`operations`/`lifecycle` values equal to the project across multi-setting, comment/blank-line and EOF shapes. N7-01's new no-header flow-metadata matrix and block-root-ending-in-flow acceptance tests are effective; N7-02/N7-03 limits and proof wording are accurate, and all named gates pass. No blocking findings remain. Two non-blocking notes record an undisclosed fail-closed valid-YAML root-indentation limitation and minor test/evidence-precision gaps.

## Blocking findings

None.

## R7-01 independently verified

- **Source**: `src/compat/preset_cmd.rs:706-716` now builds the preset as `schema: <quoted>\n` plus one blank separator before only the first moved setting, then concatenates each moved span text with `replace("\r\n", "\n")` and no trailing-newline trimming. Moved spans still come from `src/compat/preset_edit.rs:380-442` (`top_level_spans`) and `:338-374` (`marked_content_end_byte`).
- **Independent engine probes** (`/tmp/opencode/review8/probe.py`, `probe_raw.py`, `probe_more.py`, `probe_eof_all.py`) using `target/debug/pentapro compat openspec preset extract` and PyYAML parsed-value comparison confirmed:
  - Keep-chomping `|+`/`>+` trailing blank lines before a following top-level key and at EOF are preserved with exact raw line endings (`raw.ends_with("...line2\n\n\n")`, `"line1\n\n"`, etc.), LF and CRLF; config retains `context`.
  - EOF block scalars without a final newline (`|`, `>`, `|+`, `|-`, `>-`) do not gain a newline and parse equal; CRLF EOF no-final-newline and CRLF keep trailing blank lines also preserve values.
  - All moved keys (`rules`, `operations`, `lifecycle`) preserve parsed values individually and together, including nested lifecycle instructions, operations guidance, folded keep scalars, multiple moved settings, comments/blank lines before/between/after settings, comments inside moved blocks, and CRLF/mixed-EOL/BOM inputs.
  - Flow collections ending at EOF with/without final newline, with trailing comments, and after keep-chomping block scalars parse equal and are accepted; tagged/anchored top-level keys preserve raw bytes and values.
  - No data-loss, format-invalidity or separator bug was reproduced. Where raw comments move (for example an indented trailing comment inside a moved block), this matches the previously disclosed trailing-indented-comment placement limit and does not change parsed settings.
- **Repository tests**: `test/i14.rs:4371-4507` (`preset_extract_preserves_block_scalar_trailing_newlines_semantically`) parses original and preset with saphyr and asserts top-level equality for rules/operations/lifecycle across LF/CRLF keep-chomp, folded keep, EOF `|`/`>`/`|+` no-final-newline, operations, lifecycle and multiple moved settings, with exact raw ending assertions. The assertions are effective and match runtime behavior.

## N7-01 independently verified

- **Fail-closed metadata matrix**: `test/i14.rs:4285-4368` now includes header plain/comment/directive/same-line, header tagged/custom/anchored/tag-anchor/anchor-tag, single-line tagged, and no-header multi-line `!!map`, `!custom`, `&a`, `!!map &a`, `&a !!map`. The loop asserts exit 1, both pinned `Couldn't edit`/`Edit it by hand.` lines, exact unchanged metadata/config bytes and no created folder. Independent probes of those 15 cases plus no-header plain, single-line custom/anchored/tag-anchor, BOM plain and BOM tagged all failed closed with the pinned error, unchanged bytes and no folder. No false acceptance observed.
- **Block-root acceptance**: `test/i14.rs:4510-4568` covers LF with/without final newline, CRLF and BOM block root mappings ending in flow values, asserting success, BOM preservation, removal of `rules`, preset content and subsequent `list --json` success. Independent probes additionally confirmed multiline flow at EOF without newline, flow with trailing comment at EOF, BOM+CRLF flow at EOF, document header/`...` with flow end, and block scalar followed by flow at EOF; parsed values remained equal and no false rejection occurred.

## N7-02 / N7-03 and proof accuracy

- `implementation-evidence.md:116-121` accurately describes the round-7 code: no trailing-newline strip, CRLF normalization, single pre-first separator, exact normalized span concatenation, semantic/raw tests, no-header flow matrix, flow-ending acceptance tests, and standalone root decoration/top-level `?` fail-closed limits.
- Independent probes confirmed standalone root tag/anchor decoration lines (`!!map`, `&root`, `!!map &root` before a block mapping) fail closed for both `preset add` and `preset extract` with pinned `Couldn't edit`/`Edit it by hand.` (extract also no folder), leaving config bytes unchanged. The residual limitation is now disclosed in `implementation-evidence.md:121`.
- `proof.md:73` round-7 summary matches the tested behavior and does not overclaim full differential/oracle execution: full differential is explicitly recorded as timed out and not passed, and native Windows/macOS runtime/CI/host trials remain unexecuted. `proof.md` gate rows still correctly show verify/review/accept pending before this report.
- The pinned oracle path was unavailable this session; the “oracle accepts some” residual-limit wording relies on prior recorded oracle observations and was not re-probed against 2.4.1. No finding depends on that claim: fail-closed behavior and unchanged files were independently established.

## Prior fixes, regressions and gates

- Full Rust suite passed: 767 tests, 0 failed, including 65 `test/i14.rs` tests; strict parity 5 passed; `bash scripts/verify.sh` passed (collection checks, Python/Node suites, whitespace; 237 Python tests with 1 skipped).
- `git diff --check`, `cargo fmt --all --check`, Linux `cargo clippy --locked --all-targets -- -D warnings`, Windows-target `cargo check --locked --target x86_64-pc-windows-msvc --all-targets`, and Windows-target clippy all exited 0.
- `Cargo.lock` unchanged; `Cargo.toml` adds only the `[[test]] i14` target; no network/process API appears in the new preset/store runtime files (only `std::process::id()` in unit-test temp names). Scope reproduction matched the assigned source/change/whole-snapshot/HEAD hashes before probes and again after probes.
- Prior round fixes (metadata annotation fail-closed, parsed spans/keys, rollback/symlink containment, root JSON field ordering, store/update behavior, strict parity/gates) show no regression in the full suite and focused probes.

## Non-blocking findings / notes

### N8-01 — Uniformly indented root block mappings are refused fail-closed by preset add/extract (undisclosed valid-YAML edit limitation)

- **Location**: `src/compat/preset_edit.rs:552-561` (insertion trims leading indentation from the original first line) and `src/compat/preset_cmd.rs:706-716` (preset prepends unindented `schema:` before moved span text that retains the source key indentation), with span starts from `src/compat/preset_edit.rs:401-418`.
- **Observed**: A valid block YAML config with a uniformly indented root mapping:
  ```yaml
    schema: spec-driven
    rules:
      proposal:
        - |+
          line1

    context: keep
  ```
  (`preset add` and `preset extract` both exit 1). `preset add` reports pinned `Couldn't edit <config> automatically.` / `Edit it by hand.`; `preset extract` rolls back and reports `Couldn't create the preset: Preset 'mine' from <folder> can't be read: malformed YAML: mapping values are not allowed in this context ... Nothing was changed.` Config bytes remain unchanged and no output folder remains. Parsed with PyYAML the source is valid YAML (`rules.proposal = ["line1\n\n"]`).
- **Expected / impact**: `production.md:99` states local preset editing targets ordinary block YAML; uniformly indented root mappings are valid ordinary block YAML. This is fail-closed with no data loss, so it is non-blocking, but the behavior is not listed among the residual limits at `implementation-evidence.md:121`. Document it as a residual limitation (or normalize generated schema/span indentation if desired).

### N8-02 — Minor repository coverage / evidence-wording precision around EOF CRLF and flow-at-EOF acceptance

- **Location**: `test/i14.rs:4407-4470` and `test/i14.rs:4510-4568`; `implementation-evidence.md:118-119`.
- **Observed**: The repository R7 semantic test covers LF and CRLF keep-chomping before a following key, but the EOF keep-chomping case (line 4443) and EOF no-final-newline cases are LF only. The evidence phrase “before a following key and at EOF (LF/CRLF)” can read as covering CRLF at both positions; independent probes confirm CRLF EOF keep-chomping works. Similarly, `preset_extract_accepts_block_root_mapping_ending_in_flow_value` does not include multiline flow at EOF without a final newline, trailing-comment flow or BOM+CRLF flow, and asserts preset containment rather than parsed equality; independent probes confirm all pass with equal values. No behavioral gap was found; adding those table rows (and parsing the preset values) would tighten regression coverage.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=dfd349e2…`, `change=47ffd9b5…`, `all=478d60f1…`, HEAD `192305cf…` before probes and again after probes |
| Build | `cargo build --locked --quiet` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets --quiet -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc --all-targets --quiet` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets --quiet -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked --quiet` | exit 0; 767 passed / 0 failed; `test/i14.rs` 65 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection checks, Python/Node suites, whitespace) |
| Dependency lockfile | `git diff --quiet Cargo.lock` | unchanged (exit 0) |
| Isolated engine probes | `/tmp/opencode/review8/{probe,probe_raw,probe_more,probe_eof_all}.py` using `target/debug/pentapro compat openspec` | R7-01 keep/folded/EOF/CRLF/multi-setting/comment/all-key semantic equality and raw bytes; 21 flow-metadata fail-closed cases; flow-end acceptance extras; root decoration fail-closed; indented-root fail-closed reproduced |

Not executed/claimed this round: fresh pinned-oracle comparisons (designated oracle path absent), registry/asset determinism checks requiring the 2.4.1 build, full differential harness (previously timed out; not a pass), acceptance-merge simulation rerun, native Windows/macOS runtime, GitHub CI, host/model trials, network-backed presets or 2.5.x behavior.

## PDSA summary and lesson candidate

- **Plan**: Independently re-review snapshot `dfd349e2…`/`47ffd9b5…`/`478d60f1…` against the I14 contract, concentrating on R7-01 preset construction and semantic/byte preservation, N7-01 no-header flow matrix and flow-ending acceptance tests, N7-02/N7-03 evidence/limits/proof accuracy, and all named gates.
- **Do**: Read current `preset_cmd.rs`, `preset_edit.rs`, new `test/i14.rs` cases and round-7 evidence/proof; ran build/fmt/diff-check/Linux clippy/Windows-target check+clippy/full 767-test suite/strict parity/`scripts/verify.sh`/lockfile check/scope reproduction; ran isolated PyYAML semantic and raw-byte probes covering keep/folded/EOF/CRLF/multiple/comment/flow/tag/root-decoration and 21 metadata flow shapes.
- **Study**: R7-01 is fixed correctly; all moved values remain equal under keep-chomping, EOF no-final-newline and multi-setting boundaries; N7-01 tests are effective and no false acceptance/rejection appeared; N7-02/N7-03 limits/proof match behavior; all gates pass. Non-blocking note found: valid uniformly indented root block mappings fail closed in add/extract without being listed as a residual limit; minor test/evidence precision gaps around CRLF EOF and flow-at-EOF acceptance.
- **Act**: Read-only reviewer; no source/test/contract/run-record/events edits. Report PASS WITH NOTES with non-blocking notes to the orchestrator; no blocking correction round requested.

**Lesson candidate (English, for orchestrator to record):** Context: round-8 re-review of snapshot `dfd349e2…`/`478d60f1…` after the R7-01 fix preserving moved span text. Evidence: `preset_cmd.rs:706-716` normalizes CRLF and concatenates exact moved span text without trimming; independent PyYAML probes over keep-chomping `|+`/`>+` trailing blank lines before the next key and at EOF, EOF `|`/`>`/`|+` without final newline, multiple moved settings, comments/blank lines, LF/CRLF/mixed EOL and all three moved keys show parsed equality and exact raw endings; repository tests use saphyr parsed equality plus raw ending assertions; all 767 tests, strict parity, `scripts/verify.sh`, fmt/clippy (Linux and Windows target) pass. Cause (high confidence): directly copying parser-derived span text and only normalizing line endings preserves scalar chomping semantics, while parsed-value equality tests guard the previous failure. Correction/result: R7-01 verified fixed; residual non-blocking note is valid uniformly indented root block mappings failing closed because generated `schema:` is unindented while moved spans retain source indentation (`preset_cmd.rs:706-716`, `preset_edit.rs:552-561`). Prevention: retain parsed-value equality + raw byte tests for normalization/serialization fixes, and when prepending generated YAML keys, check root-indentation composition or disclose the fail-closed limit in residual limits. Applicability limits: local Linux deterministic engine/PyYAML probes; designated 2.4.1 oracle absent this session; no full differential harness, native Windows/macOS runtime, CI, or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `dfd349e2647f36f057e08cfe1ab041e9f6067bb302534dc001bcce3956dae8d5`
- Change-scope hash: `47ffd9b59f1a6102e5eed8340388d368c94ae78b1629c7da8ed11e0ff334e06d`
- Reviewed whole snapshot (before this report): `478d60f18b20583498fc9df8e857c2612f692e5cead9a4c6f085d015d5573877`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: PASS WITH NOTES**
