# I13 independent verification — round 2 (`i13-verify-02`)

- Invocation: `i13-verify-02`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 14,
  state `VERIFY`, `i13-verify` gate still `pending` (only the orchestrator
  updates it).
- Reviewed snapshot (recomputed by this verifier with
  `.agents/skills/software-factory/scripts/run_state.py scopes`): `all`
  `502e03cfa8ce0ce64dc0df684bb28226f1499cf1a887c623213e4496553078fe`,
  `source` `b80e22c16fc6b0517475328779ef9346007371c2a3198ac7963263cdf0d3cae1`,
  `change` `021224a72f6f761153790647f2098691eeb8dbc78656c2700aaf4c7dc33e6694`,
  HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. All four values equal the
  dispatch; the fingerprint was unchanged after every command below, so this
  report covers exactly the integrated snapshot that was dispatched.
- Environment: Linux Mint 22.3 (Zena), kernel 6.8.0-155-generic x86_64; rustc
  1.100.1 / cargo 1.100.1; Python 3.12.6; Node v26.15.0. Oracle
  `/tmp/opencode/openspec-upstream` at OpenSpec 2.3.0 /
  `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`. Cargo ran with
  `CARGO_TARGET_DIR=/tmp/opencode/i13v2-target` and `CARGO_NET_OFFLINE=true`.
- Host/model metadata: dispatched by the main-session orchestrator (provider
  `opencode-go`, model ID `deepseek-v4.1-flash`); the requested effort/variant
  was not stated in the packet and token/latency usage is unavailable here.
- Verdict: **FAIL — one blocking evidence finding (narrow, test-only); every
  executable gate passed, including the pre- and post-merge simulations, and
  no runtime defect was found.**

## No-edit statement

I made no repository edits. The only project file written is this report. The
Git index, product source, tests, assets, ledgers, contracts and run record were
not modified; no `git add/commit/push/tag/release/deploy/merge` was performed.
All fixtures, logs, capture output, the binary target directory and the
acceptance copy live under `/tmp/opencode` (`i13v2-*`). I did **not** accept the
run — only the developer can accept it.

## Blocking finding

### B1. Named text/human cases from criteria 1–2 and the `I13-INS-02`/`I13-CREATE-01` row claims are still not asserted by any committed test

Round 1 (`verify-i13.md`, B2) required committed assertions for the
criterion-named cases. The correction added six tests (`test/i13.rs` now has 14
tests, 1234 lines) and closed most of that list — 50 KiB boundary/over-limit/
non-string, trim-vs-untrimmed, rules union/empty/mixed/wrong shape, reference
invalid remote/empty ID/zero-spec/truncation/self/no-members, lifecycle null
collections/digit-leading/alias/alias bomb/process sentinel, create missing-root/
text, apply/archive absent-field/no-write, store precedence are all committed
and passing. Four named items remain unasserted:

| # | Named case (source) | Claimed by | Committed assertion |
| --- | --- | --- | --- |
| 1 | `lifecycle actions` **human** structure (product.md criterion 2; proof.md §Lifecycle 1: `Lifecycle actions (<root>)`, `N. <id> (<mode>): <title>`, footer/no-actions message) | `I13-LIFE-06`, `I13-LIFE-07` (`implemented-pass`, evidence `test:test/i13.rs`), proof.md I13-LIFE | **none** — no test in `test/` contains `Lifecycle actions` or the numbered human literal |
| 2 | Context **special characters** (criterion 1) and the `<project_context>` text envelope with its fixed comment/position (I13-R2; proof.md §Config 2) | `I13-CTX-01`, `I13-CTX-02`, proof.md I13-CONFIG | JSON `context` only; no test asserts `<project_context>`, its comment, its position, or Markdown/URL/special-character context (multi-line is covered) |
| 3 | Apply **text** literal/order and create text literals (proof.md §Instructions create 6; I13-INS-02 “text sections/order are pinned”) | `I13-INS-02`, `I13-CREATE-01` | archive heading (`## Archive Inputs: demo`) and the create/no-input fallback are asserted; `## Apply: <change>`, `### Project Context (required instruction input)`, `### Lifecycle Actions`, `Fix:` and section ordering are not |
| 4 | Strict classes named in I13-R6/proof.md §Lifecycle 2: bare `custom.`, empty-segment `custom..foo`, duplicate action ID via duplicate YAML key, default title = action ID, two-action trigger order | `I13-LIFE-01`, `I13-LIFE-02`, `I13-LIFE-03` | `custom.Bad.Segment`, trailing/repeated hyphen, empty title/description, duplicate `title` key, repeated top-level `lifecycle:` and alias bomb are asserted; the four cases above are not |

This is the same defect class round 1 rejected: the rows above are
`implemented-pass` with `human_review.reason: "Implementation evidence:
test/i13.rs"`, and proof.md states I13-CONFIG/I13-LIFE “Passed locally —
`test/i13.rs`”, while the named sub-behavior is not exercised by that test.
`test/parity.rs` only checks that `human_review.reason` names an existing path
and that `evidence` is non-empty, so it cannot catch the gap.

**Runtime is correct; the correction is test-only.** I probed the current binary
built from this snapshot (`/tmp/opencode/i13v2-target/debug/pentapro`) against
isolated fixtures and observed exactly the contracted output: `<project_context>`
with the fixed comment in the stated order and Markdown/URL/`&`/`<` preserved;
`## Apply: demo` with Context Files → Progress → Tasks → Instruction → Project
Context → Operation Guidance → Lifecycle Actions ordering; `### Project Context
(required instruction input)` in create text; `Lifecycle actions (<root>)` with
`  1. review (suggest): Review title` / `  2. announce (auto): announce` and the
`--at` variant with instructions; `keep\u0001control` guidance flattened to
`keep control`; and `custom.`, `custom..foo`, `custom.Foo` all rejected with
`invalid_lifecycle_config`.

**Corrective action:** add the missing assertions to `test/i13.rs` (or another
committed test) for the four items above, keep the ledger/proof wording accurate,
and rerun `cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked
--test parity` and `bash scripts/verify.sh`. A developer waiver recorded on the
rows is the alternative; do not mark the row `implemented-pass` on a test that
does not exercise the named case.

## Non-blocking findings and observations

### N1. `implementation-evidence.md` still names a superseded snapshot and an old test count

`docs/agents/runs/engine-i13-parity-refresh/implementation-evidence.md` header
(lines 3–6) says `source b80e22c1…`, `change 36c7cd02…`, `all 13a4f9bb…`, while
the run record and this verification use `change 021224a7…`, `all 502e03cf…`.
The gate table (line 16) lists “8 i13”, line 67 lists “14 I13 tests”. The
executable results are reproduced by this report, so this is a traceability
defect, not an unverified claim. **Action:** reconcile the header and counts
(orchestrator-owned record).

### N2. Ledger evidence locators are file-level only

57 overlay rows cite `test:test/i13.rs`; the file holds 14 tests and the locator
does not name one. `test/parity.rs` validates the `human_review` path but not the
`evidence` locator, so a row can cite a file that never exercises it (as B1
shows). **Action (future changes):** require `test:<file>::<test-name>` or an
existence check that the named test runs.

### N3. Contract-directory failure modes are enforced by assertion but not exercised

`test/parity.rs::contract_dir` (lines 221–252) asserts exactly one active/archived
contract match; the both-present, neither-present and duplicate-archive branches
are not covered by a negative control. Proof.md step 5 says those must fail.
Code inspection agrees with the claim; no test proves it.

### N4. Windows remains compile/clippy-only

`test/i13.rs` is `#![cfg(not(windows))]`; `cargo check`/`cargo clippy` for
`x86_64-pc-windows-msvc` are green (exit 0, no warnings), but the lookup/
validation/lifecycle paths were not executed natively. Recorded as unavailable,
not as a Windows pass.

### N5. The full differential harness was not executed

`test/differential.py` and the fuzz corpus were not run against the oracle in
this round (manual harness; the implementation evidence records preflight and
byte-identical fuzz regeneration). Remaining risk is unchanged from round 1.

### N6. The process sentinel proves only PATH-mediated launches

`i13_lifecycle_null_digit_alias_and_process_sentinel` shadows `git`, `sh`,
`node`, `powershell` on `PATH` and asserts no marker file appears. It cannot
prove a launch by another mechanism; this is the documented limit, not a defect.

### N7. “Fresh per call” is exercised across processes, not inside one

Each `t.run` spawns a new process, so “config change between calls” observes new
values (lines 762→785→789→804→819) but does not prove a long-lived reader
re-reads. The CLI is per-invocation, so the practical claim holds.

## Acceptance-criteria trace

| Criterion | Runtime status | Evidence status |
| --- | --- | --- |
| 1 config/working-set matrix | PASS — probes reproduce trimmed/untrimmed, 50 KiB, over-limit/non-string, rules union/isolation, guidance, references/truncation, store precedence | **Gap:** context special characters and `<project_context>` text envelope (B1.2); everything else committed |
| 2 lifecycle matrix | PASS — JSON shapes, exit codes, no-write, process sentinel, null/digit/alias/bomb, strict shapes | **Gap:** human structure (B1.1) and four named strict classes (B1.4) |
| 3 `instructions create` | PASS — no change/no write, missing root, context/lifecycle/`lifecycleError`, text form, custom `create` artifact | Text primary literal asserted; `### Project Context`/`### Lifecycle Actions`/`Fix:` not (B1.3) |
| 4 apply/archive payloads | PASS — matching fields only, archive read-only/no references, invalid lifecycle keeps payload | JSON fully asserted; apply text literal/order not (B1.3) |
| 5 `validate` | PASS — config finding/summary/exit; `--changes`/`--specs`/single-item unaffected; every form fails on unparseable config | Committed and adequate |
| 6 assets/version | PASS — 29 assets byte-identical to the 2.3.0 oracle, deterministic second run, manifest, `without-skills.md` absent, 2.3.0 constants, no 2.4 surface, generator invented + `--check` byte-identical | Committed/executable; adequate (B1 of round 1 closed) |
| 7 ledger/parity | PASS — base 2.2.0 + overlay 2.3.0, 192-surface snapshot `c58d3c5e…`, 79-surface baseline, 43 rows/15 requirements, five lifecycle surfaces, strict parity, merged 363-row base | Committed and adequate |
| 8 gates before/after simulated acceptance | PASS — see command table (including the temporary-copy merge) | Executed now |
| 9 no new dependency/network/process/global write | PASS — `Cargo.lock` unchanged, `Cargo.toml` adds only the `i13` test target, no new `Command`/network/`unsafe` in the `src/` diff, existing refusals covered by the suite | Source inspection + suite |
| 10 independent reports, no unresolved blocking finding | **Not met yet** — this round reports B1; reviewer and developer acceptance are pending | Expected pre-acceptance |

## Commands actually executed and results

All on the reviewed snapshot; the fingerprint was identical before and after.

| # | Command | Result |
| --- | --- | --- |
| 1 | `cargo fmt --all --check` | exit 0 |
| 2 | `cargo clippy --all-targets --locked` | exit 0; no warnings |
| 3a | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 3b | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0; no warnings |
| 4 | `cargo test --locked` | exit 0; 23 binaries, **694 passed, 0 failed**; `test/i13.rs` 14 passed; `test/parity.rs` 3 passed |
| 5 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 6 | `bash scripts/verify.sh` | exit 0; 791 Markdown files/2512 links/27 version checks; inventory `OK: 66 in-scope files`; 20 eval cases; suites 234 (skipped=1) + 14 + 26 + 15 OK; `git diff --check` clean |
| 7 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 8a | `python3 scripts/capture_integrations_assets.py --oracle … --out /tmp/opencode/i13v2-assets --record /tmp/opencode/i13v2-asset-source.json` | exit 0; 29 assets; `diff -rq` vs `src/compat/integrations/assets` empty; record identical to `pentapro/changes/openspec-parity-refresh/asset-source.json` (2.3.0 / `1cd87c4…`) |
| 8b | second capture to `/tmp/opencode/i13v2-assets-b` | byte-identical (deterministic) |
| 8c | `node scripts/engine/generate_completion_registry.mjs --oracle … --check` | exit 0; “Completion registry matches …/dist/core/completions/command-registry.js” |
| 9 | Acceptance simulation on `/tmp/opencode/i13v2-accept` (full copy, no `target/`, fresh local commit `be27d85`) | see below |
| 10 | Structural/invariant checks | see below |
| 11 | Manual behavior probes on the built binary | see B1 |

### Gate 9 — acceptance simulation

- `scripts/engine/merge_parity_overlay.py --base …/parity-ledger.json --overlay …/parity-ledger-i13.json --output …/parity-ledger.json` → exit 0; **363 rows**, upstream 2.3.0 / `1cd87c4…` / `ae3d32b8…`.
- Removed `parity-ledger-i13.json` from the copy; preserved `parity-registry-2.2.0.json`.
- `capability_matrix.py --ledger … --matrix <I9> --matrix <I13> --output-dir docs/agents/runs/engine-i13-parity-refresh` → exit 0; artifact records 363 rows, 284 matrix rows, 0 open, 0 unresolved; regenerated `capability-matrix.md` + `release-notes-draft.md`.
- `bash scripts/verify.sh` → exit 0 (66 inventory files, 234+14+26+15 tests, `OK (skipped=2)`; the `test_negative_control_missing_i13_family_is_visible` skip is the designed post-merge state, verified with `-v`).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` → exit 0; 3 passed.
- `capability_matrix.py … --check` → exit 0.

The project checkout was not merged, modified or restored; the copy is
self-contained.

### Gate 10 — structural results

- `pentapro/proof/parity-registry-2.2.0.json` SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`; parity asserts 192 recursive surfaces.
- Current registry `src/compat/completion/assets/command-registry.json` SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`, equal to the overlay/base-merge `registry_sha256`.
- Base ledger 290 rows, upstream 2.2.0 / `f1cd852f…` / snapshot hash; overlay 73 rows, owner `I13`, 2.3.0.
- Matrix: **43 rows**, 0 missing / 0 extra overlay references, **15 requirements** each covered; `nested-registry-baseline.json` = **79 surfaces**; five lifecycle surfaces ledger-covered.
- `test/i13.rs`: 14 tests, `#![cfg(not(windows))]`, no `unsafe`.
- `Cargo.lock` unchanged; `Cargo.toml` diff adds only `[[test]] name = "i13"`.
- Inventory: `scripts/engine/generate_completion_registry.mjs` present in `docs/script-inventory-manifest.json` (classification `helper`, build-time/manual status) and in the reference table; `check_script_inventory.py` `PATTERNS` includes `scripts/engine/*.mjs`; `test_engine_mjs_missing_fails` negative control passes. Round-1 B1 is closed.
- Matrix/roadmap traceability: 0 `test/compat.rs` references remain in the I13 matrix; `pentapro/process/engine-roadmap.md` now states I13 implemented, verify/review pending, round-1 FAIL and corrections — accurate (round-1 N2/N5 closed).
- Round-1 N1: `test/parity.rs` resolves `nested-registry-baseline.json` through `contract_dir()` (active or archived) — closed.

## Inherited vs executed now

Executed now: gates 1–10 above and the probes, on `all 502e03cf…`.
Inherited (not re-derived): round-1 report `verify-i13.md` results, the
implementation evidence, the oracle build identity (`2fd91988…`), and the
historical Windows-runner claims of prior increments. The `i13-verify` gate
remains `pending` in the run record; only the orchestrator appends that event
and the shared invocation record.

## Remaining unverified / unavailable

- Native Windows execution (compile/clippy only; `i13.rs` excluded on Windows).
- macOS runner.
- Full `test/differential.py` oracle harness.
- Model/host rendering and semantic compliance of instructions; asset byte
  equality is not model effectiveness.
- `doctor` reference health (I13-D-13 divergence) and 2.4.x preset/store
  surfaces — intentionally unsupported and unclaimed.
- Proof that no process/agent can be launched by a non-PATH mechanism.

## PDSA summary

- **Plan:** verify the corrected I13 snapshot against the reviewed five-pillar
  contract, matrix, ledger and asset/parity plan; rerun every gate on isolated
  targets; audit the round-1 blocker corrections against the named cases rather
  than trusting the correction summary.
- **Do:** ran fmt, Linux/Windows-target clippy/check, the full suite, strict
  parity, `verify.sh`, the capability/merge/inventory suites, deterministic
  capture, registry `--check`, a temporary-copy acceptance merge, structural
  invariants and targeted manual probes of every text/human output.
- **Study:** every executable gate is green and the runtime matches the
  contract, including the pre/post-merge transition; round-1 B1 and N1/N2/N5
  are genuinely closed, but four named text/human cases remain unasserted while
  their rows claim `implemented-pass`.
- **Act:** report one bounded, test-only blocker plus non-blocking observations;
  do not edit source/tests/assets/ledger/run record; do not accept or publish.

## Lesson candidate (English, for the orchestrator)

**Context:** a parity-refresh change whose acceptance criteria enumerate named
sub-cases (human output literals, envelope tags, strict-error variants) and whose
ledger rows claim `implemented-pass` from a file-level `test:<file>` locator.
**Evidence:** round 1 rejected the broad gap; round 2 confirms six new tests
closed most cases but four named ones (lifecycle human structure,
`<project_context>`/special-character context, apply/create text literals, bare/
empty-segment custom hooks) are still unasserted while the rows and proof claim
pass — and the runtime behaves correctly.
**Cause confidence:** high — the absence is verifiable by `grep` across `test/`,
and the behavior is verifiable by direct invocation.
**Correction/result:** the verifier reported the residual set without editing the
tree; the correction is a small test-only change plus accurate ledger wording.
**Prevention:** when a contract's test plan names literals, require a
row-to-test-name mapping (e.g. `test:<file>::<test-name>`) and validate it in the
parity test; a broad test file shared by 57 rows hides partial coverage.
**Limits:** this does not show any runtime regression; an explicit developer
waiver is a legitimate closure too.
