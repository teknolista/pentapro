# I17 correction batch implementation report i17-impl-04

- Run: `engine-i17-global-skills`, invocation `i17-impl-04`, record_version 13, input snapshot `7c429853c7f20a30525929ad7352b9056b267491e010a03c77ce2a3939296982`.
- Agent: factory-implementer. Contract: active `pentapro/changes/openspec-global-skills/{change,product,project,production,proof,process,oracle-matrix}.md` against pinned OpenSpec 2.4.1 / skills 1.9.1. Findings source: `review-i17-03.md`, `verify-i17-03.md`.

## Blocking findings fixed

- **B-03-1 project move former-root commands and former-own/legacy skill folders (R4):**
  - `adapters.rs` added former-root command candidate enumeration (`command_paths_including_former_roots`, `classify_command_files_with_former_roots`) using pinned `LEGACY_TOOL_ROOTS` roots and current-content matching; existing current-only helpers remain unchanged for update/retired callers.
  - `init.rs::remove_project_skills` now classifies current plus former-root command candidates for move precheck and removal, refusing edited/kept/unchecked files before global install/project mutation with the exact kept message, deleting all generated current/former command paths, and pruning empty parents.
  - `init.rs` added move-only `configured_for_move` detection (catalog order) covering current/former command files and former-own/`legacySkillsDirs` OpenSpec skill folders, used by global setup and move cleanup.
  - `skills.rs` empty-workflow cleanup now removes OpenSpec skill folders from shared, current linked targets, former-own `<skillsDir>/skills` folders and all `legacySkillsDirs` roots, leaves non-OpenSpec user files, skips escaping/symlinked legacy roots with pinned containment semantics, and prunes empty roots. `ops.prune_empty_dir` was added to the `Ops` seam (real filesystem only; dry-run recorder is a no-op) and `remove_project_skills` prunes all configured/linked/former/legacy roots.
- **B-03-2 move profile migration scan of former/legacy skill folders (R4):**
  - Added `skills::scan_installed_workflows_for_migration` scanning available/detected tools over shared listed skills, former-own `<skillsDir>/skills`, `legacySkillsDirs/<root>/skills`, and current/former command files.
  - `init.rs::compute_profile_migration_value` now uses the detected tools and the migration scan; global setup passes the detected tool snapshot for moves. Extend-mode `migrate_profile_if_needed` and `update.rs::compute_profile_migration` use the same migration scan with available tools. Init move core classification now matches pinned exact core-set equality (`length == CORE_WORKFLOWS.length` and every core workflow present), so `.cursor/skills/openspec-propose/SKILL.md` migrates `custom` with `["propose"]` and installs 2 skills (propose + router); normal core projects still migrate/install the 7 core skills.
  - The update profile-migration scan now includes former/legacy roots while retaining the baseline Engine subset-core classification so existing I5 update restoration tests (`update_restores_missing_skills`, `update_dry_run_plans_without_writing`) remain preserved.
- **B-03-3 update legacy-upgrade failure swallowed in up-to-date early-return path (R6/R5):**
  - `update.rs` early-return and empty-configured paths now detect `data.failures`/`failed_tools` first, report Engine's existing tool-failure representation (`✗ Failed: <display name> (<error>)`, joined when multiple), return exit 1, never print `✓ All ... up to date`, and skip deferred/after-generation cleanup and stale `sweep_released`. A fallback entry is emitted for `failed_tools` without a recorded message. Normal project-only failure output is otherwise preserved.
  - Added real noninteractive released-only auto-clean failure and PTY interactive-approved cleanup failure regressions (symlinked shared skill folder) asserting exit 1, `✗ Failed: Cursor (...)`, the error detail, no up-to-date line, kept legacy file, and no stale-sweep line.

## Non-blocking fixes

- **N-03-1 cleanup summary formatter:** `LegacyReport` now records removed command directories (`deleted_dirs`) and `cleanup_detected` excludes individual managed-file entries when the whole directory is removed. `format_cleanup_summary` prints pinned order: `Cleaned up legacy files:`, removed files, then `  ✓ Removed <dir>/ (replaced by OpenSpec skills)`, then kept/modified lines. Added CLI assertion test with a removed directory and modified marker file.
- **N-03-2 Codex inferred override:** `upgrade_legacy_tools` now records the Codex workflow override only when Codex is actually selected and its setup succeeds; the inferred workflows are still used for the shared install union as pinned. Added regression with configured Codex, an unconfigured legacy tool (released Cursor command), and a released home Codex prompt asserting no spurious Codex update and preserved shared core skills.
- **N-03-3 `--tools windsurf` alias:** `resolve_selected_tools` validates resolved alias tokens (reporting the original token only when invalid), so `windsurf` resolves to `devin`. Added init/tool-selection test asserting `.devin/skills` and marker `devin own-files` without `windsurf`.

## Changed files (this batch)

- `src/compat/integrations/adapters.rs`
- `src/compat/integrations/init.rs`
- `src/compat/integrations/skills.rs`
- `src/compat/integrations/legacy.rs`
- `src/compat/integrations/update.rs`
- `src/compat/integrations/plan.rs`
- `test/i17.rs`
- `docs/agents/runs/engine-i17-global-skills/impl-04.md`

No acceptance-only baseline docs, proof/process docs, ledger/archive, `run.json`/`events.jsonl`, or prior reports edited. `Cargo.lock` unchanged; `Cargo.toml` diff remains only the `[[test]] i17` target.

## Checks actually executed

- `cargo fmt --all --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — passed.
- `cargo test --locked` — all test binaries passed (0 failures); key counts: unit 249, `i17` 116, `integrations` 127, `i14` 73, `i15` 24, `i16` 20, `parity` 8, `i13` 16, `i8` 41, `cli` 12, `closeout` 43, `compat` 48, `plan` 20, `store_mutate` 32, `worksets` 17; all other binaries passed (including zero-test `windows_journeys`).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 8 passed.
- `python3 -m unittest discover -s scripts/tests` — 250 tests OK (4 skipped).
- `bash scripts/verify.sh` — exit 0.
- `git diff --check` — clean.
- `python3 -m py_compile test/differential.py` — passed.
- `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-verify-20261216/bin/openspec.js "$(command -v node)"` — exit 2: `oracle identity preflight failed: built oracle dist/cli/index.js is missing or unsafe` (pinned oracle build absent; differential comparison unavailable).
- `git diff -- Cargo.lock` — empty; `Cargo.toml` only `[[test]] i17`.

## Limitations / notes

- Full differential comparison was not executed because the pinned oracle `dist/cli/index.js` is absent.
- Native Windows/macOS runtime not executed locally; Windows target verified by clippy/check-tests only.
- PTY tests executed locally (`script` available).
- No commit, push, archive, baseline docs/ledger reconciliation, run-record or event edits by implementer.

## PDSA

- **Plan:** correct the three blocking findings and three non-blocking notes against pinned sources, add focused regressions for all six, and rerun the full affected gate set.
- **Do:** implemented former-root command classification/cleanup, former/legacy skill-folder cleanup and pruning, migration scanning, update failure surfacing, cleanup-summary formatting, selected-only Codex override and alias validation; added seven i17 regressions.
- **Study:** full local suite, strict parity, scripts tests, verify.sh and cross-target clippy/check passed; differential preflight remained unavailable due missing oracle build. During correction, broad detection changes were reverted after existing `.codex/skills`/legacy-upgrade baseline tests exposed regressions; move-specific detection preserved those tests.
- **Act:** no further retry needed; `No new lesson identified`.
