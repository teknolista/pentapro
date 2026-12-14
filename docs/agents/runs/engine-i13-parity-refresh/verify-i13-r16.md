# I13 independent verification — round 16 (`i13-verify-16`)

- Invocation `i13-verify-16`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **31**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates the gate.
- Snapshot recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks and again after writing this report:
  - `all` `061b221870d928f5692fb1a1bb0579a3731691e2139ac57f74f821b01bb5fc98`
  - `source` `b370125dd8062aedd65df5e635345d2759a83c3f7962d5606cea7bc90ef06f28`
  - `change` `13e81a3f1ff17a27d365fd259e8ae8129c757d2a13283213a91010c03b5fa05e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64, 4 CPUs; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; `x86_64-pc-windows-msvc` target installed.
  Cargo ran offline (`CARGO_NET_OFFLINE=true`). Probes, logs and the acceptance
  copy live under `/tmp/opencode/i13-r16/`.
- Host/model metadata: observed session `ses_d8afbfcb0ffeGjlc37ryHkAY0l`, equal
  to the `i13-verify-16` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash`
  (`deepseek-v4.1-flash`). The packet did not state a requested model/effort
  variant; token and latency usage are unavailable and remain unknown rather
  than inferred.
- **Verdict: FAIL — one behavioral blocker and one blocking evidence gap.**
  The two dispatched flow-root corrections work for the named flow forms and the
  nested tagged-duplicate behavior is correct, but the scanner fallback still
  returns `0` for a valid YAML block root indented under a tag/anchor line, so a
  pointer-only repo silently uses the Store lifecycle and a regular root loses
  its context and fails otherwise-unrelated `validate --changes/--specs`.
  Separately, the dispatched committed tests for the regular tagged/anchored
  flow duplicates and the nested tagged duplicates do not exist in
  `test/i13.rs`, contrary to the dispatch, `implementation-evidence.md:187` and
  the `e-i13-review-03-accepted` event.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the
Git index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r16/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the review-round-3 corrections:

- `first_significant` now skips `!tag`, `!<verbatim>` and `&anchor` before the
  flow-root decision (`src/compat/project_config.rs:629-655`), so the flow
  scanner and `forgiving_config_text` (`:789-811`) recognize the tagged/anchored
  flow roots.
- `collect_semantic_duplicates` (`:911-932`) recursively compares keys through
  `yaml::scalar_str` for the lifecycle mapping, each action mapping and each
  trigger mapping, called from `parse_lifecycle` (`:881`).
- I read the round-3 review, r15 report, implementation evidence, run record,
  contract (`product.md` I13-R1/R6/R7/R9/R10; `project.md` resolution rules),
  the affected source and `test/i13.rs`.
- I ran the full gate set, the exact dispatched probes, a 71-check spelling and
  duplicate matrix, the acceptance transition on a temporary copy and the
  baseline/count invariants. I did not re-audit unrelated I9/I12 behavior.

## Blocking findings

### B1-r16. The scanner fallback still misses a tagged/anchored block root indented under the node-property line, silently using the Store lifecycle and dropping the rest of the config

- Severity: **P2**, blocking.
- Root cause and locations:
  - `src/compat/project_config.rs:580-591` (`block_lifecycle_ranges`) computes
    the block base indentation over every non-comment line except an exact
    `---`/`...` line. A line such as `--- !local` is included at indent `0`, so a
    valid root mapping indented below it has `indent 2` and no `lifecycle` entry
    is detected.
  - `:593-623` therefore skips the `lifecycle:` lines; `lifecycle_ranges`
    (`:737`) returns an empty list; `top_level_lifecycle_count` (`:748-750`)
    returns `0` after the parse failure.
  - The pointer-config `Err` branch (`:1260-1294`) uses that count for
    `has_lifecycle`, so it returns `(pointer, false)` and the guard does not
    fire. `read_config` (`:198-210`) and the validating root check use the same
    non-removing forgiving text.
  - The round-3 correction direction required either full node-property
    normalization or failing closed when the scanner cannot prove the key set;
    this property-line/base-indent interaction keeps returning `0`.
- Trigger (valid YAML; the same document with one `lifecycle:` entry parses and
  resolves correctly, proving validity):
  1. Pointer root `--- !local\n  store: team\n  lifecycle: null\n  lifecycle: null\n`
  2. Pointer root `--- &r\n  store: team\n  lifecycle:\n    actions: *missing\n`
  3. Pointer root with the marker on its own line and the tag on the next:
     `---\n!local\n  store: team\n  lifecycle: null\n  lifecycle: null\n`
  4. Regular root `--- !local\n  schema: spec-driven\n  context: keep me\n
     lifecycle: null\n  lifecycle: null\n` (same with `&r`).
- Actual evidence (current binary; `/tmp/opencode/i13-r16/probes/work2/logs/`):
  1. `lifecycle actions --store team --json` → exit **0**, returns the Store
     `review` action; `validate --all --store team --json` → exit **0** with
     lifecycle `valid: true`. Expected: the “only points at store 'team'” error.
  2. Same silent Store result for the anchored broken-alias form.
  3. Same silent Store result for the marker-newline/tag form.
  4. `instructions create --json` → exit **1**, `invalid_store_pointer`
     (“could not be read as YAML”) and no `context`; `validate --changes` and
     `--specs` → exit **1** with the same store-declaration error;
     `validate --all` → exit 1 with the store error instead of
     “Duplicate top-level 'lifecycle'”. Expected: context kept,
     `--changes/--specs` green, `--all` duplicate error.
- Controls: the identical untagged indented block root
  (`---\n  schema: …\n  lifecycle: null\n  lifecycle: null`) is handled
  correctly (context kept, changes green, `--all` duplicate error), and a valid
  single-lifecycle indented tagged root parses and validates `valid: true`. The
  defect is the property line participating in the base-indent calculation.
- Impact: a pointer-only repo can have its lifecycle silently ignored and the
  Store lifecycle executed (all reserved reads); a regular config with an
  invalid lifecycle drops context and blocks unrelated validate scopes. This is
  the same silent-fallback class as review B1-r3, narrowed to an indented block
  root under a tag/anchor.
- Correction direction: exclude property-only/marker lines (or strip node
  properties before computing the base and before key matching) in
  `block_lifecycle_ranges`; alternatively make the unparseable-document count
  “unknown” and fail closed when the scanner cannot prove the key set. Add
  committed tests for the `--- !tag`/`--- &anchor` + indented block duplicate
  and broken-alias forms on pointer and regular roots, covering
  `lifecycle actions`, `validate --all`, `validate --changes/--specs`,
  `instructions create|apply|archive`, and preserved context.
- Regression check: rerun the exact dispatched flow forms, the nested duplicate
  matrix, the prior tag/anchor/BOM/directive/explicit/flow/comment/escaped/
  broken-alias forms and the full suite.

### B2-r16. The dispatched committed tests for the regular tagged/anchored flow duplicates and nested tagged duplicates are absent

- Severity: **P3 evidence**, blocking for this acceptance gate because it was an
  explicit round-3 correction requirement and the dispatch asserts it was done.
- Evidence:
  - `test/i13.rs` has exactly **16** tests and no new test case for a regular
    `--- !tag\n{… lifecycle duplicate …}` or `--- &anchor {…}` document, and
    none for a nested tagged duplicate action ID, action field, lifecycle field
    or trigger key. The only round-3 additions visible are the two pointer
    config strings at `test/i13.rs:657-658`, exercised only through
    `lifecycle actions`.
  - `grep` over the test tree finds no “Duplicate action id” or
    “Duplicate key '…” assertion; the only duplicate assertions are the
    top-level “Duplicate top-level 'lifecycle'” cases at `:880-926`.
  - `implementation-evidence.md:183-187` states “Tests cover tagged/anchored
    flow duplicates and nested tagged duplicates”, and the
    `e-i13-review-03-accepted` event states “regression tests were added”. Both
    claims are false on this snapshot.
- Impact: the fixed behavior (verified by my probes) is unprotected; a
  regression in either class would not fail the suite. The regular flow
  duplicate cross-product and the pointer `create/apply/archive/validate`
  entry points remain unasserted (review N2).
- Correction direction: add committed assertions for the regular tagged and
  anchored flow duplicate (context preserved, `--changes/--specs` green,
  `--all` and `lifecycle actions` duplicate), the flow broken alias, the
  nested tagged duplicate action ID/`title`/`description`/`instructions`,
  lifecycle field and trigger `on`/`action`/`mode` (block and flow), plus the
  pointer entry points. Correct the evidence text and event outcome to match
  the tests actually present.

## Closure status of the round-3 findings

| Finding | Result on this snapshot |
| --- | --- |
| B1-r3 tagged/anchored flow root | **Partially closed.** The exact `--- !<tag…>\n{…}` and `--- &a\n{…}` pointer/regular forms pass, including duplicate and broken-alias lifecycles and all reserved reads. The property-prefixed **indented block** root still falls through (B1-r16). |
| B2-r3 nested tagged/plain duplicates | **Behavior closed.** Duplicate action IDs, `title`/`description`/`instructions`, lifecycle `actions`, and trigger `on`/`action`/`mode` are rejected with the expected messages in block and flow forms; valid tagged nested keys still resolve. **Committed test evidence missing** (B2-r16). |
| R13/R14 tagged roots and duplicate counts | Flow and non-indented block tagged roots remain correct; the indented property block root is the residual. |
| N1 record accuracy | `implementation-evidence.md:1-5` now records the current source/change/all hashes, but its test statement is inaccurate (B2-r16); `process.md`/`change.md` status text remains orchestrator-owned. |
| N2 pointer entry-point breadth | Still open as a test-evidence note; behavior passes in executed probes for `create`, `apply`, `archive` and `validate --all`. |
| N3 `!!null` | Still open and non-blocking: `lifecycle: !!null` and `actions: !!null` are rejected as wrong shapes while `~`, `!<tag:yaml.org,2002:null> null` and `!local null` resolve to empty. |

## Checks actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after writing this report |
| 2 | `cargo fmt --all --check` | exit 0 (`logs/cargo-gates.log`) |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`logs/test-parity.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** |
| 8 | `bash scripts/verify.sh` | exit **0**; 808 Markdown files, 2512 links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`logs/verify.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`logs/py-trio.log`) |
| 10 | `/tmp/opencode/i13-r16/probes/run2.sh` (71 checks) | **58 PASS, 13 FAIL**: 12 are the B1-r16 residuals; 1 was a probe-authoring indentation error (`n-dup-lifecycle-field`), corrected manually and then passed (`Duplicate key 'actions' in lifecycle`) |
| 11 | Additional corrected nested probes | lifecycle tagged field, trigger `action`, two-tag action ID and flow `title` duplicates all exit 1 with the expected duplicate messages |
| 12 | Unterminated flow-root probes | Pointer `--- !<tag…>\n{store: team, lifecycle: null, lifecycle: null` (no `}`) and the untagged equivalent silently use the Store lifecycle; regular form fails root resolution (adjacent scanner-uncertainty note N1) |
| 13 | Temporary-copy acceptance transition | merge **363** rows (290 + 73) to 2.3.0/`1cd87c4e…`; overlay removed; 2.2.0 snapshot unchanged (`c58d3c5e…`); `capability_matrix.py --check` exit 0; strict parity **5 passed**; `scripts/verify.sh` exit **0** (234 Python, skipped=2) (`logs/accept-*.log`) |
| 14 | Independent invariants | I13 matrix **43** rows; I13 requirements **15**; baseline **79** entries; 2.2.0 snapshot **192** surfaces (asserted by `parity_ledger_matches_the_pinned_inventory`, which passed); base **290** + overlay **73** = **363**; merged matrix rows 284 = 241 I9 + 43 I13 |
| 15 | `git diff --cached --name-only`; `git rev-parse HEAD`; `git status --porcelain` | index empty; HEAD unchanged; only the run-record report set is untracked |
| 16 | `python3 scripts/validate_collection.py` and `git diff --check` after writing this report | exit 0; 809 Markdown files, 2512 links/anchors, 0 issues; whitespace clean (`logs/validate-after-report.log`) |

The flow-comment and escaped-key spellings were exercised by the committed
pointer/regular matrices (`test/i13.rs:646-649`) through the green full suite,
not re-probed separately this round.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer lifecycle errors on lifecycle/create/apply/archive | **Pass** for flow, anchored flow and marker/tag non-indented forms; **Fail** for the indented property block root (silently uses the Store lifecycle) |
| I13-R6 strict lifecycle parsing, duplicate keys/action IDs | **Pass** behaviorally for tagged/plain nested duplicates and repeated top-level keys on flow/non-indented block roots; **Fail** for the indented tagged/anchored block duplicate; committed test evidence missing |
| I13-R7 `lifecycle actions` valid tagged roots | **Pass**; tagged roots, values, actions, triggers and indented valid roots resolve |
| I13-R9 create/apply/archive pointer lifecycleError | **Pass** for the dispatched flow forms (create/apply/archive all return `lifecycleError`, no lifecycle); the indented block root still bypasses the pointer guard |
| I13-R10 `validate --all` finding/exit and scope isolation | **Pass** for flow forms; **Fail** for the indented block root (`--changes/--specs` exit 1, `--all` reports a store error rather than the duplicate) |
| I13-R15 generic artifact reads omit lifecycle | Inherited; unchanged by this correction and covered by the suite |
| I13-R12 acceptance invariants and generation | **Pass** in the temporary copy; 43/15/79/192 and 290+73=363 reproduced |
| I13-R11 assets/version | Inherited; full suite/verify pass; no oracle re-derivation |
| I13-R13/R14 offline and behavior preservation | Full suite and verify pass; no new runtime dependency or network surface observed |

## Test integrity

- `cargo test --locked`: 23 binaries, **698 passed, 0 failed, 0 ignored**;
  `test/i13.rs` **16**, `test/parity.rs` **5**. No `#[ignore]`, `should_panic`,
  disabled assertion, test-configuration change or protected-test weakening was
  found. `test/i13.rs` remains `#![cfg(not(windows))]`.
- The failure is a missing cross-product test, not a deleted or weakened test;
  the new guards are real assertions for the cases they cover.

## Non-blocking observations

- **N1. Unterminated flow root still returns count 0.** A missing closing `}`
  with a `lifecycle:` key silently uses the Store lifecycle. This is malformed
  input rather than a valid duplicate document, but it is the same
  “scanner cannot prove the key set, returns 0” shape; a fail-closed count would
  also cover it.
- **N2. `!!null` remains rejected** (`lifecycle: !!null`, `actions: !!null`),
  while `~` and verbatim/local null tags resolve to empty. This errs strict and
  is inherited review N3; not blocking.
- **N3. Record accuracy.** `implementation-evidence.md:187` and the
  `e-i13-review-03-accepted` event overstate the committed tests (B2-r16). The
  run record itself correctly keeps `i13-verify` pending.
- **N4. Native Windows runtime and hosted CI remain unavailable**; Windows was
  verified as compile/clippy only. Oracle/differential re-derivation and the
  recorded completion-registry `--check` remain inherited/unavailable because
  the recorded local oracle checkout is absent.
- **N5. The acceptance transition is a temporary-copy simulation**, not a
  commit, push, merge, release, deployment or developer acceptance.

## PDSA

- **Plan:** re-verify the round-3 flow-root and nested-duplicate corrections on
  the final snapshot, reproduce the exact dispatched probes, then extend the
  spelling cross-product (tag/anchor × flow/block/indent × duplicate/broken
  alias × pointer/regular × every consumer) and rerun the gates and acceptance
  transition.
- **Do:** ran fmt, Linux clippy, Windows check+clippy, the 698-test suite,
  strict parity, `scripts/verify.sh`, the Python trio, a 71-check probe matrix
  plus corrected nested checks, the acceptance transition and the
  baseline/count invariants.
- **Study:** the dispatched flow forms and nested duplicate behavior pass, and
  the gates and acceptance transition are green. The scanner fallback still
  mishandles a valid indented block root under a tag/anchor line, silently
  using the Store lifecycle and breaking scope isolation; the committed tests
  claimed for both round-3 classes are not present.
- **Act:** no source/test edit (read-only verifier role); this report records
  the blocker and evidence gap for the implementer, with a new snapshot and
  focused re-verification required.

### Lesson candidates (English, for the orchestrator; persistence pending)

1. **Context:** a scanner fallback was fixed by normalizing node properties
   before the flow-root decision, but property-only lines still influenced the
   block-root indentation baseline. **Evidence:** a valid
   `--- !local\n  store: team\n  lifecycle: null\n  lifecycle: null` returned
   the Store lifecycle exit 0, while the same single-lifecycle document parsed
   `valid: true` and the untagged indented control reported the duplicate.
   **Cause confidence:** high. **Correction/result:** reported as B1-r16 with
   the `block_lifecycle_ranges` base calculation and the pointer fallback.
   **Prevention:** test every supported node spelling at both flow and block
   roots, including indented bodies, and make an unprovable key set fail closed
   instead of counting 0. **Limits:** Linux host, current snapshot, local
   probes; no rebuilt oracle.
2. **Context:** an implementation record and dispatch claimed committed
   regression tests for two corrected classes, but the test file contained only
   two pointer config strings and no assertions for the claimed levels.
   **Evidence:** 16 `test/i13.rs` tests, no “Duplicate action id” assertion, no
   regular tagged/anchored flow duplicate; behavior passed in independent
   probes. **Cause confidence:** high. **Correction/result:** reported as
   B2-r16. **Prevention:** verify test claims by locating the named assertions
   and running them, not by trusting evidence text or acceptance events.
   **Limits:** this repository and snapshot only.

## Remaining unavailable checks and risks

- Native Windows execution, hosted CI, model/host trials, the full differential
  harness, oracle asset/completion-registry re-derivation and semantic
  compliance remain unavailable; the r15-or-earlier evidence for those is
  inherited, not repeated.
- The `i13-verify`/`i13-review`/`i13-accept` gate updates, `process.md` status
  text and developer acceptance remain outside this verifier.

## No acceptance

I did not accept the run or the change. The findings above are for the
implementer and orchestrator; only the developer may accept the result. Any fix
requires a new snapshot and a focused re-verification.
