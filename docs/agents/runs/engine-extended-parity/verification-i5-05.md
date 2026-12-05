# Verification — I5 `engine-extended-parity` (`verify-i5-05`)

- Invocation: `verify-i5-05`; run `engine-extended-parity`; task `verify-i5-05`; role `factory_verifier`.
- Packet input snapshot: `8ad139ab175ba424f434f939494a2296c66ca692ea00b06ae4eb5c72d10e3f90`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; record version 20.
- Snapshot recomputed **before** the gate at 11:05 and **after** the gate at 11:12:46 with `.agents/skills/software-factory/scripts/run_state.py snapshot --project .`: **`8ad139ab…` both times** (matches the packet and `run.json`).
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged throughout).
- Engine binary verified: `target/debug/pentapro` built with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-05/target`, frozen at `/tmp/opencode/verify-i5-05/pentapro`, SHA-256 **`cba97ca62094d9ee3ff4542bbd4e8db402b27c31f9989913ce36490fe3c54ead`** (built 11:05 from `8ad139ab…`, before any probe; single binary used for every probe and the differential).
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.14.0`.
- Environment: Linux host `black`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`, `timeout` at `/usr/bin/timeout`.
- Model/host metadata: requested `opencode-go/deepseek-v4.1-flash` (agent `factory-verifier`, host `black`); token/usage telemetry unavailable.
- Mode: read-only for source, tests, contract and Git index. This report is the only project write besides the mandatory `AGENTS.log` append (excluded from the factory fingerprint). No commit, stage, archive, publication or network action.
- Events: `verify-i5-05` `dispatch_requested` (11:03:42) and `dispatched` (11:03:59) exist in `events.jsonl` with input snapshot `8ad139ab…`; only the orchestrator appends shared events.

## Verdict

**PASS for the dispatch criteria, bound to snapshot `8ad139ab…` + binary `cba97ca6…`.**

Every requested CLI-boundary confirmation succeeds with no hang, and the snapshot is identical before and after the full gate:

1. Fresh and extend `init` with a `.agents/skills/.openspec-target` FIFO → **rc 1, no hang** (`non-regular managed path`).
2. `update --dry-run` with a shared `SKILL.md` FIFO → **rc 0, no hang**, prints a plan.
3. Non-dry `init` / `update` with a shared `SKILL.md` FIFO → **rc 1**.
4. Symlinked `.claude` / `.claude/skills` → **`OpenSpec Setup Incomplete`, exit 1**, coherent failure output.
5. Normal idempotent `init`/`update` → **rc 0** across the full sequence.
6. Full gate passes on `8ad139ab…`: fmt, clippy `-D warnings`, **469 cargo tests**, **322 PASS / 0 FAIL** differential, three collection validators, `git diff --check`.
7. Snapshot before/after identical → **gate-binding holds**.

One same-class residual is reported but is **outside the requested fixture set and pre-existing**, not a regression of this fix: a FIFO at the *global* config path (`$XDG_CONFIG_HOME/openspec/config.json`) still hangs `init` and `update --dry-run` (rc 124) because those reads use direct `fs::read_to_string`. See “Residual gaps”.

## Snapshot integrity (gate binding)

| Time (local) | Event | Fingerprint / HEAD |
|---|---|---|
| 11:03:42 | `verify-i5-05` dispatch recorded | `8ad139ab…` / `ea118a7a…` |
| 11:05 | build frozen binary `cba97ca6…` | `8ad139ab…` / `ea118a7a…` |
| 11:05–11:06 | all FIFO/symlink/idempotent probes | sources unchanged |
| 11:07–11:12 | fmt, clippy, 469 tests, 322 differential, validators, `git diff --check` | sources unchanged |
| **11:12:46** | snapshot after the gate | **`8ad139ab…`** / `ea118a7a…` |

- Worktree status hash stable at `d9024d6f…` (34 entries); no repo file was written by the build/probes (all effects in `/tmp/opencode/verify-i5-05`).
- The report and `AGENTS.log` are excluded from the factory fingerprint, so the report write does not disturb the binding.
- Result is bound to `8ad139ab…` + `cba97ca6…`; `G-VERIFY` may be recorded for this snapshot by the orchestrator.

## Confirmation results (dispatch checklist)

All probes ran in isolated projects with `env -i`, isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME`, `CI=1`, `LC_ALL=C`, stdin `/dev/null`, and `timeout` (10 s FIFO cases, 20 s controls). Raw output: `/tmp/opencode/verify-i5-05/probe-out/`, harness `/tmp/opencode/verify-i5-05/probes.sh`.

| Requested confirmation | Result | Evidence (rc / elapsed) |
|---|---|---|
| Fresh `init` with `.agents/skills/.openspec-target` FIFO | **Pass** | rc 1, 17 ms; stderr `✖ Error: …/.agents/skills/.openspec-target: non-regular managed path: …` |
| Extend `init` with `.openspec-target` FIFO (repeat run; also `--scope project`) | **Pass** | rc 1, 17 ms; same non-regular error (scope variant rc 1 too) |
| `update --dry-run` with shared `SKILL.md` FIFO | **Pass** | rc 0, 81 ms; stdout `2 file(s) would change: / add .agents/skills/openspec-propose/SKILL.md (openspec) / add …/openspec/config.json (openspec)` |
| Non-dry `init` with shared `SKILL.md` FIFO | **Pass** | rc 1, 20 ms; `✖ Error: …/openspec-propose/SKILL.md: non-regular managed path: …` |
| Non-dry `update --force` with shared `SKILL.md` FIFO | **Pass** | rc 1, 40 ms; `✗ Failed: openspec (…/openspec-propose/SKILL.md: non-regular managed path: …)` |
| Symlinked `.claude` (`init --tools claude`) | **Pass** | rc 1, 114 ms; `OpenSpec Setup Incomplete`; one `Failed: Claude Code (could not link …: symlinked managed path: …/.claude)`; no `Created:`; location `6 skills in .agents/skills/` only; stderr `✘ Setup failed for Claude Code`; outside dir 0 entries; link kept |
| Symlinked `.claude/skills` | **Pass** | rc 1, 112 ms; same coherent shape; reason names `…/.claude/skills`; outside dir 0 entries; link kept |
| Normal idempotent init/update | **Pass** | first `init` rc 0 (17 ms, `Created:`), second `init` rc 0 (29 ms, `Refreshed:`), `update --force` rc 0 (32 ms), `update --dry-run` rc 0 (136 ms, `No changes`) |
| Snapshot before/after identical | **Pass** | `8ad139ab…` → `8ad139ab…`; HEAD `ea118a7a…` |

No probe returned rc 124; the slowest case was 136 ms against a 10 s limit.

### Source anchors for the fix (read-only trace)

- `src/compat/integrations/init.rs:151` now builds `RealOps::at(project.clone())`, so tool detection (`detect::available_tools`/`configured_tools` → `read_tool_list` → `ops.read`) is rooted and runs through `guard_read_path` instead of a blocking `fs::read_to_string` on `.openspec-target`.
- `src/compat/integrations/plan.rs:237-242` `RealOps::read` guards when a root is present; `src/compat/integrations/plan.rs:642-666` `Recorder::read` now calls `guard_read_path(&self.project, &absolute)` for project paths, closing the `update --dry-run` seam.
- `guard_read_path` (`plan.rs:166-195`) canonicalizes and rejects non-regular targets by metadata before any content open; on a FIFO it returns `non-regular managed path` without opening the pipe.
- Real init/update flows use `RealOps::at` (`init.rs:151,180,1134`; `update.rs:125,678`); the remaining `RealOps::default()` uses are `#[cfg(test)]` modules only (`detect.rs:181`, `legacy.rs:453`).
- Two regression tests cover the fixed seams: `test/integrations.rs:1499 init_does_not_hang_on_a_marker_fifo` (init marker FIFO) and `:1517 dry_run_does_not_hang_on_a_skill_fifo` (dry-run plan). Existing `:1478 init_refuses_a_non_regular_shared_skill_without_hanging` and `:1417 init_refuses_a_non_regular_managed_leaf_without_hanging` cover the non-dry refusals.

## Required commands — actual results (on `8ad139ab…`, binary `cba97ca6…`)

Raw logs: `/tmp/opencode/verify-i5-05/logs/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `CARGO_TARGET_DIR=… cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0, zero diagnostics) |
| `CARGO_TARGET_DIR=… cargo test --locked --offline` | **pass — 469 passed, 0 failed** across 12 targets: main 197, cli 12, compat 28, completions 11, config_profile 7, integrations 114, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17 |
| `python3 test/differential.py /tmp/opencode/verify-i5-05/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL** (24 NORMALIZE); identity: oracle `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0`, engine `cba97ca6…` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `493 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified in docs/script-inventory-manifest.json` |
| `git diff --check` | **pass** (rc 0; untracked I5 files are not inspected by this command) |

The 469-test total matches `run.json` G-IMPL evidence; it is +2 over `verification-i5-04`'s 467, matching the two new FIFO regression tests. The two new tests pass inside the 114-test `integrations` target.

## C1 — rootless / dry-run FIFO hangs (fixed)

Reproduction on the dispatch fixtures against frozen binary `cba97ca6…` (all rc < 0.14 s, no `timeout` kill):

| Fixture | Command | Result |
|---|---|---|
| FIFO `.agents/skills/.openspec-target` (fresh project) | `compat openspec init --tools agents --no-animation` | rc 1, 17 ms, `non-regular managed path` |
| FIFO `.agents/skills/.openspec-target` (extend, after normal init) | `compat openspec init --tools agents --no-animation` | rc 1, 17 ms, same |
| FIFO `.agents/skills/.openspec-target` (extend, `--scope project`) | `compat openspec init --tools agents --scope project` | rc 1, same |
| FIFO `.agents/skills/openspec-propose/SKILL.md` | `compat openspec update --dry-run` | rc 0, 81 ms, plan (2 files would change) |
| FIFO `.agents/skills/openspec-propose/SKILL.md` | `compat openspec update --force` | rc 1, 40 ms, `✗ Failed: openspec (… non-regular managed path …)` |
| FIFO `.agents/skills/openspec-propose/SKILL.md` (fresh project) | `compat openspec init --tools agents` | rc 1, 20 ms, `non-regular managed path` |
| FIFO `.agents/skills/.openspec-target` | `compat openspec update --dry-run` | rc 0, 34 ms, `No changes: skills are up to date.` |
| control: normal init → update --force → update --dry-run | — | rc 0 / rc 0 / rc 0 |

The FIFO targets were unchanged after each probe (`file` reports `fifo (named pipe)`), confirming the guard refused rather than opened/overwrote them.

## C2 — symlinked `.claude` / `.claude/skills` (coherent failure)

| Signal | `.claude` symlink | `.claude/skills` symlink | Dispatch requirement |
|---|---|---|---|
| exit | 1 | 1 | pass |
| heading | `OpenSpec Setup Incomplete` | same | pass |
| failed line | one `Failed: Claude Code (could not link …: symlinked managed path: …/.claude)` | one line naming `…/.claude/skills` | pass (`<reason>` present, deduped) |
| `Created:` | absent | absent | pass (failed tool excluded) |
| location | `6 skills in .agents/skills/` (no `also in`) | same | pass (failed tool excluded) |
| stderr | `- Setting up Claude Code…` then `✘ Setup failed for Claude Code` | same | pass (`Setup failed` present) |
| outside dir | 0 entries; link kept | 0 entries; link kept | pass |

## Inherited receipts vs checks executed now

- **Inherited (not reused as gate evidence):** `verification-i5-04.md` (C1 partial, gate-binding failure) and `review-i5-04.md`. This report does not reuse their command results; it re-ran the gate and probes on the new snapshot.
- **Executed now:** snapshot before/after; build of frozen `cba97ca6…`; all FIFO/symlink/idempotent CLI probes with `timeout`; fmt, clippy, 469 tests, 322/322 differential, three collection validators, `git diff --check`; read-only source trace of the fixed seams; `strace` confirmation of the remaining global-config hang.

## Residual gaps (this snapshot)

- **Same-class residual, outside the requested fixtures (pre-existing, non-blocking for the listed criteria):** a FIFO at the *global* config path (`$XDG_CONFIG_HOME/openspec/config.json`) still hangs `init` and `update --dry-run` (**rc 124** under `timeout 8`). `strace` shows the block at `openat(…/openspec/config.json, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`; the reads are direct `fs::read_to_string` in `update.rs:595/625/645` (profile migration / workflow resolution) and the init global-config path, not the guarded project seam. Recommend a follow-up guard for host/global config reads; it does not affect the project-local dispatch fixtures.
- **Marker under non-dry `update`:** `update --force` with `.openspec-target` FIFO returns rc 0 with `No configured tools found.` (no hang, no non-regular refusal; silent loss of configured tools). Same as the `verification-i5-04` residual; the dispatch does not require this case.
- **C2 stderr bytes:** the engine still ends with `✘ Setup failed for Claude Code` and omits the oracle's aggregate `✖ Error: OpenSpec setup failed for: Claude Code` line. Non-blocking per the dispatch wording, but I5-INIT-20 says “exact bytes captured per fixture”; align or record explicitly.
- **Test coverage breadth:** the suite now covers init-marker FIFO (no-hang), dry-run shared-skill FIFO (plan), and non-dry init non-regular refusals, but has no unit test for non-dry `update --force` on a shared-skill FIFO (CLI probe confirms rc 1) and no `update --dry-run` marker FIFO test; `init_does_not_hang_on_a_marker_fifo` asserts no hang but not rc 1.
- **Differential breadth:** FIFO refusals, dry-run failure shapes and the global-config hang are not compared by the harness, so a green differential cannot detect this class; the unit tests and these probes are the evidence.
- **TOCTOU:** `guard_read_path` checks metadata then a separate `fs::read_to_string` opens the path; a concurrent swap to a FIFO between check and open remains a theoretical race (pre-existing).
- **Pre-existing/non-blocking (not re-evaluated here):** N3 half-marker completion instructions; N5 telemetry text probe-only; N6 capture-command provenance; R3 `view` brace caps; Linux-only runtime, no `cargo audit`.

## PDSA summary

- **Plan:** read the change contract, `run.json` record 20 and the prior verification; recompute the snapshot; build one frozen binary from the packet snapshot; reproduce every dispatch FIFO/symlink case at the CLI boundary under `timeout`; compare the `.claude` failure block; run the full required gate; recompute the snapshot and require it unchanged.
- **Do:** built `cba97ca6…`; ran 10 FIFO/symlink/idempotent probes plus two `--scope project` and global-config extras; ran fmt, clippy, 469 cargo tests, 322/322 differential, three collection validators and `git diff --check`; traced the fixed source seams; `strace`d the remaining global-config hang.
- **Study:** every dispatch criterion passes with no hang; the snapshot is identical before and after the gate, so the result is bound; the rootless detection and dry-run recorder seams are closed and covered by two new tests; the only remaining hang is the *global* config path, which is outside the requested project-local fixtures and pre-existing.
- **Act:** report **PASS for the dispatch criteria** bound to `8ad139ab…` + `cba97ca6…`, with the global-config FIFO hang, marker non-dry update silence, C2 stderr bytes and test/differential breadth as documented residuals for the orchestrator’s decision. No source/test/contract edits were made here.

## Lesson candidate (for the orchestrator, English)

- **Context:** verification of a fix for rootless/dry-run FIFO managed-read hangs.
- **Observation:** rooting detection (`RealOps::at`) plus guarding `Recorder::read` closed every requested project-local hang, and two targeted regression tests keep the suite honest. The same class survives on the host/global config path (`$XDG_CONFIG_HOME/openspec/config.json`), where direct `fs::read_to_string` still blocks (rc 124, strace-confirmed) for both `init` and `update --dry-run`.
- **Cause confidence:** high — strace shows the blocking `openat`; source anchors `update.rs:595/625/645`; CLI probes on frozen `cba97ca6…`.
- **Correction/result:** none applied (read-only role); reported the project-local pass bound to a stable snapshot and the global-config residual as a follow-up candidate.
- **Prevention:** when guarding managed reads, enumerate every content-read call site for managed *and* host config paths, not only the trait implementation; and add a regression probe for each seam (init marker, dry-run skill, non-dry update, global config).
- **Limits:** Linux only; the host/global config residual is outside the dispatch fixture set; no TOCTOU harness.

## Return

- Invocation ID: `verify-i5-05`
- Verdict: **PASS** for the dispatch criteria (C1 rootless/dry-run project-local FIFO hangs fixed; C2 symlink failure coherent; full gate green; snapshot stable/bound)
- Snapshot verified: `8ad139ab175ba424f434f939494a2296c66ca692ea00b06ae4eb5c72d10e3f90` (before = after); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; binary `cba97ca62094d9ee3ff4542bbd4e8db402b27c31f9989913ce36490fe3c54ead`
- Residual (non-blocking for the dispatch): global-config FIFO still hangs `init`/`update --dry-run` (rc 124); marker non-dry `update` returns rc 0 `No configured tools found.`; C2 stderr aggregate line differs from oracle; missing non-dry-update shared-skill unit test; differential does not cover FIFO failures
- Written: this report only (`AGENTS.log` prompt append per repository instructions, excluded from the fingerprint)
