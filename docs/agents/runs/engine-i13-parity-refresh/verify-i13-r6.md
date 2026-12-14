# I13 independent verification — round 6 (`i13-verify-06`)

- Invocation: `i13-verify-06`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 18,
  state `VERIFY`, `i13-verify` gate still `pending` (only the orchestrator
  updates it). `run_state.py check --run-id engine-i13-parity-refresh` exits 0.
- Reviewed snapshot, recomputed with
  `.agents/skills/software-factory/scripts/run_state.py scope`:
  `all` `1656cefacc372a4956af50fbe883db03f98579e0c67f4d8b2cbd5267eff7afc9`,
  `source` `31a44d3d477d78833ed38d41151fd2266726fc4550af531454db81d78849a995`,
  `change` `d3286bed3e20c14242f3b37513579262fa523d1734dbeb40a1bce7f8495bb36e`,
  HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. All four equal the
  dispatch. The fingerprint was re-read after the gates and after writing this
  report; it did not change (the run-record directory is excluded from the
  `all` scope). Resulting snapshot: unchanged.
- Environment: Linux 6.8.0-155-generic x86_64, 4 CPUs; rustc/cargo 1.100.1;
  Python 3.12.6; Node v26.15.0. Cargo ran with `CARGO_NET_OFFLINE=true` and
  target directories `/tmp/opencode/i13v6/target`,
  `/tmp/opencode/i13v6/win-target` and `/tmp/opencode/i13v6/accept-target`.
- Host/model metadata: dispatched by the main-session orchestrator; observed
  session `ses_d8bfc59b4ffepOxnvCQwHoFS6s` (matches the dispatch event),
  provider `opencode-go`, model ID `deepseek-v4.1-flash`. The packet did not
  state a requested effort/variant, and token/latency usage is unavailable
  here; those fields stay unknown rather than inferred.
- Verdict: **PASS WITH NOTES — no blocking finding. Every executable gate
  passed, including the temporary-copy acceptance transition and strict parity
  before and after the merge.**
- Exercised scope: `all 1656cefacc372a4956af50fbe883db03f98579e0c67f4d8b2cbd5267eff7afc9`.
  Round-5 evidence for untouched facets can be preserved against this scope;
  only the delta since round 5 is re-derived where it matters.

## No-edit statement

I made no repository content changes. The only project file written is this
report, inside the run-record directory excluded from the snapshot identity.
Product source, tests, assets, contracts, ledgers, `run.json` and
`events.jsonl` were not modified. No `git add/commit/push/tag/release/deploy/
merge` was performed; the Git index was not touched (`git diff --cached` is
empty). Builds, logs, the manual probe project and the acceptance copy live
under `/tmp/opencode/i13v6/`. The temporary copy was initialized as a local Git
repository only inside `/tmp`, never in the project checkout. I did not accept
the run; acceptance belongs to the developer.

No incidental side effect this round: the two Python helpers I invoked with
`--help` (`merge_parity_overlay.py`, `capability_matrix.py`) use argparse and
only print usage. I did not invoke the completion-registry generator.

## Blocking findings

None.

## Non-blocking findings and observations

### N1. The dispatch/evidence claim that the invalid-lifecycle archive fixture asserts `context`/`operationGuidance` is not reflected in the snapshot

`docs/agents/runs/engine-i13-parity-refresh/implementation-evidence.md:87-90`
and the round-6 dispatch state that the invalid-lifecycle archive fixture
“preserves and asserts `context` and `operationGuidance`.” The committed test
does not do this. `test/i13.rs:984` replaces the config with
`schema: spec-driven\nlifecycle:\n  actions: []\n` (no `context`, no
`operations.archive.guidance`), and the assertions at `test/i13.rs:995-1016`
cover only `changeName`, `lifecycleError.issues[0]`, the absence of
`lifecycle`, and the text error envelope.

The runtime behavior itself is correct: an independent probe (command 16)
returned `context: "probe context"` and
`operationGuidance: ["probe archive guidance"]` alongside `lifecycleError`.
The criterion (`I13-R9`, `I13-INS-02`, `proof.md` item 8) is therefore met by
behavior and partially by the committed test. This is the round-5 N2 gap,
still open. Recommendation before acceptance: either add the two assertions
to `i13_archive_lifecycle_and_error` (retain `context` and
`operations.archive.guidance` in the invalid fixture and assert both fields
survive), or correct the dispatch and `implementation-evidence.md` wording so
the evidence statement matches the test. I do not block on it because the
behavior is verified and the core payload field + error are asserted, but the
current evidence sentence is inaccurate.

### N2. `lifecycle --help` now exits 0 but prints the `actions` usage, not an upstream-style parent listing

`src/main.rs` handles `compat openspec lifecycle --help`/`-h` by printing
`Usage: pentapro compat openspec lifecycle actions [--at <hook>] [--json] [--store <id>]`
and exiting 0. Upstream 2.3.0 prints a parent listing. The command is
advertised in the canonical usage and asserted at `test/i13.rs:1576-1578`, so
this is a minor help-text divergence, not a functional gap. `lifecycle` with
no argument and with an unknown subcommand both still exit 2.

### N3. Windows remains compile/clippy-only (inherited round 3 N6 / round 5 N5)

`test/i13.rs` is `#![cfg(not(windows))]`. Windows-target `check` and `clippy`
are green with zero warnings, but the lookup/validation/lifecycle paths were
not executed natively.

### N4. Full differential harness not executed (inherited round 3 N7 / round 5 N6)

`test/differential.py` and the fuzz corpus were not run against the oracle in
this round. The implementation evidence records preflight and byte-identical
fuzz regeneration; the manual harness remains a recorded limit.

### N5. Ledger evidence locators remain file-level (inherited round 3 N2/N4 / round 5 N4)

Overlay rows cite `test:test/i13.rs`; `test/parity.rs` validates that the path
exists but not that a named test exercises the row. A
`test:<file>::<test-name>` locator would make future evidence gaps visible
automatically. No row was found stale in this round.

### N6. Run-record bookkeeping is stale (orchestrator-owned)

Task `i13-t10-verify` is still `running` with evidence `verify-i13-r5.md`, and
the `i13-spec` gate cites change `d3286…` while the record reason still says
“independent round 2 pending.” The orchestrator should append this round’s
event and close the verifier task; I did not modify the record.

### N7. Oracle-based asset re-capture and completion-registry `--check` were unavailable this round

`/tmp/opencode/openspec-upstream` (the recorded 2.3.0 build) is absent, and no
cached checkout/tarball was found. I therefore could not re-run
`scripts/capture_integrations_assets.py` or
`generate_completion_registry.mjs --check`. Instead I verified the committed
artifacts independently: all 29 manifest entries match their files, the
manifest SHA-256 is `be84dd26…`, the registry SHA-256 is `ae3d32b8…`, and the
recorded `asset-source.json`/`registry-source.json` hashes match. The Rust
tests `integrations::asset_manifest_verifies` and
`completion::assets::manifest_matches_the_embedded_registry` passed in the
full suite. Re-generation remains a recorded unavailable check (no content
change observed; hash identity preserved).

## Acceptance-criteria trace

| # | Criterion | Status in this round | Evidence |
| --- | --- | --- | --- |
| 1 | Config/working-set matrix | PASS — full suite green; individual probes inherited from round 4, not re-run one by one | `cargo test --locked` (`test/i13.rs` 16 passed); source inventory |
| 2 | Lifecycle matrix | PASS — full suite green, including archive lifecycle | `test/i13.rs`; `i13_archive_lifecycle_and_error` |
| 3 | `instructions create` | PASS — suite green, including create invalid-lifecycle/exit-0 case | `test/i13.rs` |
| 4 | Apply/archive payloads | PASS — archive trigger, JSON/text lifecycle, sanitized title/description, raw instruction and handling asserted; invalid-lifecycle context/guidance behavior probed but not committed (N1) | `test/i13.rs:911-1017`; command 16 |
| 5 | `validate` | PASS — suite green | `test/i13.rs`, `scripts/verify.sh` |
| 6 | Assets/version | PASS — manifest/registry hashes and Rust manifest tests; deterministic re-capture unavailable (N7) | commands 11-12; `asset_manifest_verifies` |
| 7 | Ledger/parity | PASS — base/overlay/merged invariants, strict parity, post-merge simulation | commands 5-6, 13-15, 11 |
| 8 | Gates before/after simulated acceptance | PASS — see command table | executed now |
| 9 | No new dependency/network/process/global write | PASS — `Cargo.lock` unchanged; `Cargo.toml` adds only the `i13` test target; no added `unsafe`/`Command::new`/network in `src/` | source inspection + suite |
| 10 | Independent reports, no unresolved blocking finding | Not fully met by design — this verifier report has no blocker, but independent review and developer acceptance remain pending | run-record gates `i13-review`, `i13-accept` |

## Delta since round 5 (re-derived now)

- `compat openspec lifecycle --help` exits 0 and prints the actions usage
  (`src/main.rs`; probe command 17; assertion `test/i13.rs:1576`).
- `test/i13.rs` asserts `compat --help` contains `lifecycle actions`
  (`test/i13.rs:1573-1575`).
- The archive test asserts JSON `lifecycle.before[0]` `mode` (`:943`),
  `description` (`:948`) and `lifecycle.handling` (`:956`).
- `project.md:170` now points the help assertion at `test/i13.rs`.
- The invalid-lifecycle fixture context/guidance claim is not in the snapshot
  (N1).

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
  owner `I13`, 2.3.0 / `1cd87c4e…`; merged **363** rows. Overlay dispositions:
  68 `implemented-pass`, 3 `approved-safety-divergence`, 2
  `implemented-divergence`; the five lifecycle surfaces are all
  `implemented-pass` (`I13-LIFE-CMD/SUB/AT/JSON/STORE`).
- I13 matrix: **43 rows**, **15 requirements** (`I13-R1`–`I13-R15`), all
  referenced by overlay rows (0 open matrix rows, 0 unresolved references);
  `nested-registry-baseline.json` has **79** surfaces; matrix artifact reports
  363 ledger / 284 matrix / 0 open / 0 unresolved.
- No 2.4-only claim: the registry contains no `preset`, `store bind`,
  `store unbind` or `checkout` surface; `compat --help` contains no `preset`;
  `test/i13.rs:639-648` rejects `--preset x` with exit 1 and
  `unknown option '--preset'`; `product.md`/`proof.md` record 2.4.x as I14/out
  of scope.
- `test/i13.rs`: **16 tests**, `#![cfg(not(windows))]`, no `unsafe`.
- `Cargo.lock` unchanged; `Cargo.toml` diff adds only `[[test]] name = "i13"`.
  No added `unsafe`, `Command::new` or network API in the `src/` diff.
- Run-record directory is excluded from the `all` fingerprint; writing this
  report did not move `all 1656cefa…`.

## Acceptance simulation (temporary copy)

- Copy: `/tmp/opencode/i13v6/accept` (42 MB rsync without `.git`/`target`),
  initialized and committed locally only inside `/tmp`.
- `merge_parity_overlay.py --base pentapro/proof/parity-ledger.json --overlay
  pentapro/changes/openspec-parity-refresh/parity-ledger-i13.json --output
  pentapro/proof/parity-ledger.json` → exit 0; 363 rows; upstream
  2.3.0 / `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`.
- Overlay removed from the copy; the 2.2.0 snapshot
  (`c58d3c5e…`, 192 surfaces) is untouched; merged rows have unique IDs and
  surface keys and are a superset of base + overlay.
- `capability_matrix.py --ledger <merged> --matrix <I9 archived> --matrix <I13
  active> --output-dir docs/agents/runs/engine-i13-parity-refresh` → exit 0;
  artifact reports 363 ledger / 284 matrix / 0 open / 0 unresolved.
- `scripts/verify.sh` and strict parity in the copy both exit 0.
- The project checkout was not merged, modified or restored; the copy is
  self-contained.

## Commands actually executed and results

All on the reviewed snapshot; the scope fingerprint was identical before and
after. Logs are under `/tmp/opencode/i13v6/`.

| # | Command | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | exit 0; all/source/change/HEAD equal the dispatch |
| 2 | `python3 .agents/skills/software-factory/scripts/run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 18, state `VERIFY`, `i13-verify` pending |
| 3 | `cargo fmt --all --check` | exit 0 |
| 4 | `cargo clippy --all-targets --locked` (Linux) | exit 0; 0 warning/error lines |
| 5 | `cargo test --locked` | exit 0; **23 binaries, 696 passed, 0 failed**; `test/i13.rs` **16 passed**; `test/parity.rs` 3 passed (non-strict) |
| 6 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 7 | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 8 | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0; 0 warning/error lines |
| 9 | `bash scripts/verify.sh` | exit 0; 795 Markdown files/2512 links/27 version checks; inventory `OK: 66 in-scope files`; 20 eval cases; 234 (skipped=1) + 14 + 26 + 15 tests; Node 27 + 4; `git diff --check` clean |
| 10 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (7 / 4 / 4) |
| 11 | Python invariant check of ledgers/registry/snapshot/assets | snapshot `c58d3c5e…`/192; registry `ae3d32b8…`/197; base 290, overlay 73, merged-in-copy 363; baseline 79; matrix 43/15; five lifecycle surfaces; no 2.4 tokens; 29 asset hashes, 0 mismatches |
| 12 | Rust asset-manifest tests (part of #5) | `integrations::asset_manifest_verifies` and completion `manifest_matches_the_embedded_registry` passed |
| 13 | Acceptance copy: merge overlay, remove overlay, regenerate capability matrix | exit 0; merged **363 rows**, 2.3.0/`1cd87c4…`; snapshot hash `c58d3c5e…` untouched; artifact **363 ledger / 284 matrix / 0 open / 0 unresolved** |
| 14 | `bash scripts/verify.sh` in the copy | exit 0; 795 Markdown files; 66 inventory files; 20 eval cases; 234 (skipped=2) + 14 + 26 + 15; `git diff --check` clean |
| 15 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` in the copy, fresh target | exit 0; 3 passed |
| 16 | Manual probe: archive `--json` with `context` + `operations.archive.guidance` + invalid `lifecycle.actions: []` | exit 0; `changeName`, `context: "probe context"`, `operationGuidance: ["probe archive guidance"]`, `lifecycleError` present, no `lifecycle` |
| 17 | Manual probe: `compat openspec lifecycle --help` | exit 0; prints the actions usage |
| 18 | Manual probe: `compat openspec lifecycle` and `... lifecycle bogus` | both exit 2; `compat --help` has no `preset` |
| 19 | Scope re-read after writing this report | unchanged `all 1656cefa…` |

## Inherited vs executed now

Executed now: commands 1–19 on `all 1656cefa…`, including the temporary-copy
acceptance transition, the strict-parity post-merge run, the manual archive/
help probes and the invariant check. Inherited (not re-derived): rounds 1–5
reports, the oracle build identity (`1cd87c4…`), the prior deterministic
capture and fuzz regeneration evidence, the individual round-4 probes for
facets not touched by this delta, and the Windows/differential limits recorded
there. Structural checks, executed behavioral trials and developer acceptance
remain distinct kinds of evidence.

## Remaining unavailable checks

- Oracle-based asset re-capture and `generate_completion_registry.mjs --check`
  (the recorded `/tmp/opencode/openspec-upstream` checkout is absent; N7).
- Native Windows execution of the I13 paths (compile/clippy only).
- The full `test/differential.py` oracle comparison.
- Host/model trials and semantic-compliance claims.
- Actual CI, independent reviewer approval and explicit developer acceptance
  (the `i13-review`, `i13-accept` and `i13-ci` gates remain pending).
- Token/latency usage and any requested effort/variant: unavailable/not stated.

## PDSA and lesson candidate

- **Plan:** re-verify the dispatch snapshot, re-derive the delta since round 5
  (parent help, archive JSON/payload assertions, `project.md` wording), run all
  applicable gates and the temporary-copy acceptance transition, and confirm
  the ledger/registry invariants without editing.
- **Do:** ran fmt/clippy/check/test/strict parity/verify/unittest, the
  manifest/registry invariant check, the temporary-copy merge/verify/parity
  flow, and manual archive/help probes.
- **Study:** every executable gate passed; the acceptance transition and
  post-merge strict parity agree with the contract. The only unexpected finding
  is that the dispatch/evidence claim about the invalid-lifecycle archive
  fixture asserting `context`/`operationGuidance` is not present in the tested
  snapshot (N1); the behavior is nevertheless correct when probed. Oracle-based
  asset re-capture was unavailable (N7). No blocking finding.
- **Act:** no correction required within verifier authority. Before acceptance,
  the implementer/orchestrator should either add the two N1 assertions or
  correct the evidence wording. The orchestrator should append the round-6
  event and close the verifier task, then schedule independent review and
  developer acceptance.

**Lesson candidate (English, for the orchestrator):**

- Context: a final verifier re-checked a dispatch summary that claimed a
  specific test assertion had been added.
- Evidence: the dispatch and `implementation-evidence.md` said the
  invalid-lifecycle archive fixture asserts `context`/`operationGuidance`, but
  `test/i13.rs:984-1016` retains neither field; a runtime probe confirmed the
  behavior is correct.
- Cause confidence: high — the summary described the intended fix while the
  snapshot captured the other deltas; the snapshot hash matched the dispatch,
  so this is a wording/coverage mismatch, not a missing file.
- Correction/result: reported the gap as non-blocking with a concrete
  corrective action; verified the behavior by execution instead of trusting
  the prose.
- Prevention: derive each “now asserts X” claim from the snapshot diff/test
  body before dispatch, and keep evidence statements inside the reviewed
  snapshot hash.
- Limits: single host/tool version; the observation is about this run’s
  dispatch/evidence wording, not a general claim about all factory packets.
