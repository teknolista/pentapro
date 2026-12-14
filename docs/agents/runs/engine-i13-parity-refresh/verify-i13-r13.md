# I13 independent verification — round 13 (`i13-verify-13`)

- Invocation: `i13-verify-13`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **27**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates the gate.
- Verified snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks (and again after writing this report):
  - `all` `8bf9e7b699191c44d7a727f38d4a370aef9afaefdfb1a178a0de75b23b8ed4b5`
  - `source` `d57a7942a80a87720f8ce1001c2d9e926a3cc763b47fc54b98dea3acbb86f757`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran with `CARGO_NET_OFFLINE=true`. Probes,
  logs and the acceptance copy live under `/tmp/opencode/i13-r13/`.
- Host/model metadata: observed session `ses_d8b43ba00ffeCWq1z2eJSQnnSi`,
  equal to the `i13-verify-13` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`).
  The packet did not state a requested model/effort variant; token and latency
  usage are unavailable and remain unknown rather than inferred.
- Verdict: **FAIL — one blocking residual** plus non-blocking observations.
  The dispatched round-12 correction is real and effective for tags on the
  `lifecycle` scalar key: pointer-only `!<tag:yaml.org,2002:str> lifecycle:` and
  `!local lifecycle:` now fail with “only points at store 'team'” on
  `lifecycle actions` / `validate --all`, and the reserved
  `instructions create|apply` reads return `lifecycleError`; regular roots
  resolve action `a`; mixed tagged/plain duplicates stay green on
  `validate --changes/--specs` and are rejected on `--all`/`lifecycle actions`;
  every prior anchored/tagged/flow-comment/explicit/BOM/directive/escaped/
  broken-alias form passes; dangling-symlink refusal and the acceptance
  transition/invariants hold. However, tag unwrapping is implemented only for
  **scalar keys**. A valid tagged **root mapping** (`!<tag:yaml.org,2002:map>`
  or `!local`) still bypasses `as_mapping()`, so a pointer-only repository
  silently uses the Store lifecycle (or treats itself as the nearest root) and
  a regular root silently ignores its lifecycle. This is the same silent
  failure class as R12-B1 and contradicts I13-R1 and the “all YAML spellings”
  claim.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r13/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the round-12 correction: `yaml::scalar_str` unwraps
`YamlOwned::Tagged`, `yaml::get` and the lifecycle key lookups use it, the
parsed lifecycle count iterates keys semantically, and committed tests cover
verbatim/local tagged keys plus mixed tagged/plain duplicates. I read the round-12
report, implementation evidence, run record, contract (`product.md`
I13-R1/I13-R6/I13-R7/I13-R8/I13-R9/I13-R10/I13-R12; `project.md:31`), the
affected source (`src/compat/yaml.rs`, `src/compat/project_config.rs`,
`src/compat/root.rs`, `src/compat/view.rs`), `test/i13.rs` and `test/parity.rs`.
I re-ran the full requested gate set, reproduced the dispatched forms and all
prior forms, probed adjacent tag positions (root mapping, tagged value, nested
tagged keys, tag handles, tag+anchor), executed a fresh temporary-copy
acceptance transition, recomputed the 43/15/79/192/363 invariants, and fetched
the pinned upstream predicate plus the pinned `yaml` 2.8.3 node-identity source
read-only to confirm the parity expectation.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**;
no `#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. The new pointer tagged cases are inside
`i13_pointer_only_lifecycle_and_store_authority` (`test/i13.rs:648-651`); the
regular-root tagged cases are in
`i13_lifecycle_null_digit_alias_and_process_sentinel` (`test/i13.rs:1553-1554`);
the mixed local-tag duplicate is at `test/i13.rs:890-903`.
`src/compat/project_config.rs`, `test/i13.rs`, `test/parity.rs` and the other
I13 working-tree files remain untracked or modified (`??`/`M`), not commits
(N7).

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout is still absent (N6).

## Blocking finding

### R13-B1. Tag unwrapping covers scalar keys only; a tagged root mapping (and a tagged lifecycle value) still bypasses `as_mapping()`, so valid `lifecycle:` documents are silently ignored or silently served from the Store

- Severity: **P2**, blocking (same silent-failure class as R12-B1).
- Cause and locations (current source):
  - `src/compat/yaml.rs:110-113` `mapping()` and every caller use
    `node.as_mapping()`. Saphyr stores a tagged mapping as
    `YamlOwned::Tagged(tag, inner)`; `as_mapping()` returns `Some` only for
    `Value(Mapping)` and `None` for `Tagged`. The new `scalar_str`
    (`yaml.rs:131-138`) fixes keys only; there is no equivalent
    tag-unwrapping mapping accessor.
  - `src/compat/project_config.rs:731-748` `parsed_lifecycle_count` starts at
    `document.root().as_mapping()`; a tagged root yields count `0`.
  - `src/compat/project_config.rs:842-847` `read_lifecycle` returns
    `LifecycleRead::Unconfigured` when the root is tagged.
  - `src/compat/project_config.rs:1228-1259` `pointer_repo_lifecycle_issue`
    uses `document.root().as_mapping()` for both `store` and `lifecycle`; a
    tagged root yields `(None, false)` and no pointer error. The scanner
    fallback (`forgiving_config_text`) only runs on `Err(_)`; saphyr parses the
    tagged document successfully, so it is never consulted.
  - `src/compat/project_config.rs:222-226` `parse_config` returns the “not a
    valid YAML object” warning path for a tagged root, dropping `schema`,
    `store` and other fields.
  - `src/compat/root.rs:301-313` `read_store_pointer` returns an empty pointer
    for a tagged root, so root selection does not follow `store:` either.
  - `src/compat/project_config.rs:868-872` `parse_lifecycle` rejects a tagged
    lifecycle **value** mapping with “lifecycle must be a mapping …”. The
    pinned upstream `isMap` is node-type based and would treat it as a map, so
    this is a parity divergence, but it fails closed with an explicit error
    rather than silently substituting; the silent cases are the tagged root
    paths above.
  - `src/compat/view.rs:824,845` use the same `document.root().as_mapping()`
    pattern for view/config reads (not the lifecycle source of truth).
- Contract: product `I13-R1` (“A pointer-only repository config that also
  declares `lifecycle:` must fail with an actionable error instead of ignoring
  it”), `I13-R6` (repeated top-level `lifecycle:` rejected; strict parsing),
  `I13-R10` (`validate --all` lifecycle finding), and round 12’s dispatch premise
  that valid documents use the parsed AST’s top-level `lifecycle` key for “all
  YAML spellings”.
- Actual evidence (current binary; fixtures and transcript under
  `/tmp/opencode/i13-r13/probes/`, log `correction-and-residual.log`;
  Store config has a `change.apply.before` `review` action):
  1. **Pointer-only, local tag on the root mapping.**
     `!local\nstore: team\nlifecycle:\n  actions: []\n`
     - `lifecycle actions --store team --json` → exit **0**, Store `review`
       hook, no pointer error.
     - `validate --all --store team --json` → exit **0**, lifecycle item
       `"valid": true` (Store block), no pointer error.
     - `instructions apply --change demo --store team --json` → exit **0**,
       Store `lifecycle`, no `lifecycleError`.
     - Without `--store`, the same document is treated as `{"source":
       "nearest"}` with `hooks: []` rather than following `store: team`.
  2. **Pointer-only, verbatim standard map tag.**
     `!<tag:yaml.org,2002:map>\nstore: team\nlifecycle:\n  actions: []\n`
     - `lifecycle actions --json` → exit **0**, root `nearest`, `hooks: []`;
       the store pointer and lifecycle are both invisible.
  3. **Regular root, verbatim standard map tag.**
     `--- !<tag:yaml.org,2002:map>\nschema: spec-driven\nlifecycle: … action a …`
     - `lifecycle actions --at change.apply.before --json` → exit **0**,
       `actions: []` (declared action `a` ignored).
     - Control: `--- !!map` on the same document returns action `a` and exit 0,
       proving the parser’s tag handling, not the fixture, differs.
  4. **Duplicate count.** A tagged root plus a plain or tagged/plain duplicate
     top-level `lifecycle:` is counted as `0` (not `2`), so the duplicate branch
     never runs; `validate --changes/--specs` stay green and `validate --all`
     reports no duplicate.
  5. **YAML validity/key semantics.** PyYAML 6.0.1 `compose` reports both root
     forms as `MappingNode` with keys `schema`/`lifecycle`; `safe_load` returns
     `{'store': 'team', 'lifecycle': {...}}` for the verbatim map tag. The
     pinned `yaml` 2.8.3 `isMap` is node-type based
     (`dist/nodes/identity.js:12`, fetched read-only from unpkg), and the pinned
     upstream `topLevelLifecyclePairs`
     (`src/core/project-config.ts:257-262`, commit `1cd87c4…`, fetched
     read-only) filters `isScalar(pair.key) && pair.key.value === 'lifecycle'`.
     A tagged root is still a `YAMLMap` and its key is still the scalar
     `lifecycle`, so upstream detects it. A local `yaml` 2.9.0 execution of
     `parseDocument` confirms `isMap(taggedRoot) === true` and the key list; the
     2.8.3 identity file uses the same node-type test.
  6. **Tagged lifecycle value.** `lifecycle: !local\n  actions: …` → exit 1,
     explicit “lifecycle must be a mapping with 'actions' and 'triggers'.”
     Fail-closed, but upstream `isMap` would accept it; parity gap only.
- Why the committed tests do not catch it: all new cases tag the `lifecycle`
  scalar key (`test/i13.rs:648-651`, `:1553-1554`, `:890`). No committed test
  tags the document/root mapping, tags the lifecycle value, or combines a
  tagged root with a mixed duplicate.
- Impact: a pointer-only repository using a valid tagged root silently ignores
  its lifecycle and either reports an empty lifecycle or substitutes the Store
  lifecycle; `validate --all` reports the Store block as valid; `instructions
  apply` returns Store guidance with no `lifecycleError`; root selection does
  not follow the hidden `store:` pointer; regular roots silently drop their
  lifecycle; mixed duplicates are not rejected.
- Correction: add a tag-unwrapping mapping accessor (e.g.
  `yaml::mapping_node(node)` that recurses through `YamlOwned::Tagged`) and use
  it wherever a config/document root mapping is consumed
  (`project_config.rs:224,736,842,1230,1252`; `root.rs:301`; optionally
  `view.rs:824,845`), plus `parse_lifecycle`’s value mapping
  (`project_config.rs:868`). Keep the scanner fallback for unparseable
  documents and the scalar-key helper. Add committed tests for pointer-only and
  regular-root `!<tag:yaml.org,2002:map>` and `!local` root tags, a tagged
  lifecycle value, and a tagged-root mixed duplicate, then re-run fmt, Linux
  clippy, Windows check+clippy, the full suite and strict parity. Alternatively
  amend I13-R1 and the evidence to exclude tagged root/value nodes explicitly;
  because upstream `isMap` is node-type based, that would weaken the parity
  claim rather than match it.

## Dispatched round-12 correction results (executed now)

| Item | Result |
| --- | --- |
| Pointer `!<tag:yaml.org,2002:str> lifecycle:` | **Pass**: exit 1, “only points at store 'team'”; `validate --all` exit 1, lifecycle `valid:false` (`probes/results.tsv`, `correction-and-residual.log`) |
| Pointer `!local lifecycle:` | **Pass**: pointer error; `validate --all` exit 1 |
| Pointer verbatim/local explicit (`? !<tag…> lifecycle`, `? !local lifecycle`) | **Pass**: pointer error in each |
| Pointer verbatim/local flow keys | **Pass**: pointer error in each |
| Pointer tagged-first / plain-first / local mixed duplicates | **Pass**: pointer error in each (`has_lifecycle` true) |
| Regular verbatim/local block keys | **Pass**: action `a` in each |
| Regular verbatim/local explicit and flow keys | **Pass**: action `a` in each |
| Pointer `instructions create` for verbatim/local key tags | **Pass**: exit 0 with `lifecycleError` pointer text |
| Pointer `instructions apply` for verbatim/local key tags | **Pass**: exit 0 with `lifecycleError` pointer text, no Store `lifecycle` field |
| Mixed tagged/plain duplicate (`verbatim+plain`, `plain+verbatim`, `local+plain`, blocked values) | **Pass**: `validate --changes`/`--specs` exit 0; `validate --all`/`lifecycle actions` exit 1 “Duplicate top-level 'lifecycle'” |
| Nested tagged `actions`/`triggers` keys | **Error (fail-closed)**: “lifecycle contains a non-string key.” (N1) |
| Tagged lifecycle value mapping | **Error (fail-closed)**: “lifecycle must be a mapping …” (B1 parity note) |
| `%TAG !e! tag:yaml.org,2002:` + `!e!str lifecycle:` (pointer and regular) | **Pass**: pointer error / action `a` |
| Tag+anchor on lifecycle key (`&a !<tag…> lifecycle:`) | **Pass**: pointer error / action `a` |
| Anchored, `!!str`, explicit-anchored, flow-comment keys | **Pass**: pointer error / action `a` (`test/i13.rs:648-651`, `:1553-1554`) |
| BOM flow/block; `%YAML`+`---`; BOM+directive; double BOM; directive+comment | **Pass**: pointer error in each |
| Explicit block/double-quoted/tight/escaped; BOM+explicit; comment+BOM | **Pass**: pointer error in each |
| Escaped flow/block keys (`\x6c`, `\u006c`); single-quoted; `---` block; indented flow | **Pass**: pointer error in each |
| Broken-alias block/flow pointer | **Pass**: pointer error in each |
| Flow duplicate isolation and mixed tagged/plain duplicates | **Pass** |
| Dangling-symlink `--code-workspace` | **Pass**: exit 1, “symbolic link”, outside target not created; happy path writes the workspace |
| New regression tests present | **Pass (snapshot only)**: 16 I13 tests include verbatim/local pointer and regular-root cases plus a local-tag mixed duplicate; files remain `??`/`M` (N7) |

Probe matrix: **57/57 rows PASS** (`/tmp/opencode/i13-r13/probes/results.tsv`,
script `probes.sh`, exit 0). The matrix includes the dispatched items, the prior
forms and the tag-handle/tag+anchor additions.

## Non-blocking observations

- **N1. Nested tagged keys fail closed, not silently.** `lifecycle:
  !<tag…> actions:` / `!<tag…> triggers:` now resolve through `yaml::get`, but
  `parse_lifecycle` still inspects keys with `key.as_str()`
  (`project_config.rs:873-888`), so it reports “lifecycle contains a non-string
  key.” Upstream `isMap`/`isScalar` would treat them as normal keys. This is a
  parity/coverage gap, but the command fails explicitly and no Store
  substitution occurs.
- **N2. Alias key without a space remains fail-open on a pointer-only root.**
  `k: &k lifecycle` + `*k: {actions: []}` is valid YAML for PyYAML, but saphyr
  rejects it; on a pointer-only root the fallback scanner does not see the
  aliased key and the Store lifecycle is silently used (exit 0, no status). On a
  regular root it now fails with an explicit “Could not parse …” error
  (`correction-and-residual.log`). Inherited from round 12 N2; the dispatch did
  not require it and round 12 classified it non-blocking, but it has the same
  silent impact class as B1.
- **N3. No unit coverage for the new scalar helper.** `yaml.rs` has no unit
  test for `scalar_str`/tagged-key `get`; the correction is covered only by
  integration tests. A two-line unit test would pin the behavior.
- **N4. Committed pointer tests assert `lifecycle actions` only.** The tagged
  pointer loop (`test/i13.rs:648-651`) does not assert `validate --all`,
  `instructions create` or `instructions apply`; I exercised those paths
  independently and they pass for the key-tag forms. Root-tag/value-tag cases
  are uncovered (B1).
- **N5. Cargo artifacts were cached but current.** Linux clippy, Windows check
  and Windows clippy exited 0 with “Finished … in 0.11-0.16s”.
  `target/debug/pentapro` (10:23:50) is newer than `yaml.rs` (10:23:15),
  `project_config.rs` (10:23:34) and `test/i13.rs` (10:23:43), and the full
  suite executed the current source; no clean rebuild was repeated.
- **N6. Recorded oracle/build artifacts remain unavailable.** The recorded
  local oracle checkout is absent, so asset re-capture, the completion-registry
  `--check`, fuzz-fixture regeneration, the full differential harness and a
  rebuilt upstream oracle were not re-run. The pinned
  `src/core/project-config.ts`/`lifecycle.ts` and `yaml` 2.8.3 identity source
  were fetched read-only from GitHub/unpkg; the predicate and `isMap` were
  executed only with a locally installed `yaml` 2.9.0, not the 2.8.3 package.
- **N7. “Committed” remains “present in the tested snapshot”.** HEAD is
  `fb50024…`; `src/compat/project_config.rs`, `test/i13.rs`, the change contract
  and the overlay are untracked, and several tracked files are modified.
  Publication is explicitly not authorized for this change.
- **N8. Record/status consistency.** `change.md:3` still says verifier round 8;
  `process.md` T10a/T10b are unchecked; `run.json` still points
  `i13-t10-verify` at `verify-i13-r12.md` and `next_action` at round 13; the
  `i13-verify` gate is pending. These are orchestrator record updates, not
  product behavior.
- **N9. Native Windows execution and hosted CI remain unavailable.** Windows
  was verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N10. Acceptance simulation is a temporary copy.** It establishes the
  merge/removal/generation invariants but is not a commit, push, merge, release
  or deployment.

## Commands and gates actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after this report |
| 2 | `cargo fmt --all --check` | exit 0, no output |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --all-targets --locked` | exit 0 (`logs/clippy-linux.log`; cached, current artifacts) |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`logs/check-windows.log`; cached) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --target x86_64-pc-windows-msvc` | exit 0 (`logs/clippy-windows.log`; cached) |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`logs/test.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`logs/parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit **0**; 804 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`logs/verify-sh.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`logs/py-trio.log`) |
| 10 | Dispatched + prior-form probe matrix (`/tmp/opencode/i13-r13/probes.sh`) | exit 0; **57/57 PASS** (`probes/results.tsv`, `logs/probes.log`) |
| 11 | Round-12 tagged-key reproduction (`probes/correction-and-residual.log`) | **Pass** for verbatim/local key tags on pointer and regular roots; mixed duplicates green/duplicate as required |
| 12 | Adjacent tag probes (root mapping, tagged value, nested keys, tag handle, tag+anchor) | **Fail (R13-B1)**: tagged root silently ignores/substitutes lifecycle; tagged value and nested keys error explicitly |
| 13 | Dangling-symlink `--code-workspace` | exit 1, “symbolic link”, outside target not created; happy path writes |
| 14 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r13/accept`) | merge **363 rows** (290 base + 73 overlay) into 2.3.0/`1cd87c4…`/`ae3d32b8…`; overlay removed; 2.2.0 snapshot unchanged (`c58d3c5e…`); capability matrix and release-notes draft regenerated **byte-identical** (`c539c2f5…`, `4c024c73…`), `--check` exit 0; strict parity **5 passed** with a fresh `CARGO_TARGET_DIR`; `scripts/verify.sh` exit **0** (Python 234 skipped=2, 14, 26, 15; Node 27 and 4) (`logs/accept-*.log`) |
| 15 | Independent invariants | I13 matrix **43** behavior rows; I13 requirements **15**; baseline **79** surfaces, rendered-line SHA-256 `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 2.2.0 snapshot **192** surfaces, file SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; current 2.3.0 registry **197** flattened surfaces, SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`; base **290** + overlay **73** = merged **363** |
| 16 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version **27**, state `VERIFY`, snapshot `8bf9e7b6…` |
| 17 | `git diff --cached --name-only`, `git rev-parse HEAD`, `git status --porcelain` | index empty; HEAD unchanged; only the report path is added by this verification |
| 18 | `python3 scripts/validate_collection.py` and `git diff --check` after writing this report | exit 0; 805 Markdown files (the report included), 2512 local links/anchors, 27 version checks, 0 issues; whitespace clean |

The acceptance copy reports two Python skips versus one in the normal checkout.
The increase matches the recorded post-merge state (the missing-I13-family
negative control becomes visible after the overlay is removed); neither skip is
a failure.

## Reviewed hashes and evidence preservation

- Exercised `all`: `8bf9e7b699191c44d7a727f38d4a370aef9afaefdfb1a178a0de75b23b8ed4b5`.
- Exercised `source`: `d57a7942a80a87720f8ce1001c2d9e926a3cc763b47fc54b98dea3acbb86f757`.
- Exercised `change`: `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`.
- HEAD: `fb50024a1e50b4175b1cce97041696f766cf276c`.
- Key source hashes: `src/compat/yaml.rs`
  `5c0baeeaee4b1d3f5e6cc66b9bf8e2c41aa7ed3a65ca31f9d3403d201bf8fa27`;
  `src/compat/project_config.rs`
  `4ccf9b2553674f7ffbf9c2abf4df9743e98b6adb1c953bcb667214c7482cce28`;
  `src/compat/root.rs`
  `40f48188ce9aabbf32067e911accd2b7f679cea1fdce409c730ee590cfd904e7`;
  `test/i13.rs`
  `80b02dc3ea42b616593c9717a9acf089641fff0bd42adb3a2160b5b52626a35a`;
  `test/parity.rs`
  `c74c1a0b1d32020d902605d7c5131c0536be444b255f267fe98006c466b4b1df`.
- The `all` scope excludes `docs/agents/runs/`; this report therefore does not
  invalidate the exercised hash. Unaffected earlier-round evidence for changed
  assets, baseline and parity data remains preserved.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only lifecycle error on lifecycle/create/apply/archive reads | **Gap (R13-B1)** for a tagged root mapping: `!local`/`!<tag:yaml.org,2002:map>` silently uses the Store lifecycle or treats the pointer repo as nearest. Dispatched key-tag forms and all prior forms pass, including `instructions create|apply` |
| I13-R6 strict parse and repeated top-level `lifecycle:` rejection; invalid lifecycle must not block `validate --changes/--specs` | **Pass for key tags and mixed tagged/plain duplicates** (both orders, verbatim/local, blocked values); **gap for tagged-root duplicates** (B1). Nested tagged keys fail closed (N1) |
| I13-R7 `lifecycle actions` structure and exit classes | **Pass** for the corrected key forms (pointer error exit 1; regular action `a` exit 0); tagged-root path wrong (B1) |
| I13-R8/I13-R9 create/apply/archive lifecycle and `lifecycleError` | **Pass** for the corrected key forms: create/apply exit 0 with pointer `lifecycleError`, no Store lifecycle in apply; tagged-root path silently serves Store data (B1) |
| I13-R10 `validate --all` lifecycle config finding | **Pass** for key-tag forms; **gap** for tagged-root config (Store lifecycle reported `valid:true`, or no config item; B1) |
| I13-R12 43 I13 matrix rows / 15 requirements / 79-surface baseline / 192-surface 2.2.0 snapshot / 363 merged rows | **Pass** — independent counts and hashes agree; strict parity and the merged-copy parity pass |
| I13-R12 acceptance merge (overlay to 2.3.0 base, overlay removed, snapshot kept, artifacts generated, `verify.sh` green) | **Pass** — fresh temporary-copy simulation; generated artifacts byte-identical |
| Round-12 B1 closure (tag-aware lifecycle keys, mixed duplicates) | **Partial**: key-position tags are closed; root/value node tags remain (R13-B1) |
| Dangling-symlink `--code-workspace` refusal | **Pass** — exit 1, no target file; positive path intact |
| Test integrity | **Pass** — 16 I13 + 5 parity tests, no ignore/skip/weakening; root/value tag coverage gap noted (N4) |

## PDSA and lesson candidates

- **Plan:** re-run fmt, Linux/Windows clippy/check, the full suite, strict
  parity, `scripts/verify.sh` and the Python trio; reproduce the round-12 key-tag
  and mixed-duplicate cases; probe adjacent tag positions (root, value, nested,
  handle, anchor); run a fresh temporary-copy acceptance transition; recompute
  the 43/15/79/192/363 invariants.
- **Do:** every dispatched gate passed and every dispatched key-tag behavior
  now passes; the 57-row probe matrix was green; the acceptance simulation
  reproduced the recorded artifacts byte-for-byte. Independent root-tag probes
  exposed a silent Store-substitution path.
- **Study:** `scalar_str` is the right fix for keys, but the same `Tagged`
  metadata can wrap the document root or the lifecycle value. Detector code
  that calls `as_mapping()` at those positions still loses the document.
  Crucially, the pinned upstream `isMap` is node-type based, so parity requires
  treating a tagged mapping as a map; a tagged root is not an exotic format
  upstream rejects.
- **Act:** report R13-B1 with exact locations and test gaps; no source or test
  edits are within verifier authority. A tag-unwrapping mapping accessor plus
  root/value fixtures is the corrective action.

**Lesson candidate (English, for the orchestrator):** Normalizing node metadata
only where the key is read is insufficient when the same wrapper can appear at
the document root or on the value. `YamlOwned::Tagged` around a root mapping
makes `as_mapping()` return `None`, so a valid
`!<tag:yaml.org,2002:map>`/`!local` config silently ignores its lifecycle,
treats a pointer-only repo as the nearest root, or serves the Store lifecycle.
Evidence: on snapshot `8bf9e7b6…`, pointer-only `!local` + `store: team` +
lifecycle returned exit 0 with the Store `review` hook, `validate --all`
reported the Store lifecycle `valid:true`, and `instructions apply` returned
Store guidance without `lifecycleError`; a regular root with
`--- !<tag:yaml.org,2002:map>` returned `actions: []` while `--- !!map`
returned action `a`. PyYAML and the pinned `yaml` 2.8.3 node-identity source
show the root is a map with key `lifecycle`, and the pinned
`topLevelLifecyclePairs` uses node-type `isMap`/`isScalar`. Cause confidence
high; the 2.8.3 predicate was confirmed from fetched source and executed with a
local 2.9.0, not a rebuilt 2.8.3 oracle. Correction/result: R13-B1 proposed a
tag-unwrapping mapping accessor. Prevention: include root-mapping and
value-mapping tag fixtures in the key-spelling corpus, and compare parser node
type (`isMap`) rather than only scalar-key text. Limits: Linux host, current
snapshot, local probes; no rebuilt oracle.

**Lesson candidate (English, for the orchestrator):** Tests that assert only the
first consumer of a shared reader leave sibling consumers unverified. The tagged
pointer tests call `lifecycle actions` but not `validate --all` or
`instructions create|apply`, and no test tags the root or value; the key-tag
behavior was correct while the root-tag class stayed open. Evidence: round 13
`test/i13.rs:648-651`/`:1553-1554`/`:890`, with independent probes showing the
sibling consumers pass for key tags but fail for root tags. Cause confidence
high. Prevention: for each detection spelling, assert the lifecycle read, the
validate finding and the operation-read `lifecycleError`/absence in one matrix.
Limits: current snapshot and local probes; upstream oracle unavailable.

## Remaining unavailable checks and risks

- The recorded oracle checkout is absent, so asset re-capture, the
  completion-registry `--check`, fuzz-fixture regeneration, the full
  differential harness, a rebuilt upstream oracle and a direct execution of the
  pinned predicate against `yaml` 2.8.3 were not run. The pinned
  `src/core/project-config.ts`/`lifecycle.ts` and the `yaml` 2.8.3 identity
  source were fetched read-only; `isMap` semantics were executed with a local
  `yaml` 2.9.0.
- Native Windows execution, hosted CI, the `i13-review`/`i13-verify` gate
  updates and run-record/event persistence remain outside this verification.
- The valid-YAML probes are Linux/POSIX-only file probes; the behavior is
  platform-independent source logic, but no Windows run reproduces them.
- This report does not accept the change; developer acceptance remains pending.
