# Independent review — I5 `engine-extended-parity` (`review-i5-01`)

- Invocation: `review-i5-01`; run `engine-extended-parity`.
- Packet context: record version **16**, input snapshot `09913d4f651919dcb9a9bcb9da3b906bf57489ee4b0fac53487c29cbf54ef68b`, HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed `run.json` at review start: `"record_version": 15`, `"state": "VERIFY"`, `G-VERIFY` and `G-REVIEW` pending, task `verification` running. The packet version 16 was not on disk.
- Observed HEAD throughout: `ea118a7a9e9f7dcad876516be60bf35c634f5558`.
- Observed snapshots: `09913d4f…` at 09:36, then `09edff9d…` at 09:52, and **`bab785d75dc90a689220a418333b017297eedf471d9baf11f2a75d0a343524d5`** at 09:55–09:56. The worktree changed under this review (integration sources/tests 09:49–09:52; contract files 09:52–09:53). The dispatched `09913d4f…` snapshot is no longer reproducible. Findings below were revalidated against the current `bab785d7…` binary/source unless marked otherwise.
- Reviewed engine binary: `target/debug/pentapro`, built 09:53:17, used for all current reproductions. Initial-snapshot experiments used the pre-fix binary.
- Mode: read-only for source, tests and contract. Only this report was written; the required `AGENTS.log` prompt append happened before review. No commit, stage, archive or network action.

## Verdict

**Changes required** — the current snapshot still has a blocking write-boundary defect in `init`, plus several concrete contract/test gaps. The dispatched snapshot `09913d4f…` also carried the broader symlink-through-`Ops` defect reported by `verify-i5-01`; the worktree now contains a partial fix, but it does not close the boundary. This is a review of a moving target, not a frozen final snapshot; re-dispatch after freeze is required for a clean gate.

## Findings (severity ordered)

### R1 — Blocking: `init` still follows symlinked managed paths outside the project

- **Severity:** P1 (blocking).
- **Contract:** `proof.md:10` (managed-path refusal), `proof.md:89` (symlinked/non-regular managed paths), `project.md:111,127`, `production.md:83`, `product.md:84` (I5-R27). The oracle refuses these paths; the engine must not write through them.
- **Current code:** `src/compat/integrations/plan.rs:97-167` now guards `RealOps::write_file` when constructed with `RealOps::at(project)` (`init.rs:169`, `update.rs:125`), but `init` still performs direct writes that bypass that seam:
  - `src/compat/integrations/init.rs:770-789` (`create_structure`) uses `fs::create_dir_all` and `fs::write(anchor, "")`.
  - `src/compat/integrations/init.rs:862-881` (`create_config`) uses `fs::write(&config_yaml, content)`.
  - `src/compat/integrations/init.rs:1030` (`persist_copilot_opt_in`) uses `fs::write(path, updated)`.
- **Reproduction A (current snapshot):** fixture `proj/openspec/specs -> outside/specs`; engine `compat openspec init --tools none --scope project` → **exit 0**, creates `outside/specs/.gitkeep`. Oracle 2.2.0 on the same fixture → **exit 1** `✖ Error: Path is outside the allowed directory: …/proj/openspec/specs`, and writes nothing outside.
- **Reproduction B (current snapshot):** fixture `proj/openspec/config.yaml -> outside-config.yaml` (dangling); engine `init --tools none --scope project --language Spanish` → **exit 0**, creates the external config file. Oracle → **exit 1** `Cannot verify dangling symbolic link: …/openspec/config.yaml`.
- **Why the current tests miss it:** the new symlink tests (`test/integrations.rs:1302-1366`) cover `.agents` and a symlinked `SKILL.md`, not `openspec/specs`, `openspec/config.yaml`, `.gitkeep` or the Copilot writer. The suite is green while the boundary is still open.
- **Smallest correction:** route every managed write in `init` through the guarded `Ops` seam (or an equivalent guarded atomic writer), including structure anchors, config creation and Copilot opt-in; preflight/refuse a symlinked `openspec`/`specs`/`config.yaml`; add the two reproductions above as negative tests.
- **Regression check:** both reproductions must fail before the correction and pass after; rerun `test/integrations.rs` and the real-write differential/negative controls.

### R2 — `view` reads a `spec.md` that resolves outside the project

- **Severity:** P2 (non-blocking for behavior, security evidence gap).
- **Contract:** `oracle-matrix.md:51` (I5-VIEW-17, symlinked `spec.md` followed), `product.md:84`/`project.md:127` (no escape), and the pinned `spec-path-containment` behavior.
- **Code:** `src/compat/view.rs:606-645` (`walk_specs`) checks only that the target is a file; it never applies the pinned `assertDiscoveredSpecFile`/project-containment rule.
- **Reproduction (current):** `openspec/specs/x/spec.md -> /tmp/.../external.md` containing a Requirements section.
  - Oracle view → **exit 1**, `✖ Error: Path is outside the allowed directory: …/openspec/specs/x/spec.md` (header already printed).
  - Engine view → **exit 0**, lists `x` with `1 requirement`; it parsed the external file.
- **Impact:** a repository-controlled link can make `view` read arbitrary files and expose derived counts; it is not a write, but it is a concrete containment divergence. No test covers an out-of-project `spec.md` link.
- **Correction:** reuse the pinned containment rule for discovered symlinked spec files (allow project-contained links, refuse escapes/dangling), then add oracle/engine fixtures.
- **Regression check:** external link → oracle-equivalent refusal/exit; in-project link still followed.

### R3 — `view` uses an unbounded custom glob engine instead of the pinned artifact-output semantics

- **Severity:** P2.
- **Contract:** `project.md:77` (“Match `generates` with the selected glob engine”), `project.md:95` (16-level / 1024-pattern caps and pinned errors), `proof.md:69`, `oracle-matrix.md:50` (I5-VIEW-16).
- **Code:** `src/compat/view.rs:1259-1318` and `:1344-1418` implement a private brace/glob matcher with no nesting cap or expansion budget. `src/compat/integrations/glob.rs` contains the pinned-cap matcher and tests, but it is not used by `view` (or anywhere outside its own tests); the dependency exists and tests pass, giving false assurance.
- **Reproduction (current):** project schema with `apply.tracks`/`tasks.generates` set to a 17-level nested brace pattern around `tasks.md`, and a change with `tasks.md` that is all checked.
  - Oracle view → **exit 1**, `✖ Error: Artifact output pattern nests braces more than 16 levels deep: {…}`.
  - Engine view → **exit 0**, reports `Completed Changes: 1` and no warning because the custom matcher silently expands/falls back.
- **Additional residuals in the same reimplementation:** no `MAX_ARTIFACTS`-equivalent bound, no symlinked-directory traversal/cycle guard, and symlinked directories are not followed (pinned tinyglobby uses `followSymbolicLinks: true`). These can silently produce different task/workflow states for custom schemas.
- **Correction:** call the bounded matcher (or a shared implementation) from `view`; cap artifact count/expansion; add the 17-level/1024-pattern cases at the CLI boundary and a symlinked-directory task case.
- **Regression check:** the 17-level fixture must produce the pinned error/exit instead of a dashboard; a normal `specs/**/*.md` schema must remain unchanged.

### R4 — `config reset` decline loses the pinned message and exit

- **Severity:** P2.
- **Contract:** `oracle-matrix.md:127` (I5-CFG-04): decline prints `Reset cancelled.`, leaves config, cancel exits 130.
- **Code:** `src/compat/config_cmd.rs:733-747` returns only a `bool`; `:772-774` returns exit 1 for any decline, with no message.
- **Reproduction (current, PTY):** config exists; answer blank at `Reset all configuration to defaults? (y/N)`.
  - Oracle → **exit 0**, `Reset cancelled.` and config unchanged.
  - Engine → **exit 1**, only the prompt line, no `Reset cancelled.`, config unchanged.
- **Impact:** scripted/manual decline is treated as an error, and the declared human output is absent. The non-TTY path also prints a different message rather than the pinned prompt failure.
- **Test gap:** `test/config_profile.rs:221-223` only asserts the non-TTY `requires confirmation` text; there is no PTY decline or Ctrl-C case.
- **Correction:** distinguish decline (print `Reset cancelled.`, exit 0), prompt cancellation (print `Cancelled.`, exit 130), and non-TTY refusal; add PTY tests.
- **Regression check:** PTY blank answer and Ctrl-C against the oracle; assert exit, message and unchanged bytes.

### R5 — `completion uninstall` decline loses the pinned message/exit; non-TTY EOF message differs

- **Severity:** P2.
- **Contract:** `oracle-matrix.md:89` (I5-COMP-21): decline prints `Uninstall cancelled.` and exits 0; non-TTY EOF fails with the pinned prompt error, exit 1.
- **Code:** `src/compat/completion/install.rs:551-590` returns exit 1 for a declined confirmation without printing; non-TTY prints `Error: Uninstall requires confirmation. Pass -y/--yes…`, not the pinned prompt failure.
- **Reproduction (current, PTY):** `completion uninstall fish`, blank answer.
  - Oracle → **exit 0**, `Uninstall cancelled.`.
  - Engine → **exit 1**, only the prompt line.
- **Non-TTY:** oracle prints the prompt/inquirer error (`User force closed the prompt…`); engine prints the custom confirmation message. This is non-TTY output, which `product.md:96` says is exact (I5-D-05 does not cover non-TTY output).
- **Test gap:** `test/completions.rs:342-346` only asserts `requires confirmation`; no oracle message, TTY decline or Ctrl-C.
- **Correction:** implement the pinned decline/EOF/cancel semantics, then add PTY and non-TTY oracle comparisons.
- **Regression check:** blank TTY answer → exit 0 + `Uninstall cancelled.`; EOF non-TTY → pinned prompt error/exit 1.

### R6 — `workset open` missing name/unknown option uses adapter exit 2 instead of Commander exit 1

- **Severity:** P2.
- **Contract:** `product.md:112` (implemented I5 commands: pinned Commander errors/exit 1; exit 2 only for unroutable adapter syntax); `oracle-matrix.md:232` (I5-OPEN-01) and I5-R24.
- **Code:** `src/compat/workset/cli.rs:1001-1027` returns `Parsed::Unsupported`; `:1139-1148` maps that to `unsupported compatibility syntax` / exit 2. `run_open` also returns 2 when `name` is absent (`:776-779`).
- **Reproduction (current):**
  - `workset open` → oracle **exit 1** `error: missing required argument 'name'`; engine **exit 2** `unsupported compatibility syntax`.
  - `workset open --bogus foo` → oracle **exit 1** `error: unknown option '--bogus'`; engine **exit 2** `unsupported compatibility syntax`.
- **Impact:** an implemented I5 command exposes the facade’s generic adapter error instead of the pinned channel/code; scripts cannot distinguish unsupported groups from a usage error.
- **Test gap:** `test/workset_open.rs` covers JSON refusal, tool selection, skips, spawn and signals, but not missing/unknown arguments.
- **Correction:** give `open` a typed option parser that emits the pinned Commander messages and exit 1 for missing/unknown/extra arguments; keep exit 2 for commands the facade cannot route.
- **Regression check:** compare both invocations directly with the oracle.

### R7 — `OPENSPEC_NO_AUTO_CONFIG=1` install omits the pinned manual instructions

- **Severity:** P3.
- **Contract:** `oracle-matrix.md:87` (I5-COMP-19): the script is installed “with instructions” when rc editing is disabled.
- **Code:** `src/compat/completion/install.rs:314-327` returns `Ok(false)` for no-auto without a warning; `:498-521` prints only `✓ Completion script installed successfully for Bash` when `config_updated` is false and `config_warning` is none.
- **Reproduction (current):** `OPENSPEC_NO_AUTO_CONFIG=1 completion install bash`.
  - Oracle prints the success line plus the `# Source OpenSpec completions` block and restart instructions.
  - Engine prints only the success line.
- **Test gap:** `test/completions.rs:260-292` (`bash_install_no_auto_config_and_uninstall`) asserts the script and untouched `.bashrc`, not instructions.
- **Correction:** emit the manual block whenever rc configuration did not happen because no-auto was requested, matching the pinned message.
- **Regression check:** assert the instruction block with no-auto; keep the successful auto-config path unchanged.

## Test-integrity concerns

1. **Symlink protection tests are narrower than the boundary they claim.** The new tests cover `.agents` and `SKILL.md`; R1 shows the same escape through `openspec/specs` and `openspec/config.yaml` with a green suite. This is exactly the “test only the path the implementation fixed” failure mode.
2. **Contract tests codify engine-specific dialogue instead of pinned output.** `test/completions.rs` asserts the engine’s custom `requires confirmation` text for uninstall rather than the oracle’s prompt error/decline behavior; `test/config_profile.rs` asserts the engine’s non-TTY `requires confirmation` instead of the pinned decline. The assertions pass while documented S rows fail.
3. **A claimed property test does not exist.** `oracle-matrix.md:186` (I5-PLAN-07) and `proof.md:50` call for plan/apply equality as a set plus property test. `test/integrations.rs` only has `update_dry_run_after_real_update_is_empty` (`:579-597`), which proves idempotence, not that a non-empty dry-run plan equals the real tree diff. No property/fuzz harness is present.
4. **Unused production module under test.** `src/compat/integrations/glob.rs` has cap tests, but `view` does not call it (R3). Those tests do not protect the code path that renders the dashboard.
5. **View tests miss the refused cases.** `test/view.rs` covers an in-project symlink (`:281-318`) but not an out-of-project link (R2), and has no brace-cap/custom-schema case (R3), despite `proof.md:69` requiring them.
6. **Differential breadth is overstated.** `test/differential.py` contains nine I5 comparisons (`view/mixed`, `view/empty`, three version cases, two config cases, update dry-run and a JSON-refusal assertion). It does not compare real `init`/`update` mutations, completion installs, reset/uninstall declines or opener spawns. `i5_norm_plan` does not normalize array order although the proof says plan order is normalized; it also does not assert set equality independently.

## Matrix and proof gaps

- **I5-CFG-04:** no executed TTY decline/Ctrl-C evidence; current code fails R4.
- **I5-COMP-19:** no-auto instruction output not checked; current code fails R7.
- **I5-COMP-21:** uninstall decline/EOF not checked against the oracle; current code fails R5.
- **I5-COMP-23:** unit test covers LF/CRLF round-trip; no BOM case at the CLI boundary.
- **I5-VIEW-17:** outside-project symlink not tested; current code fails R2.
- **I5-VIEW-16 / project glob requirements:** cap and symlinked-directory cases not tested at the `<change>`/dashboard boundary; current code fails R3.
- **I5-PLAN-07:** property/plan-equal-to-real effect not evidenced (only empty-after-real).
- **I5-OPEN-01 / product exit contract:** missing-name and unknown-option Commander behavior not tested; current code fails R6.
- **I5-INIT-19/20:** the initial snapshot pinned `7 skills` while the approved I5-D-03 omission yields 6. The current contract was edited at 09:52 to say 6; `test/integrations.rs:1143` asserts 6. This is now internally consistent in the current worktree, but the edit landed after the dispatched snapshot and was not independently reviewed here.
- **N1/N6/N9 from `verify-i5-01`:** record/snapshot bookkeeping, capture provenance and evidence breadth remain relevant. In particular, the packet’s record version 16 did not match the on-disk 15 at review start, and the current run record still shows pending verification/review gates.

## Checks actually run

| Check | Scope/snapshot | Result |
|---|---|---|
| `cargo test --locked --offline` (initial review run) | pre-fix worktree | **Pass** — 453 tests, 12 targets |
| `cargo test --locked --offline` | current `bab785d7…` | **Pass** — 459 tests, 12 targets (196+12+28+11+7+106+32+23+7+10+10+17) |
| `cargo fmt --all --check` | current | **Pass** (exit 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | current | **Pass** (exit 0) |
| `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | pre-fix binary/snapshot | **Pass** — 322 PASS, exit 0 (I5 + I4 families); not rerun on current source |
| Targeted oracle/engine probes | current binary, isolated `/tmp/opencode` trees | R1, R2, R3, R4, R5, R6, R7 reproduced as listed |
| `run_state.py snapshot` | current | `bab785d75dc90a689220a418333b017297eedf471d9baf11f2a75d0a343524d5`, HEAD `ea118a7…` |

Not run: full differential against the current binary after the 09:49–09:53 edits; Windows/macOS; PTY color/rendering; `cargo audit` (not installed); network observation. The pinned oracle checkout was at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean.

## Snapshot/process note

The source, tests and contract were modified while this review was in progress (mtimes 09:49–09:53). The initial snapshot’s broad symlink-through-`Ops` finding was partially fixed during review (`plan.rs:97-167`, new symlink tests), which is why R1 is now the smaller direct-write residual. A gate cannot be passed on a snapshot that changes during verification/review; freeze a new snapshot, rebuild, rerun the affected suites/differential, and re-dispatch both verification and review.

## PDSA summary

- **Plan:** review the dispatched snapshot against the five-pillar contract, reproduce claimed behavior with the pinned oracle, inspect write boundaries, exits/channels and test assertions, and run the repository gates.
- **Do:** read the contract and implementation; ran 453/459 cargo tests, fmt, clippy and a 322-case differential; constructed oracle/engine fixtures for symlinked managed paths, view containment/globs, config reset, completion install/uninstall and workset argument errors.
- **Study:** the gates pass mechanically, but the write boundary is still broken through direct `init` writes, and several pinned human/exit behaviors are not implemented or tested. The worktree changed mid-review; the initial `09913d4f…` snapshot is stale and the current `bab785d7…` snapshot is not frozen.
- **Act:** report **changes required** on the current snapshot and a **stale/incomplete** review of the dispatched one; hand R1–R7 and the test gaps to the implementer, then re-freeze and re-dispatch. No source/test/contract edits were made here.

## Lesson candidate (English, for the orchestrator)

- **Context:** review of a large integration change while the implementer was fixing verification findings in the same worktree.
- **Observation:** the packet snapshot `09913d4f…` changed to `09edff9d…` then `bab785d7…` during the review; a partial symlink fix landed and the contract’s skill-count row changed from 7 to 6 mid-review. Findings had to be revalidated against a rebuilt binary, and the review could not be bound to the dispatched snapshot.
- **Cause/confidence:** high — file mtimes, `run_state.py snapshot`, rebuilt binary and before/after oracle reproductions.
- **Correction/result:** the current snapshot still has a blocking residual (direct `init` writes through `openspec/specs`/`config.yaml` links); the initial broader defect was partially fixed but not fully covered.
- **Prevention:** freeze the worktree before verification/review dispatch; reject a review packet whose fingerprint differs from the current snapshot; require a negative test for every guarded write seam at the CLI boundary, not only the seam that was edited.
- **Limits:** Linux, one pinned commit, one moving worktree; no general claim about other projects.
