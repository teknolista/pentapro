# I13 independent review — round 3 (`i13-review-03`)

- Invocation `i13-review-03`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **30**,
  state **REVIEW**; task `i13-t10-review` is running and the `i13-review` gate
  remains `pending` (only the orchestrator updates it).
- Reviewed snapshot, recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` before the
  checks and again after writing this report:
  - `all` `b7e5404544e1a4c6ec47fd5a11cf7a07517f5bdbfac3dd8aa7b1623606f7564b`
  - `source` `888378d70073a723844f8a1699cc6dc024a01ec79b6533bba48d90760b59203a`
  - `change` `13e81a3f1ff17a27d365fd259e8ae8129c757d2a13283213a91010c03b5fa05e`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. `docs/agents/runs/` is excluded from the `all`
  scope, so writing this report does not change the exercised snapshot.
- Environment: Linux `6.8.0-155-generic` x86_64; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`. Cargo ran with `CARGO_NET_OFFLINE=true`;
  probes and logs live under `/tmp/opencode/i13-r3/`.
- Host/model metadata: observed session `ses_d8b108f5fffeGbFnAbHXAr3XiH`, equal
  to the `i13-review-03` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash`
  (`deepseek-v4.1-flash`). The packet did not state a requested model/effort
  variant; token and latency usage are unavailable and remain unknown rather
  than inferred.
- Verdict: **FAIL — two blocking findings remain.** All executable gates I ran
  are green, and the round-1 B1–B4 findings remain closed. The round-2 B5 class
  is **not fully closed**: a `lifecycle:` key in an unparseable document whose
  flow mapping is preceded by a YAML tag or anchor is still invisible to the
  fallback scanner, so a pointer-only repo can silently use the Store lifecycle
  and a regular root can lose its other config fields. The tag-aware key change
  also introduced a new over-permissive acceptance path for semantically
  duplicate keys inside `lifecycle:`.

## No-edit statement

I made no repository content changes other than writing this report. Product
source, tests, assets, contracts, ledgers, `run.json`, `events.jsonl` and the Git
index were not modified. I did not commit, push, tag, release, deploy or merge.
All probes, fixtures and logs live under `/tmp/opencode/i13-r3/`; the project
checkout was not edited by them. I re-fetched the pinned upstream source files
from GitHub read-only to check `hasLifecycleKey`,
`readLifecycleConfigForRoot`, `parseConfigYaml`, `topLevelLifecyclePairs` and
`collectDuplicateKeys`; the recorded local oracle checkout remains unavailable.
I did not accept the run; acceptance belongs to the developer.

## Scope and method

Focused re-review of the round-2 B5 correction and the R13/R14 tag handling on
the final snapshot:

- read the round-1/round-2 reviews, verifier report r15, the run record,
  implementation evidence, the six pillar records, the I13 matrix/ledger and the
  affected source (`project_config.rs`, `yaml.rs`, `root.rs`, `context_cmd.rs`,
  `validate_cmd.rs`, `lifecycle_cmd.rs`, `view.rs`) and tests;
- reproduced the corrected untagged flow/broken-alias/pointer forms and the
  tagged block-root forms as controls, then combined the supported YAML
  spellings (tag/anchor root, flow root, duplicate/broken-alias lifecycle,
  tagged duplicate keys) at the actual entry points;
- re-ran the full Rust suite, strict parity, `scripts/verify.sh`, fmt and
  clippy, and recomputed the baseline/count invariants.

I did not re-audit unrelated I9/I12 behavior; B1–B4 code paths are unchanged
since their closure except for the shared YAML helpers, and the full suite is
green. I did hand-inspect the tag-unwrapping helpers and all their
project-config callers.

## Blocking findings

### B1-r3. The B5 scanner fallback still misses a tagged/anchored flow root, so a pointer-only lifecycle is silently replaced by the Store lifecycle and other config fields are dropped

- Severity: **P2**, blocking.
- Root cause and locations:
  - `src/compat/project_config.rs:629-644` (`first_significant`) skips
    whitespace, comments, `%` directives, `---` and `...`, but not YAML node
    properties (tags `!…`/`!<…>` or anchors `&name`).
  - `:646-649` (`flow_lifecycle_ranges`) only runs when the first significant
    character is `{`; `:779-786` (`forgiving_config_text`) makes the same
    decision. A flow root introduced by `--- !local`, `--- &r`,
    `!<tag:yaml.org,2002:map>` or `&r` is therefore treated as a block root.
  - `:748-750` (`top_level_lifecycle_count`) then falls back to
    `lifecycle_ranges`, which finds no lifecycle entry in the flow text. The
    count is `0`, not “unknown”.
  - `:1242-1254` (pointer-config `Err` branch) uses that count for
    `has_lifecycle`; `src/compat/root.rs:273-293` and `:668-677` use the same
    forgiving text for pointer resolution and the `validate` parse pre-check;
    `src/compat/project_config.rs:198-210` uses it for the forgiving config
    read.
- Trigger: a config document whose root is a flow mapping preceded by a tag or
  anchor and which cannot be parsed because of a duplicate top-level
  `lifecycle:` key or a broken alias inside `lifecycle:`. The committed test
  already uses the same root spelling for the valid case
  (`test/i13.rs:652`: `--- !<tag:yaml.org,2002:map>\n{store: team, ...}`).
- Actual evidence (current binary, `/tmp/opencode/i13-r3/logs/probes-r3.txt`
  and the transcript below):
  1. Pointer config
     `--- !<tag:yaml.org,2002:map>\n{store: team, lifecycle: null, lifecycle: null}`
     → `lifecycle actions --store team --json` returns the Store's `review`
     hook, exit 0; `validate --all --store team` reports the lifecycle item
     `valid: true` (the overall command exits 1 only because of an unrelated
     demo change). Expected: the “only points at store 'team'” error for both
     lifecycle reads (I13-R1/I13-R9, matrix I13-LIFE-05).
  2. Pointer config
     `--- &r {store: team, lifecycle: {actions: *missing}}` →
     `instructions apply --change demo --store team --json` returns the Store's
     `review` lifecycle, exit 0; `context` (no `--store`) exits 1 with
     `invalid_store_pointer` instead of the actionable lifecycle message.
  3. Regular-root config
     `--- !local {schema: spec-driven, context: keep me, lifecycle: null, lifecycle: null}`
     → `instructions create --json` prints “Warning: could not parse …” and
     omits `context`; `validate --changes --json` exits 1 with
     `unparseable_config`. Expected: the rest of the config survives (context is
     kept), `validate --changes`/`--specs` stay green, and only
     `validate --all`/`lifecycle actions` report the duplicate (I13-R6
     isolation, matrix I13-LIFE-02/04).
  4. Store root with the same tagged flow duplicate →
     `lifecycle actions` reports “Could not parse … (duplicated key …)” instead
     of the pinned “Duplicate top-level 'lifecycle' key …” message.
  5. Controls on the current binary: the same forms without the leading tag or
     anchor are handled correctly (`{store: team, lifecycle: null, lifecycle:
     null}` → pointer-only error; `{schema: spec-driven, context: keep me,
     lifecycle: null, lifecycle: null}` → context kept, `--changes` green,
     duplicate message on `--all`), so the defect is the missing node-property
     normalization, not the flow/duplicate logic.
- Contract and upstream: `project.md` resolution rule 3 requires detection of a
  broken-alias `lifecycle:` key; `product.md` I13-R1/I13-R6 require the
  pointer-only error and duplicate/alias rejection with unrelated-command
  isolation; matrix I13-LIFE-02/05 name these classes. Pinned upstream
  `src/core/lifecycle.ts::hasLifecycleKey`/`readLifecycleConfigForRoot` inspect
  the parsed AST before deciding, and `src/core/project-config.ts::parseConfigYaml`
  removes the top-level lifecycle pairs (including tagged/anchor roots) before
  surfacing the rest; source inspection at `1cd87c4…` confirms the expected
  behavior.
- Impact: a pointer-only repo can have its lifecycle silently ignored and the
  Store's lifecycle executed instead (all three reserved reads); a regular
  config with an invalid lifecycle drops context/rules/references and blocks
  otherwise unrelated `validate --changes/--specs`. This is the same
  silent-fallback class as round-2 B5, now limited to node-property-prefixed
  flow roots.
- Correction direction: normalize leading YAML node properties before the
  flow-root decision (or derive top-level lifecycle ranges from a lenient
  AST/pair representation); if a document cannot be parsed and the scanner
  cannot prove the key set, fail closed instead of returning count `0`. Add
  committed tests for the `--- !<tag…>\n{…}` and `--- &anchor {…}` spellings
  with duplicate and broken-alias lifecycles on pointer and regular roots,
  covering `lifecycle actions`, `validate --all`, `validate --changes/--specs`,
  `instructions create|apply`, and the preserved context.
- Regression check: rerun the new cases plus the existing untagged flow,
  broken-alias, BOM, directive, explicit/escaped-key and tagged block forms;
  rerun `cargo test --locked`, strict parity and `scripts/verify.sh`.

### B2-r3. Tag-aware key matching introduced over-permissive acceptance of semantically duplicate keys inside `lifecycle:`

- Severity: **P3**, blocking for this acceptance gate because it is a
  **new** regression in an explicitly named strict-error class.
- Root cause and locations:
  - `src/compat/yaml.rs:133-138` (`scalar_str`) makes a tagged scalar key equal
    to its untagged spelling, and `:157-161` (`get`) now matches on that
    equality.
  - `src/compat/project_config.rs:858-898` (`parse_lifecycle`),
    `:909-991` (`validate_actions`) and `:993-1099` (`validate_triggers`) do not
    detect duplicate keys at these nested levels. `validate_actions` inserts
    into a `BTreeMap` (last value wins), while `yaml::get` returns the first
    matching value; duplicate `title`/`description`/`instructions` keys and
    duplicate `lifecycle` fields are therefore accepted with ambiguous
    first/last behavior.
  - Plain duplicates are still rejected by `saphyr`, but `!local a` and `a`
    are distinct YAML nodes (different tags), so the parser accepts the
    document and the semantic duplicate is never reported. Before the tag
    change, `key.as_str()` rejected the tagged key as a non-string key; the
    correction replaced that rejection with acceptance without adding the
    upstream semantic duplicate scan.
- Trigger and actual evidence (current binary):
  - `lifecycle:\n  actions:\n    a:\n      instructions: One.\n    !local a:\n      instructions: Two.`
    → `lifecycle actions --json` exits 0 and returns instruction `Two.`; the
    expected pinned result is `Duplicate action id 'a' in lifecycle.actions.`
  - Duplicate `!local title` → exit 0 with `title: First` (first-wins); duplicate
    `!local on` in a trigger → exit 0 with the first hook; duplicate
    `!local actions` at the lifecycle level → exit 0.
  - Plain duplicate controls still fail through the parser, so the gap is
    specifically the tag/plain semantic duplicate pair.
- Contract and upstream: `product.md` I13-R6 explicitly requires rejection of
  “duplicate keys inside action/trigger mappings (including title/description)”
  and “duplicate action IDs (including duplicate YAML keys)”; matrix
  I13-LIFE-02 names the class. Pinned upstream `collectDuplicateKeys` walks the
  lifecycle AST and compares key scalar values, reporting
  `Duplicate action id '…'`/`Duplicate key '…' in lifecycle.…`; the local
  top-level mixed-duplicate tests (`test/i13.rs:651`, `:656`, `:895`, `:909`)
  already encode the same semantic-key rule at the lifecycle top level.
- Impact: a strict parser accepts a lifecycle that upstream rejects, with
  silently chosen action/trigger/instruction values. No test asserts the
  tagged nested duplicate forms.
- Correction direction: add semantic duplicate-key detection over every mapping
  inside `lifecycle:` (lifecycle fields, each action mapping and its fields,
  each trigger mapping), using `scalar_str` and the upstream messages; do not
  rely on `saphyr` duplicate rejection. Add committed tests for a tagged
  duplicate action ID, action field (`title`/`description`/`instructions`),
  lifecycle field and trigger key.
- Regression check: rerun the strict-error matrix, the valid tagged-root/value
  matrix and the full suite.

## Closure of the earlier findings

| Finding | Result on this snapshot | Evidence |
| --- | --- | --- |
| B1 truncated reference availability | **Carried forward closed.** The relevant `context_cmd.rs`/`references.rs` paths are unchanged from round-2 closure; full suite green. Not re-probed in this round. | round-2 report; `test/i13.rs` truncation assertions; `cargo test` |
| B2 reference-safety evidence/tests | **Carried forward closed.** Hostile artifact/apply/context assertions unchanged; full suite green. | round-2 report; `test/i13.rs`; `cargo test` |
| B3 wrong-family parity | **Closed.** `PENTAPRO_PARITY_STRICT=1` passes, including `wrong_family_row_is_rejected`. | `test/parity.rs`; `/tmp/opencode/i13-r3/logs/parity-strict.log` |
| B4 baseline freeze/dispositions | **Closed.** Independently recomputed 79 surfaces and SHA-256 `4c5525ac…`; base 290 + overlay 73 = 363 rows; 43 I13 matrix rows / 15 requirements. | `nested-registry-baseline.json`; `parity-ledger-i13.json`; `capability-matrix.md` |
| B5 flow-style pointer/forgiving lifecycle | **Not fully closed; blocking residual B1-r3.** Untagged flow, broken-alias, explicit/escaped/anchor-key, BOM/directive and tagged block forms pass; tagged/anchored **flow roots** with duplicate or broken lifecycle fall through the scanner. | probes P1–P8; source locations above |
| R13 tagged roots/values | **Substantively fixed for valid documents**, but the unparseable tagged-flow root combination above remains. The new tag-aware key matching also created B2-r3. | `src/compat/yaml.rs:133-161`; `test/i13.rs:1552-1594`; probes |
| R14 tagged-root duplicate count | **Fixed for valid/block and mixed tagged/plain top-level duplicates**; the tagged-flow duplicate forms still report parse errors or evade the pointer guard (B1-r3). | `src/compat/project_config.rs:731-750`, `:1228-1254`; probes |

## Non-blocking findings

### N1. Implementation/process records still pin the pre-r15 change/all hashes and overstate closure

- Severity: **P3 record accuracy**.
- `implementation-evidence.md:3-5` records change `66efd4…` and all
  `d95d4f…`; the reviewed snapshot is change `13e81a…` / all `b7e540…`
  (source and HEAD are current). The difference is change-scope record text,
  not source.
- `process.md:45-46` leaves T10a/T10b unchecked while verification is done and
  review is running; `process.md:136` and `change.md:3` say the verifier closed
  the lifecycle-detection class, which the residuals above contradict.
  These are orchestrator-owned updates for acceptance, not product behavior.
  The run record itself correctly keeps `i13-verify` passed, `i13-review`
  pending and `i13-accept` pending; I did not modify it.

### N2. Pointer-form tests assert only one entry point; the new cross-products are untested

- Severity: **P3 test evidence**.
- `test/i13.rs:634-679` exercises the pointer lifecycle forms only through
  `lifecycle actions`; the shared pointer error is also consumed by
  `validate --all` and `instructions create|apply`, but no committed assertion
  covers those for the flow/tag/broken-alias forms (the initial block-pointer
  case does cover `apply` at `:691-714`).
- The regular tagged-root mixed-duplicate test (`:909-925`) asserts
  `validate --all`/`--changes/--specs` but not `lifecycle actions` (the r15 N1
  note); there is no committed tagged-flow duplicate or nested tagged-duplicate
  test. These omissions are why B1-r3/B2-r3 were not caught by the suite.
- Correction direction: add the entry-point assertions while fixing the two
  blocking findings; no separate test-only work is required beyond that.

### N3. `lifecycle: !!null` / `actions: !!null` are rejected as wrong shapes although upstream resolves them to null

- Severity: **P3 tag parity**.
- `src/compat/project_config.rs:858-865` and `:914-923` test `raw.is_null()`
  before unwrapping tags; `!!null` is a `Tagged` node in the local model, so the
  null check misses it and `mapping_node` then fails. Probe:
  `schema: spec-driven\nlifecycle: !!null\n` → invalid “lifecycle must be a
  mapping” exit 1; pinned upstream `parseDocument(...).toJS()` yields `null`
  and treats it as an empty lifecycle. This errs on the strict side (no silent
  acceptance), so it is not blocking; it is a remaining tag-value spelling.
- Correction direction if desired: unwrap tags before the null check (a
  `scalar_is_null` helper) and add the `!!null` spelling to the empty-lifecycle
  test; this should be handled in the same batch as B1-r3/B2-r3 rather than
  opening another review round.

## Test integrity and authority

- `cargo test --locked`: 23 binaries, **698 passed, 0 failed, 0 ignored**;
  `test/i13.rs` **16**, `test/parity.rs` **5**. No `#[ignore]`, `should_panic`,
  disabled assertion, test-configuration change or protected-test weakening was
  found. `test/i13.rs` remains `#![cfg(not(windows))]`, the recorded platform
  limit; the capability-matrix `skipTest` only activates after the I13 overlay
  is merged (post-acceptance).
- The new guards are real assertions: the family guard, baseline count/hash and
  lifecycle disposition are exercised by failing copies; the new tag tests
  exercise the valid forms at `lifecycle actions`/`validate`. The B1-r3/B2-r3
  gaps are missing cross-product tests, not deleted or weakened tests.
- I did not edit product/source/test/asset/ledger/`run.json`/`events.jsonl` or
  the Git index, and did not commit, push, tag, release, deploy or merge. This
  report is the only repository file I wrote.

## Commands and probes actually run

| # | Command/probe | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before and after | all/source/change/HEAD equal the dispatch; unchanged after writing this report |
| 2 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` 16, `test/parity.rs` 5; `/tmp/opencode/i13-r3/logs/test-all.log` |
| 3 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed**; `/tmp/opencode/i13-r3/logs/parity-strict.log` |
| 4 | `bash scripts/verify.sh` | exit **0**; 807 Markdown files, 2512 local links/anchors, 27 version checks, 0 issues; inventory 66; 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4; `/tmp/opencode/i13-r3/logs/verify.log` |
| 5 | `cargo fmt --all --check`; `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings` | exit 0; no diagnostics; `/tmp/opencode/i13-r3/logs/clippy.log` |
| 6 | `/tmp/opencode/i13-r3/logs/probes-r3.txt` (P1–P11) | controls pass; P1/P2/P3/P6/P7 reproduce B1-r3; P9/P10 reproduce B2-r3; P11 dangling symlink refusal passes |
| 7 | Store-root tagged-flow duplicate probe | reports “Could not parse” rather than the duplicate message (B1-r3) |
| 8 | Baseline/ledger invariants | 79 surfaces / `4c5525ac…`; 290 base + 73 overlay = 363; 43 I13 matrix rows / 15 requirements; 284 matrix rows = 241 I9 + 43 I13; 2.2.0 snapshot file SHA `c58d3c5e…` |
| 9 | `git diff --cached --name-only`; `git rev-parse HEAD`; `git status --porcelain` | index empty; HEAD unchanged; only run-record reports are untracked |

## Evidence counts and documentation consistency

- Confirmed: **698 total**, **16 `test/i13.rs`**, **5 `test/parity.rs`**;
  `implementation-evidence.md:16` records the same. `capability-matrix.md`
  records 363 ledger rows / 284 matrix rows / 0 open / 0 unresolved; the
  invariant recount agrees.
- `implementation-evidence.md` has the stale change/all hashes noted in N1.
  `change.md`/`process.md` status text is ahead of the independent evidence and
  needs the orchestrator’s acceptance-time update. `proof.md`, the ledger
  overlay, `nested-registry-baseline.json` and `registry-coverage.md` are
  internally consistent with the 2.2.0 base / 2.3.0 overlay transition.
- The asset provenance contract items (lockfile hash, per-file dist/checkout
  origin) remain as recorded in the earlier notes; no asset re-derivation was
  performed this round.

## Acceptance-criteria trace (focused)

| Criterion | Result |
| --- | --- |
| 1 config/working-set matrix | B1/B2 inherited closed; B1-r3 shows invalid tagged-flow lifecycle can still drop config fields |
| 2 lifecycle matrix | **Fail**: B1-r3 (pointer/forgiving tagged-flow) and B2-r3 (nested semantic duplicates) |
| 3 `instructions create` | Pass for normal cases; B1-r3 pointer tagged-flow lifecycleError case is silently replaced by the Store lifecycle |
| 4 apply/archive payloads | Pass for normal cases; B1-r3 applies to the pointer-only `apply` surface |
| 5 `validate` | **Fail** for tagged-flow duplicate isolation; nested tagged duplicates are accepted as valid |
| 6 assets/version | Local manifest/hash/version checks and the full suite pass; oracle re-capture inherited unavailable |
| 7 ledger/parity | **Pass**: strict parity 5, baseline 79/hash, 43/15/363/284 invariants; I13-LIFE-02/05 dispositions are overclaimed for the failing cross-products |
| 8 gates before/after merge | Full suite, strict parity, verify.sh, fmt and Linux clippy pass; the temporary-copy acceptance simulation is inherited, not repeated here |
| 9 no dependency/network/global write | No new crate, runtime network or subprocess surface observed; the dangling-symlink target refusal now passes |
| 10 independent reports + developer acceptance | This report exists; developer acceptance is pending and not given here |

## PDSA and lesson candidates

- **Plan:** re-review B5 and the R13/R14 tag residuals on the final snapshot;
  combine supported YAML spellings (tag/anchor × flow root × duplicate/broken
  lifecycle × pointer/regular) at the entry points; rerun the full gates; keep
  the checkout read-only.
- **Do:** ran the full suite, strict parity, `verify.sh`, fmt and clippy, the
  probe matrix, the baseline/ledger invariants and the Git/index checks;
  re-fetched the pinned upstream lifecycle/config source read-only.
- **Study:** all executable gates are green and B1–B4 plus the normal tag forms
  are sound. The B5 fix is correct for valid documents and untagged/block
  unparseable forms, but not for a tagged/anchored flow root: the scanner
  returns count `0`, so the pointer guard silently accepts the Store lifecycle
  and the forgiving read drops context. Separately, tag-aware key matching made
  tagged nested duplicate keys accepted where upstream rejects them. The
  dangling-symlink refusal is fixed.
- **Act:** no source/test edits are within reviewer authority; report the two
  blockers with exact probes and corrective directions, plus the P3 notes. A
  new snapshot and focused re-review are required.

**Lesson candidate (English, for the orchestrator):** A fallback scanner for
unparseable YAML must normalize the same root spellings the AST path supports,
including YAML node properties (tags and anchors) before a flow collection.
Evidence: on this snapshot `--- !<tag:yaml.org,2002:map>\n{store: team,
lifecycle: null, lifecycle: null}` returned the Store `review` lifecycle with
exit 0 and `validate --all` lifecycle `valid:true`, while the identical untagged
flow document produced the required pointer-only error; a regular-root variant
dropped `context` and failed `validate --changes`. Cause confidence high.
Correction/result: reported as B1-r3 with the `first_significant`,
`flow_lifecycle_ranges`, `forgiving_config_text` and pointer-fallback locations.
Prevention: test the cross-product of every supported root spelling with the
unparseable/duplicate lifecycle class at every consumer, not only the valid-AST
case. Limits: Linux host, current snapshot, local probes; no hosted CI or
recorded oracle build.

**Lesson candidate (English, for the orchestrator):** When tag-aware key
comparison is introduced to make `!local key` equal to `key`, semantic duplicate
detection must be applied recursively at every mapping level; otherwise
previously rejected tagged duplicates become last-wins/first-wins acceptance.
Evidence: `lifecycle: {actions: {a: ..., !local a: ...}}` and a tagged duplicate
trigger `on` both exited 0, returning one silently chosen value, while pinned
upstream `collectDuplicateKeys` reports `Duplicate action id 'a'`/`Duplicate key
'on'`. Cause confidence high. Correction/result: reported as B2-r3 with the
`scalar_str`/`get` and `parse_lifecycle`/`validate_actions`/
`validate_triggers` locations. Prevention: add duplicate-key detection at the
same time as key normalization, with tagged duplicate fixtures at each level.
Limits: Linux host, current snapshot, local probes; source inspection of the
pinned upstream, not a rebuilt oracle.

## Remaining unavailable checks and risks

- The recorded local oracle build `/tmp/opencode/openspec-upstream` is absent;
  asset re-capture, the completion-registry `--check`, fuzz regeneration and the
  full differential harness were not re-run. The relevant upstream semantics
  were verified by reading the pinned `1cd87c4…` source files, not by running a
  rebuilt oracle.
- Native Windows execution was not run; the r15 Windows-target compile/clippy
  evidence is inherited. Hosted CI, the `i13-review` gate update and explicit
  developer acceptance remain outside this review.
- The current strict-parity and collection gates are green; they do not cover
  the B1-r3/B2-r3 probes, which is why the blocking findings stand.

## No acceptance

I did not accept the run or the change. The findings above are for the
implementer and orchestrator; only the developer may accept the result. The
reviewed snapshot is the `b7e540…` / `888378…` / `13e81a…` / `fb50024…` set
stated at the top; any fix requires a new snapshot and a focused re-review.
