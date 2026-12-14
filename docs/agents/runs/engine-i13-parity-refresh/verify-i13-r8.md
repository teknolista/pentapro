# I13 independent verification — round 8 (`i13-verify-08`)

- Invocation: `i13-verify-08`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 21,
  state `VERIFY`; the `i13-verify` gate is `pending` (only the orchestrator
  updates it).
- Verified snapshot, recomputed with
  `python3 skills/software-factory/scripts/run_state.py scope --project .`
  before the gates:
  - `all` `008b6baac6e45653c465bdb2c0c57d2468449fadf4c68e6795bfdf1213f7e10f`
  - `source` `bced37d4b3db4929f89efaaee67a4628056088e1f879a634e3e4a5b14f85dbf4`
  - `change` `d4669d7cc6e6ca0b90a774dbc62fccf6df460fda9269233ac210657143780830`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. The run-record directory is excluded from the
  `all` scope, so writing this report does not change the exercised snapshot
  (re-checked after the gates).
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`. Cargo ran with `CARGO_NET_OFFLINE=true`.
  Throwaway copies and logs live under `/tmp/opencode/i13-r8-*`.
- Host/model metadata: dispatched by the main-session orchestrator; observed
  session `ses_d8bb785d0ffe3ByDDdb8OWjoAN`; provider `opencode-go`; observed
  model `DeepSeek V4.1 Flash`. The packet did not state a requested
  model/effort variant, and token/latency usage is unavailable; those fields
  remain unknown rather than inferred.
- Verdict: **PASS WITH NOTES.** The round-7 residual blocker is closed: strict
  parity now rejects a lifecycle row whose disposition is not
  `implemented-pass`, and the frozen 43-row/15-requirement counts and negative
  control are present. No blocking finding was found. Three non-blocking
  record/coverage notes and inherited evidence limits remain.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the
Git index were not modified; `git diff --cached` remained empty. I did not
commit, push, tag, release, deploy or merge. Temporary copies, probe fixtures
and logs live under `/tmp/opencode/`; the project checkout was not edited by
those probes. I did not accept the run; developer acceptance remains pending.

## Scope and method

Focused re-verification of the residual lifecycle-disposition fix and the
associated post-round-7 corrections. I read the round-7 report, the reviewed
run record and implementation evidence, the affected parity/lifecycle tests,
the ledger rows and the context-workspace guard, then re-ran the full gate set
and targeted probes. The earlier closure of the five review-round-1 blockers
is inherited from round 7 with spot checks, not re-derived in full.

Test integrity: `test/i13.rs` has 16 tests, `test/parity.rs` has 5; no
`#[ignore]`, `should_panic`, disabled assertion, test-configuration
manipulation or protected-test weakening was found. `test/i13.rs` is
`#![cfg(not(windows))]`, the recorded platform limit.

## Residual blocker closure

### B4 (round 7 residual) — lifecycle disposition now enforced

- Implementation: `test/parity.rs:393-413` defines `LIFECYCLE_SURFACES` and
  `lifecycle_disposition_problem`, which finds each surface by `surface_key`
  and rejects any disposition other than `implemented-pass`.
  `test/parity.rs:714-721` calls it on the merged base+overlay rows in the
  always-run `parity_ledger_matches_the_pinned_inventory` test (so the check
  is not limited to `PENTAPRO_PARITY_STRICT=1`). `test/parity.rs:721-722`
  asserts 43 I13 matrix rows and 15 I13 requirements. The five overlay rows
  `I13-LIFE-CMD`, `I13-LIFE-SUB`, `I13-LIFE-AT`, `I13-LIFE-JSON`,
  `I13-LIFE-STORE` are all `implemented-pass` with no decision.
- Negative control: committed as
  `test/parity.rs:894-923::lifecycle_surfaces_must_be_implemented_pass`; it
  starts from five passing rows, flips one to `implemented-divergence` with a
  decision, and requires the helper to fail.
- Independent reproduction: on the `/tmp/opencode/i13-r8-lifecycle` copy I
  changed `I13-LIFE-JSON` to `implemented-divergence`/`I13-D-PROBE` and ran
  `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`. Result: exit
  **101**, `lifecycle surface lifecycle actions --json has disposition
  implemented-divergence (must be implemented-pass)`; 4 passed, 1 failed.
  Evidence: `/tmp/opencode/i13-r8-probe-lifecycle-disposition.log`.
- Positive control: strict parity on the unmodified snapshot passes 5 tests.
- Assessment: the reported correction is genuine and closes B4. The helper
  gates on the disposition, which is the contract condition in I13-R12; a
  stray `decision` field on an `implemented-pass` row is schema-valid and does
  not change the facade claim (observation only; no action required).

## Post-round-7 corrections spot-checked

| Correction | Result | Evidence |
| --- | --- | --- |
| Non-string lifecycle/action key error assertion | **Present for a non-string action ID**; the test asserts an `invalid_lifecycle_config` message containing `non-string` | `test/i13.rs:556-571`; test passes |
| `--code-workspace` refuses a not-yet-created child under an existing symlinked ancestor | **Present**; the guard walks to the nearest existing ancestor and canonicalizes it before permitting the lexical path; the committed test creates `project/linked-outside -> outside-dir` and asserts refusal plus no outside file | `src/compat/context_cmd.rs:209-223`; `test/i13.rs:425-440`; test passes |
| Apply/context assert exactly one referenced-stores section | **Present**; `human.matches("Referenced stores").count() == 1` and `apply.matches("### Referenced Stores").count() == 1` | `test/i13.rs:309,368`; tests pass |
| Evidence counts updated to 697 total / 16 i13 / 5 parity | **Partially wrong**; 16 and 5 are correct, but the executed total is 698, not 697 (see N1) | `cargo test --locked`; `/tmp/opencode/i13-r8-test.log` |

I also re-probed non-string top-level `lifecycle:` and `lifecycle.triggers[]`
keys directly: both exit 1 with `invalid_lifecycle_config` and the exact
messages `lifecycle contains a non-string key.` / `lifecycle.triggers[0]
contains a non-string key.` (see N2 for the committed-coverage caveat).

## Commands and probes actually run

| # | Command/probe | Result |
| --- | --- | --- |
| 1 | `run_state.py scope --project .` before and after the gates | all/source/change/HEAD equal the dispatch |
| 2 | `CARGO_NET_OFFLINE=true cargo fmt --all --check` | exit 0 |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --all-targets --locked` | exit 0 (cached build for this snapshot) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (cached build for this snapshot) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --target x86_64-pc-windows-msvc` | exit 0 (cached build for this snapshot) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` 16, `test/parity.rs` **5** |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** |
| 8 | `bash scripts/verify.sh` | exit 0; 798 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4; 0 failures |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 10 | Lifecycle negative control on a `/tmp` copy (`I13-LIFE-JSON` set to divergence) | exit 101; expected disposition failure (see B4) |
| 11 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r8-accept2`, preserved history + fresh commit) | merge 363 rows to 2.3.0/`1cd87c4…`; overlay removed; `capability_matrix.py` generation + `--check` exit 0; strict parity 5 passed; `scripts/verify.sh` exit 0 (skipped=2) |
| 12 | Invariants | 43 I13 matrix rows; 15 I13 requirements; 79 baseline surfaces; baseline SHA `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 192 2.2.0 snapshot surfaces (SHA `c58d3c5e…691810`); 197 current registry surfaces; 120 covered surface keys, 79 missing, missing set exactly equals the baseline |
| 13 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 21, state `VERIFY` |
| 14 | `git diff --cached --name-only`, `git status --porcelain` | index empty; no source/test/asset/ledger edits by this verification |

Acceptance-simulation note: an initial copy (`i13-r8-accept`) reported
`verify.sh` exit 1 from two copy-environment artifacts, not product defects:
its fresh root commit broke
`test_capability_matrix.test_repository_artifacts_are_current` (recorded
`fb50024…` was not an ancestor of the new root), and a capability-matrix
output directory placed inside that copy made
`test_package_plugin.test_refuses_internal_export_and_unknown_host` observe a
pre-existing path. Re-running in a clean copy with preserved history and
out-of-tree artifacts passed both `verify.sh` and strict parity.

## Non-blocking findings

### N1. The recorded test total is stale: actual 698, not 697

- Severity: **P3 record accuracy**.
- Location: `docs/agents/runs/engine-i13-parity-refresh/implementation-evidence.md`
  (“23 binaries, 697 tests … 16 `test/i13.rs` tests and 5 parity tests”); the
  verification packet repeats the 697 expectation.
- Evidence: `cargo test --locked` observed **698 passed** across the same 23
  binaries as round 7; a per-binary diff against the round-7 log shows the only
  change is `test/parity.rs` 4 → 5, i.e. `697 + 1`. Round 7 recorded 697 with
  4 parity tests, so 698 is the consistent total after the new negative
  control.
- Impact: evidence bookkeeping only; no test is missing or skipped and no
  product behavior is in question.
- Correction: update the implementation evidence (and any final receipt) to
  **698 total / 16 I13 / 5 parity**. Do not remove or filter a test to reach
  697.

### N2. Committed non-string coverage covers the action-key branch only

- Severity: **P3 coverage observation**.
- Location: `test/i13.rs:556-571`; source branches
  `src/compat/project_config.rs:615,668,685,767`.
- Evidence: the committed test uses a non-string action ID (`? [a]`) and
  asserts the `non-string` message. I separately probed a non-string top-level
  `lifecycle:` key and a non-string `triggers[]` key; both exit 1 with
  `invalid_lifecycle_config` and the expected messages. Those two branches
  have behavioral evidence but no committed assertion.
- Impact: the claimed “explicit committed error-message assertion” exists, so
  this is not blocking; a future regression in the top-level/trigger branches
  would not be caught by the committed suite.
- Correction (optional): add the two fixtures to the existing invalid-config
  list or a focused assertion.

### N3. Status records remain stale

- Severity: **P3 record staleness** (orchestrator-owned).
- Evidence: `pentapro/changes/openspec-parity-refresh/change.md:3` still says
  “verifier round 5 PASS WITH NOTES; focused round 6 … independent reviewer
  and explicit developer acceptance pending”, although rounds 7 and 8 have run.
  `implementation-evidence.md` records the round-8 corrections but the
  change status line and any aggregate status text were not advanced.
- Correction: update the status text when the orchestrator records this
  round; do not rewrite historical verifier reports.

### N4. Inherited unavailable checks

- The upstream oracle checkout `/tmp/opencode/openspec-upstream` is absent, so
  asset re-capture, completion-registry `--check`, the fuzz-fixture
  regeneration and the `isAvailableMember` claim could not be re-derived. The
  committed assets and tests pass; this limitation is unchanged from earlier
  rounds.
- Windows checks are compile/clippy only; native Windows execution and hosted
  CI remain unavailable here. The full differential harness remains a manual
  check.
- These are inherited evidence limits, not regressions from this round.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R12: five lifecycle surfaces must be `implemented-pass`; divergence blocks the 2.3.0 claim | **Pass** — helper + strict-parity call + negative control reproduced |
| I13-R12: frozen 43 I13 matrix rows and 15 requirements | **Pass** — literal assertions and independent counts agree |
| I13-R12: 79-surface baseline exact; 192-surface 2.2.0 snapshot | **Pass** — count/hash assertions; independent recomputation matches |
| I13-R12: acceptance merge produces a 2.3.0 base, overlay removed, capability matrix generated, `verify.sh` passes | **Pass** — temporary-copy simulation above |
| Review-round-7 corrections (non-string assertion, symlinked-ancestor refusal, exact-one sections) | **Pass with N2 coverage note** |
| Test integrity / no weakened suite | **Pass** — 16 I13 + 5 parity tests, no ignore/skip |
| Aggregate evidence counts | **Note N1** — actual 698, recorded 697 |

## PDSA and lessons

- **Plan:** re-run the required format, clippy/check, full test, strict parity,
  collection and Python gates; reproduce the lifecycle-disposition negative
  control on a copy; run a clean temporary-copy acceptance transition; verify
  the 43/15/79/192 invariants; keep the checkout read-only.
- **Do:** ran the gates and probes above, including an intentionally divergent
  lifecycle row and a merged-copy acceptance simulation.
- **Study:** the residual B4 is genuinely closed; every executable gate is
  green. The only surprises were a stale aggregate test total (698 vs 697) and
  my own first acceptance-copy harness artifacts, both diagnosed without a
  product change.
- **Act:** report no blocker, the count correction and the optional
  non-string-coverage strengthening; no source/test edits are within verifier
  authority. Reviewer round 2 and developer acceptance remain with their
  owners.

**Lesson candidate (English, for the orchestrator):** adding a required
negative-control test changes the aggregate test count, and evidence pinned to
the previous total can silently become inconsistent even when the suite is
green. Evidence: round 7 recorded 697 tests with 4 parity tests; round 8 adds
`lifecycle_surfaces_must_be_implemented_pass` and runs 698 with 5 parity tests,
while `implementation-evidence.md` still says 697. Cause confidence high.
Correction/result: reported as N1 with the per-binary delta (only
`test/parity.rs` changed 4 → 5). Prevention: derive the total from the executed
suite after the final test edit, and cross-check per-binary counts when a
control is added. Limits: Linux host, current snapshot; no hosted CI.

**Lesson candidate (English, for the orchestrator):** copy-based acceptance
simulations must preserve enough of the original environment for the tests
that inspect repository history or filesystem layout. Evidence: a fresh root
commit broke the recorded-commit ancestry test, and an output directory placed
inside the copy broke an export-refusal test; both passed after using preserved
history and out-of-tree artifacts. Cause confidence high. Correction/result:
reported as the acceptance-simulation note, not a blocker. Prevention: state
the copy preconditions (history/ancestry and out-of-tree generated output) in
the verifier procedure. Limits: local Linux copy only.

## Remaining unavailable checks and risks

- No upstream oracle re-capture, registry/fuzz regeneration or
  `isAvailableMember` source inspection (N4).
- No native Windows execution and no hosted CI; Windows-target checks are
  compile/clippy only.
- No full `test/differential.py` harness run (manual, oracle-dependent).
- The run `i13-verify` gate remains `pending`; only the orchestrator may record
  this report and advance the run. Developer acceptance was not requested or
  given here.
