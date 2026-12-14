# I13 independent verification — `i13-verify-01`

- Invocation: `i13-verify-01`
- Run: `engine-i13-parity-refresh`
- Reviewed snapshot (corrected after dispatch): `all` `5cf0b8d23fde918b63544140d45c488174b1b916150fb4847d08243969d83983`, `source` `f392487c507e483d36d752fd36ab6058e25cc76cfcd089676714ba84c40f6364`, `change` `b9f969001c4a7e5c1fc159fdfc1604527461beb0ce62c1bf9458b7904f68c330`, HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`.
- Environment: Linux x86_64 (Mint 22.3), Rust/cargo 1.100.1, Python 3.12.6, Node v26.15.0. Oracle `/tmp/opencode/openspec-upstream` at OpenSpec 2.3.0 / `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`.
- Verdict: **FAIL — two blocking evidence/inventory findings; no runtime/functional defect was found and every executable gate passed.** Gates 1–10 and 12 are green; gate 11 (criteria/matrix evidence) and the contract-mandated generator-inventory invariant fail.

The dispatched snapshot (`all` `ea4b72…`, `source` `d96f67…`, `change` `9bf5bd…`) was superseded while the verifier was starting: `src/compat/root.rs`, `src/compat/project_config.rs`, `test/i13.rs` and `product.md` changed after the dispatch. The orchestrator supplied the corrected snapshot above; all results in this report apply to that corrected snapshot. The earlier hashes are not evidence for the current tree.

I made no repository edits. The only project file written is this report; all fixtures, logs and the acceptance copy are under `/tmp/opencode`. The Git index, product source, tests, assets, ledgers and run record were not modified. No commit, push, tag, release, deployment or merge was performed. I did not accept the run; only the developer can accept it.

## Blocking findings

### B1. The new completion-registry generator is not inventoried, and `verify.sh` does not check it

`scripts/engine/generate_completion_registry.mjs` exists and is described in
`docs/reference/factory-script-inventory.md`, but it is absent from
`docs/script-inventory-manifest.json`, and `scripts/check_script_inventory.py`
does not scan `scripts/engine/*.mjs` (`PATTERNS` covers `scripts/engine/*.py`,
`scripts/tests/*.mjs`, `plugin/opencode.mjs`, `test/fixtures/*.mjs`, etc., but
not the new generator). `python3 scripts/check_script_inventory.py` therefore
prints `OK: 65 in-scope files classified` while the generator is outside its
scope.

This contradicts the reviewed contract:

- `pentapro/changes/openspec-parity-refresh/change.md` (Scope) requires
  `docs/script-inventory-manifest.json` / `scripts/check_script_inventory.py`
  to receive the new generator entry.
- `project.md` (“Assets and parity”) says: “Add the generator to
  `docs/script-inventory-manifest.json`/the inventory check.”
- `production.md` (“Documentation after acceptance”) says: “the generator
  itself must be inventoried before `scripts/verify.sh` can pass.”

`bash scripts/verify.sh` exits 0, but the contract’s invariant is not enforced.
This is a blocking completion defect, not a runtime defect.

**Corrective action:** add a manifest entry for
`scripts/engine/generate_completion_registry.mjs` (classification `helper`,
manual build-time test status as in the reference table), extend
`scripts/check_script_inventory.py` to include `scripts/engine/*.mjs`, add a
negative/scope assertion to its tests, and rerun `scripts/verify.sh`.
Re-run the same check in the acceptance copy.

### B2. Required test evidence is missing or overstated for explicitly named acceptance criteria and matrix rows

The acceptance criteria in `product.md` (criteria 1–4) and the behavior/oracle
matrix require a config/working-set and lifecycle matrix with the named cases.
`test/i13.rs` has eight broad tests and does not exercise several required
cases, while the ledger marks the corresponding rows `implemented-pass` with
`evidence: "test:test/i13.rs"` and `human_review.reason: "Implementation
evidence: test/i13.rs"`. The named test runs, but it does not prove the row.

Concrete gaps (file/section → missing case):

- `I13-CTX-03` / criterion 1: no committed test for the 50 KiB boundary,
  over-limit context, or non-string context. The boundary/over-limit/non-string
  behavior was exercised manually by this verifier and passed.
- `I13-CTX-02`: no committed test for multi-line / Markdown / URL / special
  characters or verbatim apply/create context. Padded spaces are tested only.
- `I13-RULE-02` / criterion 1: no committed test for the union of artifacts
  across all schemas, unknown-elsewhere IDs, wrong shapes, or a mixed
  non-string list. These were exercised manually and passed.
- `I13-RULE-01`: non-matching artifact isolation, empty rule lists and schema
  guidance preservation are not asserted in the committed test.
- `I13-REF-03` / `I13-REF-04`: duplicate-ID remote fill, invalid remote,
  empty ID, and the 50 KiB `reference_index_truncated` path are not in the
  committed test. Invalid remote/empty ID and truncation were exercised
  manually and passed.
- `I13-REF-02`: the zero-spec reference-index entry and the no-members /
  no-references human messages are not asserted in the committed test. The
  zero-spec artifact reference entry (`specs:[]` + fetch) was exercised
  manually and passed.
- `I13-LIFE-01` / `I13-LIFE-02` / `I13-LIFE-03` / criterion 2: `lifecycle:
  null`, `actions: null`, `triggers: null`, digit-leading action IDs,
  trailing/repeated-hyphen rejection, missing mode, empty title/description,
  `lifecycle: []`, `custom.`/`custom..foo`, and alias bombs are not all in the
  committed matrix. Null collections, digit-leading IDs, several invalid
  shapes and custom-hook errors were exercised manually and passed; alias
  bombs were not executed.
- `I13-LIFE-07`: no committed process/PATH sentinel. The command succeeded
  with an empty `PATH` in this verifier’s probe, and the source has no new
  spawn in the compat paths, but the contract’s named sentinel evidence is not
  committed.
- `I13-CREATE-01` / criterion 3: create-with-missing-root and the create text
  form (`## Create Inputs`, `### Project Context (required instruction
  input)`) are not asserted in the committed test. Both were exercised
  manually and passed.
- `I13-INS-01` / `I13-INS-02` / criterion 4: apply/archive text literals and
  ordering, guidance sanitization with control characters, and archive
  no-spec-write are not all asserted. Apply/archive headings, guidance
  sanitization, multi-line context and archive read-only behavior were
  exercised manually and passed.

`proof.md` (I13-CONFIG/REFS/LIFE/CREATE rows) states “Passed locally —
`test/i13.rs`” without qualifying these gaps. That overstates the committed
evidence even though the runtime behavior I probed is correct.

**Corrective action:** add the missing cases to `test/i13.rs` (or another
committed test), update the ledger `evidence`/`human_review` locators and
`proof.md` honestly, and rerun `cargo test --locked`, strict parity and
`scripts/verify.sh`. If the developer chooses to waive a case, record that
waiver explicitly rather than marking it `implemented-pass` on a test that does
not exercise it.

## Non-blocking findings and observations

### N1. Post-archive baseline path is hardcoded to the active change

`test/parity.rs` uses `BASELINE_REL = "pentapro/changes/openspec-parity-refresh/nested-registry-baseline.json"`.
`contract_dir()` discovers the I13 matrix/product at the active or archived
path, but the 79-surface baseline is not resolved the same way. After the
accepted change is archived, strict parity will fail to read the baseline
unless the file is moved to a stable location or the test resolves the
active/archived change directory. This does not affect the pre-acceptance
snapshot; it is a post-acceptance maintenance gap.

**Corrective action:** resolve the baseline through `contract_dir()` or move
it to a stable proof path before archive, and add the archive-path test.

### N2. `pentapro/process/engine-roadmap.md` is stale and factually wrong

The modified I13 paragraph still says “Em especificação”, “sete rodadas …
aguarda a rodada 8” and “Nenhum código, teste ou asset foi alterado.” The
current snapshot is implemented, spec review round 8 passed, and source/tests/
assets changed. The roadmap is therefore inaccurate. Update it after the
developer decision, or correct the current status without claiming acceptance.

### N3. Windows is compile/clippy-only

`test/i13.rs` is `#![cfg(not(windows))]`. The Windows lookup/validation paths
were compiled and clippy-checked but not executed. This matches the contract’s
“unavailable, not inferred” limit; record it as unavailable rather than a
native Windows pass.

### N4. Acceptance-copy capability test skips one negative control by design

In the merged copy, `test_negative_control_missing_i13_family_is_visible`
skips because the overlay is already merged. This is intentional, but it means
the post-merge run does not re-exercise that negative control; the
pre-acceptance run does. No action needed; keep the skip reason visible.

### N5. Matrix “Planned evidence” file names are partly stale

Several rows list `test/compat.rs` as planned evidence while the actual
implemented test lives in `test/i13.rs` (e.g. CFG-01). The ledger and
human-review locators use `test/i13.rs`, so the claim is internally referable,
but the matrix table should be reconciled for traceability.

## Acceptance-criteria trace (I13-R1–R15)

| Requirement | Runtime verification | Evidence completeness |
| --- | --- | --- |
| I13-R1 resolved-root/pointer/store | PASS: pointer-only lifecycle, store authority, malformed validate, manual malformed instruction read | Committed tests cover main paths; conditionally covered |
| I13-R2 context injection/trim/limit | PASS: manual 50 KiB boundary, over-limit, non-string, multi-line, verbatim apply | `I13-CTX-03` and multi-line cases lack committed tests (B2) |
| I13-R3 rules matching/union/escaping | PASS: hostile rule, mixed list, cross-schema known key, unknown warning (manual) | `I13-RULE-02` and non-matching/empty cases lack committed tests (B2) |
| I13-R4 operation guidance | PASS: apply/archive/unknown field; manual fresh edit observed | Fresh-snapshot and rules-separation not committed (B2) |
| I13-R5 references/working set | PASS: index, context members, self/duplicate/invalid IDs, hostile paths, truncation, zero-spec (manual) | Truncation, invalid remote, empty ID, zero-spec messages lack committed tests (B2) |
| I13-R6 strict lifecycle/isolation | PASS: invalid matrix, null collections, digit-leading, custom hooks, isolation (manual where needed) | Alias bomb and several strict classes not committed (B2) |
| I13-R7 `lifecycle actions` read-only | PASS: list/`--at`/empty/exit, no writes; empty-PATH probe | No committed process sentinel (B2) |
| I13-R8 `instructions create` | PASS: no change/no write, missing root, `--schema`, `--preset`, invalid lifecycle, text (manual) | Missing-root and text not committed (B2) |
| I13-R9 apply/archive payloads | PASS: matching fields, archive no references/no writes, invalid lifecycle payload, text (manual) | Several text/read-only assertions not committed (B2) |
| I13-R10 validate config finding | PASS: invalid/valid/unconfigured/config-only/parse-error matrix | Committed and adequate |
| I13-R11 2.3.0 assets/capture/version | PASS: deterministic capture diff, manifest, 2.3.0 constants/tests, removed asset | Generator inventory gap (B1) |
| I13-R12 overlay/base/registry/parity/acceptance | PASS: base 2.2.0 + overlay 2.3.0, 192-surface snapshot, 79-surface baseline, 5 lifecycle surfaces, strict parity, merge simulation | Committed and adequate (N1 archive note) |
| I13-R13 no new dependency/network/process/global write | PASS: `Cargo.lock` unchanged, `Cargo.toml` only adds the test target, no new network/process API in the source inventory, existing I9/I12 surfaces unchanged | Source/dependency review; no dedicated automated sentinel beyond probes |
| I13-R14 compatibility/regressions | PASS: full suite, context member shape, workspace refusals, existing surfaces | Committed and adequate |
| I13-R15 generic artifact reads omit lifecycle/guidance | PASS: `test/i13.rs` valid/invalid lifecycle absence; apply presence | Committed and adequate |

All 43 matrix rows are referenced by the overlay (0 missing, 0 extra), all 15
requirements have at least one row, and the five lifecycle registry surfaces
(`lifecycle`, `lifecycle actions`, `--at`, `--json`, `--store`) are
`implemented-pass`. The gaps above are about whether the named tests prove the
row’s full claim, not about unresolved matrix references.

## Commands actually executed and results

All commands ran on the corrected snapshot. Cargo used
`CARGO_TARGET_DIR=/tmp/opencode/i13-verify-target` and
`CARGO_NET_OFFLINE=true`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo fmt --all --check` | exit 0 |
| 2 | `cargo clippy --all-targets --locked` | exit 0; no warnings |
| 3a | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 3b | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0 |
| 4 | `cargo test --locked` | exit 0; 24 test binaries, 691 passed, 0 failed |
| 5 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 6 | `bash scripts/verify.sh` | exit 0; collection, eval and helper suites pass |
| 7 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge` | exit 0; 11 tests OK |
| 8 | `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-upstream --out /tmp/opencode/verify-assets --record /tmp/opencode/verify-asset-source.json` | exit 0; 29 assets; `diff -rq` against `src/compat/integrations/assets` empty; record equals `asset-source.json` |
| 9 | `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-upstream --check` | exit 0; byte-identical |
| 10 | Temporary-copy acceptance simulation | see below |
| 11 | Ledger/registry/matrix structural checks | see below |
| 12 | Dependency/source/authority inspection | see below |

### Gate 10 — acceptance simulation

Copy `/tmp/opencode/i13-accept-verify` (no project `target/`, separate local
Git repo), then:

- `scripts/engine/merge_parity_overlay.py --base …/parity-ledger.json --overlay …/parity-ledger-i13.json --output …/parity-ledger.json`:
  exit 0; merged 363 rows; upstream 2.3.0 / `1cd87c4…`, registry
  `ae3d32b8…`.
- Removed `parity-ledger-i13.json` from the copy; preserved
  `parity-registry-2.2.0.json`.
- `capability_matrix.py` with the base ledger and both I9/I13 matrices: 363
  ledger rows, 284 matrix rows, 0 open, 0 unresolved references.
- `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge`:
  11 tests, `OK (skipped=1)`; the skip is the post-merge negative control noted
  in N4.
- `bash scripts/verify.sh`: exit 0.
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`: exit 0; 3
  passed.

The project checkout was not merged, modified or restored; the copy is
self-contained.

### Gate 11 — structural results

- `pentapro/proof/parity-registry-2.2.0.json` SHA-256
  `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`;
  parity test asserts 192 recursive surfaces.
- Base ledger: 290 rows, upstream 2.2.0 / `f1cd852f…` / snapshot hash.
- Overlay: 73 rows, owner `I13`, upstream 2.3.0 / `1cd87c4…` /
  `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`.
- Matrix: 43 rows, all 43 referenced, 0 missing/extra; 15 requirements.
- `nested-registry-baseline.json`: 79 surfaces; strict parity requires the
  uncovered registry surfaces to equal that exact baseline.
- Five lifecycle surfaces covered `implemented-pass`; overlay includes the
  `doctor#effect:reference-health` divergence and the reference-escaping
  divergence rows.
- Completion registry: no `preset` command, `store bind/unbind`,
  `instructions --preset`, or 2.4-only surface; `config profile`’s positional
  `preset` is present in the 2.3.0 oracle and is not a 2.4 claim.
- Assets: no `without-skills.md`; manifest/`OPENSPEC_TARGET_VERSION`/
  `test/version.rs` report 2.3.0.

### Gate 12 — dependency, runtime surface and authority

- `Cargo.lock` unchanged; `Cargo.toml` diff only adds the `i13` test target.
- No new network/process/unsafe API in the I13 source inventory; existing
  `git`/`std::process` surfaces are inherited from accepted I9/I12 behavior.
- Offline refusals and `context --code-workspace` refusals remain covered by
  the passing suite.
- No publication action was performed; the working tree is uncommitted.

## Manual probes executed (not committed tests)

I exercised the binary at `/tmp/opencode/i13-verify-target/debug/pentapro`
against isolated fixtures. All of these passed:

- exact 51,200-byte context accepted; 51,201 bytes ignored with
  `Context too large`; non-string context ignored with warning;
- multi-line context rendered verbatim in apply; control character in guidance
  flattened to inline text;
- mixed rules list drops the whole artifact list; cross-schema rules key does
  not warn; unknown key warns with the union;
- non-matching rules absent; empty rules omitted;
- `lifecycle: null`, `actions: null`, `triggers: null` valid; digit-leading ID
  accepted; `lifecycle: []`, missing mode, empty title, duplicate action key,
  trailing/repeated hyphen and bad custom hooks rejected;
- `lifecycle actions` works with an empty `PATH`;
- reference index truncates at the 50 KiB budget with
  `reference_index_truncated`;
- invalid remote is dropped with warning; empty ID keeps `reference_invalid_id`;
- zero-spec resolved store produces `specs:[]` + fetch in the artifact index;
  context human output says “No references declared”;
- `instructions create` missing root returns `{root:null}`, creates nothing,
  and text mode prints `## Create Inputs` / project context;
- apply/archive headings and guidance/lifecycle sections match; archive is
  read-only; apply keeps its change payload with `lifecycleError`.

These probes reduce runtime risk but do not replace the missing committed tests
in B2.

## Handoff actions for the orchestrator (not verifier edits)

- Reconcile `docs/agents/runs/engine-i13-parity-refresh/run.json` and
  `implementation-evidence.md` to the corrected snapshot. The record still
  carries `all` `ea4b72…`, `source` `d96f67…`, `change` `9bf5bdf…`, and
  `implementation-evidence.md` records `source d96f67…`, `change ab00a24…`.
  `python3 .agents/skills/software-factory/scripts/run_state.py check --project
  . --run-id engine-i13-parity-refresh` currently exits 1 with “Record snapshot
  differs from actual project; reconcile before continuing.”
- After B1/B2 are corrected (or a developer waiver is recorded), re-run the
  affected gates and update the run record. Do not treat this report as
  acceptance.

## Remaining unverified / unavailable

- Native Windows execution (only compile/clippy on the Windows target).
- macOS runner.
- Full `test/differential.py` harness (manual per implementation evidence).
- Alias bombs / exponential alias expansion.
- Model/host rendering and semantic compliance; asset byte equality is not
  model effectiveness.
- 2.4.x presets/store surfaces are intentionally unsupported and were not
  claimed.

## PDSA summary

- **Plan:** verify the corrected I13 snapshot against the reviewed five-pillar
  contract, matrix, ledger and asset/parity plan; run every acceptance gate on
  an isolated target; inspect the consumers and the acceptance transition.
- **Do:** ran fmt, Linux/Windows clippy/check, full tests, strict parity,
  `verify.sh`, capability/merge tests, deterministic capture, registry
  `--check`, temporary-copy acceptance merge, and targeted manual probes;
  inspected the ledger, registry, baseline, matrix, test coverage and
  authority.
- **Study:** the executable software is green and the runtime probes match the
  contract, but the generator inventory and several required test evidence
  cases are missing; the run record and roadmap are stale after the snapshot
  correction.
- **Act:** report the blockers and bounded corrections; do not edit source,
  tests, assets, ledger or run record; do not accept or publish.

## Lesson candidate (English, for the orchestrator)

When a change adds a build-time script, require both its reference-table row and
its machine-readable inventory entry, and extend the inventory check’s glob
scope so `verify.sh` cannot pass vacuously. Separately, make every
`implemented-pass` ledger row cite a test that actually exercises the named
sub-behavior; a broad smoke test is not equivalent to the contract’s case
matrix. Evidence: I13 generator missing from `docs/script-inventory-manifest.json`
while `check_script_inventory.py` reports OK, and matrix rows CTX-03/RULE-02/
REF-04/LIFE/CREATE cases absent from `test/i13.rs`. Confidence: high.
Correction/result: verifier caught both without modifying the tree. Prevention:
add inventory-scope coverage tests and a matrix-evidence audit to the
implementation checklist. Limits: this does not prove the runtime behaviors are
wrong; the independent probes passed.
