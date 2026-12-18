# I18 implementation report — invocation `i18-impl-05`

- Run: `engine-i18-network-telemetry`; role: `factory-implementer`; final small correction batch after `i18-verify-04` and `i18-review-04` both returned PASS WITH NOTES (0 blocking).
- Invocation: `i18-impl-05`; input snapshot `1a3475a4a61d0861316fbcd2cb6a7cd7484d462c3096e42270cd2ef5a9909715`; corrected source snapshot `35fda52746e2f019137f51ee94354fe6fb521e7e79096168367aaccbe68066f0`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Contracts read before editing: updated seven records under `pentapro/changes/openspec-network-telemetry/`, active overlay, `impl-04.md`, `verify-i18-04.md`, `review-i18-04.md`.
- Resulting working-tree source fingerprint (sorted modified/untracked files excluding `docs/agents/runs/`, SHA-256 over `relative-path\0bytes\0`): `28f872ece26b19103426db23bcf9dd989db3e2e08f91d1b739c59514f8d86ad0` over 71 files. `Cargo.lock` unchanged; no commit/push/archive/run-record/event/contract/overlay/baseline/README edits.

## Fixes applied

1. **Install outcome default-name decision (verify-04 N-1 / review-04 N1)**
   - `src/compat/version_check.rs`: `default_name_matches` now derives from declared configured `target.name` (case-insensitive on Windows) instead of the resolved `installed_path.file_name()`; resolved `installed_path` remains used for collision, refusal display and PATH comparison.
   - `test/i18.rs`: new `install_outcome_uses_configured_target_name_not_resolved_basename` covers (a) default name with existing symlink `installdir/openspec -> other/othername` still emitting the default outcome line, and (b) custom path-like `./openspec` and `sub/openspec` omitting all outcome lines while keeping the final line.

2. **Reserved runtime config paths under `--allow-unknown` (verify-04 N-2 / review-04 N2)**
   - `src/compat/config_cmd.rs`: `is_runtime_managed_path` rejects keys equal to or prefixed by `completionTipSeen`, `standaloneTipSeen`, `telemetry.anonymousId`, `telemetry.noticeSeen` (dot suffix) before the allow-unknown bypass; `contains_runtime_managed_paths` + early coercion check rejects any JSON-object assignment to `telemetry` (a container of reserved runtime paths) before load/write, with existing invalid-configuration-key wording and no `Pass --allow-unknown` hint. Arbitrary top-level unknown keys/objects with `--allow-unknown` remain accepted.
   - `test/i18.rs`: new `config_set_allow_unknown_rejects_runtime_prefixes_and_container_objects` covers nested prefixes, whole-`telemetry` object injections (including existing runtime fields preserved byte-for-byte), no bypass hint, and arbitrary unknown nested object acceptance.

3. **Windows resolver root-relative/reparse fail-closed edges (review-04 N3)**
   - `src/compat/network.rs`: added `WindowsTargetShape`/`classify_windows_target` distinguishing absolute, root-relative, relative and unsupported (drive-relative/malformed UNC) symlink targets; added fallible `try_resolve_potential_path` with Windows root-relative target resolution against the current resolved volume prefix/root, fail-closed `Err(())` for drive-relative/unsupported shapes, reparse/canonicalize failure and Windows symlink expansion loops; existing non-symlink components are canonicalized on Windows to follow junctions/reparse points before applying `..`. `resolve_potential_path` remains a non-fallible wrapper; `same_path_*` fall back safely.
   - `src/compat/version_check.rs`: added `InstallTarget::try_resolved_path`; `install_standalone` uses it and fails closed with the exact refusal format before spawn if resolution is ambiguous. Retained `resolved_path` wrapper for unit tests (marked `#[allow(dead_code)]`).
   - `src/compat/network.rs`: pure cross-platform unit test `windows_symlink_target_shapes_are_classified_fail_closed` covers Windows absolute/UNC/device, root-relative, relative and fail-closed drive-relative/malformed shapes. Linux symlink/`..`, missing-tail and root-clamp tests unchanged and passing.

4. **`test/version.rs` missing-home isolation (review-04 N4)**
   - Missing-home invocation now passes valid localhost-only `OPENSPEC_DOWNLOAD_URL=http://127.0.0.1:1`, the same isolated `PATH` with POSIX fake `sh` marker env, and asserts exact missing-home error, exit 1, and marker absent (no installer spawn); collision-loop isolation preserved. Updated expected shim path fallback to canonicalized engine-dir join for Windows resolver behavior.

5. **Evidence count wording (verify-04 N-3)**
   - Historical `proof.md`/`process.md`/`impl-04.md` were not edited here. Markdown file counts vary as run-evidence reports are added (this batch's `verify.sh` reported 954 Markdown files); final proof/process should avoid a brittle static count or quote the latest `verify.sh` output after final gates.

## Red/green observations

- Initial Linux/Windows clippy red: `resolved_path` became dead code after switching install to fallible `try_resolved_path`; `classify_windows_target` triggered `clippy::manual_strip`. Fixed with a documented `#[allow(dead_code)]` on the retained test helper and `strip_prefix`; all clippy gates rerun green.
- No behavioral test failures; targeted `i18` (78), `version` (7), bin unit (285) and full suite passed after corrections.

## Checks actually executed (final snapshot)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS (exit 0) |
| `cargo clippy --locked --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` | PASS (exit 0) |
| `cargo check --locked --target x86_64-pc-windows-msvc --tests` | PASS (exit 0) |
| `cargo test --locked` | PASS (exit 0) — 29 suite/bin results, **1095 passed, 0 failed** (285 bin unit, 78 `test/i18.rs`, 9 `test/parity.rs`, existing suites) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | PASS (exit 0) — 9 passed |
| `python3 -m unittest discover -s scripts/tests` | PASS (exit 0) — 258 tests OK (skipped=6) |
| `bash scripts/verify.sh` | PASS (exit 0) — plugin metadata, 954 Markdown/2658 links/27 version checks 0 issues, 66 inventory files, 20 eval cases, scripts/unit/node suites, diff check |
| `python3 -m py_compile test/differential.py` | PASS (exit 0) |
| `git diff --check` | PASS (clean) |
| `git diff -- Cargo.lock` | empty (unchanged) |

Isolated temp HOME/XDG and fake transport/subprocess fixtures; no live network used. Linux PTY `script(1)` available; `test/i18.rs` is POSIX-gated.

## Gaps and remaining risks

- Native Windows runtime was not executed locally. Windows root-relative symlink targets, drive-relative fail-closed classification, junction/reparse canonicalization and PowerShell execution remain source/compile/clippy + pure unit-test evidence only; native Windows CI/verification still required for runtime claims.
- `test/version.rs` on Windows uses a valid localhost-only installer URL and no fake `powershell.exe` executable stub (POSIX fake-`sh` marker verifies non-spawn); exact refusal/missing-home assertions and no live network are retained, but native Windows test execution is still the confirming step.
- No live network, upstream installer, GitHub/PostHog/`gh` availability, developer acceptance or publication verification was performed. Contract/overlay/baseline/run-record reconciliation and final evidence-count wording remain orchestrator/acceptance work.

## PDSA summary

- **Plan:** Read `verify-i18-04`/`review-i18-04`; inspect install outcome, config setter, resolver and test isolation paths; implement the five accepted notes with regressions and rerun all gates.
- **Do:** Changed install default-name decision to configured `target.name`; hardened runtime config prefix/container paths; added fallible Windows-target-aware resolution with fail-closed install handling; isolated missing-home install test; added tests.
- **Study:** Clippy caught two source issues (retained test helper dead-code and manual prefix strip), both fixed; all behavioral tests and final gates green (1095 passed).
- **Act:** Candidate ready for final verification/acceptance; report records Windows runtime caveats and evidence-count note.

## Lesson candidates (English)

- **Context:** Install outcome/default-name flags vs filesystem-resolved paths. **Evidence:** A default-name target symlinked to `othername` lost the default outcome line when classification used the resolved basename, while custom `./openspec` incorrectly gained it; using declared configured `target.name` preserves contract semantics while resolved path remains for collision/display/PATH. **Cause confidence:** High. **Correction/result:** `default_name_matches` derives from `target.name` (Windows case-insensitive); integration tests cover symlink default and path-like custom names. **Prevention:** Keep semantic identity/classification flags tied to user-declared configuration, and use resolved paths only for filesystem identity/comparison. **Limits:** Native Windows case-insensitivity path behavior is compile-traced only.
- **Context:** Reserved config fields under generic unknown-key bypass and container assignment. **Evidence:** Exact runtime paths were rejected but `.extra` prefixes and whole-`telemetry` JSON object assignment injected/clobbered runtime fields; prefix matching plus container-object rejection closes both paths while retaining arbitrary unknown keys. **Cause confidence:** High. **Correction/result:** Reject equal/prefixed reserved paths and object assignment to containers holding reserved paths before writing; tests verify byte preservation and unknown acceptance. **Prevention:** Validate reserved path prefixes and container-shaped writes against the reserved schema, not only exact leaf keys. **Limits:** Reserved list must be updated when runtime-managed keys are added.
- **Context:** Platform path resolution fail-closed behavior. **Evidence:** Windows symlink targets can be root-relative or drive-relative, and junctions/reparse points need existing-component canonicalization; drive-relative/malformed shapes are ambiguous without per-drive state. **Cause confidence:** Medium (source/platform semantics traced; native runtime unavailable). **Correction/result:** Fallible resolver classifies Windows target shapes, resolves root-relative against current volume root, canonicalizes existing non-symlink components on Windows, and returns `Err` for ambiguous/reparse failure; install refuses before spawn. **Prevention:** For safety paths, use a fallible resolver and treat unsupported platform shapes as refusal, not lexical fallback. **Limits:** Windows runtime behavior remains to be confirmed by native CI/verification.
