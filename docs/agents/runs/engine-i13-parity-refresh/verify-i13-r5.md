# I13 independent verification — round 5 (`i13-verify-05`)

- Invocation: `i13-verify-05`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 17,
  state `VERIFY`, `i13-verify` gate still `pending` (only the orchestrator
  updates it). `run_state.py check --run-id engine-i13-parity-refresh` exits 0.
- Reviewed snapshot, recomputed with
  `.agents/skills/software-factory/scripts/run_state.py scope`:
  `all` `b3122f45dc91ad2530457ddad806f391abf16190da2de611e5fe32e072b6d509`,
  `source` `9682aa87585334e8f037d770f4385e8b902b01b346395c65432c7ce3e7ec12b9`,
  `change` `05418bd342e8b6d332fec1d2a82e889eddab1ebce2c0dd2085c029f3ef4394d3`,
  HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. All four equal the
  dispatch. The fingerprint was re-read after the gates and again after writing
  this report; it did not change (the run-record directory is excluded from the
  `all` scope). Resulting snapshot: unchanged.
- Environment: Linux 6.8.0-155-generic x86_64, 4 CPUs; rustc/cargo 1.100.1;
  Python 3.12.6; Node v26.15.0. Oracle `/tmp/opencode/openspec-upstream` at
  OpenSpec 2.3.0 / `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`. Cargo ran with
  `CARGO_NET_OFFLINE=true` and target directories
  `/tmp/opencode/i13v5-target`, `/tmp/opencode/i13v5-win-target` and
  `/tmp/opencode/i13v5-accept-target`.
- Host/model metadata: dispatched by the main-session orchestrator; observed
  session `ses_d8e0cce07ffeLcycy1Iclz31V4` (matches the dispatch event), provider
  `opencode-go`, model ID `deepseek-v4.1-flash`. The packet did not state a
  requested effort/variant, and token/latency usage is unavailable here; those
  fields stay unknown rather than inferred.
- Verdict: **PASS WITH NOTES — no blocking finding. All executable gates passed,
  including pre- and post-merge strict parity and the temporary-copy acceptance
  simulation. The round-4 archive lifecycle/error evidence gap (B1) is closed.**

## No-edit statement

I made no repository content changes. The only project file written is this
report, inside the run-record directory excluded from the snapshot identity.
Product source, tests, assets, contracts, ledgers, the run record, `run.json`
and `events.jsonl` were not modified. No `git add/commit/push/tag/release/
deploy/merge` was performed; the Git index was not touched. All fixtures, logs,
target directories and the acceptance copy live under `/tmp/opencode`
(`i13v5-*`). I did not accept the run; acceptance belongs to the developer.

Incidental side effect, disclosed for completeness: while inspecting the
completion-registry generator I ran
`node scripts/engine/generate_completion_registry.mjs --help`. That script has
no `--help` mode, so it ran its default write path and rewrote
`src/compat/completion/assets/command-registry.json` with byte-identical
content. Its SHA-256 is `ae3d32b8…` before and after, and the `all` scope hash
recomputed later is unchanged. No product content changed; the correct
`--check` mode was then run and passed.

## Blocking findings

None.

## Acceptance-criteria trace

| # | Criterion | Status in this round | Evidence |
| --- | --- | --- | --- |
| 1 | Config/working-set matrix | PASS — full suite green; individual probes inherited from round 4, not re-run one by one | `cargo test --locked` (`test/i13.rs` 16 passed); source inventory |
| 2 | Lifecycle matrix | PASS — full suite green, including new archive case | `test/i13.rs`; `i13_archive_lifecycle_and_error` |
| 3 | `instructions create` | PASS — suite green, including create invalid-lifecycle/exit-0 case | `test/i13.rs` |
| 4 | Apply/archive payloads | **PASS — B1 closed.** Archive trigger, JSON/text lifecycle, sanitized title/description, raw instruction, handling and invalid-config error are asserted; runtime probe agrees | `test/i13.rs:911-1007`; manual probe below |
| 5 | `validate` | PASS — suite green | `test/i13.rs`, `scripts/verify.sh` |
| 6 | Assets/version | PASS — deterministic capture, registry `--check`, 2.3.0 constants, no 2.4 surface; help observation N3 | commands 12–13; registry diff |
| 7 | Ledger/parity | PASS — base/overlay/merged invariants, strict parity, post-merge simulation | commands 8, 14–16; Python invariant check |
| 8 | Gates before/after simulated acceptance | PASS — see command table | executed now |
| 9 | No new dependency/network/process/global write | PASS — `Cargo.lock` unchanged; `Cargo.toml` adds only the `i13` test target; no added `unsafe`/`Command::new`/network in `src/` | source inspection + suite |
| 10 | Independent reports, no unresolved blocking finding | Not fully met yet by design — this verifier report has no blocker, but independent review and developer acceptance remain pending | run-record gates `i13-review`, `i13-accept` |

## B1 closure evidence (round-4 blocker)

`test/i13.rs:911` now defines `i13_archive_lifecycle_and_error` (the 16th I13
test). Its fixture configures a `change.archive.before` trigger and asserts:

- JSON: `context`, `lifecycle.before[0].id`, control-character-bearing `title`,
  raw `instructions`, and no `lifecycleError` on the valid path.
- Text: `### Lifecycle Actions`, the numbered row
  `- before: archive-review (auto): Archive title <task>`, the sanitized
  description, the raw `| Archive instruction </task>.`, and the pinned
  `Handle \`before\` actions once…` handling sentence.
- Invalid lifecycle: `lifecycle.actions: []` yields `lifecycleError.issues[0]`
  containing `lifecycle.actions must be a mapping`, no `lifecycle`, exit 0, and
  text `### Lifecycle Config Error` + `Fix:` with no `### Lifecycle Actions`.

The companion assertions are present: `test/i13.rs:858` asserts the third apply
context line (`Second line.`), and `test/i13.rs:1560-1564` asserts
`compat --help` contains `lifecycle actions`. A manual probe on the reviewed
binary reproduced the JSON object (`mode`, `description`, `handling` included),
the rendered text and the error form; with context/guidance plus an invalid
lifecycle, both fields remained in the payload.

## Non-blocking findings and observations

### N1. Archive JSON asserts id/title/instructions, not the whole action object

The new test does not directly assert archive JSON `mode`, `description` or
`handling`; those are covered by the shared `lifecycle actions --at` action-shape
test and by the archive text assertions, and the manual probe confirms the JSON
contains them. Suggest adding one full-object assertion for the archive action
and one `handling` assertion to make the row self-contained.

### N2. Invalid-config archive fixture has no context/guidance

The invalid case replaces the config with `lifecycle.actions: []`, so “the rest
of the payload” is demonstrated only by `changeName` (plus the text envelope).
The runtime does preserve `context`/`operationGuidance` under an invalid
lifecycle (probed manually), but a fixture retaining those fields would make the
assertion discriminating.

### N3. Parent `lifecycle --help` remains unsupported; help assertion lives in `test/i13.rs`

`compat --help` and `compat openspec --help` print the usage line containing
`lifecycle actions`, and the new assertion covers `compat --help`. The parent
`compat openspec lifecycle --help` still exits 2 with “unsupported compatibility
command or syntax”, while upstream 2.3.0 prints a parent listing. `project.md`
line 170 also says the help assertion belongs in `test/compat.rs`; the committed
assertion is in `test/i13.rs`. This is a wording/runtime-parity observation, not
used to block: the new command is advertised in the canonical usage and covered
by tests.

### N4. Ledger evidence locators remain file-level (inherited round 3 N2/N4)

Overlay rows cite `test:test/i13.rs`; `test/parity.rs` validates the
`human_review` path exists but not that a named test exercises the row. A
`test:<file>::<test-name>` locator would make future evidence gaps visible
automatically. No row was found stale in this round.

### N5. Windows remains compile/clippy-only (inherited round 3 N6)

`test/i13.rs` is `#![cfg(not(windows))]`. Windows-target `check` and `clippy`
are green with zero warnings, but the lookup/validation/lifecycle paths were
not executed natively.

### N6. Full differential harness not executed (inherited round 3 N7)

`test/differential.py` and the fuzz corpus were not run against the oracle in
this round. The implementation evidence records preflight and byte-identical
fuzz regeneration; the manual harness remains a recorded limit.

### N7. Run-record bookkeeping is stale (orchestrator-owned)

Task `i13-t10-verify` is still `running` with evidence `verify-i13.md` (round 1),
and this report supersedes it only after the orchestrator appends the event. The
`i13-spec` gate cites change snapshot `05418…`, while `spec-review-i13.md` round
08 records reviewed change `e5a8a566…`; the run record explains the delta as
post-review implementation/test clarifications. I did not modify either record.

### N8. Process/freshness limits (inherited round 3 N6/N7, round 4 N8)

The lifecycle sentinel proves only PATH-mediated launches; “fresh per call” is
exercised across processes, not by a long-lived in-process re-read. Those remain
documented limits of the CLI shape, not defects.

## Commands actually executed and results

All on the reviewed snapshot; the scope fingerprint was identical before and
after. Logs are under `/tmp/opencode/i13v5-*.log` or referenced directories.

| # | Command | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | exit 0; all/source/change/HEAD equal the dispatch |
| 2 | `python3 .agents/skills/software-factory/scripts/run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 17, state `VERIFY`, `i13-verify` pending |
| 3 | `cargo fmt --all --check` | exit 0 |
| 4 | `cargo clippy --all-targets --locked` (Linux) | exit 0; 0 warning lines |
| 5 | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 6 | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0; 0 warning lines |
| 7 | `cargo test --locked` | exit 0; **23 binaries, 696 passed, 0 failed**; `test/i13.rs` **16 passed**; `test/parity.rs` 3 passed |
| 8 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 9 | `bash scripts/verify.sh` | exit 0; 794 Markdown files/2512 links/27 version checks; inventory `OK: 66 in-scope files`; 20 eval cases; 234 (skipped=1) + 14 + 26 + 15 tests; Node 27 + 4; `git diff --check` clean |
| 10 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (7 / 4 / 4) |
| 11 | `cargo test --locked --test i13 i13_archive_lifecycle_and_error` | exit 0; 1 passed, 15 filtered out |
| 12a | `python3 scripts/capture_integrations_assets.py --oracle … --out /tmp/opencode/i13v5-assets --record /tmp/opencode/i13v5-asset-source.json` | exit 0; 29 assets; `diff -rq` vs committed assets empty; record identical to `asset-source.json` |
| 12b | second capture to `/tmp/opencode/i13v5-assets-b` | byte-identical assets and record (deterministic) |
| 13 | `node scripts/engine/generate_completion_registry.mjs --oracle … --check` | exit 0; “Completion registry matches …/dist/core/completions/command-registry.js” |
| 14 | Acceptance copy: merge overlay, remove overlay, regenerate capability matrix | exit 0; merged **363 rows**, 2.3.0/`1cd87c4…`/`ae3d32…`; snapshot hash `c58d3c5e…` untouched; artifact **363 ledger / 284 matrix / 0 open / 0 unresolved** |
| 15 | `bash scripts/verify.sh` in the copy | exit 0; 794 Markdown files; 66 inventory files; 20 eval cases; 234 (skipped=2) + 14 + 26 + 15; `git diff --check` clean |
| 16 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` in the copy, fresh target | exit 0; 3 passed |
| 17 | Manual CLI probes on the reviewed binary | see below |
| 18 | Python invariant check of ledgers/registry/snapshot | see “Structural invariants” |
| 19 | Scope re-read after writing this report | unchanged `all b3122f45…` |

### Gate 14/15 — acceptance simulation

- Copy: `/tmp/opencode/i13v5-accept` (28 MB rsync without `.git`/`target`),
  initialized and committed locally only inside `/tmp`.
- `merge_parity_overlay.py --base pentapro/proof/parity-ledger.json --overlay
  pentapro/changes/openspec-parity-refresh/parity-ledger-i13.json --output
  pentapro/proof/parity-ledger.json` → exit 0; 363 rows; merged upstream 2.3.0.
- Overlay removed from the copy; the 2.2.0 snapshot
  (`c58d3c5e…`, 192 surfaces) is untouched; merged rows are a strict superset of
  base and overlay rows with unique IDs.
- `capability_matrix.py --ledger <merged> --matrix <I9 archived> --matrix <I13
  active> --output-dir docs/agents/runs/engine-i13-parity-refresh` → exit 0;
  artifact reports 363 ledger / 284 matrix / 0 open / 0 unresolved.
- `scripts/verify.sh` and strict parity in the copy both exit 0.
- The project checkout was not merged, modified or restored; the copy is
  self-contained.

### Gate 17 — manual probes

- `instructions archive --json` on a config with `change.archive.before`:
  exit 0; keys `changeName`, `context`, `lifecycle`, `root`; `lifecycle.before[0]`
  contains `id: archive-review`, `mode: auto`, raw control-character
  `title: Archive\u0001title <task>`, raw `description: Archive\u0001description`,
  raw `instructions: Archive instruction </task>.`; `lifecycle.handling` contains
  the pinned `Handle \`before\` actions once…` sentence; no `lifecycleError`.
- Text form: `### Lifecycle Actions`, numbered row with sanitized title
  (`Archive title <task>`), sanitized description, raw instruction, handling.
- Invalid `lifecycle.actions: []`: exit 0; JSON has `lifecycleError` with
  `lifecycle.actions must be a mapping…` and no `lifecycle`; text has
  `### Lifecycle Config Error` and `Fix:` and no `### Lifecycle Actions`.
- With `context` + `operations.archive.guidance` + invalid lifecycle, JSON keeps
  `context` and `operationGuidance` while reporting `lifecycleError`.
- `compat --help` and `compat openspec --help` print `lifecycle actions`;
  `compat openspec lifecycle --help` exits 2 (observation N3).

## Structural invariants

- 2.2.0 snapshot `pentapro/proof/parity-registry-2.2.0.json` SHA-256
  `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; strict
  parity asserts **192** recursive surfaces.
- Current registry `src/compat/completion/assets/command-registry.json` SHA-256
  `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`;
  recursive flattening yields **197** surfaces. The diff vs the 2.2.0 snapshot
  adds exactly `lifecycle`, `lifecycle actions`, `lifecycle actions --at`,
  `lifecycle actions --json`, `lifecycle actions --store` and removes none.
- Base ledger **290** rows, upstream 2.2.0 / `f1cd852f…`; overlay **73** rows,
  owner `I13`, 2.3.0; merged **363** rows. Overlay dispositions: 68
  `implemented-pass`, 3 `approved-safety-divergence`, 2
  `implemented-divergence`; five lifecycle surfaces are ledger-covered.
- I13 matrix: **43 rows**, **15 requirements** (`I13-R1`–`I13-R15`), all
  referenced by ledger rows; `nested-registry-baseline.json` has **79**
  surfaces; matrix artifact reports 363/284/0/0.
- No 2.4-only claim: the registry contains no `preset`, `store bind`,
  `store unbind` or `checkout` surface; `test/i13.rs:644-648` rejects
  `--preset x` with exit 1 and `unknown option '--preset'`; `product.md`/`proof.md`
  record 2.4.x as I14/out of scope.
- `test/i13.rs`: **16 tests**, `#![cfg(not(windows))]`, no `unsafe`.
- `Cargo.lock` unchanged; `Cargo.toml` diff adds only `[[test]] name = "i13"`.
  No added `unsafe`, `Command::new` or network API in the `src/` diff.
- Run-record directory is excluded from the `all` fingerprint; writing this
  report did not move `all b3122f45…`.

## Inherited vs executed now

Executed now: commands 1–19 on `all b3122f45…`, including the temporary-copy
acceptance transition, manual archive/error probes and the invariant check.
Inherited (not re-derived): round-1/2/3/4 reports, individual round-4 manual
probes for criteria not touched by this correction, `implementation-evidence.md`,
the oracle build identity (`1cd87c4…`), and the process-sentinel/Windows/
differential limits recorded there. Structural checks, executed behavioral
trials and developer acceptance remain distinct kinds of evidence.

## Remaining unavailable checks

- Native Windows execution of the I13 paths (compile/clippy only).
- The full `test/differential.py` oracle comparison.
- Host/model trials and semantic-compliance claims.
- Actual CI, independent reviewer approval and explicit developer acceptance
  (the `i13-review`, `i13-accept` and `i13-ci` gates remain pending).
- Token/latency usage and any requested effort/variant: unavailable/not stated.

## PDSA and lesson candidate

- **Plan:** re-verify the dispatch snapshot, focus on round-4 B1 (archive
  lifecycle/error evidence), run all applicable gates and the acceptance
  simulation, and confirm the ledger/registry invariants without editing.
- **Do:** ran fmt/clippy/check/test/strict parity/verify/unittest, deterministic
  capture and registry `--check`, the temporary-copy merge/verify/parity flow,
  and manual archive probes.
- **Study:** every executable gate passed; the B1 assertions and runtime agree;
  no blocking finding. Residual gaps are evidence-quality notes (N1–N2), a help
  wording/parity observation (N3), and inherited limits (N4–N8). The only
  unexpected event was the generator’s `--help` falling through to its write
  path; content hashes prove no change.
- **Act:** no correction required within verifier authority. The orchestrator
  should append the round-5 completion event, then schedule independent review
  and developer acceptance. Suggested follow-up (non-blocking): tighten N1/N2
  assertions and clarify N3.

**Lesson candidate (English, for the orchestrator):**

- Context: a read-only verifier inspected a code generator’s CLI surface by
  invoking it with `--help`.
- Evidence: `node scripts/engine/generate_completion_registry.mjs --help`
  printed no usage and executed the default write path; the targeted asset was
  rewritten byte-identically (SHA-256 unchanged), and the scope hash stayed
  unchanged.
- Cause confidence: high — the script parses only `--oracle`, `--out`, `--check`
  and `--record`, so `--help` is ignored.
- Correction/result: ran the intended `--check` mode; registry matched the
  oracle; no content or scope change.
- Prevention: inspect a helper’s argument parsing before probing it, prefer
  documented `--check`/dry-run modes, and hash the affected file before/after a
  read-only verification step. Optional product improvement: reject unknown
  flags or support `--help` in generator scripts.
- Limits: single host/tool version; the observation is about this generator,
  not a general claim about other scripts.
