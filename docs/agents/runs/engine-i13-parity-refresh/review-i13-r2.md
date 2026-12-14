# I13 independent review — round 2 (`i13-review-02`)

- Invocation: `i13-review-02`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **22**,
  state **REVIEW**; task `i13-t10-review` is running and the `i13-review` gate
  remains `pending` (only the orchestrator updates it).
- Reviewed snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before
  and after the checks:
  - `all` `bab4d900530c653f57e72f88caaf2f0bb4aa1df8ee87a316e79161b87a2c9107`
  - `source` `bced37d4b3db4929f89efaaee67a4628056088e1f879a634e3e4a5b14f85dbf4`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. The run-record directory is excluded from the
  `all` scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`. Cargo ran with
  `CARGO_NET_OFFLINE=true`; throwaway probes live under `/tmp/opencode/i13-r2-*`.
- Host/model metadata: observed session `ses_d8ba7856fffe3FyMt1777J4cWx`,
  matching the `i13-review-02` dispatch event; provider `opencode-go`; observed
  model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`). The packet did not state a
  requested model/effort variant; token and latency usage are unavailable and
  remain unknown rather than inferred.
- Verdict: **FAIL — one blocking finding remains (B5 residual) and several
  non-blocking notes.** Round-1 B1–B4 are substantively closed and all
  executable gates I ran are green, but the flow-style lifecycle correction did
  not reach the pointer-only or forgiving/duplicate-detection paths. A valid
  flow-style `lifecycle:` in a pointer-only repository is still silently
  ignored, and a flow-style duplicate/recovery case still misclassifies the
  document. The direct flow-style read test alone does not close the round-1
  blocker.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified. I did not commit, push, tag, release, deploy or merge.
Probes, build logs and the modified copies used for parity negative controls
live under `/tmp/opencode/`; the project checkout was never edited by them. I
re-fetched the pinned upstream source files from GitHub read-only to verify
`isAvailableMember`, `readLifecycleConfigForRoot`/`hasLifecycleKey` and
`parseConfigYaml`; the recorded local oracle checkout remains unavailable. I did
not accept the run; acceptance belongs to the developer.

## Scope and method

Focused re-review of the corrections to the five round-1 blockers. I read the
round-1 report, the current six pillar records, the run record and implementation
evidence, `reference-safety.md`, the affected source (`project_config.rs`,
`context_cmd.rs`, `references.rs`, `root.rs`, `instructions_cmd.rs`,
`validate_cmd.rs`), `test/i13.rs`, `test/parity.rs`, the baseline and ledger
rows, and the verifier reports r7 and r8. I did not repeat unrelated I9/I12
behavior review; those remain inherited evidence where unchanged.

The correction subject was the line-oriented lifecycle detection. I therefore
probed the direct flow-style reader, the pointer-only path, the forgiving
`validate` pre-check, duplicate keys, broken aliases, indented/escaped keys and
the context workspace guard, in addition to re-running the full gates.

## Blocking finding

### B5-residual. The flow-style correction did not reach the pointer-only and forgiving lifecycle paths; valid flow-style lifecycle declarations are still silently ignored or misclassified

- Severity: **P2**, blocking.
- Root cause and locations:
  - `src/compat/project_config.rs:486-536`: `is_lifecycle_key_line` /
    `split_lifecycle` / `top_level_lifecycle_count` still recognize only
    top-level keys that begin a line at column zero. They do not recognize a
    flow mapping whose `lifecycle` key is inline
    (`{store: team, lifecycle: {...}}`), an indented root mapping, an escaped
    key (`"\x6cifecycle"`), or a document that fails to parse but still exposes
    the key (broken alias).
  - `src/compat/project_config.rs:958-999`:
    `pointer_repo_lifecycle_issue` uses
    `top_level_lifecycle_count(&text) > 0` and also discards a failed
    `load_optional_document(...).ok()`; a flow-style or broken-alias pointer
    lifecycle is therefore not detected.
  - `src/compat/root.rs:278-293` and `:668-673`: `read_store_pointer` and
    `read_config_parse_error` fall back to the same line-based
    `forgiving_config_text`; a flow-style duplicate lifecycle is not stripped
    before the parse/duplicate check.
  - By contrast, `src/compat/project_config.rs:545-598` (`read_lifecycle`) was
    correctly moved to `document.root().as_mapping()` +
    `yaml::get(mapping, "lifecycle")`; that is why the direct flow-style test
    passes while the surrounding paths remain broken.
- Contract: product `I13-R1` (a pointer-only repo config that declares
  `lifecycle:` must fail with an actionable error on lifecycle/operation reads),
  `I13-R6` (pointer-only error; invalid lifecycle must not block
  `validate --changes`/`--specs`), `I13-R15` (pointer-only scope), and
  `project.md:31` (“a detectable `lifecycle:` key (including a broken alias that
  still exposes the key) is an error for lifecycle reads”) plus
  `project.md:201` (isolation). The pinned upstream
  `src/core/lifecycle.ts` `readLifecycleConfigForRoot`/`hasLifecycleKey` and
  `src/core/project-config.ts` `topLevelLifecyclePairs`/`parseConfigYaml` use a
  parsed AST, not line starts; the local reader now diverges on these paths.
- Actual evidence (all on copies/fixtures under `/tmp/opencode`, current
  binary):
  1. **Valid flow-style pointer lifecycle silently ignored.**
     Pointer-only repo config
     `{store: team, lifecycle: {actions: {ignored: {instructions: Ignored.}},
     triggers: [{on: change.apply.before, action: ignored, mode: auto}]}}`,
     Store config without lifecycle:
     `lifecycle actions --store team --json` → `{"hooks": []}`, exit 0;
     `validate --all --store team --json` → `items: []`, exit 0;
     `instructions create --store team --json` → root only, exit 0. Expected:
     the “only points at store 'team'” error for all three lifecycle surfaces.
     Evidence: `/tmp/opencode/i13-r2-probe2` and
     `/tmp/opencode/i13-r2-probes.log`.
  2. **The same pointer with a Store lifecycle substitutes the Store lifecycle.**
     With the Store config containing a `change.apply.before` action,
     `lifecycle actions --store team --json` returns the Store’s `review`
     action and exit 0 instead of the pointer error.
     Evidence: `/tmp/opencode/i13-r2-probe`.
  3. **Broken-alias pointer lifecycle silently ignored.**
     Pointer config `store: team` with
     `lifecycle: {actions: {a: *missing}}` (the exact case
     `project.md:31` says must remain detectable) resolves the Store and
     `lifecycle actions` returns `hooks: []`, exit 0; `validate --all` emits no
     lifecycle item. Upstream `hasLifecycleKey` explicitly parses the AST so a
     broken alias still exposes the key. Evidence:
     `/tmp/opencode/i13-r2-alias`.
  4. **Flow-style duplicate lifecycle becomes a store-pointer failure.**
     Pointer config
     `{store: team, lifecycle: {...}, lifecycle: {...}}` makes `context --json`
     exit 1 with `invalid_store_pointer` and `root: null`; it should resolve the
     Store and report the lifecycle problem without masquerading as a pointer
     error (`project_config.rs:264-270` comment and `project.md:31`).
     Evidence: `/tmp/opencode/i13-r2-rootdup`.
  5. **Flow-style duplicate lifecycle blocks unrelated validation.**
     Regular-root config
     `{schema: spec-driven, lifecycle: {...}, lifecycle: {...}}` makes
     `validate --changes --json` exit 1 with `unparseable_config`. The committed
     block-style duplicate test expects `--changes`/`--specs` to remain green
     (`test/i13.rs:798-810`); the flow form does not. Evidence:
     `/tmp/opencode/i13-r2-dup`.
- Why the current tests do not catch it: the only pointer test
  (`test/i13.rs::i13_pointer_only_lifecycle_and_store_authority`,
  `test/i13.rs:580-662`) writes a block-style pointer config
  (`test/i13.rs:589-593`); the only flow-style test
  (`i13_lifecycle_null_digit_alias_and_process_sentinel`,
  `test/i13.rs:1437-1452`) exercises a regular root and the direct
  `read_lifecycle` path; the duplicate-isolation test uses block style
  (`test/i13.rs:798-810`). The direct reader is genuinely fixed, but the
  correction was test-shaped for the pointer/forgiving consumers.
- Impact: a pointer-only repository can have its lifecycle silently ignored,
  or silently replaced by the Store’s lifecycle; a broken-alias config is
  accepted silently; a duplicate lifecycle can fail root resolution or unrelated
  validation. This contradicts the core I13 lifecycle and lifecycle-isolation
  claims and the pointer-only error guarantee.
- Correction: derive the top-level lifecycle key set from a parsed AST or a
  lenient document representation (the upstream `topLevelLifecyclePairs`
  approach, including duplicate-key tolerance and broken-alias key visibility)
  for `top_level_lifecycle_count`/`forgiving_config_text` and
  `pointer_repo_lifecycle_issue`; do not rely on `line.starts_with` for these
  paths. Preserve the direct parsed-mapping read and the block-style duplicate
  recovery. Add committed tests for a flow-style pointer-only lifecycle
  (`lifecycle actions`, `validate --all`, `instructions create|apply`),
  a broken-alias pointer, an indented-root/escaped-key pointer/direct form, and
  flow-style duplicate isolation (`validate --changes`/`--specs` green,
  `validate --all` invalid, root resolution still works). Re-run the full suite,
  strict parity and `scripts/verify.sh`.

## Closure of the round-1 blockers

| Blocker | Result | Evidence |
| --- | --- | --- |
| B1 truncated reference availability | **Closed.** The local behavior matches pinned upstream: `working-set.ts::isAvailableMember` requires `path !== undefined && status.length === 0`; `assembleWorkingSet` omits `fetch` when status is non-empty; `printHumanWorkingSet` lists the store under “Not available”; `buildCodeWorkspaceJson` skips it. `member_from_entry`/`print_human` and the workspace loop implement the same rules, and `test/i13.rs:1361-1389` locks path retained, fetch omitted, human note and workspace exclusion. `project.md:129` records the clarification. The recorded local oracle build is absent, but the pinned commit source was fetched read-only from GitHub. | `src/compat/context_cmd.rs:296-308`, `:339-346`, `:372-397`; `test/i13.rs:1361-1389`; upstream `working-set.ts` (URL below) |
| B2 reference-safety evidence/tests | **Closed in substance.** `reference-safety.md` now names the real tests; `i13_references_are_rendered_and_json_keeps_raw_ids` asserts hostile artifact XML/summary/invalid ID, hostile apply Markdown with no raw breakout, context human escaping and invalid declared ID, raw JSON IDs/root/spec id/summary, exact-one sections and the fetch recipe. The remaining evidence note is non-blocking N2. | `test/i13.rs:263-387`; `reference-safety.md:7-24`; `cargo test --test i13` |
| B3 wrong-family parity | **Closed.** `row_family` derives the family from matrix/requirement, requires owner agreement and (when prefixed) ID agreement; a copied overlay row `I13-FAKE-FAMILY` owned `I9` now fails strict parity at `test/parity.rs:561`; the committed `wrong_family_row_is_rejected` unit exercises the same guard. | `test/parity.rs:204-244`, `:561`, `:865-891`; `/tmp/opencode/i13-r2-copy` probe |
| B4 baseline freeze and lifecycle dispositions | **Closed.** The 79-surface count and canonical SHA-256
(`4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`) match an independent recomputation over sorted `surface_key\tkind\n` rows; adding an 80th baseline row fails count 80 vs 79; a copied `I13-LIFE-JSON` changed to `implemented-divergence` fails the always-run `lifecycle_disposition_problem`; the 43 I13 matrix rows and 15 requirements are frozen and agree. | `test/parity.rs:33-34`, `:383-415`, `:503-522`, `:714-722`, `:894-923`; `/tmp/opencode/i13-r2-copy` probes |
| B5 flow-style lifecycle | **Not closed; blocking residual.** The direct flow-style `read_lifecycle` path is fixed and tested, but the pointer-only and forgiving/duplicate paths still use line-oriented detection. See the blocking finding above. | `project_config.rs:486-543`, `:980`; `root.rs:280`, `:668`; `/tmp/opencode/i13-r2-probes.log` |

## Non-blocking findings

### N1. `context --code-workspace` still follows a dangling symlink target outside the root

- Severity: **P2 security, non-blocking for I13 acceptance** (pre-existing at
  HEAD; not introduced by the I13 correction).
- Location: `src/compat/context_cmd.rs:231-244`. The symlink-target refusal is
  gated by `path.exists()`, which is false for a dangling symlink; `fs::write`
  then follows the link and creates the outside target.
- Evidence: in `/tmp/opencode/i13-r2-ws/project`, a
  `dangling.code-workspace -> /tmp/opencode/i13-r2-ws/outside.code-workspace`
  symlink; `context --code-workspace dangling.code-workspace` exited 0 and
  created `/tmp/opencode/i13-r2-ws/outside.code-workspace`. The same
  `if path.exists()` gate exists at HEAD (`git show HEAD:src/compat/context_cmd.rs`),
  so I did not raise it as an I13 regression.
- Correction: inspect `symlink_metadata` regardless of `exists`, and refuse or
  open with `O_NOFOLLOW`/after-canonicalization; add a dangling-target test.
  The round-1 lexical `../outside` and round-7 symlink-ancestor cases are fixed
  and tested (`test/i13.rs:413-439`); this is the remaining target-symlink
  variant.

### N2. B2 evidence does not directly assert the raw JSON diagnostic message or the context-human literal-tag absence

- Severity: **P3 evidence gap**.
- `test/i13.rs:307-314` asserts exactly one `Referenced stores` section and the
  escaped store root/ID, but not `!human.contains("<task>")` /
  `</rules>` / `</referenced_stores>` as `project.md:110` states. The escaped
  assertions do catch a total escaping regression for the tested fields; the
  explicit negative is missing.
- `test/i13.rs:302-304` asserts the raw invalid ID and the diagnostic code, but
  not the raw diagnostic `message`; the message embeds the hostile ID
  (`src/compat/references.rs:291-295`). `project.md` says JSON keeps raw
  diagnostics.
- Correction: add the direct negative/raw assertions; no behavior change is
  currently observed.

### N3. Non-string top-level/trigger lifecycle keys have behavior evidence but no committed test

- Severity: **P3 coverage**.
- `test/i13.rs:559-570` asserts the non-string action-ID branch only. The
  top-level `lifecycle` key and `triggers[]` key branches are rejected in
  `src/compat/project_config.rs:613-617`, `:765-769` and were probed by the
  verifier, but no committed assertion locks them. This was r8 N2; not blocking.

### N4. Implementation evidence still pins the pre-review change/all hashes

- Severity: **P3 record accuracy**.
- `implementation-evidence.md:3-6`: source `bced37d4…` (current) and HEAD
  `fb50024…` (current), but change `d4669d7…` and all `008b6ba…`; the reviewed
  snapshot is change `66efd4…` / all `bab4d90…`. The test counts are current
  (698 total / 16 I13 / 5 parity, `implementation-evidence.md:16`). The change
  difference is change-scope record text, not source; the orchestrator should
  update the evidence snapshot reference (and `process.md` T10a/T10b status) at
  acceptance. `change.md` and `proof.md` already say verifier round 8 / reviewer
  round 2 pending.

### N5. Asset provenance still lacks the lockfile hash and per-file dist/checkout origin

- Severity: **P3 evidence** (carried from round 1 N5).
- `asset-source.json` and `registry-source.json` record version, commit, dist
  tree hash, Node version and manifest/registry hash, but not the lockfile hash
  or which captured files came from `dist` versus the checkout’s committed
  `skills/`/`schemas/`, although `production.md:74`, `project.md:156` and
  `proof.md:62` ask for both. Add them or narrow the contract/evidence wording.

### N6. Ledger evidence locators remain file-level and sometimes point at a test that does not cover the row

- Severity: **P3 evidence** (carried from round 1 N6).
- `parity-ledger-i13.json` uses `test:test/i13.rs` style locators; the parity
  test only asserts non-emptiness (`test/parity.rs:602-611`). For example
  `I13-VERSION` points at `test/parity.rs`, while the 2.3.0 assertion is in
  `test/i13.rs`; `I13-COMPLETION` points at `test/integrations.rs`, while the
  completion registry/help assertions are elsewhere. A `test:<file>::<name>`
  locator would make future coverage gaps visible. Not a current behavior
  defect.

### N7. Contract-directory discovery still has no negative control for both/absent/zero/multiple matches

- Severity: **P3 test evidence** (carried from round 1 N9).
- `test/parity.rs:265-296` asserts exactly one active/archived contract, but no
  unit exercises both present, both absent, zero archive matches or multiple
  archive matches. `scripts/tests/test_capability_matrix.py` has a missing-I13
  family control, not the discovery matrix `project.md` requires.

### N8. `instructions archive` still bypasses schema/workflow validation

- Severity: **P3 behavior/contract note** (carried from round 1 N3).
- `src/compat/instructions_cmd.rs:285-289` handles the archive branch before
  `workflow_status`/`resolve_schema`. Probe
  `/tmp/opencode/i13-r2-archive`: a change with `schema: nonexistent` fails
  `instructions apply` with “Unknown schema”, but
  `instructions archive --change demo --json` exits 0. I13-R14 lists three
  consumer-visible changes; this is a fourth, read-only change. Confirm/document
  it or restore the schema/workflow check; add a test for the chosen behavior.

### N9. Source comments still describe the pinned 2.2.0 state formats

- Severity: **P3 documentation** (carried from round 1 N10).
- `src/compat/store/mod.rs:3`, `src/compat/integrations/adapters.rs:3` and
  `src/compat/list_cmd.rs:3` still say 2.2.0 while the compatibility target is
  2.3.0. Documentation only.

## Test integrity and authority

- `test/i13.rs` contains 16 tests and `test/parity.rs` 5; no `#[ignore]`,
  `should_panic`, disabled assertion or test-configuration manipulation was
  found. `test/i13.rs` is `#![cfg(not(windows))]`, the recorded platform limit.
  The capability-matrix `skipTest` only activates after the I13 overlay is
  merged, the intended post-acceptance state.
- The new guards are real assertions, not tautologies: the family check is
  exercised by a failing copied row, the baseline count/hash by an 80th row, and
  the lifecycle disposition by a copied divergent row. The committed tests are
  strengthened, not weakened. The two B5 gaps above are missing coverage, not
  deleted or bypassed tests.
- I did not edit protected tests, the Git index, `run.json` or `events.jsonl`,
  and did not commit, push, tag, release, deploy or merge. This report is the
  only repository file I wrote.

## Commands and probes actually run

| # | Command/probe | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; after writing this report the run-directory exclusion keeps `all` unchanged |
| 2 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` 16, `test/parity.rs` 5; log `/tmp/opencode/i13-r2-test.log` |
| 3 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`parity_ledger_matches_the_pinned_inventory`, `registry_flattening_includes_nested_lifecycle_flags`, `baseline_excludes_lifecycle_and_any_new_missing_surface_is_visible`, `wrong_family_row_is_rejected`, `lifecycle_surfaces_must_be_implemented_pass`) |
| 4 | `cargo test --locked --test i13 i13_pointer_only_lifecycle_and_store_authority` and `... i13_lifecycle_null_digit_alias_and_process_sentinel` | 1 + 1 passed |
| 5 | `bash scripts/verify.sh` | exit **0**; 799 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; inventory 66; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4; log `/tmp/opencode/i13-r2-verify2.log` |
| 6 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 7 | `cargo fmt --all --check`; `cargo clippy --all-targets --locked` | exit 0; no diagnostics |
| 8 | Copied wrong-family row + strict parity (`/tmp/opencode/i13-r2-copy`) | exit 101; `row I13-FAKE-FAMILY id family I13 disagrees with matrix/requirement family I9` |
| 9 | Copied 80th baseline row + strict parity | exit 101; count 80 vs 79 (and a baseline-kind mismatch), as expected |
| 10 | Copied divergent lifecycle row + strict parity | exit 101; `lifecycle surface lifecycle actions --json has disposition implemented-divergence (must be implemented-pass)` |
| 11 | B5 pointer-only flow-style lifecycle (`/tmp/opencode/i13-r2-probe2`) | **bug reproduced**: `lifecycle actions` → `hooks: []` exit 0; `validate --all` → `items: []` exit 0; `instructions create` → root only exit 0 |
| 12 | B5 pointer-only flow-style lifecycle with Store lifecycle (`/tmp/opencode/i13-r2-probe`) | **bug reproduced**: Store `review` lifecycle returned, exit 0 |
| 13 | B5 broken-alias pointer (`/tmp/opencode/i13-r2-alias`) | **bug reproduced**: `hooks: []`, exit 0; no pointer error |
| 14 | B5 flow-style duplicate lifecycle pointer (`/tmp/opencode/i13-r2-rootdup`) | **bug reproduced**: `context` → `invalid_store_pointer`, `root: null`, exit 1 |
| 15 | B5 flow-style duplicate lifecycle regular root (`/tmp/opencode/i13-r2-dup`) | **bug reproduced**: `validate --changes` → `unparseable_config`, exit 1; `lifecycle actions` reports a parse error rather than the pinned duplicate message |
| 16 | Dangling-symlink `--code-workspace` probe (`/tmp/opencode/i13-r2-ws`) | **pre-existing security gap**: exit 0, wrote `/tmp/opencode/i13-r2-ws/outside.code-workspace` |
| 17 | Pinned upstream source fetch (read-only) | `working-set.ts`, `context.ts`, `references.ts`, `lifecycle.ts`, `project-config.ts`, `root-selection.ts` at `1cd87c4…`; confirms B1 semantics and the AST-based lifecycle/pointer behavior |
| 18 | `git diff --cached --name-only`, `git status --porcelain`, `git rev-parse HEAD`; `run_state.py check` | index empty; HEAD unchanged; no source edits by this review; record version 22, state REVIEW |

## Evidence counts and documentation consistency

- The requested counts are confirmed: **698 total**, **16 `test/i13.rs`**, **5
  `test/parity.rs`**. `implementation-evidence.md:16` records the same.
- B1/B2/B3/B4 evidence is now substantively consistent. `reference-safety.md`
  names real tests; the baseline hash recomputes to the pinned value; the
  lifecycle and family negative controls fail under mutation.
- Stale records: `implementation-evidence.md:3-6` still pins change `d4669d7…` /
  all `008b6ba…` while the reviewed snapshot is change `66efd4…` / all
  `bab4d90…`; `process.md` T10a/T10b remain unchecked while the run record has
  verification done and review running. These are orchestrator record updates,
  not product behavior.
- The asset provenance contract items (lockfile hash, dist/checkout origin) are
  still absent from `asset-source.json`/`registry-source.json` (N5).

## Acceptance-criteria trace (focused)

| Criterion | Result |
| --- | --- |
| 1 config/working-set matrix | **Pass for B1/B2**: upstream `isAvailableMember` semantics locked; hostile artifact/apply/context assertions present; N2 evidence note |
| 2 lifecycle matrix | **Gap**: B5 residual — pointer-only flow-style/broken-alias lifecycle silently ignored; flow duplicate isolation missing |
| 3 `instructions create` | Pass for the committed regular-root cases; the pointer-only flow-style lifecycleError case is part of B5 |
| 4 apply/archive payloads | Pass for the committed cases; archive schema/workflow bypass remains N8 |
| 5 `validate` | **Gap** for flow-style duplicate isolation (B5); block-style isolation and unparseable-whole-doc cases pass |
| 6 assets/version | Local manifest/hash/version checks pass; oracle re-capture unavailable; provenance N5 |
| 7 ledger/parity | **Pass**: B3 family guard, B4 baseline count/hash, 43/15 counts, lifecycle `implemented-pass` and negative controls |
| 8 gates before/after merge | Local full suite, strict parity, verify.sh and Python gates pass; the r8 temporary-copy acceptance simulation is inherited, not repeated in this review |
| 9 no dependency/network/global write | No new crate or runtime network/subprocess surface observed; dangling-symlink target gap is pre-existing (N1) |
| 10 independent reports + developer acceptance | This reviewer report exists; developer acceptance is pending and not given here |

## PDSA and lesson candidates

- **Plan:** re-review the five round-1 blockers and the round-7/8 corrections on
  the current snapshot; verify each claimed guard with a negative control; run
  the full Rust suite, strict parity, `scripts/verify.sh` and focused probes;
  keep the checkout read-only.
- **Do:** ran the gates above, copied the parity data to `/tmp` for the family,
  baseline and lifecycle negative controls, and probed direct, pointer-only,
  duplicate, broken-alias and indented/flow lifecycle forms plus the workspace
  symlink target. Fetched the pinned upstream source read-only for the
  `isAvailableMember` and `hasLifecycleKey` semantics.
- **Study:** B1–B4 are genuinely closed; the baseline hash and counts are
  correct; the direct flow-style lifecycle reader works. The correction is
  incomplete for the pointer-only and forgiving paths because those still use
  the line-based `split_lifecycle`. A valid flow-style pointer lifecycle is
  silently ignored, a broken alias is missed, and a flow duplicate can fail
  root resolution or unrelated validation. The dangling-symlink target is a
  pre-existing security gap.
- **Act:** report the B5 residual as blocking and the notes above; no source or
  test edits are within reviewer authority. The implementer must replace the
  line-based pointer/forgiving detection with AST/top-level-pair detection and
  add the missing regression tests; the orchestrator must update the stale
  implementation snapshot/status records before a developer acceptance
  decision.

**Lesson candidate (English, for the orchestrator):** When a reader is fixed by
switching one path to a parsed mapping, any other path that still detects the
same key from line starts remains blind to flow-style, indented, escaped and
broken-alias YAML. Evidence: on the current snapshot a pointer-only repo with
`{store: team, lifecycle: {...}}` returned `hooks: []`/no lifecycle item with
exit 0, and a broken-alias `lifecycle` was likewise ignored, while the direct
flow-style reader test passed. Cause confidence high. Correction/result:
reported as the blocking B5 residual with the exact `split_lifecycle`,
`top_level_lifecycle_count` and pointer-guard locations. Prevention: derive
lifecycle key presence/stripping from a parsed AST or top-level pair list
(including duplicate-key tolerance) and test every consumer (direct, pointer,
forgiving validate, duplicate recovery), not only the reader test. Limits:
Linux host, current snapshot, local probes; no hosted CI or recorded oracle
build.

**Lesson candidate (English, for the orchestrator):** A symlink-refusal check
gated on `path.exists()` does not protect a dangling target symlink; `fs::write`
follows it and creates the outside file. Evidence: a dangling
`dangling.code-workspace` under the root wrote `/tmp/.../outside.code-workspace`
with exit 0; the same gate exists at HEAD, so it is pre-existing. Cause
confidence high. Correction/result: reported non-blocking N1 with the probe.
Prevention: inspect `symlink_metadata` independently of existence and refuse or
open with `O_NOFOLLOW`; add a dangling-target test. Limits: POSIX fixture,
Linux only.

## Remaining unavailable checks and risks

- The recorded local oracle build `/tmp/opencode/openspec-upstream` is absent;
  asset re-capture, completion-registry `--check`, fuzz-fixture regeneration and
  the full differential harness were not re-run. I verified the relevant pinned
  source semantics from the `1cd87c4…` GitHub raw files instead; this is source
  inspection, not a rebuilt oracle.
- Native Windows execution was not run; the r8 Windows-target compile/clippy
  evidence is inherited. The pointer/flow bug is platform-independent; the
  dangling-symlink fixture is POSIX.
- Hosted CI, the `i13-review` gate update, run-record/event persistence and
  explicit developer acceptance remain outside this review.
- The current strict-parity and collection gates are green; they do not cover the
  B5 pointer/forgiving probes, which is why the blocking finding stands.

## No acceptance

I did not accept the run or the change. The findings above are for the
implementer and orchestrator; only the developer may accept the result. The
reviewed snapshot is the `bab4d900…` / `bced37d4…` / `66efd4…` /
`fb50024…` set stated at the top; any fix requires a new snapshot and a focused
re-review.
