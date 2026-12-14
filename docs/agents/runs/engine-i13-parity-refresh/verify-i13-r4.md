# I13 independent verification — round 4 (`i13-verify-04`)

- Invocation: `i13-verify-04`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 16,
  state `VERIFY`, `i13-verify` gate still `pending` (only the orchestrator
  updates it). `run_state.py check --run-id engine-i13-parity-refresh` exits 0
  and reports snapshot `00e5f6368655422f61af8a6d1c1c7399e263c831bc6c02fa892ed334c8c3b3a4`.
- Reviewed snapshot, recomputed with
  `.agents/skills/software-factory/scripts/run_state.py scope`:
  `all` `00e5f6368655422f61af8a6d1c1c7399e263c831bc6c02fa892ed334c8c3b3a4`,
  `source` `3910b2abc67903b8b7b6606ae861aea10b34d336d5d2baa13936ffb7eb006ba6`,
  `change` `13e283c402b763ec1fe743fe493b34e0320446461484d49e9285d52d641cf9d9`,
  HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. All four equal the
  dispatch. The fingerprint was re-read after every gate and did not change (the
  run-record directory is excluded from the `all` scope). Resulting snapshot:
  unchanged.
- Environment: Linux Mint 22.3, kernel 6.8.0-155-generic x86_64, 4 CPUs;
  rustc/cargo 1.100.1; Python 3.12.6; Node v26.15.0. Oracle
  `/tmp/opencode/openspec-upstream` at OpenSpec 2.3.0 /
  `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`. Cargo ran with
  `CARGO_NET_OFFLINE=true` and `CARGO_TARGET_DIR=/tmp/opencode/i13v4-target`
  (plus `/tmp/opencode/i13v4-accept-target` for the post-merge copy).
- Host/model metadata: dispatched by the main-session orchestrator; observed
  session/model provider `opencode-go`, model ID `deepseek-v4.1-flash` (agent ID
  `ses_d8e1d8014ffe1beRlqXSNYAz8K` in the dispatch event). The requested
  effort/variant was not stated in the packet, and token/latency usage is
  unavailable here; those fields stay unknown rather than inferred.
- Verdict: **FAIL — one narrow, test-only evidence gap (no runtime defect).
  Every executable gate passed, including pre- and post-merge strict parity and
  the temporary-copy acceptance simulation.**

## No-edit statement

I made no repository content changes. The only project file written is this
report, inside the run-record directory excluded from the snapshot identity.
Product source, tests, assets, contracts, ledgers, the Git index and the run
record were not modified. No `git add/commit/push/tag/release/deploy/merge` was
performed. All fixtures, logs, target directories and the acceptance copy live
under `/tmp/opencode` (`i13v4-*`). The completion-registry and asset generators
were run only in `--check`/`--out` modes against `/tmp`. I did **not** accept
the run; acceptance belongs to the developer.

## Blocking finding

### B1. Archive `lifecycle`/`lifecycleError` rendering is still unasserted

The contract names archive as a lifecycle-carrying operation:
`proof.md` §Instructions 6–8 ("Apply/archive assert context verbatim, guidance
`sanitizeInline`d per line, lifecycle title/description `sanitizeInline`d, and
instructions raw"; "Apply/archive: context, matching guidance, references (apply
only), lifecycle/lifecycleError"), `project.md` lines 139–144 and 151, product
`I13-R9`/criterion 4, and matrix rows `I13-INS-02` / `I13-INS-ARCHIVE`. Round 3
B2 item 4 named "Archive text with context/guidance/lifecycle present".

The round-4 corrections added archive **context and guidance**, but no committed
test configures or asserts an archive lifecycle action or an archive lifecycle
error:

| # | Named case | Committed assertion |
| --- | --- | --- |
| 1 | Archive JSON/text with a `change.archive.*` trigger | **none** — `grep -rn "change.archive" test/` returns nothing; the only archive lifecycle assertion is `i13_artifact_context_rules_and_operation_inputs` (`test/i13.rs:248-251`), where the fixture triggers only `change.apply.before`/`change.create.completed`, so it proves omission, not presence |
| 2 | Archive `### Lifecycle Actions` heading/row | **none** — `i13_text_envelopes_and_operation_literals` (`test/i13.rs:872-886`) asserts context, `### Operation Guidance (advisory)` and `- Archive guide` only |
| 3 | Archive invalid lifecycle → `lifecycleError` with the rest of the payload intact, exit 0 | **none** — the invalid-lifecycle loop at `test/i13.rs:888-906` runs `apply` and `create`, not `archive`; `lifecycleError` occurrences are create/apply/generic-artifact only |

The runtime is correct; a manual probe of the snapshot binary with a
`change.archive.completed` trigger produced:

```
### Lifecycle Actions
- completed: arch (auto): Archive
  | Archive raw <instruction>.

Handle `completed` actions once, after the operation finishes. Keep the listed order. ...
```

and an invalid `lifecycle: actions: []` config produced
`### Lifecycle Config Error` + `- lifecycle.actions must be a mapping ...` +
`Fix:` on `instructions archive`, exit 0, with `lifecycleError` in JSON and no
`lifecycle`. The ledger rows `I13-MX-INS-02` and `I13-INS-ARCHIVE` are
`implemented-pass` citing `test:test/i13.rs`, which does not exercise the named
archive fields.

**Corrective action:** add `change.archive.before`/`change.archive.completed`
trigger(s) to the `i13_text_envelopes_and_operation_literals` fixture (or a
dedicated test) and assert for `instructions archive` the JSON
`lifecycle.before|completed[0]` id/title/description and handling, the text
`### Lifecycle Actions` row and raw instruction, and the invalid-config
`lifecycleError` + `### Lifecycle Config Error`/`Fix:` form; then rerun
`cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`
and `bash scripts/verify.sh`. Alternatively, record an explicit developer waiver
on the affected rows. Do not keep those rows `implemented-pass` on evidence that
does not exercise them.

## Non-blocking findings and observations

### N1. Lifecycle literal sanitization is still only text-shaped, not literal

`proof.md` §Instructions 6 and `project.md` line 144 require lifecycle
title/description `sanitizeInline`d and instructions raw, including a
multi-line/control-character case. The committed apply row uses `title: Review`,
`description: Review description.` and `instructions: First instruction.`, none
of which distinguishes sanitized from escaped/raw. A manual probe with
`title: Review & title` and `instructions: | Raw <instruction> stays.` renders
the title sanitized and the instruction raw, so the runtime is correct; the
committed assertion is not discriminating. This is an evidence-quality gap, not
a behavior defect.

### N2. The help assertion named by the test plan is absent; parent help differs

`project.md` line 170 requires "`compat openspec --help` and `lifecycle --help`
include the new command/flags; a help assertion is part of `test/compat.rs`";
the spec review recorded this as N15, and matrix row `I13-ASSET-03` says "help
shows the command". `test/compat.rs` is unmodified and no test asserts the
compat usage. Runtime observations: `compat openspec --help` lists
`lifecycle actions`; `compat openspec lifecycle actions --help` exits 0 with the
pinned flags; `compat openspec lifecycle --help` is rejected as
"unsupported compatibility command or syntax" while upstream
`openspec lifecycle --help` prints a parent command listing. Clarify whether the
parent help is in scope; if yes, this is a runtime/test gap, not only a missing
assertion. The usage string and completion registry themselves are present.

### N3. Apply text asserts two of three context lines

`test/i13.rs:856-857` asserts `## Heading stays literal` and the
`<angle> & ...` URL line, but not the fixture's `Second line.`. The manual probe
prints all three lines, so the verbatim/no-envelope/no-escape claim is largely
demonstrated; a renderer that dropped a later line would still pass. Low risk.

### N4. Ledger evidence locators remain file-level (round 3 N2)

57 overlay rows cite `test:test/i13.rs`; `test/parity.rs` validates that the
`human_review` path exists but not that a named test exercises the row. A
`test:<file>::<test-name>` locator would have surfaced B1 automatically.

### N5. `contract_dir` failure branches have no negative control (round 3 N3)

The both-present, neither-present and duplicate-archive branches are not
exercised; code inspection agrees with the single-match claim.

### N6. Windows remains compile/clippy-only (round 3 N4)

`test/i13.rs` is `#![cfg(not(windows))]`. Windows-target `check` and `clippy`
are green with zero warnings, but the lookup/validation/lifecycle paths were not
executed natively.

### N7. Full differential harness not executed (round 3 N5)

`test/differential.py` and the fuzz corpus were not run against the oracle in
this round. The implementation evidence records preflight and byte-identical
fuzz regeneration; the manual harness remains a recorded limit.

### N8. Run-record task evidence is stale

`run.json` task `i13-t10-verify` is still `running` with evidence
`verify-i13.md` (round 1). Orchestrator-owned; this report supersedes it only
after the orchestrator appends the event.

### N9. Process/freshness limits (round 3 N6/N7)

The lifecycle sentinel proves only PATH-mediated launches; "fresh per call" is
exercised across processes, not by a long-lived in-process re-read. Both are
documented limits of the CLI shape, not defects.

## Acceptance-criteria trace

| Criterion | Runtime status | Evidence status |
| --- | --- | --- |
| 1 config/working-set matrix | PASS — probes/tests reproduce trimmed/untrimmed, 50 KiB, over-limit/non-string, rules union/isolation, guidance, references/truncation, store precedence, special characters | Committed and adequate |
| 2 lifecycle matrix | PASS — JSON shapes, exit codes, no-write, sentinel, null/digit/alias/bomb, strict shapes, human footer/no-actions/empty-hook/untriggered omission/default title/order | Committed; round-3 B1 closed |
| 3 `instructions create` | PASS — no change/no write, missing root, context/lifecycle/`lifecycleError`, text form, custom `create`, `--preset` rejected | Committed and adequate |
| 4 apply/archive payloads | PASS at runtime — matching fields, archive read-only/no references, invalid lifecycle keeps payload, contexts verbatim, guidance sanitized | **Gap B1:** archive positive lifecycle and archive invalid-lifecycle payload unasserted |
| 5 `validate` | PASS — config finding/summary/exit; `--changes`/`--specs`/single-item unaffected; every form fails on unparseable config | Committed and adequate |
| 6 assets/version | PASS — 29 assets byte-identical to 2.3.0, deterministic second run, manifest, `without-skills.md` absent, 2.3.0 constants, no 2.4 command/flag, generator `--check` byte-identical | Committed/executable; help assertion is N2 |
| 7 ledger/parity | PASS — base 2.2.0 + overlay 2.3.0, 192-surface snapshot `c58d3c5e…`, 79-surface baseline, 43 rows/15 requirements, five lifecycle surfaces, strict parity, merged 363-row base | Committed and adequate |
| 8 gates before/after simulated acceptance | PASS — see command table, including the temporary-copy merge and a fresh-target strict parity | Executed now |
| 9 no new dependency/network/process/global write | PASS — `Cargo.lock` unchanged, `Cargo.toml` adds only the `i13` test target, no new `Command`/network/`unsafe` in the `src/` diff | Source inspection + suite |
| 10 independent reports, no unresolved blocking finding | **Not met yet** — this round reports B1; reviewer and developer acceptance pending | Expected pre-acceptance |

## Commands actually executed and results

All on the reviewed snapshot; the fingerprint was identical before and after.

| # | Command | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | exit 0; all/source/change/HEAD equal the dispatch |
| 2 | `python3 .agents/skills/software-factory/scripts/run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 16, state `VERIFY`, `i13-verify` pending |
| 3 | `cargo fmt --all --check` | exit 0 |
| 4 | `cargo clippy --all-targets --locked` | exit 0; 0 warning lines |
| 5 | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 6 | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0; 0 warning lines |
| 7 | `cargo test --locked` | exit 0; **23 binaries, 695 passed, 0 failed**; `test/i13.rs` **15 passed**; `test/parity.rs` 3 passed |
| 8 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 9 | `bash scripts/verify.sh` | exit 0; 793 Markdown files/2512 links/27 version checks; inventory `OK: 66 in-scope files`; 20 eval cases; suites 234 (skipped=1) + 14 + 26 + 15 OK; Node 27 + 4; `git diff --check` clean |
| 10 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; **15 tests OK** (7 / 4 / 4) |
| 11a | `python3 scripts/capture_integrations_assets.py --oracle … --out /tmp/opencode/i13v4-assets --record /tmp/opencode/i13v4-asset-source.json` | exit 0; 29 assets; `diff -rq` vs committed assets empty; record identical to `asset-source.json` |
| 11b | second capture to `/tmp/opencode/i13v4-assets-b` | byte-identical assets and record (deterministic) |
| 11c | `node scripts/engine/generate_completion_registry.mjs --oracle … --check` | exit 0; "Completion registry matches …/dist/core/completions/command-registry.js" |
| 12 | `python3 scripts/engine/capability_matrix.py … --output-dir /tmp/opencode/i13v4-matrixcheck` and `--check` | exit 0; generated matrix and release draft byte-identical to the run artifacts; `--check` exit 0 |
| 13 | Acceptance simulation on `/tmp/opencode/i13v4-accept` (100 MB rsync copy without `target/`) | see below |
| 14 | Manual behavior probes on the snapshot binary | see B1/N1/N2 |

### Gate 13 — acceptance simulation

- `scripts/engine/merge_parity_overlay.py --base …/parity-ledger.json --overlay …/parity-ledger-i13.json --output …/parity-ledger.json` → exit 0; **363 rows**, upstream 2.3.0 / `1cd87c4…` / `ae3d32b8…`.
- Removed `parity-ledger-i13.json` from the copy; the 2.2.0 snapshot
  (`c58d3c5e…`, 192 surfaces) is untouched.
- `capability_matrix.py --ledger <merged> --matrix <I9 archived> --matrix <I13 active> --output-dir docs/agents/runs/engine-i13-parity-refresh` → exit 0; artifact reports **363 ledger rows, 284 matrix rows, 0 open, 0 unresolved**.
- `bash scripts/verify.sh` in the copy → exit 0 (793 Markdown files, 66 inventory files, 234+14+26+15 tests; `OK (skipped=2)`, the designed post-merge state).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` in the copy with a fresh `CARGO_TARGET_DIR` → exit 0; 3 passed.
- The project checkout was not merged, modified or restored; the copy is
  self-contained.

### Gate 14 — manual probes (not committed tests)

- Lifecycle: two hooks, numbered rows in trigger order, untriggered action
  absent, `Show one hook with its instructions: …` footer; `--at` with
  instructions; no-lifecycle message + add-actions hint; valid hook with no
  triggers → exact `No lifecycle actions are configured for <hook>.`.
- Apply text: context verbatim including `Second line.`, `- keep control` from
  `keep\u0001control`, `- Apply second line`, lifecycle title/description,
  raw instruction, pinned order.
- Archive text: context verbatim, `- Archive guide`, and (new probe) a
  `change.archive.completed` **lifecycle row** and raw instruction, plus the
  invalid-config error form.
- Create text: context verbatim and completed lifecycle row.

## Structural invariants

- 2.2.0 snapshot `pentapro/proof/parity-registry-2.2.0.json` SHA-256
  `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`;
  strict parity asserts **192** recursive surfaces.
- Current registry `src/compat/completion/assets/command-registry.json`
  SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`,
  equal to the overlay/base-merge `registry_sha256`. Registry diff vs the
  2.2.0 snapshot adds exactly the five lifecycle surfaces and removes none.
- Base ledger **290** rows, upstream 2.2.0 / `f1cd852f…` / snapshot hash;
  overlay **73** rows, owner `I13`, 2.3.0; merged **363** rows. Overlay
  dispositions: 68 `implemented-pass`, 3 `approved-safety-divergence`
  (`I13-MX-REF-05`, `I13-CTX-ESCAPE`, `I13-INS-ESCAPE`), 2
  `implemented-divergence` (`I13-MX-REG-04`, `I13-DOCTOR`); `I13-VERSION`
  declares `supersedes: PAR-META-02`.
- Matrix: **43 rows**, **15 requirements**, both fully covered in both
  directions by ledger rows; baseline `nested-registry-baseline.json`
  **79 surfaces**; five lifecycle surfaces ledger-covered; the matrix artifact
  reports 363/284/0/0.
- No 2.4-only claim: `--preset` is rejected in `test/i13.rs:644-648`, the
  registry has no `preset`/`bind`/`unbind`/`checkout` command or flag
  (`config profile [preset]` is a 2.3.0 positional, confirmed by the
  byte-identical 2.3.0 oracle check), and product/proof say 2.4.x surfaces are
  I14/unsupported.
- `test/i13.rs`: **15 tests**, `#![cfg(not(windows))]`, no `unsafe`.
- `Cargo.lock` unchanged; `Cargo.toml` diff adds only `[[test]] name = "i13"`.
- Inventory: 66 in-scope files; `scripts/engine/*.mjs` scanned; round-1 B1
  remains closed.

## Inherited vs executed now

Executed now: gates 1–14 on `all 00e5f636…`, including the temporary-copy
acceptance transition. Inherited (not re-derived): the round-1/2/3 reports,
`implementation-evidence.md`, the oracle build identity (`2fd91988…`), and
historical Windows claims. The `i13-verify` gate remains `pending`; only the
orchestrator appends that event and the shared invocation record. The dispatch
event `e-i13-verify-04-dispatched` is present; the completed event is
**capture pending** with the orchestrator.

## Remaining unverified / unavailable

- Native Windows execution (compile/clippy only; `i13.rs` excluded on Windows).
- macOS runner.
- Full `test/differential.py` oracle harness.
- Model/host rendering and semantic compliance of instructions; asset byte
  equality is not model effectiveness.
- `doctor` reference health (I13-D-13 divergence) and 2.4.x preset/store
  surfaces — intentionally unsupported and unclaimed.
- Proof that no process/agent can be launched by a non-PATH mechanism.
- Requested effort/variant and token/latency usage (not stated/available).

## PDSA summary

- **Plan:** independently re-run every acceptance gate on the final corrected
  snapshot; audit each round-3 named case against a committed assertion and the
  running binary; re-derive the structural invariants; exercise the full
  acceptance transition in an isolated copy.
- **Do:** ran fmt, Linux/Windows-target clippy/check, the full suite (15 i13
  tests), strict parity, `verify.sh`, the capability/merge/inventory suites,
  deterministic asset capture, registry `--check`, matrix `--check`, a genuine
  post-merge strict parity in a separately built copy, and manual probes of the
  human/text cases.
- **Study:** every executable gate is green and the runtime matches the
  contract, including the archive lifecycle path. Round-3 B1 items 1–4 and B2
  items 1–3 are genuinely closed. B2 item 4 is only partly closed: archive
  context/guidance are asserted, archive lifecycle/lifecycleError are not. Two
  further evidence-quality limits remain (lifecycle literal sanitization, help
  assertion).
- **Act:** report one bounded, test-only blocker and nine non-blocking
  observations; do not edit source/tests/assets/ledger/run record; do not
  accept or publish.

## Lesson candidate (English, for the orchestrator)

**Context:** a parity-refresh contract that pins per-operation text (create,
apply, archive) and per-operation lifecycle fields, with ledger rows pointing at
one large shared test file (`test:test/i13.rs`).
**Evidence:** round-4 tests assert archive context/guidance but never configure
a `change.archive.*` trigger; apply and create have positive lifecycle cases,
archive has only an omission case. `grep -rn "change.archive" test/` is empty,
while a manual probe shows the runtime renders archive lifecycle and
`lifecycleError` correctly. Lifecycle title/instruction sanitization is likewise
asserted only with literals that cannot distinguish sanitized from raw.
**Cause confidence:** high — the absence is provable by grep, and the behavior
is reproducible by direct invocation.
**Correction/result:** the verifier reported the residual set without editing
the tree; closure needs one archive-trigger fixture plus literal assertions (or
an explicit developer waiver) and an accurate evidence record.
**Prevention:** for each operation named in a shared renderer, require at least
one positive fixture with that operation's own trigger and a sanitizable literal;
map ledger rows to `test:<file>::<test-name>` rather than a file, and include a
help-literal check when the contract names CLI help.
**Limits:** no runtime regression is implied; the remaining gap is evidence
traceability, and a recorded developer waiver is a legitimate closure.
