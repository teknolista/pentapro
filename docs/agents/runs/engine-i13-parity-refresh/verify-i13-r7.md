# I13 independent verification — round 7 (`i13-verify-07`)

- Invocation: `i13-verify-07`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 20,
  state `VERIFY`; the `i13-verify` gate is still `pending` (only the
  orchestrator updates it).
- Verified snapshot, recomputed with
  `.agents/skills/software-factory/scripts/run_state.py scope` before and
  after the gates:
  - `all` `30816971863db771d4c55404d47401a89d640389847d567c0436b18715643e31`
  - `source` `f81c43bd0512cbb329acbc23c9d91ea78bd06e74ea56a9d12d617ebed182d412`
  - `change` `d4669d7cc6e6ca0b90a774dbc62fccf6df460fda9269233ac210657143780830`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. The run-record directory is excluded from the
  `all` scope, so writing this report did not change the exercised snapshot.
- Environment: Linux 6.8.0-155-generic x86_64; rustc/cargo 1.100.1; Python
  3.12.6; Node v26.15.0. Cargo ran with `CARGO_NET_OFFLINE=true`. Throwaway
  builds and probes live under `/tmp/opencode/i13-r7-*`.
- Host/model metadata: dispatched by the main-session orchestrator; observed
  session `ses_d8bc9cd1fffefxSPAbtDuMRzD1`, which matches the
  `i13-verify-07` dispatch event; provider `opencode-go`, observed model ID
  `deepseek-v4.1-flash`. The packet did not state a requested
  model/effort variant, and token/latency usage is unavailable; those fields
  remain unknown rather than inferred.
- Verdict: **FAIL — the five headline corrections are substantially closed and
  every executable gate I ran is green, but the remaining half of B4 is still
  unenforced: strict parity accepts a divergent lifecycle row even though
  I13-R12 requires all five lifecycle surfaces to be `implemented-pass`.
  Five non-blocking notes remain.**

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the
Git index were not modified. I did not commit, push, tag, release, deploy or
merge. Temporary copies, probe fixtures and logs live under
`/tmp/opencode/`; the project checkout was never edited by those probes. I did
not accept the run; developer acceptance remains pending.

## Scope and method

Focused re-verification of the corrections made after review round 1. I read
the review report, the current six pillar records and baseline, the run record,
`implementation-evidence.md`, `reference-safety.md`, the affected source and
tests, and re-ran the gates and targeted probes below. I did not repeat the
whole review; unrelated accepted behavior and earlier verifier rounds remain
inherited evidence for an unchanged premise, not fresh passes.

Test-integrity check: `test/i13.rs` contains 16 tests and `test/parity.rs`
contains 4; no `#[ignore]`, `should_panic`, disabled assertion, protected-test
edit or test-configuration manipulation was found. `test/i13.rs` is
`#![cfg(not(windows))]`, the recorded platform limit.

## Blocking finding

### B4 (residual). Strict parity checks lifecycle coverage, not the required `implemented-pass` disposition

- Severity: **P2**, blocking enforcement/evidence gap.
- Location: `test/parity.rs:691-700`; contract requirements in
  `pentapro/changes/openspec-parity-refresh/product.md` (I13-R12) and
  `project.md:164`/`:193`; overlay rows `I13-LIFE-CMD`, `I13-LIFE-SUB`,
  `I13-LIFE-AT`, `I13-LIFE-JSON`, `I13-LIFE-STORE`.
- Trigger: change one of the five lifecycle rows from `implemented-pass` to
  `implemented-divergence` with a non-empty `decision`. The strict-parity test
  only inserts the five keys into `covered_registry` and asserts presence, so
  the allowed-disposition check and decision check both pass.
- Expected: I13-R12 says “the five nested lifecycle surfaces (`lifecycle`,
  `lifecycle actions`, `--at`, `--json`, `--store`) must be `implemented-pass`;
  a divergence on any of them blocks the 2.3.0 facade claim.” The recursive
  gate must therefore fail for a divergent lifecycle row. The same contract
  also asks the gate to freeze the 43 matrix rows and 15 I13 requirements.
- Actual: on a copy of the current snapshot, I changed `I13-LIFE-JSON` to
  `implemented-divergence`/`probe-divergence`; strict parity still exited 0
  with 4 passed. No other check rejects it; `compat openspec version` is a
  static 2.3.0 target and does not consult the ledger. Evidence:
  `/tmp/opencode/i13-r7-probe-lifecycle-disposition.log`.
- Impact: a future ledger edit can label a lifecycle surface divergent while
  strict parity and the facade claim remain green, bypassing an explicit
  acceptance condition. The current ledger rows are all `implemented-pass`;
  this is a gate-enforcement defect, not a current data mismatch.
- Correction: in `test/parity.rs`, collect the five lifecycle rows by
  `surface_key` and assert `disposition == "implemented-pass"` (and no
  divergence decision), and add literal assertions for 43 I13 matrix behavior
  rows / 15 I13 requirements or an equivalent frozen count/hash. Add a negative
  unit control mirroring the divergent-row probe.

## Closure of the five review-round-1 blockers

| Review blocker | Result | Evidence |
| --- | --- | --- |
| B1 truncated resolved reference availability | **Closed as clarified** | `test/i13.rs::i13_reference_normalization_zero_specs_and_truncation` asserts the truncated member keeps `path`, has no `fetch`, appears under “Not available on this machine”, and is excluded from `--code-workspace`; `project.md:129` now pins the upstream `isAvailableMember` semantics. Product I13-R5 only promises an optional fetch recipe, so the clarification does not contradict the requirement. The upstream source was unavailable, so the `isAvailableMember` claim itself is accepted from the code/contract, not re-derived. |
| B2 reference-safety evidence and hostile assertions | **Closed in substance; one evidence note** | `reference-safety.md` names the real tests. `test/i13.rs::i13_references_are_rendered_and_json_keeps_raw_ids` asserts artifact XML escaping/one block, apply Markdown escaped root/summary and no raw breakout, context human escaped store/root and the invalid declared hostile ID, plus raw JSON IDs/root/summary. The stronger project.md exact-one apply/context assertions are still absent (non-blocking N2). |
| B3 wrong-family row acceptance | **Closed** | `row_family` derives the family from matrix/requirement, then requires owner and ID agreement (`test/parity.rs:204-244`); `wrong_family_row_is_rejected` passes. A copied overlay row `I13-FAKE-FAMILY` owned `I9` fails strict parity with “id family I13 disagrees with matrix/requirement family I9”. Evidence: `/tmp/opencode/i13-r7-probe-family.log`. |
| B4 baseline freeze | **Baseline closed; lifecycle disposition residual remains** | `BASELINE_COUNT = 79` and `BASELINE_SHA = 4c5525a…` are asserted (`test/parity.rs:33-34`, `:478-487`) and the baseline hash is over sorted `surface_key`/`kind`. Adding only an 80th baseline row fails count 80 vs 79 and the kind check; adding a registry surface + baseline row + updated overlay registry hash still fails the frozen count. Evidence: `/tmp/opencode/i13-r7-probe-baseline-only.log`, `/tmp/opencode/i13-r7-probe-baseline-full.log`. The lifecycle-disposition half is the blocking finding above. |
| B5 flow-style root lifecycle | **Closed** | `read_lifecycle` reads `document.root().as_mapping()` and `yaml::get(mapping, "lifecycle")` after parsing, independent of the line count (`src/compat/project_config.rs:545-590`). The flow-style fixture in `i13_lifecycle_null_digit_alias_and_process_sentinel` passes for `lifecycle actions` and `validate --all`; a manual probe reproduced both with exit 0. |

Also re-probed and verified: non-string lifecycle/action/trigger/action-field
keys are rejected with `invalid_lifecycle_config`; duplicate top-level
`lifecycle:` leaves `validate --changes` and `validate --specs` at exit 0 while
`validate --all` reports the duplicate and exits 1; `context
--code-workspace ../outside` is refused; and an existing symlinked parent is
refused.

## Non-blocking findings

### N1. The symlinked-parent containment guard misses a non-existent child under an existing symlink

- Severity: **P2 security, non-blocking for I13 acceptance** (pre-existing N4
  class, not a regression).
- Location: `src/compat/context_cmd.rs:209-215` and `:232-237`.
- Trigger: with `project/link` a symlink to an outside directory, run
  `context --code-workspace link/newdir/escape.code-workspace`. The immediate
  parent `project/link/newdir` does not exist, so `parent.exists()` is false,
  the canonical-parent check is skipped, `path.starts_with(root_path)` is true
  lexically, and `create_dir_all` follows the symlink and writes
  `outside/newdir/escape.code-workspace`. Exit 0.
- Expected: the correction claimed symlinked-parent escape is refused and the
  I9 outside-root matrix remains. The existing-parent case is refused; this
  deeper case is not.
- Correction: resolve/validate the nearest existing ancestor, reject any
  symlink component between the root and the target, or canonicalize after
  creating the parent and re-check containment before writing. Add negative
  tests for an existing symlinked parent and for a non-existent child below a
  symlinked component.
- Evidence: `/tmp/opencode/i13-r7-probes` manual probe; the current committed
  test only covers `../escaped.code-workspace` (`test/i13.rs:412-422`).

### N2. The project.md exact-one apply/context assertions are not committed

- Severity: **P3 evidence gap**.
- Location: `pentapro/changes/openspec-parity-refresh/project.md:110`;
  `test/i13.rs:307-309` and `:368`.
- Evidence: the test asserts `human.contains("Referenced stores")` and
  `apply.contains("### Referenced Stores")`, not exactly one section, and does
  not assert the absence of literal `<task>`/`</rules>`/`</referenced_stores>`
  lines in context human output. A manual hostile fixture produced exactly one
  section and no literal tag lines, so the current behavior matches the
  contract; the committed test does not lock it.
- Correction: add count/absence assertions to the hostile test.

### N3. Non-string lifecycle keys are rejected but have no committed test

- Severity: **P3 evidence gap**.
- Location: `src/compat/project_config.rs:613-615`, `:666-669`, `:683-686`,
  `:764-768`.
- Evidence: manual probes with `lifecycle: {1: x}`, a numeric action ID, a
  numeric action field and a numeric trigger key all exit 1 with
  `invalid_lifecycle_config`. No committed test exercises these branches; the
  lifecycle invalid-fixture lists use string keys only. The round-1 correction
  claimed behavior, and the behavior is present, but the test requested by N1
  was not added.

### N4. Verification/status records still quote stale aggregate counts

- Severity: **P3 record staleness** (partly orchestrator-owned).
- Evidence: `implementation-evidence.md` says strict parity has 3 tests and
  `cargo test` has 696 tests; the actual current result is 4 parity tests and
  697 total (the added `wrong_family_row_is_rejected` test accounts for the
  delta). `change.md:3`, `proof.md`, `process.md` and
  `engine-roadmap.md` still describe round 5/6 and a pending focused round.
  These are status records, not product behavior.
- Correction: update the records when the orchestrator records this round.
  The task prompt’s “696 total” expectation is stale; 697 is the observed
  result, with 16 `test/i13.rs` tests and 4 `test/parity.rs` tests.

### N5. The B1 upstream-availability rationale is not independently re-derived

- Severity: **P3 evidence limitation**.
- Evidence: the recorded `/tmp/opencode/openspec-upstream` build is absent, so
  I could not inspect upstream `isAvailableMember` directly. The project.md
  clarification, the code and the locked test agree; product I13-R5’s
  “optional fetch recipe” leaves the choice open. This is a residual evidence
  limit, not a contradiction.

## Commands and probes actually run

| # | Command/probe | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | all/source/change/HEAD equal the dispatch, before and after the gates |
| 2 | `CARGO_NET_OFFLINE=true cargo fmt --all --check` | exit 0 |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --all-targets --locked` | exit 0 |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **697 passed, 0 failed**; `test/i13.rs` 16 passed |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **4 passed** |
| 8 | `bash scripts/verify.sh` | exit 0; 797 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; inventory 66; 20 evaluation cases; Python 234 (skipped=1) + 14 + 26 + 15; Node 27 + 4 |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 10 | Flow-style lifecycle probe (`lifecycle actions`, `validate --all`) | both exit 0, action `a` and valid lifecycle item returned |
| 11 | Five non-string-key lifecycle probes | all exit 1 with `invalid_lifecycle_config` issues |
| 12 | Duplicate-lifecycle `validate --changes/--specs/--all` | changes 0, specs 0, all 1 with the duplicate message |
| 13 | Workspace `../escaped` and existing symlinked-parent probes | both exit 1; no outside file written |
| 14 | B3 copied wrong-family row, strict parity | exit 101; `id family I13 disagrees with matrix/requirement family I9` |
| 15 | B4 copied 80th baseline row, strict parity | exit 101; count 80 vs 79 and kind mismatch |
| 16 | B4 copied registry surface + baseline row + updated overlay hash | exit 101; frozen count 80 vs 79 |
| 17 | B4 lifecycle-row disposition probe | **exit 0; blocker reproduced** (`I13-LIFE-JSON` changed to `implemented-divergence`) |
| 18 | Fresh-copy acceptance transition: merge overlay (363 rows), remove overlay, strict parity; capability matrix `--check` | strict parity 4 passed; capability check exit 0 |
| 19 | Invariant read | base 290 + overlay 73 = 363 rows; 43 I13 matrix behavior rows; 15 I13 requirements; 79 baseline surfaces; baseline SHA `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 192 2.2.0 snapshot surfaces (SHA `c58d3c5e…`); 197 current registry surfaces; capability artifact 363 rows / 284 matrix rows / 0 open / 0 unresolved |
| 20 | `git diff --cached --stat`, `git rev-parse HEAD`, `git status` | index empty; HEAD unchanged; no repository edits by this verification |
| 21 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 20, state `VERIFY` |

## Acceptance-criteria trace (focused)

| Criterion | Result |
| --- | --- |
| 1 config/working-set matrix | B1 closed; B2 hostile apply/context closed in substance with N2 exact-one note; non-string lifecycle handling is behaviorally verified but untested (N3) |
| 2 lifecycle matrix | B5 flow-style closed; duplicate isolation and non-string-key rejection verified; non-string-key tests missing (N3) |
| 3 `instructions create` | Inherited behavior tests pass; no new finding |
| 4 apply/archive payloads | Hostile apply/archive rendering passes; no new finding |
| 5 `validate` | Duplicate-lifecycle isolation verified; unparseable-config forms pass in the committed test |
| 6 assets/version | Full suite, inventory and manifest checks pass; oracle re-capture remains unavailable |
| 7 ledger/parity | Baseline freeze and family checks closed; **lifecycle-disposition enforcement remains a blocker** |
| 8 gates before/after merge | Linux/Windows-target gates and `scripts/verify.sh` pass; temporary-copy merge strict parity and capability check pass; I did not repeat the full `scripts/verify.sh` on the merged copy |
| 9 no dependency/network/global write | No new crate/network/process surface observed; workspace symlink containment has the pre-existing N1 gap |
| 10 independent reports + developer acceptance | This verifier report exists; developer acceptance is pending and not given here |

## PDSA and lesson candidates

- **Plan:** re-run the required format, clippy/check, full test, strict parity,
  collection and Python gates; probe each review-round-1 correction,
  especially the negative controls for family, baseline and lifecycle; keep the
  project read-only.
- **Do:** ran the gates and targeted probes above, including throwaway copies
  for the B3/B4 attacks and the acceptance transition.
- **Study:** every executable gate is green and B1/B2/B3/B5 plus the baseline
  half of B4 are closed. The lifecycle-disposition half of B4 is still open:
  a divergent lifecycle row passes strict parity. The symlink containment
  correction also has a deeper non-blocking gap. The aggregate test counts in
  the implementation evidence are stale.
- **Act:** report the blocking residual and the non-blocking corrections; no
  source/test edits are within verifier authority. The implementer must add the
  lifecycle disposition assertion and the missing negative controls; the
  orchestrator must update status records and request review round 2.

**Lesson candidate (English, for the orchestrator):** A parity gate that
checks a required surface is *covered* but not its *disposition* can pass when
that surface is relabeled `implemented-divergence`, silently bypassing a
contract that says the surface must be `implemented-pass`. Evidence:
`I13-LIFE-JSON` was changed to `implemented-divergence`/`probe-divergence` on a
copy of the reviewed snapshot and `PENTAPRO_PARITY_STRICT=1` still exited 0
with 4 passed. Cause confidence high. Correction/result: reported as the
residual blocking B4 finding with the exact `test/parity.rs:691-700`
location. Prevention: assert the exact disposition for every surface whose
contract forbids divergence, and mirror each claimed guard with a negative
probe. Limits: Linux host, current snapshot, throwaway copy; no hosted CI or
upstream oracle build was available.

**Lesson candidate (English, for the orchestrator):** A containment guard that
canonicalizes only an existing immediate parent can still write outside the
root through an existing symlink when the child directory does not yet exist.
Evidence: `context --code-workspace link/newdir/escape.code-workspace` wrote
`outside/newdir/escape.code-workspace` with exit 0 in
`/tmp/opencode/i13-r7-probes`. Cause confidence high. Correction: reported as
non-blocking N1 with a nearest-existing-ancestor/symlink-component fix.
Prevention: test both existing and non-existent child paths under a symlink.
Limits: Linux-only POSIX fixture; this is a pre-existing I9-class gap, not an
I13 regression.

## Remaining unavailable checks and risks

- Oracle re-capture and `generate_completion_registry.mjs --check` were not
  re-run because the recorded `/tmp/opencode/openspec-upstream` build is absent;
  the committed manifest/registry hashes and Rust manifest tests remain the
  available evidence.
- Native Windows execution of the I13 paths was not available; only the
  Windows-target check/clippy is reported.
- Full `test/differential.py` oracle comparison was not run.
- Hosted CI, the reviewer round-2 decision and explicit developer acceptance
  remain outside this verification.
- The current ledger data is correct; the blocker is the strict-parity gate’s
  inability to reject a future divergent lifecycle row.
