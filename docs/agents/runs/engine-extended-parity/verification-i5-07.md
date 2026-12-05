# Verification — I5 `engine-extended-parity` (`verify-i5-07`)

- Invocation: `verify-i5-07`; run `engine-extended-parity`; task `verify-i5-07`; role `factory_verifier`; packet record version 22.
- Packet input snapshot: `bd9f000c541091eee0a2ba809abc909667438a0f8fbc82163bbd755657044b41`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Receipt snapshot: **`bd9f000c…`** / HEAD **`ea118a7a…`** (recomputed at receipt with `PYTHONDONTWRITEBYTECODE=1 python3 skills/software-factory/scripts/run_state.py snapshot --project .`; 34 worktree entries).
- Frozen engine: `/tmp/opencode/verify-i5-07/pentapro` (byte-identical copy of `bd9f000c…`, re-verified with the same helper), built once with `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-07/target cargo build --locked --offline` (rc 0, 1 m 01 s), SHA-256 **`afa4055e33e102ecabb54c58fe5204a1374ebf004a8880e5beb821effdc31a9f`**. Every probe and the differential used this binary.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean), `bin/openspec.js` SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, Node `v26.14.0`.
- Environment: Linux host; `rustc`/`cargo 1.100.1`, Python `3.12.6`, GNU `timeout` `/usr/bin/timeout`, `strace` `/usr/bin/strace`.
- Model/host metadata: requested/observed `opencode-go/deepseek-v4.1-flash` (agent `factory-verifier`, host `opencode`). Token/usage telemetry unavailable; not observed.
- Mode: read-only for source, tests and contract; no commit, stage, archive, publication or network action. Writes: this report and the mandatory root `AGENTS.log` prompt append only (both excluded from the factory fingerprint).

## Verdict

**Gate-binding failure — the requested snapshot was superseded mid-verification.** Every requested content check and the full gate **pass on `bd9f000c…` + engine `afa4055e…`**, but the repository did not stay at the packet fingerprint: while this invocation ran, a concurrent orchestrator change modified the tracked file `src/compat/root.rs` at **11:56:33 -0300** (+6/−2, `is_regular_file` guard for `openspec/config.yaml`/`.yml`), moving the source fingerprint to **`d2b8b407…`**. The orchestrator then dispatched `verify-i5-08`/`review-i5-08` against `d2b8b407…` at 12:02:29. Snapshot before (`bd9f000c…`) ≠ snapshot after (`d2b8b407…`), so per the packet this is reported as gate-binding failure, not a pass receipt. The executed evidence remains valid for the exact artifact tested (`bd9f000c…`/`afa4055e…`) and should be reused or superseded at the orchestrator's discretion; it must not be re-stamped onto `d2b8b407…`.

| Requested confirmation | Result on `bd9f000c…` / `afa4055e…` |
|---|---|
| Fresh `init` with global `$XDG_CONFIG_HOME/openspec/config.json` FIFO — no hang | **Pass** — rc 0, 17 ms; FIFO left as FIFO (never opened) |
| Extend `init` with global config FIFO — no hang | **Pass** — rc 0, 37 ms; bounded migration replaces FIFO with valid regular JSON |
| `init … --scope project` with global config FIFO — no hang | **Pass** — rc 0, 15 ms; FIFO untouched |
| `init … --profile core` with global config FIFO — no hang | **Pass** — rc 0, 15 ms; FIFO untouched |
| Both `--scope project --profile core` with global config FIFO | **Pass** — rc 0, 18 ms; FIFO untouched |
| `update` with global config FIFO — no hang | **Pass** — rc 0, 144 ms; bounded migration replaces FIFO with valid JSON |
| `update --dry-run` with global config FIFO — no hang | **Pass** — rc 0, 207 ms; FIFO untouched |
| Project marker FIFO (`init`, fresh + extend) | **Pass** — rc 1, named `non-regular managed path`, 21/24 ms |
| Shared-skill FIFO (`update --dry-run` / fresh `init`) | **Pass** — rc 0 plan (99 ms) / rc 1 named refusal (15 ms) |
| Project `openspec/config.yaml` FIFO with `github-copilot` (`update`, `--dry-run`) | **Pass** — rc 0, 153/159 ms; FIFO untouched |
| Symlinked `.claude` and `.claude/skills` | **Pass** — rc 1, coherent `OpenSpec Setup Incomplete`; no outside write |
| Normal idempotent `init` / re-`init` / `update --force` / `update --dry-run` | **Pass** — rc 0 across the sequence |
| Full gate (fmt, clippy, 472 tests, 322 differential, validators, `git diff --check`) | **Pass on the frozen copy** |
| Snapshot before/after identical (gate binding) | **Fail** — `bd9f000c…` → `d2b8b407…` (concurrent `root.rs` change); see below |

## Global config FIFO — the `verification-i5-06` blocking gap is fixed

Probes used `timeout 10`, `env -i`, per-probe isolated `HOME`/`XDG_CONFIG_HOME`/`XDG_DATA_HOME`, `CI=1`, `LC_ALL=C`, `TERM=dumb`, stdin `/dev/null`, and a FIFO re-created immediately before each run (`mkfifo "$XDG_CONFIG_HOME/openspec/config.json"`; parent directory created).

| Probe | rc / elapsed | FIFO after | Output excerpt |
|---|---|---|---|
| fresh `init --tools agents --no-animation` | **rc 0**, 17 ms | `fifo (named pipe)` | `Setting up Other / Universal …` / `Setup complete` / `Creating OpenSpec structure…` |
| fresh + `--scope project` | **rc 0**, 15 ms | FIFO | same success shape |
| fresh + `--profile core` | **rc 0**, 15 ms | FIFO | same success shape |
| fresh + `--scope project --profile core` | **rc 0**, 18 ms | FIFO | same success shape |
| extend `init --tools agents` (project already initialised, then FIFO) | **rc 0**, 37 ms | regular file, valid JSON | `Refreshed`-shape setup, no hang |
| `update` | **rc 0**, 144 ms | regular file, valid JSON | `✓ All 1 tool(s) up to date (v2.2.0)` |
| `update --dry-run` | **rc 0**, 207 ms | FIFO | `1 file(s) would change:` / `add  ~/.config/openspec/config.json` |

The read seam is now guarded at both former hang sites:

- `saved_skills_scope` — `src/compat/integrations/init.rs:546-553`; `read_regular_text` at **line 548** (no direct `fs::read_to_string`).
- `resolve_workflows` — `src/compat/integrations/init.rs:568-602`; `read_regular_text` at **line 578**.
- Helper — `src/compat/integrations/mod.rs:261-266` (`fs::metadata(...).filter(is_file)` before reading).

`strace -f -e trace=openat` on fresh `init` with the FIFO produced **0** `openat` mentions of `config.json`; only `stat`-class probing reaches the path, the pipe is never opened, and the FIFO survives the run. This is stronger than “did not hang”: the guarded read never touches it.

Read semantics still work through the new helper (so the guard is not a blanket refusal):

- With a readable regular global config `{"skillsScope":"global"}`, `init` returns rc 1 with `Global skill scope is not supported by this engine` + fix line — the saved scope was parsed.
- With `{"profile":"custom","workflows":["explore"]}`, `init` installs exactly one skill (`.agents/skills/openspec-explore`) and reports 11 further workflows available — the saved profile/workflow list was parsed.
- Extend `init` and non-dry `update` replace the FIFO via the existing same-directory temp + `rename` migration, producing a valid regular config (`featureFlags`, `profile: core`, six workflows); this is the same bounded global write observed in `verification-i5-06`, not a pipe open.

## Regression probes (previously fixed behaviour)

All under `timeout 10` with the same isolation:

| Probe | rc / elapsed | Result |
|---|---|---|
| FIFO `.agents/skills/.openspec-target`, fresh `init --tools agents` | rc 1, 21 ms | `✖ Error: …/.openspec-target: non-regular managed path: …` |
| FIFO `.agents/skills/.openspec-target`, extend `init --tools claude` | rc 1, 24 ms | same named refusal |
| FIFO `.agents/skills/openspec-propose/SKILL.md`, `update --dry-run` | rc 0, 99 ms | `2 file(s) would change:` (add skill + add config); no hang |
| FIFO `.agents/skills/openspec-propose/SKILL.md`, fresh `init --tools agents` | rc 1, 15 ms | named `non-regular managed path` |
| Project `openspec/config.yaml` FIFO with `github-copilot`, `update` | rc 0, 153 ms | `✓ All 1 tool(s) up to date (v2.2.0)`; FIFO still `fifo` |
| same, `update --dry-run` | rc 0, 159 ms | `No changes: skills are up to date.`; FIFO untouched |
| `.claude` symlinked outside, `init --tools claude` | rc 1, 125 ms | `✘ Setup failed for Claude Code`; `OpenSpec Setup Incomplete`; `Failed: Claude Code (could not link …: symlinked managed path: …/.claude)`; `6 skills in .agents/skills/`; `Config: openspec/config.yaml (exists)`; outside dir 0 entries |
| `.claude/skills` symlinked outside, `init --tools claude` | rc 1, 129 ms | same coherent shape naming `…/.claude/skills`; outside dir 0 entries |
| normal `init` → re-`init` → `update --force` → `update --dry-run` | 0 / 0 / 0 / 0 | `Created:` → `Refreshed:` → `Updated:` → `No changes: skills are up to date.` |

## Full gate — actual results (frozen copy of `bd9f000c…`, engine `afa4055e…`)

Raw logs: `/tmp/opencode/verify-i5-07/logs/`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` (frozen copy) | **pass** (rc 0) |
| `CARGO_TARGET_DIR=/tmp/opencode/verify-i5-07/target cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0; zero diagnostics; 16.3 s) |
| `CARGO_TARGET_DIR=… cargo test --locked --offline` | **pass — 472 passed, 0 failed, 0 ignored** (main 197, cli 12, compat 28, completions 11, config_profile 7, integrations 117, store_mutate 32, store_setup 23, version 7, view 11, workset_open 10, worksets 17) |
| `python3 test/differential.py …/target/debug/pentapro …/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL / 24 NORMALIZE**; identity `upstream_commit=f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0`, engine `afa4055e…` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `497 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified in docs/script-inventory-manifest.json` |
| `git diff --check` | **pass** (rc 0; executed in the live repo at 12:00, after the concurrent `root.rs` edit — see binding note) |

The 472 total matches `run.json` G-IMPL and is +1 over `verification-i5-06`'s 471; the `integrations` target moved 116 → 117. The added test is `init_does_not_hang_on_a_global_config_fifo` (`test/integrations.rs:1585`), which creates a global config FIFO and runs the default fresh `init` (the exact path that hung in 06). No test is skipped or ignored. Test coverage note: the new unit test exercises the default fresh path (both guarded reads are reached); the extend/migration path and explicit `--scope`/`--profile` variants are covered only by the CLI probes above, not by a unit test.

## Snapshot integrity (gate binding) — failure

| Point | Fingerprint / HEAD |
|---|---|
| Receipt (11:49) | `bd9f000c…` / `ea118a7a…` (34 entries) |
| Frozen copy built and probed (11:50–11:52) | copy verified `bd9f000c…`; repo re-checked `bd9f000c…` (34) |
| Concurrent tracked change `src/compat/root.rs` (mtime **11:56:33**) | new content, `+6/−2` |
| After validators (12:00) | `525efe7a…` (36 entries; also contained an engine-generated `openspec/`) |
| After cleanup and re-check (12:01, stable over 6 s) | **`d2b8b407…`** / `ea118a7a…` (35 entries) |
| Orchestrator dispatch `verify-i5-08`/`review-i5-08` (12:02:29) | input snapshot **`d2b8b407…`** |

- **Cause:** a concurrent owner (orchestrator change for the `config/view/projects.json` FIFO guards) edited the tracked `src/compat/root.rs` while this invocation was running. HEAD did not move (`ea118a7a…`), so the drift is uncommitted working-tree content.
- **Consequence:** the packet's “snapshot before/after must match” condition is not met. This report must not be used as a passing `G-VERIFY` receipt for `bd9f000c…`, and its results must not be re-stamped onto `d2b8b407…`.
- **Restoration:** during the same window, concurrent/earlier engine probes had created an untracked `openspec/` tree and ignored `.agents/skills/openspec-*` files in the repository root. I removed only those engine-generated artifacts (no tracked file, no user work) and verified `.agents/` is byte-identical to the frozen copy again. The new `src/compat/root.rs` change was preserved untouched. The resulting tree is exactly `d2b8b407…`, matching the orchestrator's 08 input fingerprint.

## Inherited receipts vs checks executed now

- **Inherited (not reused as evidence):** `verification-i5-06.md` and earlier reports; their FIFO conclusions were re-probed here on the new binary rather than trusted.
- **Executed now:** snapshot receipt and copy identity; one frozen build (`afa4055e…`); seven global-config FIFO CLI probes; `strace` no-open evidence; two saved-config semantic probes; five regression FIFO/symlink probes; four idempotence probes; fmt, clippy, 472 tests, 322/322 differential, three collection validators, `git diff --check`; source trace of the guarded reads and the new test; post-run fingerprint comparison that detected the concurrent drift.

## Residual gaps (this snapshot)

- **Blocking for this receipt:** gate binding failed — `bd9f000c…` is no longer the working-tree snapshot (`d2b8b407…` since 11:56:33); the orchestrator already dispatched 08.
- **Coverage:** the new `init`-global-FIFO unit test covers the default fresh path only; extend/migration and explicit `--scope`/`--profile` FIFO variants are probe-only. Windows/macOS runtime, real-TTY rendering and `cargo audit` were not run.
- **Non-blocking, pre-existing:** dry-run plans render an absolute path outside `HOME` as `~/.config/...` in one probe and absolute elsewhere (unchanged); marker FIFO under non-dry `update` was not re-probed this round; `read_regular_text` is metadata-then-open (a theoretical TOCTOU window, not a hang); the differential does not exercise FIFO failures, so a green differential cannot detect this class.
- **Environment:** a concurrent factory role also used the repository root for probe side effects (`openspec/`, ignored skills) during this window; only its engine-generated untracked output was cleaned, and no tracked change was reverted.

## PDSA summary

- **Plan:** confirm the `bd9f000c…` fingerprint and copy it; build one frozen binary; re-run the global-config FIFO matrix (fresh, extend, `--scope`, `--profile`, update, dry-run, both flags), the previously fixed marker/shared-skill/project-config/symlink cases and idempotence under `timeout 10`; run the full gate; require snapshot before = after.
- **Do:** built `afa4055e…`; all FIFO/symlink/idempotence/semantic probes passed; `strace` showed zero `openat` of the global config; fmt/clippy/472 tests/322 differential/validators/`git diff --check` passed. Detected a tracked `root.rs` edit and a fingerprint move to `d2b8b407…` mid-run, then the 08 dispatch.
- **Study:** the 06 blocking gap is genuinely fixed (both init reads now guarded; default fresh init no longer opens the FIFO), and the earlier regressions remain green. However, the freeze did not hold: the orchestrator changed source while the verification ran, so this receipt cannot be bound to the requested snapshot. A first probe-harness error (missing per-probe working directory) wrote project files into the repository root; it was detected by fingerprint drift and fully reverted before the valid probe matrix ran.
- **Act:** report gate-binding failure with the passing content evidence for `bd9f000c…`/`afa4055e…`, preserve the orchestrator's `root.rs` change, and leave the tree at `d2b8b407…` for the already-dispatched 08. No source/test/contract edits by this role.

## Lesson candidate (for the orchestrator, English)

- **Context:** final verification of a FIFO-hardening change while the orchestrator kept working in the same worktree.
- **Observation:** all requested probes and the gate passed on the frozen binary, but a tracked `src/compat/root.rs` edit landed at 11:56:33, so the snapshot moved from `bd9f000c…` to `d2b8b407…` and the receipt could not be bound; the orchestrator had already dispatched 08 against the new fingerprint.
- **Cause/confidence:** high — fingerprint recomputation plus file mtime and dispatch events prove a concurrent tracked change, not probe-induced drift.
- **Correction/result:** reported gate-binding failure instead of a pass; preserved the new source change; restored only engine-generated untracked probe output.
- **Prevention:** freeze the worktree for the whole verify window (or run each verifier against an immutable copy with an explicit “no edits until both return” gate already recorded in `next_action`), and have probe harnesses `cd` into an isolated temp project before invoking the CLI; a repo-root invocation can silently create untracked `openspec/`/`.agents` output that changes the fingerprint.
- **Limits:** Linux only; the concurrent edit was legitimate follow-up work, so this is a process/binding lesson, not a product defect.

## Return

- Invocation ID: **`verify-i5-07`**
- Verdict: **gate-binding failure (snapshot superseded)** — all requested probes and the full gate pass on `bd9f000c…` / engine `afa4055e…`, but the tracked `src/compat/root.rs` changed at 11:56:33, moving the snapshot to `d2b8b407…`; `verify-i5-08`/`review-i5-08` were dispatched against it.
- Snapshot: before `bd9f000c541091eee0a2ba809abc909667438a0f8fbc82163bbd755657044b41`; after **`d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`**; HEAD unchanged `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append, excluded from the fingerprint).
