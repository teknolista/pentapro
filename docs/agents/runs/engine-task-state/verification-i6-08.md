# I6 verification — verify-i6-08

- Run: `engine-task-state`, invocation `verify-i6-08`.
- Input/tested snapshot: `26421213ce769294e01766916373ffea51ae1e3e50d0926111f5163adc35daae`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Record: v36 at start and end; `run_state.py check` rc 0.
- Verdict: **FAIL** — B1, B2, B3, B5, B6 pass; B4 is not fully fixed (B4-R1); all named deviations pass; B11-B23 pass; SL1-SL5 pass; SL6 partial (unrun `test/differential.py`).
- No repository changes. Probes used `/tmp/opencode/verify-i6-08`.

## Blocking finding

### B4-R1 — `run save` on a missing run reports `io_error`, not `run_not_found`

`src/run_state.rs:880-884` acquires `.run.lock` before reading the record. `Lock::acquire` (`src/run_state.rs:691-712`) maps `NotFound` from the missing run directory to `io_error`, so the catalogued missing-run path never reaches `read_record`.

Command (clean repo, valid candidate, valid expect-version):
`pentapro run save --run-id never-created --input <valid-candidate> --expect-version 1 --json` → rc 1, `io_error` on `.../docs/agents/runs/never-created/.run.lock: No such file or directory`.

Contrast: `run check`, `run status`, `run reconcile`, `task next`, `task plan init`, `task plan update`, `tdd verify`, `events summary` return `run_not_found`; if the run directory exists but `run.json` is absent, `run save` returns `run_not_found`. Contract: `project.md:310` requires missing run → `run_not_found` (exit 1); `I6-ERR-02`/`I6-ERR-13`. No side effect: no run directory or lock left behind. `missing_state_uses_normative_codes` (`test/plan.rs:739`) covers `task next`/`task plan init`, not `run save`.

Required: read/validate the record before acquiring the lock (or map the lock's `NotFound` to `run_not_found` when the target record is absent), plus a regression test invoking `run save` with a missing run.

## Per-finding results

| Finding | Probe | Actual | Result |
| --- | --- | --- | --- |
| B1 | plan init done/empty and pending/evidenced | rc 1 `plan_immutable_change`; no plan | PASS |
| B1 | conforming pending/empty control | rc 0; plan written | PASS |
| B2 | receipt exec dangling symlink destination | rc 2; symlink unchanged; no receipt; marker absent | PASS |
| B3 | next/tdd record/tdd verify × existing symlink, dangling symlink, hard link | all 9 rc 1 `unsafe_path` | PASS |
| B4 | missing plan show/validate/next | rc 1 `plan_missing` | PASS |
| B4 | missing run across task/tdd/events/run check/status/reconcile | rc 1 `run_not_found` | PASS |
| B4 | missing run: `run save` | rc 1 `io_error` | **FAIL (B4-R1)** |
| B4 | missing receipt verify/tdd record | rc 1 `receipt_missing`; no `tdd.jsonl` | PASS |
| B4 | malformed/backward/truncated events | `events_invalid`/`events_invalid`/`events_truncated` | PASS |
| B5 | cycle diagnostics | `Dependency cycle: ["a","b"]` sorted | PASS |
| B6 | next blocked/in_progress | `["a","z"]` / `["a","z"]` | PASS |

Related residual: `tdd record --run-id <missing>` returns `plan_missing`, not `run_not_found`, because `record` reads `plan.json` before `append_record` validates run identity (`src/tdd.rs:258-262`, `172-174`). Fix with B4-R1 if run-identity precedence is required.

## Named deviations

| Deviation | Actual | Result |
| --- | --- | --- |
| Full subcommand envelopes | full command for plan init/show/update/next | PASS |
| `plan_version: 0` | rejected valid=false / `plan_invalid` | PASS |
| `interruption_signal` type | string → invalid observed fields | PASS |
| Unknown flags exit 2 | next/validate/plan show/status extras rc 2 | PASS |
| Event summary later-null usage | Engine and Python both keep most recent non-null | PASS |
| No-op status/evidence | `status:"unchanged"`, no version advance | PASS |
| `tdd verify` `all_green` | absent; keys exactly `run_id,tasks` | PASS |
| `run reconcile` malformed plan | rc 1, `plan_invalid:true`, diagnostics | PASS |

## B11-B23 re-run

B11 PASS; B12 PASS; B13 PASS; B14 PASS (fingerprint `985ae8b3…`, argv `7014f443…`, count 8); B15 PASS; B16 PASS; B17 PASS; B18 PASS; B19 PASS; B20 PASS; B21 PASS; B22 PASS; B23 PASS (final-symlink document/evidence refused; positive path reaches done).

## SL1-SL6

SL1 PASS for executed checks (B4-R1 noted separately); SL2 PASS; SL3 PASS; SL4 PASS; SL5 PASS; SL6 PASS for executed gates, **PARTIAL** because `test/differential.py` could not run (no pinned OpenSpec oracle).

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 538 passed, 0 failed, 17 binaries |
| `cargo test --locked --offline` | rc 0; 538 passed, 0 failed |
| Focused I6 suites | rc 0; run_state 12 / events 7 / receipts 12 / plan 16 / tdd 6 |
| `bash scripts/verify.sh` | rc 0; 544 Markdown files, 1674 links/anchors, 26 version checks, 20 eval cases, one pre-existing Python skip |
| `run_state.py snapshot/check` | `26421213…`, HEAD `77958ec2`, check rc 0 at v36 |
| `git diff --check` | rc 0 |
| `git diff --cached` | empty |
| `python3 test/differential.py …` | NOT RUN — no pinned OpenSpec checkout; inherited environment gap |

Environment: Linux 6.8.0-155-generic x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0; Git 2.56.1. CI specifies Node 24.

## Non-blocking notes and residual observations

1. B4-R2: `tdd record --run-id <missing>` returns `plan_missing` rather than `run_not_found` (same absent-state class; no write).
2. `run status`/`run reconcile` read through symlinked/hard-linked plan and events: `src/run_state.rs:1016-1054` raw `fs::read` for `plan.json`; `open_invocations` (`1083-1106`) raw `fs::read` for `events.jsonl`. Symlinked plan reported `plan_present:true`, `plan_invalid:false`; symlinked events reported `open_invocations:1`; `events summary` refused the same events symlink. Contract-safety inconsistency against `project.md:74`, `project.md:343`, `I6-ERR-04`, `I6-PLAN-18`; read-only, pre-existing, outside B1-B6, but the reviewer/developer should decide whether strict coverage is required for reporting commands.
3. Human non-`--json` output remains compact JSON, not plain English (`I6-BOUND-05`), inherited.
4. `receipt verify --repo` is accepted but unused (`src/receipts.rs:360`), inherited.
5. `test/differential.py` cannot run without the pinned OpenSpec oracle; SL6 partial. Node v26.14.0 vs CI Node 24; Linux only.
6. Bookkeeping drift: `change.md` still says final spec review pending; `process.md` I6-P6/G-IMPL still Pending; `spec-review-12` gate row carries review-15 evidence.
7. Robustness limits: deterministic receipt temp name, leftover temp on write/sync failure, recursive `strict_json`, Unix-only source assumptions.

## No-change confirmation

Start/end fingerprint `26421213…`, HEAD `77958ec2`; record v36 both; `git status --porcelain` identical 28 entries; `git diff --cached` empty; `git diff --check` clean.

## PDSA / lesson candidate

Plan: independently verify B1-B6, named deviations, B11-B23 and SL1-SL6 on `26421213`, using the contract and Python helpers as oracles. Do: read the contract/fix/review/new modules; ran fmt/clippy/tests/`verify.sh`/run-state checks; ran 59 black-box probes plus targeted SL1/SL5 and residual probes. Study: B1, B2, B3, B5, B6 and every named deviation are fixed; B4's specified probes pass, but the missing-run code is still inconsistent for `run save` (and `tdd record`), and read-only reconcile/status follow symlinked plan/events. Act: no edits; report the blocking residual and corrected scope.

Lesson candidate: centralizing `read_record`'s `NotFound → run_not_found` mapping is insufficient if a command acquires the run lock before reading the record; the first filesystem effect must be ordered so absent state is classified before lock creation. Add a table-driven regression test that invokes every run-scoped command with a missing run ID and asserts the catalogued code before any lock, temp or child effect. Confidence: high; limits: Linux-only, single snapshot.
