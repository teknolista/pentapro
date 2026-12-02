# Review — I3 candidate at snapshot df3980e7

- Run: `engine-openspec-validate`; invocation `review-i3-07`; task `review-i3-01`; attempt 7; role `factory_reviewer`; record version 16.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree.
- Input fingerprint `df3980e7b5f23b01295d408ae4e508471d096cfe95be73d46b1a31f0dcc7d59c`; `run_state.py snapshot` before this receipt reproduced it. This receipt is under the helper-excluded `docs/agents/runs/` path, so it does not alter the fingerprint. Index empty; no source, test, fixture, contract, `HANDOFF.md`, `run.json`, `events.jsonl` or Git-state edits were made.
- Author: `opencode/deepseek-v4.1-flash-free` (agent `factory_reviewer`, host `opencode`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**No blocking findings.**

The 2026-11-30 coverage expansion is real and reproducible: the 45-case corpus and the 450-entry generated matrix both regenerate byte-for-byte from the pinned oracle, the differential passes on Node 26.10.0 and Node 24.22.3, the new Rust permission test and the differential permission/concurrency sections pass, the BOM correction scope is unchanged and correct, and the five pillar documents plus `HANDOFF.md` carry accurate counts and honest acceptance/parity limits. The findings below are documentation/record-hygiene and test-assertion-precision issues; none is a source, fixture, oracle or test regression.

## Scope reviewed

Read the actual files: `test/differential.py`, `test/compat.rs`, `src/validation_core.rs`, `src/validation_schema.rs`, `src/spec_parser.rs`, `src/compat.rs`, `test/fixtures/i3-validator-fixtures.json`, `test/fixtures/i3-validator-fuzz.json`, `test/fixtures/generate-i3-fuzz.mjs`, `pentapro/changes/openspec-validation/{change,product,project,production,proof,process}.md`, `HANDOFF.md`, `run.json`, the prior `review-i3-06.md`, `spec-confirm-i3-05.md` and `verification-i3-05.md`. Ran targeted read-only checks (see Checks).

## Findings

### INFORMATIONAL 1 — `HANDOFF.md:17` overstates CI permission coverage

`HANDOFF.md:17` says: "a new Rust test covers the same permission matrix in CI." The new test `permission_matrix_selected_read_error_and_preflight_refusal` (`test/compat.rs:262-306`) covers (a) selected `openspec/specs/alpha/spec.md` mode-000 EACCES (`test/compat.rs:274-288`) and (b) the four documented preflight refusals over `openspec/specs`, `openspec/changes`, `openspec/config.yaml`, `openspec` (`test/compat.rs:289-305`). It does **not** cover capability-directory `openspec/specs/alpha` mode-000 EACCES; that row exists only in the differential (`test/differential.py:383-387`), which is not part of CI (`.github/workflows/engine.yml` runs `cargo test --locked` only). Impact: a future regression that stops `walk` propagating EACCES for a capability directory would pass CI while the handoff claims the same matrix is covered. Behavior itself is correct today (independent probe: both sides exit 1 with `validate_error` / `EACCES ... scandir '<alpha>'` after path normalization). Correction: add the alpha-directory case to the Rust test, or narrow the wording to "selected-file EACCES and documented preflight refusals".

### INFORMATIONAL 2 — Gate snapshot fields are stale relative to the record snapshot

`run.json:17` and `run.json:173` record snapshot `df3980e7…d59c`, and `run.json:77` says to dispatch fresh gates for `df3980e7…`. But the three pending gates still carry `"snapshot": "b242d821…be2bf"` at `run.json:26`, `run.json:35` and `run.json:44`, while their `reason` text says "for the 2026-11-30 coverage and documentation snapshot". `run_state.py check` exits 0 and does not catch this. Impact: if the orchestrator records this round's passes without updating the gate snapshot fields, evidence would be bound to the pre-expansion snapshot. Orchestrator-only bookkeeping; no candidate defect.

### INFORMATIONAL 3 — "Next action" wording omits the fresh gates that `run.json` still requires

`change.md:10` says "Next: developer result acceptance", and `process.md:14` says "Next action: developer result acceptance, then consolidation/archive and authorized Git delivery". `run.json:77` instead says to dispatch fresh independent spec confirmation, verification and review for `df3980e7…` and then present for developer acceptance. `change.md:3` and `HANDOFF.md:9,18` defer gate status to `run.json`, which limits the risk, but a reader of the "Next" lines could present before the pending gates finish. This is the mirror image of the stale wording noted in `review-i3-06`; reconcile the two lines with `run.json` before the acceptance gate.

### INFORMATIONAL 4 — No-BOM twins remain probe-only (prior note 5 persists)

The 45-case corpus pins the two BOM-first cases (`bom_first_requirements_with_body`, `bom_first_requirements_no_body`) and the older `bom` case, but not their no-BOM twins. `HANDOFF.md:107` states "No-BOM controls must emit only the body issue"; that control is exercised in `verification-i3-05.md:28` and other probes, not in `test/fixtures/i3-validator-fixtures.json`. Impact: the pinned BOM cases still guard against over-stripping the structural scan (their line-2 structural error would disappear), so the fix is not unguarded; the body-only no-BOM control is not durable in CI. Adding the twins would close the prior note.

### INFORMATIONAL 5 — RED-before provenance is self-reported (prior note 6 persists)

`HANDOFF.md:15` and `proof.md:34` report the pre-correction failure as implementer/orchestrator self-check. The post-fix corpus, differential and fuzz matrix independently reproduce the corrected behavior, but the RED-before observation was not independently reverted. Report as provenance, not as an independent test result.

### INFORMATIONAL 6 — Historical `implementation.md` still carries pre-expansion counts

`implementation.md:9` still says 43 fixtures, a 430-case matrix and 16 compatibility tests; `HANDOFF.md:138` correctly flags it as the historical `implement-i3-02` receipt. Impact: a reader could mistake it for current evidence. Keeping it historical is acceptable; a clearer "historical, superseded" banner would prevent drift.

### INFORMATIONAL 7 — JSON key order/formatting is contractually observable but not asserted

`product.md:35` includes key order, 2-space `JSON.stringify` style and a trailing LF in the output contract. `test/differential.py:275-281` and `:374-378` parse JSON and compare objects, so key order, whitespace and trailing LF are not asserted; the corpus stores parsed JSON. An independent raw probe on a valid spec showed the Engine's JSON matches the oracle's key order and formatting (only `durationMs` and the root path differ, as expected). Impact: a future formatting/key-order regression would not be caught. This is a pre-existing assertion-precision gap, not a 2026-11-30 regression.

### INFORMATIONAL 8 — Collection-count wording is a forward reference

`proof.md:34` says "exact Markdown/link counts in the current verifier receipt". The current verifier receipt for this snapshot is still pending; the latest is `verification-i3-05.md:15` (410 Markdown, 1513 links), while the current tree reports 412 Markdown, 1513 links, 26 version checks, 0 issues (the count grows with receipts). The validator itself passes; the wording should point at the actual receipt once written.

## Prior round notes (review-i3-06)

| Note | Status |
|---|---|
| 1. Stale spec-confirmation wording in `HANDOFF.md` | Addressed: `HANDOFF.md:9,18,160` now defer to `run.json` and record prior gate passes; `HANDOFF.md:20` is historical about `spec-i3-03`. |
| 2. `run.json` gate/task lag | Partially addressed: gates are correctly pending for a fresh round, but their `snapshot` fields are stale (finding 2). |
| 3. Contract/process stale wording | Addressed for `change.md`/`process.md`, but the new "next action" wording now omits the fresh gates (finding 3). |
| 4. Fuzz matrix pre-correction (430) | Addressed: 450 entries, regenerated byte-for-byte from the 45-case corpus (verified). |
| 5. No-BOM twins probe-only | Remains (finding 4). |
| 6. RED-before evidence is a self-check | Remains (finding 5). |
| 7. Already-tracked stale artifacts | `implementation.md` remains historical (finding 6); the `spec-i3-04` retry omission is moot because `run.json.blockers` is now empty. |

## Checks performed

All commands from the repository root. Rust checks used `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-06-target`; the oracle was `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean, with Node `v26.10.0` and `v24.22.3`.

| Check | Result |
|---|---|
| `cargo test --locked --offline` | pass: 7 unit + 12 native CLI + 17 compatibility = 36 passed, 0 failed |
| `cargo fmt --all --check` | pass, exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass, exit 0 |
| `test/differential.py` (Node 26.10.0) | pass, exit 0; 58 `PASS` lines incl. `PASS I3 180 validator differential cases`, permission EACCES parity, preflight refusals, six-way concurrency |
| `test/differential.py` (Node 24.22.3) | pass, exit 0; same 58 `PASS` lines; identity `node_version=v24.22.3` |
| `validator-fixtures-probe.py` re-run to `/tmp` | exit 0; 45 cases / 90 calls; output **byte-identical** to `test/fixtures/i3-validator-fixtures.json` |
| `generate-i3-fuzz.mjs` re-run to `/tmp` | exit 0; 450 entries; output **byte-identical** to `test/fixtures/i3-validator-fuzz.json` |
| Fixture identity hashes | `node_sha256`, `cli_sha256`, `dist_cli_sha256` match the actual Node 26.10.0 binary and pinned oracle files |
| Independent raw JSON probe | Engine and oracle key order/formatting match on a valid spec (only `durationMs`/root path differ) |
| Independent capability-directory EACCES probe | Both sides exit 1 with `validate_error` / `EACCES ... scandir '<alpha>'` after path normalization |
| `scripts/validate_collection.py` | pass: 412 Markdown, 1513 local links/anchors, 26 version checks, 0 issues |
| `scripts/run_skill_evals.py --check-cases` | pass: 20 cases |
| `scripts/package_plugin.py --check` | pass |
| `git diff --check` / `git diff --cached --quiet` | pass / exit 0 (index empty) |
| `run_state.py snapshot` / `run_state.py check` | `df3980e7…d59c` / exit 0 |
| Snapshot before/after receipt | `df3980e7…d59c` / `df3980e7…d59c` |

## Limits

- Linux x86_64, UID 1000, Rust/Cargo 1.100.1, Node 26.10.0 and 24.22.3 only. The pinned oracle is a built checkout; byte hashes identify observed files, not source-to-build provenance.
- The corpus, fuzz matrix and differential are finite; they do not prove complete source-branch equivalence, other platforms/locales, non-owner/group permission variants, the mode-0111 post-preflight EACCES branch, both-discovery-failure timing, transient writes or hostile-race containment.
- I did not re-run the independent 14-comparison BOM probe from `verification-i3-05.md`; the BOM behavior is covered by the regenerated corpus, the 450-entry matrix and the 180 live differential comparisons.
- Hosted CI was inspected (`.github/workflows/engine.yml`) but not executed; the snapshot is uncommitted.
- This review is not developer acceptance and does not update `run.json`, `events.jsonl` or gates.

## PDSA

Planned against the packet's emphasis: verify the new permission/concurrency sections, re-derive both fixtures from the pinned oracle, re-check the BOM strip scope, and reconcile the five pillars plus `HANDOFF.md` against actual commands. Executed the full Rust suite, the differential on both Node versions, byte-level corpus and fuzz regeneration, collection/eval/plugin checks, and two independent raw probes. Studied results: all counts and behaviors reproduce (36/180/450/45; both Nodes; byte-identical fixtures); the unexpected results were documentation-only — the `HANDOFF.md:17` "same permission matrix" overclaim, the stale gate snapshot fields, and the "next: acceptance" wording that omits the fresh gates. No correction was made (read-only role); findings 1–8 are for the orchestrator/consolidation. Lesson candidate (English): when a CI test is added to mirror a differential matrix, enumerate each matrix row and state the covered subset; do not describe it as "the same matrix" unless every row is present. Carry-over candidate: when a docs-only edit changes the fingerprint, update `run.json` gate snapshot fields in the same batch so gate evidence cannot bind to the previous snapshot.
