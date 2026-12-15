# I14 verification report — `i14-verify-01`

- Run: `engine-i14-presets-store`, record version 7, state `VERIFY`.
- Invocation: `i14-verify-01` (role `factory-verifier`, task `i14-t11-verify-review`).
- Input source snapshot: `659c7278d523e4200d1bd9142585f146a9f085583f90b5dffcc17587ae354fc4`.
- Whole snapshot: `d93a449bae6564eae0101a36511e47e319726453e6053269bc5e3219b0e14f5e`.
- HEAD: `192305cf8ba49d03ff0a56b5af5536f8c368273e`.
- Contract reviewed: `pentapro/changes/openspec-presets-store/{change,product,project,proof,production,process,oracle-matrix}.md`.
- Host/model metadata: Linux, `cargo 1.100.1`, `node v26.15.0`, `Python 3.12.6`; observed model `DeepSeek V4.1 Flash 1214` (`opencode-go/deepseek-v4.1-flash`); effort and token usage not reported by the host.

Working tree was read-only during verification; only this report file was added. `run_state.scopes()` before writing this report reproduced the supplied source and whole snapshot fingerprints above.

## Verdict

**FAIL** — blocking functional/diagnostic/output deviations and one blocking coverage/evidence gap are listed below.

## Checks executed on this snapshot

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | exit 0 |
| Full Rust suite | `cargo test --locked` | exit 0; 721 passed / 0 failed across 24 test targets; `test/i14.rs` 23 passed |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 5 passed (base 2.3.0 + I14 overlay, snapshots, supersedes, strict coverage) |
| Collection verification | `bash scripts/verify.sh` | exit 0; collection checks, 237 Python tests (1 skipped) plus Node/other suites, whitespace check |
| Asset capture determinism | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/i14-verify-assets --record /tmp/opencode/i14-verify-asset-source.json` then `diff -r` against `src/compat/integrations/assets` and `diff` of record against `asset-source.json` | exit 0; 30 assets identical; recorded identity identical |
| Registry determinism | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --out src/compat/completion/assets/command-registry.json --check` | exit 0; matches recorded 2.4.1 module |
| Registry inventory/hashes | SHA-256 and JSON inspection | 2.3.0 snapshot `ae3d32b8…` 197 surfaces; 2.2.0 `c58d3c5e…` 192; current 26 commands / 207 surfaces; 10 new surfaces exactly; changed init/update/config-profile descriptions and `config profile` positional `name` match contract; `schemas/` identical to oracle |
| Dependency/network scan | `git diff --quiet Cargo.lock`; grep new files for process/network APIs; `Cargo.toml` diff | Cargo.lock unchanged; Cargo.toml adds only `[[test]] i14`; no process/network API in new preset/store code |
| Parity inventory inspection | Python check of overlay rows vs matrix | 71 I14 overlay rows; 60/60 I14 matrix rows covered; divergence rows present; base ledger untouched (363 rows) |

Manual probes against the pinned 2.4.1 oracle at `/tmp/opencode/openspec-2.4.1` were run in isolated `/tmp/opencode` projects for the findings below. The oracle build identity matches `asset-source.json`/`registry-source.json` (`dist_tree_sha256 616a102b…`).

## Blocking findings

### V1 — Invalid repository URLs are accepted by the link/add URL grammar (R2/R4, acceptance 1–2)

- **Contract**: `product.md` R2/I14-R2, `project.md` “Parsing” (line 37) and “Additional pinned message/fix literals” (`repoUrlProblem`, lines 290–292): invalid repo URLs (the 2.4.1 grammar) must fail `preset_link_invalid` with `needs an HTTPS or SSH URL in repo.`; `preset add` with a valid repo URL fails `preset_download_disabled`, and an invalid URL fails `preset_link_invalid`.
- **Code**: `src/compat/presets.rs:312-389` (short-SSH fallback at 365–387 accepts an arbitrary non-`@`-ending user prefix and empty paths; `left.rsplit_once('@')` allows multiple `@`). Used by links at `presets.rs:557` and add at `preset_cmd.rs:160`.
- **Observed / minimal reproduction**:
  - Config `presets: [{repo: "bad/user@github.com:acme/presets", sha: 0123456789abcdef0123456789abcdef01234567, use: [one]}]`, run `compat openspec list --json`: observed `preset_download_disabled` (link parsed as valid repo). Oracle: `preset_link_invalid`, message `presets[0] in <file> needs an HTTPS or SSH URL in repo.`
  - Same for `repo: "a@b@github.com:acme/presets"` and `repo: "github.com:"` (all reported `preset_download_disabled`; oracle rejects all three with `preset_link_invalid`).
  - `compat openspec preset add one bad/user@github.com:acme/presets` prints offline repo refusal instead of `That isn't a folder on this machine, or a repo URL that OpenSpec can use.`

### V2 — `preset add` and `preset extract` reject a valid `presets: []` config with `preset_edit_failed` (R2/R4/R6, acceptance 1, 3)

- **Contract**: `project.md` “Parsing” (`presets` is a list; empty/null means empty list, lines 30–32), “Preset commands”/`preset add` (append to top-level `presets`, preserve unrelated bytes, lines 95–98), `preset extract` (append local link, lines 110–112); `product.md` R4/R6.
- **Code**: `src/compat/preset_edit.rs:472-488` — the check explicitly allows `after_value == "[]"` at 472–475 but immediately rejects any `after_value.starts_with('[')` at 486–488, so `presets: []` can never be edited. `edit_extract_config` (`preset_edit.rs:744-790`) also lacks the empty-flow-placeholder rewrite that `edit_add_presets` has.
- **Observed / minimal reproduction**:
  - Config `schema: spec-driven\npresets: []\ncontext: stay\n`; collection has `presets/one.yaml` with `schema: spec-driven`; run `compat openspec preset add one ./coll`: observed exit 1, `Error: Couldn't edit <config> automatically. / Fix: Edit it by hand.`, config unchanged. Oracle exits 0, prints `Linked one from <folder>.`, and writes a block `presets:` link preserving `context: stay`.
  - Same config; run `compat openspec preset extract mine <folder>`: observed exit 1 `preset_edit_failed` (`Couldn't edit ... automatically.`), no files created. Oracle exits 0, creates the preset/link, and keeps `context: stay`.

### V3 — `preset extract` over-validates project `schema`/`context` instead of only `rules`/`operations` (R6/R8, acceptance 2–3)

- **Contract**: `project.md` “Preset extract” (line 109) “Parse project `rules`/`operations` with the strict preset parser next”, R8/project.md line 84: “`preset extract` validates the project's `rules`/`operations`/`lifecycle` strictly”; context stays in the project and uses I13 forgiving semantics.
- **Code**: `src/compat/presets.rs:1465-1498` calls `parse_preset_settings` on the entire config mapping, which also validates `schema` and `context` (`presets.rs:706-735`); called at `src/compat/preset_cmd.rs:505`.
- **Observed / minimal reproduction**:
  - Project config `schema: spec-driven\ncontext: 123\n`, run `compat openspec preset extract mine <folder>`: observed exit 1, `Error: The project's settings aren't valid: Invalid 'context' field (must be string)`, no change. Oracle exits 0, creates the preset, links it, and leaves `context: 123` in config (with its forgiving warning). The same over-rejection applies to >50 KiB context and invalid typed `schema`.
  - Contract permits a strict failure only for invalid project `rules`/`operations`/`lifecycle`.

### V4 — `new change` `skip_specs` detection differs from the 2.4.1 `specs/` normalization (R7, acceptance 2)

- **Contract**: `product.md` R7 / `project.md` lines 125: `skip_specs: true` iff the resolved schema has no artifact whose `generates` path is under `specs/`.
- **Code**: `src/compat/new_cmd.rs:202-214` splits the raw string and requires first segment `specs` with `len > 1`; it does not POSIX-normalize `.`/`..` segments like the 2.4.1 `isSpecsArtifactPath` (`path.posix.normalize(toPosixPath(...)).startsWith('specs/')`).
- **Observed / minimal reproduction**:
  - Project-local schema `weird` with artifact `specs` having `generates: ./specs/spec.md`; run `compat openspec new change x`: observed `.openspec.yaml` includes `skip_specs: true`; oracle produces only `schema: weird` and `created: ...` (no `skip_specs`). Conversely `generates: specs/..` would be misclassified as under `specs/`.

### V5 — `preset add|update|extract` omit the store root banner for dedicated-store roots (R12, acceptance 4, 8)

- **Contract**: `project.md` line 227 / R12: human store roots print `Using OpenSpec root: <id> (<path>)` and, when bound, `Bound in: <binding>` to stderr for every store-selected command (the pinned upstream `resolveRootForCommand` also emits it for preset commands).
- **Code**: `src/compat/preset_cmd.rs:27-49` (`resolve_project`) resolves the root but never calls `root::emit_banner`; in contrast all other root-selecting commands do.
- **Observed / minimal reproduction**:
  - Dedicated project (`store: {id: team, checkout: dedicated}`) bound to a separate `team` checkout via `openspec/.local/store-checkout.yaml`; run `compat openspec preset add one <absolute-folder>` from the project. Observed stdout `Linked one ...` and **empty stderr**. Oracle prints on stderr `Using OpenSpec root: team (<checkout>)` and `Bound in: <project>/openspec/.local/store-checkout.yaml` before stdout. Same omission applies to `preset update`/`preset extract` under a dedicated root.

### V6 — Root JSON on preset-preparation failures includes null optional `store_id`/`binding` keys (R12, acceptance 4, 8)

- **Contract**: `project.md` line 212 (`ResolvedRoot {path, source, store_id?, binding?}`; root JSON uses `store_id`/`binding` exactly; optional fields omitted when absent, compatibility line 335) and pinned upstream `toRootOutput` (undefined fields omitted). Success structs skip `None`; failure paths should too.
- **Code**: manual `serde_json::json!` roots without skip serialize nulls:
  - `src/compat/list_cmd.rs:205-217`
  - `src/compat/status_cmd.rs:329-341` (`preset_failure`)
  - `src/compat/schema_cmd.rs:146-158`
- **Observed / minimal reproduction**:
  - Project `openspec/config.yaml`: `schema: spec-driven`, `presets: [{path: ./missing, use: [one]}]`; run `compat openspec list --json` (or `status --all --json`, `schemas --json`). Observed `"root": {"binding": null, "path": "...", "source": "nearest", "store_id": null}`. Expected root object with only `path` and `source` (or populated `store_id`/`binding` when applicable), matching all success paths and the oracle.

### V7 — Non-string `use` element emits a non-pinned diagnostic literal (R2, acceptance 1–2)

- **Contract**: `project.md` link section line 43 and pinned table line 260: `use` element that is not a unique kebab name yields `lists '<x>' in use...`; oracle exact: `presets[0] in <file> lists '123' in use. A preset's name must be kebab-case with lowercase letters, numbers, and single hyphen separators.`
- **Code**: `src/compat/presets.rs:614-637`, specifically `629-633` returns `"lists an invalid preset in use."` whenever `scalar_str` is `None` (number/bool/null/collection items).
- **Observed / minimal reproduction**:
  - Config `presets: [{path: ./c, use: [123]}]`; run `compat openspec list --json`: observed `preset_link_invalid` message `presets[0] in <file> lists an invalid preset in use.`; oracle gives the exact `lists '123' in use. A preset's name must be ...` message above.

### V8 — Blocking coverage/evidence gap: extract rollback and incomplete-rollback behavior are not tested, despite gate evidence claiming rollback tests (acceptance 3, 8; proof test plan extract item 3)

- **Contract**: `product.md` acceptance criterion 3 (`preset extract ... rollback`); `proof.md` extract test plan (“failure injection at each write restores original tree/bytes/modes; incomplete rollback keeps new copies and reports `preset_extract_incomplete`”); `proof.md` I14-CMD gate says “extract/rollback paths and tests”.
- **Observed**: `test/i14.rs` has 23 tests and none reference `preset_extract_failed`, `preset_extract_incomplete`, rollback, or failure injection (grep across `test/` finds none). `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md` coverage map lists extract moved settings/schema/active changes/collisions but not rollback, while `proof.md:9` claims rollback tests.
- **Independent manual checks performed**: forcing config write failure (read-only config) and active-change metadata write failure (read-only `.openspec.yaml`) both returned `preset_extract_failed` and restored the original tree/config/metadata in my isolated probes. I did **not** verify the incomplete-rollback (`preset_extract_incomplete`, kept copies) branch or “failure injection at each write” systematically; there is no automated regression protection. Add failure-injection tests for each plan step and the incomplete-undo path (or correct the gate evidence and contract if the branch is not required).

## Non-blocking findings / observations

- **N1 — Strict preset `operations` unknown-field literal differs from 2.4.1**: `src/compat/presets.rs:823-826` reports `Unknown field(s) in 'operations.<op>': <fields>` without the upstream suffix `. Supported fields: guidance`. Strict mode still fails correctly; exact literal differs.
- **N2 — Non-string YAML keys can bypass strict unknown-key checks**: `src/compat/presets.rs` uses `filter_map(yaml::scalar_str)` for link unknown keys (`~505-516`), preset unsupported fields (`~967-975`), and `parse_preset_settings` operation keys; a numeric/non-string unknown key is silently ignored rather than failing `preset_link_invalid`/`preset_invalid`. No test covers this.
- **N3 — Malformed-YAML `presets` detection regex is looser than upstream**: `src/compat/presets.rs:393-399` allows leading indentation and mismatched quotes (`\s*(['"]?)presets['"]?`), while upstream requires a top-level matching-quote key. Edge behavior only for malformed YAML.
- **N4 — Plain-file `.local` bind failure message is generic rather than raw I/O**: `src/compat/store/bind.rs:309-312` reports `store_error` with `Could not write the store checkout binding.` (no fix, original preserved as tested). `project.md` pinned table line 283 describes `store_error` as a raw message. Behavior/code/preservation match; literal differs.
- **N5 — `validate --changes` preset failure issue path differs from oracle**: `src/compat/validate_cmd.rs:465-479` reports `path: "preset"` for a preset failure item; upstream bulk catch reports `path: "file"` with the same message. Contract only requires the item/command to fail, so non-blocking.
- **N6 — `update.asks` predicate uses `is_dir` while the actual interactive prompt seam counts `exists` (`movable_skill_count`, `legacy.rs:305-309`)**: `src/compat/integrations/update.rs:117-122` implements the contract's literal “skill directory” wording, but a non-directory file at `.windsurf/skills/<catalog-skill>` would make an interactive non-force update prompt while dry-run reports `asks:false`. Consider aligning seam/literal if this edge matters.
- **N7 — Workflow-template reconciliation**: `current-commands.json` was deterministically regenerated (all 12 workflows/tool changed as expected) and `schemas/` is unchanged, but the raw changed workflow templates named in `product.md` line 26/`proof.md` line 50 (`explore`, `project-root`, `router`, new `project-config`) are not separately captured in the asset tree or explicitly reconciled in `implementation-evidence.md`; only their generated command output is captured. Record that mapping in evidence.
- **N8 — Pre-existing-looking output detail not changed by I14**: `status` with no active changes omits the 2.4.1 oracle's `message: "No active changes."` JSON field (existing compression shape); noted as an observation, not counted as an I14 deviation since it appears inherited and is not pinned in the I14 contract.

## Coverage / proof-plan observations (non-blocking beyond V8)

`test/i14.rs` exercises the main paths, but many proof-plan cells have no dedicated automated test in the reviewed suites (manual/implementation inspection only): exhaustive link matrix (64-hex sha, credential/URL grammar variants, Windows absolute paths, malformed YAML with quoted `presets`, non-string/unknown keys, alias cases); templates-directory escaping symlink (preset-file/schema-dir links are tested); `preset add` CRLF/comment/block-`use` edge, multi-name/duplicate-argument output details; `preset update` trailing-slash normalization; extract user schema copy/keep, broken-existing-preset blocking, invalid project settings/lifecycle/schema precedence, relative/CRLF config, and incomplete rollback; `validate --changes` item failure, `show` root/binding on spec success, `view` preset progress (list progress is tested); store pointer init valid-map/no-binding and valid-map lifecycle detection; bind symlink project/checkout canonicalization, nested-Git mismatch, file target, concurrent binds, unsafe binding-file symlink, unbind unreadable-binding `path:null` and config-changed flows, `--store` unhealthy-enclosing stop; update `asks` edited legacy/home prompt cases, human rendering unchanged, non-dry-run prompt unchanged, process/network sentinels. Some may be covered indirectly by existing suites; none of these gaps substitutes for V1–V7.

## Unverified limits / not rerun independently

- Full differential harness: not rerun; implementation evidence records preflight passed but full run timed out after 120 s (not a pass).
- Acceptance merge simulation: not independently rerun; tooling unit tests/`scripts/verify.sh` passed pre-acceptance and implementation evidence records a temporary-copy simulation. The full three-family generated-matrix post-acceptance check remains for acceptance consolidation.
- Native Windows/macOS runtime, junction/symlink edge behavior and CI: not executed locally; Windows-target compile/clippy passed only as compile evidence; `I14-CI`, `I14-VERIFY`, `I14-REVIEW`, `I14-ACCEPT` remain pending in the run record.
- No host/model trials, semantic compliance, network-backed preset retrieval or 2.5.x/2.6.x behavior is claimed or verified.

## PDSA summary and lesson candidate

- **Plan**: verify the integrated I14 source snapshot against product R1–R15/project pinned diagnostics/proof test plan; rerun gates and probe contract edge cases against the pinned 2.4.1 oracle.
- **Do**: ran fmt, Linux/Windows-target clippy/check, full `cargo test --locked`, strict parity, `scripts/verify.sh`, deterministic capture/registry checks, inventory scans, and focused isolated CLI probes (links, add/extract, extract rollback, dedicated store/banner, root JSON, new-change `skip_specs`, update asks, bind/unbind).
- **Study**: all existing suites/structural gates pass, but edge probes against the contract/oracle found 7 concrete implementation deviations (V1–V7) plus test/evidence gaps (V8) that the 23 I14 tests do not catch. Two manual extract rollback failure points restored the tree correctly, but incomplete rollback is unverified and untested.
- **Act**: no source edits made (read-only role); report fixes needed to implementer/orchestrator and rerun affected checks after correction.

**Lesson candidate (English, for orchestrator to record)**: Context: contract implementation with exact 2.4.1 literals and edge semantics; Evidence: all 721 tests/verify.sh passed while oracle probes exposed URL-grammar acceptance, `presets: []` edit rejection, extract context over-validation, `./specs/` `skip_specs` misclassification, missing preset-command banners and null root JSON fields; Cause (high confidence): tests exercised happy-path shapes and did not derive negative/edge cases directly from the pinned upstream parser/edit/output code; Correction/result: fixed findings pending implementer; Prevention: for compatibility increments, add table-driven tests generated from the oracle's parser/normalization branches and edge fixtures (empty flow collections, normalized paths, omitted optional JSON fields, stderr banners) before claiming a gate pass; Limits: oracle probes ran against a local deterministic 2.4.1 build; no host/model trials or full differential harness.
