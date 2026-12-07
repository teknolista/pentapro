# I6 verification — verify-i6-10 (human output and final)

- Run: `engine-task-state`, invocation `verify-i6-10`.
- Tested snapshot: `150dcd48b2df2313d9d04aa192cb8cdb457379bc0a0e09341d926eca16b35a3b`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS** — no blocking findings.
- Human-output correction and final differential evidence hold; B1-B23, named deviations and SL1-SL6 pass.
- Read-only: no repository writes. Probes under `/tmp/opencode/verify-i6-10`.

## Human output

Every I6 command without `--json` emits plain text, never raw JSON. 92 independent human-output assertions passed:
- `run snapshot/init/check/status/save/reconcile`; `events append/summary`; `receipt exec/verify`; `task plan init/show/update`, `validate`, `next`, `status`, `evidence`; `tdd record/verify`.
- stdout is not parseable JSON for all exercised commands.
- Human errors on stderr, stdout empty, plain `code: message`, rc 1/2.
- `receipt exec` child writing both streams with exit 3 produced one-line stdout, rc 3, no child text, stderr empty.
- Determinism: repeated commands produced identical bytes/exit codes; no ANSI.
- `--json` unchanged: byte-identical stdout/stderr/exit vs the pre-fix `ae3ce291` binary on 16 read-only/error invocations, plus normalized mutating comparisons.
- New human-output tests are meaningful; one non-blocking gap: the receipt-exec human test does not assert child-stream suppression (source uses `Stdio::null`, probe confirms).

## B1-B23 and named deviations

223 assertions plus B15/B7-B10 passed:

| Criterion | Result |
| --- | --- |
| B1 plan-init pending/empty | PASS |
| B2 dangling receipt destination | PASS |
| B3 plan path safety | PASS |
| B4 normative codes (including B4-R1 `run save`, B4-R2 `tdd record`) | PASS |
| B5/B6 sorted cycle/responsible IDs | PASS |
| B7 detached-HEAD writes | PASS |
| B8 symlinked evidence parent | PASS |
| B9 corrupt record status/reconcile | PASS |
| B10 plan show structure | PASS |
| B11-B23 | PASS (receipt exit 3, corrupt snapshot, compat routing, Python parity, TDD gate, symlinked plan/scope, malformed receipt, symlink TDD receipt, non-ASCII timestamps, over-range timeout, invalid repo, final-symlink evidence) |

Named deviations all PASS: full envelopes, `plan_version: 0`, `interruption_signal` type, unknown flags rc 2, later-null usage retention, no-op shape, no `all_green`, malformed-plan reconcile.

## SL1-SL6

| Slice | Evidence | Result |
| --- | --- | --- |
| SL1 | run_state 16 tests; B4, B12, B14; probe-1 67/67 | PASS |
| SL2 | events 8 tests; B20 events; later-null summary | PASS |
| SL3 | receipts 13 tests; B11, B14 argv, B21, B22; child suppression | PASS |
| SL4 | plan 17 tests; B1, B3, B5, B6, B8, B10, B16-B18, B23 | PASS |
| SL5 | tdd 8 tests; B15, B19, B20 TDD, B23 | PASS |
| SL6 | fmt, clippy, 547 tests x2, `verify.sh`, focused suites; `differential-i6-02` 322 PASS/0 FAIL, oracle `f1cd852f`, engine `ed99dff0` | PASS with limits |

Differential evidence read from `/tmp/opencode/differential-i6-02/run.log`, not duplicated.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 547 passed, 0 failed, 17 binaries |
| `cargo test --locked --offline` | rc 0; 547 passed, 0 failed |
| Focused suites | rc 0; run_state 16 / events 8 / receipts 13 / plan 17 / tdd 8 |
| `bash scripts/verify.sh` | rc 0; 554 Markdown files, 1674 links/anchors, 26 version checks, 0 issues; 20 eval cases; 182 Python tests, one pre-existing skip |
| `run_state.py check` | rc 0; record v45; snapshot matches |
| `git diff --check` / `git diff --cached` | rc 0 / empty |
| Black-box probes | probe-1 67/67, probe-2 98/98, probe-3 58/58, B15 11/11, B7-B10 8/8, human 92/92 |

Environment: Linux 6.8.0-155 x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0 for the recorded differential; Git 2.56.1. CI pins Node 24.

## Non-blocking notes

1. Differential used Node v26.14.0 rather than CI Node 24; `dist` build provenance is not authenticated.
2. The new receipt-exec human test does not exercise visible child output; behavior is independently confirmed suppressed.
3. Inherited items: `receipt verify --repo` unused, deterministic receipt temp name, recursive `strict_json`, sorted summary ordering, Linux-only assumptions.
4. Bookkeeping drift: `change.md`/`process.md` still carry pending final-review/gate text; `run.json` v45 is authoritative. `review-i6-04` is running separately; developer acceptance pending.
5. Limits: single Linux snapshot; no adversarial filesystem-race, macOS/Windows or cross-platform certification; structural tests do not prove semantic test quality.

## Tested snapshot and no-change confirmation

Tested/resulting snapshot `150dcd48`; HEAD `77958ec2`; binary `ed99dff0…` matches the differential engine. `git status --porcelain` same 28 entries; `git diff --cached` empty; fingerprint and HEAD identical before/after. No repository file, test, index, record or event was written by this role; all effects under `/tmp/opencode/verify-i6-10`.

## PDSA / lesson candidate

Plan: verify the two rejected items (human output, missing differential) plus B/deviation/SL surface, using the contract, pre-fix binary and recorded differential log as references. Do: ran all required gates, reused/retargeted the probe harness, added human-output/child-suppression/determinism and byte-identical JSON comparisons. Study: every assigned criterion passes; two probe-harness setup mistakes (B15 transition/path setup and stale-snapshot save comparison) were corrected and were not product failures; no weakened tests found. Act: no edits; report PASS with non-blocking notes.

Lesson candidate: when a correction only adds a renderer, prove "JSON unchanged" by diffing pre-fix and post-fix binary output byte-for-byte on the same fixtures, not just key shapes; and for any command that spawns a child, make the human-output test print on both child streams so suppression is exercised. Confidence: high; limits: single Linux snapshot, Node runtime mismatch, no adversarial race testing.
