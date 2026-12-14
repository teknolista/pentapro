# I13 independent verification — final round 17 (`i13-verify-17`)

- Invocation `i13-verify-17`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version **33**,
  state **VERIFY**. The `i13-verify` gate remains `pending` with this report as
  its evidence path; only the orchestrator updates gates and events.
- Snapshot recomputed with
  `python3 .agents/skills/software-factory/scripts/run_state.py scope` at the
  start of this invocation, before any check:
  - `all` `ca8c189a8075c97eda47f7d818b988da74bfc333dca56df954460a7ea86546e4`
  - `source` `d28b4ed48f9e5023b3787248b1f5ff9710fbe0a44b7fea663fe4e7a13c7a4a2b`
  - `change` `fe57302b3f8eff3e60816dddbb29027bdd9fd8334974145a0465ac324eaa1b34`
  - HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`
  All four equal the dispatch. During the run another session created an
  unrelated untracked document `docs/pentapro-software-factory-improvements.md`
  at 12:14:43 -03; it was not created or modified by me and was left untouched.
  That external file now makes the live `source`/`all` hashes differ
  (`70a09844…` / `09e47a31…`); the `change` hash and HEAD are unchanged. All
  checks below ran on the dispatch-equal snapshot, and the acceptance copy at
  12:14:10 predates the external file.
- Environment: Linux `6.8.0-155-generic` x86_64, 4 CPUs; rustc/cargo `1.100.1`;
  Python `3.12.6`; Node `v26.15.0`; `x86_64-pc-windows-msvc` target installed.
  Cargo ran offline (`CARGO_NET_OFFLINE=true`) with an isolated target
  `/tmp/opencode/i13-r17/target`. Probes, logs, fixtures and the acceptance copy
  live under `/tmp/opencode/i13-r17/`.
- Host/model metadata: observed session `ses_d8ae7e03cffepotaNqagsyrqRu`, equal
  to the `i13-verify-17` `dispatched` event in `events.jsonl`; provider
  `opencode-go`; observed model `DeepSeek V4.1 Flash` (`deepseek-v4.1-flash`).
  The packet did not state a requested model/effort variant; token and latency
  usage are unavailable and remain unknown rather than inferred.
- **Verdict: PASS WITH NOTES — no blocking functional/security defect in the
  dispatched correction batch.**
  - The dispatched `--- !local` / `--- &r` marker-line, uniformly indented
    block-root corrections pass on pointer and regular roots for duplicate and
    single-lifecycle forms, including all reserved reads, scope isolation and
    preserved context.
  - Tagged/anchored flow duplicates and nested tagged duplicate
    action/title/on messages pass behaviorally and are asserted in probes.
  - One additional exotic spelling outside the dispatched marker-line forms
    still bypasses duplicate detection (`---\n!local\n  …`); per the developer's
    bounded-outcome rule this is recorded as a non-blocking limitation, not a
    new round.
  - Committed test breadth remains slightly short of the implementation
    evidence wording for regular-root duplicate marker-line and regular
    tagged/anchored flow duplicates; behavior passes independently. This is a
    non-blocking test-breadth gap under the bounded-outcome rule.

## No-edit statement

I made no repository product/source/test/asset/ledger/run-record or Git-index
changes. The only file I wrote in the repository is this report; all other
output was under `/tmp/opencode/i13-r17/`. `git diff --cached` stayed empty and
HEAD stayed `fb50024a1e50b4175b1cce97041696f766cf276c`. I did not edit the
concurrently created `docs/pentapro-software-factory-improvements.md`. I did
not commit, push, tag, release, deploy or merge. I did not accept the run;
developer acceptance remains pending and belongs to the developer.

## Findings

### Blocking findings

None.

### Non-blocking notes

- **N1. Exotic standalone-property-line spelling still bypasses duplicate
  detection.** `block_base_indent` (`src/compat/project_config.rs:587-600`)
  excludes document-marker lines (`--- !local` counts as a marker) but not a
  standalone node-property line. For
  `---\n!local\n  store: team\n  lifecycle: null\n  lifecycle: null\n`,
  `!local` contributes base indent `0`, so the indented `lifecycle:` lines are
  not counted and the pointer config silently uses the Store lifecycle
  (`lifecycle actions --store team --json` exit 0, `validate --all` exit 0).
  On a regular root the same duplicate form fails root resolution with
  `invalid_store_pointer` ("could not be read as YAML") instead of preserving
  context and reporting `Duplicate top-level 'lifecycle'`. The equivalent
  single-lifecycle marker-newline document works (`actions --at` returns `a`,
  `validate --all` `valid: true`), proving the YAML spelling is accepted. This
  is not one of the dispatched `--- !tag`/`--- &anchor` marker-line forms; per
  the bounded-outcome rule it is a non-blocking exotic-spelling note. Probe
  evidence: `probes/work/results.tsv` (5 FAIL rows, all `*-marker-newline-tag-*`)
  and `probes/work/logs/d-*marker-newline-tag*.out`.
- **N2. Committed test breadth for regular-root duplicates.** The new
  assertions cover pointer tagged/anchored marker-line duplicate and single
  forms (`test/i13.rs:659-661`), regular tagged/anchored marker-line single
  forms (`:1586-1587`), and nested tagged duplicate action id/title/on messages
  (`:1718-1729`) through the green suite. However `test/i13.rs` still has no
  committed regular-root duplicate marker-line block case
  (`--- !local\n  schema: …\n  lifecycle: null\n  lifecycle: null`) and no
  committed regular-root tagged/anchored flow duplicate case
  (`--- !local\n{schema: ……}` / `--- &r {…}`); the only regular flow duplicate
  assertion is untagged at `:886`. Independent probes cover all these forms and
  pass. This is a non-blocking test-breadth gap under the bounded-outcome rule;
  `implementation-evidence.md` wording that tests cover marker-line block roots
  and flow duplicates is accurate for the pointer cases and regular singles but
  overgeneral for the regular duplicates.
- **N3. Inherited notes.** `!!null` remains rejected where `~`/verbatim/local
  null tags resolve to empty (inherited review N3, non-blocking). The
  unterminated-flow fallback and shared-helper breadth notes from earlier
  rounds were not re-derived this round. The acceptance transition was a
  temporary-copy simulation only.

## Checks actually run

| # | Command | Result |
| --- | --- | --- |
| 1 | `run_state.py scope` before checks and before writing this report | initial `all/source/change/HEAD` equal the dispatch; pre-report rerun differed only because the external untracked document appeared at 12:14:43 |
| 2 | `CARGO_NET_OFFLINE=true cargo fmt --all --check` | exit 0 (`logs/gates-linux.log`) |
| 3 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| 4 | `CARGO_NET_OFFLINE=true cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 (`logs/gates-win.log`) |
| 5 | `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| 6 | `CARGO_NET_OFFLINE=true cargo test --locked` | exit 0; 23 binaries, **698 passed, 0 failed, 0 ignored**; `test/i13.rs` **16**, `test/parity.rs` **5** (`logs/cargo-test.log`) |
| 7 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; **5 passed** (`logs/parity-strict.log`) |
| 8 | `bash scripts/verify.sh` | exit 0; 809 Markdown files, 2512 links/anchors, 27 version checks, 66 inventory files, 20 evaluation cases; Python 234 (skipped=1), 14, 26, 15; Node 27 and 4 (`logs/verify.log`) |
| 9 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (`logs/py-trio.log`) |
| 10 | `/tmp/opencode/i13-r17/probes/run.sh` (122 checks) | exit 0; **117 PASS, 5 FAIL**, all 5 are N1 marker-newline exotic-spelling probes (`logs/probes.log`, `probes/work/results.tsv`) |
| 11 | Exact dispatched and correction probes | all PASS: pointer `--- !local`/`--- &r` indented duplicate and single, alias; regular duplicate/single with preserved `keep me`, `--changes/--specs` green, `--all` duplicate, `actions` duplicate, single action `a`; tagged/anchored flow duplicates pointer and regular; nested tagged action id/title/description/instructions/on/mode messages; prior flow/BOM/directive/explicit/alias/tag/anchor spellings; `validate --changes/--specs` green and store tagged flow duplicate (`probes/work/logs/`) |
| 12 | Dangling symlink and symlinked-ancestor `--code-workspace` probes | exit 1, “symbolic link” for dangling link, “must be inside the OpenSpec root” for symlinked-ancestor child, no outside target created; existing-symlink overwrite refused (`probes/work/logs/e-*.out`) |
| 13 | Temporary-copy acceptance simulation (`/tmp/opencode/i13-r17/accept`) | merge **363** rows (290 + 73) to 2.3.0/`1cd87c4e811dbfe6f3bd380fe111aafa2fee017e` (`bba3fc92…`); overlay removed; 2.2.0 snapshot unchanged (`c58d3c5e…`); `capability_matrix.py` regenerated matrix `c539c2f5…` and release notes `4c024c73…` byte-identically and `--check` exit 0; strict parity on the copy with fresh target **5 passed**; acceptance `scripts/verify.sh` exit **0** (234 Python skipped=2, 14, 26, 15; Node 27 and 4) (`logs/accept-*.log`) |
| 14 | Independent invariants | I13 matrix **43** rows; I13 requirements **15**; pre-I13 baseline **79** surfaces with sorted SHA-256 `4c5525ac…`; 2.2.0 snapshot **192** flattened surfaces and file SHA `c58d3c5e…`; base **290** + overlay **73** = **363**; merged matrix rows **284** = 241 I9 + 43 I13 |
| 15 | `git diff --cached --name-only`; `git rev-parse HEAD`; `git status --porcelain` | index empty; HEAD unchanged; no repository edits by this verifier apart from this report; external untracked doc preserved |
| 16 | `python3 scripts/validate_collection.py`; `git diff --check`; `run_state.py scope` after writing this report | validate exit 0; 811 Markdown files (including the external untracked document and this report), 2512 links/anchors, 0 issues; diff-check exit 0; live `source`/`all` remain `70a09844…`/`09e47a31…` from the external file, `change`/HEAD unchanged (`logs/validate-after-report.log`, `logs/diff-check.log`) |

The acceptance-copy parity run was first attempted with a seeded target that
Cargo considered up to date; because `env!("CARGO_MANIFEST_DIR")` could still
point at the original checkout, I discarded that evidence and reran in a fresh
empty `accept-target2`; the log shows `Compiling pentapro-engine (/tmp/opencode/i13-r17/accept)`
before the 5 passing tests.

## Criterion trace (focused)

| Criterion | Result |
| --- | --- |
| I13-R1 pointer lifecycle errors on lifecycle/create/apply/archive | **Pass** for dispatched marker-line tagged/anchored indented block duplicate/single/alias forms and prior flow spellings; pointer `create/apply/archive` return `lifecycleError`, `validate --changes/--specs` remain green. Exotic standalone-property-line duplicate form: **Note N1** |
| I13-R6 strict lifecycle parsing, duplicate keys/action IDs | **Pass** for top-level duplicates on marker-line/flow/non-indented roots and nested tagged/plain action id, title, description, instructions, lifecycle field, trigger on/mode; nested tagged duplicate messages asserted in suite. Regular duplicate marker-line/flow test breadth: **Note N2** |
| I13-R7 `lifecycle actions` valid tagged roots | **Pass**; marker-line single-lifecycle tagged/anchored regular roots resolve action `a` in trigger order; `validate --all` `valid: true`; pointer single form reports pointer-only lifecycle error |
| I13-R9 create/apply/archive pointer lifecycleError | **Pass** for all dispatched pointer forms and flow/anchor forms; no Store lifecycle leaked; regular duplicate create preserves context and includes `lifecycleError` |
| I13-R10 `validate --all` finding/exit and scope isolation | **Pass** for dispatched forms: regular duplicate `--all` `Duplicate top-level 'lifecycle'`, `--changes/--specs` exit 0; pointer `--all` pointer-only lifecycle error exit 1; single valid root `valid: true` exit 0 |
| I13-R15 generic artifact reads omit lifecycle | Inherited; unchanged by this correction and covered by the green suite |
| I13-R12 acceptance invariants and generation | **Pass** in the temporary copy; 43/15/79/192/290+73=363/284 reproduced; generated artifacts byte-identical |
| I13-R11 assets/version | Inherited; full suite/verify pass; no oracle re-derivation |
| I13-R13/R14 offline and behavior preservation | Full suite, verify and acceptance verify pass; no new runtime dependency or network surface observed from this wording/time-bounded change |

## Test integrity

- `cargo test --locked`: 23 binaries, **698 passed, 0 failed, 0 ignored**;
  `test/i13.rs` **16**, `test/parity.rs` **5**. No `#[ignore]`, disabled
  assertion, test-configuration change or protected-test weakening was found.
  `test/i13.rs` remains `#![cfg(not(windows))]`.
- The notes above are about missing regular-root cross-product assertions and
  an exotic spelling, not deleted or weakened tests.

## PDSA

- **Plan:** re-verify the final correction batch on the dispatch-equal
  snapshot: marker-line `--- !tag`/`--- &anchor` uniformly indented block roots
  (duplicate/single/alias, pointer/regular, all consumers), tagged/anchored
  flow duplicates, nested tagged duplicate messages, prior spellings, dangling
  symlink, full gates, temporary-copy acceptance simulation and invariants.
- **Do:** ran fmt, Linux clippy, Windows check+clippy, offline 698-test suite,
  strict parity, `scripts/verify.sh`, Python trio, a 122-check probe matrix,
  acceptance transition on a temporary copy with fresh-target strict parity and
  verify, and independent invariants.
- **Study:** all dispatched corrections and checks pass. The only probe failures
  are the exotic `---\n!local\n  …` duplicate spelling (valid YAML, single form
  works, duplicate bypasses scanner) and no regular-root duplicate
  marker-line/flow committed assertions remain; the external untracked document
  appeared concurrently and changed live snapshot hashes. A seeded-target
  acceptance parity attempt was correctly rejected as stale and rerun fresh.
- **Act:** read-only verifier; recorded the two non-blocking notes and evidence
  in this report. No source/test edit and no new verification round requested
  under the developer's bounded-outcome rule.

### Lesson candidates (English, for the orchestrator; persistence pending)

1. **Context:** the marker-line block-root correction excluded document-marker
   lines from the base-indent calculation but not standalone node-property
   lines (`---` then `!local` on its own line). **Evidence:** valid
   single-lifecycle marker-newline document resolves action `a` and validates
   `valid: true`, while the duplicate form silently uses the Store lifecycle on
   a pointer root and fails root resolution on a regular root. **Cause
   confidence:** high. **Correction/result:** reported as N1 non-blocking under
   the bounded rule (5 probe failures out of 122). **Prevention:** normalize
   property-only lines the same way as inline marker properties, or fail closed
   when an unparseable document's key set cannot be proved. **Limits:** Linux
   host, current snapshot, local probe evidence; no new round authorized.
2. **Context:** implementation evidence says committed tests cover
   marker-line block roots and flow duplicates, but the regular-root duplicate
   variants are only probed. **Evidence:** `test/i13.rs:659-661` are pointer
   forms, `:1586-1587` are regular singles, `:886` is an untagged regular flow
   duplicate; no regular tagged/anchored flow duplicate or regular indented
   marker-line duplicate assertion exists. **Cause confidence:** high.
   **Corrected result:** N2 non-blocking test-breadth note; behavior verified by
   independent probes. **Prevention:** for each corrected spelling/consumer
   matrix, assert the regular and pointer duplicate/single cases explicitly and
   check the claim against asserted test strings. **Limits:** this repository
   and snapshot only.

## Remaining unavailable checks and risks

- Native Windows execution (only compile/clippy on the installed target),
  hosted CI, model/host trials, the full differential harness, oracle asset and
  completion-registry re-derivation, and semantic compliance remain unavailable
  and inherited from earlier rounds, not repeated here.
- The acceptance transition is a temporary-copy simulation, not a commit,
  push, merge, release, deployment or developer acceptance.
- Gate updates, run-record updates and event appends belong to the
  orchestrator; developer acceptance remains pending.

## No acceptance

I did not accept the run or the change. This is the single final focused
verification outcome for round 17; only the developer may accept the result.
