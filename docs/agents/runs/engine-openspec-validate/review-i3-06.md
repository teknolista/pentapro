# Review — I3 candidate at snapshot b242d821

- Run: `engine-openspec-validate`; invocation `review-i3-06`; task `review-i3-01`; attempt 6; role `factory_reviewer`; record version 13.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`.
- Input fingerprint `b242d821c40e2629ab879a7520a096427a70954ccd9ce822b2342ce47edbe2bf`. Before-review and post-review `run_state.py snapshot` both `b242d821…be2bf` (this receipt is under the excluded `docs/agents/runs/` path). Index empty; no source, contract, `HANDOFF.md`, `run.json` or `events.jsonl` edits.
- Author: `opencode/deepseek-v4.1-flash-free` (agent `factory_reviewer`, host `opencode`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**No blocking findings.**

The BOM correction is exactly one leading-U+FEFF strip in the canonical requirements-block path, structural findings still use the untouched input, and the pinned oracle reproduces the corrected behaviour on the corpus, the controls and an independent boundary matrix. The only documentation delta since the verified snapshot is `HANDOFF.md`, and its remaining weaknesses are stale wording and record-hygiene notes that do not authorize or imply acceptance. No source defect, coverage fabrication or overclaim was found.

## Fix inspection (task 1)

- `src/validation_core.rs:58-65`: `input.strip_prefix('\u{feff}').unwrap_or(input)` then `\r\n→\n`, `\r→\n`. `strip_prefix` removes at most one leading character, matching pinned `normalizeLineEndings` (`/tmp/opencode/openspec-oracle/src/core/parsers/requirement-blocks.ts:217-221`: `content.replace(/^﻿/, '').replace(/\r\n?/g, '\n')`, anchored and non-global). Exactly one `strip_prefix` exists in `validation_core.rs`; none in `validation_schema.rs`.
- `src/validation_core.rs:27` calls `validation_schema::structural_issues(input)` with the unmodified input, and `src/validation_schema.rs:97` normalizes only line endings. The structural outside-Requirements finding therefore keeps line 2 for `\uFEFF## Requirements` on line 1; this matches pinned `spec-structure.ts:19` (`content.replace(/\r\n?/g, '\n')`, no BOM strip). The canonical `lines`/`mask`/`reqsec` are derived from `norm` only and emit no line numbers, so the strip cannot shift or suppress structural lines.
- `src/spec_parser.rs:142-146` independently strips one leading BOM, mirroring pinned `MarkdownParser.normalizeContent` (`markdown-parser.ts:24-28`). The two strips apply to the same original input and are not composed: two leading BOMs drop exactly one in both Engine and oracle.
- Masking check: the strip applies only when U+FEFF is the first character. A BOM before `## Requirements` later in the file, two/three leading BOMs, BOM-only input, BOM+CRLF/CR and a fenced fake requirement were compared live against the oracle and all matched (see checks).
- Placeholder/brevity paths are unaffected: `validation_schema.rs:189` and upstream `purpose-placeholder.ts:157-158` both normalize only line endings, and a leading BOM before `## Purpose` yields the same line-less warning in both (probed).

## Coverage inspection (task 2)

- `test/fixtures/i3-validator-fixtures.json`: `source_sha` equals the pin `f1cd852f…ff25`; 45 cases including `bom_first_requirements_with_body` and `bom_first_requirements_no_body`. Their recorded issues are the structural `ERROR file` line 2 **plus** `WARNING requirements[0]` (non-keyword body) and **plus** `ERROR requirements[0]` (no body) respectively; the pre-existing `bom` case (BOM + standard spec) has no issues.
- `pentapro/changes/openspec-validation/validator-fixtures-probe.py:38-41` generates those two shapes live from the pinned CLI. Re-running it against the pin/Node 26.10.0 reproduced `test/fixtures/i3-validator-fixtures.json` **byte-for-byte** (45 cases, 90 calls), so the recorded expectations are oracle-derived, not hand-authored.
- `test/differential.py:264,283-296` asserts the corpus pin and runs `45 × {normal,strict} × {human,JSON} = 180` live comparisons, normalizing only the two temporary roots and `durationMs` after `int and >= 0`; full `(returncode, stdout, stderr)` equality. It also asserts no persistent project/HOME/external changes around every call.
- The two BOM fixtures guard both directions: if structural normalization were later over-stripped, the expected line-2 structural error would disappear and `oracle_issue_matrix` would fail; if the canonical strip were removed, the body issue would disappear. The no-BOM twins are not pinned in the corpus and exist only in independent probes (including this review); the pinned BOM cases already cover the structural non-over-strip, so this is a durability note, not a gap in the claimed evidence.

## Documentation delta (task 3)

- Delta claim: every non-excluded file outside `docs/agents/runs/` and `AGENTS.log` predates `verification-i3-03.md`; only `HANDOFF.md` (2026-11-29 21:54) is newer. The rebuilt binary is byte-identical to the one independently verified at `5b235bcb` (`sha256 7c562304…e995`), and the current fingerprint is `b242d821`. A saved `5b235bcb` manifest was not available to diff byte-for-byte, but mtimes plus identical build bytes and unchanged tests make the documentation-only delta consistent. `run_state.py check` exits 0.
- `HANDOFF.md:13-19, 130-134, 144-149` match the receipts: 35 tests, 180 comparisons, 409 Markdown/1513 links/26 version checks at the 2026-11-29 check, 20 eval cases, plugin check, fmt/Clippy clean. `HANDOFF.md:131` correctly records `review-i3-04` under `review-i3-03.md`; `HANDOFF.md:139` correctly flags stale `implementation.md`; the criterion matrix remains Pending and no acceptance/publication is claimed (`HANDOFF.md:7,9,134,179`).
- No overclaim of developer acceptance, consolidation, archive or publication was found. The "complete … candidate" and "Independent verification and review passed" wording is broader than the receipt verdicts ("PASS with limits", "No blocking findings on the bounded scope"), but the same document qualifies it at `HANDOFF.md:17,19,130-131,151,159-164`, consistent with `spec-confirm-i3-05.md` finding 5.

## Informational notes (non-blocking)

1. **Stale spec-confirmation wording in `HANDOFF.md`.** `HANDOFF.md:9` says the independent re-confirmation attempt "was blocked by a host free-model daily limit", and `HANDOFF.md:160`/`:178` still list it as a blocker/next action. At this snapshot `spec-confirm-i3-05.md` passed the `spec-review` gate (`run.json` gate `passed` at `b242d821`) and returned six informational findings; the handoff predates that receipt. The handoff explicitly defers to `run.json` for gate status, so this is record drift, not an overclaim; reconcile before the acceptance gate.
2. **`run.json` gate/task lag at review time.** The verification gate and `verify-i3` task still say pending while `verification-i3-05.md` and events record PASS with limits at `b242d821`; the review gate is correctly pending until this receipt. Orchestrator-only bookkeeping; `run_state.py check` passes structurally.
3. **Contract/process wording still stale.** `change.md:3,10` and `process.md:11,14` still say independent verification/review are pending and the next action is to dispatch them. `HANDOFF.md:138` flags `change.md` but not `change.md:10` or the `process.md` 3.4/next-action wording flagged by `spec-confirm-i3-05.md` finding 2. Consolidation-owned.
4. **Fuzz matrix provenance is pre-correction.** `test/fixtures/i3-validator-fuzz.json` has 430 entries = 43 base cases × 10 transforms; it was not regenerated after the corpus grew to 45, so the two BOM-recovery cases are not in it (only the older `bom` base carries a BOM). The fixed behaviour is covered by the 45-case corpus test and the 180 live comparisons; regenerating to 450 entries would keep the generated matrix aligned with the corpus.
5. **No-BOM twins are probe-only.** The controls that emit only the body issue are not pinned in the 45-case corpus; they are exercised by `verification-i3-03.md`, `verification-i3-05.md`, `review-i3-03.md` and this review. Adding them would make that control durable against a future over-aggressive canonical strip.
6. **RED-before evidence is a self-check.** The failing-before observation in `HANDOFF.md:15` and `proof.md:34` was produced by the implementer/orchestrator; independent roles confirmed the mechanism by source inspection and the corrected post-fix behaviour without reverting source. Reported as provenance, not as a contradiction.
7. **Already-tracked stale artifacts.** `implementation.md` still describes `implement-i3-02`/43 fixtures, and `spec-confirm-i3-05.md` finding 1's stale `run.json` snapshot was corrected to `b242d821` in record version 13; only the retry-history omission of `spec-i3-04` remains in the record's blocker text.

## Checks performed

All commands from the repository root with `CARGO_TARGET_DIR=/tmp/opencode/review-i3-06-target` (target removed first), Node `v26.10.0`, pinned oracle `/tmp/opencode/openspec-oracle` at `f1cd852f…ff25`, clean.

| Check | Result |
|---|---|
| `cargo test --locked --offline` | pass: 7 unit + 12 native CLI + 16 compatibility = 35 passed, 0 failed (`oracle_issue_matrix`, `upstream_generated_matrix` ok) |
| `cargo fmt --all --check` | pass, exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass, exit 0, no warnings |
| `cargo build --locked --offline` | pass; binary `sha256 7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995` |
| `test/differential.py` | pass, exit 0; 47 `PASS` lines including `PASS I3 180 validator differential cases`; identity hashes match the fixture metadata (`cli ca136f0e…`, `node ab9c8eec…`, `dist a2d0f750…`, `lock 4fa83735…`) |
| `validator-fixtures-probe.py` re-run to `/tmp` | exit 0; 45 fixtures/90 calls; output byte-identical to the committed corpus (`cmp` equal) |
| Independent BOM boundary probe (`/tmp/opencode/review-i3-06-bom-probe.py`) | 15 contents × JSON/human × normal/strict = 60 comparisons, `FAILURES 0`; covers corpus BOM twins and no-BOM twins, two/three BOMs, mid-file BOM, BOM-only, BOM+CRLF/CR, BOM+Purpose-first, fenced fake requirement, BOM+`TBD`/short Purpose; structural line 2 preserved and body/scenario issues restored |
| `scripts/validate_collection.py` | pass: 411 Markdown files, 1513 links, 26 version checks, 0 issues (count includes receipts added after the 2026-11-29 check) |
| `scripts/run_skill_evals.py --check-cases` | pass: 20 cases |
| `scripts/package_plugin.py --check` | pass |
| `git diff --check` | pass, exit 0 |
| `git diff --cached --quiet` | exit 0 (index empty) |
| `run_state.py check` | exit 0 |
| Snapshot before/after | `b242d821…be2bf` / `b242d821…be2bf` |

## Limits

- Linux x86_64, Rust/Cargo 1.100.1, Node 26.10.0 only; the pinned oracle exists as a built checkout, so byte hashes do not authenticate source-to-build provenance.
- The corpus and both probe matrices are finite; they do not prove complete source-branch equivalence, other platforms, exhaustive permission variants, concurrent-discovery timing, transient writes or hostile-race containment.
- The documentation-delta check relies on mtimes plus identical build bytes because no saved `5b235bcb` file manifest was available; a future tool could record the inventory.
- This review is not developer acceptance and does not update `run.json`, `events.jsonl` or gates.

## PDSA

Planned against the four emphasis areas: inspect the exact strip call-sites and upstream pins, reproduce the corpus/generator/differential, re-derive the documentation delta, then probe BOM boundaries and adjacent placeholder paths. Executed with a fresh target, an independently authored 60-comparison oracle probe and a byte-identical fixture regeneration. Studied results: the fix is exactly one leading strip, structural line 2 survives, all comparisons match, and the documented counts reproduce; the only unexpected results were stale handoff/run-record wording caused by receipts written after `HANDOFF.md`, and the 43-base fuzz fixture. No correction was made (read-only role); the notes are for orchestrator reconciliation. No new lesson identified beyond LL-010 (per-call-site source-language normalization parity); candidate for the orchestrator: when a documentation-only edit changes the fingerprint, update `run.json` snapshot/gates in the same batch so the handoff's blocker and next-action text cannot drift from the authoritative record.
