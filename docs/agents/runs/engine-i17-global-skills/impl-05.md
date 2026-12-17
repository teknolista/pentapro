# I17 correction batch implementation report i17-impl-05

- Run: `engine-i17-global-skills`, invocation `i17-impl-05`, record_version 15, input snapshot `9e066b34d3bd3bbbb549a8ec013ac22fa5bc3a3758bd98bfb1879e09eb7ca786`.
- Agent: factory-implementer. Contract: active `pentapro/changes/openspec-global-skills/{change,product,project,production,proof,process,oracle-matrix}.md` against pinned OpenSpec 2.4.1 / `skills` 1.9.1. Findings source: `verify-i17-04.md`, `review-i17-04.md`.

## Blocking findings fixed

- **B-04-1 (verifier) Former-own OpenSpec skill cleanup for every workflow set (R4/R5):**
  - `skills.rs` now collects each tool's former-own `<skillsDir>/skills` root for normal non-empty project installs as well as the empty-workflow path, using pinned `shared-skill-install.ts` rules: skip linked target/shared equality, validate containment and no symlinked ancestors, clean only OpenSpec-named skill folders, preserve selected skill symlinks and non-OpenSpec user files, and prune empty roots/parents via guarded `Ops::prune_empty_dir`.
  - Empty-workflow path uses the same guarded root collection; `init.rs` move cleanup candidate pruning now validates candidates through `skills::add_cleanup_root` and `RealOps::prune_empty_dir` instead of raw `fs::remove_dir`.
  - Added `former_own_skills_clean_for_core_and_zero_workflow_profiles` covering Cursor `.cursor/skills/openspec-propose` plus `.cursor/skills/mine/note.txt` through core `init --scope project` and `update --force`, zero-workflow init/update, and empty-parent pruning.
- **B-04-2 (verifier) Move cleanup prune containment/no-follow (R4):**
  - Added `reaches_without_link_path` in `mod.rs`; `RealOps::prune_empty_dir` and `adapters::prune_empty_parents` now stop on symlinked ancestors; move cleanup skips symlinked/escaping roots and never removes dirs outside the project.
  - Added `move_cleanup_prune_does_not_follow_symlinked_parent` with `.cursor -> outside` and empty `outside/skills` preserved after `init --scope global --tools cursor`, asserting the symlink remains.
- **B-04-1 (reviewer) `--profile custom` preserves saved workflows (R4):**
  - `init.rs::resolve_workflows` now always parses saved global config, chooses the effective profile as override -> saved -> core, and passes saved workflows to `profile_workflows` (core ignores them; custom uses them), matching pinned `getActiveWorkflows`.
  - Added `profile_override_keeps_saved_custom_workflows` for saved `{"profile":"custom","workflows":["propose"]}`: global install remains 2 skills/no removal under `--profile custom`, project init installs exactly propose+router, and saved custom without override still works.
- **B-04-2 (reviewer) Extend-mode migration ordering (R4):**
  - `init.rs` now runs `migrate_profile_if_needed` immediately after before-generation legacy migrations, before structure/workflow resolution/shared install; removed the late call. Migration write failures now propagate before generation; unreadable/malformed config guard remains skip-without-rewrite.
  - Added `extend_mode_migration_precedes_generation_for_skills_and_commands` with a released pre-list `.agents/skills/openspec-propose/SKILL.md` fixture (writes custom `["propose"]`, installs only 2 skills) and a commands-only `.claude/commands/opsx/explore.md` fixture (custom `["explore"]`, keeps command, no propose injection). Added non-root `extend_mode_migration_write_failure_stops_before_generation`.
  - Also corrected `assets::normalize_generated_content` frontmatter boundary so pinned `generatedBy` released fixtures compute the manifest fingerprint (required for pre-list inference matching pinned).
  - `detect::read_tool_list` now implements pinned pre-list released-output and `skills-lock.json` inference fallbacks so migration/availability scans see unmarked released trees.
- **B-04-3 (reviewer) Update exact-core profile migration (R5):**
  - `update.rs::compute_profile_migration` now classifies core only when installed workflows equal the exact full core set, matching pinned `migration.ts`.
  - `test/integrations.rs` `update_restores_missing_skills` and `update_dry_run_plans_without_writing` seed explicit `{"profile":"core"}` global config to preserve core-restoration intent; all existing I5 update tests pass.
  - Added `update_exact_core_migration_classifies_partial_core_custom`: partial core excluding propose is custom in dry-run/real update (writes custom workflows, does not restore propose) and switch preview removes propose from global targets.

## Non-blocking fixes

- **N-04-1 (verifier) Mixed legacy command directory kept line:** `legacy.rs::cleanup_detected` records remaining non-OpenSpec files in mixed legacy command directories via `LegacyReport.kept_files` (with trailing slash for subdirectories), and existing formatter emits pinned `  • Kept <path> (not created by OpenSpec)`. Added `mixed_legacy_command_directory_prints_kept_line` for released `proposal.md` + user `custom.md` under `update --force`.
- **N-04-1 (reviewer) Restart hint affected tools only:** project init uses successful created+refreshed tools (global init uses supported successful tools); update uses `newly_configured_tools + updated_successfully` instead of all configured tools. Added `restart_hint_uses_only_affected_successful_tools` (claude-only update no hint with cursor configured; cursor update hint; project init claude vs cursor).
- **N-04-2 (reviewer) Global move output active workflows:** global setup recomputes effective workflows after migration persistence; shared Getting-started output now matches pinned active-workflow branches (propose start hint, new start hint, or `Done. Run 'openspec config profile' to configure your workflows.`) and advertises only missing workflows in the optional note. Added `move_custom_profile_output_reports_effective_workflows` asserting moved propose-only custom output reports 11 missing workflows and new-only custom output omits `new`.
- **Coverage gaps:** added `--profile` override tests, valid extend-mode custom skill + commands-only tests, restart-hint assertions, and partial-core custom migration test; retained env isolation and prior test suites.

## Changed files (this batch)

- `src/compat/integrations/adapters.rs`
- `src/compat/integrations/assets.rs`
- `src/compat/integrations/detect.rs`
- `src/compat/integrations/init.rs`
- `src/compat/integrations/legacy.rs`
- `src/compat/integrations/mod.rs`
- `src/compat/integrations/plan.rs`
- `src/compat/integrations/skills.rs`
- `src/compat/integrations/update.rs`
- `test/integrations.rs`
- `test/i17.rs`
- `docs/agents/runs/engine-i17-global-skills/impl-05.md`

No acceptance-only baseline docs, proof/process docs, ledger/archive, `run.json`/`events.jsonl`, or prior reports edited. `Cargo.lock` unchanged; `Cargo.toml` diff remains only the `[[test]] i17` target. No commit, push, archive or network operation performed.

## Checks actually executed

- `cargo fmt --all --check` — passed.
- `git diff --check` — clean.
- `python3 -m py_compile test/differential.py` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — passed.
- `cargo test --locked` — all 28 test binaries passed (0 failures); key counts: unit 249, `i17` 125, `integrations` 127, `i14` 73, `i15` 24, `i16` 20, `parity` 8, `i13` 16, `i8` 41, `cli` 12, `closeout` 43, `compat` 48, `completions` 11, `config_profile` 8, `delivery` 2, `events` 8, `plan` 20, `receipts` 15, `run_state` 18, `store_mutate` 32, `store_setup` 23, `tdd` 8, `version` 7, `view` 15, `windows_journeys` 0, `workset_open` 10, `worksets` 17.
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 8 passed.
- `python3 -m unittest discover -s scripts/tests` — 250 tests OK (4 skipped).
- `bash scripts/verify.sh` — exit 0.
- `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-verify-20261216/bin/openspec.js "$(command -v node)"` — exit 2: `oracle identity preflight failed: built oracle dist/cli/index.js is missing or unsafe` (pinned oracle build absent; full differential unavailable).
- `git diff -- Cargo.lock` — empty; `Cargo.toml` only `[[test]] i17`.

## Limitations / notes

- Full differential oracle comparison was not executed because the pinned oracle `dist/cli/index.js` is absent.
- Native Windows/macOS runtime was not executed locally; Windows target verified by clippy/check-tests only.
- Local verification ran as non-root Linux; write-permission failure test skips only under euid 0.
- PTY tests executed locally (`script` available).
- No commit, push, archive, baseline docs/ledger reconciliation, run-record or event edits by implementer.

## PDSA

- **Plan:** fix all five blocking findings and three non-blocking notes against pinned sources, add focused CLI/unit regressions for former-own cleanup, symlink containment, profile overrides, extend ordering, exact-core migration, kept lines, restart hints and move output, then rerun all required gates.
- **Do:** implemented guarded legacy cleanup/pruning, saved-workflow resolution, early extend migration persistence, exact-core classification, pre-list inference + released fingerprint boundary correction, keep-file reporting, affected-tool restart hints and active-workflow output; added nine i17 regressions and updated two integration tests.
- **Study:** initial targeted run exposed the pre-list fixture fingerprint mismatch (frontmatter delimiter boundary excluded closing `---` and introduced a blank line) and symlink directory-list test assumption; corrected normalization and test helper, after which full Rust suite, Windows-target checks, strict parity, scripts tests, verify.sh, diff/compile checks all passed. Differential preflight remained unavailable (missing built oracle).
- **Act:** no further retry needed. Lesson candidate returned to orchestrator below.

## Lesson candidate (English; persistence pending orchestrator)

- **Context:** Engine compatibility fixture for OpenSpec 2.4.1 pre-list tool inference from `.agents/skills/openspec-propose/SKILL.md` with a released `generatedBy` frontmatter skill.
- **Evidence/snapshot:** `impl-05` snapshot with `assets::fingerprint_generated_content` producing `fd5488e7d044f2e4` instead of the pinned manifest fingerprint `8ffbd6ce6d3c8ec8`, causing `read_tool_list` pre-list inference and extend-mode migration to miss the installed workflow; after normalization correction, fixture fingerprint matched and migration/installation tests passed.
- **Cause confidence:** High — `normalize_generated_content` computed the closing frontmatter boundary from `rest.find("\n---")` without re-adding the `---\n` prefix, excluded the closing delimiter, and inserted an extra newline when replacing `generatedBy`, altering the hashed content.
- **Correction/result:** Fixed frontmatter boundary calculation/optional trailing newline, added pre-list inference in `detect.rs`, and verified released fixture migration; full gates green except unavailable differential/native platforms.
- **Prevention:** When reusing released-output fixtures for fingerprint-sensitive behavior, assert both source-level fixture fingerprint membership and end-to-end inference/migration; align normalization with pinned regex boundaries.
- **Limits/next check:** Local Linux verification only; node differential unavailable; no native Windows/macOS runtime check.
