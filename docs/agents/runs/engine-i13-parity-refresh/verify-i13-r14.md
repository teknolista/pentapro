# I13 independent verification — round 14 (`i13-verify-14`)

- Invocation `i13-verify-14`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **28**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates the gate.
- Snapshot recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks and again after writing this report:
  - `all` `cd9e958e9400dfb440a49f025a5c5212d815e339eb192a02da10473645a2fd47`
  - `source` `d077d624c7f6c3d62e5d2c0dab832d3d786589511889afb9ff2ccd5a8a5cd4f6`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64, 4 CPUs; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran offline (`CARGO_NET_OFFLINE=true`).
  Probes, logs and the acceptance copy are under `/tmp/opencode/i13-r14/`.
- Host/model metadata: observed session `ses_d8b31e367ffeEqwQtED3WLIya2`, equal
  to the `i13-verify-14` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash`
  (`deepseek-v4.1-flash`). The packet did not state a requested model/effort
  variant; token and latency usage are unavailable and remain unknown rather
  than inferred.
- **Verdict: FAIL — one blocking residual** plus non-blocking observations.
  The dispatched correction is real and effective for tagged mapping roots,
  tagged lifecycle values, tagged actions/triggers and tagged nested keys, and
  every listed gate passes. However, duplicate counting still reads the root
  with `as_mapping()` instead of `mapping_node()`. When a tagged root contains
  a plain and a tagged `lifecycle:` key, Saphyr accepts both keys as distinct
  and the tagged root exposes no `as_mapping()`, so `validate --all` and
  `lifecycle actions` silently accept a repeated top-level key that upstream
  `yaml` rejects.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the
Git index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r14/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the round-13 correction:

- `yaml::mapping_node` / `yaml::sequence_node` unwrap `YamlOwned::Tagged`;
  `yaml::scalar_str` is tag-aware and `yaml::get` compares keys through it.
- Document/config roots use `mapping_node` in `parse_config`, `read_lifecycle`,
  `pointer_repo_lifecycle_issue` and `root::read_store_pointer`; `parse_lifecycle`
  uses it for the lifecycle value, actions and triggers; `view` config reads use
  it; nested keys use `scalar_str`.
- I read the round-13 report, implementation evidence, run record, contract
  (`product.md` I13-R1/I13-R3/I13-R6/I13-R7/I13-R9/I13-R10/I13-R12/I13-R15;
  `project.md` resolution rules), the affected source (`src/compat/yaml.rs`,
  `src/compat/project_config.rs`, `src/compat/root.rs`, `src/compat/view.rs`,
  `src/compat/lifecycle_cmd.rs`, `src/compat/instructions_cmd.rs`), and
  `test/i13.rs` / `test/parity.rs`.
- I re-ran the full requested gate set, reproduced the dispatched forms, then
  combined the new tag positions with the prior duplicate and pointer scenarios:
  tagged root × plain/tagged duplicate key, tagged root × pointer-only,
  tagged root × tagged value × tagged actions/triggers, tag handles, anchors,
  BOM/directives, flow/comment/explicit/broken-alias forms, dangling symlink,
  the temporary-copy acceptance transition and the
  43/15/79/192/197/363 invariants.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**;
no `#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. New cases cover tagged root, tagged value,
tagged actions/triggers and existing tagged-key mixed duplicates. There is **no**
committed case for a tagged root combined with a mixed tagged/plain duplicate
key (the duplicate case at `test/i13.rs:894` uses an untagged root; the tagged
root cases at `:652-655` and `:1558-1561` have one lifecycle key only).
`src/compat/project_config.rs`, `test/i13.rs`, `test/parity.rs` and the other I13
working-tree files remain untracked or modified, not commits.

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout remains absent (N5).

## Blocking finding

### R14-B1. `parsed_lifecycle_count` still uses `as_mapping()` on the root, so a tagged root with a mixed tagged/plain duplicate `lifecycle:` key is silently accepted

- Severity: **P2**, blocking (same silent-failure class as R12-B1/R13-B1, but
  now limited to duplicate counting).
- Cause and location: `src/compat/project_config.rs:731-748` `parsed_lifecycle_count`
  calls `document.root().as_mapping()` at `:736`. Saphyr returns `None` for
  `YamlOwned::Tagged`, so a tagged root yields semantic count `0`. When both
  `lifecycle:` keys are plain (or identically tagged), Saphyr's loader itself
  rejects the duplicate and the `lifecycle_ranges` fallback sees two keys. When
  one key is tagged (`!local lifecycle`) and the other plain (or differently
  tagged), Saphyr compares the key nodes as distinct, parses successfully, and
  the fallback is never consulted; the count stays `0`.
- Contract: product `I13-R6` requires repeated top-level `lifecycle:` keys to be
  rejected; round 13's `R13-B1` explicitly named a tagged root combined with a
  mixed duplicate, and the round-14 dispatch states that mixed tagged/plain
  duplicates were corrected. Upstream `yaml` `parseDocument` (checked locally
  with 2.9.1) reports `Map keys must be unique` for the same document, and
  `topLevelLifecyclePairs` sees two scalar keys whose value is `lifecycle`.
- Actual evidence (fixtures and transcript under `/tmp/opencode/i13-r14/`,
  `probes.sh`, `logs/residual.log`; regular root with a valid change):
  1. **Tagged root, plain + tagged key**:
     `--- !local\nschema: spec-driven\nlifecycle: null\n!local lifecycle: null\n`
     - `compat openspec validate --all --json` → exit **0**, lifecycle item
       `valid: true`, no issues.
     - `compat openspec lifecycle actions --json` → exit **0**, `hooks: []`,
       no status error.
  2. **Control, untagged root with the same keys** →
     `validate --all` exit **1** and `lifecycle actions` exit **1**, both
     “Duplicate top-level 'lifecycle' key…”.
  3. **Control, tagged root with two plain keys or two identically tagged
     keys** → exit **1** duplicate error (loader error plus scanner fallback),
     proving the residual is specifically the parsed root accessor.
  4. A tagged root with a single `lifecycle:` key remains correct
     (`validate --all` exit 0, `lifecycle actions` exit 0), so ordinary tagged
     documents are unaffected.
- Why the committed tests do not catch it: no test combines a tagged root with
  a duplicate `lifecycle:` key. The tagged-root tests have one lifecycle key;
  the mixed tagged/plain duplicate test at `test/i13.rs:894` has an untagged
  root, where `as_mapping()` succeeds and `scalar_str` counts both keys.
- Impact: an invalid repeated top-level key is silently accepted on the config
  paths that require rejection (`validate --all`, `lifecycle actions`; an
  applicable create/apply read would report no `lifecycleError`). The run is
  not ready for developer acceptance while this spelling is accepted.
- Correction: change `parsed_lifecycle_count` to use
  `yaml::mapping_node(document.root())` (one line at
  `src/compat/project_config.rs:734-736`), and preferably the forgiving-branch
  lookup at `:1249-1252` as well. Add committed regression tests for
  `--- !local` plus `lifecycle: null` and `!local lifecycle: null` (with untagged
  and both-plain controls), asserting `validate --changes/--specs` stay green
  and `validate --all`/`lifecycle actions` reject the duplicate. Re-run fmt,
  Linux clippy, Windows check+clippy, the full suite, strict parity and this
  probe matrix.

## Dispatched round-13 correction results (executed now)

| Item | Result |
| --- | --- |
| Pointer-only tagged root `--- !<tag:yaml.org,2002:map>` | **Pass**: `lifecycle actions --store`, `validate --all`, `instructions create`, `instructions apply` all report “only points at store 'team'”; `validate` lifecycle `valid:false` |
| Pointer-only tagged root `--- !local` | **Pass**: same pointer error on actions/validate/create/apply |
| Pointer-only tagged root, no `--store` | **Pass**: root follows `store: team` and then reports the pointer error |
| Pointer-only tagged lifecycle value (`lifecycle: !local`, `!<…:map>`) | **Pass**: pointer error, not “must be a mapping” |
| Pointer-only tagged actions (`actions: !local`) | **Pass**: pointer error |
| Regular tagged root (verbatim, local, flow, anchor-before/after, local tag handle, BOM+directive) | **Pass**: action `a` resolves, `validate --all` lifecycle `valid:true` |
| Regular tagged lifecycle value (`!local`, `!<…:map>`) | **Pass**: action `a` resolves |
| Regular tagged actions/triggers, nested action value, nested trigger item | **Pass**: action `a` resolves, validation valid |
| Tagged root + two plain keys / two identically tagged keys | **Pass**: duplicate rejected |
| Tagged root + plain and tagged key (R14-B1) | **Fail**: duplicate silently accepted |
| Untagged root mixed tagged/plain duplicates (prior correction) | **Pass**: changes/specs green, all/actions duplicate error |

Probe matrix: **66 checks, 65 PASS, 1 FAIL** (two failing assertions); the only
failures are the R14-B1 duplicate assertions (`logs/probes-results.tsv`,
`logs/probes.log`).

## Prior forms and adjacent probes (executed now)

All of the following passed on the current binary:

- Pointer and regular roots: anchored key, explicit key, explicit anchored key,
  flow key with comment, BOM flow/block, `%YAML` directive, BOM+directive,
  double BOM, directive+comment, explicit tight/double-quoted/escaped key,
  escaped flow block/unicode key, single-quoted key, document-start block,
  indented flow, broken alias (block/flow), `%TAG` handle, tag+anchor.
- Dangling `--code-workspace` symlink refused with exit 1 and “symbolic link”,
  outside target not created; happy path writes the workspace file.
- Tagged-root duplicate controls above; tagged root with one lifecycle key.

## Acceptance simulation and invariants

Temporary copy `/tmp/opencode/i13-r14/accept` (HEAD `fb50024…`, working tree
copied without `target/`):

- `merge_parity_overlay.py` merged **363 rows** (290 base + 73 overlay) into
  2.3.0 / `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e` /
  `ae3d32b8…`; overlay removed; 2.2.0 snapshot unchanged
  (`c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`).
- `capability_matrix.py` regenerated `capability-matrix.md` and
  `release-notes-draft.md` byte-identically (`c539c2f5…`, `4c024c73…`);
  `--check` exit 0.
- Strict parity on the merged copy with a fresh `CARGO_TARGET_DIR`: **5 passed**.
- `scripts/verify.sh` on the merged copy: exit **0**; Python 234 (skipped=2),
  14, 26, 15; Node 27 and 4.
- Independent counts/hashes: I13 matrix **43** behavior rows; I13 requirements
  **15**; baseline **79** surfaces with SHA-256 `4c5525ac…`; 2.2.0 snapshot
  **192** surfaces with SHA-256 `c58d3c5e…`; current registry **197** flattened
  surfaces with SHA-256 `ae3d32b8…`; base **290** + overlay **73** = **363**.
  This is a temporary-copy simulation, not a commit, push, merge, release or
  deployment.

## Commands and gates actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after this report |
| 2 | `cargo fmt --all --check` | exit 0, no output |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings` | exit 0 (`logs/clippy-linux.log`) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`logs/check-win.log`) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 (`logs/clippy-win.log`) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`logs/test-all.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`logs/parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit **0**; 805 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`logs/verify.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`logs/py-trio.log`) |
| 10 | `/tmp/opencode/i13-r14/probes.sh` | exit 2; **66 checks, 65 PASS, 1 FAIL** with two failing assertions (R14-B1 only) (`logs/probes.log`, `logs/probes-results.tsv`) |
| 11 | Residual/control transcript (`logs/residual.log`) | Confirms tagged-root mixed duplicate is accepted while untagged and both-plain/both-tagged controls reject |
| 12 | Temporary-copy acceptance simulation | merge 363, overlay removed, snapshot unchanged, matrix/release notes byte-identical, `--check` exit 0, strict parity 5, `verify.sh` exit 0 (`logs/accept-*.log`, `logs/accept-pre.sha`, `logs/accept-post.sha`) |
| 13 | Independent invariants | 43 / 15 / 79 / 192 / 197 / 363 as recorded above |
| 14 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version **28**, state `VERIFY`, snapshot `cd9e958e…` |
| 15 | `git diff --cached --name-only`, `git rev-parse HEAD`, `git status --porcelain` | index empty; HEAD unchanged; only the report path is added by this verification |
| 16 | `python3 scripts/validate_collection.py` and `git diff --check` after writing this report | exit 0; 806 Markdown files (this report included), 2512 local links/anchors, 27 version checks, 0 issues; whitespace clean (`logs/validate-after-report.log`) |

## Criterion coverage

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only repo with `lifecycle:` errors on lifecycle/create/apply | **Pass** for tagged root and tagged value/actions forms |
| I13-R6 strict lifecycle parsing; repeated top-level `lifecycle:` rejected | **Gap (R14-B1)** for a tagged root with a mixed tagged/plain duplicate key |
| I13-R7 `lifecycle actions` on a valid tagged root resolves trigger order | **Pass**; the duplicate case is the R14-B1 gap |
| I13-R9 create/apply pointer lifecycleError | **Pass** with a Store change present; no Store lifecycle leaked |
| I13-R10 `validate --all` lifecycle finding/exit | **Pass** for valid/invalid/pointer tagged roots; **Gap** for the mixed duplicate |
| I13-R15 generic artifact reads do not report lifecycle | Inherited from earlier rounds; not changed by this correction |
| I13-R12 acceptance invariants and byte-identical generation | **Pass** in the temporary copy |
| I13-R3/R4/R5 context/rules/references and I13-R11 assets | Inherited; full suite green; no oracle re-derivation |
| I13-R13 offline/no-network and I13-R14 behavior preservation | Full suite and verify pass; no new runtime dependency observed in this round |

## Non-blocking observations

- **N1. Forgiving fallback still uses `as_mapping()`** at
  `src/compat/project_config.rs:1249-1252`. It is reached only after the strict
  parse fails; a tagged-root pointer config with duplicate plain keys reports
  the duplicate lifecycle error rather than the pointer error (both non-zero,
  no silent success). Using `mapping_node` there too would make the fallback
  consistent.
- **N2. Saphyr duplicate-key semantics differ from upstream `yaml`** for keys
  that differ only by tag; the mixed tagged/plain key document parses here but
  upstream reports `Map keys must be unique`. This is broader than lifecycle
  duplicate counting and is the reason the scanner fallback cannot catch
  R14-B1.
- **N3. Remaining `as_mapping()` on non-lifecycle roots**: `src/compat/view.rs:1061`
  parses a schema root and `:894/:1087/:1178` read inner mappings; these are not
  the OpenSpec project-config lifecycle source of truth and were unchanged.
- **N4. Native Windows execution and hosted CI remain unavailable.** Windows was
  verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N5. Oracle/differential/asset re-derivation remains unavailable** (recorded
  local oracle checkout absent); inherited evidence is unchanged.
- **N6. Record consistency**: `change.md:3` still says verifier round 8,
  `process.md` T10a/T10b are unchecked, and `run.json` still points
  `i13-t10-verify` at `verify-i13-r13.md`; these are orchestrator record updates.
- **N7. Acceptance simulation is a temporary copy**, not a commit, push, merge,
  release or deployment.
- **N8. The dispatched “mixed tagged/plain duplicates” claim is true only for an
  untagged root**; the tagged-root combination is the R14-B1 gap.

## PDSA

- **Plan**: re-verify the tag-unwrapping mapping/sequence correction against
  I13-R1/I13-R6/I13-R7/I13-R10, then probe orthogonal combinations (tagged root ×
  tagged key × duplicates × pointer-only) that the committed tests do not cover.
- **Do**: ran fmt, Linux clippy, Windows check+clippy, the full suite, strict
  parity, `scripts/verify.sh`, the Python trio, 67 behavior probes, residual
  controls, and a fresh temporary-copy acceptance/invariant simulation.
- **Study**: every dispatched gate and all dispatched tagged-root/value/actions
  reproductions pass; the acceptance hashes match the previous round. The
  orthogonal combination exposed one untested root accessor used only for
  duplicate counting.
- **Act**: no source/test edit (read-only verifier role); this report records the
  one-line corrective action, the missing regression test and the rerun scope.

### Lesson candidate (for the orchestrator; persistence pending)

- Context: a parser-level fix that unwraps YAML tags was applied to semantic
  traversals but not to the duplicate-count helper, and the committed tests
  varied tags and duplicates independently rather than together.
- Evidence: tagged root + mixed `lifecycle:`/`!local lifecycle:` keys return
  exit 0 with `valid:true` and `hooks:[]`; untagged, both-plain and
  both-identically-tagged controls reject the duplicate; upstream `yaml`
  reports non-unique map keys for all of them.
- Cause confidence: high (direct source inspection at
  `project_config.rs:736` plus executed controls).
- Correction/result: use `yaml::mapping_node(document.root())` in
  `parsed_lifecycle_count` and add a tagged-root mixed-duplicate regression;
  expect the two probe failures to become pass.
- Prevention: when a review fixes a representation class (tags), enumerate
  every helper touching that representation and add at least one cross-product
  fixture (new representation × prior edge case), not only one factor at a time.
- Limits: this is an inference from this repository and the pinned upstream
  parser; it is not evidence about unrelated YAML consumers or native Windows
  runtime behavior.

## Outcome

The dispatched correction is effective for tagged mapping roots, tagged values,
tagged actions/triggers and tagged nested keys; all requested gates,
reproductions, prior forms, the acceptance transition and the 43/15/79/192
invariants pass. The round is **not accepted** because `I13-R6` still silently
accepts a repeated top-level `lifecycle:` key when a tagged root combines a
plain key with a tagged key. Developer acceptance remains pending and belongs to
the developer.
