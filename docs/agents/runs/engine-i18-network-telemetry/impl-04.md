# I18 implementation report — invocation `i18-impl-04`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; correction batch after fresh independent `i18-review-03` FAIL and `i18-review-02` PASS WITH NOTES.
- Invocation: `i18-impl-04`; input snapshot `8108784fbd8baf6bacc024095a95f7d8f7b5a9c0604aae17eb50814d7358a1b3`; corrected source snapshot `dd02c3c93124ff8c6e12052b7c8562cc09ea78e313a2ded178a9f3811faaa2d6`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: updated seven records under `pentapro/changes/openspec-network-telemetry/`, active overlay, `impl-01.md`–`impl-03.md`, `review-i18-02.md`, `review-i18-03.md`.
- Resulting working-tree source fingerprint (sorted modified/untracked files excluding `docs/agents/runs/`, SHA-256 over `relative-path\0bytes\0`): `b0881fa9a4291b22149f21fc62d9d8288dde05213c567d2ce4a73d6033aa9686` over 71 files. `Cargo.lock` unchanged; no commit/push/archive/run-record/event/contract/overlay/baseline edits.

## Fixes applied

1. **B1 symlink + `..` install collision bypass**
   - `src/compat/network.rs`: `normalize_absolute` now clamps surplus `ParentDir` at the filesystem root for rooted absolute paths; added `make_absolute_preserving`; added symlink-aware `resolve_potential_path` (canonicalizes an existing full target, otherwise walks components resolving symlinks and applying `..` after symlink resolution, with lexical clamped fallback for missing tails); `same_path_with_platform`/`canonicalize_potential` use it.
   - `src/compat/version_check.rs`: `InstallTarget::resolved_path` now builds the literal installer join (POSIX `<dir>/<name>` without prior lexical collapse; Windows join literal) and resolves it through the filesystem/symlink-aware resolver on the host platform. `OPENSPEC_INSTALL_DIR` in the env-dir branch is made absolute preserving components. Collision refusal/display, PATH `first` comparison and default-name logic use this resolved path. Non-host platforms use pure lexical join helpers for unit tests.
   - `test/i18.rs`: added copied-Engine integration test with real temp `base/link -> other/dir` symlink covering `OPENSPEC_INSTALL_DIR=base` + `link/../pentapro`/`link/../openspec` and symlinked install dir `base/link` + `../pentapro`/`../openspec`; exact refusal error with resolved `<target>`, exit 1, zero fake-`sh` spawns. Updated existing symlink-dir collision expectation to the resolved canonical target; direct `/pentapro`, `./`, dot-segment and original symlink cases still covered.
   - Unit tests in `src/compat/network.rs` for rooted surplus `..` normalization and symlink-before-`..` resolution; `src/compat/version_check.rs` host temp fixture test plus deep surplus `..` display/fallback assertion (no `ParentDir`/`/../` in target).

2. **B2 Windows `test/version.rs` collision test**
   - Derives actual engine executable filename from `env!("CARGO_BIN_EXE_pentapro")` (`Path::file_name()`) and sibling shim from `openspec{EXE_SUFFIX}`; covers default-shim and explicit Engine-name collisions on the current platform.
   - Isolated environment: removes installer vars by default; POSIX adds fake `sh` marker asserting the installer was not invoked; all platforms use valid localhost-only `OPENSPEC_DOWNLOAD_URL=http://127.0.0.1:1` so even a refusal regression cannot reach live network; asserts exit 1 and exact refusal stderr. PATH separator is platform-selected (`;` on Windows, `:` otherwise).

3. **B3 Windows unit-test portability**
   - `src/compat/version_check.rs`: target-resolution tests use host absolute temp paths and normalized expectations; POSIX-only fake `/opt` path assertions are gated `#[cfg(not(windows))]`; pure Windows join assertions call `windows_join_absolute` directly (host-independent); host temp fixture verifies `resolved_path(Platform::host())`; installer-invocation test uses a host temp directory.
   - Audited changed tests for host path/executable assumptions (`test/version.rs`, `test/i18.rs` POSIX-gated, `test/parity.rs` relative `/` paths accepted by Windows Path, source unit/script tests); Windows-target compile/clippy/check-tests pass.

4. **N1 `config set --allow-unknown` runtime-managed fields**
   - `src/compat/config_cmd.rs`: rejects `completionTipSeen`, `standaloneTipSeen`, `telemetry.anonymousId`, `telemetry.noticeSeen` unconditionally before write even with `--allow-unknown`; arbitrary unknown keys with `--allow-unknown` still work; misleading bypass hint omitted for runtime-only keys.
   - `test/i18.rs`: rejects each runtime-managed key with `--allow-unknown` (unmodified/no config file) and accepts `experimental=true --allow-unknown`.

5. **N2 invalid UTF-8 config bytes**
   - `src/compat/global_config.rs`: strict `String::from_utf8` in `read_raw_config_file` (invalid bytes -> `RawConfigRead::Invalid { syntax_error: false }`) and in `GlobalConfig::load` (invalid bytes -> defaults, no warning). No lossy replacement/rewrite.
   - `test/i18.rs`: invalid UTF-8 bytes (`{"a":"\xff"}\n`) assert `config list --json` uses defaults silently, `config set` refuses with unreadable wording and preserves bytes, telemetry stays disabled/silent/no-curl, PTY completion tip ignores without writing; bytes preserved throughout. `src/compat/global_config.rs` unit test covers raw-reader and loader behavior.

6. **N3 tautological assertion**
   - Removed `assert!(summary.chars().all(|_| true));` from `src/compat/feedback_cmd.rs`; adjacent exact family-repeat assertion remains.

7. **N4 locator validator token-any gap + alias symmetry**
   - `test/parity.rs`: `contains_i18_stable_locator` rejects the whole field if any token normalizes into the active `pentapro/changes/openspec-network-telemetry` path before checking for stable tokens; review-reason negative-control loop now includes the dot-segment alias matching evidence/Python; mixed stable+active negative controls added for evidence and review.
   - `scripts/tests/test_capability_matrix.py`: active-token precheck rejects mixed stable+active fields; mixed stable+active negative controls added for evidence and review.

8. **Review-02 P3 hook-boundary edges**
   - Documented early usage-validation failures before `begin_action` in `version_check::cli_update`, `version::cli_install` invalid version and `config_cmd::run_reset` missing `--all`.
   - `test/i18.rs`: new test asserts `update --json`, `install 2.2`, and `config reset` skip all hooks with exact stdout/stderr, no notice/config/tip/curl.
   - `src/compat/preset_cmd.rs`: detects `-h`/`--help` anywhere before hooks and prints existing per-command usage exit 0; rejects option-like unknown names/source/folder tokens before hooks using the existing preset-name/source/folder error paths. Valid preset flows unchanged; `test/i18.rs` covers help/option-like cases with zero hook side effects.

## Red/green observations

- Initial `cargo test --locked --test i18` red: new preset hook test moved `err: String` before later borrow (`E0382`). Corrected with borrowing/owned stdout handling; `test/i18.rs` then 76 passed.
- No behavioral test failures remained after corrections; all final gates rerun green on the final snapshot.

## Checks actually executed (final snapshot)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS (exit 0) |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | PASS (exit 0) |
| `cargo test --locked` | PASS (exit 0) — 29 suite/bin results, **1092 passed, 0 failed** (284 bin unit, 76 `test/i18.rs`, 9 `test/parity.rs`, existing suites incl. i14/i16 preset/update) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | PASS (exit 0) — 9 passed |
| `python3 -m unittest discover -s scripts/tests` | PASS (exit 0) — 258 tests OK (skipped=6) |
| `bash scripts/verify.sh` | PASS (exit 0) — plugin metadata, 951 Markdown/2658 links/27 version checks 0 issues, 66 inventory files, 20 eval cases, scripts/unit/node suites, diff check |
| `python3 -m py_compile test/differential.py` | PASS (exit 0) |
| `git diff --check` | PASS (clean) |
| `git diff -- Cargo.lock` | empty (unchanged) |

Isolated temp HOME/XDG and fake transport/subprocess fixtures; no live network used. Linux PTY `script(1)` available; `test/i18.rs` is POSIX-gated.

## Gaps and remaining risks

- Native Windows runtime not executed locally; Windows-target compile/clippy/check-tests plus cross-platform/pure unit tests and source trace only. POSIX integration tests (including symlink traversal) do not run on Windows; Windows uses the same `resolve_potential_path` component walker but its native symlink/junction/verbatim-path runtime behavior remains for Windows CI/verification.
- `test/version.rs` on Windows uses a valid localhost-only installer URL (no live network) and no fake `powershell.exe` executable stub is shipped; the POSIX fake-`sh` marker verifies non-spawn there, while Windows relies on exact refusal before spawn plus localhost-only isolation. Native Windows test run still needed to confirm.
- No live network, upstream installer, GitHub/PostHog/`gh` availability verified. Contract/overlay/baseline/run-record updates, independent re-verification/re-review, developer acceptance and publication remain outside this role.

## PDSA summary

- **Plan:** Read `review-i18-03`/`review-i18-02` and current contract/implementation; design symlink-aware resolution, cross-platform install tests, config/UTF-8 hardening, parity token rejection and preset/help hook boundaries; plan focused tests and all gates.
- **Do:** Implemented resolver/normalizer/version target changes, cross-platform test updates, config/global/preset/parity changes and regression tests; ran targeted suites, Windows-target checks and full gates.
- **Study:** One compile red in a new test (`E0382`) was fixed; symlink traversal, config allow-unknown/UTF-8, parity mixed-token and preset/help hook tests passed; full 1092-test suite and script/verify gates green.
- **Act:** Candidate ready for independent re-verification/re-review; report records exact results and Windows runtime caveats.

## Lesson candidates (English)

- **Context:** Safety-path collision checks when installer paths contain symlinks and `..`. **Evidence:** Lexically collapsing `<dir>/<name>` missed the OS trajectory `base/link/../pentapro` where `link` points into `other/dir`, bypassing Engine/shim refusal; a component walker resolving symlinks before applying `..` produced the real target and exact refusal. **Cause confidence:** High. **Correction/result:** `resolve_potential_path` canonicalizes existing targets and walks symlink components for missing tails; collision/display/PATH/default-name use the resolved path; integration tests pass with copied Engine. **Prevention:** Never treat `Path::join` + lexical normalization as an OS-resolved safety path; mirror the shell/installer join and resolve through the filesystem (symlink-aware) before compare/display. **Limits:** Windows junction/verbatim path behavior is compile-traced, not natively observed here.
- **Context:** Cross-platform collision tests for Windows executables and subprocess isolation. **Evidence:** Hardcoded `"openspec"`/`"pentapro"` missed `.exe` protected names on Windows and could spawn real PowerShell against the default URL; deriving `Path::file_name()`/`EXE_SUFFIX`, using a localhost-only valid URL, and a POSIX fake-`sh` marker removes live-network risk while testing exact refusal. **Cause confidence:** High. **Correction/result:** Names derived from `CARGO_BIN_EXE_pentapro` and `EXE_SUFFIX`; env isolated and URL localhost-only; Linux tests pass and Windows target compiles. **Prevention:** Never hardcode executable/shim basenames in cross-platform tests; combine platform-derived names with a non-network source URL and assert no installer spawn. **Limits:** Native Windows execution still required to exercise PowerShell path resolution.
- **Context:** `--allow-unknown` config setters and runtime-managed fields. **Evidence:** `config set telemetry.anonymousId ... --allow-unknown` bypassed validation and wrote a runtime-owned key; rejecting known runtime-only keys unconditionally while still accepting arbitrary unknown keys restores the contract. **Cause confidence:** High. **Correction/result:** Explicit runtime-only key predicate precedes allow-unknown bypass; tests cover each rejection and arbitrary unknown acceptance. **Prevention:** Separate schema extensions from reserved runtime-managed keys before applying generic bypass flags. **Limits:** Exact reserved key list must track schema additions.
- **Context:** Parity locator validation with mixed tokens. **Evidence:** Token-any acceptance allowed a field containing both a stable path and an active-path locator; rejecting any active-normalized token first and adding mixed controls closes the gap. **Cause confidence:** High. **Correction/result:** Both Rust and Python validators reject mixed stable+active evidence/review fields with alias negative controls. **Prevention:** For deny-list path constraints, check every token for forbidden normalization before positive existential matching. **Limits:** Relative path normalization only; URLs/wildcards remain excluded by existing token rules.
