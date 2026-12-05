# Independent review — I5 `engine-extended-parity` (`review-i5-06`)

- Invocation: `review-i5-06`; run `engine-extended-parity`; agent `factory-reviewer`; host `black` (Linux); model `opencode-go/deepseek-v4.1-flash` (requested/observed); token/usage telemetry unavailable.
- Packet input snapshot: `fa02c31d154ab52ff92959f646fe9cdad23a8235eefb9f4c68ceef8073d5a84f`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- **The worktree changed during this review.** At receipt the fingerprint was `fa02c31d…` (packet value). At 11:44:43/11:44:52 `src/compat/integrations/init.rs` and `test/integrations.rs` were edited (the `saved_skills_scope`/`resolve_workflows` fix plus an init FIFO test), moving the source fingerprint to `be9abd60…`. At 11:49 `process.md`, `proof.md` and `pentapro/process/index.md` were edited (doc-only). At 11:54:04 an **unrelated untracked `openspec/` directory** (`config.yaml`, `changes/archive/.gitkeep`, `specs/.gitkeep`) appeared at the repo root, presumably from installing the new host `openspec-*` skills. The full fingerprint was **`b3f0e0a4dfe7f48494f1ba5a333f3ced4ef8cbf86badeaa1b88a155d4a6cac5a`** when last recomputed (11:54:31) and may move again with that unrelated installation. `run.json` still records `fa02c31d…`, so it is stale relative to the observed content. I authored none of these edits; this review is bound to the observed engine source as of 11:44 (unchanged since) and engine `533b0a3b…`.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (unchanged).
- Engine: rebuilt from the 11:44 source with `CARGO_TARGET_DIR=/tmp/opencode/review-i5-06-target cargo build --locked --offline`, SHA-256 **`533b0a3ba393e9327b9d56c7beec11b7b22e190d72e9d042e850e6503291fede`**. All re-check probes and the differential used this binary. (The packet-snapshot binary was `8ed4de2e…`; the source fix changed it.)
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.14.0`; Python `3.12.6`.
- Mode: read-only for source, tests, contract and Git index. This report and the mandatory `AGENTS.log` prompt append are the only project writes I made. No commit, stage, archive, publication or network action.
- Events: `review-i5-06` `dispatch_requested` and `dispatched` are present in `events.jsonl` with input snapshot `fa02c31d…`; only the orchestrator appends shared events.

## Verdict

**Changes required — `G2` and `G3` remain blocking for the stated confirmations.**

The dispatched `review-i5-05` C1s is fixed, and the mid-review edit fixed the global-config `init` hang (`G1`). What still fails the dispatch's own wording:

1. `update`'s Copilot project-config read is guarded and non-hanging — **pass**. `read_copilot_opt_in` uses `ops` (`update.rs:802-807`), `RealOps::read`/`Recorder::read` apply `guard_read_path` (`plan.rs:237-241`, `:166-188`, `:639-668`). Project `openspec/config.yaml` FIFO + `github-copilot`: `update` rc 0 (167 ms), `--force` rc 0, `--dry-run` rc 0 (159 ms); FIFO preserved.
2. `update` global-config reads use `read_regular_text` and do not hang — **pass** (`update.rs:595/623/643`; `update`/`--dry-run` rc 0 on a global `config.json` FIFO).
3. The mid-review fix makes `init` global-config reads use `read_regular_text` and not hang — **pass** (`init.rs:548/578`; default and `--scope project` now rc 0, 21/16 ms).
4. **`config list`/`config get` still hang** (rc 124) on a global `config.json` FIFO because `config_cmd.rs:58` calls `fs::read` directly (`G2`). This contradicts "global config reads use `read_regular_text`; no FIFO hang".
5. **`view` still hangs** (rc 124) on a project `openspec/config.yaml` FIFO because `root.rs:258` calls `fs::read` after an `.exists()` check (`G3`). This contradicts "no direct unguarded read of project config remains".
6. Suite and differential are intact on the 11:44 source: **472 passed / 0 failed**, **322 PASS / 0 FAIL**; fmt, clippy `-D warnings`, `git diff --check` pass. No existing test was weakened.

`G2`/`G3` are blocking under the confirmation text as written. If the developer scopes those confirmations to the `init`/`update` integration seams only, they become same-class residuals that must be documented; `G3` is still a real hang in a shipped I5 command. Adjacent residuals (`projects.json`, remaining direct init/pointer reads, misplaced doc comment) are listed below.

## Confirmation results (dispatch checklist)

| Requested confirmation | Result | Evidence |
|---|---|---|
| `update`/read of project config for Copilot uses guarded ops | **Pass** | `update.rs:717-728` passes `ops` into `read_copilot_opt_in`; `:802-807` uses `ops.exists`/`ops.read`; `plan.rs:237-241` and `:639-668` guard the read. FIFO probes: rc 0 / 167 ms, `--force` rc 0, `--dry-run` rc 0 / 159 ms; FIFO intact. |
| No direct unguarded read of project config remains | **Fail (broad reading)** | `view` hangs rc 124 via `root.rs:241-258` (`fs::read` after `.exists()`), reached from `view.rs:227` `root::resolve`; strace shows the blocked `openat`. Init's Copilot reads (`init.rs:1083-1091`, `:1093-1117`) and `pointer.rs:55-58` are still direct `fs` reads (preflight-protected). If scoped only to the `update` Copilot seam, it passes there. |
| Global config reads use `read_regular_text`; no FIFO hang | **Partial / Fail** | `update` passes (`update.rs:595/623/643`); `init` passes after the mid-review fix (`init.rs:548/578`, rc 0). `config list --json` / `config get` fail (`config_cmd.rs:58`; rc 124); strace-confirmed. |
| No new defect / weakened test; tests + differential intact | **Pass for suite/differential; minor new doc defect** | 472 passed / 0 failed (integrations 117); 322/322 differential; no `#[ignore]`/`should_panic`; prior C2/non-regular assertions present. `read_regular_text` still carries the wrong doc comment (`mod.rs:260`); the three FIFO tests have weak assertions (see Test-integrity). |
| Residuals documented and non-blocking | **Fail** | `G2`/`G3`/`R4` are not documented in the change or run artifacts and are blocking-level under the stated confirmations. |

## Findings

### G1 — Resolved during review (was blocking on the packet snapshot): `init` global-config FIFO

- On the packet snapshot (`fa02c31d…`) `init` hung (rc 124) on a FIFO at `<XDG_CONFIG_HOME>/openspec/config.json` via `init.rs:548` (`saved_skills_scope`) and `:578` (`resolve_workflows`), both `fs::read_to_string`; strace showed the blocked `openat`.
- On the observed 11:44 source both sites are now `super::read_regular_text` (`init.rs:548`, `:578`). Re-probed with engine `533b0a3b…`: default `init --tools agents` rc 0 (21 ms) and `init --scope project` rc 0 (16 ms), no hang. A regression test `init_does_not_hang_on_a_global_config_fifo` was added at `test/integrations.rs:1585`.
- **Disposition:** resolved on the observed content; the packet input snapshot and `run.json` do not contain it, so the orchestrator must re-bind the record to the new fingerprint.

### G2 — Blocking (P2): `config` subcommands still open a non-regular global config leaf

- **Severity:** P2; blocking for "global config reads use `read_regular_text`; no FIFO hang".
- **Anchor:** `src/compat/config_cmd.rs:56-58` `ConfigFile::load` → `fs::read(&path)` with only `NotFound` distinguished; no `metadata.is_file()` guard.
- **Trigger:** FIFO at `<XDG_CONFIG_HOME>/openspec/config.json`, then `pentapro compat openspec config list`, `config list --json`, or `config get featureFlags`.
- **Evidence (engine `533b0a3b…`):** `config list --json` and `config get featureFlags` return **rc 124** under `timeout 8`; `strace -f` ends at `openat(…/openspec/config.json, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`. `config path` is rc 0 (it does not read content), confirming the load seam.
- **Expected:** non-regular global config treated as unreadable/absent without blocking, matching `read_regular_text`.
- **Impact:** the new I5 `config` group hangs indefinitely on a FIFO at its own config file.
- **Correction direction:** guard `ConfigFile::load` with `metadata.is_file()` (or reuse `read_regular_text`) and add a FIFO regression test.

### G3 — Blocking for the confirmation as written (P2): `view` still directly opens a non-regular project config leaf

- **Severity:** P2; blocking for "no direct unguarded read of project config remains". If that confirmation is scoped only to the `update` Copilot seam, this is a same-class residual that must be documented.
- **Anchors:** `src/compat/root.rs:241-247` (`resolve_config_file_path` uses `.exists()`, true for a FIFO) → `:258` (`fs::read(&config_path)` with no `is_file` check) → `classify`/`find_qualifying_root`. Reached from `src/compat/view.rs:227` `root::resolve(...)` (and `src/compat.rs:299` base resolution).
- **Trigger:** initialize a project, replace `openspec/config.yaml` with a FIFO, run `pentapro compat openspec view`.
- **Evidence (engine `533b0a3b…`):** `view` returns **rc 124** under `timeout 8`; `strace -f` ends at `openat(…/openspec/config.yaml, O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS`. `store list` with the same FIFO is rc 0 (different resolver path).
- **Expected:** the non-regular managed leaf is refused or treated as absent before any content open.
- **Impact:** a FIFO at a managed project config hangs the new I5 `view` command. The read predates I5 in `root.rs`, but `view` exposes it; the change's negative-control requirement (`proof.md:86`) is not met for this path.
- **Correction direction:** add an `is_file()`/metadata guard in `resolve_config_file_path`/`read_store_pointer` (or route it through the guarded `Ops`/`read_regular_text`) and add a view/config-FIFO negative test.

## Residual findings (non-blocking)

### R4 — P3: non-dry `update` hangs on a FIFO at the global `projects.json`

- `mod.rs:357-366` `recorded_paths` checks `metadata.len() > MAX` (a FIFO reports 0) then calls `std::fs::read_to_string`, which blocks. `remember_project` (`mod.rs:400-424`) runs from `update.rs:99`.
- **Evidence (engine `533b0a3b…`):** with `<XDG_DATA_HOME>/openspec/projects.json` replaced by a FIFO after a normal init, `update` returns **rc 124** under `timeout 8`; `update --dry-run` rc 0. Not named in the dispatch (global data, not config) but the same unbounded-read class. Guard with `metadata.is_file()` and document or fix.

### R5 — P3: remaining direct project-config reads (preflight-protected)

- Init's Copilot path still uses `fs::read_to_string` (`init.rs:1083-1091` `config_text`, `:1093-1117` `persist_copilot_opt_in`), and `pointer.rs:55-58` `read_pointer` reads `openspec/config.yaml` directly. In `init` these are reached only after the `guard_managed` preflight (`init.rs:82-92`, `:813-837`), so a FIFO is refused there first (no hang observed). They remain unguarded at the read site (TOCTOU/future-call risk) and no test exercises them against a FIFO.

### R6 — P3: misplaced doc comment on the new helper

- `mod.rs:260` documents `read_regular_text` with "Convert a path to POSIX separators (deterministic output on every host)", which describes `to_posix` (`mod.rs:268`). The comment was displaced when the helper was inserted. Cosmetic, but a new documentation defect introduced by the fix.

### Observation

- Non-dry `update` on a global-config FIFO does not hang but **replaces the FIFO** with a regular JSON file (observed via `file -b` → `JSON text data`) through the profile-migration atomic write. Note it against `production.md:84` ("config … writes are preflighted") even though it is not a hang.

## Test-integrity review

- Full suite on the observed source: **472 passed, 0 failed** across 12 targets (197+12+28+11+7+**117**+32+23+7+11+10+17). `test/integrations.rs` is 117 tests (+3 over the prior 114); no `#[ignore]`, `should_panic`, or skipped tests. Previously cited negative assertions remain (`test/integrations.rs:1417` non-regular managed leaf, `:1435` C2 symlinked `.claude`). The file is untracked, so a full baseline diff remains unavailable.
- FIFO tests: `update_does_not_hang_on_a_config_fifo_with_copilot` (`:1541`), `update_does_not_hang_on_a_global_config_fifo` (`:1563`), `init_does_not_hang_on_a_global_config_fifo` (`:1585`). All discard the outcome (`let _ = …`): they prove the call returns (a hang stalls the test), but assert no exit code, plan shape, refusal or post-state. In the global-update test the first non-dry call migrates and replaces the FIFO, so the subsequent `--dry-run` call no longer runs against a FIFO.
- Coverage gaps (not weakened tests): no test for `config list`/`get` on a global-config FIFO, no `view` project-config FIFO test, no `projects.json` FIFO test, and no assertion of the expected rc/refusal in the three new tests. The differential still does not exercise FIFO failures.

## Checks actually run

All on the observed 11:44 source with engine `533b0a3b…`, unless noted.

| Check | Result |
|---|---|
| `CARGO_TARGET_DIR=/tmp/opencode/review-i5-06-target cargo build --locked --offline` (after the mid-review fix) | Pass; binary SHA-256 `533b0a3b…` |
| `cargo test --locked --offline` | **Pass — 472 passed, 0 failed** |
| `cargo fmt --all --check` | Pass |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Pass (no diagnostics) |
| `python3 test/differential.py <engine> /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **Pass — rc 0, 322 PASS / 0 FAIL** |
| `git diff --check` | Pass |
| Snapshot recheck | `fa02c31d…` at receipt → `be9abd60…` after the 11:44 source edit → `b3f0e0a4…` after the 11:49 doc edits and the 11:54 unrelated `openspec/` addition; HEAD `ea118a7a…` unchanged |

Probes (isolated `/tmp/opencode/review-i5-06*`, `env -i`, isolated `HOME`/XDG, `CI=1`, `LC_ALL=C`, `timeout 8`, engine `533b0a3b…`):

| Probe | Result |
|---|---|
| Project `openspec/config.yaml` FIFO + `github-copilot`, `update` / `--force` / `--dry-run` | **Pass** — rc 0 (167/197/159 ms); FIFO preserved |
| Global `config.json` FIFO, `update` / `update --dry-run` | **Pass** — rc 0; dry-run plans `add ~/.config/openspec/config.json`, FIFO preserved |
| Global `config.json` FIFO, fresh `init --tools agents` / `init --scope project` | **Pass (after mid-review fix)** — rc 0 (21/16 ms) |
| Global `config.json` FIFO, `config list --json` / `config get featureFlags` | **Fail — rc 124** (G2) |
| Project `openspec/config.yaml` FIFO, `view` | **Fail — rc 124** (G3) |
| `<XDG_DATA_HOME>/openspec/projects.json` FIFO, `update` | **Fail — rc 124** (R4); `--dry-run` rc 0 |
| strace for the failing cases | blocked `openat(..., O_RDONLY|O_CLOEXEC) = ? ERESTARTSYS` at the named config leaf |

Not run: Windows/macOS runtime, real-TTY color/rendering, `cargo audit` (not installed), a concurrent-swap TOCTOU harness, oracle FIFO behavior.

## Snapshot/process note

- The packet snapshot `fa02c31d…` became stale during this review: `init.rs`/`test/integrations.rs` changed at 11:44 (source fingerprint `be9abd60…`), three docs changed at 11:49, and an unrelated untracked `openspec/` directory appeared at 11:54 (full fingerprint `b3f0e0a4…` when last recomputed). HEAD stayed `ea118a7a…`. `run.json` v21 still records `fa02c31d…`, so it needs re-binding by the orchestrator; I did not modify it. The engine source has been unchanged since 11:44:52, so the behavioral review is bound to that content and binary `533b0a3b…`.
- I re-read the changed source, rebuilt (`533b0a3b…`), and re-ran the full gate and probes on the new content. The 11:49 doc edits and the 11:54 `openspec/` addition are unrelated to engine behavior; the behavioral checks reflect the 11:44 engine source.
- I made no source, test, contract or index edit. The worktree changes above were authored by another session; this review only wrote this report and appended the mandatory `AGENTS.log` prompt (both excluded from the factory fingerprint).

## PDSA summary

- **Plan:** read `review-i5-05`, `verification-i5-05`/`verification-i5-06`, `run.json` and the changed integration files; verify the `Ops`/`guard_read_path` seam and every global/project config read; build from the frozen snapshot; run the gate; probe C1s, the global-config fixture and adjacent config readers.
- **Do:** the packet-snapshot probes confirmed C1s fixed and exposed `G1` (init global FIFO rc 124). Mid-review, `init.rs`/`test/integrations.rs` changed; I re-read, rebuilt `533b0a3b…`, re-probed (init now rc 0; `config list` and `view` still rc 124), and re-ran the full gate: 472 tests, fmt, clippy, 322/322 differential, `git diff --check`.
- **Study:** the update seam and the (updated) init seam correctly use the guarded reader. The remaining hangs are in `config_cmd.rs:58` and the `root.rs` resolver reached by `view`; the suite is green because no test covers them. The worktree changed under the review, so the packet snapshot and run record are stale.
- **Act:** report **changes required** for `G2`/`G3` with exact triggers and anchors, note `G1` resolved on the observed content, and flag the mid-review snapshot movement for the orchestrator; list `R4`–`R6` as non-blocking residuals. No source/test/contract edit was made here (read-only role).

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only review of an I5 fix that added guarded global/project config reads after FIFO hangs, during which the implementation changed underneath the review.
- **Observation:** the update and (after a concurrent fix) init global-config reads stopped hanging, but the new `config` command (`config_cmd.rs:58`) and the `view` command's root resolver (`root.rs:258`) still open config leaves with plain `fs::read`, hanging on a FIFO; the suite stayed green because no test covers those commands.
- **Cause/confidence:** high — strace-confirmed blocked `openat`; rc 124 probes; anchors `config_cmd.rs:58`, `root.rs:258`, reached from `view.rs:227`.
- **Correction/result:** none applied (review role); reported `G2`/`G3` and re-verified `G1` fixed after the mid-review edit.
- **Prevention:** enumerate every command that reads the same file class (not just the edited helper), add one negative non-regular test per command, and freeze the worktree before a final review; a review should not race implementation edits, because the packet fingerprint and run record become stale.
- **Limits:** Linux only; no TOCTOU harness; the worktree was concurrently modified (including an unrelated `openspec/` addition at 11:54), so the review is bound to the observed engine source as of 11:44 and engine `533b0a3b…`, not the packet `fa02c31d…`.

## Return

- Invocation ID: **`review-i5-06`**
- Verdict: **changes required** — `G2`: `config list`/`config get` hang (rc 124) on a FIFO global `config.json` (`config_cmd.rs:58`); `G3`: `view` hangs (rc 124) on a FIFO project `openspec/config.yaml` (`root.rs:258`, `view.rs:227`). The C1s update fix and the mid-review `G1` init fix both pass; 472 tests and 322/322 differential pass.
- Snapshot: packet input `fa02c31d…` (stale); observed engine source `be9abd60…` (unchanged since 11:44:52); observed full fingerprint when last recomputed **`b3f0e0a4dfe7f48494f1ba5a333f3ced4ef8cbf86badeaa1b88a155d4a6cac5a`** (moving with the unrelated 11:54 `openspec/` addition); HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`; engine `533b0a3ba393e9327b9d56c7beec11b7b22e190d72e9d042e850e6503291fede`.
- Checks: 472 cargo tests; 322/322 differential; fmt, clippy, `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` prompt append).
