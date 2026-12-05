# Independent review — I5 `engine-extended-parity` (`review-i5-07`)

- Invocation: `review-i5-07`; run `engine-extended-parity`; agent `factory-reviewer`; provider/model `opencode-go/deepseek-v4.1-flash` (requested/observed); host `black`; token/usage telemetry unavailable.
- Packet input snapshot: `bd9f000c541091eee0a2ba809abc909667438a0f8fbc82163bbd755657044b41`; packet HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Receipt snapshot: **`bd9f000c…`**, recomputed at receipt (HEAD `ea118a7a…`, 34 worktree entries); matches `run.json` record version 22.
- Post-packet snapshot observed mid-review: **`d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`** (HEAD unchanged). A concurrent orchestrator edit moved the tree at 11:56:33; `verify-i5-08`/`review-i5-08` were dispatched against this fingerprint at 12:02:29 (see `verification-i5-07.md`).
- Engines tested (both built `--locked --offline` from this worktree):
  - packet `bd9f000c…`: SHA-256 **`533b0a3ba393e9327b9d56c7beec11b7b22e190d72e9d042e850e6503291fede`**;
  - post-packet `d2b8b407…`: SHA-256 **`6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953`**.
  - The verifier's independent `bd9f000c…` build was `afa4055e…` (built from a copy path); different debug-path strings, same source content.
- Oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean); `bin/openspec.js` `ca136f0e…`; Node `v26.14.0`; Python `3.12.6`; rustc/cargo `1.100.1`.
- Mode: read-only for source, tests, contract and Git index. Project writes: this report and the mandatory `AGENTS.log` prompt append only. No commit, stage, archive, publication or network action.
- Events: `review-i5-07` `dispatch_requested`/`dispatched` are present in `events.jsonl` with input snapshot `bd9f000c…`; only the orchestrator writes shared events.

## Verdict

**Changes required for the dispatched snapshot `bd9f000c…` — the init/update global-config guard passes, but the carried-forward `config`/`view`/`projects.json` FIFO hangs from `review-i5-06` remain on that snapshot (rc 124), so the "residuals documented/non-blocking" and final-review confirmations are not met.**

Two independent facts must be kept apart:

1. **Packet scope (`bd9f000c…`) — pass.** `saved_skills_scope` and `resolve_workflows` now use `read_regular_text`; no unguarded global-config read remains in `init`/`update`; global-config FIFOs no longer hang fresh/extend `init`, `init --scope project`, `init --profile core`, `update` or `update --dry-run`; the project FIFO/symlink regressions and idempotence still pass; 472 tests and 322/322 differential are intact.
2. **Final-review scope — fail on `bd9f000c…`.** The prior review's `G2` (`config list`/`list --json`/`get` hang on a global-config FIFO), `G3` (`view` hangs on a project `openspec/config.yaml` FIFO) and residual `R4` (`projects.json` FIFO hangs non-dry `update`) are **still reproducible at `bd9f000c…`** (rc 124, FIFO preserved), and are not documented as accepted residuals in the change or run artifacts.
3. **Post-packet observation (`d2b8b407…`) — appears clean, not certified here.** The concurrent edit adds metadata guards for exactly `G2`/`G3`/`R4` plus three additive tests; my probes and a full gate on `d2b8b407…` pass (475 tests, 322/322 differential). This belongs to `review-i5-08`, which was already dispatched; it must be certified on its own fingerprint.

## Confirmation results (dispatch checklist)

| Requested confirmation | `bd9f000c…` result | Evidence |
|---|---|---|
| `saved_skills_scope` / `resolve_workflows` use `read_regular_text` | **Pass** | `init.rs:546-553` (`read_regular_text` at `:548`), `:568-602` (`read_regular_text` at `:578`); helper `mod.rs:261-266`. |
| No unguarded global-config read remains in `init`/`update` | **Pass** | `init.rs:1233-1236`, `:1271`; `update.rs:595`, `:623`, `:643`; grep of `global_config_path` call sites. `init.rs:1086` reads the *project* `openspec/config.yaml`, not global config (preflight-protected residual R5). |
| Global-config FIFO does not hang `init`/`update`/dry-run | **Pass** | CLI probes below: fresh/`--scope`/`--profile`/extend `init` and `update`/`--dry-run` all rc 0; fresh/`--scope`/`--profile` never open the FIFO. |
| Project FIFO/symlink cases still pass | **Pass** | marker FIFO init rc 1 named refusal; shared-skill dry-run rc 0; project `config.yaml` FIFO + `github-copilot` update/dry rc 0, FIFO preserved; symlinked `.claude` rc 1 coherent `OpenSpec Setup Incomplete`, 0 outside writes; idempotent init/re-init/update/force/dry rc 0. |
| No new defect / weakened test | **Pass for the packet diff** | Only `init.rs` + `test/integrations.rs` changed vs `fa02c31d…`; suite 471→472 (integrations 116→117), additive; no `#[ignore]`/`should_panic`; prior FIFO/C2 assertions present. |
| 472 tests + differential intact | **Pass** | 472 passed / 0 failed; 322 PASS / 0 FAIL / 24 NORMALIZE. |
| Residuals documented / non-blocking | **Fail** | `G2`/`G3`/`R4` remain reproducible and are not recorded as accepted residuals; they are blocking hangs, not documented non-blocking gaps. |

## Findings (packet snapshot `bd9f000c…`)

### F1 — Blocking (P2, process): the dispatched snapshot was superseded mid-review

- **Anchors:** `src/compat/root.rs` mtime **11:56:33 -0300**; `config_cmd.rs`, `integrations/mod.rs`, `integrations/pointer.rs`, `integrations/init.rs` 11:56:33; `test/config_profile.rs` 11:56:46; `test/view.rs` 11:56:56; `test/integrations.rs` 11:57:18.
- **Trigger:** long-running read-only review while the orchestrator edits the same worktree.
- **Evidence:** receipt/`run.json` v22 `bd9f000c…`; recomputation after probes/validators `d2b8b407…`; HEAD never moved (`ea118a7a…`). The verifier independently recorded the same drift and the 08 dispatch at 12:02:29.
- **Impact:** the 07 receipt cannot be bound to `bd9f000c…` as the final snapshot; results for source after the edit belong to the 08 fingerprint.
- **Direction:** freeze the worktree (or use an immutable copy) for the whole verify/review window; re-dispatch against `d2b8b407…` (already done as 08).

### F2 — Blocking at `bd9f000c…` (P2): `config list`/`get` hang on a global-config FIFO

- **Anchors:** `src/compat/config_cmd.rs:56-58` (bid at receipt) — `ConfigFile::load` calls `fs::read(&path)` with only `NotFound` distinguished; no regular-file guard.
- **Trigger:** `<XDG_CONFIG_HOME>/openspec/config.json` is a FIFO, then `pentapro compat openspec config list`, `config list --json` or `config get featureFlags`.
- **Evidence:** all three return **rc 124** under `timeout 10`, empty stdout/stderr, FIFO preserved (engine `533b0a3b…`). Control: the same commands on a regular config return rc 0.
- **Expected:** non-regular config treated as unreadable/absent without blocking, matching `read_regular_text`.
- **Impact:** the new `config` command group hangs indefinitely on the file it owns.
- **Direction:** guard `ConfigFile::load` with `metadata.is_file()` and add a FIFO regression test.
- **Post-packet status:** **appears fixed** on `d2b8b407…` (guarded load; `test/config_profile.rs:319`; rc 0 in my probe). Not certified for 07.

### F3 — Blocking at `bd9f000c…` (P2): `view` hangs on a project `config.yaml` FIFO

- **Anchors:** `src/compat/root.rs:241-247` (`resolve_config_file_path` uses `.exists()`, true for a FIFO) → `:258` (`fs::read(&config_path)` with no `is_file` check); reached from `view.rs` `root::resolve`.
- **Trigger:** project `openspec/config.yaml` replaced by a FIFO, then `pentapro compat openspec view`.
- **Evidence:** **rc 124** under `timeout 10`, empty output, FIFO preserved; control (regular config) renders `OpenSpec Dashboard` rc 0.
- **Expected:** non-regular managed leaf refused or treated as absent before any content open; contradicts `proof.md:86` negative-control intent for new `view`.
- **Direction:** add an `is_file()`/metadata guard in the root resolver and a view-config-FIFO negative test.
- **Post-packet status:** **appears fixed** on `d2b8b407…` (`is_regular_file` guard; `test/view.rs:515`; my FIFO probe renders the dashboard rc 0). Not certified for 07.

### F4 — Residual at `bd9f000c…` (P3): non-dry `update` hangs on a `projects.json` FIFO

- **Anchor:** `src/compat/integrations/mod.rs:357-366` — `recorded_paths` checks `metadata.len()` (a FIFO reports 0) then `std::fs::read_to_string`, which blocks; `remember_project` runs from `update.rs`.
- **Evidence:** `<XDG_DATA_HOME>/openspec/projects.json` FIFO → non-dry `update` **rc 124**; `--dry-run` rc 0. Same class as F2/F3, not the global *config* leaf.
- **Post-packet status:** **appears fixed** on `d2b8b407…` (`recorded_paths` now uses `read_regular_text`; `test/integrations.rs:1602`; my probe rc 0). Not certified for 07.

## Post-packet observation (`d2b8b407…`, not a 07 receipt)

The concurrent edit adds exactly the carried-forward guards and additive tests:

| Item | Anchor on `d2b8b407…` | Probe |
|---|---|---|
| `config` FIFO guard | `config_cmd.rs:56-66` metadata guard; `test/config_profile.rs:319` | `config list` / `list --json` / `get featureFlags` rc 0 |
| `view` FIFO guard | `root.rs:241-253` `is_regular_file`; `test/view.rs:515` | `view` with FIFO rc 0 (dashboard), FIFO preserved |
| `projects.json` guard | `mod.rs:357-366` `read_regular_text`; `test/integrations.rs:1602` | `update` with FIFO rc 0 |
| init/update global FIFO | unchanged from `bd9f000c…` | fresh/scope/profile/extend `init`, `update`, `--dry-run` rc 0 |

Gate on `d2b8b407…` / engine `6b597011…`: **475 passed / 0 failed** (197+12+28+11+8+118+32+23+7+12+10+17), 322/322 differential (24 normalize), fmt, clippy `-D warnings`, collection validators and `git diff --check` all pass. This is strong evidence that 08 should pass, but the 07 verdict cannot absorb it: `run.json` still points at `bd9f000c…`, and gate evidence must be bound to the fingerprint actually reviewed.

## Test-integrity review

- `bd9f000c…`: **472 passed / 0 failed / 0 ignored** across 12 targets (197, 12, 28, 11, 7, 117, 32, 23, 7, 11, 10, 17). `integrations` is 117 = prior 116 + the new `init_does_not_hang_on_a_global_config_fifo` (`test/integrations.rs:1585`).
- `d2b8b407…`: **475 passed**; `config_profile` 7→8 (`config_commands_do_not_hang_on_a_global_config_fifo`), `integrations` 117→118 (`update_does_not_hang_on_a_projects_json_fifo`), `view` 11→12 (`view_does_not_hang_on_a_config_fifo`). Fully additive; all counts reconcile with the prior snapshot.
- No `#[ignore]`, `should_panic`, skipped or removed tests. The earlier C2/marker/shared-skill assertions (`test/integrations.rs:1417`, `:1478`, `:1499`) remain.
- Strength note: the `init`/`projects.json` no-hang tests discard the outcome (`let _ = …`) and assert only that the call returns; the config/view tests assert success. A hang still fails the test, so they protect the regression, but they do not assert the plan/refusal shape. No test was weakened.

## Checks actually run

| Check | `bd9f000c…` (`533b0a3b…`) | `d2b8b407…` (`6b597011…`) |
|---|---|---|
| `cargo fmt --all --check` | pass | pass |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass | pass |
| `cargo test --locked --offline` | **472 pass / 0 fail** | **475 pass / 0 fail** |
| `python3 test/differential.py <engine> <oracle> <node>` | **322 PASS / 0 FAIL / 24 NORMALIZE** | **322 PASS / 0 FAIL / 24 NORMALIZE** |
| `validate_collection.py` | pass (497 md, 0 issues) | pass (498 md, 0 issues) |
| `run_skill_evals.py --check-cases` | pass (20 cases) | pass (20 cases) |
| `check_script_inventory.py` | pass (56 files) | pass (56 files) |
| `git diff --check` | pass | pass |

Probes (`bd9f000c…`, isolated `env -i`, `HOME`/XDG per probe, `CI=1`, `LC_ALL=C`, `TERM=dumb`, stdin `/dev/null`, `timeout 10`):

| Probe | Result |
|---|---|
| global `config.json` FIFO: fresh `init --tools agents` | **rc 0**; FIFO untouched |
| same: `init --scope project` / `init --profile core` | **rc 0** each; FIFO untouched |
| same: extend `init` | **rc 0**; bounded migration replaces FIFO with valid regular JSON |
| same: `update --dry-run` / `update` | **rc 0**; dry preserves FIFO, non-dry migrates it |
| project `config.yaml` FIFO + `github-copilot`: `update` / `--dry-run` | **rc 0** both; FIFO preserved |
| marker `.openspec-target` FIFO: `init` | rc 1, named `non-regular managed path` |
| symlinked `.claude`: `init --tools claude` | rc 1, coherent `OpenSpec Setup Incomplete`; outside dir 0 entries |
| normal `init`/re-init/`update --force`/`--dry-run` | rc 0 across the sequence |
| **F2** global FIFO: `config list` / `list --json` / `get featureFlags` | **rc 124** (blocking) |
| **F3** project `config.yaml` FIFO: `view` | **rc 124** (blocking) |
| **F4** `projects.json` FIFO: `update` | **rc 124** (residual) |

Post-packet `d2b8b407…` probes: the four FIFO seams above return rc 0 (config/view/projects/init/update); the view dashboard renders with the FIFO intact.

## Residuals (post-packet, non-blocking)

- **R6** — `mod.rs:260` still carries the stale `/// Convert a path to POSIX separators …` line immediately above the correct `read_regular_text` doc; cosmetic, introduced by the earlier fix.
- **R5** — `init.rs:1086` (`config_text`) still reads the project `openspec/config.yaml` directly; preflight-protected in `init` (no hang observed), but unguarded at the read site. `pointer.rs` now uses `read_regular_text`.
- Non-dry `update` with a marker-FIFO stays silent (`review-i5-05`) — unchanged, not re-probed this round.
- Dry-run absolute paths outside `HOME` can render `//tmp/...` (verify-06) — unchanged, not re-probed.
- `read_regular_text` is metadata-then-open (theoretical TOCTOU); the differential still does not exercise FIFO failures, so a green differential cannot detect this class.
- Non-dry migration replaces a global-config FIFO with a regular file (bounded 0600 write, same as verify-06); expected divergence, but it is a non-regular *write* without an explicit preflight.
- Not run: Windows/macOS runtime, real-TTY rendering, `cargo audit` (not installed), oracle FIFO behavior.

## Snapshot/process note

- `bd9f000c…` was stable at receipt, after the first build, and through the 472-test/differential gate. The tree moved to `d2b8b407…` at 11:56:33–11:57:18 (concurrent `root.rs`/`config_cmd.rs`/`mod.rs`/`pointer.rs`/`init.rs` + three tests), then stayed at `d2b8b407…` through my post-packet gate.
- My probe harness twice used the repository root as the process CWD on a malformed first run, creating untracked `openspec/` and ignored `.agents/skills/openspec-*` artifacts; I detected the fingerprint move, removed only those engine-generated files, and restored `d2b8b407…` before writing this report. The verifier reported the same class of probe side effect and cleaned it at 12:01. No tracked file, user change or index entry was touched.
- The only intentional project write is this report (plus the `AGENTS.log` append). Both are excluded from the factory fingerprint.

## PDSA summary

- **Plan:** read the change contract, `run.json` v22, `review-i5-06`/`verification-i5-06`; confirm `bd9f000c…`; build one engine from it; verify every global-config read seam in `init`/`update`; run the full gate; re-probe the global FIFO matrix, the project FIFO/symlink regressions, and the carried-forward `config`/`view`/`projects.json` seams; recheck the fingerprint.
- **Do:** built `533b0a3b…`; confirmed the two `init` reads now use `read_regular_text` and no global-config FIFO hangs `init`/`update`/dry-run; 472 tests, 322/322 differential, fmt/clippy/validators/`git diff --check` passed; reproduced `G2`/`G3`/`R4` (rc 124) at `bd9f000c…`; detected the concurrent move to `d2b8b407…` and re-ran the gate/probes there (475 tests, 322/322, all four seams rc 0).
- **Study:** the dispatched init guard is correct and complete for `init`/`update`, but the packet's "final review / residuals documented" condition is not satisfied at `bd9f000c…` because the prior review's `config`/`view`/`projects.json` hangs were never addressed there. The concurrent `d2b8b407…` edit addresses them, but belongs to the already-dispatched 08 and cannot be certified by a 07 report.
- **Act:** report **changes required for `bd9f000c…`** with exact anchors/triggers; record the post-packet observation and the gate results for `d2b8b407…` as unbound evidence for 08; no source/test/contract edit by this role.

## Lesson candidate (English, for the orchestrator)

- **Context:** final read-only review of an I5 global-config FIFO guard while the orchestrator continued editing the same worktree.
- **Observation:** the dispatched `bd9f000c…` init/update guard passed, but the prior review's `config list/get`, `view` and `projects.json` FIFO hangs were still reproducible there; a concurrent edit moved the tree to `d2b8b407…` mid-review and fixed exactly those seams, so neither snapshot could receive a clean, bound 07 receipt.
- **Cause/confidence:** high — fingerprint recomputation, file mtimes and the verifier's independent record agree; rc 124 probes and rc 0 controls on each engine.
- **Correction/result:** none applied (review role); reported the packet-scope pass and the final-review fail, plus the post-packet clean observation for 08.
- **Prevention:** freeze the worktree for the whole verify+review window (run both against one immutable copy), and when a prior review leaves findings open, dispatch the fix and re-review on one new fingerprint before treating the fix as the "final" pass; include an `init`-style regression test for every guarded read class, not only the edited call sites.
- **Limits:** Linux only; no TOCTOU harness; no Windows/macOS runtime.

## Return

- Invocation ID: **`review-i5-07`**
- Verdict: **changes required for the dispatched `bd9f000c…` snapshot** — init/update global-config guard passes (472 tests, 322/322 differential, project FIFO/symlink regressions green), but carried-forward `config list/get` (F2), `view` (F3) and `projects.json` (F4) FIFO hangs remain (rc 124) and are undocumented. The worktree moved to `d2b8b407…` mid-review (concurrent fix + three additive tests); my post-packet gate/probes there pass (475 tests, 322/322), but that evidence belongs to the already-dispatched `review-i5-08` and cannot be bound to this receipt.
- Snapshot: packet `bd9f000c541091eee0a2ba809abc909667438a0f8fbc82163bbd755657044b41`; post-packet `d2b8b407349366fc87861ecfac835efb8eaaf79f92f58d30ac3ffb1f4ed5bb60`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Engines: `533b0a3ba393e9327b9d56c7beec11b7b22e190d72e9d042e850e6503291fede` (`bd9f000c…`), `6b597011d221ba66142493d61682bf4edd3db46f42887e8939106676c151f953` (`d2b8b407…`).
- Checks: 472/475 cargo tests (0 failed); 322/322 differential; fmt, clippy `-D warnings`, collection validators and `git diff --check` pass.
- Written: this report only (plus the mandatory `AGENTS.log` append, excluded from the fingerprint).
