# Verification — I5 `engine-extended-parity` (`verify-i5-08`)

- Invocation: `verify-i5-08`; run `engine-extended-parity`; role `factory_verifier`; record version 23; record `docs/agents/runs/engine-extended-parity/run.json`.
- Packet input snapshot: `d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed source fingerprint: **`d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`** at receipt and again after the full gate and residual probes (`PYTHONDONTWRITEBYTECODE=1 python3 skills/software-factory/scripts/run_state.py snapshot --project .`), identical both times and equal to the packet and `run.json` v23.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged).
- Frozen engine: `/tmp/opencode/verify-i5-08/target/debug/pentapro`, built once from this snapshot with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-08/target cargo build --locked --offline` (rc 0, 39.5 s), SHA-256 **`6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953`**. Every probe and the differential used this binary.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean); `bin/openspec.js`; Node `v26.14.0`.
- Environment: Linux host; `rustc 1.100.1`, `cargo 1.100.1`, Python `3.12.6`, GNU `timeout` at `/usr/bin/timeout`.
- Model/host metadata: requested/observed `opencode-go/deepseek-v4.1-flash` (agent `factory-verifier`, host `opencode`). Token/usage telemetry unavailable; not observed.
- Mode: read-only for source, tests, contract and Git index. The only project writes are this report and the mandatory root `AGENTS.log` prompt append; both are excluded from the factory fingerprint. No commit, stage, archive, publication or network action.
- Events: only the orchestrator writes shared `events.jsonl`; this role did not append any event.

## Verdict

**PASS — all dispatched confirmations are met on the frozen snapshot.** The `review-i5-06` blockers `G2` (config list/get on a global config FIFO), `G3` (view on a project config FIFO) and `R4` (non-dry `update` on a `projects.json` FIFO) are fixed and no probe hung (no `rc 124`). The init Copilot/pointer direct-read fixes hold, the previously fixed marker/shared-skill/symlink cases and normal idempotent flows still pass, and the full gate is green with the snapshot unchanged before and after.

| Dispatched confirmation | Result |
|---|---|
| `config list`/`config get` with global config FIFO — no hang | **Pass** — `rc 0` (10/10/21 ms); FIFO preserved |
| `view` with project `openspec/config.yaml` FIFO — no hang | **Pass** — `rc 0` (10 ms); FIFO preserved |
| `init` fresh with global config FIFO | **Pass** — `rc 0` (29 ms) |
| `init --scope project` with global config FIFO | **Pass** — `rc 0` (34 ms) |
| `update` with global config FIFO | **Pass** — `rc 0` (369 ms); FIFO replaced by regular file (bounded write) |
| `update --dry-run` with global config FIFO | **Pass** — `rc 0` (402 ms); FIFO preserved |
| `init` (fresh + extend) with project config FIFO | **Pass** — `rc 1`, named `non-regular managed path`, no hang (26/30 ms) |
| `update` / `update --dry-run` with project config FIFO | **Pass** — `rc 0` (238/332 ms); FIFO preserved |
| `init` (fresh + extend) with marker FIFO | **Pass** — `rc 1`, named `non-regular managed path`, no hang (61/62 ms) |
| `update --dry-run` / `init` with shared SKILL FIFO | **Pass** — `rc 0` plan / `rc 1` refusal, no hang (338/60 ms) |
| `update`, `update --dry-run`, `init` with `projects.json` FIFO | **Pass** — `rc 0` (264/266/79 ms); no hang |
| Previously fixed symlinked `.claude` / `.claude/skills` | **Pass** — `rc 1`, coherent `OpenSpec Setup Incomplete`, 0 outside entries |
| Normal idempotent `init` → re-`init` → `update --force` → `update --dry-run` | **Pass** — 0 / 0 / 0 / 0 |
| Full gate (fmt, clippy, 475 tests, 322 differential, validators, `git diff --check`) | **Pass** |
| Snapshot before/after identical (gate binding) | **Pass** — `d2b8b407…` → `d2b8b407…`; HEAD unchanged |

## Probe environment and results

All probes ran under `/usr/bin/timeout 10` with `env -i`, isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME` under `/tmp/opencode/verify-i5-08/homes/<probe>`, a restricted `PATH=/usr/bin:/bin`, `CI=1`, `LC_ALL=C`, `TERM=dumb`; every FIFO was created with `/usr/bin/mkfifo`. Working projects lived under `/tmp/opencode/verify-i5-08/projects`. Raw outputs are in `/tmp/opencode/verify-i5-08/logs/` (`results.tsv` plus per-probe `.out`/`.err`).

| Probe | rc | elapsed | Post-state of the FIFO |
|---|---|---|---|
| `config list --json` (global `config.json` FIFO) | 0 | 10 ms | fifo |
| `config list` (global FIFO) | 0 | 10 ms | fifo |
| `config get featureFlags` (global FIFO) | 0 | 21 ms | fifo |
| `config path` (global FIFO, content not read) | 0 | 9 ms | fifo |
| `view` (project `openspec/config.yaml` FIFO) | 0 | 10 ms | fifo |
| `store list` (same project config FIFO) | 0 | 10 ms | fifo |
| fresh `init --tools agents` (global FIFO) | 0 | 29 ms | fifo |
| fresh `init --tools agents --scope project` (global FIFO) | 0 | 34 ms | fifo |
| `update .` (global FIFO) | 0 | 369 ms | replaced by regular file |
| `update . --dry-run` (global FIFO re-created) | 0 | 402 ms | fifo |
| `update .` (project config FIFO) | 0 | 238 ms | fifo |
| `update . --dry-run` (project config FIFO) | 0 | 332 ms | fifo |
| extend `init --tools agents` (project config FIFO) | 1 | 30 ms | fifo; `non-regular managed path` |
| fresh `init --tools agents` (`openspec/config.yaml` FIFO only) | 1 | 26 ms | fifo; `non-regular managed path` |
| fresh `init --tools agents` (marker FIFO) | 1 | 61 ms | fifo; `.agents/skills/.openspec-target: non-regular managed path` |
| extend `init --tools claude` (marker FIFO) | 1 | 62 ms | fifo; named refusal |
| `update --dry-run` (shared `openspec-propose/SKILL.md` FIFO) | 0 | 338 ms | fifo; plans `add` skill + config |
| `init --tools agents` (shared SKILL FIFO) | 1 | 60 ms | fifo; named refusal |
| `update .` (`projects.json` FIFO) | 0 | 264 ms | replaced by regular file |
| `update . --dry-run` (`projects.json` FIFO) | 0 | 266 ms | unchanged/no hang |
| extend `init --tools agents` (`projects.json` FIFO) | 0 | 79 ms | replaced by regular file |
| `init --tools claude` (`.claude` symlinked outside) | 1 | 198 ms | 0 outside entries; `OpenSpec Setup Incomplete` |
| `init --tools claude` (`.claude/skills` symlinked outside) | 1 | 188 ms | 0 outside entries; named link failure |
| `init` fresh → re-`init` → `update --force` → `update --dry-run` | 0/0/0/0 | 16/32/36/146 ms | Created → Refreshed → Updated → No changes |

## What changed and where it is guarded

- **`G2` — `config` global config FIFO.** `ConfigFile::load` now checks `fs::metadata(&path).map(is_file)` before opening (`src/compat/config_cmd.rs:58-68`); a FIFO is treated as unreadable/absent and never opened. `config list`, `config list --json`, `config get` return defaults (`profile: core`, `featureFlags: {}`) with the FIFO preserved.
- **`G3` — `view` project config FIFO.** `resolve_config_file_path` now filters with `is_regular_file` for both `config.yaml` and `config.yml` (`src/compat/root.rs:241-252`), and the subsequent `fs::read` (`:262`) is only reached for a regular file. `view` resolves the implicit `openspec/` root and prints the dashboard (rc 0) with the FIFO intact.
- **`R4` — `projects.json` FIFO.** `recorded_paths` now routes content through `read_regular_text` after the size check (`src/compat/integrations/mod.rs:359-368`, helper `:262-267`), so `remember_project` from non-dry `update`/`init` no longer blocks; the atomic rename still replaces the FIFO path with a regular file.
- **init Copilot/pointer direct reads.** `persist_copilot_opt_in` reads via `read_regular_text` (`src/compat/integrations/init.rs:1101`); `pointer::read_pointer` reads via `read_regular_text` (`src/compat/integrations/pointer.rs:56`). The project-config FIFO is also refused earlier by `guard_managed` (`init.rs:82-92`, `:950-951`).

## Full gate — actual results (binary `6b597011…`)

Raw logs: `/tmp/opencode/verify-i5-08/logs/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-08/target cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0; zero diagnostics; 28.3 s) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-08/target cargo test --locked --offline` | **pass — 475 passed, 0 failed, 0 ignored** (main 197, cli 12, compat 28, completions 11, config_profile 8, integrations 118, store_mutate 32, store_setup 23, version 7, view 12, workset_open 10, worksets 17) |
| `python3 test/differential.py <engine> /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL / 24 NORMALIZE**; oracle `f1cd852f…`, Node `v26.14.0` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `498 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified` |
| `git diff --check` | **pass** (rc 0) |

The 475-test total is +3 over `review-i5-06`'s 472: `config_profile` 7→8 (`config_commands_do_not_hang_on_a_global_config_fifo`, `test/config_profile.rs:319`), `view` 11→12 (`view_does_not_hang_on_a_config_fifo`, `test/view.rs:515`), `integrations` 117→118 (`update_does_not_hang_on_a_projects_json_fifo`, `test/integrations.rs:1602`). No test is skipped or ignored (`#[ignore]` 0, `should_panic` 0). The previously cited negative assertions still exist (`test/integrations.rs:1417` non-regular managed leaf; `:1435` C2 symlinked `.claude`).

## Snapshot integrity (gate binding)

| Point | Fingerprint / HEAD |
|---|---|
| Receipt and frozen build (12:03–12:04) | `d2b8b407…` / `ea118a7a…` |
| All FIFO / symlink / idempotence probes | sources unchanged |
| fmt, clippy, 475 tests, differential, validators, `git diff --check` | sources unchanged |
| After the gate and residual probes, before this report | **`d2b8b407…`** / `ea118a7a…` |

- `git status --porcelain` had 35 entries at receipt and 35 after the gate; the worktree hash was stable. Build/probes/tests wrote only under `/tmp/opencode/verify-i5-08` and the isolated `CARGO_TARGET_DIR`. No FIFO residue was left in the repository.
- This report and `AGENTS.log` are excluded from the factory fingerprint, so writing them does not disturb the binding.
- Result is bound to `d2b8b407…` + engine `6b597011…`; `G-VERIFY` may be recorded by the orchestrator.

## Inherited receipts vs checks executed now

- **Inherited (not reused as evidence):** `review-i5-06.md`, `verification-i5-06.md` and earlier reports. Their results are not restamped; I re-ran the gate and the probes on the current snapshot.
- **Executed now:** snapshot before/after; one frozen build; 26 FIFO/symlink/idempotence probes; the full gate (fmt, clippy, 475 tests, 322/322 differential, three collection validators, `git diff --check`); read-only source trace of every named fix site.

## Residual gaps (non-blocking for this packet)

- **Same-class, outside the dispatch wording (P3): `view` outside any qualifying project with a global `config.json` FIFO still hangs.** When no `openspec/` root qualifies, `root::resolve` falls back to `global_config::load` (`src/compat/root.rs:608`), whose `fs::read` (`src/compat/global_config.rs:66`) is not guarded. Probe in an empty directory: `view` → **rc 124** (10 004 ms), FIFO preserved. The dispatch scoped `view` to a *project* config FIFO, which passes; this global path is a genuine remaining unbounded read. `workset` reaches the same loader (`src/compat/workset/cli.rs:122`). Correction direction: route `global_config::load` through `read_regular_text` and add a `view`-outside-project global-FIFO test. Not counted as blocking because it is not one of the dispatched confirmations and pre-dates this fix set.
- **Minor (P3): `config_text` still opens directly.** `src/compat/integrations/init.rs:1086` keeps `fs::read_to_string`, but it is reached only after `guard_managed` preflight (`:91`, `:950-951`) refuses a non-regular project config, so no hang was observed (covered by the project-config FIFO probes).
- **Minor (P3): weak test assertion.** `update_does_not_hang_on_a_projects_json_fifo` discards the outcome (`let _ = temp.run_update(...)`, `test/integrations.rs:1616-1620`), proving non-hang but not rc/post-state; the `init_does_not_hang_on_a_global_config_fifo` test is similarly weak. The new `config` and `view` tests do assert rc.
- **Cosmetic (P3): misplaced doc comment.** `src/compat/integrations/mod.rs:260` still documents `read_regular_text` with the `to_posix` text; carried over from `review-i5-06` R6.
- **Not run:** Windows/macOS runtime, real-TTY rendering, `cargo audit` (not installed), a concurrent-swap TOCTOU harness, and oracle FIFO behaviour. The differential still does not exercise FIFO failures, so a green differential cannot detect this class.

## PDSA summary

- **Plan:** read `review-i5-06`, `verification-i5-06`, `run.json` v23 and the fixed read seams (`config_cmd.rs`, `root.rs`, `integrations/mod.rs`, `init.rs`, `pointer.rs`); confirm the receipt fingerprint; build one frozen binary; reproduce every dispatched FIFO/symlink/idempotence criterion under `timeout 10` with isolated `HOME`/XDG; run the full gate; require an unchanged snapshot.
- **Do:** built `6b597011…`; ran 26 probes, all completing quickly (max 402 ms) with no `rc 124`; confirmed the three fixes and all regressions; ran fmt, clippy, 475 tests (0 failed), 322/322 differential, three validators and `git diff --check`; recomputed the fingerprint.
- **Study:** the fixes guard the exact read seams (`is_file` in `config_cmd`/`root`, `read_regular_text` in `recorded_paths`/`init`/`pointer`); the new tests cover config, view and projects.json. The only new observation is the same unbounded-read class in `global_config::load`, reachable by `view`/`workset` outside a project — not in the dispatched scope.
- **Act:** report **PASS** for all dispatched confirmations, record the global-config-`view` residual and minor gaps, and bind the result to `d2b8b407…` + `6b597011…`. No source/test/contract/index edit was made (read-only role).

## Lesson candidate (English, for the orchestrator)

- **Context:** re-verification of an I5 hardening change after a blocker review, adding FIFO guards to `config`, `view` and `projects.json` reads.
- **Observation:** every named command stopped hanging once each read site was routed through `is_file`/`read_regular_text`; one same-class read remained in `global_config::load` (`global_config.rs:66`), reached by `view`/`workset` only when no project root qualifies, which the dispatched probes did not cover.
- **Cause/confidence:** high — `rc 124` on `view` with a global `config.json` FIFO in an empty directory and a blocked `fs::read` at `global_config.rs:66`; the in-project path skips that loader via `find_qualifying_root`.
- **Correction/result:** none applied (read-only role); reported the residual with trigger and correction direction.
- **Prevention:** when closing an unbounded-read class, grep the whole call graph for `fs::read*` on the same path family (including fallback resolvers reached only outside a project) and add one negative-FIFO test per command *and* per reachable resolver branch, not only per edited call site.
- **Limits:** Linux only; the global-FIFO-outside-project case is adversarial and outside the dispatched scope; no TOCTOU harness.

## Return

- Invocation ID: **`verify-i5-08`**
- Verdict: **PASS** — `config list`/`config get`, `view` (project config FIFO), and `init`/`update`/dry-run across global config, project config, marker, shared SKILL and `projects.json` FIFOs all complete under `timeout 10` (no `rc 124`); symlink/`.claude` and idempotent flows pass; full gate green.
- Snapshot: `d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60` (before = after); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953`.
- Checks: 475 cargo tests (0 failed); 322/322 differential (24 normalize); fmt, clippy `-D warnings`, three collection validators and `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append, excluded from the fingerprint).
