# Independent code review — I14-T11 round 4 (`engine-i14-presets-store`)

- Run: `engine-i14-presets-store`, record version 10 (`docs/agents/runs/engine-i14-presets-store/run.json`, state VERIFY)
- Reviewer role: `factory-reviewer` (independent, read-only except this report)
- Invocation: run event labels this dispatch `i14-review-04`; the dispatch packet supplied no separate invocation-ID field
- Governing contract: `pentapro/changes/openspec-presets-store/` (`product.md` I14-R1..R15, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`) and pinned 2.4.1 oracle `/tmp/opencode/openspec-2.4.1`
- Assigned and reproduced reviewed snapshot:
  - Input source snapshot: `22a5c7eb6590e423bcfe2337f8a519679f7475f824846ad7a2a851ea490e354e`
  - Change-scope hash: `aaf6a86dfdef879b1a6a846937231515e740ac0237574f7a27b003186d3bb3a3`
  - Whole snapshot (before this report): `8dfcfa90c72b60104d769a5f0bb22875293d41b6dcc12b49692823376562a348`
  - HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`
- Scope: current uncommitted source diff and new files (`src/compat/preset_edit.rs`, `preset_cmd.rs`, `presets.rs`, `context_cmd.rs`, `root.rs`, affected command surfaces, `test/i14.rs`, asset/registry/parity artifacts) and `implementation-evidence.md` T11 round-3 corrections. No source, test, contract, `run.json` or `events.jsonl` files were modified.
- Prior context: `review-i14-03.md`, `verify-i14-03.md`, `implementation-evidence.md`; all round-3 corrections and residual risks were rechecked directly against current source, tests and the pinned oracle. Temporary probes live under `/tmp/opencode/review4/`.

## Verdict

**FAIL** — R3-01 block-scalar metadata replacement, R3-03 `context` failure-root JSON, and the main R3-04 symlink containment/rollback paths are fixed, and the full gates pass. Three blocking defects remain: two valid-YAML silent partial-extraction paths in the new top-level span logic (R4-01/R4-02), and active-change metadata anchors/aliases/tags not failing closed (R4-03). One non-blocking extract error-precedence deviation and test/evidence precision gaps are recorded below.

## Blocking findings

### R4-01 — Valid flow value with a tagged/anchored quoted scalar over-counts flow depth and swallows later moved settings (P1, blocking)

- Location: `src/compat/preset_edit.rs:174-253` (`FlowState::feed`; quote start is only recognized when `prev_significant` is `None | '[' | '{' | ',' | ':'` at `:228-238`), consumed by `top_level_spans` at `:396-408` while `flow.depth > 0`; moved-setting discovery is span-only at `src/compat/preset_cmd.rs:647-653`.
- Contract: `product.md` I14-R6 (extract moves exactly top-level `rules`, `operations`, `lifecycle`; project config loses them and preset receives them); `project.md` extract plan; round-3 R3-02 correction goal (“no silent partial extraction remains”).
- Trigger/repro (`/tmp/opencode/review4/work/r302c-tagged-quote-brace-extra-eng`):
  ```yaml
  schema: spec-driven
  extra: {
    a: !!str "x { y"
  }
  rules:
    proposal: [rule]
  ```
  `compat openspec preset extract mine <folder>` exits 0 with no diagnostic. The `rules:` setting remains in `openspec/config.yaml`, while `<folder>/presets/mine.yaml` contains only `schema: spec-driven`. Pinned 2.4.1 moves `rules` into the preset and removes it from config (exit 0). The same occurs with `context: {\n  a: !!str "x { y"\n}\nrules: ...` (engine warns about non-string context and still exits 0) and with `&q` instead of `!!str`.
- Cause: after `!!str`/`&q`, the quote is not at a recognized token boundary, so the `{` inside the quoted scalar increments `flow.depth`; the later real `}` decrements only once, leaving `depth > 0` at EOF. The untouched earlier setting’s span then includes `rules:`, which is omitted from the moved-key list. `verify_semantics` passes because `rules` was never requested as a change and remains byte/semantically equal in config.
- Impact: silent partial extraction on valid YAML with successful output; the preset lacks configured rules/operations/lifecycle while the project keeps them, contrary to I14-R6.
- Correction direction: do not rely on character-level reflection for flow collection spans; derive top-level spans from parsed YAML node ranges if possible, or make token-boundary scanning aware of YAML tag/anchor tokens and assert that every parsed top-level key among `schema`, `rules`, `operations`, `lifecycle`, `presets` is either intentionally untouched or represented in the edit plan. Fail closed with `preset_edit_failed` if spans and parsed key set diverge. Add tests for tagged/anchored quoted scalars in earlier flow settings, including CRLF/BOM variants.

### R4-02 — Valid YAML key spellings (tagged, escaped, explicit keys) are not recognized by span key decoding; extract silently leaves moved settings behind (P1, blocking)

- Location: `src/compat/preset_edit.rs:349-364` (`decode_key` only strips basic quotes and `\"`/`''`, does not unwrap YAML tags or decode escapes), `:381-389` (`top_level_spans` keys), `src/compat/preset_cmd.rs:647-654` (`moved` is populated only from spans, while `validate_project_preset_settings` independently parses the config), and `src/compat/preset_edit.rs:1026-1114` (`edit_extract_config` / `verify_semantics` verify only the requested changes).
- Contract: `product.md` I14-R6; `project.md` extract section; round-3 R3-02 (“no silent partial extraction remains”); `production.md:99` (unsupported forms fail closed rather than silently rewriting).
- Trigger/repros (`/tmp/opencode/review4/work/r302b-*`, all engine exit 0, config keeps the moved setting, preset contains only `schema: spec-driven`; oracle behavior noted):
  1. Tagged key: `!!str rules:\n  proposal: [rule]\ncontext: keep\n` — oracle extracts `rules` into the preset and removes it from config.
  2. Escaped quoted key: `"rul\u0065s":\n  proposal: [rule]\ncontext: keep\n` — oracle extracts `rules`.
  3. Explicit key: `? rules\n:\n  proposal: [rule]\ncontext: keep\n` — oracle fails closed `Couldn't edit <preset> automatically.` with no writes; engine exits 0 with `rules` left in project config and absent from preset.
- Cause: `saphyr` maps all three to top-level key `rules` (and `yaml::scalar_str`/`yaml::get` unwrap tags), so strict project validation accepts the moved setting, but `top_level_spans`/`decode_key` miss it; the moved-key list omits it and semantic verification has no check that a parsed moved key was not moved.
- Impact: valid YAML silently produces a partial preset/config migration with exit 0; configured rules/operations/lifecycle behavior is not extracted.
- Correction direction: recognize parsed top-level key nodes rather than reconstructing keys from text, or reject tags/escapes/explicit-key syntax in the editor; independently cross-check parsed config keys against span keys before planning writes and fail closed on mismatch. Add regression tests for tagged, escaped/quoted and explicit-key settings.

### R4-03 — Active-change metadata anchors/aliases/tags are silently rewritten instead of failing closed (P2, blocking)

- Location: `src/compat/preset_edit.rs:624-653` (`replace_setting_scalar` re-emits `new_key: <new scalar>` from the first line and drops the whole multi-line span without checking anchors/tags), `:58-73` (`validate_editable` checks only parse/mapping/leading `{`), `:655-714` (`verify_renamed_scalar` compares parsed values only, so lost anchor/alias/tag annotations are invisible).
- Contract: `production.md:99` (“anchors/aliases/flow/duplicate keys or other unsafe forms fail closed with `preset_edit_failed` instead of being silently rewritten”); `product.md` I14-R6 metadata rewrite; round-3 R3-01 focus (“duplicate/anchor failure closed”).
- Trigger/repros (`/tmp/opencode/review4/work/meta2-*`, project config `schema: spec-driven`):
  - Metadata `base: &s spec-driven\nschema: *s\ncreated: 2026-01-01\n`: engine exits 0 and writes `base: &s spec-driven\npreset: mine\ncreated: 2026-01-01\n` (targeted alias silently replaced). Pinned 2.4.1 exits 1 with `Couldn't edit .../.openspec.yaml automatically.` and leaves metadata/config unchanged.
  - Metadata `schema: &s spec-driven\ncreated: 2026-01-01\n`: engine exits 0 and drops `&s` (`preset: mine`); oracle preserves `preset: &s mine`.
  - Metadata `schema: !!str spec-driven\ncreated: 2026-01-01\n`: engine exits 0 and drops `!!str`; oracle preserves `preset: !!str mine`.
- Impact: no semantic value corruption was observed for these unreferenced/anchor-owner shapes, and duplicate keys are skipped untouched, but targeted alias/anchor/tag forms are silently rewritten contrary to the fail-closed invariant and oracle behavior. Loss of anchor/alias/tag annotation is a metadata rewrite the contract says must be refused with `preset_edit_failed` before writes.
- Correction direction: detect YAML anchors/aliases/tags on the targeted metadata setting (or reject metadata containing them) and fail closed with `preset_edit_failed` before any write; or preserve the node style/tag/anchor while successfully verifying. Add metadata tests for `schema: *alias`, `schema: &anchor ...`, and tagged scalar, including referenced-alias failure.

## Non-blocking findings / observations

### N4-01 — Extract symlink preflight precedes pinned extract error precedence on unsafe targets (P3)

- Location: `src/compat/preset_cmd.rs:613-615` (`ensure_collection_subdir` called before linked-name/preset-file collision checks at `:625-644` and before project-settings/schema/lifecycle validation at `:654-685`).
- Contract: `project.md` extract section orders checks (name -> folder -> already linked / existing preset collision -> strict project settings -> schema/default resolution -> schema-dir collision -> lifecycle); pinned diagnostics assert exact codes/fixes.
- Repro (`/tmp/opencode/review4/work/sym9b-eng`, `/tmp/opencode/review4/work/sym11-eng`): with an existing valid linked preset named `mine`, and target collection whose `presets` is a symlink, engine reports `preset_invalid` (`.../presets is not a regular folder`), while contract source order and 2.4.1 report `preset_name_conflict` (`This project already links a preset named 'mine'.`). Similarly, invalid project `rules` plus symlinked `presets` reports the symlink `preset_invalid` instead of `The project's settings aren't valid: ...`.
- Impact: no writes occur and the unsafe target is still refused; only diagnostic precedence/echo differs on a specially constructed symlinked target. Consider running source-order collision/validation checks before target-directory symlink preflight (or only preflighting the exact target path after collision checks).
- Output preference: distinguish this from the R3-04 safety error; the pinned preset-file collision path itself (`ensure_preset_path_free`) preserves dangling symlinks correctly and returns the pinned collision message.

### N4-02 — Test/evidence coverage precision for round-3 additions (P3)

- `implementation-evidence.md:80` states tests cover dangling preset-file and symlinked `presets` folder, and separately records metadata-symlink skipping, `WriteBefore` symlink/non-file rejection and exclusive creation. `test/i14.rs:3649-3713` exercises only the two symlink target cases; no integration/unit test directly covers:
  - an active-change `.openspec.yaml` symlink skip (verified by probe `/tmp/opencode/review4/work/sym7-eng`: engine leaves symlink+target untouched and warns; oracle follows/rewrites),
  - `WriteBefore` rejecting a symlink config that resolves inside the project root (probe `sym8-eng`: engine fails with `Nothing was changed.` and preserves link/target) or a newly absent config file created exclusively,
  - symlinked `schemas` directory rejection (probe `sym3-eng`: no writes; oracle diverges by allowing it).
- `test/i14.rs:3449-3497` block-scalar metadata assertions check `contains("preset: mine\n")`, `!contains("spec-driven")`, `created` preservation and post-extract status; they do not explicitly assert absence of `schema:` or exact metadata bytes, though the status/parse assertion covers the originally failing semantic case.
- `test/i14.rs:2416` retains a permissive `err.contains("preset_extract_failed") || err.contains("Error: Couldn't create the preset:")` disjunction despite surrounding assertions pinning parts of the rollback message.
- `test/i14.rs:3586-3646` asserts raw `context` failure root order/no-role for plain and dedicated roots; success root `role` is covered by existing `test/i13.rs:286-289`/`test/compat.rs:1961-1964` tests, so that path is not uncovered. The dedicated failure test does not assert `root` precedes `path` (JSON object field order still has `root` first by construction).
- Existing non-blocking limits disclosed in `implementation-evidence.md:84` remain accurate: `presets: !!null` rejection, multi-line empty flow parser failure, nested indentless/flow `presets`/`use` edit fail-closed, header comment ordering divergence, semantic verification of rebuilt preset payloads re-parsing the constructed edit text, and directory modes not compared. No new claim of fixing those was found.

## Round-3 / prior blocker recheck (independently verified)

- **R3-01 block-scalar metadata**: main corruption fixed. Folded/literal `>-`/`|-` schema metadata (first or later field, CRLF, explicit indent, inline comment) now rewrites the full span to `preset: mine` and preserves unrelated keys; `verify_renamed_scalar` enforces old-key absence, exact new scalar, unchanged unrelated values and rejects duplicates/extra keys; `status --change --json` succeeds after extract. Residual anchor/alias/tag fail-closed gap is R4-03.
- **R3-02 plain-scalar flow punctuation**: reported shapes fixed. `context: a [ b`, `context: a { b`, nested plain scalars, quoted brackets, comments, CRLF and BOM configs extract `rules`/`operations`/`lifecycle` correctly; multi-line flow maps/sequences with quotes, comments, CRLF and nested braces extract cleanly; anchor-loss in config still fails closed `Couldn't edit`. However R4-01/R4-02 show the span heuristic still has valid-YAML silent partial extraction paths and new tests do not cover them.
- **R3-03 `context` failure JSON**: fixed. Raw engine output matches pinned 2.4.1 exactly for plain (`root {path,source}, members, status`; no `role/store_id/binding`) and dedicated (`root {path,source,store_id,binding}, members, status`; no `role`); success keeps `role` and matches oracle (also covered by existing compat/i13 tests). Raw failure checks for `list`, `status --all`, `schemas`, `instructions create`, `new change`, `validate`, `show`, `archive`, `lifecycle actions` match oracle prefixes/no extra role.
- **R3-04 extract symlink/rollback**: main findings fixed. Dangling/preexisting preset-file symlink returns pinned `There's already a preset named...` without touching link or outside target; symlinked `presets`/`schemas` dirs and dangling schema-target symlinks fail before writes with no escaped files and no config change; preset creation uses `create_new` and undo only removes the run-created file (flag set after open); metadata symlinks are skipped untouched; `WriteBefore` rejects symlink/non-file existing targets and creates absent files exclusively; induced config/metadata failures roll back cleanly with pre-existing entries preserved. Residual: N4-01 error precedence and untested subpaths (N4-02).
- **Verify-03 N1/N2/N3**: `!!null`, block edit form fail-closed and semantic-verification tautology limits remain as disclosed; BOM extract now works (probe/test) and BOM preserved on removal; anchor-loss assertion now requires edit error.

## Checks executed (on reviewed snapshot)

- `python3 .agents/skills/software-factory/scripts/run_state.py --project . --run-id engine-i14-presets-store scope` before review and before adding this report: reproduced `source=22a5c7…`, `change=aaf6a8…`, `all=8dfcfa…`, HEAD `192305c…`, matching the assigned fingerprints.
- `cargo fmt --all --check` exit 0; `git diff --check` exit 0.
- `cargo build --locked --quiet` exit 0.
- `cargo test --locked --quiet` exit 0: 758 tests passed (225 unit + integration targets; `test/i14.rs` 56 passed, 0 failed).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity --quiet` exit 0: 5 passed.
- `bash scripts/verify.sh` exit 0.
- Isolated engine-vs-oracle probes under `/tmp/opencode/review4/` using pinned `/tmp/opencode/openspec-2.4.1`: metadata folded/literal/CRLF/comment/explicit-indent/anchor/alias/tag/duplicate cases; plain-scalar and flow-span CRLF/BOM/comment/quote/nested/flow-nextline/anchor cases; tagged/escaped/explicit top-level key extraction; `context` failure plain/dedicated raw JSON plus `context` human and other root consumers; extract dangling symlink, symlinked `presets`/`schemas` dirs, folder-root symlink, metadata symlink, config symlink inside root, rollback on config-absent metadata failure, and error-precedence combinations.
- Not executed/claimed this round: full differential harness (previously timed out; not a pass), native Windows/macOS runtime, GitHub CI, host/model trials, or new network/2.5.x behavior.

## PDSA summary

- **Plan:** Re-review the corrected snapshot `22a5c7…` against the I14 contract and pinned 2.4.1 behavior, concentrating on R3-01..R3-04 fixes, semantic verification, remaining silent-extraction YAML edges, raw JSON order, symlink containment/rollback and test/evidence accuracy.
- **Do:** Read the changed/new source and tests, ran fmt/build/full Rust suite/strict parity/`scripts/verify.sh`, and ran targeted isolated engine-vs-oracle probes covering all round-3 fixes plus adversarial YAML key/flow/anchor and symlink/rollback paths.
- **Study:** R3-01 block-scalar corruption, R3-02 reported plain-scalar shapes, R3-03 context root JSON and R3-04 core symlink/rollback defects are fixed with passing gates. Adversarial probes still find silent partial extraction on valid YAML key spellings and tagged/anchored quoted flow scalars, plus metadata alias/anchor/tag forms not failing closed. Non-blocking error-precedence and test coverage precision gaps remain.
- **Act:** Read-only review; no source/test/contract/run-record/events edits. Report blocking R4-01..R4-03 and notes to the orchestrator/implementer; re-review the next corrected snapshot and its new regression tests in one batch.

**Lesson candidate (English, for orchestrator to record):** Context: round-3 fixes to YAML span detection, metadata replacement, JSON failure roots and extract symlink safety were added with new tests and evidence; round-4 gate suite passes (758 Rust tests, fmt, strict parity, `scripts/verify.sh`). Evidence: assigned snapshot `22a5c7…`/`8dfcfa…` passes all gates, yet valid YAML `extra: { a: !!str "x { y" }` before `rules:` causes exit-0 extract that leaves `rules` in config and omits it from the preset (quote boundary after tag/anchor over-counts flow depth); tagged `!!str rules:`, escaped `"rul\u0065s":` and explicit `? rules` keys likewise leave moved settings behind while exiting 0; and metadata `schema: *alias`/`schema: &s spec-driven`/`schema: !!str spec-driven` succeeds while silently dropping alias/anchor/tag (oracle fails closed for the alias). Cause (high confidence): span derivation still reconstructs YAML keys/flow state from ad hoc text bytes (`decode_key`, `FlowState`) instead of using parsed node ranges, and extract derives moved keys only from those spans without cross-checking the parsed top-level key set; metadata semantic verification compares parsed values only, so lost YAML anchors/tags are invisible. Correction/result: pending implementer fixes; R3-01 block-scalar rewrite, R3-02 reported plain-scalar shapes, R3-03 context failure JSON and R3-04 core symlink containment/rollback verified fixed. Prevention: derive editor spans/keys from parsed YAML node ranges or fail closed on unsupported key/node forms; assert parsed-vs-span moved-key consistency before planning writes; reject anchor/alias/tag on targeted metadata; add adversarial table-driven oracle cases for key spellings, tagged/anchored flow quotes, and metadata anchors/aliases. Applicability limits: local Linux deterministic probes against pinned OpenSpec 2.4.1; no native Windows/macOS runtime, CI, full differential harness, or host/model trials.

## Reviewed snapshot / final

- Reviewed source snapshot: `22a5c7eb6590e423bcfe2337f8a519679f7475f824846ad7a2a851ea490e354e`
- Change-scope hash: `aaf6a86dfdef879b1a6a846937231515e740ac0237574f7a27b003186d3bb3a3`
- Reviewed whole snapshot (before this report): `8dfcfa90c72b60104d769a5f0bb22875293d41b6dcc12b49692823376562a348`
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`

**Final verdict: FAIL**
