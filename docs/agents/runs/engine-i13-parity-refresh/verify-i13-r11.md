# I13 independent verification — round 11 (`i13-verify-11`)

- Invocation: `i13-verify-11`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **25**,
  state **VERIFY**; the `i13-verify` gate remains `pending` with this report as
  its evidence path (only the orchestrator updates the gate).
- Verified snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before and
  after the checks:
  - `all` `a4e0c39936abe3a8d8c3a5467d653ffe762e5d4c97b7382396342e78609740f6`
  - `source` `5e72ae7a2a82063cafae2204c655d8ad581efa6005d975974707db04e9a13898`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran with `CARGO_NET_OFFLINE=true`. Probes,
  logs, the acceptance copy and its target live under `/tmp/opencode/i13-r11/`.
- Host/model metadata: observed session `ses_d8b68f610ffeH9NKN4NcAf7gVT`,
  equal to the `i13-verify-11` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`).
  The packet did not state a requested model/effort variant; token and latency
  usage are unavailable and remain unknown rather than inferred.
- Verdict: **FAIL — one blocking residual** plus non-blocking observations.
  Every dispatched gate is green (fmt, Linux clippy, Windows check+clippy, full
  suite 698, strict parity 5, `scripts/verify.sh`, Python trio), the five named
  round-10 reproductions now behave correctly, the new pointer/regular-root
  tests are present for BOM, `%YAML`+`---` and explicit keys, the dangling
  symlink refusal and the temporary-copy acceptance simulation pass, and the
  43/15/79/192/363 invariants hold. However, the pointer/forgiving path is still
  a hand-written scanner, and other valid YAML spellings of the same top-level
  key still bypass it and silently use the Store lifecycle: key properties
  (`&k lifecycle:`, `!!str lifecycle:`, `? &k lifecycle`), and a flow mapping
  whose key is separated from its `:` by a comment and line break. The parser
  resolves all four on a regular root, so `I13-R1`/`I13-R6`/`I13-R15` and
  `project.md:31` are still not satisfied for the full valid-input space.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r11/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the round-10 correction: scanner normalization of a
leading BOM, `%` directives and `---`/`...` markers, explicit-key recognition in
block and flow roots, and the new pointer/regular-root regression tests. I read
the round-10 report, review round 2, the current contract (`product.md` I13-R1,
I13-R6, I13-R12, I13-R15; `project.md:31`), run record, implementation evidence,
the affected source (`src/compat/project_config.rs`), `test/i13.rs`,
`test/parity.rs`, the parity baseline/snapshot and the acceptance procedure. I
re-ran the full requested gate set, reproduced every named round-10 probe,
added independent valid-YAML probes around the corrected grammar, executed a
fresh temporary-copy acceptance transition, and recomputed the invariants.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**;
no `#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. The new pointer cases are inside
`i13_pointer_only_lifecycle_and_store_authority` (`test/i13.rs:632-667`), and the
new regular-root cases are inside
`i13_lifecycle_null_digit_alias_and_process_sentinel` (`test/i13.rs:1524-1541`),
so the count stays 16. `test/i13.rs` is still an untracked working-tree file
(`??`), not a commit (see N6).

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout is still absent (N4).

## Blocking finding

### R11-B1. Key properties and flow key/colon comments still bypass the pointer-only lifecycle detector and silently substitute or ignore the Store lifecycle

- Severity: **P2**, blocking (same failure class as R10-B1).
- Cause and locations (current source):
  - `src/compat/project_config.rs:496-541` `decode_yaml_key` strips only a
    leading `?` and surrounding whitespace, then decodes quoted scalars. It does
    not remove YAML node properties, so a key node written `&k lifecycle` or
    `!!str lifecycle` decodes to the literal `"&k lifecycle"`/`"!!str lifecycle"`
    instead of `lifecycle`.
  - `:547-593` `block_lifecycle_ranges` takes the raw text before the first `:`
    on a base-indent line and recognizes only `?`+key explicit entries. It
    therefore misses an anchored or tagged key and `? &k lifecycle`.
  - `:614-674` `flow_lifecycle_ranges` resets `entry_start` when a comment ends
    at a newline (`:628-634`), so `{store: team, lifecycle # c\n: {...}}` loses
    the key before `finalize_flow_entry` sees the colon; `finalize_flow_entry`
    (`:676-690`) also inherits the property-blind decoding.
  - `:696-698` `top_level_lifecycle_count` and `:727-749`
    `forgiving_config_text` consume that scanner, and `:1164-1206`
    `pointer_repo_lifecycle_issue` gates the error on
    `top_level_lifecycle_count(&text) > 0`. A miss returns `None`, so
    `read_lifecycle_for_root` (`:1154-1162`) reads the Store config.
- Contract: product `I13-R1` (pointer-only repo that declares `lifecycle:` must
  fail on lifecycle reads and the reserved operation reads), `I13-R6`
  (pointer-only error; invalid lifecycle must not block unrelated validation;
  `validate --all` reports it), `I13-R15` (pointer-only error is limited to
  those reads, but must occur there), and `project.md:31` ("a detectable
  `lifecycle:` key (including a broken alias that still exposes the key) is an
  error for lifecycle reads"). Review round 2 recorded that the pinned upstream
  uses a parsed AST (`hasLifecycleKey`/`topLevelLifecyclePairs`), which exposes
  the key as `lifecycle` regardless of anchor/tag properties or comments.
- Actual evidence (current binary; fixtures under `/tmp/opencode/i13-r11/`,
  logs `edge.log`, `edge3.log`, `anchor-op.log`):
  1. **Anchored block key pointer.** Pointer config
     `store: team\n&k lifecycle:\n  actions: []\n` with a Store `review` action:
     `lifecycle actions --store team --json` → exit **0** with Store `review`;
     `validate --all --store team --json` → exit **0**, lifecycle
     `"valid": true`; `instructions apply --change demo --store team --json` →
     exit **0** with Store `review` and **no** `lifecycleError`. The same key on
     a regular root (`schema: spec-driven\n&k lifecycle: …`) returns action
     `a`, proving the parser sees `lifecycle`.
  2. **Tagged block key pointer.** `!!str lifecycle:` → `lifecycle actions`
     exit **0** with Store `review`; regular root returns action `a`.
  3. **Flow key with comment before the colon.** Pointer config
     `{store: team, lifecycle # c\n: {actions: []}}` → `lifecycle actions`
     exit **0** with Store `review`; `validate --all` → exit **0** with
     `"valid": true`; regular root returns action `a`.
  4. **Explicit key with an anchor.** `store: team\n? &k lifecycle\n: {actions:
     []}\n` → `lifecycle actions` exit **0** with Store `review`; regular root
     returns action `a`.
  5. **Dispatched forms pass.** BOM flow/block, `%YAML`+`---` flow,
     BOM+directive, double BOM, directive+comment, explicit block/flow
     (`? lifecycle`, `? "lifecycle"`, `?lifecycle`, `? "\\x6cifecycle"`),
     BOM+explicit and comment+BOM block all return the pointer error; the same
     documents on a regular root return action `a` (see the correction table).
- Why the committed tests do not catch it: the pointer loop
  (`test/i13.rs:632-667`) and regular-root loop (`:1524-1541`) cover BOM,
  `%YAML`+`---`, escaped quoted keys and explicit keys, but no anchored/tagged
  key and no flow key/colon comment. There is also no combined BOM+directive or
  double-BOM test (those forms pass, see N2).
- Impact: a pointer-only repository using one of these valid spellings has its
  lifecycle silently ignored, or silently replaced by the Store lifecycle when
  the Store has one; `instructions apply` then returns Store guidance with no
  `lifecycleError`, and `validate --all` reports the Store block as valid. This
  is the same silent-store-substitution failure as R10-B1.
- Correction: derive top-level lifecycle presence from the parsed AST or the
  lenient top-level pair stream already recommended in review round 2
  (key-node value comparison, duplicate tolerance, broken-alias visibility) and
  use it for `top_level_lifecycle_count`/`forgiving_config_text` and
  `pointer_repo_lifecycle_issue`; or, at minimum, strip YAML key properties
  (anchor/tag) in `decode_yaml_key` and preserve a flow entry key across
  comments/newlines before the colon. Add committed tests for anchored, tagged,
  explicit-anchored and flow comment-before-colon pointer forms
  (`lifecycle actions`, `validate --all`, `instructions create|apply`) and their
  regular-root action-`a` controls, then re-run the full suite and strict
  parity. Alternatively amend `I13-R1`/`project.md:31`/the implementation
  evidence to name the exact accepted scanner grammar and exclude node
  properties/comments explicitly; the pinned parser detects them, so that would
  weaken the “detectable” parity claim.

## Dispatched round-10 correction results (executed now)

| Item | Result |
| --- | --- |
| Pointer BOM + flow root (Store has `review`) | **Pass**: exit 1, `invalid_lifecycle_config`, “only points at store 'team'”; `validate --all` exit 1 `"valid": false` (`probes.log`, `validate-probe.log`) |
| Pointer BOM + block root | **Pass**: pointer error; `validate --all` exit 1 (`probes.log`, `validate-probe.log`) |
| Pointer `%YAML 1.2` + `---` + flow root | **Pass**: pointer error; `validate --all` exit 1 (`probes.log`, `validate-probe.log`) |
| Pointer explicit block `? lifecycle` / `: {...}` | **Pass**: pointer error; `validate --all` exit 1; `instructions create` exit 0 with `lifecycleError` pointer text (`probes.log`, `validate-probe.log`, `op-probe.log`) |
| Pointer explicit flow `{store: team, ? lifecycle: …}` | **Pass**: pointer error; `validate --all` exit 1 (`probes.log`, `validate-probe.log`) |
| Pointer BOM + directive + `---` flow (independent combination) | **Pass**: pointer error (`edge3.log`) |
| Pointer double BOM flow | **Pass**: pointer error (`edge3.log`) |
| Pointer directive + comment + `---` flow | **Pass**: pointer error (`edge3.log`) |
| Pointer BOM + explicit block; comment + BOM block; `? "\\x6cifecycle"` | **Pass**: pointer error in each (`edge3.log`) |
| Regular-root BOM flow/block, `%YAML`+`---`, explicit block/flow | **Pass**: action `a` (`probes.log`; tests `test/i13.rs:1524-1541`) |
| Escaped flow/block keys, `---` flow, comment+`---`, single-quoted, indented flow, uppercase `\x6C`, `\u006c` | **Pass**: pointer error in every control (`probes.log`) |
| Broken-alias block/flow pointer | **Pass**: pointer error (`probes.log`) |
| Flow duplicate isolation on regular root | **Pass**: `validate --changes`/`--specs` exit 0; `validate --all`/`lifecycle actions` exit 1 “Duplicate top-level 'lifecycle'” (`probes.log`) |
| Dangling-symlink `--code-workspace` | **Pass**: exit 1, “target is a symbolic link”, outside target not created; happy path writes the workspace (`probes.log`) |
| New regression tests present | **Pass (snapshot only)**: 16 I13 tests include the pointer/regular-root BOM, `%YAML`+`---`, escaped-key and explicit-key cases; `?? test/i13.rs`, HEAD unchanged (N6) |

## Non-blocking observations

- **N1. Cached Cargo results.** Linux clippy, Windows check and Windows clippy
  exited 0 but reused fresh fingerprints (“Finished … in 0.14s/0.15s/0.11s”).
  The full `cargo test --locked` run compiled and executed the current source
  (698 tests), so the checked tree is the exercised tree; a clean rebuild of
  clippy was not repeated.
- **N2. Coverage gap for the residual class.** No committed test uses anchored
  or tagged keys, an explicit anchored key, a flow key/colon comment, a
  combined BOM+directive stream or a double BOM. The latter two pass in probes;
  the property/comment forms fail (R11-B1).
- **N3. Record/status consistency.** `change.md:3` still says verifier round 8;
  `process.md` T10a/T10b are unchecked; `run.json` still points
  `i13-t10-verify` at `verify-i13-r10.md` with `next_action` round 11 pending;
  the `i13-verify` gate is pending. These are orchestrator record updates, not
  product behavior.
- **N4. Recorded oracle/build artifacts remain unavailable.** The recorded local
  oracle checkout is absent, so asset re-capture, the completion-registry
  `--check`, fuzz-fixture regeneration, the full differential harness and a
  rebuilt upstream oracle were not re-run. Committed assets, strict parity and
  the collection gates pass; this inherited limitation is unchanged.
- **N5. Native Windows execution and hosted CI remain unavailable.** Windows was
  verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N6. “Committed” remains “present in the tested snapshot”.** HEAD is
  `fb50024…`; `test/i13.rs` is untracked and `test/parity.rs` is a tracked
  modification. Publication is explicitly not authorized for this change.
- **N7. Acceptance simulation is a temporary copy.** It establishes the
  merge/removal/generation invariants but is not a commit, push, merge, release
  or deployment.

## Commands and gates actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after this report |
| 2 | `CARGO_NET_OFFLINE=true cargo fmt --all --check` | exit 0, no output |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --all-targets --locked` | exit 0 (`clippy-linux.log`; cached fingerprint) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`check-windows.log`; cached) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --target x86_64-pc-windows-msvc` | exit 0 (`clippy-windows.log`; cached) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`test.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit **0**; 802 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`verify-sh.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`py-trio.log`) |
| 10 | Dispatched probe set (`/tmp/opencode/i13-r11/probes.sh`) | all pass; table above (`probes.log`) |
| 11 | Pointer `validate --all` for BOM/flow/block/directive/explicit forms (`validate-probe.sh`) | exit 1, `"valid": false`, pointer error in each (`validate-probe.log`) |
| 12 | Reserved operation reads for BOM/directive/explicit pointer (`op-probe.sh`) | `instructions create` exit 0 with `lifecycleError` pointer text (`op-probe.log`) |
| 13 | Independent adjacent-YAML probes (`edge.sh`, `edge2.sh`, `edge3.sh`, `anchor-op.sh`) | **Fail**: anchored/tagged/comment forms bypass; all other forms and regular-root controls correct (`edge.log`, `edge3.log`, `anchor-op.log`) |
| 14 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r11/accept`) | merge 2.3.0 base + overlay → **363 rows**; overlay removed; capability matrix/release notes regenerated **byte-identical** to the recorded artifacts (`Source commit fb50024…`, `Ledger rows: 363`, `Unresolved 0`); strict parity **5 passed**; `scripts/verify.sh` exit **0** (Python 234 skipped=2, 14, 26, 15; Node 27 and 4); logs `accept-parity.log`, `accept-verify.log` |
| 15 | Independent invariants | I13 matrix **43** behavior rows; I13 requirements **15**; baseline **79** surfaces, rendered-line SHA-256 `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 2.2.0 snapshot **192** surfaces, file SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; merged rows **363** |
| 16 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version **25**, state `VERIFY` |
| 17 | `git diff --cached --name-only`, `git status --porcelain`, `git rev-parse HEAD` | index empty; HEAD unchanged; no source/test/asset/ledger edits by this verification |

The acceptance copy’s two Python skips are the expected post-merge state
(`test_negative_control_missing_i13_family_is_visible` and one optional
CLI test); the normal checkout’s single skip is the optional CLI. Neither is a
failure.

## Reviewed hashes and evidence preservation

- Exercised `all`: `a4e0c39936abe3a8d8c3a5467d653ffe762e5d4c97b7382396342e78609740f6`.
- Exercised `source`: `5e72ae7a2a82063cafae2204c655d8ad581efa6005d975974707db04e9a13898`.
- Exercised `change`: `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`.
- HEAD: `fb50024a1e50b4175b1cce97041696f766cf276c`.
- The `all` scope excludes `docs/agents/runs/`; this report therefore does not
  invalidate the exercised hash. Unaffected earlier-round evidence for unchanged
  assets, baseline and parity data remains preserved.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only lifecycle error on lifecycle/create/apply/archive reads | **Gap (R11-B1)**: ordinary/quirky dispatched forms pass; anchored/tagged key, explicit anchored key and flow key/colon comment still silently use the Store, including `instructions apply` with no `lifecycleError` |
| I13-R6 pointer-only error; invalid lifecycle must not block `validate --changes/--specs`; `validate --all` reports it | **Gap for the same forms**: pointer `validate --all` wrongly exits 0/`valid: true` (R11-B1); dispatched forms correctly exit 1; flow duplicate isolation is green for `--changes/--specs` and reported by `--all` |
| I13-R15 pointer-only scope | **Gap** for the same forms (R11-B1); dispatched forms correctly emit `lifecycleError` only on the reserved reads |
| I13-R12 43 I13 matrix rows / 15 requirements / 79-surface baseline / 192-surface 2.2.0 snapshot / 363 merged rows | **Pass** — independent counts and hashes agree; strict parity and the merged-copy parity pass |
| I13-R12 acceptance merge (overlay to 2.3.0 base, overlay removed, snapshot kept, artifacts generated, `verify.sh` green) | **Pass** — fresh temporary-copy simulation; generated artifacts byte-identical |
| Round-10 B1 closure (BOM, `%YAML` directive, explicit keys, tests) | **Substantially closed**: every named form and the combinations now return the pointer error and regular-root action `a`; the scanner retains the key-property/comment residual (R11-B1) |
| Dangling-symlink `--code-workspace` refusal | **Pass** — exit 1, no target file; positive path intact |
| Test integrity | **Pass** — 16 I13 + 5 parity tests, no ignore/skip/weakening; coverage gap noted (N2) |

## PDSA and lesson candidates

- **Plan:** re-run fmt, Linux/Windows clippy/check, the full suite, strict
  parity, `scripts/verify.sh` and the Python trio; reproduce the five named
  round-10 cases; probe adjacent valid YAML spellings around the corrected
  grammar; run a fresh temporary-copy acceptance transition; recompute the
  43/15/79/192/363 invariants.
- **Do:** all gates passed; all named reproductions passed; the new tests are
  present; independent probes exposed anchored/tagged/comment spellings that
  still bypass; the acceptance simulation reproduced the recorded artifacts
  byte-for-byte.
- **Study:** the round-10 correction is real and tested for the enumerated
  forms, including combinations. The remaining defect is the same architectural
  one round 10 named: the pointer/forgiving path compares hand-scanned lexemes,
  while the parser (and the pinned upstream AST) sees a `lifecycle` key through
  node properties and comments. Enumerating spellings one round at a time keeps
  leaving a valid-input bypass.
- **Act:** report R11-B1 with exact locations and test gaps; no source or test
  edits are within verifier authority. If the team chooses to bound the grammar
  rather than use the AST, the contract/evidence must say so explicitly instead
  of retaining the general “detectable” claim.

**Lesson candidate (English, for the orchestrator):** A hand-written YAML
top-level-key detector must be derived from the parsed AST or must normalize the
whole key node (anchor/tag properties, explicit `?` markers, quoting/escapes and
flow comments), not just the prologue and plain spelling; otherwise each fix
round closes named examples while another valid spelling still silently replaces
a pointer-only lifecycle. Evidence: on the round-11 snapshot
`&k lifecycle:`, `!!str lifecycle:`, `? &k lifecycle` and
`{store: team, lifecycle # c\n: {...}}` on a pointer-only config returned the
Store’s `review` action with exit 0 (and `validate --all` `valid: true`,
`instructions apply` without `lifecycleError`), while the same documents on a
regular root resolved action `a`; all BOM/directive/explicit/escape controls now
report the pointer error. Cause confidence high. Correction/result: R11-B1;
prefer AST-derived presence (as review round 2 and the pinned upstream
`hasLifecycleKey` do). Prevention: keep a corpus of valid YAML spellings for the
same key and assert parser-vs-scanner agreement, including prologue, explicit
keys, escapes, node properties and flow comments. Limits: Linux host, current
snapshot, local probes; no rebuilt oracle.

**Lesson candidate (English, for the orchestrator):** A correction dispatch that
lists “BOM/directive/explicit-key” examples can be fully implemented and tested
while the underlying grammar class remains open; verification should test the
class (key-node variants) rather than only the reported examples. Evidence: the
round-11 tests and probes pass every named form, yet four unlisted valid
spellings still bypass the pointer error. Cause confidence high.
Correction/result: R11-B1 remains. Prevention: state the fix objective as a
grammar invariant (“the scanner's key set equals the parser's top-level key
set”) and add a differential corpus test. Limits: local checkout only; upstream
oracle unavailable.

## Remaining unavailable checks and risks

- The recorded oracle checkout `/tmp/opencode/openspec-upstream` is absent, so
  asset re-capture, completion-registry `--check`, fuzz-fixture regeneration, the
  full differential harness and a rebuilt upstream oracle were not re-run.
- Native Windows execution, hosted CI, the `i13-review`/`i13-verify` gate updates
  and run-record/event persistence remain outside this verification.
- The valid-YAML probes are Linux/POSIX-only file probes; the behavior is
  platform-independent source logic, but no Windows run reproduces them.
- This report does not accept the change; developer acceptance remains pending.
