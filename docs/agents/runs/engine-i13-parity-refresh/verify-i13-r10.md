# I13 independent verification — round 10 (`i13-verify-10`)

- Invocation: `i13-verify-10`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **24**,
  state **VERIFY**; the `i13-verify` gate remains `pending` and its evidence path
  is this report (only the orchestrator updates the gate).
- Verified snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before and
  after the checks:
  - `all` `260ba1af89c2eba89e6139dd7325a247868f3759dd6dd0a055ebe28db515bb32`
  - `source` `41da8f718b462aa6ddb84bd62684750f1c3432071b067c364c29d1b6ca679942`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. The run-record directory is excluded from the
  `all` scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran with `CARGO_NET_OFFLINE=true`. Throwaway
  fixtures, logs and the acceptance copy live under `/tmp/opencode/i13-r10-*`.
- Host/model metadata: observed session `ses_d8b786b53ffen9C11v1sSZd2fN`,
  equal to the `i13-verify-10` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`).
  The packet did not state a requested model/effort variant; token and latency
  usage are unavailable and remain unknown rather than inferred.
- Verdict: **FAIL — one blocking residual** plus non-blocking observations.
  Every requested executable gate is green, the five named round-9 reproductions
  now behave correctly, the previously absent regression tests are present in
  the snapshot, the dangling-symlink refusal works, strict parity and the
  temporary-copy acceptance simulation pass, and the 43/15/79/192 invariants
  hold. However, the pointer-only lifecycle detector is still a hand-written
  YAML scanner rather than a parser-derived check, and other valid YAML spellings
  of the same top-level key still bypass it and silently use the Store's
  lifecycle: a UTF-8 BOM at stream start, a `%YAML` directive before a flow root,
  and explicit-key (`? lifecycle`) block syntax. Those are detectable by the same
  YAML parser on a regular root, so `I13-R1`/`I13-R6`/`I13-R15` and
  `project.md:31` are still not satisfied for the full valid-input space.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. Probes, build logs and the temporary acceptance copy live under
`/tmp/opencode/`; the project checkout was not edited by them. I did not accept
the run; developer acceptance remains pending and belongs to the developer.

## Scope and method

This is a focused re-verification of the round-9 corrections: YAML-decoded
quoted lifecycle keys, `---`/`...` marker skipping in block and flow roots, the
shared scanner/forgiving text used by `read_config`, `read_store_pointer`,
`read_config_parse_error`, `read_lifecycle_for_root` and pointer-only detection,
and the regression tests that were previously claimed but absent. I read the
round-9 report, review round 2, the current contracts, run record,
implementation evidence, the affected source (`src/compat/project_config.rs`,
`src/compat/root.rs`, `src/compat/context_cmd.rs`), `test/i13.rs`, `test/parity.rs`,
the ledger/baseline data and the acceptance procedure. I re-ran the full
requested gate set, reproduced each named case, added independent
positive/negative probes (escaped `\uNNNN`/uppercase `\xNN`, comment-prefixed
`---`, single-quoted keys, indented flow, escaped-key duplicates, `instructions
create`), probed adjacent valid YAML prologue/explicit-key forms, and executed a
fresh temporary-copy acceptance transition.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**; no
`#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. The new pointer/flow/broken-alias/duplicate
cases were added inside the existing `i13_pointer_only_lifecycle_and_store_authority`
and `i13_validate_config_only_and_scope_isolation` bodies, which keeps the count
at 16 as recorded. `test/i13.rs` remains `#![cfg(not(windows))]`, the recorded
platform limit.

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout is still absent (see N4).

## Blocking finding

### R10-B1. The pointer-only lifecycle detector still misses valid YAML prologue and explicit-key spellings and silently substitutes the Store lifecycle

- Severity: **P2**, blocking.
- Cause and locations (current source):
  - `src/compat/project_config.rs:577-593` `first_significant` skips only
    whitespace, comments, `---` and `...`. It does not skip a UTF-8 BOM
    (`\u{feff}`) or a `%YAML` directive, so a BOM-prefixed flow root and a
    directive-prefixed flow root are classified as block roots.
  - `src/compat/project_config.rs:539-575` `block_lifecycle_ranges` derives the
    key from the raw text before the first `:` on a base-indent line. It does not
    strip a BOM glued to the key and cannot read an explicit-key entry
    (`? lifecycle` / `: {...}`), which has no key/value colon on the `?` line.
  - `src/compat/project_config.rs:492-533` `decode_yaml_key` trims only
    whitespace; a BOM remains part of the key, so `"\u{feff}lifecycle"` is not
    decoded to `lifecycle`.
  - `src/compat/project_config.rs:678-680` `top_level_lifecycle_count` and
    `:1146-1170` `pointer_repo_lifecycle_issue` depend on that scanner
    (`top_level_lifecycle_count(&text) > 0`), so a miss suppresses the
    pointer-only error; `read_lifecycle_for_root` then reads the Store config.
- Contract: product `I13-R1` (“a pointer-only repository config that also
  declares `lifecycle:` must fail … on lifecycle reads and the reserved
  operation reads”), `I13-R6` (pointer-only error text), `I13-R15` (pointer-only
  scope), and `project.md:31` (“a detectable `lifecycle:` key (including a broken
  alias that still exposes the key) is an error for lifecycle reads”). Review
  round 2 also recorded that pinned upstream uses a parsed AST
  (`hasLifecycleKey`/`topLevelLifecyclePairs`), so these are not out-of-model
  documents for the oracle.
- Actual evidence (current binary; fixtures under `/tmp/opencode/i13-r10`):
  1. **BOM + flow root pointer.** `\u{feff}{store: team, lifecycle: {...}}` in a
     pointer-only repo with a Store that has a `change.apply.before` `review`
     action: `lifecycle actions --store team --json` → exit **0** and the Store’s
     `review` action, not the pointer error. The same config on a regular root
     returns action `a`, proving the parser detects the lifecycle. Log:
     `/tmp/opencode/i13-r10/edge2.log` (`bom-flow-lifecycle`).
  2. **BOM + block pointer.** `\u{feff}lifecycle:\n  actions: []\nstore: team\n`
     → exit **0**, Store `review` action rather than the pointer error
     (`/tmp/opencode/i13-r10/edge4`). The regular-root form is read correctly
     (`edge5.log`), so the parser detects it.
  3. **`%YAML` directive + `---` + flow root pointer.**
     `%YAML 1.2\n---\n{store: team, lifecycle: {...}}` → exit **0**, Store
     `review` action (`/tmp/opencode/i13-r10/edge2.log`,
     `yaml-directive-flow`). The same document on a regular root returns action
     `a`.
  4. **Explicit-key pointer.** `? lifecycle\n: {actions: []}\nstore: team\n` →
     exit **0**, Store `review` action; `validate --all --store team` → exit
     **0** with `lifecycle` `valid: true` (`/tmp/opencode/i13-r10/edge4`). The
     regular-root explicit-key form returns action `a` (`edge5.log`).
  5. **Controls that now work:** escaped double-quoted flow/block keys
     (`\x6c`, `\u006c`, uppercase `\x6C`), `---`-prefixed flow roots (with and
     without a leading comment and Store lifecycle), broken-alias block/flow
     pointers, flow duplicate isolation on a regular root, indented flow, and a
     single-quoted `'lifecycle'` flow key all return the pointer error
     (`probes.log`, `edge.log`).
- Why the committed tests do not catch it: the new pointer loop
  (`test/i13.rs:632-662`) covers ordinary flow, `---` flow, escaped flow and
  escaped-block, and broken-alias block; the duplicate isolation is at
  `test/i13.rs:864-876`. No test uses a BOM, a `%YAML` directive or explicit-key
  syntax.
- Impact: a pointer-only repository can still have its lifecycle silently
  ignored and, when the Store has a lifecycle, silently replaced by the Store’s
  actions; `validate --all` then reports the Store’s block as the repo result.
  The failure mode is exactly the round-9 B1 class, reached through valid YAML
  spellings the current hand scanner does not normalize.
- Correction: derive top-level lifecycle presence from the parsed AST or the
  lenient top-level pair stream already recommended in review round 2 (tolerating
  duplicates and broken-alias key visibility), and use it for
  `top_level_lifecycle_count`/`forgiving_config_text` and
  `pointer_repo_lifecycle_issue`; or, at minimum, strip a leading BOM, skip
  `%YAML` directive lines before deciding block vs flow, and read explicit-key
  entries. Add committed tests for BOM, `%YAML` directive and explicit-key
  pointer forms (`lifecycle actions`, `validate --all`,
  `instructions create|apply`), then re-run the full suite and strict parity.
  Alternatively, amend `I13-R1`/`project.md:31`/the implementation evidence to
  state the exact accepted scanner grammar and exclude these forms explicitly;
  the contract currently says “detectable”, and the Engine parser detects them.

## Dispatched round-9 correction results (executed now)

| Item | Result |
| --- | --- |
| Escaped flow key `"\x6cifecycle"` pointer (Store without lifecycle) | **Pass**: exit 1, `invalid_lifecycle_config`, “only points at store 'team'”; `validate --all` exit 1 with the lifecycle item (`probes.log` a2) |
| Escaped flow key pointer with Store lifecycle | **Pass**: pointer error, not the Store `review` action (`probes.log` a3) |
| Escaped block key `"\x6cifecycle":` pointer | **Pass**: exit 1, pointer error (`probes.log` a4) |
| `---` + flow root pointer | **Pass**: exit 1, pointer error; with Store lifecycle still the pointer error, not substitution (`probes.log` a5/a6) |
| Broken-alias pointer block (`a: *missing`) and flow | **Pass**: both exit 1 with the pointer error (`probes.log` a7) |
| Flow duplicate regular root: `validate --changes` / `--specs` | **Pass**: both exit 0, zero items (`probes.log` a8) |
| Same root: `validate --all` and `lifecycle actions` | **Pass**: exit 1 with “Duplicate top-level 'lifecycle'” (`probes.log` a8) |
| Valid flow root lifecycle | **Pass**: `lifecycle actions --at change.apply.before` returns action `a`; `validate --all` marks lifecycle `valid: true` (`probes.log` a9) |
| Pointer-only flow ordinary (control) | **Pass**: lifecycle/validate pointer error (`probes.log` a1) |
| Escaped `\u006c` / uppercase `\x6C` / comment+`---` / escaped duplicates / single-quoted / indented flow | **Pass**: pointer error in every case (`edge.log`) |
| Escaped-key pointer `instructions create` | **Pass**: exit 0 with `lifecycleError.issues[0]` pointer text (`edge.log`) |
| Dangling-symlink `--code-workspace` | **Pass**: exit 1, “target is a symbolic link”, outside target not created; happy path writes a valid workspace (`probes.log` a10/a11) |
| New regression tests present in the snapshot | **Pass (with N1 wording note)**: escaped flow/block, `---` flow, broken-alias block, flow duplicate isolation are asserted in `test/i13.rs`; the file is a tracked working-tree modification, not a new Git commit |

## Non-blocking observations

- **N1. “Committed” tests are present in the snapshot, not in a commit.** HEAD
  is still `fb50024…`; `test/i13.rs` is ` M` in `git status`. Publication and
  commit are explicitly not authorized for this change, so the dispatch’s
  “committed tests” is accurate only in the sense of tests present in the
  exercised working-tree snapshot. Record that distinction in the evidence.
- **N2. Single-quoted key wording.** `decode_yaml_key` correctly does not decode
  backslash escapes inside single-quoted YAML keys (only `''`), so the dispatch
  wording “double/single-quoted keys (including `\xNN`/`\uNNNN`)” should not be
  read as claiming single-quoted backslash decoding. The observed single-quoted
  `'lifecycle'` control passes.
- **N3. Record/status consistency.** `change.md:3` still says verifier round 8;
  `process.md` T10a/T10b are unchecked; the run record still points
  `i13-t10-verify` evidence at `verify-i13-r9.md`. These are orchestrator record
  updates, not product behavior.
- **N4. Recorded oracle/build artifacts remain unavailable.** The recorded local
  oracle checkout is absent, so asset re-capture, the completion-registry
  `--check`, fuzz-fixture regeneration, the full differential harness and a
  rebuilt upstream oracle were not re-run. Committed assets, strict parity and
  the local collection gates pass; this inherited limitation is unchanged.
- **N5. Native Windows execution and hosted CI remain unavailable.** Windows was
  verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N6. Coverage gap for the residual class.** No committed test covers BOM,
  `%YAML` directive or explicit-key syntax; see the blocking correction.

## Commands and gates actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after this report |
| 2 | `CARGO_NET_OFFLINE=true cargo fmt --all --check` | exit 0, no output |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --all-targets --locked` | exit 0 (`clippy-linux.log`) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`check-windows.log`) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --target x86_64-pc-windows-msvc` | exit 0 (`clippy-windows.log`) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`test.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit **0**; 801 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`verify-sh.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`py-trio.log`) |
| 10 | Named round-9 reproductions (`/tmp/opencode/i13-r10/probes.sh`) | all pass; table above (`probes.log`) |
| 11 | Additional escaped/flow probes (`edge.sh`) | all pass; `\u006c`, uppercase hex, comment+`---`, single-quoted, indented, escaped duplicates, `instructions create` (`edge.log`) |
| 12 | BOM/directive/explicit-key probes (`edge2.sh`, `edge4`, `edge5`) | **Fail**: pointer error suppressed and Store lifecycle returned (`edge2.log`, `edge4`, `edge5.log`) |
| 13 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r10/accept`) | merge 2.3.0 base + overlay → **363 rows**, overlay removed, capability matrix/release notes regenerated **byte-identical** to the recorded artifacts (`Source commit fb50024…`, `Ledger rows: 363`); fresh commit `de0211b`; strict parity **5 passed**; `scripts/verify.sh` exit **0** (Python 234 skipped=2, 14, 26, 15; Node 27 and 4); logs `accept-parity.log`, `accept-verify.log` |
| 14 | Independent invariants | I13 matrix **43** rows; I13 requirements **15**; baseline **79** surfaces, SHA-256 `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 2.2.0 snapshot **192** surfaces, SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; merged rows **363**; current registry identity matches the overlay hash |
| 15 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version **24**, state `VERIFY` |
| 16 | `git diff --cached --name-only`, `git status --porcelain`, `git rev-parse HEAD` | index empty; HEAD unchanged; no source/test/asset/ledger edits by this verification |

The acceptance copy’s two Python skips are the expected post-merge state:
`test_negative_control_missing_i13_family_is_visible` skips because the overlay is
already merged, and one optional `agy`/`codex` CLI test skips. The normal
checkout’s single skip is the optional CLI. These are not failures.

## Reviewed hashes and evidence preservation

- Exercised `all`: `260ba1af89c2eba89e6139dd7325a247868f3759dd6dd0a055ebe28db515bb32`.
- Exercised `source`: `41da8f718b462aa6ddb84bd62684750f1c3432071b067c364c29d1b6ca679942`.
- Exercised `change`: `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`.
- HEAD: `fb50024a1e50b4175b1cce97041696f766cf276c`.
- The `all` scope excludes `docs/agents/runs/`; this report therefore does not
  invalidate the exercised hash. Unaffected earlier-round evidence for unchanged
  assets, baseline and parity data remains preserved.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only lifecycle error on lifecycle/create/apply/archive reads | **Gap (R10-B1)**: ordinary block/flow, quoted, indented, escaped-key, `---` and broken-alias forms pass; BOM, `%YAML` directive and explicit-key forms still silently use the Store |
| I13-R6 pointer-only error; invalid lifecycle must not block `validate --changes/--specs`; `validate --all` reports it | **Pass for the committed forms**: flow duplicate isolation is green for `--changes/--specs` and reported by `--all`; BOM/explicit-key pointer `validate --all` wrongly stays green (R10-B1) |
| I13-R15 pointer-only scope | **Gap** for the same BOM/directive/explicit-key forms (R10-B1) |
| I13-R12 43 I13 matrix rows / 15 requirements / 79-surface baseline / 192-surface 2.2.0 snapshot | **Pass** — independent counts and hashes agree; strict parity and merged-copy parity pass |
| I13-R12 acceptance merge (overlay to 2.3.0 base, overlay removed, snapshot kept, capability artifacts generated, `verify.sh` green) | **Pass** — fresh temporary-copy simulation; generated artifacts byte-identical |
| Round-9 B1/B2 closure (escaped keys, `---` flow roots, committed tests) | **Substantially closed**: the named forms and tests now pass; the hand scanner retains the BOM/directive/explicit-key residual (R10-B1) |
| Dangling-symlink `--code-workspace` refusal | **Pass** — refused with exit 1, no target file; positive path intact |
| Test integrity | **Pass** — 16 I13 + 5 parity tests, no ignore/skip/weakening |

## PDSA and lesson candidates

- **Plan:** re-run fmt, Linux/Windows clippy/check, the full suite, strict
  parity, `scripts/verify.sh` and the Python trio; reproduce the five named
  round-9 cases; probe adjacent valid YAML spellings; run a fresh temporary-copy
  acceptance transition; verify the 43/15/79/192 invariants.
- **Do:** all gates passed; all named reproductions passed; the new tests are
  present; independent adjacent probes exposed BOM, `%YAML` directive and
  explicit-key misses; the acceptance simulation reproduced the recorded
  artifacts byte-for-byte.
- **Study:** the round-9 correction is real for the enumerated forms and the
  evidence now matches the test bodies. The remaining defect is architectural:
  the pointer/forgiving path still uses a hand scanner rather than the parsed
  AST, so valid YAML spellings remain a bypass class. This is the same failure
  mode the reviewer described, not a new behavior area.
- **Act:** report R10-B1 to the implementer/orchestrator with the exact locations
  and test gaps; no source or test edits are within verifier authority. If the
  team decides these forms are out of scope, amend the contract/evidence to say
  so explicitly instead of leaving the general “detectable” claim.

**Lesson candidate (English, for the orchestrator):** A hand-written YAML
top-level-key scanner must either normalize the full prologue (UTF-8 BOM,
`%YAML` directives, document markers) and explicit-key syntax, or derive the
key set from the parsed AST/top-level pair stream; patching one spelling at a
time leaves the same silent-store-substitution failure. Evidence: on the round-10
snapshot a pointer-only repo with `\u{feff}{store: team, lifecycle: {...}}`,
`%YAML 1.2\n---\n{...}`, `\u{feff}lifecycle:` or `? lifecycle` returned the
Store’s `review` action and exit 0, while the same documents on a regular root
returned action `a`; escaped-key and `---` controls now correctly reported the
pointer error. Cause confidence high. Correction/result: R10-B1; the fix should
use parsed-AST presence (as review round 2 recommended) or an explicitly
documented scanner grammar. Prevention: test the YAML prologue forms and
explicit keys alongside escaped keys, and assert on a regular root that the
parser sees the same key. Limits: Linux host, current snapshot, local probes; no
rebuilt oracle.

**Lesson candidate (English, for the orchestrator):** When a workflow separates
the exercised working-tree snapshot from Git publication, “committed tests” is
an ambiguous claim; verify both the file contents and the Git state. Evidence:
`test/i13.rs` now contains the required regression cases, but HEAD is unchanged
and the file is an uncommitted tracked modification (publication explicitly not
authorized). Cause confidence high. Correction/result: treat “present in the
tested snapshot” as the criterion and say so in the evidence; reserve
“committed” for an actual revision. Prevention: diff the test file against the
prior snapshot and record the snapshot identity and Git state together. Limits:
local checkout only.

## Remaining unavailable checks and risks

- The recorded oracle checkout `/tmp/opencode/openspec-upstream` is absent, so
  asset re-capture, completion-registry `--check`, fuzz-fixture regeneration, the
  full differential harness and a rebuilt upstream oracle were not re-run.
- Native Windows execution, hosted CI, the `i13-review`/`i13-verify` gate updates
  and run-record/event persistence remain outside this verification.
- The BOM/directive/explicit-key probes are Linux/POSIX-only YAML-file probes;
  the behavior is platform-independent source logic, but no Windows run
  reproduces them.
- This report does not accept the change; developer acceptance remains pending.
