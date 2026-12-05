# Verification — I5 `engine-extended-parity` (`verify-i5-03`)

- Invocation: `verify-i5-03`; run `engine-extended-parity`; task `verification`.
- Packet input snapshot: `9ce80aedf58705f7a9cc44cdfd26c198ff802bdf359207d94175b22160e4dced`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; record version 18.
- Observed snapshot at dispatch, during the gate and after the probes: **`9ce80aed…`** (recomputed with `.agents/skills/software-factory/scripts/run_state.py snapshot`); it matches the packet. `run.json` on disk is record version 18 and records the same fingerprint/head.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet; unchanged).
- Engine binary verified: `target/debug/pentapro` frozen copy `/tmp/opencode/verify-i5-03/pentapro`, SHA-256 **`8ead1d230de8a647cea49c8fa3736930ab684aff2cd1e5946116462559bc15ee`** (single binary used for every probe and the differential).
- Environment: Linux host `black`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`, Node `v26.14.0`; pinned oracle `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean.
- Mode: read-only for source, tests, contract and Git index. This report is the only project write; the mandatory `AGENTS.log` append happened first (excluded from the factory fingerprint). No commit, stage, archive, publication or network action.
- Events: `verify-i5-03` `dispatch_requested` + `dispatched` exist in `events.jsonl` with input snapshot `9ce80aed…`; only the orchestrator appends shared events.

## Verdict

**Changes required for the frozen packet snapshot `9ce80aed…`.**

The B1r fix is real on this snapshot: a per-tool link failure in `init` now exits 1 and prints `OpenSpec Setup Incomplete` (symlinked `.claude` and `.claude/skills`), and the symlinked `.agents`/`.agents/skills`/`openspec/specs`/`openspec/config.yaml` cases all refuse with no outside write. All eight required commands pass (466 cargo tests, fmt/clippy, 322/322 differential, collection validators, `git diff --check`).

However, the dispatch's explicit FIFO confirmation fails, and the failure rendering does not meet the S-row contract:

1. **C1 — a FIFO managed leaf is not refused; it hangs.** `init` hangs (rc 124 under `timeout 10`) on a FIFO at a managed *read-first* leaf: `.agents/skills/<skill>/SKILL.md` and `.agents/skills/.openspec-target`. Only `openspec/config.yaml` and non-regular directories are refused; `Ops::read` is still an unguarded `fs::read_to_string` before the guarded write. This contradicts `project.md:115,127`, `production.md:83`, `proof.md:86` and the dispatch item "a FIFO managed leaf [is] refused; no outside write/hang".
2. **C2 — failure output is incoherent and not oracle-shaped.** For a failed `.claude`/`.claude/skills`, `init` prints `Created: Claude Code`, `6 skills … (also in .claude/skills/)`, and `Failed: claude, claude, claude, claude, claude, claude` (raw id once per skill, no reason); the oracle prints no `Created`/location line and `Failed: Claude Code (Path is outside …)`. `oracle-matrix.md:156` (I5-INIT-18) and `:158` (I5-INIT-20) are normative S rows requiring coherent created/refreshed/failed output and pinned failure lines.

Neither re-opens the outside-project write boundary. Both are bounded corrections (C1 is the material one: local hang, attacker needs project write access; the oracle also hangs on the same FIFOs). Because the dispatch asks for a clean FIFO refusal, `G-VERIFY` cannot be marked passed on `9ce80aed…`.

**Snapshot drift after the gate:** while this report was being prepared, the implementer kept editing the same worktree: `init.rs` at 10:39:38, `test/integrations.rs` at 10:40:42 and `plan.rs` at 10:41:49 changed, moving the fingerprint from `9ce80aed…` to `16aa8ef5…` and then **`f73ea776…`** (latest observed). Source inspection shows an attempted fix (`Ops::read` now canonicalizes/contains the path and refuses a non-file; output dedupes failures and excludes failed tools from `Created`), and an intermediate post-drift build (`f8c0475b…`) refused the shared-skill FIFO and printed a coherent deduped failure. Those observations are **not part of this gate** and were not fully re-verified; see "Post-snapshot drift" below. Re-freeze and re-dispatch verification/review on the resulting fingerprint.

## Snapshot integrity

- The packet fingerprint `9ce80aed…` was reproducible on receipt, after the cargo suite, and after the probe runs: `{fingerprint: 9ce80aed…, head: ea118a7a…}`.
- The frozen binary `8ead1d…` was used for every probe and for the 322-case differential; the differential log records that same hash before and after, so no concurrent rebuild contaminated the evidence. (A concurrent `review-i5-03` was running the same target tree; freezing the binary isolates this gate.)
- Source/test files were unchanged at 10:30–10:39; the first post-snapshot edits appeared at 10:39:38, after all gate commands and probes below. The mandatory log append and this report are excluded from the fingerprint.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| Symlinked `.agents` refused, no outside write | **Pass** | rc 1, `✖ Error: Path is outside the allowed directory: …/proj/.agents (symlinked managed path)`; outside dir 0 entries; no structure created |
| Symlinked `.agents/skills` refused, no outside write | **Pass** | rc 1, `✖ Error: …/.agents/skills/openspec-propose/SKILL.md: symlinked managed path: …/.agents/skills`; outside 0 entries |
| Symlinked `openspec/specs` refused, no outside write | **Pass** | rc 1, `Path is outside the allowed directory: …/openspec/specs (symlinked managed path)`; outside fixture dir empty (no `.gitkeep`) |
| Symlinked `openspec/config.yaml` refused, no outside write | **Pass** | rc 1, `Path is outside the allowed directory: …/openspec/config.yaml (symlinked managed path)`; external file still `ORIGINAL` |
| Symlinked `.claude` refused, exit 1 + `Setup Incomplete` | **Pass** | rc 1; stdout `OpenSpec Setup Incomplete`; stderr `✘ Setup failed for Claude Code`; `.claude` still a symlink; outside 0 entries |
| Symlinked `.claude/skills` refused, exit 1 + `Setup Incomplete` | **Pass** | rc 1; `OpenSpec Setup Incomplete`; outside 0 entries; link kept |
| FIFO managed leaf refused, no hang | **Fail (C1)** | FIFO `openspec/config.yaml` → rc 1 `non-regular managed path`; FIFO `openspec/specs` dir → rc 1 `non-regular managed path`; FIFO skill dir → rc 1 `File exists`; **FIFO `.agents/skills/openspec-propose/SKILL.md` → rc 124 (10 s, no output); FIFO `.agents/skills/.openspec-target` → rc 124** |
| 466 cargo tests; fmt/clippy; differential; collection validators | **Pass** | See command table; 466 passed, 322 PASS / 0 FAIL, validators 0 issues |

## B1r — closed on `9ce80aed…`

Source anchors: `src/compat/integrations/init.rs:266-291` (failures retained, `Setup Incomplete` when non-empty), `:445-466` (failure stderr lines), `src/compat/integrations/cli.rs:152` (`outcome.failed > 0` → 1). Test: `test/integrations.rs:1435` `init_reports_a_failed_tool_when_its_link_parent_is_symlinked` (passes; asserts `failed >= 1` and `Setup Incomplete`).

Live probes (isolated `/tmp/opencode/verify-i5-03`, `env -i`, isolated `HOME`/XDG, `CI=1`, `LC_ALL=C`, engine `8ead1d…`, `timeout 10`):

| Case | Engine | Outside |
|---|---|---|
| `.claude -> outside`, `--tools claude` | rc 1, `Setup Incomplete`, `Failed: claude ×6`, stderr `✘ Setup failed for Claude Code` | 0 entries |
| `.claude/skills -> outside`, `--tools claude` | rc 1, `Setup Incomplete` | 0 entries |
| normal init, `--tools agents` | rc 0, `Setup Complete`, 6 skills | — |

Coverage note: the integration test calls `init::run`, not `cli_init`, so the **exit-code 1 mapping is not asserted by an automated test**; it is confirmed only by the live probe. `.claude` is covered; `.claude/skills` is not a dedicated test.

## C1 — blocking for the FIFO confirmation: read-first managed leaves hang

Cause: `src/compat/integrations/plan.rs:145-163` (`guard_file`) refuses non-regular leaves for write/remove/link/move, and `init.rs:813-845` (`guard_managed`) covers structure/config, but `plan.rs:213-215` (`Ops::read`) is a bare `fs::read_to_string`. Two managed reads precede a guarded write:

- `src/compat/integrations/skills.rs:268` — `ops.read(&target)` on each shared skill file;
- `src/compat/integrations/skills.rs:156` — `ops.read(&skill_file)` in `link_spot` for the per-tool leaf;
- `skills.rs` marker comparison — `ops.read(&marker)` for `.agents/skills/.openspec-target`.

Opening a FIFO for reading blocks until a writer appears; `init` buffers output, so the command appears to hang silently.

Reproduction on `8ead1d…` (`timeout 10`, isolated env):

| Fixture | Result |
|---|---|
| FIFO `openspec/config.yaml` | rc 1, `✖ Error: … (non-regular managed path)` |
| FIFO `openspec/specs` (directory leaf) | rc 1, `… (non-regular managed path)` |
| FIFO `.agents/skills/openspec-propose` (directory leaf) | rc 1, `✖ Error: …/SKILL.md: File exists (os error 17)` (no hang) |
| FIFO `.agents/skills/openspec-propose/SKILL.md` | **rc 124, no stdout/stderr, no outside write** |
| FIFO `.agents/skills/.openspec-target` | **rc 124, no stdout/stderr** |
| FIFO `openspec/proj`-relative nonexistent reference path | rc 0 (not a managed write; untouched) |
| Oracle, same FIFO `SKILL.md` fixture | **rc 124** (oracle hangs too; engine hardening is the contract choice) |

The existing test `init_refuses_a_non_regular_managed_leaf_without_hanging` covers only `openspec/config.yaml`, so the suite stays green while the originally reported case still hangs.

## C2 — blocking for output parity: failed tool reported as created

Probe `.claude -> outside`, `--tools claude` (engine `8ead1d…` vs pinned oracle):

- Engine stdout: `OpenSpec Setup Incomplete`; `Created: Claude Code`; `6 skills in .agents/skills/ (also in .claude/skills/)`; `Failed: claude, claude, claude, claude, claude, claude`; no `Failed: Claude Code (<reason>)`.
- Engine stderr: `- Setting up Claude Code...`; `✘ Setup failed for Claude Code`; no final `✖ Error: OpenSpec setup failed for: Claude Code`.
- Oracle: rc 1, `OpenSpec Setup Incomplete`; no `Created`; no skills/location line; `Failed: Claude Code (Path is outside the allowed directory: …/.claude/skills)`; stderr `✖ Failed for Claude Code` + `✖ Error: OpenSpec setup failed for: Claude Code`.
- Both leave the outside directory empty and keep the symlink, and both exit 1.

Related hard-error divergence (D-2, still open): for a symlinked `.agents`/`.agents/skills`, the engine prints only `✖ Error: …` (empty stdout), while the oracle prints `OpenSpec Setup Incomplete` + `Failed: Other / Universal (…)`. Exit and containment agree; rendering does not.

## Required commands — actual results

Raw logs: `/tmp/opencode/verify-i5-03/{fmt,clippy,build,test,diff,validate,evals,inventory}.log`; fixtures under `/tmp/opencode/verify-i5-03/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0, zero diagnostics) |
| `cargo test --locked --offline` | **pass — 466 passed, 0 failed** across 12 targets: main 197, cli 12, compat 28, completions 11, config_profile 7, integrations 111, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17 |
| `python3 test/differential.py /tmp/opencode/verify-i5-03/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL** (single frozen binary `8ead1d…`); identity: oracle `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `489 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified` |
| `git diff --check` | **pass** (rc 0; untracked I5 files are not inspected; `cargo fmt` covers the Rust sources) |

Targeted re-runs: `cargo test --test integrations -- --exact init_reports_a_failed_tool_when_its_link_parent_is_symlinked` and `… init_refuses_a_non_regular_managed_leaf_without_hanging` — both pass (1 test each). The differential log is single-binary and hash-stable, so this run is valid evidence for `9ce80aed…`.

## Contract metadata and previously reported residuals

| Prior residual | State on `9ce80aed…` |
|---|---|
| N1 stale gate/test metadata | **Fixed**: `proof.md:19-20` G-SPEC Passed / G-IMPL Passed 466 tests; `process.md:41,51-52` same; record 18 matches |
| N5 telemetry type text | **Fixed by probe**: engine and oracle both `telemetry.enabled: Invalid input: expected boolean, received string`; no automated test (coverage gap) |
| N7 known-project sort | **Fixed and now unit-tested**: `mod.rs:378`, test `mod.rs:434` (`😀` before `U+E000`) — review-i5-03's "no test" note is inaccurate for this snapshot |
| N3 half-marker instructions | Unchanged, documented non-blocking (generic `Invalid marker state` + manual line; `.bashrc` unchanged) |
| N6 capture provenance | Still open: `proof.md:112` asks for capture command/checkout/Node in run evidence; checkout SHA + Node are recorded in `run.json`, the capture command is not (documented residual) |
| R2 view out-of-project `spec.md` | Fixed on this snapshot (`view` refuses, rc 1) — not re-run this round; unchanged source |
| R3 view brace caps | Unchanged, pre-existing, documented |
| TOCTOU / guard bypasses | Unchanged: guards are check-then-use; `legacy.rs`/`adapters.rs` empty-dir `remove_dir` bypass the seam (low impact) |
| Differential breadth | Unchanged: 322 cases, 9 I5 comparisons; real `init`/`update` mutations and per-tool failures are not compared, so C1/C2 are invisible to the harness |
| Environment | Linux only; no Windows/macOS runtime; `cargo audit`/RustSec not installed |

## Post-snapshot drift (not part of this gate)

- After all gate commands/probes, the worktree moved repeatedly: `init.rs` 10:39:38, `test/integrations.rs` 10:40:42, `plan.rs` 10:41:49. Recomputing the fingerprint gave **`16aa8ef5…`** (10:40) and then **`f73ea776…`** (latest observed); HEAD is unchanged `ea118a7a…`. `run.json` still records record version 18 / `9ce80aed…`. The worktree was therefore not frozen during this dispatch.
- Source inspection at the latest observation: `Ops::read` canonicalizes the path, rejects escapes and refuses a non-file leaf (so a FIFO is refused rather than opened); `test/integrations.rs` adds `init_refuses_a_non_regular_shared_skill_without_hanging` (line ~1478); `init.rs` dedupes failed ids, excludes failed tools from `Created`/`Refreshed`/location, and prints `Failed: <name> (<reason>)`.
- Single intermediate post-drift build probe (`target/debug/pentapro` `f8c0475b…`, mtime 10:39, **not** the gate binary): FIFO shared skill → rc 1 `non-regular managed path`; symlinked `.claude` → rc 1, `Setup Incomplete`, `Failed: Claude Code (could not link …)`, no `Created`. This suggests C1/C2 are addressed after the frozen snapshot, but the latest `f73ea776…` state and its build were **not** gate-verified and must not be recorded as one.
- Action for the orchestrator: freeze the new snapshot, rebuild, re-run the full gate, and re-dispatch verification and review against the recomputed fingerprint. Do not record `G-VERIFY` against `9ce80aed…`.

## Residual gaps (this snapshot)

- **C1 (blocking for the FIFO confirmation):** read-first managed leaves (shared skill file, `.openspec-target`) hang; only writes/config are guarded. Add a metadata refusal in `Ops::read`/before `ops.read` and regression cases for shared skill, per-tool leaf, marker and `update`.
- **C2 (blocking for output parity):** failed tools appear under `Created`, the `Failed:` list repeats the raw id per skill with no reason, the location line claims failed links, and hard shared-skill failures omit the pinned `Setup Incomplete` block.
- **Init exit code:** no automated test asserts CLI exit 1 on a failed tool (`run_init` calls `init::run`); `.claude/skills` has no dedicated case.
- **N5 telemetry:** no test; behavior confirmed by probe only.
- **N3/N6/R3/TOCTOU/guard bypasses/differential breadth/environment:** as listed above; all previously documented.
- The differential does not cover real init/update mutations, so it cannot detect B1/C1/C2 regressions.

## Claims that cannot be supported as stated on `9ce80aed…`

- "Symlinked or **non-regular** managed paths are refused" (`production.md:83`) / "All writes go through managed-path guards (symlink/**non-regular** refusal)" (`project.md:115`) — the write/config half is true; a FIFO at a managed read-first leaf hangs (C1).
- I5-INIT-18/20 failure output "exact bytes captured per fixture" — the engine's failure block differs from the oracle and mislabels the failed tool as created (C2).
- The dispatch checklist item "a FIFO managed leaf [is] refused; no outside write/hang" — outside writes are prevented, but the FIFO skill/marker leaf hangs.
- Any gate result for a later fingerprint (`16aa8ef5…` / `f73ea776…`) — not verified here.

## PDSA summary

- **Plan:** read `verification-i5-02.md`, `review-i5-02.md`, the five-pillar contract and the live record; recompute the snapshot; run the eight required gates; reproduce every dispatch symlink/FIFO case and the B1r exit path; compare the `.claude`, `.agents` and FIFO behavior with the pinned oracle; inspect the new tests and metadata.
- **Do:** froze binary `8ead1d…`; ran fmt, clippy, 466 cargo tests, the 322-case differential (single binary), three collection validators and `git diff --check`; built eight isolated symlink/FIFO fixtures plus normal/oracle controls; re-read the failure rendering and source seams.
- **Study:** B1r is fixed and all gates pass; the symlink cases all refuse with no outside write; but a FIFO at a read-first managed leaf (`SKILL.md`, `.openspec-target`) still hangs, and the failure output does not match I5-INIT-18/20. The worktree then drifted through `16aa8ef5…` to `f73ea776…` with a plausible fix (not gate-verified).
- **Act:** report **changes required** on `9ce80aed…` with C1/C2, hand the bounded corrections to the implementer, and ask the orchestrator to re-freeze/re-dispatch; no source/test/contract edits were made here.

## Lesson candidate (for the orchestrator, English)

- **Context:** final verification of a frozen factory snapshot immediately after a review had accepted a guard fix for non-regular managed paths.
- **Observation:** the guard covered write/remove/link/move but not `Ops::read`, so a FIFO at a shared skill file or `.openspec-target` hung `init` (rc 124) while `openspec/config.yaml` was correctly refused; the new negative test exercised only the config leaf. The failure path also reported a failed tool as `Created` and repeated the raw id per skill.
- **Cause confidence:** high — reproducible rc 124 vs rc 1 fixtures, source trace `plan.rs:213-215` and `skills.rs:268`/`:156`, oracle side-by-side.
- **Correction/result:** none applied (read-only role); reported C1/C2 and the exact missing test shapes. The implementer then changed `init.rs`/`plan.rs`/`test/integrations.rs` (snapshots `16aa8ef5…`, then `f73ea776…`) after the gate, and an intermediate post-drift probe refused the FIFO; the worktree kept moving under the "frozen" snapshot.
- **Prevention:** when a guard claims "non-regular refusal", assert the whole read/write/link path at the CLI boundary, not just the edited write seam; derive the negative tests from the originally reported fixture; freeze the worktree and re-check the fingerprint after every gate command, treating any post-dispatch edit as a gate-binding failure rather than silently continuing.
- **Limits:** Linux only; the oracle also hangs on the FIFO fixtures, so C1 is engine hardening beyond oracle parity; no TOCTOU harness.

## Return

- Invocation ID: `verify-i5-03`
- Verdict: **changes required** for snapshot `9ce80aed…` (all commands pass; B1r and all symlink refusals pass; C1 FIFO read-path hang and C2 failure-output parity fail)
- Blocking: **C1** FIFO at a managed read-first leaf hangs `init` (rc 124; `.agents/skills/<skill>/SKILL.md`, `.agents/skills/.openspec-target`); **C2** failed tool reported as `Created`, duplicated reason-free `Failed:` entries, non-oracle failure block (I5-INIT-18/20)
- Snapshot verified: `9ce80aedf58705f7a9cc44cdfd26c198ff802bdf359207d94175b22160e4dced`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; binary `8ead1d230de8a647cea49c8fa3736930ab684aff2cd1e5946116462559bc15ee`
- Post-gate drift observed: `16aa8ef5…` → `f73ea776…` (latest; not gate-verified; re-freeze/re-dispatch needed)
- Written: this report only (`AGENTS.log` prompt append per repository instructions)
