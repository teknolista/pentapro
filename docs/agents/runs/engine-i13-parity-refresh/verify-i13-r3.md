# I13 independent verification — round 3 (`i13-verify-03`)

- Invocation: `i13-verify-03`; run `engine-i13-parity-refresh`; run record
  `docs/agents/runs/engine-i13-parity-refresh/run.json`, record version 15,
  state `VERIFY`, `i13-verify` gate still `pending` (only the orchestrator
  updates it). `run_state.py check --run-id engine-i13-parity-refresh` exits 0
  and reports snapshot `6a952dc2b2f97a0df195150a9b35f93636c8f21f225399054b3e53221b5d0f1a`.
- Reviewed snapshot (recomputed with `.agents/skills/software-factory/scripts/run_state.py scope`):
  `all` `6a952dc2b2f97a0df195150a9b35f93636c8f21f225399054b3e53221b5d0f1a`,
  `source` `55df395cc5ef4cf53a7c387f6810eddb38b03268621d42c8d08888b7201f3b4e`,
  `change` `e4f7eeba78e143626ff0d3b8f5d551fb0b948d7f3d2a0da05af93bc080b6db02`,
  HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. All four values equal the
  dispatch, and the fingerprint was unchanged before and after every command
  below (the run-record directory is excluded from the `all` scope).
- Environment: Linux Mint 22.3 (Zena), kernel 6.8.0-155-generic x86_64; rustc
  1.100.1 / cargo 1.100.1; Python 3.12.6; Node v26.15.0. Oracle
  `/tmp/opencode/openspec-upstream` at OpenSpec 2.3.0 /
  `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`. Cargo ran with
  `CARGO_TARGET_DIR=/tmp/opencode/i13v3-target` (and a separate
  `/tmp/opencode/i13v3-accept-target` for the post-merge copy) with
  `CARGO_NET_OFFLINE=true`.
- Host/model metadata: dispatched by the main-session orchestrator (provider
  `opencode-go`, model ID `deepseek-v4.1-flash`); the requested effort/variant
  was not stated in the packet, and token/latency usage is unavailable here.
- Verdict: **FAIL — two narrow, test-only evidence findings (no runtime
  defect). Every executable gate passed, including pre- and post-merge strict
  parity and the temporary-copy acceptance simulation.**

## No-edit statement

I made no repository content changes. The only project file written is this
report (inside the run-record directory excluded from the snapshot identity).
The Git index, product source, tests, assets, ledgers, contracts and run record
were not modified, and no `git add/commit/push/tag/release/deploy/merge` was
performed. All fixtures, logs, target directories and the acceptance copy live
under `/tmp/opencode` (`i13v3-*`). I did **not** accept the run — only the
developer can accept it.

One disclosure: while reading the completion-registry helper's interface I ran
`node scripts/engine/generate_completion_registry.mjs --help`, which this
manual helper does not implement as `--help`; it regenerated
`src/compat/completion/assets/command-registry.json` without `--check`. The
resulting bytes are identical to the snapshot (SHA-256
`ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2` before and
after; `all`/`source` fingerprints unchanged; no Git status change), so this
was a content no-op. The `--check` invocation was then run explicitly and
passed.

## Blocking findings

Both findings are evidence-only: the runtime behavior is correct and was
re-probed manually; no code, asset or ledger defect was observed. They are
blocking because the named cases are in the reviewed contract (`proof.md`
test plan, `project.md` pinned literals) and the corresponding ledger rows are
`implemented-pass` with a file-level `test:test/i13.rs` locator.

### B1. The pinned human lifecycle footer and no-actions messages are still not asserted (round 2 B1.1 residue)

`proof.md` §Lifecycle 1 requires the pinned human literals including
"footer/no-actions messages"; §Lifecycle 3 requires that "an action with no
trigger is not listed" and that "a project with no lifecycle gets the pinned
no-actions message". `project.md` (line 148) pins all of them:
`Show one hook with its instructions: ...`, `No lifecycle actions are
configured.` plus the add-actions hint, and `No lifecycle actions are configured
for <hook>.`.

The round-2 correction added the `Lifecycle actions (<root>)` prefix, hook
line, numbered rows, description and `--at` instruction lines (all pass), but
no committed test contains any of these four literals/behaviors:

| # | Named case | Committed assertion |
| --- | --- | --- |
| 1 | Footer `Show one hook with its instructions: ...` after the hook list | **none** — `grep -rn "Show one hook" test/` finds nothing |
| 2 | No-lifecycle message + add-actions hint | **none** — `grep -rn "No lifecycle actions" test/` finds only the source |
| 3 | Valid hook with no triggers via `--at`: `No lifecycle actions are configured for <hook>.` | JSON `actions: []` is asserted at `test/i13.rs:478`; the human message is not |
| 4 | Configured action with no trigger is not listed | **none** — no fixture has an untriggered action; the two-hook assertion only proves the triggered set |

Manual probe on the snapshot binary (`/tmp/opencode/i13v3-target/debug/pentapro`,
isolated fixtures) produced exactly the contracted output:

```
No lifecycle actions are configured.
Add actions and triggers under lifecycle: in openspec/config.yaml to attach agent instructions to workflow hooks.
```

```
Lifecycle actions (/tmp/opencode/i13v3/probe2)

change.apply.before
  1. review (suggest): Review
     Review description.

Show one hook with its instructions: openspec lifecycle actions --at <hook>
```

```
No lifecycle actions are configured for change.apply.completed.
```

and an untriggered `orphan` action was absent from the list. Runtime correct;
the assertions are missing.

### B2. Apply/archive/create text content from the pinned test plan is still unasserted

`proof.md` §Instructions 6 requires text-mode evidence that apply/archive print
the context **verbatim**, guidance is `sanitizeInline`d **per line** (including
a control-character case), and lifecycle instructions are raw. `project.md`
(line 144) restates: "The evidence asserts these literals and a
multi-line/control-character guidance/lifecycle case, not merely field
presence."

The round-2 correction added `## Apply: demo`, the section headings and the
Project Context → Operation Guidance → Lifecycle order, but the committed tests
assert only headings/order plus the simple lifecycle title/description row:

| # | Named case | Committed assertion |
| --- | --- | --- |
| 1 | Apply text context verbatim (untrimmed, special characters) | **none** — the new test configures special-character context but asserts it only in the artifact body; JSON untrimmed context is asserted at `test/i13.rs:232`, text is not |
| 2 | Guidance rendered `- <sanitizeInline(guidance, Infinity)>` per line | **none** — `### Operation Guidance (advisory)` presence only; the `- Guide` line is never checked |
| 3 | Control-character guidance flattened (`keep\u0001control` → `keep control`) | **none** — no test in `test/` contains a control character in guidance |
| 4 | Archive text with context/guidance/lifecycle present | Only the absent-field archive text is asserted (`test/i13.rs:1329-1339`) |

Manual probe of the snapshot binary produced:

```
### Project Context (required instruction input)
## Heading stays literal
Use <angle> & `code` and https://example.com/a?b=c.

### Operation Guidance (advisory)
- Guide keep control

### Lifecycle Actions
- before: review (suggest): Review & title
  | Raw <instruction> stays.
```

Runtime correct; the text-content assertions are missing. Items 2–4 are also
residues of round 1's B2 ("guidance sanitization with control characters") that
round 2's narrower list did not restate.

**Corrective action:** add the small assertions above to `test/i13.rs` (or
record an explicit developer waiver on the affected rows), then rerun
`cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`
and `bash scripts/verify.sh`. Do not mark the rows `implemented-pass` on tests
that do not exercise the named literal.

## Non-blocking findings and observations

### N1. `implementation-evidence.md` test inventory is stale (round 2 N1 residue)

The snapshot header now matches (source `55df395c…`, change `e4f7eeba…`,
`all 6a952dc2…`), but the `cargo test --locked` row still says "8 i13" (actual
15) and misstates several binaries/counts: "20 receipts / 15 run_state /
18 store_mutate / 32 store_setup / 23 tdd / 8 version" versus the observed
15 receipts / 18 run_state / 32 store_mutate / 23 store_setup / 8 tdd / 7
version; it also omits `plan` (20), `workset_open` (10) and `worksets` (17).
Traceability defect only; this report records the executable results.

### N2. Ledger evidence locators remain file-level

57 overlay rows cite `test:test/i13.rs`; `test/parity.rs` validates that the
`human_review` path exists but not that the named test exercises the row. A
`test:<file>::<test-name>` locator (or an executed-name check) would have made
B1/B2 visible automatically. Future-change improvement.

### N3. `contract_dir` failure branches have no negative control

`test/parity.rs::contract_dir` asserts exactly one active/archived match, but
the both-present, neither-present and duplicate-archive branches are not
exercised by a negative-control test. Code inspection agrees with the claim.

### N4. Windows remains compile/clippy-only

`test/i13.rs` is `#![cfg(not(windows))]`. Windows-target `check` and `clippy`
are green with no warnings, but the lookup/validation/lifecycle paths were not
executed natively. Recorded as unavailable, not as a Windows pass.

### N5. Full differential harness not executed

`test/differential.py` and the fuzz corpus were not run against the oracle in
this round (manual harness; implementation evidence records preflight and
byte-identical fuzz regeneration). Remaining risk unchanged from round 1.

### N6. Process sentinel proves only PATH-mediated launches

`i13_lifecycle_null_digit_alias_and_process_sentinel` shadows `git`, `sh`,
`node`, `powershell` on `PATH`; it cannot prove a launch by another mechanism.
Documented limit, not a defect.

### N7. "Fresh per call" is exercised across processes

Each `t.run` spawns a new process; a long-lived reader re-reading inside one
process is not proven. The CLI is per-invocation, so the practical claim holds.

### N8. Run-record task evidence is stale

`run.json` task `i13-t10-verify` is still `running` with evidence
`verify-i13.md` (round 1). Orchestrator-owned; this report supersedes it only
after the orchestrator appends the event.

## Acceptance-criteria trace

| Criterion | Runtime status | Evidence status |
| --- | --- | --- |
| 1 config/working-set matrix | PASS — probes/tests reproduce trimmed/untrimmed, 50 KiB, over-limit/non-string, rules union/isolation, guidance, references/truncation, store precedence | Committed; artifact envelope/comment/order/special characters now asserted |
| 2 lifecycle matrix | PASS — JSON shapes, exit codes, no-write, sentinel, null/digit/alias/bomb, strict shapes, human rows, default title, trigger order, bare/empty hooks, duplicate YAML | **Gap B1:** footer, no-lifecycle message, empty-hook human message, untriggered-action non-listing |
| 3 `instructions create` | PASS — no change/no write, missing root, context/lifecycle/`lifecycleError`, text form, custom `create` artifact | Headings/literals asserted; create text context/guidance content not (B2) |
| 4 apply/archive payloads | PASS — matching fields only, archive read-only/no references, invalid lifecycle keeps payload, contexts verbatim, guidance sanitized | JSON fully asserted; text context/guidance/control-char not (B2) |
| 5 `validate` | PASS — config finding/summary/exit; `--changes`/`--specs`/single-item unaffected; every form fails on unparseable config | Committed and adequate |
| 6 assets/version | PASS — 29 assets byte-identical to the 2.3.0 oracle, deterministic second run, manifest, `without-skills.md` absent, 2.3.0 constants, no 2.4 surface, generator `--check` byte-identical | Committed/executable; adequate |
| 7 ledger/parity | PASS — base 2.2.0 + overlay 2.3.0, 192-surface snapshot `c58d3c5e…`, 79-surface baseline, 43 rows/15 requirements, five lifecycle surfaces, strict parity, merged 363-row base | Committed and adequate |
| 8 gates before/after simulated acceptance | PASS — see command table, including the temporary-copy merge | Executed now |
| 9 no new dependency/network/process/global write | PASS — `Cargo.lock` unchanged, `Cargo.toml` adds only the `i13` test target, no new `Command`/network/`unsafe` in the `src/` diff | Source inspection + suite |
| 10 independent reports, no unresolved blocking finding | **Not met yet** — this round reports B1/B2; reviewer and developer acceptance are pending | Expected pre-acceptance |

## Commands actually executed and results

All on the reviewed snapshot; the fingerprint was identical before and after.

| # | Command | Result |
| --- | --- | --- |
| 1 | `python3 .agents/skills/software-factory/scripts/run_state.py scope` | exit 0; all/source/change/HEAD equal the dispatch |
| 2 | `cargo fmt --all --check` | exit 0 |
| 3 | `cargo clippy --all-targets --locked` | exit 0; 0 warnings |
| 4a | `cargo check --locked --target x86_64-pc-windows-msvc` | exit 0 |
| 4b | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc` | exit 0; 0 warnings |
| 5 | `cargo test --locked` | exit 0; 23 binaries, **695 passed, 0 failed**; `test/i13.rs` **15 passed**; `test/parity.rs` 3 passed |
| 6 | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | exit 0; 3 passed |
| 7 | `bash scripts/verify.sh` | exit 0; 792 Markdown files/2512 links/27 version checks; inventory `OK: 66 in-scope files`; 20 eval cases; suites 234 (skipped=1) + 14 + 26 + 15 OK; `git diff --check` clean |
| 8 | `python3 -m unittest scripts.tests.test_capability_matrix scripts.tests.test_parity_merge scripts.tests.test_check_script_inventory` | exit 0; 15 tests OK |
| 9a | `python3 scripts/capture_integrations_assets.py --oracle … --out /tmp/opencode/i13v3-assets --record /tmp/opencode/i13v3-asset-source.json` | exit 0; 29 assets; `diff -rq` vs `src/compat/integrations/assets` empty; record identical to `pentapro/changes/openspec-parity-refresh/asset-source.json` (2.3.0 / `1cd87c4…` / dist `2fd91988…`) |
| 9b | second capture to `/tmp/opencode/i13v3-assets-b` | byte-identical assets and record (deterministic) |
| 9c | `node scripts/engine/generate_completion_registry.mjs --oracle … --check` | exit 0; "Completion registry matches …/dist/core/completions/command-registry.js" |
| 10 | Acceptance simulation on `/tmp/opencode/i13v3-accept` (100 MB copy without `target/`) | see below |
| 11 | `python3 .agents/skills/software-factory/scripts/run_state.py check --run-id engine-i13-parity-refresh` | exit 0; record version 15, snapshot matches |
| 12 | Manual behavior probes on the built binary | see B1/B2 |

### Gate 10 — acceptance simulation

- `scripts/engine/merge_parity_overlay.py --base …/parity-ledger.json --overlay …/parity-ledger-i13.json --output …/parity-ledger.json` → exit 0; **363 rows**, upstream 2.3.0 / `1cd87c4…` / `ae3d32b8…`.
- Removed `parity-ledger-i13.json` from the copy; the 2.2.0 snapshot
  (`c58d3c5e…`, 192 surfaces) is untouched.
- `capability_matrix.py --ledger … --matrix <I9> --matrix <I13> --output-dir docs/agents/runs/engine-i13-parity-refresh` → exit 0; regenerated artifact reports 363 ledger rows, 284 matrix rows, 0 open, 0 unresolved; `--check` → exit 0.
- `bash scripts/verify.sh` in the copy → exit 0 (66 inventory files, 234+14+26+15 tests; `OK (skipped=2)`; the `test_negative_control_missing_i13_family_is_visible` skip is the designed post-merge state).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` in the copy **with a fresh `CARGO_TARGET_DIR`** → exit 0; 3 passed. (The first attempt reused the main target artifact, whose `env!("CARGO_MANIFEST_DIR")` pointed at the project checkout; it was discarded and rerun after a real build of the copy.)
- The project checkout was not merged, modified or restored; the copy is
  self-contained.

### Gate 12 — manual probes (not committed tests)

- no-lifecycle human message and hint; empty-hook `--at` human message;
  valid-lifecycle footer and numbered rows; an untriggered action absent from
  the list;
- apply text context verbatim (`## Heading stays literal`, `<angle> &`, URL),
  guidance `- Guide keep control` from `keep\u0001control`, lifecycle title
  `Review & title` and raw `| Raw <instruction> stays.`, in the pinned order.

## Structural invariants

- 2.2.0 snapshot `pentapro/proof/parity-registry-2.2.0.json` SHA-256
  `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`;
  strict parity asserts **192** recursive surfaces.
- Current registry `src/compat/completion/assets/command-registry.json`
  SHA-256 `ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2`,
  equal to the overlay/base-merge `registry_sha256`.
- Base ledger **290** rows, upstream 2.2.0 / `f1cd852f…` / snapshot hash;
  overlay **73** rows, owner `I13`, 2.3.0; merged **363** rows. Overlay
  dispositions: 68 `implemented-pass`, 3 `approved-safety-divergence`
  (`I13-MX-REF-05`, `I13-CTX-ESCAPE`, `I13-INS-ESCAPE`), 2
  `implemented-divergence` (`I13-MX-REG-04`, `I13-DOCTOR`).
- Matrix: **43 rows**, **15 requirements** each covered; baseline
  `nested-registry-baseline.json` **79 surfaces**; five lifecycle surfaces
  ledger-covered; the matrix artifact reports 363/284/0/0.
- No 2.4-only claim: `--preset` is rejected in tests, the completion registry
  has no `preset`/`bind`/`unbind`/`checkout` command or flag (only the
  description text of the accepted `config` command mentions a preset
  shortcut), and product/proof say 2.4.x surfaces are I14/unsupported.
- `test/i13.rs`: **15 tests**, `#![cfg(not(windows))]`, no `unsafe`.
- `Cargo.lock` unchanged; `Cargo.toml` diff adds only `[[test]] name = "i13"`.
- Inventory: 66 in-scope files; `scripts/engine/*.mjs` scanned; round-1 B1
  remains closed.

## Inherited vs executed now

Executed now: gates 1–10 and the probes above, on `all 6a952dc2…`.
Inherited (not re-derived): the round-1/round-2 reports, the implementation
evidence, the oracle build identity (`2fd91988…`), and historical Windows
claims. The `i13-verify` gate remains `pending`; only the orchestrator appends
that event and the shared invocation record.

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

- **Plan:** independently re-run every acceptance gate on the final corrected
  snapshot; inspect (not trust) the round-2 correction claims; audit each named
  contract literal against a committed assertion; run the pre/post-merge
  simulations in isolated targets.
- **Do:** ran fmt, Linux/Windows-target clippy/check, the full suite (15 i13
  tests), strict parity, `verify.sh`, the capability/merge/inventory suites,
  deterministic asset capture, registry `--check`, a genuine post-merge strict
  parity in a separately built copy, structural invariants, and manual probes
  of every residual text/human case.
- **Study:** every executable gate is green and the runtime matches the
  contract, including the acceptance transition. Round-2 items on envelope,
  apply/create headings, default title, trigger order, bare/empty hooks and
  duplicate-action YAML are genuinely closed. Two narrow literal/content
  assertion sets remain absent from the committed suite while their rows are
  `implemented-pass`.
- **Act:** report two bounded, test-only blockers and eight non-blocking
  observations; do not edit source/tests/assets/ledger/run record; do not
  accept or publish.

## Lesson candidate (English, for the orchestrator)

**Context:** a parity-refresh change whose contract enumerates both structural
literals and the *content* of human/text output, with ledger rows pointing at
one large shared test file (`test:test/i13.rs`).
**Evidence:** rounds 2 and 3 show that "headings/order asserted" was mistaken
for "output covered": the footer, no-actions messages and untriggered-action
rule (B1), plus apply/archive/create context-verbatim and control-character
guidance rendering (B2), remain unasserted even though the runtime is correct
and every executable gate is green.
**Cause confidence:** high — the absence is provable by `grep` across `test/`,
and the behavior is reproducible by direct invocation.
**Correction/result:** the verifier reported the residual set without editing
the tree; closure needs a handful of assertions (or an explicit developer
waiver) and an accurate evidence record.
**Prevention:** when a contract names human literals *and* sanitized content,
require a row-to-test-name mapping (`test:<file>::<test-name>`) and a checklist
of the contract's literal/content cases; a single 1,400-line file shared by 57
rows hides partial coverage. Regenerate `implementation-evidence.md` test
counts from the actual run rather than hand-editing them.
**Limits:** no runtime regression is implied; the remaining gap is evidence
traceability, and a recorded developer waiver is a legitimate closure.
