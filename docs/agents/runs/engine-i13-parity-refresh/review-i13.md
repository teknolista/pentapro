# I13 independent review — round 1 (`i13-review-01`)

- Invocation: `i13-review-01`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 19,
  state `REVIEW`; the `i13-review` gate is still `pending` (only the
  orchestrator updates it).
- Reviewed snapshot (recomputed with `run_state.py scope` before and after this
  report):
  - `all` `29732f396bb38ea9c46ada4a440bed20a11e0d86a5fa4ef0549fcd7465f9bc38`
  - `source` `43ab591199f5d09254105fed11c757a1ae88d57220cfc3a90835e887d7111e50`
  - `change` `d3286bed3e20c14242f3b37513579262fa523d1734dbeb40a1bce7f8495bb36e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
- Environment: Linux 6.8.0-155-generic x86_64; rustc/cargo 1.100.1;
  Python 3.12.6; Node v26.15.0. Cargo ran with `CARGO_NET_OFFLINE=true`.
- Host/model metadata: observed session `ses_d8bedc08fffeYXrO7Yv8eJEpXQ`,
  which matches the `i13-review-01` dispatch event; provider `opencode-go`,
  model ID `deepseek-v4.1-flash`. The dispatch packet did not state a requested
  model/effort variant, and token/latency usage is unavailable; those fields
  remain unknown rather than inferred.
- Verdict: **FAIL — 5 blocking findings and 10 non-blocking findings. The
  reviewed behavior is substantially implemented and every executable gate I
  ran is green, but four acceptance-level defects/gaps and one lifecycle
  correctness defect remain.**

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, the Git index, `run.json` and
`events.jsonl` were not modified. I did not commit, push, tag, release, deploy
or merge. Throwaway probe copies and build logs live under `/tmp/opencode/`.
The temporary parity copies were used only to exercise negative controls on
copies of the reviewed snapshot; the project checkout was never edited. I did
not accept the run; acceptance belongs to the developer.

## Scope and method

Read:

- all six pillar records (`change.md`, `product.md`, `project.md`,
  `production.md`, `proof.md`, `process.md`), `oracle-matrix.md`,
  `nested-registry-baseline.json`, `registry-coverage.md`,
  `parity-ledger-i13.json`, `asset-source.json`, `registry-source.json`;
- the run record, `implementation-evidence.md`, `reference-safety.md`,
  `capability-matrix.md`, `release-notes-draft.md`, and verifier reports
  `verify-i13.md` through `verify-i13-r6.md` (r1–r5 by verdict/finding
  sections; r6 in full);
- `src/compat/project_config.rs`, `references.rs`, `lifecycle_cmd.rs`,
  `instructions_cmd.rs`, `context_cmd.rs`, `validate_cmd.rs`, `root.rs`,
  `main.rs`, `compat.rs`, `version.rs`, `completion/registry.rs`,
  `integrations/*`, `test/i13.rs`, `test/parity.rs`, `test/integrations.rs`,
  `test/version.rs`, `scripts/engine/*`, `scripts/tests/*`, the asset
  manifests, completion registry, `tool-catalog.json`, and the diff for
  `test/differential.py`, fixtures and script inventory.

I did not hand-inspect every generated skill/command asset byte; I verified the
manifest, version, commit, removed file and 2.3.0/no-2.4 surface invariants
directly and relied on the Rust manifest tests for byte equality.

Test-integrity check: I found no weakened or tautological assertions, no
protected-test edits, no hidden `ignore`/`skip` in the reviewed Rust tests, and
no test-configuration manipulation. `test/i13.rs` is `#![cfg(not(windows))]`,
which is the recorded platform limit (Windows-target compile/clippy is
inherited, not native execution); the capability-matrix `skipTest` only skips
after the I13 overlay is merged, which is the intended post-acceptance state.
The evidence defects are B2/B3/B4 and N6, not deleted or disabled tests.

## Blocking findings

### B1. A resolved store whose reference index is truncated is reported as unavailable in `context`, loses `fetch`, and is skipped by the workspace

- Severity: **P2**, blocking.
- Location: `src/compat/context_cmd.rs:244`, `:286`, `:324-331`;
  `src/compat/references.rs:408-438`.
- Trigger: a referenced store resolves normally and its rendered index exceeds
  the 50 KiB budget. `references::assemble` keeps `root: Some(...)`,
  `fetch: Some(...)` and appends the `reference_index_truncated` warning to
  `status`. `member_from_entry` then treats `!status.is_empty()` as
  unavailable: it omits `fetch` while keeping `path`; `print_human` puts the
  store under “Not available on this machine”; the workspace loop skips it.
- Expected: per `product.md` I13-R5, `project.md` “`context` working set”, and
  matrix `I13-REF-02/04`, a resolved member keeps `path` and `fetch`; only an
  unresolved/invalid member omits them. A truncation warning is not an
  unavailable store. Human output should list the resolved store with a
  truncation note, and the workspace should include it.
- Actual (probe with 220 specs, 190 listed):
  `context --json` member
  `{"role":"referenced_store","id":"large","path":"/tmp/.../stores/large","status":[{"code":"reference_index_truncated",...}]}`
  (no `fetch`); human output:
  `Not available on this machine` / `- large: Referenced store 'large' index truncated...`.
  Exit 0.
- Impact: the working set misreports a usable store as unavailable and the
  consumer loses the pinned fetch recipe. The artifact/apply JSON still keep
  `fetch`, so the three paths disagree.
- Correction: base availability on `root.is_some()`, keep `fetch` for resolved
  entries, render `status` diagnostics as notes for available members, and
  include resolved truncated members in `--code-workspace`. Add context
  JSON/human/workspace truncation assertions (currently only the artifact JSON
  truncation is tested).
- Evidence: probe fixture `/tmp/opencode/rev-trunc`; code lines above; the
  current test only checks `instructions ... --json`
  (`test/i13.rs:1261-1295`).

### B2. The I13-D-17 reference-safety evidence is inaccurate and the hostile apply/context/invalid-ID assertions are absent

- Severity: **P2**, blocking.
- Location: `docs/agents/runs/engine-i13-parity-refresh/reference-safety.md:7-11`;
  `test/i13.rs:263-378`; overlay rows `I13-MX-REF-05`, `I13-CTX-ESCAPE`,
  `I13-INS-ESCAPE`.
- Trigger: inspect the evidence named by the three `references-escaping` rows.
  The report names `i13_references_are_rendered_and_escaped`,
  `i13_apply_and_archive_operation_inputs` and
  `i13_context_working_set_and_missing_root`; none exists in `test/i13.rs`.
  The actual test is `i13_references_are_rendered_and_json_keeps_raw_ids`.
  That test asserts the artifact XML escaping and one `team<task>` phrase in
  context human output, but:
  - apply text asserts only `contains("### Referenced Stores")`
    (`test/i13.rs:355-364`), not hostile escaping or exactly one section;
  - context human output does not assert exactly one `Referenced stores`
    section or the absence of literal `<task>`/`</rules>`/`</referenced_stores>`
    lines;
  - no invalid declared entry with a hostile `store_id` is present
    (`Bad_Store` is the only invalid ID);
  - JSON diagnostics are not asserted raw; JSON spec summary only checks a
    fragment.
- Expected: the approval criterion in `product.md` I13-R5 and `project.md`
  “Safety divergence I13-D-17” requires the hostile fixture with an invalid
  hostile declared ID, hostile resolved root/spec ID/summary and a
  control-character-split tag to be asserted across artifact text, apply
  Markdown and context human output, plus raw JSON IDs/root/diagnostics and the
  pinned fetch recipe. The report must name tests that exist.
- Actual: the runtime renderer appears to escape correctly (same
  `entry_lines`/`safe` helper is used by artifact and apply, and context uses
  `safe`), but the committed evidence does not establish the claimed safety
  divergence and the evidence report points at non-existent tests.
- Impact: an approved safety divergence is recorded as implemented-pass on
  false/partial evidence; a future regression in apply/context escaping or the
  invalid-ID path would not be caught. This is an evidence-integrity blocker,
  not an observed breakout in the current binary.
- Correction: rename/update `reference-safety.md` to real test names; add a
  hostile invalid declared ID and assert apply Markdown and context human
  exactly-one/no-breakout behavior, JSON diagnostics, and the fetch recipe;
  keep the artifact assertions. Re-run the affected tests.
- Evidence: file/test names above; `grep '^fn i13_' test/i13.rs`; the current
  apply assertion at `test/i13.rs:364`.

### B3. Strict parity accepts a wrong-family row (I13 ID owned I9)

- Severity: **P2**, blocking.
- Location: `test/parity.rs:473-485`.
- Trigger: a ledger row with `id` starting `I13-`, `owner: "I9"`, and an I9
  `matrix`/`requirement`. The family selector first checks
  `id.starts_with("I9-") || owner == "I9"`, so the row is classified as I9;
  the owner assertion then passes, and the I9 matrix/requirement checks pass.
  The surface key may be arbitrary (an `effect` key with a valid grammar),
  and the I9 human-review locator is skipped because the owner is not I13.
- Expected: `project.md:166` and matrix `I13-PARITY-02` require wrong-family
  I13/I9 references to be rejected, with a negative control.
- Actual: a probe row
  `{id:"I13-FAKE-FAMILY", owner:"I9", matrix:"I9-INIT-01",
  requirement:"I9-R25", surface_key:"fake#effect:wrong-family"}` added to the
  overlay leaves `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`
  at exit 0 (3 passed).
- Impact: a row can masquerade as the other family, inflating coverage and
  bypassing the I13 source/owner requirement. The claimed negative control
  does not exist because the check has this hole.
- Correction: derive the family from the ID prefix and reject any row whose
  owner, matrix prefix, or requirement prefix disagrees with that family
  (including I13 ID + I9 owner). Add a negative-control unit that must fail for
  the wrong-family row, alongside the missing-I13-row/missing-I9-surface
  controls.
- Evidence: `/tmp/opencode/parity-family-probe3` (copy of the reviewed
  snapshot; strict parity exit 0 with the fake row). No project files were
  edited.

### B4. Strict parity does not freeze the 79-surface baseline; a new coverage gap can be added to the baseline and pass

- Severity: **P2**, blocking.
- Location: `test/parity.rs:694-698` and
  `test/parity.rs:742-789`.
- Trigger: add a new registry surface that has no ledger row, and add the same
  surface to `nested-registry-baseline.json`. Strict parity compares
  `missing_registry` with `baseline_keys`; both now contain the new surface,
  so the equality passes. There is no 79-count assertion, no baseline hash,
  and `baseline_excludes_lifecycle_and_any_new_missing_surface_is_visible`
  only checks that the five lifecycle keys are absent and that a removed
  lifecycle surface is visible.
- Expected: `product.md` I13-R12, `project.md` I13-D-18 and matrix
  `I13-PARITY-04` say the 79 pre-I13 surfaces are a frozen baseline, extra/
  stale baseline entries fail, and the baseline is not a wildcard.
- Actual: probe with `fakecmd` added to the registry and the baseline leaves
  strict parity green (3 passed). The baseline file can therefore hide a new
  missing surface; the “79 surfaces” claim is not enforced by the gate.
- Impact: the strict parity gate no longer proves “no new missing surfaces”.
  It also does not assert the five lifecycle rows are `implemented-pass` (only
  that the keys are covered), nor the 43 rows/15 requirements counts.
- Correction: freeze the baseline identity (at least
  `surfaces.len() == 79` and a pinned SHA-256 or equivalent), reject any
  added baseline surface, and add negative controls for an extra baseline
  entry and a missing I9 surface. Assert the five lifecycle rows’
  dispositions are `implemented-pass` and the matrix/requirement counts.
- Evidence: `/tmp/opencode/parity-baseline-probe` (copy; strict parity exit 0
  with the added surface); `/tmp/opencode/parity-family-probe3` was a separate
  copy.

### B5. A valid flow-style YAML `lifecycle:` block is silently ignored

- Severity: **P2**, blocking.
- Location: `src/compat/project_config.rs:486-536` (line-oriented
  `split_lifecycle`/`is_lifecycle_key_line`), `:558-590` (`read_lifecycle`
  returns `Unconfigured` whenever the line count is zero, without consulting
  the parsed root mapping).
- Trigger: a valid YAML config written as a flow mapping:
  `{schema: spec-driven, lifecycle: {actions: {a: {instructions: Do it.}},
  triggers: [{on: change.apply.before, action: a, mode: auto}]}}`.
  `read_lifecycle` parses the document successfully, but the top-level key is
  not on a line starting with `lifecycle`, so `count == 0` and the command
  returns `{"root":...,"hooks":[]}` with exit 0. `validate --all` also treats
  it as unconfigured and emits no config item.
- Expected: `product.md` I13-R1/I13-R6 and `project.md` “Strict lifecycle”
  read and validate the lifecycle block from `openspec/config.yaml`; valid
  YAML syntax is not restricted to block style.
- Actual: the lifecycle is silently ignored. The same line-oriented gate also
  misses a valid indented root mapping (probed: a two-space-indented
  `schema`/`lifecycle` root parsed by the loader but returned empty hooks) and
  an escaped key spelling, and it makes the pointer-only lifecycle check and
  `validate --all` blind to those forms.
- Impact: a configured lifecycle can be a no-op, including a pointer-only
  repository lifecycle that should be reported. This is a correctness gap in
  the new core surface.
- Correction: after parsing, inspect `document.root().as_mapping()` and
  `yaml::get(mapping, "lifecycle")` regardless of the line count; use the
  textual split only for the duplicate-key recovery path, and keep the
  duplicate top-level detection independent of block style. Add flow-style,
  indented-root and escaped-key tests for `lifecycle actions`,
  `validate --all`, create/apply/archive and the pointer-only error.
- Evidence: manual probe in `/tmp/opencode/rev-i13/project`; exit 0, empty
  hooks. The current suite only uses block-style lifecycle fixtures.

## Non-blocking findings

### N1. Non-string YAML mapping keys inside `lifecycle` are silently skipped

- Severity: P3.
- Location: `src/compat/project_config.rs:616-619` (`unknown_keys` filters
  `key.as_str()`), `:640-647`, `:664-667` (non-string action key `continue`),
  `:757-760`.
- Evidence: `lifecycle: {1: x}` returns exit 0 with empty hooks; an unquoted
  numeric action key `1:` is dropped rather than rejected. A digit-leading
  action ID is valid per I13-R6, and upstream’s JS object keys would stringify
  `1` to `"1"`; the Engine loses it.
- Expected: reject unknown keys at any level, including non-string keys, or
  normalize scalar keys as the oracle does. Corrective: emit an issue for
  non-string keys and add a test; do not silently continue.

### N2. Duplicate lifecycle keys fail every `validate` form, including `--changes`/`--specs`/single-item

- Severity: P3 (contract interpretation).
- Location: `src/compat/validate_cmd.rs:160-174`; `src/compat/root.rs:656-673`
  (`check_parseable` over the whole document).
- Evidence: `lifecycle.actions.a` duplicated yields
  `unparseable_config` exit 1 for `--changes`, `--specs` and single-item
  validation, while `lifecycle.actions: []` correctly leaves them green. I13-R6
  says an invalid lifecycle block must not block those scopes; I13-R1/R10 says
  an unparseable whole document must fail every form. Duplicate keys are both
  a strict lifecycle case and a YAML parse error, so the contract needs one
  classification. If lifecycle-local YAML errors are “invalid lifecycle”, the
  validate precheck should use the lifecycle-stripped text (as
  `read_store_pointer` now does) and still report the invalid item under
  `--all`; otherwise document the exception. Add the mixed case to the
  isolation matrix.

### N3. `instructions archive` now bypasses schema/workflow validation without being listed as a consumer-visible change

- Severity: P3.
- Location: `src/compat/instructions_cmd.rs:285-289` (archive branch before
  `workflow_status`/`resolve_schema`).
- Evidence: a change with `.openspec.yaml` `schema: nonexistent` fails
  `instructions apply`/`proposal` with “Unknown schema”, but
  `instructions archive --change demo --json` exits 0. The old code resolved
  schema before the archive branch. I13-R14 says existing behavior is preserved
  with three named changes; this is a fourth, albeit read-only and likely
  closer to upstream. Confirm it is intended, document it, or restore the
  schema/workflow check for archive. Add a test for the chosen behavior.

### N4. `context --code-workspace ../outside` writes outside the resolved root (pre-existing I9 refusal gap)

- Severity: P2 security, non-blocking for I13 (pre-existing).
- Location: `src/compat/context_cmd.rs:203-215`.
- Evidence: from the project root,
  `context --code-workspace ../escaped.code-workspace` exits 0 and writes
  `/tmp/opencode/rev-i13/project/../escaped.code-workspace`. The check uses a
  lexical `Path::starts_with` without normalizing/canonicalizing `..`; the
  absolute outside path is correctly refused. I13 did not introduce this, but
  I13 modifies this function and claims the I9 refusal matrix remains; the
  current test only covers the absolute form. Recommend a separate safety
  fix/tests (normalize the target, reject parent components or verify the
  canonical parent is inside the canonical root) rather than blocking I13 on a
  pre-existing defect. Report it separately from I13 acceptance.

### N5. Build identity does not record the lockfile hash or dist/checkout file origins

- Severity: P3.
- Location: `scripts/capture_integrations_assets.py:209-232`;
  `pentapro/changes/openspec-parity-refresh/asset-source.json`;
  `registry-source.json`.
- Evidence: `production.md:74`, `project.md:156` and `proof.md:62` ask for the
  lockfile hash and recording which captured files come from `dist` versus the
  checkout’s committed `skills/`/`schemas/`. The records contain version,
  commit, dist tree hash, Node version and manifest/registry hash only.
  Version/commit/dist/manifest are consistent; the lockfile and per-origin
  fields are missing. Add them or narrow the contract/evidence wording.

### N6. Ledger evidence locators are file-level and some point at tests that do not cover the row

- Severity: P3.
- Location: `parity-ledger-i13.json` (`evidence`/`human_review.reason`),
  e.g. `I13-VERSION` points at `test/parity.rs` but the 2.3.0 version assertion
  is in `test/i13.rs`; `I13-MX-ASSET-03`/`I13-COMPLETION` point at
  `test/integrations.rs`, which only exercises the asset manifest, while the
  completion registry/help assertions are in `test/i13.rs` and
  `src/compat/completion/registry.rs`.
- Evidence: `test/parity.rs` only checks the path exists. This was already
  noted as N5 in verifier rounds 3–6. A `test:<file>::<test-name>` locator or a
  per-row named check would make future evidence gaps visible. This does not
  change the current behavior; it lowers evidence confidence.

### N7. `_unused` dead function left to justify the `PathBuf` import

- Severity: P3.
- Location: `src/compat/context_cmd.rs:467-468`.
- Evidence: `#[allow(dead_code)] fn _unused(_: PathBuf) {}`. Remove the import
  or the function; dead code in a reviewed source file is a maintenance smell
  and was not present before I13.

### N8. Verification/status records are stale after round 6

- Severity: P3 (orchestrator-owned).
- Evidence: `change.md:3`, `proof.md:15`, `process.md:136` and
  `engine-roadmap.md:52` still describe round 1/5 and a pending focused round,
  while `verify-i13-r6.md` is PASS WITH NOTES and the run record is version 19.
  Run-record task `i13-t10-verify` is still `running` with
  `verify-i13-r5.md`, and several gate reasons still say “independent round 2
  pending”. Only the orchestrator should update these; do so before
  presenting acceptance.

### N9. Matrix-discovery failure branches still have no negative control

- Severity: P3.
- Location: `test/parity.rs:221-252` (`contract_dir`); the contract test in
  `scripts/tests/test_capability_matrix.py` has its own discovery logic.
- Evidence: the parity test asserts exactly one active/archived contract, but
  no test exercises both present, both absent, zero archive matches or multiple
  archive matches. The contract (`project.md` “Assets and parity”) says those
  fail. This was already noted in verifier rounds 3–6. It is a test-evidence
  gap; add negative controls or a shared discovery helper.

### N10. Source comments still describe the pinned 2.2.0 state formats

- Severity: P3.
- Location: `src/compat/store/mod.rs:3`, `src/compat/integrations/adapters.rs:3`,
  `src/compat/list_cmd.rs:3`.
- Evidence: the compatibility target moved to 2.3.0, but these comments still
  say 2.2.0. This is documentation consistency, not behavior; update during
  consolidation if the inventory/roadmap is touched.

## Coverage, commands and evidence

Executed on the reviewed snapshot (unless noted):

| # | Command/probe | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | all/source/change/HEAD equal the dispatch |
| 2 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, 696 passed, 0 failed |
| 3 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 4 | `cargo test --locked --test i13` | exit 0; 16 passed |
| 5 | `bash scripts/verify.sh` | exit 0; 796 Markdown files, 2512 links, 27 version checks, 0 issues; inventory 66; Python 234 (skipped=1) + 14 + 26 + 15; Node 27 + 4 |
| 6 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 7 | Python manifest/hash check | 29/29 asset hashes, completion registry hash, removed `without-skills.md`, current-commands/registry 2.3.0, no 2.4 tokens |
| 8 | `context` truncation probe | B1 reproduced |
| 9 | Flow-style lifecycle probe | B5 reproduced |
| 10 | Non-string lifecycle key probe | N1 reproduced |
| 11 | Duplicate lifecycle + `validate --changes/--specs/single` probe | N2 reproduced |
| 12 | Archive with unknown schema probe | N3 reproduced |
| 13 | `context --code-workspace ../outside` probe | N4 reproduced |
| 14 | Strict-parity wrong-family probe on `/tmp` copy | B3 reproduced: strict parity passed |
| 15 | Strict-parity extra-baseline probe on `/tmp` copy | B4 reproduced: strict parity passed |
| 16 | `git diff --cached --stat` / `git status` / `git rev-parse HEAD` | index empty; HEAD unchanged; no repo edits by this review |

Not executed/available:

- Oracle re-capture and `generate_completion_registry.mjs --check`: the
  recorded `/tmp/opencode/openspec-upstream` build is absent; the committed
  manifest/registry hashes and Rust manifest tests were verified instead.
- Native Windows execution of the I13 paths; only the verifier’s Windows-target
  compile/clippy evidence is inherited.
- Full `test/differential.py` oracle comparison.
- Actual CI and developer acceptance.

Structural checks, executed behavioral probes and the developer acceptance are
distinct evidence kinds. These green gates do not convert the blocking findings
above into a pass.

Structural travel check (read directly, no source edit): base ledger 290 rows,
upstream 2.2.0 / `f1cd852f…` / `c58d3c5e…`; overlay 73 rows, 2.3.0 /
`1cd87c4e…` / `ae3d32b8…`; 43 I13 matrix rows and 15 I13 requirements; 79
baseline surfaces; current registry 197 surfaces; capability artifact 363
ledger rows / 284 matrix rows / 0 open / 0 unresolved. The base ledger is
unchanged from HEAD and the 2.2.0 snapshot hash matches
`c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`. The
overlay/base identity checks pass; the gaps are the enforcement holes in B3/B4,
not a mismatch in the current bytes.

## Acceptance-criteria trace (summary)

| Criterion | Result |
| --- | --- |
| 1 config/working-set matrix | **Gap** — B1 truncation context/workspace; B2 hostile apply/context; N1/N2 coverage |
| 2 lifecycle matrix | **Gap** — B5 flow-style; N1 non-string; N2 duplicate/isolation |
| 3 `instructions create` | Passed behavior; missing-root and custom-schema cases are tested; no blocker |
| 4 apply/archive payloads | Passed behavior; archive evidence is partial (B2); N3 behavior change |
| 5 `validate` | Passed for tested shapes; N2 ambiguity |
| 6 assets/version | Passed manifest/hash/version/2.4 absence; N5 provenance detail |
| 7 ledger/parity | **Gap** — B3 wrong family, B4 baseline freeze/dispositions; current strict parity is green but under-enforced |
| 8 gates before/after merge | The verifier’s temporary-copy simulation passed; I did not repeat the whole merge. Full `scripts/verify.sh` is green here |
| 9 no dependency/network/process/global write | Passed source/dependency inspection; the new runtime surfaces are read-only; N4 is a pre-existing workspace path issue |
| 10 independent reports + developer acceptance | Reviewer report exists (this one); developer acceptance is pending; verifier/reviewer gate status is orchestrator-owned |

## PDSA and lesson candidate

- **Plan:** review the fixed I13 snapshot against all six pillar records, the
  43-row/15-requirement matrix, the base+overlay parity contract, the 79-surface
  baseline, the safety divergences and the claimed test evidence; run focused
  gates and probes; report only substantiated defects.
- **Do:** read the source, tests, ledgers, manifests and verifier reports; ran
  the full Rust suite, strict parity, `scripts/verify.sh`, the Python tests and
  the focused probes listed above; used throwaway copies for negative-control
  probes so the project checkout stayed untouched.
- **Study:** every executable gate is green, but the context truncation path
  misreports availability, the reference-safety receipt names non-existent
  tests, the parity family check accepts a mislabeled row, the baseline can be
  extended to hide a new gap, and valid flow-style lifecycle YAML is ignored.
  The verifier’s PASS WITH NOTES did not cover these.
- **Act:** report all findings in one batch; no source/test edits within
  reviewer authority; the implementer/orchestrator must add the missing
  guards/tests and re-run the affected gates before a developer acceptance
  decision.

**Lesson candidate (English, for the orchestrator):** A parity test that
compares “uncovered surfaces == baseline” without freezing the baseline
identity, and that derives a row’s family from `id.starts_with(I9-) ||
owner == I9`, can pass after a new gap is added to the baseline or a row is
mislabelled across families. Evidence: two throwaway-copy probes on the
reviewed snapshot left `PENTAPRO_PARITY_STRICT=1` green while adding a new
registry surface to the baseline and while adding an `I13-*` row owned `I9`.
Cause confidence high. Correction/result: reported as blocking with the exact
probe and code locations. Prevention: freeze the baseline count/hash, derive
family from the ID prefix and require owner/matrix/requirement agreement, and
add negative controls for every claimed guard. Limits: Linux host, Rust 1.100.1
and the reviewed snapshot only; no hosted CI or oracle build was available.

## Remaining risks

- The oracle-based asset capture/registry check is unavailable in this
  environment; the recorded build hashes are internally consistent but not
  re-derived from a live 2.3.0 checkout.
- Native Windows lifecycle/path behavior is only compile-checked; the hostile
  root fixture is POSIX-only.
- The full differential harness was not run.
- The parity gate’s actual strictness has the B3/B4 holes even though the
  current ledger is green; a future row/baseline edit can pass without
  detection until those are fixed.
- The current implementation still relies on the developer’s explicit
  acceptance; this review does not accept or publish the result.
