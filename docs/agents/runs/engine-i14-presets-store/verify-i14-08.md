# I14 verification report — `i14-verify-08`

- Run: `engine-i14-presets-store`, record version 16 (`docs/agents/runs/engine-i14-presets-store/run.json`, state `VERIFY`).
- Invocation: `i14-verify-08` (role `factory-verifier`, task `i14-t11-verify-review`; dispatch event `e-i14-verify-08-dispatched` in `events.jsonl`). Orchestrator completion capture is pending.
- Input source snapshot: `dfd349e2647f36f057e08cfe1ab041e9f6067bb302534dc001bcce3956dae8d5`.
- Change-scope hash: `47ffd9b59f1a6102e5eed8340388d368c94ae78b1629c7da8ed11e0ff334e06d`.
- Whole snapshot: `478d60f18b20583498fc9df8e857c2612f692e5cead9a4c6f085d015d5573877`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`, `implementation-evidence.md` (round-7 corrections), and prior reports `verify-i14-07.md`, `review-i14-07.md` as context; current source/tests were inspected and exercised directly.
- Environment: Linux 6.8.0-155-generic x86_64; `rustc/cargo 1.100.1`; `node v26.15.0`; `Python 3.12.6`, PyYAML 6.0.1. Observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); reasoning effort/token usage were not reported by the host.
- Read-only scope: source, tests, contract, `run.json` and `events.jsonl` were not edited; only this report file was added. Probe fixtures/logs are under `/tmp/opencode/i14-verify08/`. `run_state.py scope` reproduced the assigned source/change/whole-snapshot/HEAD fingerprints before checks and again before writing this report.
- Oracle availability: the designated `/tmp/opencode/openspec-2.4.1` path was absent. Recorded expectations/tests and independent YAML semantics (saphyr tests, PyYAML probes) were used; additionally, the prior read-only reconstruction at `/tmp/opencode/i14-verify07/oracle-src` was inspected and its HEAD (`288182470c89874d098609396b98ce129ff4d4ab`) and `dist_tree_sha256` (`616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`) matched the recorded 2.4.1 identity, so one comparison probe used it.

## Verdict

**FAIL** — R7-01's trailing-newline preservation, the new semantic tests, N7-01 metadata/flow matrix and acceptance tests, V6-01 and all named gates pass. However, the R7-01 text-construction change removed the separator between moved settings and still concatenates spans in fixed `MOVED` order rather than source order. On valid YAML where a moved setting at EOF has no final newline and another moved setting appears earlier in the file but later in `MOVED` order, `preset extract` concatenates the next top-level setting onto the EOF scalar line. One observed shape exits **0** and silently corrupts the moved operations/rules value while dropping the lifecycle setting entirely; other shapes fail closed with exit 1. This is a blocking regression in valid ordinary input and contradicts `implementation-evidence.md:118` ("multiple moved settings remain semantically unchanged").

## Blocking finding

### R8-01 — `preset extract` concatenates moved settings without a separator when an EOF no-final-newline span is not last in `MOVED` order (P1, blocking)

- **Location**: `src/compat/preset_cmd.rs:645-671` (`MOVED` fixed key order and `moved.push`), `:706-716` (`preset_text` construction: only a blank line before the first moved span, then direct concatenation of each span's CRLF-normalized text; no ordering by span start and no separator between spans). Related `top_level_spans` spans may end without a newline only at EOF (`src/compat/preset_edit.rs:380-440`).
- **Contract / expected**:
  - `product.md:18` (I14-R6): `preset extract` “moves exactly the top-level **`rules`, `operations` and `lifecycle`** settings”; the preset receives those moved settings; unrelated content and line endings are preserved.
  - `project.md:110-113` extract plan: preset receives `schema` plus the moved settings normalized to `\n`; normalizing CRLF to LF must not change YAML scalar semantics and must not drop/reorder/merge settings.
  - `production.md:24`: refuse unsafe YAML rather than silently rewriting; `review-i14-07.md:57` and the round-8 assignment require multiple moved settings and construction separators not to alter prior scalar values.
- **Observed silent corruption (exit 0)**:
  - Minimal reproduction: `openspec/config.yaml` (no final newline after `line1`):
    ```yaml
    schema: spec-driven
    lifecycle: {actions: {build: {title: Build, instructions: echo build}}}
    operations:
      apply:
        guidance:
          - |
            line1
    ```
    Command (cwd = project): `target/debug/pentapro compat openspec preset extract mine /tmp/opencode/i14-verify08/silent3/life/collection`
  - Engine: **exit 0**, prints `Created the preset mine: ...`; config is rewritten with `presets` link and moved keys removed. Extracted preset is raw:
    ```yaml
    schema: spec-driven

    operations:
      apply:
        guidance:
          - |
            line1lifecycle: {actions: {build: {title: Build, instructions: echo build}}}
    ```
  - Original parsed moved values: `lifecycle = {'actions': {'build': {'title': 'Build', 'instructions': 'echo build'}}}`, `operations.apply.guidance = ['line1']`. Preset parsed moved values: `lifecycle` is absent; `operations.apply.guidance = ['line1lifecycle: {actions: {build: {title: Build, instructions: echo build}}}\n']`. Both the lifecycle action and the guidance text are silently lost/altered.
  - Same silent corruption with `lifecycle: {}` before `operations` or before `rules` (EOF block scalar `|`/`|+`, LF; preset `line1lifecycle: {}\n`, lifecycle absent). Confirmed in `/tmp/opencode/i14-verify08/silent`, `silent2`, `silent3`.
- **Observed fail-closed variants (same cause)**:
  - `operations` earlier, `rules` at EOF without final newline (`rules:\n  proposal:\n    - rule` or `- |-\n      line1`): engine exits 1 with `Error: Couldn't create the preset: Preset 'mine' ... isn't valid: Rules for 'proposal' must be an array of strings...` / `Rules for 'apply' ...`, config unchanged, no folder left. Same for `lifecycle` earlier and `operations`/`rules` at EOF without final newline (`/tmp/opencode/i14-verify08/order`, `probe_order.log`). These fail closed, but the same valid YAML should succeed.
- **Oracle comparison**: the identity-verified prior reconstruction (`/tmp/opencode/i14-verify07/oracle-src`, `dist_tree_sha256 616a102b…`) on the first reproduction exits 0 and writes separate top-level `operations` and `lifecycle` keys (`... line1\n\nlifecycle: ...`), preserving both moved settings (oracle itself adds a final newline to the `|` scalar; engine's contract requires preserving EOF no-final-newline instead). Either way, separate YAML settings must not be concatenated onto a scalar line.
- **Cause**: `moved` is collected in `for key in MOVED` order (`["rules","operations","lifecycle"]`) rather than file/span order, and spans are appended directly with no ensured line boundary. If the only span lacking a trailing newline (the EOF span) appears before another moved span in `MOVED` order, the next setting's key text is glued onto the last scalar line. Saphyr re-parse validation only checks preset shape/fields, not equality to original moved values, so block-content swallowing can pass validation and exit 0.
- **Correction direction**: sort moved spans by source `span.start` (and/or otherwise ensure a line boundary between spans without adding/changing scalar newlines) so an EOF no-final-newline span is always last; preserve explicit separation that does not alter keep-chomping content; add semantic equality tests for multiple moved settings in arbitrary/reversed source order with EOF `|`/`>`/`|+`/`>+` no final newline and `lifecycle: {}`/non-empty lifecycle before moved block scalars, asserting both parsed values and raw endings. Update `implementation-evidence.md:118` wording after fixing.

## R7-01 and N7 verification results

- **R7-01 trailing-newline preservation (single/ordered shapes) — verified fixed**:
  - `src/compat/preset_cmd.rs:706-716` no longer trims trailing newlines; normalizes CRLF to LF and inserts a blank line only before the first moved span.
  - Independent probes (`/tmp/opencode/i14-verify08/probe_extract.py`, 28/28 expected results) confirmed parsed equality (PyYAML) plus raw endings for: `|+`/`>+` trailing empty lines before a following top-level key (LF and CRLF); `|+`/`>+` at EOF with trailing blank lines (LF and CRLF); EOF `|`, `>`, `|+`, `>+` without final newline (LF, and LF/CRLF for `|`/`>`/`|+`) with no newline added; `operations` guidance and `lifecycle` instructions as last child before a key and at EOF; multiple moved settings in aligned and reverse source order when spans end with newlines. Config retains unrelated `context` and CRLF bytes where expected; moved keys are removed.
  - New test `preset_extract_preserves_block_scalar_trailing_newlines_semantically` (`test/i14.rs:4370-4507`) parses original and preset with saphyr and asserts top-level equality plus raw endings; it covers the listed shapes but not the R8-01 order/EOF-no-newline combination (non-blocking N8-01).
- **N7-01 — verified fixed**:
  - `test/i14.rs:4284-4368` now includes the no-header multi-line tagged/anchored root flow metadata matrix (`!!map`, `!custom`, `&a`, `!!map &a`, `&a !!map`); independent probes for those plus trailing comment, CRLF, BOM and header variants all exit 1 with `Couldn't edit <metadata> automatically.` / `Edit it by hand.`, metadata/config bytes unchanged, no folder created.
  - `test/i14.rs:4509-4568` adds valid block-root-mapping-ending-in-flow acceptance (LF with/without final newline, CRLF, BOM). Independent probes plus a multiline non-final-newline case all exit 0, preserve BOM expectation, remove moved keys, and yield parsed values equal to original. V6-01 prior tagged/anchored flow fix and tests remain intact.
- **N7-02/N7-03 — disclosures mostly accurate; one evidence claim contradicted by R8-01**:
  - `implementation-evidence.md:121` discloses the standalone root tag/anchor decoration-line fail-closed limitation; probe on `!!map\nschema...` and `&root\nschema...` exits 1 with `Couldn't edit <config> automatically.`, config unchanged, no folder; document-line `--- !!map` works (exit 0), matching the disclosure.
  - `implementation-evidence.md:118` discloses CRLF->LF normalization and semantic preservation; `:121` retains all prior known limits (`presets: !!null`, empty flow parse, indentless/flow `presets` edits, explicit `?`, decorations, anchored keys raw bytes, header comment placement, inside-root symlink strictness, metadata comments/comment-only, quoted/tagged `use`, re-parsed replacement, directory modes, trailing comments).
  - Test counts claimed at `:22` (767 total, 65 `test/i14.rs`) match executed results.
  - However `:118`'s claim that “multiple moved settings remain semantically unchanged” is false for the R8-01 input; update after correction.

## Non-blocking findings / observations

### N8-01 — Regression test matrix lacks multiple-moved-settings source-order/EOF-separator cases

- **Location**: `test/i14.rs:4370-4507`.
- **Observed**: the new semantic test covers `rules` keep-chomping followed by `operations` but no source-order permutations (for example `lifecycle`/`operations` before an EOF no-final-newline `rules`/`operations` block scalar, or `lifecycle: {}`/inline lifecycle). Adding those rows would catch R8-01. Also `>+` before-key CRLF and EOF CRLF are not in the repository test table (independently probed pass). No separate behavior gap beyond R8-01.

### N8-02 — Evidence overstates multiple-settings preservation

- **Location**: `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md:118`.
- **Observed**: “multiple moved settings remain semantically unchanged” is contradicted by R8-01 silent corruption; reconcile the statement and correction after fixing. Other round-7 disclosure wording and prior-limits retention match observed behavior/test counts.

### N8-03 — Designated oracle path absent; prior verified reconstruction used for one comparison

- **Observation**: `/tmp/opencode/openspec-2.4.1` was absent; `/tmp/opencode/i14-verify07/oracle-src` matched the recorded commit and `dist_tree_sha256 616a102b…` and was used only for the R8-01 comparison. No repository artifact was missing; primary findings are established from engine behavior and YAML semantics.

## Checks executed (this snapshot)

| Check | Command | Result |
| --- | --- | --- |
| Scope reproduction | `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` | matched assigned `source=dfd349e2…`, `change=47ffd9b5…`, `all=478d60f1…`, HEAD `192305cf…` before and after probes/report planning |
| Whitespace/diff check | `git diff --check` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Build | `cargo build --locked --quiet` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target tests check | `cargo check --locked --tests --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 767 passed / 0 failed across bin (225) + integration targets, including `test/i14.rs` 65 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed |
| Collection verification | `bash scripts/verify.sh` | exit 0 (collection metadata/links/inventory, 20 evaluation cases, Python 237 tests with 1 skip + 14/26/15 suites, Node 27+4 tests, whitespace) |
| Dependency/source scan | `git diff --quiet Cargo.lock`; `git diff -- Cargo.toml`; grep new preset/store files for process/network APIs | `Cargo.lock` unchanged; `Cargo.toml` adds only `[[test]] i14`; runtime files have no network/process API (only `std::process::id()` in unit-test temp names and test harness `Command`) |
| Snapshot hashes | `sha256sum pentapro/proof/parity-registry-2.3.0.json pentapro/proof/parity-registry-2.2.0.json` | 2.3.0 `ae3d32b8…`, 2.2.0 `c58d3c5e…` as recorded |
| Oracle reconstruction identity | `git -C /tmp/opencode/i14-verify07/oracle-src rev-parse HEAD`; tree hash of `dist` with capture script algorithm | HEAD `28818247…`; `dist_tree_sha256 616a102b…` matches recorded identity |
| Independent extract semantic probes | `/tmp/opencode/i14-verify08/probe_extract.py` (PyYAML equality + raw endings) | 28/28 expected rows passed for single/ordered shapes; reverse-order EOF-no-newline cases fail (`probe_order.py`) and silent-corruption cases exit 0 (R8-01) |
| N7-01 metadata/acceptance probes | `/tmp/opencode/i14-verify08` inline Python probes | 9 decorated/no-header/CRLF/BOM/comment flow metadata cases fail closed unchanged/no folder; 5 block-root-ending-in-flow cases succeed with equal parsed values |
| N7-02 root-decoration probe | Inline probe for `!!map`/`&root` own-line and `--- !!map` | own-line fails closed unchanged/no folder; document-line succeeds, matching disclosure |
| Oracle comparison | `node /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js preset extract ...` on R8-01 reproduction | oracle exit 0, writes separate `operations` and `lifecycle` keys (does not concatenate); engine corrupts/losses moved values |

## Coverage and unverified limits

- Full differential harness was not rerun (historically timed out; not claimed as passed). Native Windows/macOS runtime, GitHub CI, host/model trials, network-backed presets and 2.5.x behavior were not executed/claimed; Windows-target compile/clippy is compile evidence only.
- Prior-round regression coverage relies on the full passing 767-test suite plus the focused probes above; not every previously disclosed residual limit was individually re-probed.
- No source, test, contract, run-record or events changes were made by this verification.

## PDSA summary and lesson candidate

- **Plan**: Independently verify snapshot `dfd349e2…`/`47ffd9b5…`/`478d60f1…` after round-7 R7-01/N7 corrections, focusing on moved block-scalar newline semantics, multiple-settings construction, metadata/root-flow fail-closed plus positive block-ending-flow acceptance, evidence/limits accuracy, and all named gates without editing project artifacts.
- **Do**: Inspected current `preset_cmd.rs`, `preset_edit.rs`, `test/i14.rs:4284-4568`, evidence/proof and prior reports; ran diff/fmt/build/clippy (Linux + Windows-target check/tests/clippy), full 767-test suite (65 I14), strict parity, `scripts/verify.sh`, dependency/snapshot scans and scope reproduction; ran 28 semantic extract probes plus source-order/separator probes and N7-01/N7-02 metadata/root-flow probes; checked oracle identity and ran one oracle comparison.
- **Study**: R7-01 trailing-newline/newline-at-EOF preservation works for single and ordered moved settings; new semantic tests and N7-01 matrix/acceptance tests pass; V6-01 and all gates pass; N7-02/N7-03 disclosures are accurate except the overbroad multiple-settings claim. Unexpected blocking failure R8-01: concatenating spans in fixed `MOVED` order without separators merges a prior-in-source/later-in-`MOVED` setting into an EOF no-final-newline scalar, silently corrupting values and dropping lifecycle at exit 0 in block-scalar cases (and failing closed for others). Corrected only probes within verifier authority; no source edit performed.
- **Act**: Read-only verifier; report FAIL with R8-01 and non-blocking coverage/evidence notes to orchestrator/implementer for correction and round-9 verification.

**Lesson candidate (English, for orchestrator to record):** Context: round-7 fix removed trailing-newline trimming from `preset extract` and concatenated exact normalized moved spans in fixed key order `rules/operations/lifecycle`, relying on only the first-span blank separator. Evidence: snapshot `dfd349e2…` passes all 767 tests/fmt/clippy/parity/`scripts/verify.sh` and single-setting keep-chomping/EOF probes, but on valid YAML `schema: spec-driven\nlifecycle: {actions: {build: {title: Build, instructions: echo build}}}\noperations:\n  apply:\n    guidance:\n      - |\n        line1` (no final newline) `preset extract` exits 0 and writes `line1lifecycle: {...}` as guidance while dropping lifecycle; operations-before-rules EOF no-newline shapes exit 1 with misleading preset-invalid errors. Cause (high confidence): span concatenation lacks source-order sorting and line-boundary preservation; EOF spans may lack a trailing newline, and fixed key order can place such a span before another moved span. Semantic verification only validates preset shape, not equality to original moved values. Correction/result: pending implementer fix; oracle (identity-verified reconstruction) preserves separate keys. Prevention: concatenate moved spans in source `span.start` order or preserve line boundaries without adding/changing scalar newlines, and add parsed-value equality tests for arbitrary/reversed multiple moved settings with EOF no-final-newline block scalars and inline lifecycle/empty lifecycle. Limits: local Linux deterministic engine/parser probes; designated oracle path absent, prior verified reconstruction used for one comparison; no native Windows/macOS runtime, CI, full differential harness or host/model trials.

## Tested snapshot

- Source snapshot verified: `dfd349e2647f36f057e08cfe1ab041e9f6067bb302534dc001bcce3956dae8d5`.
- Change-scope hash: `47ffd9b59f1a6102e5eed8340388d368c94ae78b1629c7da8ed11e0ff334e06d`.
- Whole snapshot verified (before adding this report): `478d60f18b20583498fc9df8e857c2612f692e5cead9a4c6f085d015d5573877`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.

**Final verdict: FAIL**
