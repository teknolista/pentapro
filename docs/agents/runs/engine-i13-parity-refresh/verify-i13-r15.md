# I13 independent verification — round 15 (`i13-verify-15`)

- Invocation `i13-verify-15`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **29**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates the gate.
- Snapshot recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks and again after writing this report:
  - `all` `d95d4f7b1c568cd81c832c7481b1558dd6453590d28f8bb7efed339b2b84bd53`
  - `source` `888378d70073a723844f8a1699cc6dc024a01ec79b6533bba48d90760b59203a`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64, 4 CPUs; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran offline (`CARGO_NET_OFFLINE=true`).
  Probes, logs and the acceptance copy are under `/tmp/opencode/i13-r15/`.
- Host/model metadata: observed session `ses_d8b1c46f6ffemLYqyCD0JSDdvI`, equal
  to the `i13-verify-15` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash`
  (`deepseek-v4.1-flash`). The packet did not state a requested model/effort
  variant; token and latency usage are unavailable and remain unknown rather
  than inferred.
- **Verdict: PASS WITH NOTES — no blocking findings.** The round-14 residual
  (R14-B1) is fixed: `parsed_lifecycle_count` and the forgiving pointer fallback
  use `yaml::mapping_node`, the schema root accessor is aligned, and a tagged
  root with mixed tagged/plain duplicate `lifecycle:` keys is now rejected by
  `validate --all` and `lifecycle actions` while `validate --changes/--specs`
  stay green. Every requested gate and probe passes. The notes are test-evidence
  and inherited-availability observations only.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the
Git index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r15/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the round-14 correction:

- `parsed_lifecycle_count` uses `yaml::mapping_node(document.root())` and counts
  keys through `yaml::scalar_str` (`src/compat/project_config.rs:731-746`); the
  forgiving pointer fallback uses `mapping_node` at `:1248`; `parse_schema` uses
  `mapping_node(document.root())` at `src/compat/view.rs:1059`.
- Committed regression coverage: pointer-only list includes
  `--- !local\nlifecycle: null\n!local lifecycle: null\nstore: team\n`
  (`test/i13.rs:656`); the config test includes the regular tagged-root mixed
  duplicate (`test/i13.rs:909`), with untagged (`:895`) and both-plain/both-tagged
  controls, asserting `validate --changes/--specs` green and `validate --all`
  duplicate rejection.
- I read the round-14 report, implementation evidence, run record, contract
  (`product.md` I13-R1/I13-R6/I13-R7/I13-R9/I13-R10/I13-R12; `project.md`
  resolution rules), the affected source (`src/compat/yaml.rs`,
  `src/compat/project_config.rs`, `src/compat/view.rs`, `src/compat/root.rs`,
  `src/compat/lifecycle_cmd.rs`) and `test/i13.rs` / `test/parity.rs`.
- I re-ran the full requested gate set, reproduced the dispatched mixed
  duplicate in regular and pointer roots, then combined tagged roots with
  distinct tag/plain keys, schema roots, the forgiving fallback, prior
  anchored/explicit/BOM/directive/flow/comment/escaped/broken-alias forms, a
  dangling symlink and the temporary-copy acceptance transition.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**;
no `#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. The I13 working-tree files remain untracked
or modified, not committed.

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout remains absent.

## Dispatched round-14 correction results (executed now)

| Item | Result |
| --- | --- |
| `parsed_lifecycle_count` tag-aware root accessor | **Pass**: source inspection plus probes; tagged root mixed duplicate counted as 2 |
| Forgiving pointer fallback `mapping_node` | **Pass**: broken-alias and duplicate-plain tagged-root pointer configs report the pointer error, exit 1 |
| Tagged-root mixed duplicate, regular root | **Pass**: `validate --all` exit 1 “Duplicate top-level 'lifecycle' key…”; `validate --changes/--specs` exit 0; `lifecycle actions` exit 1 same duplicate message |
| Tagged-root mixed duplicate, pointer root | **Pass**: `lifecycle actions --store team` and `validate --all --store team` exit 1 (pointer-only error), lifecycle `valid:false` |
| Schema root accessor | **Pass**: a custom schema with `--- !local` root resolves `instructions create --change demo` identically to the plain-root control (exit 0, `artifactId=create`) |
| Tagged root single lifecycle (control) | **Pass**: `validate --all` exit 0, lifecycle `valid:true`; action `a` resolves |
| Tagged lifecycle value / actions / triggers | **Pass**: action `a` resolves, validation valid |
| Two different tags on duplicate keys | **Pass**: `!local lifecycle` + `!<tag:yaml.org,2002:str> lifecycle` on a tagged root rejected by both entry points |
| Plain + verbatim-tag duplicate on a tagged root | **Pass**: rejected by both entry points |
| Quoted plain duplicate on a tagged root | **Pass**: rejected by both entry points |
| Untagged mixed tagged/plain duplicate (prior correction) | **Pass**: changes/specs green, all/actions duplicate error |

Probe matrix: **53 checks, 53 PASS, 0 FAIL**
(`/tmp/opencode/i13-r15/logs/probes-results.tsv`, `logs/probes.log`), plus
7 additional spot checks (3 mixed-tag duplicate variants, 2 schema roots,
2 forgiving-fallback pointer forms), all passing.

## Prior forms and adjacent probes (executed now)

All of the following passed on the current binary:

- Pointer and regular roots: anchored key, explicit key, explicit anchored key,
  flow key with comment, BOM flow/block, `%YAML` directive, BOM+directive,
  double BOM, directive+comment, explicit tight/double-quoted/escaped key,
  escaped flow block/unicode key, single-quoted key, document-start block,
  indented flow, broken alias (block/flow), `%TAG` handle, tag+anchor.
- Dangling `--code-workspace` symlink refused with exit 1 and “symbolic link”,
  outside target not created; happy path writes the workspace file.
- Tagged-root mixed duplicates: plain+local, plain+verbatim, two distinct tags,
  quoted plain, exact dispatch string; all rejected on regular and pointer
  roots. Untagged and both-plain/both-identically-tagged controls reject too.
- Tagged root with one lifecycle key, tagged value/actions/triggers and a
  tagged custom-schema root remain accepted.

## Acceptance simulation and invariants

Temporary copy `/tmp/opencode/i13-r15/accept` (HEAD `fb50024…`, working tree
copied without `target/`; the copy retains the source `.git` so the committed
artifact ancestor check runs):

- `merge_parity_overlay.py` merged **363 rows** (290 base + 73 overlay) into
  2.3.0 / `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`; overlay removed; 2.2.0
  snapshot unchanged
  (`c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`).
- `capability_matrix.py` regenerated `capability-matrix.md` and
  `release-notes-draft.md` byte-identically (`c539c2f5…`, `4c024c73…`);
  `--check` exit 0.
- Strict parity on the merged copy with a fresh `CARGO_TARGET_DIR`: **5 passed**.
- `scripts/verify.sh` on the merged copy: exit **0**; Python 234 (skipped=2),
  14, 26, 15; Node 27 and 4; 806 Markdown files, 2512 links/anchors, 66
  inventory files, 20 evaluation cases.
- Independent invariants: I13 matrix **43** behavior rows; I13 requirements
  **15**; baseline **79** surfaces with SHA-256 `4c5525ac…`; 2.2.0 snapshot
  **192** surfaces with SHA-256 `c58d3c5e…`; current registry **197** flattened
  surfaces; base **290** + overlay **73** = **363**. This is a temporary-copy
  simulation, not a commit, push, merge, release or deployment.

## Commands and gates actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after this report |
| 2 | `cargo fmt --all --check` | exit 0, no output (`logs/fmt.log`) |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings` | exit 0 (`logs/clippy-linux.log`) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`logs/check-win.log`) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 (`logs/clippy-win.log`) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`logs/test-all.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`logs/parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit **0**; 806 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`logs/verify.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`logs/py-trio.log`) |
| 10 | `/tmp/opencode/i13-r15/probes.sh` | exit 0; **53 checks, 53 PASS, 0 FAIL** (`logs/probes.log`, `logs/probes-results.tsv`) |
| 11 | Focused residual/control transcript | regular+pointer mixed duplicates exit 1 on validate/actions; untagged control exit 1; tagged-root single lifecycle exit 0 (`logs/x1.json`–`x4.json`, `logs/schema-*.json`, `logs/fallback-*.json`) |
| 12 | Temporary-copy acceptance simulation | merge 363, overlay removed, snapshot unchanged, matrix/release notes byte-identical, `--check` exit 0, strict parity 5, `verify.sh` exit 0 (`logs/accept-*.log`) |
| 13 | Independent invariants | 43 / 15 / 79 / 192 / 197 / 363 as recorded above |
| 14 | `git diff --cached --name-only`, `git rev-parse HEAD`, `git status --porcelain` | index empty; HEAD unchanged; only this report adds to the run-record directory |
| 15 | `python3 scripts/validate_collection.py` and `git diff --check` after writing this report | exit 0; links/anchors and whitespace clean (`logs/validate-after-report.log`, `logs/diff-check.log`) |

## Criterion coverage

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only repo with `lifecycle:` errors on lifecycle/create/apply | **Pass** for tagged root, tagged value/actions and mixed-duplicate pointer forms |
| I13-R6 strict lifecycle parsing; repeated top-level `lifecycle:` rejected | **Pass** for mixed tagged/plain, two-tag, quoted and plain duplicates on tagged and untagged roots |
| I13-R7 `lifecycle actions` on a valid tagged root resolves trigger order | **Pass**; tagged-root single lifecycle and tagged value/actions/triggers |
| I13-R9 create/apply pointer lifecycleError | **Pass** with a Store change present; no Store lifecycle leaked |
| I13-R10 `validate --all` lifecycle finding/exit | **Pass** for valid/invalid/pointer/mixed-duplicate tagged roots |
| I13-R15 generic artifact reads do not report lifecycle | Inherited from earlier rounds; unchanged by this correction |
| I13-R12 acceptance invariants and byte-identical generation | **Pass** in the temporary copy |
| I13-R3/R4/R5 context/rules/references and I13-R11 assets | Inherited; full suite green; no oracle re-derivation |
| I13-R13 offline/no-network and I13-R14 behavior preservation | Full suite and verify pass; no new runtime dependency observed in this round |

## Non-blocking observations

- **N1. Test-evidence breadth, not behavior.** The committed regular tagged-root
  mixed-duplicate case (`test/i13.rs:909`) asserts `validate --all` rejection and
  keeps `--changes/--specs` green, while `lifecycle actions` for that exact
  regular case is covered only indirectly (plain duplicate at `:481` and pointer
  tagged-root at `:656`). The shared helper was probed directly and rejects on
  both entry points; adding one `lifecycle actions` assertion to the regular
  tagged-root case would make the cross-product explicit.
- **N2. Inner mapping accessors remain `as_mapping()`** at
  `src/compat/view.rs:894/1085/1176` (metadata initiative/apply/nested
  structures). These are not the OpenSpec project-config lifecycle source of
  truth, were unchanged this round, and are inherited from round 14 N3.
- **N3. Native Windows execution and hosted CI remain unavailable.** Windows was
  verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N4. Oracle/differential/asset re-derivation remains unavailable** (recorded
  local oracle checkout absent); inherited evidence is unchanged.
- **N5. Record consistency updates are orchestrator-owned**: `change.md` round
  reference, `process.md` T10 boxes and the `run.json` verify gate/evidence
  pointer; the gate stays `pending` with this report until the orchestrator acts.
- **N6. Acceptance simulation is a temporary copy**, not a commit, push, merge,
  release or deployment.

## PDSA

- **Plan**: re-verify the three dispatched corrections (duplicate-count root
  accessor, forgiving fallback, schema root) against I13-R1/I13-R6/I13-R7/
  I13-R10, reproduce the exact round-14 failure, then probe cross-products
  (tagged root × mixed/duplicate key × every entry point) and prior edge forms.
- **Do**: ran fmt, Linux clippy, Windows check+clippy, the full suite, strict
  parity, `scripts/verify.sh`, the Python trio, 53 behavior probes plus 7 spot
  checks, and a fresh temporary-copy acceptance/invariant simulation.
- **Study**: every dispatched gate passes; the round-14 failure is now a pass on
  both regular and pointer roots; tagged value/actions/triggers and the tagged
  schema root still resolve; acceptance hashes match the committed artifacts.
  The only gap found is test-evidence breadth for one entry point on the regular
  cross-product, not a behavioral defect.
- **Act**: no source/test edit (read-only verifier role); this report records the
  recommended one-assertion test addition and the rerun scope.

### Lesson candidate (for the orchestrator; persistence pending)

- Context: a tag-aware duplicate-count helper fix was verified behaviorally, but
  the committed regression asserted only one of the two entry points that share
  that helper.
- Evidence: regular tagged-root mixed duplicate rejects on `validate --all` and
  `lifecycle actions` in executed probes; the committed test asserts only
  `validate --all`, while `lifecycle actions` is covered on the pointer form and
  on plain duplicates.
- Cause confidence: high (source inspection of the shared
  `top_level_lifecycle_count` used by both paths, plus executed probes).
- Correction/result: add one `lifecycle actions` assertion to the regular
  tagged-root mixed-duplicate case; no product change is required.
- Prevention: when a helper is shared by multiple entry points, assert the new
  cross-product case at every entry point, not only the one that exposed the
  original defect.
- Limits: this is an inference from this repository and the pinned upstream
  parser; it is not evidence about unrelated YAML consumers or native Windows
  runtime behavior.

## Outcome

All requested checks and the round-14 residual reproduction now pass: `cargo
fmt`, Linux clippy, Windows check+clippy, the 698-test suite (16 I13, 5 parity),
strict parity, `scripts/verify.sh`, the Python trio, the 53-check probe matrix,
the prior tag/BOM/directive/flow/comment/escaped/broken-alias forms, the
dangling-symlink refusal and the temporary-copy acceptance transition with the
43/15/79/192 (and 197/290/73/363) invariants. Verdict **PASS WITH NOTES**; no
blocking findings. The run is not accepted by this verifier; developer
acceptance remains pending and belongs to the developer.
