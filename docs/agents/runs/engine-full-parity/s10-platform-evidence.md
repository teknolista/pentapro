# S10 cross-platform increment — evidence (2026-12-09)

## Delivered

- `src/platform.rs` abstraction: single-link check, executable/mode bits, byte-preserving `OsString` conversion, `no-follow`/private open options, file identity/time tokens, and same-file comparison with Windows fallbacks.
- Removed unconditional Unix imports from `run_state`, `events`, `metrics`, `plan`, `tdd`, `closeout`, `receipts`, `host`, `setup` and `bundle`.
- `receipt exec` process handling is now cfg-split: Unix keeps signals/process groups; Windows uses `child.kill()` and reports no interruption, with no process-group claim.
- `compat/git` termination helper works on both platforms; Linux-only `ps` completion import is cfg-gated.
- CI now has native `macos-14` (arm64 assertion) and `windows-2022` jobs running `fmt`, `clippy -D warnings` and the full test suite.
- Unix-specific integration tests (I8 suite plus individual symlink/non-UTF8 tests) are cfg-gated so the Windows test binary compiles; they still run on Linux/macOS.

## Verified locally

| Check | Result |
| --- | --- |
| Linux `cargo test` | 645 passed |
| `cargo check --all-targets --target x86_64-pc-windows-msvc` | PASS |
| `cargo check --all-targets --target aarch64-apple-darwin` | PASS |
| `cargo check --all-targets --target x86_64-apple-darwin` | PASS |
| `fmt`, `clippy -D warnings`, `scripts/verify.sh` | PASS |

## Not yet done (honest status)

- The macOS and Windows CI jobs have **not been executed**; no native run ID/commit/toolchain evidence exists. Neither platform is certified by this increment.
- Windows hard-link counting is not exposed by stable std; the single-link check is a documented no-op there. Windows process-tree cleanup is `child.kill()` only, not a job object; this is recorded as a platform limit.
- I8 Unix-behaviour tests are skipped on Windows, so Windows regression coverage is the portable suite, not the full Linux suite.
- No XPLAT row is marked `implemented-pass`; G-XPLAT remains pending until native CI evidence exists.
