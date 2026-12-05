# Verification — I5 `engine-extended-parity` (`verify-i5-04`)

- Invocation: `verify-i5-04`; run `engine-extended-parity`; task `verification`.
- Packet input snapshot: `2da9e08fb012cf0616c4ccb8650401517d9bfa9af2fd582a9fa0a83eb54129c2`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; record version 19.
- Snapshot at dispatch and through the required gate: **`2da9e08f…`** (recomputed 10:48:36 with `.agents/skills/software-factory/scripts/run_state.py snapshot`; matches the packet and `run.json`).
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged throughout).
- Engine binary verified: `target/debug/pentapro` built with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-04/target`, frozen at `/tmp/opencode/verify-i5-04/pentapro`, SHA-256 **`e034e6fe2b2310edff19210c7a481ac60185b7de53971c432aa2af111dd294dc`** (built 10:50:16, before any drift; single binary used for every probe and the differential).
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.14.0`.
- Environment: Linux host `black`; `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`.
- Model/host metadata: requested `opencode-go/deepseek-v4.1-flash` (agent `factory-verifier`, host `black`); observed model `deepseek-v4.1-flash`; token/usage telemetry unavailable.
- Mode: read-only for source, tests, contract and Git index. This report is the only project write; the mandatory `AGENTS.log` append happened first (excluded from the factory fingerprint). No commit, stage, archive, publication or network action.
- Events: `verify-i5-04` `dispatch_requested` + `dispatched` exist in `events.jsonl` with input snapshot `2da9e08f…`; only the orchestrator appends shared events.

## Verdict

**Changes required — and a gate-binding failure on the “frozen” condition.**

On the packet snapshot `2da9e08f…`:

1. **C2 (incoherent failed-tool output) is fixed.** For symlinked `.claude` and `.claude/skills`, `init --tools claude` now exits 1, prints `OpenSpec Setup Incomplete`, prints exactly one `Failed: Claude Code (<reason>)`, omits `Created:` and the `(also in …)` location claim for the failed tool, and prints `Setup failed` on stderr. This matches every element the dispatch requested and the oracle’s shape.
2. **C1 (FIFO managed read hang) is only partially fixed.** The shared-skill leaf is now refused (`init` rc 1, `non-regular managed path`; non-dry `update` rc 1 plan failure). But a FIFO still hangs real read seams:
   - FIFO `.agents/skills/.openspec-target` + `init --tools agents` (fresh **and** extend) → **rc 124 under `timeout 10`**, empty stdout/stderr; `strace` shows the blocking `openat(…/.openspec-target, O_RDONLY)`.
   - FIFO `.agents/skills/openspec-propose/SKILL.md` or `.openspec-target` + `update --dry-run` → **rc 124 under `timeout 10`**.
   This fails the dispatch’s explicit FIFO confirmation (`init`/`update` must not hang) and the contract’s non-regular-refusal claim (`project.md:115`, `production.md:83`, `proof.md:86`).
3. **All eight required gate commands pass on `2da9e08f…`** (fmt, clippy `-D warnings`, 467 cargo tests, 322/322 differential, three collection validators, `git diff --check`).
4. **The worktree was not frozen.** After the gate commands, the implementer modified `init.rs`/`update.rs` (10:57:09), `plan.rs` (10:57:21, again 10:59:32) and `test/integrations.rs` (10:57:31). The fingerprint moved `2da9e08f…` → `882c5465…` (10:58:08) → **`acc60563…`** (11:00:00, latest observed), while HEAD stayed `ea118a7a…`. A rebuild of the 10:58 state produced a different binary (`e90d187e…`), and the worktree was still being edited at 10:59:32. Per the dispatch, this is a **gate-binding failure**: the result is bound only to `2da9e08f…` + binary `e034e6fe…`, not to the current worktree. Do not record `G-VERIFY` against `acc60563…`; re-freeze, rebuild and re-dispatch.

## Snapshot integrity and gate-binding failure

| Time (local) | Event | Fingerprint / HEAD |
|---|---|---|
| 10:46:38 | `verify-i5-04` dispatched | `2da9e08f…` / `ea118a7a…` |
| 10:48:36 | snapshot before the gate | `2da9e08f…` / `ea118a7a…` |
| 10:48:43–10:54:21 | fmt, clippy, test, build, differential, validators completed | sources unchanged (`2da9e08f…`) |
| 10:55–10:56 | FIFO/C2 probes ran against frozen binary `e034e6fe…` | binary fixed |
| **10:57:09–10:59:32** | `init.rs`, `update.rs`, `plan.rs`, `test/integrations.rs` edited | worktree moving |
| 10:58:08 | snapshot after probes | `882c5465…` / `ea118a7a…` |
| **11:00:00–11:01:05** | latest snapshots (stable after the 10:59:32 edit; report write is excluded) | **`acc60563…`** / `ea118a7a…` |

- The required gate commands all completed by 10:54:21, before the first post-dispatch edit (10:57:09), so their results are internally consistent for `2da9e08f…`.
- `git status --porcelain` hash stayed constant because the edited files are untracked (`?? src/compat/integrations/`, `?? test/integrations.rs`); only the factory fingerprint (content hashing) exposes the drift.
- A rebuild at 10:58:37 of the then-current sources produced `e90d187e…`, proving the sources no longer match the gate binary. The current `acc60563…` state was not built or verified.
- Action: freeze the new state, rebuild, confirm the fingerprint is stable across the whole gate, and re-dispatch verification/review. This report must not be used as evidence for `882c5465…` or `acc60563…`.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| FIFO shared skill `SKILL.md` does not hang `init`; rc 1/non-regular | **Pass** | `init --tools agents` → rc 1 (11 ms), `✖ Error: …/openspec-propose/SKILL.md: non-regular managed path: …` |
| FIFO shared skill `SKILL.md` does not hang `update`; rc 1 | **Pass (non-dry)** | `update --force` → rc 1 (45 ms), `✗ Failed: openspec (… non-regular managed path …)` |
| FIFO shared skill `SKILL.md` does not hang `update`; rc 1/clear | **Fail** | `update --dry-run` → **rc 124** (10 006 ms), no output |
| FIFO `.openspec-target` does not hang `init`; rc 1/non-regular | **Fail** | fresh `init --tools agents` → **rc 124** (10 006 ms), no output; extend init → **rc 124** (10 005 ms) |
| FIFO `.openspec-target` does not hang `update`; rc 1/clear | **Fail (dry-run) / silent (non-dry)** | `update --dry-run` → **rc 124** (10 005 ms); non-dry `update --force` → rc 0 `No configured tools found.` (no hang, but no non-regular refusal) |
| Symlinked `.claude` init: `Setup Incomplete`, exit 1, `Failed: Claude Code (<reason>)`, excluded from `Created:`/location, stderr `Setup failed` | **Pass** | rc 1; `OpenSpec Setup Incomplete`; one `Failed: Claude Code (could not link …: symlinked managed path: …/.claude)`; no `Created:`; `6 skills in .agents/skills/` only; stderr `✘ Setup failed for Claude Code`; outside 0 entries; link kept |
| Symlinked `.claude/skills` init: same | **Pass** | rc 1; same coherent shape; reason names `…/.claude/skills`; outside 0 entries; link kept |
| Full gate: fmt, clippy, test, differential, validators, `git diff --check` | **Pass on `2da9e08f…`** | See command table |
| Snapshot before/after identical | **Fail — gate-binding** | `2da9e08f…` → `882c5465…` → `acc60563…`; current build `e90d187e…` ≠ `e034e6fe…` |

## C1 — remaining FIFO read-path hang (blocking on `2da9e08f…`)

The implementer guarded `RealOps::read` only when a root is set (`plan.rs:213-239`, inside `if let Some(root) = &self.root`). Two real read seams bypass the guard:

1. **`init` tool detection.** `init.rs:151` constructs `let ops = RealOps::default()` (`root: None`); `detect::available_tools`/`configured_tools` (`detect.rs:111-165`) call `read_tool_list` (`detect.rs:23-31`), which calls `ops.read(&marker)`. With no root, `RealOps::read` falls straight to `fs::read_to_string`, which blocks opening a FIFO. The later install ops (`init.rs:180`, `RealOps::at`) are rooted, which is why the shared-skill leaf is now refused while the marker still hangs.
2. **`update --dry-run` recorder.** `Recorder::read` (`plan.rs:637-656`) has no non-regular check and falls through to `fs::read_to_string` for unstaged paths.

Reproduction on the frozen binary `e034e6fe…` (isolated `/tmp/opencode/verify-i5-04`, `env -i`, isolated `HOME`/XDG, `CI=1`, `LC_ALL=C`, `timeout 10`):

| Fixture | Command | Result |
|---|---|---|
| FIFO `.agents/skills/openspec-propose/SKILL.md` | `init --tools agents` | rc 1 (11 ms), `non-regular managed path` |
| FIFO `.agents/skills/openspec-propose/SKILL.md` | `update --force` | rc 1 (45 ms), `✗ Failed: openspec (… non-regular managed path …)` |
| FIFO `.agents/skills/openspec-propose/SKILL.md` | `update --dry-run` | **rc 124** (10 006 ms), no output |
| FIFO `.agents/skills/.openspec-target` | `init --tools agents` (fresh) | **rc 124** (10 006 ms), no output |
| FIFO `.agents/skills/.openspec-target` | `init --tools agents --scope project` (extend) | **rc 124** (10 005 ms), no output |
| FIFO `.agents/skills/.openspec-target` | `update --force` | rc 0 (22 ms), `No configured tools found.` (silent) |
| FIFO `.agents/skills/.openspec-target` | `update --dry-run` | **rc 124** (10 005 ms), no output |
| control: normal `init --tools agents`, then `update --force` | — | rc 0 / rc 0 (41 ms) |
| control: normal `init --tools claude` | — | rc 0, `Setup Complete`, `Created: Claude Code` |

`strace -f` on the marker fixture confirms the block rather than a slow path:

```
openat(AT_FDCWD, ".../proj/.agents/skills/.openspec-target", O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS
... timeout SIGTERM ... killed
```

Coverage gap: `test/integrations.rs:1478` covers only the rooted shared-skill install path; `:1417` covers only `openspec/config.yaml`. There is no `.openspec-target` FIFO test and no `update --dry-run` FIFO test, so the suite stays green while these paths hang.

## C2 — failed-tool output (passes the dispatch checklist)

Probe `.claude -> outside` and `.claude/skills -> outside`, `--tools claude` (engine `e034e6fe…` vs pinned oracle with `--scope project`):

| Signal | Engine | Oracle | Dispatch requirement |
|---|---|---|---|
| exit | 1 | 1 | pass |
| heading | `OpenSpec Setup Incomplete` | same | pass |
| failed line | one `Failed: Claude Code (could not link …: symlinked managed path …)` | one `Failed: Claude Code (Path is outside …)` | pass (`<reason>` present, deduped) |
| `Created:` | absent | absent | pass (failed tool excluded) |
| location | `6 skills in .agents/skills/` (no `also in`) | no location line | pass (failed tool excluded) |
| stderr | `- Setting up Claude Code…` then `✘ Setup failed for Claude Code` | `✖ Failed for Claude Code` + `✖ Error: OpenSpec setup failed for: Claude Code` | pass (`Setup failed` present) |
| outside dir | 0 entries; link kept | 0 entries; link kept | pass |

Residual (non-blocking for this dispatch): the engine still omits the oracle’s final `✖ Error: OpenSpec setup failed for: Claude Code` stderr line and uses `✘ Setup failed` instead of `✖ Failed`; the dispatch’s C2 wording does not require that byte-level parity, but I5-INIT-20 says “exact bytes captured per fixture”, so record it explicitly or align the wording.

## Required commands — actual results (on `2da9e08f…`, binary `e034e6fe…`)

Raw logs: `/tmp/opencode/verify-i5-04/{fmt,clippy,build,test,differential,validators,probes,probes2}.log`; fixtures under `/tmp/opencode/verify-i5-04/fixtures/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0, zero diagnostics) |
| `cargo test --locked --offline` | **pass — 467 passed, 0 failed** across 12 targets: main 197, cli 12, compat 28, completions 11, config_profile 7, integrations 112, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17 |
| `python3 test/differential.py /tmp/opencode/verify-i5-04/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL**; identity: oracle `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0`, engine `e034e6fe…` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `491 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified` |
| `git diff --check` | **pass** (rc 0; untracked I5 files are not inspected by this command) |

The 467-test total matches `run.json` G-IMPL; the two new integration tests (`init_reports_a_failed_tool_when_its_link_parent_is_symlinked`, `init_refuses_a_non_regular_shared_skill_without_hanging`) pass within the suite.

## Inherited receipts vs checks executed now

- **Inherited (not re-used as evidence):** `verification-i5-03.md` C1/C2; `review-i5-04.md` (written concurrently by another session) reaches the same C1r conclusion. I did not use either report as gate evidence.
- **Executed now:** fresh snapshot at dispatch; fmt/clippy/build/467 tests/differential/three validators/`git diff --check`; fresh isolated C1 and C2 fixtures against the frozen `e034e6fe…` binary; oracle comparison with `--scope project`; `strace` on the blocking marker open; source trace of the rootless detection and dry-run recorder seams; repeated snapshot/rebuild checks that exposed the drift.

## Residual gaps (this snapshot)

- **C1 (blocking):** `.openspec-target` FIFO hangs `init` (fresh and extend) via rootless `RealOps::default()` detection; shared-skill or marker FIFO hangs `update --dry-run` via `Recorder::read`. Add a metadata-only non-regular refusal to every read seam (or pass `RealOps::at(&project)` for detection) and regression tests for both.
- **C1 test gap:** no `.openspec-target` FIFO test; no `update --dry-run` FIFO test.
- **Marker `update`:** non-dry `update` on a marker FIFO returns rc 0 with `No configured tools found.` instead of a non-regular refusal (no hang/write; silent loss of configured tools).
- **C2 stderr bytes:** final aggregate `✖ Error: …` line still differs from the pinned oracle (non-blocking per dispatch wording).
- **Snapshot binding:** the worktree moved to `882c5465…` then `acc60563…` after the gate; current state unverified (see above).
- **Differential breadth:** real `init`/`update` mutations, FIFO refusals and dry-run failures are not compared, so the harness cannot see C1.
- **Pre-existing/non-blocking:** N3 half-marker completion instructions; N5 telemetry text probe-only; N6 capture-command provenance; R3 `view` brace caps; TOCTOU check-then-use guards; `legacy.rs`/`adapters.rs` empty-dir `remove_dir` outside the seam; Linux-only runtime, no `cargo audit`.

## PDSA summary

- **Plan:** read the five-pillar contract, `run.json` record 19 and the prior verification; recompute the snapshot; run the full required gate against a binary frozen from the packet snapshot; reproduce every dispatch FIFO/symlink case in isolated projects; compare the `.claude` failure block with the pinned oracle; re-check the snapshot after the gate.
- **Do:** built `e034e6fe…`; ran fmt, clippy, 467 cargo tests, 322/322 differential, three collection validators and `git diff --check`; built seven isolated FIFO/symlink fixtures plus controls; `strace`d the marker hang; rebuilt after the gate and re-snapshotted repeatedly.
- **Study:** C2 and the rooted shared-skill refusal are fixed; the rootless detection and dry-run recorder still open FIFOs and hang (rc 124), so C1 is not closed; the required commands all pass only because neither hanging path has a test; the worktree drifted through two new fingerprints after the gate, so the run is not bound to a frozen state.
- **Act:** report **changes required** with the two C1 read seams and the missing tests, and report the **gate-binding failure** with the observed drift sequence; hand re-freeze/re-dispatch to the orchestrator. No source/test/contract edits were made here.

## Lesson candidate (for the orchestrator, English)

- **Context:** final verification of a “frozen” factory snapshot that claimed to fix a FIFO managed-read hang.
- **Observation:** the non-regular guard was added to rooted `RealOps::read` only; `init` detection uses rootless `RealOps::default()` and `update --dry-run` uses `Recorder::read`, so a FIFO at `.agents/skills/.openspec-target` (init) or a shared `SKILL.md` (dry-run) still hung at rc 124 with a green 467-test suite. Separately, the implementer kept editing the same worktree (fingerprints `2da9e08f…` → `882c5465…` → `acc60563…`) after the gate, so the result could not be bound.
- **Cause confidence:** high — strace-confirmed blocking `openat`, source anchors `init.rs:151`, `detect.rs:23-31/111-165`, `plan.rs:213-239` and `:637-656`; repeated snapshot and rebuild hashes.
- **Correction/result:** none applied (read-only role); reported C1r and the gate-binding failure, with the exact missing regression fixtures and drift timeline.
- **Prevention:** when a guard is added to a trait method, enumerate every implementation and construction site (rooted, rootless/default and dry-run recorder) and assert the whole read path at the CLI boundary with the originally reported FIFO fixtures; require the snapshot to be re-checked after the final gate and treat any post-dispatch edit as a hard gate failure rather than a note.
- **Limits:** Linux only; the oracle also hangs on the FIFO fixtures, so C1 is engine hardening beyond oracle parity; no TOCTOU harness; current `acc60563…` state not verified.

## Return

- Invocation ID: `verify-i5-04`
- Verdict: **changes required / gate-binding failure** (on `2da9e08f…`: C2 pass; C1 still hangs; gate commands pass; worktree drifted after the gate and is unverified)
- Blocking: **C1** — `.openspec-target` FIFO hangs `init` (fresh and extend; rc 124) via rootless detection; shared-skill or marker FIFO hangs `update --dry-run` (rc 124) via `Recorder::read`
- Gate-binding: snapshot moved `2da9e08f…` → `882c5465…` → **`acc60563…`** (latest 11:00:00); HEAD unchanged `ea118a7a…`; current build `e90d187e…` ≠ gate binary `e034e6fe…`
- Snapshot verified: `2da9e08fb012cf0616c4ccb8650401517d9bfa9af2fd582a9fa0a83eb54129c2`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; binary `e034e6fe2b2310edff19210c7a481ac60185b7de53971c432aa2af111dd294dc`
- Written: this report only (`AGENTS.log` prompt append per repository instructions, excluded from the fingerprint)
