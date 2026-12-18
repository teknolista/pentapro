# I18 fresh implementation review `i18-review-03`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-03`; input snapshot `8108784fbd8baf6bacc024095a95f7d8f7b5a9c0604aae17eb50814d7358a1b3`; reviewed source `dd02c3c93124ff8c6e12052b7c8562cc09ea78e313a2ded178a9f3811faaa2d6`; contract `56e7fe838a7eb2f208e6db136a669ba02e3903982bb6abd9938ea4c82372d9c9`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: FAIL** — 3 blocking findings (B1 P1, B2 P1, B3 P2) and 4 non-blocking findings (N1 P2, N2 P2, N3 P3, N4 P3). Read-only; no project/run-record edits; isolated probes `/tmp/opencode/i18-review-03-*`; no live network.

## Blocking findings

- **B1 [P1] Symlink + `..` install collision bypass.** `version_check.rs:662-673,865-884`, `network.rs:350-427`; test gap `test/i18.rs:3049-3101`. With copied Engine at `other/pentapro`, symlink `base/link -> other/dir`, `OPENSPEC_INSTALL_DIR=base OPENSPEC_INSTALL_NAME=link/../pentapro`, lexical collapse resolves to `base/pentapro` and misses actual OS trajectory `other/pentapro`; command exited 0 and invoked fake `sh` without refusal. Same for sibling shim and symlinked install dir + `../pentapro`. Fix: resolve literal joined path with OS symlink/`..` semantics before collision/display/PATH comparison (or reject traversal components fail-closed); add symlink+`..` Engine and shim regressions asserting zero installer spawn.
- **B2 [P1] `test/version.rs:126-159` collision test bypasses refusal on Windows and risks live PowerShell installer/network.** Hardcoded `OPENSPEC_INSTALL_NAME="pentapro"`/`"openspec"` omit `.exe`, so on Windows protected `pentapro.exe`/`openspec.exe` do not match and `run_installer` could spawn PowerShell against default raw GitHub URL. CI runs `cargo test --locked` on Windows (`engine.yml:173`). Fix names via `Path::file_name()`/`EXE_SUFFIX` from `CARGO_BIN_EXE_pentapro`, derive sibling shim; isolate test so refusal regression cannot perform live network/real installer (fake sh/PowerShell PATH fixture or safe localhost/stub source).
- **B3 [P2] `version_check.rs` unit tests fail on Windows CI.** `target_resolution_and_source_validation`/join tests at `1010-1160` use POSIX `/tmp/home`, `/lad`, `/opt/bin` with host `normalize_absolute`, yielding drive-prefixed paths on Windows vs root-relative expected. Fix cross-platform fixtures (host absolute temp paths or Windows pure join assertions, platform-gated POSIX expectations), then verify Windows-target compile/tests and CI semantics.

## Non-blocking findings

- **N1 [P2] `config set --allow-unknown` makes runtime-managed fields settable** (`config_cmd.rs:583-618`): `completionTipSeen`, `standaloneTipSeen`, `telemetry.anonymousId`, `telemetry.noticeSeen` are written via bypass despite contract “none are config set keys”. Reject known runtime-only keys unconditionally before allow_unknown; preserve arbitrary unknown bypass; add tests.
- **N2 [P2] Invalid UTF-8 config bytes lossily decoded and rewritten** (`global_config.rs:49` `String::from_utf8_lossy`): config list returns U+FFFD and config set rewrites invalid bytes; baseline treated invalid UTF-8 unreadable. Use strict UTF-8 -> `RawConfigRead::Invalid { syntax_error: false }`; add config/telemetry/tip tests bytes untouched.
- **N3 [P3] Tautological feedback unit assertion** `feedback_cmd.rs:705` `assert!(summary.chars().all(|_| true));` — replace/remove.
- **N4 [P3] Active-path locator rejection token-any based** (`test/parity.rs:393-419`; `scripts/tests/test_capability_matrix.py:674-685`): mixed stable+active token field would pass. Reject any active-path token before accepting field; add mixed stable+active negative controls for evidence/review in Rust/Python.

## Prior findings

Prior B1 classifier drift resolved; direct B2 path-like cases fixed but symlink+.. variant remains (B1 above); N1-N6 resolved except mixed-token validator hardening. Verified snapshot/state matches; run_state check exit 0; git diff clean; Cargo.lock empty; Cargo.toml only `[[test]] i18`.

## Checks actually run

- `cargo test --locked --test i18` 71 passed; `cargo test --locked --test version` 7 passed; `cargo test --locked --bin pentapro` 281 passed on Linux; strict parity 9 passed; script parity/matrix subset 35 OK/5 skipped; isolated action probes 58/58; symlink+.. collision bypass probe confirmed; config allow-unknown/invalid-UTF8 probes confirmed.
- Not run: full all-suite `cargo test`, full scripts tests 258, verify.sh, clippy/check rerun, Node differential, native Windows/macOS runtime, live network.
- Limits: Windows findings source/contract-traced (native Windows unavailable); no live network; baseline reference stale acceptance-only.

## PDSA / lessons

- Plan: read contract/overlay/reports; inspect full diff; trace hooks/install safety/telemetry/config/tests/parity; run focused tests/probes.
- Do: focused suites/probes reproduced symlink+.. bypass and config edge defects.
- Study: prior B1/direct B2 resolved; symlink-aware resolution and Windows-ci test/unit portability remain blocking; bounded config/test notes remain.
- Act: read-only FAIL report; correction batch required then fresh re-review.
- Lesson candidates: separate lexical display normalization from OS symlink/`..` safety resolution; derive platform executable names and safe installer fixtures in cross-platform tests.
