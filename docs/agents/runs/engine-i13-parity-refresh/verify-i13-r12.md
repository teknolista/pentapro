# I13 independent verification — round 12 (`i13-verify-12`)

- Invocation: `i13-verify-12`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **26**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates the gate.
- Verified snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks (and again after writing this report):
  - `all` `806525451641d92049da3c7276dcac2eb9cd82ba96267a54f2694f32e1a30fc9`
  - `source` `323755c4a426ac1afaffa888a6441765a1cfc0f6bfcca0b2b2596159c517652d`
  - `change` `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; installed targets include
  `x86_64-pc-windows-msvc`. Cargo ran with `CARGO_NET_OFFLINE=true`. Probes,
  logs and the acceptance copy live under `/tmp/opencode/i13-r12/`.
- Host/model metadata: observed session `ses_d8b5881e9ffehc9bwnD2KvwmtH`,
  equal to the `i13-verify-12` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`).
  The packet did not state a requested model/effort variant; token and latency
  usage are unavailable and remain unknown rather than inferred.
- Verdict: **FAIL — one blocking residual** plus non-blocking observations.
  Every dispatched gate is green (fmt, Linux clippy, Windows check+clippy, full
  suite 698, strict parity 5, `scripts/verify.sh`, Python trio), the four named
  round-11 forms and the prior pointer-side
  BOM/directive/explicit/escaped/flow/comment forms pass, with regular-root
  action-`a` controls for the tagged/explicit/flow/escape forms, the
  temporary-copy acceptance transition reproduces the recorded artifacts
  byte-for-byte, and the 43/15/79/192/363 invariants hold. However, the
  parsed-AST path compares keys with `YamlOwned::as_str()`, which returns
  `None` for a `Tagged` key node. A valid, semantically identical tag spelling
  (`!<tag:yaml.org,2002:str> lifecycle:`) is therefore still missed: on a
  pointer-only repo the Store lifecycle is silently substituted, and on a
  regular root the lifecycle is silently ignored. This is the same failure
  class as R11-B1 and contradicts the “all YAML spellings” claim.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified; `git diff --cached` remained empty and HEAD was
unchanged before and after. I did not commit, push, tag, release, deploy or
merge. All probes, fixtures, logs and the acceptance copy live under
`/tmp/opencode/i13-r12/`; the project checkout was not edited by them. I did not
accept the run; developer acceptance remains pending and belongs to the
developer.

## Scope and method

Focused re-verification of the round-11 correction: valid documents use the
parsed AST's top-level `lifecycle` mapping key, with the normalized scanner only
for unparseable/duplicate documents; `read_config`, `read_store_pointer`,
`read_config_parse_error`, the pointer-only check and `read_lifecycle` share the
model; committed tests cover anchored/tagged/explicit/flow-comment keys on
pointer-only and regular roots. I read the round-11 report, implementation
evidence, run record, contract (`product.md` I13-R1/I13-R6/I13-R12/I13-R15;
`project.md:31`), the affected source (`src/compat/project_config.rs`,
`src/compat/yaml.rs`, `src/compat/root.rs`), `test/i13.rs`, `test/parity.rs` and
the acceptance tooling. I re-ran the full requested gate set, reproduced the
four round-11 probes and the prior forms, added independent valid-YAML probes
around the new AST model (node properties, verbatim/local tags, alias keys),
fetched the pinned upstream `src/core/lifecycle.ts`/`project-config.ts`
read-only at commit `1cd87c4…` to confirm `topLevelLifecyclePairs`, executed
a fresh temporary-copy acceptance transition, and recomputed the invariants.

Test integrity: `test/i13.rs` has **16** tests and `test/parity.rs` has **5**;
no `#[ignore]`, `should_panic`, disabled assertion, test-configuration change or
protected-test weakening was found. The new pointer cases are inside
`i13_pointer_only_lifecycle_and_store_authority` (`test/i13.rs:632-667`); the
new regular-root cases are inside
`i13_lifecycle_null_digit_alias_and_process_sentinel` (`test/i13.rs:1524-1541`).
`src/compat/project_config.rs` and `test/i13.rs` are still untracked
working-tree files (`??`), not commits (see N5).

Inherited evidence: earlier-round evidence for assets, the 2.2.0 snapshot,
baseline and parity data is unchanged by this round and was not re-derived from
an oracle; the recorded oracle checkout is still absent (N4).

## Blocking finding

### R12-B1. The parsed-AST key comparison uses `as_str()`, so tagged key nodes (`!<tag:yaml.org,2002:str>`, local tags) still bypass pointer-only detection and are silently ignored

- Severity: **P2**, blocking (same failure class as R11-B1).
- Cause and locations (current source):
  - `src/compat/yaml.rs:131-135` `get` matches keys with
    `node.as_str() == Some(key)`. Saphyr represents a tagged scalar as
    `Yaml::Tagged(tag, inner)`; `as_str()` returns `Some` only for
    `Value(String)` and `None` for `Tagged` (verified in the pinned
    `saphyr 0.4.1` macro: `as_str` matches `Self::Value(String(v))` only).
  - `src/compat/project_config.rs:731-743` `parsed_lifecycle_count` uses
    `yaml::get(mapping, "lifecycle")`, so a tagged key is not counted.
  - `src/compat/project_config.rs:813-842` `read_lifecycle` uses the same
    `yaml::get`, so a tagged lifecycle is `Unconfigured`.
  - `src/compat/project_config.rs:1223-1253` `pointer_repo_lifecycle_issue`
    uses the parsed mapping for `Ok(Some(document))` and `yaml::get` for both
    `store` and `lifecycle`; a tagged lifecycle key therefore yields
    `has_lifecycle = false` and no pointer error. The scanner fallback is only
    used on `Err(_)`, but saphyr parses the verbatim-tagged document
    successfully, so `forgiving_config_text`/`strip_yaml_properties` never run.
  - `src/compat/project_config.rs:176-203` `read_config` and
    `src/compat/root.rs:273-293` `read_store_pointer` likewise treat a parsed
    document as authoritative. The scanner’s `strip_yaml_properties`
    (`src/compat/project_config.rs:502-527`) already handles tags and would
    find the key; the gap is that it is not consulted for a document saphyr
    accepts.
- Contract: product `I13-R1` (pointer-only repo that declares `lifecycle:` must
  fail on lifecycle reads and the reserved operation reads), `I13-R6`
  (repeated/duplicate top-level `lifecycle:` must be rejected; invalid
  lifecycle must not block unrelated validation), `I13-R15` (pointer-only error
  scope), and `project.md:31` (“a detectable `lifecycle:` key (including a
  broken alias that still exposes the key) is an error for lifecycle reads”).
  The round-12 dispatch additionally states that valid documents use the parsed
  AST’s top-level `lifecycle` key for “all YAML spellings”.
- Actual evidence (current binary; fixtures under `/tmp/opencode/i13-r12/`,
  log `probes/verbatim-probe.log`; Store config has a `change.apply.before`
  `review` action):
  1. **Pointer-only, verbatim standard string tag.**
     `store: team\n!<tag:yaml.org,2002:str> lifecycle:\n  actions: []\n`
     - `lifecycle actions --store team --json` → exit **0**, Store `review`
       action, no pointer error.
     - `validate --all --store team --json` → exit **0**, lifecycle item
       `"valid": true` (Store block), no pointer error.
     - `instructions create --store team --json` → exit **0**, no
       `lifecycleError`.
     - `instructions apply --change demo --store team --json` → exit **0**,
       `lifecycle` from the Store, no `lifecycleError`.
  2. **Regular root, same tag.**
     `schema: spec-driven\n!<tag:yaml.org,2002:str> lifecycle: … action a …`
     - `lifecycle actions --at change.apply.before --json` → exit **0**,
       `actions: []` (the declared action `a` is ignored).
     - `validate --all --json` → no lifecycle config item, exit **0**.
     - `instructions apply --change demo --json` → no lifecycle/guidance,
       exit **0**.
  3. **Control.** The shorthand `!!str lifecycle:` on the same pointer config
     returns exit **1** and “only points at store 'team'”, proving the parser
     tag handling, not the fixture, differs.
  4. **Duplicate detection.** A regular root with
     `!<tag:yaml.org,2002:str> lifecycle: …` plus a plain `lifecycle: …`
     produces `hooks: []`, exit **0**, and `validate --all` lifecycle
     `"valid": true`; the repeated key is not reported. `parsed_lifecycle_count`
     sees only the plain key (`1`), so the `>1` duplicate branch
     (`src/compat/project_config.rs:813-822`) never runs.
  5. **YAML validity/key semantics and the pinned predicate.** PyYAML 6.0.1
     `compose` with `SafeLoader` reports both keys’ scalar value as
     `"lifecycle"` for the verbatim form (tags
     `tag:yaml.org,2002:str`); `safe_load` returns a mapping whose keys are
     `store` and `lifecycle`. The pinned upstream source, fetched read-only
     from `raw.githubusercontent.com` at commit `1cd87c4…`, defines
     `topLevelLifecyclePairs` as
     `doc.contents.items.filter((pair) => isScalar(pair.key) && pair.key.value === 'lifecycle')`.
     A tagged scalar is still `isScalar` with `.value === 'lifecycle'`, so the
     pinned predicate detects it; the predicate itself was not executed in a
     rebuilt oracle (N4).
  6. **Local tags.** `!foo lifecycle:` shows the same failure (`hooks` from the
     Store, no pointer error). `%TAG`-defined local handles are the same
     `Yaml::Tagged` class; the pinned predicate’s `isScalar(pair.key) &&
     pair.key.value === 'lifecycle'` also matches a locally tagged scalar. The
     verbatim standard string tag in item 1 is the unambiguous blocker.
- Why the committed tests do not catch it: the pointer loop
  (`test/i13.rs:645-648`) and regular-root loop (`:1532-1535`) use `&k` and
  `!!str`, both of which saphyr resolves to plain strings; no committed test
  uses a verbatim `!<…>` tag, a local tag, a `%TAG` handle, or a mixed
  tagged/plain duplicate.
- Impact: a pointer-only repository using a valid tagged key silently ignores
  its lifecycle, or silently substitutes the Store lifecycle; `instructions
  apply` returns Store guidance with no `lifecycleError`, `validate --all`
  reports the Store block as valid, and a duplicate tagged/plain lifecycle is
  not rejected. This is the same silent-store-substitution failure as R11-B1.
- Correction: make the key comparison tag-aware. Apply a helper that matches
  `node.as_str() == Some("lifecycle")` or a `YamlOwned::Tagged(_, inner)` whose
  inner scalar is `"lifecycle"` to `parsed_lifecycle_count`, `read_lifecycle`
  and `pointer_repo_lifecycle_issue` (and the duplicate key iteration, so
  tagged/plain duplicates count). Keep the scanner fallback for unparseable
  documents and retain the `forgiving_config_text` behavior. Add committed
  tests for `!<tag:yaml.org,2002:str> lifecycle`, `!foo lifecycle`, a `%TAG`
  handle, and a mixed tagged/plain duplicate on pointer-only
  (`lifecycle actions`, `validate --all`, `instructions create|apply`) and
  regular-root (action `a`; duplicate invalid) forms, then re-run the full
  suite and strict parity. Alternatively amend `I13-R1`/`project.md:31`/the
  evidence to exclude non-shorthand tags explicitly; the semantic key value is
  `lifecycle`, so that would weaken the “detectable”/“all YAML spellings”
  claim.

## Dispatched round-11 correction results (executed now)

| Item | Result |
| --- | --- |
| Pointer anchored key `&k lifecycle:` | **Pass**: exit 1, “only points at store 'team'”; `validate --all` exit 1 `"valid": false` (`probes/results.tsv`) |
| Pointer tagged key `!!str lifecycle:` | **Pass**: pointer error; `validate --all` exit 1 |
| Pointer explicit anchored key `? &k lifecycle` | **Pass**: pointer error; `validate --all` exit 1 |
| Pointer flow key/comment `{store: team, lifecycle # comment\n: {...}}` | **Pass**: pointer error; `validate --all` exit 1 |
| Regular-root anchored/tagged/explicit/flow-comment controls | **Pass**: action `a` in each (`probes/results.tsv`; tests `test/i13.rs:1532-1535`) |
| Pointer `instructions apply` for the four forms | **Pass**: exit 0 with `lifecycleError` pointer text (`probes/apply-probe.log`) |
| Pointer `instructions create` for the anchored form | **Pass**: exit 0 with `lifecycleError` pointer text (`probes/verbatim-probe.log` section 2) |
| BOM flow/block; `%YAML`+`---`; BOM+directive; double BOM; directive+comment | **Pass**: pointer error in each (`probes/results.tsv`) |
| Explicit block/double-quoted/tight/escaped; BOM+explicit; comment+BOM | **Pass**: pointer error in each |
| Escaped flow/block keys (`\x6c`, `\u006c`); single-quoted; `---` block; indented flow | **Pass**: pointer error in each |
| Broken-alias block/flow pointer; broken alias with anchored/tagged+comment keys | **Pass**: pointer error in each |
| Flow duplicate isolation on a regular root | **Pass**: `validate --changes`/`--specs` exit 0; `validate --all`/`lifecycle actions` exit 1 “Duplicate top-level 'lifecycle'” |
| Mixed tagged/plain duplicate | **Fail (R12-B1)**: no duplicate report; plain lifecycle is accepted, tagged one ignored |
| Dangling-symlink `--code-workspace` | **Pass**: exit 1, “symbolic link”, outside target not created; happy path writes the workspace |
| New regression tests present | **Pass (snapshot only)**: 16 I13 tests include the pointer/regular-root anchored, `!!str`, explicit-anchored and flow-comment cases; `??` untracked files, HEAD unchanged (N5) |

## Non-blocking observations

- **N1. Tagged-key coverage is narrower than the claim.** Committed tests use
  `!!str` but not verbatim/local tags; the four new pointer forms assert
  `lifecycle actions` only, not `validate --all`/`instructions create|apply`.
  I exercised those paths independently and they behave correctly for the four
  forms; the tagged residual is the uncovered class.
- **N2. Alias-key parser divergence (fail-open).** `k: &k lifecycle` followed
  by `*k: {actions: []}` is valid YAML for PyYAML, but saphyr rejects the
  no-space `*k:` form; on a pointer-only root the fallback scanner sees only
  the `k` key and silently uses the Store lifecycle. With `*k :` (space before
  the colon) saphyr resolves the alias and the pointer error fires. This is a
  parser-level limitation distinct from R12-B1; it deserves a grammar decision
  or a fail-closed rule for unparseable pointer configs. Evidence:
  `/tmp/opencode/i13-r12/probes/` alias probes.
- **N3. Cached Cargo results.** Linux clippy, Windows check and Windows clippy
  exited 0 but reused fresh fingerprints (“Finished … in 0.12s/0.15s/0.11s”).
  `target/debug/pentapro` is newer than `src/compat/project_config.rs`, and the
  full `cargo test --locked` run executed the current source (698 tests), so
  the checked tree is the exercised tree; a clean rebuild of clippy was not
  repeated.
- **N4. Recorded oracle/build artifacts remain unavailable.** The recorded
  local oracle checkout is absent, so asset re-capture, the completion-registry
  `--check`, fuzz-fixture regeneration, the full differential harness and a
  rebuilt upstream oracle were not re-run. The pinned `src/core/lifecycle.ts`
  and `src/core/project-config.ts` were fetched read-only from GitHub at commit
  `1cd87c4…` to confirm `topLevelLifecyclePairs`; the predicate was not executed
  in a rebuilt oracle. Sources:
  `raw.githubusercontent.com/Fission-AI/OpenSpec/1cd87c4e811dbfe6f3bd380fe111aafa2fee017e/src/core/lifecycle.ts`
  and `.../src/core/project-config.ts`. Committed assets, strict parity and the
  collection gates pass.
- **N5. “Committed” remains “present in the tested snapshot”.** HEAD is
  `fb50024…`; `src/compat/project_config.rs` and `test/i13.rs` are untracked
  (`??`), and `test/parity.rs` is a tracked modification. Publication is
  explicitly not authorized for this change.
- **N6. Record/status consistency.** `change.md:3` still says verifier round 8;
  `process.md` T10a/T10b are unchecked; `run.json` still points
  `i13-t10-verify` at `verify-i13-r11.md` and `next_action` at round 12; the
  `i13-verify` gate is pending. These are orchestrator record updates, not
  product behavior.
- **N7. Native Windows execution and hosted CI remain unavailable.** Windows
  was verified as compile/clippy only against `x86_64-pc-windows-msvc`.
- **N8. Acceptance simulation is a temporary copy.** It establishes the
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
| 8 | `bash scripts/verify.sh` | exit **0**; 803 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; 66 inventory files; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`verify-sh.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`py-trio.log`) |
| 10 | Dispatched four-form + prior-form probe matrix (`/tmp/opencode/i13-r12/probes.sh`) | all dispatched items pass; one initial `dup:validate-changes` fixture lacked `skip_specs`, corrected and rerun green (`probes/results.tsv`, `probes/probes.log`) |
| 11 | Pointer `validate --all` for four forms | exit 1, `"valid": false`, pointer error in each |
| 12 | Pointer `instructions create|apply` for the four forms | exit 0 with `lifecycleError` pointer text |
| 13 | Tagged-key probes (`verbatim-probe.log`) | **Fail (R12-B1)**: verbatim standard tag and local tag silently use the Store/ignore the regular-root lifecycle; shorthand `!!str` control passes |
| 14 | Flow duplicate isolation | `validate --changes`/`--specs` exit 0; `validate --all`/`lifecycle actions` exit 1 duplicate |
| 15 | Dangling-symlink `--code-workspace` | exit 1, “symbolic link”, outside target not created; happy path writes |
| 16 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r12/accept`) | merge 290 base + 73 overlay → **363 rows**; overlay removed; capability-matrix/release-notes regenerated **byte-identical** to the recorded artifacts; strict parity **5 passed**; `scripts/verify.sh` exit **0** (Python 234 skipped=2, 14, 26, 15; Node 27 and 4); logs `accept-merge.log`, `accept-matrix.log`, `accept-parity.log`, `accept-verify.log` |
| 17 | Independent invariants | I13 matrix **43** behavior rows; I13 requirements **15**; baseline **79** surfaces, rendered-line SHA-256 `4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4`; 2.2.0 snapshot **192** surfaces, file SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; merged rows **363** |
| 18 | `run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version **26**, state `VERIFY` |
| 19 | `git diff --cached --name-only`, `git status --porcelain`, `git rev-parse HEAD` | index empty; HEAD unchanged; no source/test/asset/ledger edits by this verification |

The acceptance copy reports two Python skips versus one in the normal checkout.
The increase matches the recorded post-merge state (the missing-I13-family
negative control becomes visible after the overlay is removed); neither skip is
a failure.

## Reviewed hashes and evidence preservation

- Exercised `all`: `806525451641d92049da3c7276dcac2eb9cd82ba96267a54f2694f32e1a30fc9`.
- Exercised `source`: `323755c4a426ac1afaffa888a6441765a1cfc0f6bfcca0b2b2596159c517652d`.
- Exercised `change`: `66efd4be94ba196157dc9074fabaf06144dac1568ea25a672825dc90df03bd0e`.
- HEAD: `fb50024a1e50b4175b1cce97041696f766cf276c`.
- The `all` scope excludes `docs/agents/runs/`; this report therefore does not
  invalidate the exercised hash. Unaffected earlier-round evidence for changed
  assets, baseline and parity data remains preserved.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer-only lifecycle error on lifecycle/create/apply/archive reads | **Gap (R12-B1)**: the four dispatched spellings and the prior pointer-side forms pass, including `instructions apply`/`create`; a verbatim standard string tag (`!<tag:yaml.org,2002:str> lifecycle`) still silently uses the Store with no `lifecycleError` |
| I13-R6 pointer-only error; invalid lifecycle must not block `validate --changes/--specs`; `validate --all` reports it | **Gap for tagged keys** (R12-B1): pointer `validate --all` wrongly reports Store lifecycle `"valid": true`; a mixed tagged/plain duplicate is not reported; dispatched forms and flow duplicate isolation are green |
| I13-R15 pointer-only scope | **Gap** for tagged keys (R12-B1); dispatched forms correctly emit `lifecycleError` only on the reserved reads and never on generic artifact reads |
| I13-R12 43 I13 matrix rows / 15 requirements / 79-surface baseline / 192-surface 2.2.0 snapshot / 363 merged rows | **Pass** — independent counts and hashes agree; strict parity and the merged-copy parity pass |
| I13-R12 acceptance merge (overlay to 2.3.0 base, overlay removed, snapshot kept, artifacts generated, `verify.sh` green) | **Pass** — fresh temporary-copy simulation; generated artifacts byte-identical |
| Round-11 B1 closure (anchored/tagged/explicit/flow-comment) | **Substantially closed**: every named form and control passes; the AST path still misses `Tagged` key nodes (R12-B1) |
| Dangling-symlink `--code-workspace` refusal | **Pass** — exit 1, no target file; positive path intact |
| Test integrity | **Pass** — 16 I13 + 5 parity tests, no ignore/skip/weakening; tagged-class coverage gap noted (N1) |

## PDSA and lesson candidates

- **Plan:** re-run fmt, Linux/Windows clippy/check, the full suite, strict
  parity, `scripts/verify.sh` and the Python trio; reproduce the four named
  round-11 cases and prior forms; probe adjacent valid YAML spellings around the
  AST model; run a fresh temporary-copy acceptance transition; recompute the
  43/15/79/192/363 invariants.
- **Do:** all gates passed; the four named forms and all prior controls passed;
  the new tests are present; independent probes exposed a `Tagged` key node
  (`!<tag:yaml.org,2002:str> lifecycle`) that the AST getter does not match; the
  acceptance simulation reproduced the recorded artifacts byte-for-byte.
- **Study:** the move to AST-first detection is a real architectural
  improvement and closes the enumerated R11 forms. The remaining defect is
  narrower than R11 but the same class: the AST is only authoritative if the
  key lookup normalizes node metadata. `yaml::get` compares `as_str()`, so
  saphyr’s `Tagged` wrapper hides a semantically identical `lifecycle` key;
  the scanner normalization that handles tags is bypassed because the parser
  accepts the document.
- **Act:** report R12-B1 with exact locations and test gaps; no source or test
  edits are within verifier authority. A tag-aware key comparison (or an
  explicit contract exclusion) is the corrective action.

**Lesson candidate (English, for the orchestrator):** Moving detection to a
parsed AST still needs key lookup that normalizes YAML node metadata. A
`Tagged` scalar is not `as_str()` in saphyr, so `!<tag:yaml.org,2002:str>
lifecycle:` (semantically identical to `!!str lifecycle:`) is missed on both
pointer-only and regular roots, while the scanner that handles tags is not
consulted because the parser accepts the document. Evidence: on the round-12
snapshot `806525…`, pointer-only `store: team` + verbatim-tagged lifecycle with
a Store `review` action returned exit 0 and the Store action; `validate --all`
reported lifecycle `"valid": true`; `instructions apply` returned Store
guidance with no `lifecycleError`; the same document on a regular root returned
`actions: []`, and a mixed tagged/plain duplicate was not reported. PyYAML
compose shows the key value is `lifecycle` under the standard string tag.
Cause confidence high; the pinned
`topLevelLifecyclePairs` predicate was confirmed from the fetched source, not
executed in a rebuilt oracle.
Correction/result: R12-B1. Prevention: include verbatim/local tags and
`%TAG` handles in the key-spelling corpus, and assert parser-vs-detector
agreement on the scalar key value, not only plain `as_str()`. Limits: Linux
host, current snapshot, local probes; no rebuilt oracle.

**Lesson candidate (English, for the orchestrator):** A validator must test the
semantic key set, not the exact node representation. `!!str` and
`!<tag:yaml.org,2002:str>` are the same tag, but only the shorthand survives a
`Value`-only key comparison; a test suite that names the shorthand can pass
while the class remains open. Evidence: the round-12 committed tests use
`&k`/`!!str`, and those pass, while the verbatim form silently substitutes the
Store lifecycle. Cause confidence high. Prevention: pair every “tagged key”
test with its verbatim form and a local-tag form. Limits: local checkout only;
upstream oracle unavailable.

## Remaining unavailable checks and risks

- The recorded oracle checkout is absent, so asset re-capture, the
  completion-registry `--check`, fuzz-fixture regeneration, the full
  differential harness, a rebuilt upstream oracle and a direct execution of the
  pinned `hasLifecycleKey` predicate were not run. The pinned
  `src/core/lifecycle.ts`/`project-config.ts` source was fetched read-only from
  GitHub at commit `1cd87c4…`; its `topLevelLifecyclePairs` filters
  `isScalar(pair.key) && pair.key.value === 'lifecycle'`.
- Native Windows execution, hosted CI, the `i13-review`/`i13-verify` gate
  updates and run-record/event persistence remain outside this verification.
- The valid-YAML probes are Linux/POSIX-only file probes; the behavior is
  platform-independent source logic, but no Windows run reproduces them.
- This report does not accept the change; developer acceptance remains pending.
