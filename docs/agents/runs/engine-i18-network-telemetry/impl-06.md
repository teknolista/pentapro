# I18 implementation report — invocation `i18-impl-06`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; final correction batch after `i18-review-05` returned FAIL (2 blocking, 1 non-blocking) and `i18-verify-05` PASS WITH NOTES.
- Invocation: `i18-impl-06`; input snapshot `4a98c31351a73abbf7d45d41f3b6fb35148be6a7f0fc9fe82d66abd63c2d18a2`; corrected source snapshot `e23e5a8b36168b6ff862a2fd6f5db4497f351e847f21c88464884642e999054d`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: updated seven records under `pentapro/changes/openspec-network-telemetry/`, active overlay, `impl-05.md`, `review-i18-05.md`, `verify-i18-05.md`.
- Resulting working-tree source fingerprint (sorted modified/untracked files excluding `docs/agents/runs/`, SHA-256 over `relative-path\0bytes\0`): `0511596bf0e1840ad624b73bef8e7e22e028ea121ea53d58ab7fb913381cb00a` over 71 files. `Cargo.lock` unchanged; no commit/push/archive/run-record/event/contract/overlay/baseline/README edits.

## Fixes applied

1. **B1 copied-engine ETXTBSY test race**
   - `test/i18.rs`: added documented `link_or_copy_test_executable` helper — prefers `fs::hard_link` to `CARGO_BIN_EXE_pentapro` (same inode, no writable copy racing parallel child forks), falls back to `fs::copy` + source permission preservation; added `output_with_exec_busy_retry` retrying spawn on `ErrorKind::ExecutableFileBusy` with bounded 10→25 ms backoff up to 2 s.
   - Copied-Engine symlink+`..` collision test now uses the hard-link helper, asserts the executable bit remains set, and invokes the copied binary through the retry helper. Temp cleanup removes only the private link/copy, never the source binary.
   - Stress verification: **15/15 consecutive** `cargo test --locked --test i18` runs passed **78/78** (0 failed, no ETXTBSY); final full `cargo test --locked` passed **1096/1096**.

2. **B2 Windows drive/root-relative initial install dir resolution/fail-closed**
   - `src/compat/network.rs`: added `make_absolute_preserving_checked` — returns rooted absolute paths unchanged (preserving symlink+`..` components), uses `std::path::absolute` on Windows for non-absolute inputs (`C:`, `C:.`, `C:relative`, `\dir`) to apply OS current-drive/current-directory semantics, and returns `Err(())` unless the result is absolute with root. `try_resolve_potential_path` now uses this checked initial conversion and requires absolute+root before walking components. `make_absolute_preserving` remains an infallible lexical fallback; pure classification tests expanded for `C:`, `C:.`, `C:relative`; new cross-platform checked-path test and Windows-only initial drive/root-relative unit test.
   - `src/compat/version_check.rs`: `resolve_install_target` env-dir branch uses checked conversion so drive/root-relative `OPENSPEC_INSTALL_DIR` becomes absolute (raw fallback only if OS resolution fails); `InstallTarget::try_resolved_path` rejects Windows non-absolute/non-rooted target dirs before literal join, so `install_standalone` returns the existing exact refusal before spawn instead of passing/displaying a non-absolute target. Added Windows-only unit test covering `C:`, `C:.`, `C:relative`, `\dir` resolution to absolute paths.
   - `test/version.rs`: added Windows-only integration test that hard-links the Engine into a temp directory with **no sibling `openspec.exe` shim**, runs it with `OPENSPEC_INSTALL_DIR=C:.` (cwd = copied dir) and localhost-only source, and asserts exact missing-shim refusal targeting the resolved absolute path, exit 1, no shim created and no live network.

3. **N1 false `--allow-unknown` hint for runtime containers**
   - `src/compat/config_cmd.rs`: computes `runtime_container = contains_runtime_managed_paths(key)` before validation and suppresses the `Pass --allow-unknown to bypass this check.` hint whenever the key is runtime-managed or a runtime container; ordinary unknown keys still print the hint.
   - `test/i18.rs`: container-object rejection test now also covers no-`--allow-unknown` attempts asserting rejection, no hint, and byte-identical config; separate assertion confirms an ordinary unknown key without bypass still prints the hint.

## Red/green observations

- Review-05 red (inherited): copied-engine test failed **3/12** stress runs with `ExecutableFileBusy` and the first full suite run failed 77/1; final stress **15/15** and full run **1096/0** green after the hard-link + bounded retry fix.
- No post-change compile/test red in this batch; initial targeted `bin`/`i18`/`version` run passed, followed by all final gates.

## Checks actually executed (final snapshot)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS (exit 0) |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | PASS (exit 0) |
| `cargo test --locked --test i18` stress ×15 | PASS — all 15 runs 78 passed, 0 failed |
| `cargo test --locked` | PASS (exit 0) — 29 suite/bin results, **1096 passed, 0 failed** (286 bin unit, 78 `test/i18.rs`, 9 `test/parity.rs`, existing suites) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | PASS (exit 0) — 9 passed |
| `python3 -m unittest discover -s scripts/tests` | PASS (exit 0) — 258 tests OK (skipped=6) |
| `bash scripts/verify.sh` | PASS (exit 0) — plugin metadata, 957 Markdown/2658 links/27 version checks 0 issues, 66 inventory files, 20 eval cases, scripts/unit/node suites, diff check |
| `python3 -m py_compile test/differential.py` | PASS (exit 0) |
| `git diff --check` | PASS (clean) |
| `git diff -- Cargo.lock` | empty (unchanged) |

Isolated temp HOME/XDG and fake transport/subprocess fixtures; no live network used. Linux PTY `script(1)` available; `test/i18.rs` is POSIX-gated.

## Gaps and remaining risks

- Native Windows runtime was not executed locally. The Windows-only drive/root-relative resolution tests, junction/reparse handling and missing-shim collision integration test compile/clippy under `x86_64-pc-windows-msvc` but rely on Windows `std::path::absolute`/current-drive semantics and remain to be executed by native Windows CI/verification.
- Windows drive/root-relative resolution preserves fail-closed behavior if OS resolution fails; virtualized/substituted drive edge cases and inaccessible current-directory cases would surface as pre-spawn refusal.
- No live network, upstream installer, GitHub/PostHog/`gh`, developer acceptance or publication verification. Markdown count still varies with run evidence (957 at this run); final proof should use latest output or avoid a brittle static count. Contract/overlay/baseline/run-record reconciliation remains orchestrator/acceptance work.

## PDSA summary

- **Plan:** Read `review-i18-05`/`verify-i18-05`; target the copied-engine ETXTBSY race, Windows initial drive/root-relative target resolution/fail-closed path, and runtime-container hint; add focused tests + stress loop and run all gates.
- **Do:** Implemented hard-link/fallback + bounded spawn retry; checked absolute conversion and non-absolute target rejection; Windows unit/integration tests; container hint suppression and tests; ran stress and gates.
- **Study:** 15/15 repeated `i18` runs passed (vs prior 3/12 ETXTBSY failures), full suite 1096/0 and all static/script gates green; no new failures.
- **Act:** Candidate ready for fresh verification/review; report records remaining Windows-runtime and acceptance limits.

## Lesson candidates (English)

- **Context:** Tests executing a private copy of the binary under parallel `cargo test`. **Evidence:** Copying an executable into a temp path then immediately spawning it raced parallel forks and produced intermittent `Text file busy` (3/12 stress runs; one full-suite failure); switching to a hard link to the original executable and adding bounded retry on `ExecutableFileBusy` yielded 15/15 clean stress runs and a green full suite. **Cause confidence:** High. **Correction/result:** `link_or_copy_test_executable` + `output_with_exec_busy_retry`; executable bit preserved; source binary untouched. **Prevention:** Prefer hard links (or reuse the original path) for executable test fixtures, and add a bounded retry for `ExecutableFileBusy` as a fallback when copies are unavoidable. **Limits:** Hard links require same filesystem; fallback copies still rely on retry/backoff.
- **Context:** Resolving user-supplied initial filesystem paths on Windows. **Evidence:** `Path::is_absolute` is false for drive-relative `C:`, `C:.`, `C:relative` and root-relative `\dir`; naive `cwd.join` can replace the base or leave a non-absolute target, bypassing canonical collision checks. **Cause confidence:** High (source/platform docs + review repro); native runtime unverified. **Correction/result:** Fallible absolute conversion uses OS semantics for non-absolute Windows inputs, verifies rooted absolute output, rejects non-absolute target dirs in `try_resolved_path`, and fails closed before spawn; tests cover forms. **Prevention:** Apply the same shape validation/fail-closed resolution to initial user-supplied paths as to symlink targets; never compare/display/install a non-absolute safety target. **Limits:** `std::path::absolute`/GetFullPathName semantics on Windows need native CI confirmation.
- **Context:** CLI bypass hints with reserved-container guards. **Evidence:** `config set telemetry ...` without `--allow-unknown` printed a bypass hint even though `--allow-unknown` could not bypass the runtime-container rejection; suppressing hints for non-bypassable reserved/container guards preserves accurate guidance for ordinary unknown keys. **Cause confidence:** High. **Correction/result:** Container/prefix guard suppresses hint; tested with and without bypass and ordinary unknown hint retained. **Prevention:** Only emit "pass flag X" hints when flag X actually changes the outcome for that input class. **Limits:** Reserved container/key list must stay synchronized with runtime-managed telemetry keys.
