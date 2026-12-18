# Engine CI portability follow-up — 2026-12-18

Follow-up to `collection-review-2026-12-18`: hosted Engine CI was inspected after the review publication and had been red across the declared Linux, Windows and macOS jobs since I15–I19. Findings were verified against source and runner logs before correcting; this run owns the correction snapshot based on HEAD `df8afd2`. A first delivery commit `4e4dd07` pushed the initial fixture corrections; its hosted runs exposed two remaining platform expectations, corrected here in the retry snapshot before the final primary delivery.

## Observed failures

- Linux `rust` job on `ubuntu-24.04` (I18/I19 runs 50305845223, 50363355830, 50363573533, 50370740369, 50370903606): six `test/i18.rs` PTY tests failed because the fixtures set `SHELL=/bin/zsh`; util-linux `script -qec` launches `$SHELL`, and the Ubuntu runner image lacks `/bin/zsh` (`script: failed to execute /bin/zsh: No such file or directory`).
- Windows unit tests (I17–I19 runs): three failures.
  - `compat::config_edit::tests::post_edit_read_classifies_files_without_opening_non_regular_paths` expected `ReadError` when the config path has a file parent; Windows `fs::metadata` mapped the path to `NotFound`, so the helper returned `Missing`.
  - `compat::integrations::global_skills::tests::display_path_collapses_home_and_normalizes_slashes` used POSIX literal `/tmp` paths, producing `D:/tmp/other/x` versus `/tmp/other/x` on Windows.
  - `compat::preset_download::tests::download_uses_pinned_argv_and_profile` compared production `cwd.join(".git").join("hooks")` text with a test path built from `dir.join(".git/hooks")`; separator rendering differs on Windows.
- Windows `test/i15.rs` integration suite (I15 runs 49876787165/49877012470; not reached later because unit-test failures stopped `cargo test`): fixtures ignored Windows AppData isolation (used runner `APPDATA`/`LOCALAPPDATA` while writing expected config/registry under temp home) and asserted a Unix symlink where the Engine deliberately copies skill folders on Windows.
- macOS `test/i17.rs` `machine_lock_stale_recovery_and_timeout_literal` (I17/I18 runs 50155009957, 50154776519, 50305845223, 50306076662): fixture called `touch -d "11 minutes ago"`, a GNU option unavailable on macOS BSD `touch`.
- Hosted CI on first correction commit `4e4dd07` (run 50373871109): `Validate skill collection` 50373871269 succeeded and Engine `rust` job succeeded; macOS failed two `test/i18.rs` feedback tests that expected hard-coded `Platform: linux`/`environment=linux` instead of `darwin`; Windows failed `test/i15.rs` `doctor_reports_reference_health_registry_and_top_level_diagnostics` comparing the canonicalized verbatim store root from the CLI against a non-canonical short-path test value with mixed separators.

## Confirmed corrections

| Finding | Correction |
| --- | --- |
| Linux PTY fixtures require `/bin/zsh`, absent on Ubuntu runners. | Replaced `/bin/zsh` with `/bin/bash` (present on Linux/macOS runner images and already used by other supported-shell PTY tests); zsh shell matching remains unit-tested. |
| Windows file-parent metadata `NotFound` classified as missing instead of a read error. | `read_edited_config` checks parent metadata after `NotFound` and returns `ReadError` when the parent is a non-directory, restoring parity with the existing unit case. |
| Windows unit tests assumed POSIX path literals/separators. | Derived display-path fixtures from `std::env::temp_dir()` and normalized separators in the expectation; built the hooks path with the same `PathBuf::join` chain as production. |
| Windows I15 fixtures leaked host AppData and assumed Unix symlinks. | `Temp::run` sets `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `USERPROFILE`, `APPDATA` and `LOCALAPPDATA` inside the temp root; symlink assertion is Unix-only while Windows asserts the intentional copy directory. |
| macOS stale-lock fixture used GNU `touch -d`. | Set the lock-directory mtime with Rust `File::set_times`/`FileTimes` (`SystemTime::now() - 11 minutes`). |
| Hosted CI on `4e4dd07` showed macOS feedback expectations hard-coded to `linux`. | Added `feedback_platform()` in `test/i18.rs` mapping the host OS (`macos`→`darwin`, `windows`→`win32`, otherwise OS) and used it for metadata and `environment` URL assertions. |
| Hosted CI on `4e4dd07` showed Windows I15 store-root string mismatch (literal vs canonical verbatim path). | Compare `value["root"]["path"]` with `std::fs::canonicalize(&store)`, matching the CLI root canonicalization on every platform. |
| Engine guidance and collection metadata lacked the CI-runner portability rule. | Added the runner-portability/hosted-CI bullet to `pentapro-engine` 1.4.1; advanced plugin bundle to 3.6.11, added bundle history 3.6.11, updated the README skill version, synchronized host metadata, refreshed `.agents/skills` and `.agents/plugin`, and persisted lesson LL-049. |

## Files changed

- Engine: `src/compat/config_edit.rs`, `src/compat/integrations/global_skills.rs`, `src/compat/preset_download.rs`, `test/i15.rs`, `test/i17.rs`, `test/i18.rs`.
- Collection: `skills/pentapro-engine/SKILL.md`, `README.md`, `plugin.json`, `package.json`, `.codex-plugin/plugin.json`, `.antigravity-plugin/plugin.json`, `docs/reference/plugin-distribution.md`, `docs/agents/lessons-learned.md`.

## Accepted notes and limits

- Hosted CI for the finalized retry commit (Linux x86_64, windows-2022, macOS) was not yet observed when this evidence was written; the host had no native Windows/macOS runtime. First-delivery run 50373871109 proved Linux success but exposed the macOS feedback-platform and Windows canonical-root expectations corrected in the retry snapshot. Final hosted CI results are recorded in `run.json` after publication; local Windows/macOS fixing evidence remains source/log reasoning plus Linux tests and Windows-target compile/clippy/check-tests.
- Observed macOS workflow jobs during the review were queued and later cancelled without executing steps (runs 50363355830/50363573533) or remained queued at observation (50370740369/50370903606); the shared `test/i17.rs` failure was available from the executed I17/I18 macOS jobs, and macOS execution resumed on 4e4dd07 (run 50373871109), revealing the two i18 feedback expectations fixed in the retry. The I15 Windows fixture fixes addressed the failures in the executed I15 run; 4e4dd07 then executed the I15 suite and exposed the canonical root expectation fixed in the retry.
- The differential harness was not re-executed; the pinned OpenSpec oracle checkout is absent in this review environment. `Cargo.lock`, dependencies and the Rust workflow were not changed.
- Local Rust is 1.100.1 and Python/Node are the host versions; hosted CI pins Rust 1.100.0 and Node 24.
- Windows-target clippy/check-tests establish compilation only, not native Windows runtime behavior.

## Verification (actual commands)

| Check | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 986 Markdown, 2732 local links/anchors, 27 version checks, 0 issues; 66 scripts classified; 20 eval cases; 273 root Python tests OK (14 skipped); package suites 14/26/15 OK; 27+4 Node tests; whitespace check |
| `cargo fmt --all --check` | passed |
| `cargo clippy --locked --all-targets -- -D warnings` | passed |
| `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | passed |
| `cargo check --locked --tests --target x86_64-pc-windows-msvc` | passed |
| `cargo test --locked` | passed — 30 groups, 1131 tests, 0 failed |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | passed — 10 tests, 0 failed |
| `target/debug/pentapro lessons check --lessons docs/agents/lessons-learned.md --json` | 49 entries; LL-049 current-schema valid; pre-existing legacy findings unchanged |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` | `current`, 18/18 profiles, three OpenCode model customizations preserved |
| `diff -rq --exclude='__pycache__' skills .agents/skills`; `diff -rq plugin .agents/plugin` | identical |
| `python3 scripts/package_plugin.py --check` | passed (via `scripts/verify.sh`) |
| `git diff HEAD --check` | passed for tracked changes; new run files checked by staged diff before publication |
