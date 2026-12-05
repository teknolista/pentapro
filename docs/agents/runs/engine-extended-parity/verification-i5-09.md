# Verification — I5 `engine-extended-parity` (`verify-i5-09`)

- Invocation: `verify-i5-09`; run `engine-extended-parity`; role `factory_verifier`; record version 24; record `docs/agents/runs/engine-extended-parity/run.json`.
- Packet input snapshot: `204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed source fingerprint: **`204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e`** at receipt and again after the full gate and residual probes (`PYTHONDONTWRITEBYTECODE=1 python3 skills/software-factory/scripts/run_state.py snapshot --project .`), identical both times and equal to the packet and `run.json` v24.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged).
- Frozen engine: `/tmp/opencode/verify-i5-09/target/debug/pentapro`, built once from this snapshot with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-09/target cargo build --locked --offline` (rc 0, 45.3 s), SHA-256 **`072834b279fc25f0fe356be85049f7bb3c5b16603c8346b1bfaa0b8f9637472f`**. Every probe, the suite and the differential used this binary.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean worktree); `bin/openspec.js`; Node `v26.14.0`.
- Environment: Linux host; `rustc 1.100.1`, `cargo 1.100.1`, Python `3.12.6`, GNU `timeout` 9.4 (`/usr/bin/timeout`).
- Model/host metadata: requested/observed `opencode-go/deepseek-v4.1-flash` (agent `factory_verifier`/subagent, host `opencode`). Token/usage telemetry unavailable; not observed.
- Mode: read-only for source, tests, contract and Git index. The only project writes are this report and the mandatory root `AGENTS.log` prompt append; both are excluded from the factory fingerprint. No commit, stage, archive, publication or network action.
- Events: only the orchestrator writes shared `events.jsonl`; this role appended no event.
- Snapshot note: `src/compat/view.rs` and `test/view.rs` are untracked at HEAD, so `git diff` does not show them; the factory fingerprint covers tracked plus unignored untracked worktree files, and the fixed reader was verified in that worktree content.

## Verdict

**PASS — all dispatched confirmations are met on the frozen snapshot.** The `review-i5-08` blocking finding `F1` (duplicate unguarded project-config reader in `view.rs`) is fixed: `view` returns normally with a project `openspec/config.yaml` FIFO while an active change lacks `.openspec.yaml`. The adjacent `F2` global-config read is also guarded, so `view` outside a project with a global `config.json` FIFO no longer blocks. All `verify-i5-08` FIFO/symlink cases and the normal idempotent flows still pass, the full gate is green, and the snapshot is unchanged before and after.

| Dispatched confirmation | Result |
|---|---|
| `view` + project `openspec/config.yaml` FIFO **and an active change lacking `.openspec.yaml`** — no hang | **Pass** — `rc 0` (7–9 ms); FIFO preserved; dashboard printed |
| `view` with no project + global `config.json` FIFO — no hang | **Pass** — `rc 1`, `No openspec directory found` (3 ms); FIFO preserved |
| `config` list / list `--json` / get / path with global FIFO | **Pass** — `rc 0` (3–4 ms); FIFO preserved |
| `init` fresh and `init --scope project` with global config FIFO | **Pass** — `rc 0` (13–16 ms); FIFO preserved |
| `update` / `update --dry-run` with global config FIFO | **Pass** — `rc 0` (152/272 ms); non-dry replaces the FIFO with a regular file (bounded write), dry-run preserves it |
| `init` fresh / extend with project config FIFO | **Pass** — `rc 1`, named `non-regular managed path` (5 ms); FIFO preserved |
| `update` / `update --dry-run` with project config FIFO | **Pass** — `rc 0` (158/163 ms); FIFO preserved |
| Marker FIFO | **Pass** — `rc 1`, named `non-regular managed path` (15 ms) |
| Shared `SKILL.md` FIFO (init refusal / update dry-run plan) | **Pass** — `rc 1` / `rc 0` (12/109 ms); no hang |
| `projects.json` FIFO (update / dry-run / extend init) | **Pass** — `rc 0` (159/157/34 ms); no hang |
| Symlinked `.claude` / `.claude/skills` | **Pass** — `rc 1`, `Setup failed for Claude Code`, 0 outside entries |
| Normal `view`; `init` → re-`init` → `update --force` → `update --dry-run` | **Pass** — `rc 0`; Created → Refreshed → Updated → No changes |
| Full gate (fmt, clippy, 477 tests, 322 differential, validators, `git diff --check`) | **Pass** |
| Snapshot before/after identical (gate binding) | **Pass** — `204d86d9…` → `204d86d9…`; HEAD unchanged |

## What changed and where it is guarded

- **`F1` — `view`'s own project-config reader.** `read_project_schema` (`src/compat/view.rs:821-838`) now routes content through `read_regular` (`:660-665`), which checks `fs::metadata(..).is_file()` before `fs::read`. `read_change_metadata` (`:841`) uses the same helper and returns a typed error for a non-regular `.openspec.yaml`; `schema_candidate` (`:1042-1046`) filters with `is_file`; `load_schema_file` (`:1050`) uses `read_regular`. A repo-wide grep finds no remaining direct `fs::read` in `view.rs` outside the guarded helper.
- **`F2` — global config fallback.** `global_config::load` (`src/compat/global_config.rs:66-68`) returns defaults unless the path is a regular file, so `root::resolve` (`src/compat/root.rs:608`) and the workset opener loader no longer open a FIFO.
- **Regression tests added.** `view_does_not_hang_on_a_config_fifo_with_an_active_change` (`test/view.rs:533`) and `view_without_a_project_does_not_hang_on_a_global_config_fifo` (`test/view.rs:552`) exercise exactly the two previously unguarded paths; `view` now has 14 tests. The suite grew from 475 to **477** tests, matching the updated artifacts (`proof.md:20`, `process.md:41/52`, `run.json` G-IMPL).

## Probe environment and results

All 33 probes ran under `/usr/bin/timeout 10` with `env -i`, isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME` under `/tmp/opencode/verify-i5-09/projects/<probe>/home`, `PATH=/usr/bin:/bin`, `CI=1`, `LC_ALL=C`, `TERM=dumb`, stdin `/dev/null`; every FIFO was created with `os.mkfifo`. Raw outputs and `logs/probes.final` are under `/tmp/opencode/verify-i5-09/logs/`. No probe returned `rc 124`; the slowest was 272 ms.

Adjacent `review-i5-08` `F3` triggers were also re-probed (not dispatched, but same unbounded-read class):

| Extra probe | Result |
|---|---|
| `view` with change `.openspec.yaml` FIFO | **Pass** — `rc 0` (3 ms), warning `Failed to read metadata: not a regular file`; no hang |
| `view` with change `tasks.md` FIFO | **Pass** — `rc 0` (6 ms); no hang |
| `view` with project `config.yml` FIFO + active change | **Pass** — `rc 0` (5 ms); both config names are guarded |

## Full gate — actual results (binary `072834b2…`)

Raw logs: `/tmp/opencode/verify-i5-09/logs/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0, no output) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-09/target cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0; zero warnings/errors; 17.4 s) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-09/target cargo test --locked --offline` | **pass — 477 passed, 0 failed, 0 ignored** (main 197, cli 12, compat 28, completions 11, config_profile 8, integrations 118, store_mutate 32, store_setup 23, version 7, view 14, workset_open 10, worksets 17) |
| `python3 test/differential.py <engine> /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL / 24 NORMALIZE**; oracle `f1cd852f…`, Node `v26.14.0` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `501 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified in docs/script-inventory-manifest.json` |
| `git diff --check` | **pass** (rc 0, no output) |

No test is skipped or ignored (`0 ignored`); the suite count is consistent with the 477 recorded in the change artifacts.

## Snapshot integrity (gate binding)

| Point | Fingerprint / HEAD |
|---|---|
| Receipt and frozen build | `204d86d9…` / `ea118a7a…` |
| All 33 FIFO / symlink / idempotence probes | sources unchanged |
| fmt, clippy, 477 tests, differential, three validators, `git diff --check` | sources unchanged |
| After the gate and residual probes, before this report | **`204d86d9…`** / `ea118a7a…` |

- `git status --porcelain -uall` reported 119 entries (19 tracked modifications plus untracked implementation/test/report files); the tracked diff stat was unchanged (`19 files changed, 1618 insertions(+), 220 deletions(-)`) and the index had 0 staged entries. Build/probe/test effects were confined to `/tmp/opencode/verify-i5-09`; no FIFO residue was left in the repository.
- This report and `AGENTS.log` are excluded from the factory fingerprint, so writing them does not disturb the binding.
- Result is bound to `204d86d9…` + engine `072834b2…`; `G-VERIFY` may be recorded by the orchestrator.

## Inherited receipts vs checks executed now

- **Inherited (not reused as evidence):** `review-i5-08.md`, `verification-i5-08.md` and earlier reports. Their numbers are not restamped; the gate and probes were re-run on this snapshot.
- **Executed now:** snapshot before/after; one frozen build; 33 dispatched/regression probes plus 3 adjacent `F3` probes; the full gate (fmt, clippy `-D warnings`, 477 tests, 322/322 differential, three collection validators, `git diff --check`); read-only source trace of the fixed read sites.

## Residual gaps (non-blocking)

- **`F4` (test count in artifacts) — resolved.** `proof.md:20`, `process.md:41/52` and `run.json` now state 477, matching the observed suite.
- **`F5` (P3, cosmetic) — persists.** `src/compat/integrations/mod.rs:259` still carries `/// Convert a path to POSIX separators (deterministic output on every host).` immediately above `read_regular_text`; a correct new comment was added below it at `:260`, but the duplicate/misplaced line remains.
- **`F6` (P3, test strength) — persists.** `update_does_not_hang_on_a_config_fifo_with_copilot`, `update_does_not_hang_on_a_global_config_fifo`, `init_does_not_hang_on_a_global_config_fifo` and `update_does_not_hang_on_a_projects_json_fifo` in `test/integrations.rs` still discard the outcome (`let _ = …`), proving non-hang but not rc/post-state. The new `view` and `config` tests assert rc directly.
- **Not run:** Windows/macOS runtime, real-TTY rendering, `cargo audit`/RustSec (not installed), a concurrent-swap TOCTOU harness, and oracle FIFO behavior. The differential still does not exercise FIFO failures, so a green differential cannot detect this class.
- **Harness scope:** no `strace` was needed; a `timeout` `rc` other than 124 with no FIFO writer demonstrates the guarded code did not open the FIFO for reading. The adjacent `F3` probes are extra evidence, not dispatched acceptance criteria.

## PDSA summary

- **Plan:** read `review-i5-08`, `verification-i5-08`, `run.json` v24 and the fixed seams (`view.rs`, `global_config.rs`, `root.rs`, `test/view.rs`); confirm the receipt fingerprint; build one frozen binary; reproduce every dispatched FIFO/symlink/idempotence criterion under `timeout 10` with isolated `HOME`/XDG; run the full gate; require an unchanged snapshot.
- **Do:** built `072834b2…`; ran 33 probes, all completing quickly (max 272 ms) with no `rc 124`, and confirmed F1/F2 fixes plus all prior cases; ran fmt, clippy, 477 tests (0 failed), 322/322 differential, three validators and `git diff --check`; recomputed the fingerprint.
- **Study:** `view`'s duplicate resolver now shares the `read_regular` guard, so both the project-config and global-config fallback paths terminate; adjacent change-file reads are guarded too. Only `F5` and `F6` remain as documented minor gaps, and the test count is now consistent.
- **Act:** report **PASS** for all dispatched confirmations, bind the result to `204d86d9…` + `072834b2…`, and leave source/tests/contract/index untouched (read-only role).

## Lesson candidate (English, for the orchestrator)

- **Context:** re-verification after a blocking review (`review-i5-08`) of a FIFO-guard expansion, where the fix had to cover a duplicate reader in the new `view` module and a global-config fallback.
- **Observation:** the second review's blocking path (`view` + project config FIFO + active change without `.openspec.yaml`) now returns `rc 0` in single-digit milliseconds, the no-project/global-config fallback returns the normal `rc 1` instead of `rc 124`, and all 33 regression probes plus 322 differential cases stay green; `F3`-class change-file FIFOs also terminate.
- **Cause/confidence:** high — worktree source shows `read_regular` (`is_file` before `fs::read`) on every `view` content read and an `is_file` guard in `global_config::load`; probes used no FIFO writer, so `rc 0`/`rc 1` proves no read block.
- **Correction/result:** none applied (read-only role); the orchestrator may record `G-VERIFY`.
- **Prevention:** after a review finds a duplicate resolver, add the negative-FIFO test to the exact trigger state (active change without metadata), and probe both the in-project and no-project fallback branches of every command, not only the fixed call site. Keep artifact test counts synchronized when tests are added.
- **Limits:** Linux only; FIFO behavior adversarial; no TOCTOU, real-TTY, or Windows/macOS runtime; differential does not model FIFO failures.

## Return

- Invocation ID: **`verify-i5-09`**
- Verdict: **PASS** — F1 and F2 no longer hang; all dispatched `config`/`init`/`update`/dry-run FIFO and symlink cases and normal idempotence pass; full gate green; snapshot identical before and after.
- Snapshot: `204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e` (before = after); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `072834b279fc25f0fe356be85049f7bb3c5b16603c8346b1bfaa0b8f9637472f`.
- Checks: 477 cargo tests (0 failed); 322/322 differential (24 normalize); fmt, clippy `-D warnings`, three collection validators and `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append, excluded from the fingerprint).
