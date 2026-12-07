# I6 verification — verify-i6-11 (final overlap)

- Run: `engine-task-state`, invocation `verify-i6-11`.
- Tested snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS** — no blocking findings.
- Rebuilt binary SHA-256 `d9b38ac2…0a61`, identical to the `differential-i6-03` engine binary.
- Read-only: no repository writes. Probes under `/tmp/opencode/verify-i6-11`.

## Overlap fix

All four parent/child spellings — `src/shared/` vs `src/shared/deep/`, slash/plain, plain/slash, plain/plain — on three real entry points. 124/124 assertions passed.

| Path | Result |
| --- | --- |
| `task next --all` (both pending) | rc 1, `status: scope_overlap`, `tasks: []`, `conflicts: [["a","b"]]`; `task validate` still valid (overlap legal at creation) |
| `task next` (parent running) | rc 1, `status: scope_overlap`, `tasks: []`, no skip-to-later task |
| `pending → running` | rc 1 `task_scope_overlap`, empty stdout, plan version unchanged (2), child pending |
| `blocked → running` | rc 1 `task_scope_overlap`, plan version unchanged (3), child blocked |
| Non-overlap `src/shared/` vs `src/sharedness/` | rc 0, `status: task`, 2 tasks, no conflicts |
| Identical scopes (slash and plain) | rc 1 `scope_overlap`; running transition rc 1 `task_scope_overlap`, version unchanged |

No partial write/version advance on any failed transition. Source inspection agrees: `normalized_scope` is reused by `validate_scope` and `prefix_overlap`, and `active_conflicts` is called by `next`, `next --all` and `status_change` (`src/plan.rs:236-238,368-374,393-406,508,717`).

## Human output

Every I6 command without `--json` emitted plain text: run snapshot/init/check/status/save/reconcile; events append/duplicate/summary; receipt exec/verify; task plan init/show/update, validate, next, status, evidence; TDD record/verify. Deterministic, no ANSI, errors plain `code: message` on stderr with empty stdout. `receipt exec` suppresses child stdout/stderr; timeout (124) and spawn-fail (127) paths plain text.

JSON/exit parity: byte-identical stdout/stderr/exit vs the pre-human-output binary (`ae3ce291`, `eef46b86`) on 18 read-only/error invocations and 4 mutating flows (state bytes compared) — 69/69. `receipt exec --json` remains silent by design.

## B1-B23 and named deviations

Harnesses: probe-1 67/67, probe-2 98/98, probe-3 58/58, B15 11/11, B7-B10 28/28, overlap 124/124, human 92/92, parity 69/69.

| Criterion | Result | Criterion | Result |
| --- | --- | --- | --- |
| B1 plan-init pending/empty | PASS | B13 compat routing | PASS |
| B2 dangling receipt destination | PASS | B14 Python fingerprint/HEAD parity | PASS |
| B3 plan path safety | PASS | B15 TDD green/done gate | PASS |
| B4 normative codes (+R1/R2) | PASS | B16 symlink/hardlink plan | PASS |
| B5 sorted cycle diagnostics | PASS | B17 symlinked write scope | PASS |
| B6 sorted responsible IDs | PASS | B18 malformed receipt evidence | PASS |
| B7 detached-HEAD writes | PASS | B19 TDD symlink receipt | PASS |
| B8 symlinked evidence/TDD parent | PASS | B20 non-ASCII timestamps | PASS |
| B9 corrupt record status/reconcile | PASS | B21 over-range timeout | PASS |
| B10 plan show structure | PASS | B22 invalid repo exit 2 | PASS |
| B11 receipt exit 3 | PASS | B23 final-symlink evidence | PASS |
| B12 corrupt snapshot | PASS | | |

Named deviations all PASS: full envelopes, `plan_version: 0`, `interruption_signal` type, unknown flags rc 2, later-null usage retention, no-op shape/version, no `all_green`, malformed-plan reconcile.

## SL1-SL6

| Slice | Evidence | Result |
| --- | --- | --- |
| SL1 | run_state 16 tests; B4/B12/B14; probe-1 67/67 | PASS |
| SL2 | events 8 tests; B20; later-null summary | PASS |
| SL3 | receipts 13 tests; B11/B14/B21/B22; child suppression | PASS |
| SL4 | plan 18 tests incl. overlap regression; B1/B3/B5/B6/B8/B10/B16-B18/B23; overlap 124/124 | PASS |
| SL5 | tdd 8 tests; B15/B19/B20/B23 | PASS |
| SL6 | fmt, clippy, 548 tests x2, `verify.sh`; `differential-i6-03` 322 PASS/0 FAIL, oracle `f1cd852f` clean, engine `d9b38ac2` = rebuilt binary | PASS with limits |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 548 passed, 0 failed, 17 binaries |
| `cargo test --locked --offline` | rc 0; 548 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 559 Markdown files, 1674 links/anchors, 26 version checks, 0 issues; 20 eval cases; 182 Python tests (1 pre-existing skip) |
| `run_state.py check` | rc 0; snapshot `acfdb787`, HEAD `77958ec2`; record observed v51 |
| `git diff --check` / `git diff --cached` | rc 0 / empty |

Environment: Linux 6.8.0-155 x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0 (differential; CI pins Node 24); Git 2.56.1.

## Non-blocking notes

1. Record moved 50 → 51 during verification (parallel spec-i6-17); source snapshot/HEAD unchanged and record internally consistent.
2. Regression-suite gap: `test/plan.rs` overlap test covers slash/slash and plain/plain only; asymmetric slash/plain and plain/slash pass in probes but are not asserted. It also omits `conflicts` content/empty-`tasks` assertions.
3. `receipt exec` human wording says "child exit 124/127" for timeout/spawn failure where no child exit occurred (behavior correct).
4. Duplicate-free check is not normalized: a single task may list `src/x` and `src/x/` (pre-existing; not a cross-task guard bypass).
5. Inherited: `receipt verify --repo` unused, deterministic receipt temp name, recursive `strict_json`, missing-`--run-id` rc 1/2 inconsistency, human error-path and `print_next` non-`task` branch coverage gaps.
6. Differential limits: Node v26.14.0 vs CI Node 24; dist build provenance not authenticated.
7. Verification limits: single Linux snapshot; no adversarial filesystem-race or macOS/Windows certification; structural tests do not prove semantic test quality.

## Tested snapshot and no-change confirmation

Tested/resulting snapshot `acfdb787`, HEAD `77958ec2`; binary `d9b38ac2`. `git status --porcelain` same 28 entries; `git diff --cached` empty; `git diff --check` rc 0; fingerprint/HEAD identical before/after. No repository file, test, index, record or event written by this role; all effects under `/tmp/opencode/verify-i6-11`.

## PDSA / lesson candidates

Plan: re-verify the overlap fix (4 spellings × 3 paths + non-overlap/identical/no-partial-write), human plain-text output and JSON/exit parity, and B1-B23/named deviations/SL1-SL6 via real entry points; reuse pinned differential evidence; keep repo/index read-only. Do: rebuilt binary (hash = differential engine), ran fmt/clippy/2×548 tests/verify.sh/run-state check; 124 overlap, 92 human, 69 JSON-parity, 67+98+58+11+28 B/deviation assertions. Study: all assigned criteria pass; two initial harness fixture errors (blocked task created at plan init, wrong JSON list pointer) were corrected and were not product failures. No test weakened; plan suite 17→18. Act: no edits; PASS with non-blocking notes.

Lesson candidates: normalize a value at the same boundary as its validator before every safety comparison and cover all four slash/plain operand combinations on every entry path plus the no-partial-write invariant; prove a renderer-only change preserves machine output by diffing pre/post binaries byte-for-byte on the same JSON fixtures; build verification fixtures through legal state transitions (plan init accepts only pending tasks, so a blocked→running probe must start pending and transition to blocked first).
