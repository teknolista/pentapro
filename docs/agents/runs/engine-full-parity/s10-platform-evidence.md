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

## Pre-certification status (superseded)

The following was the honest state before native CI ran; it is retained as
history and is superseded by the certification section below.

- ~~The macOS and Windows CI jobs have not been executed; no native run
  ID/commit/toolchain evidence exists.~~ Superseded: runs 48424795215 and
  48427361067 executed both jobs natively and are recorded below.
- Windows hard-link counting is not exposed by stable std; the single-link check
  is a documented no-op there. Windows process-tree cleanup is `child.kill()`
  only, not a job object; this is recorded as a platform limit.
- I8 Unix-behaviour tests are skipped on Windows, so Windows regression coverage
  is the portable suite, not the full Linux suite.
- ~~No XPLAT row is marked `implemented-pass`; G-XPLAT remains pending.~~
  Superseded: the XPLAT rows reference the native runs below and G-XPLAT passes.

## Native CI certification (2026-12-09)

Run: [48424795215](https://github.com/teknolista/pentapro/actions/runs/48424795215) on commit
`ce8cd2d879d95de6de012b8723bb74387748519c`; all three jobs passed.

| Target | Runner identity | Job | Result |
| --- | --- | --- | --- |
| Linux x86_64 | Ubuntu 24.04, kernel `7.0.0-1018-aws`, `x86_64`, rustc 1.100.0 | 148735388227 | fmt, clippy, `cargo test` pass |
| macOS arm64 | `macos-latest`, macOS 26.7.2, Darwin `arm64`, rustc 1.100.0 | 148735388599 | arm64 assertion, fmt, clippy, `cargo test` pass |
| Windows x86_64 | `windows-2022`, Windows 10.0.20348.5870, `x86_64-pc-windows-msvc`, rustc 1.100.0 | 148735388755 | fmt, clippy, `cargo test` and native journey pass |

The repository's hosted-runner configuration rejected the `macos-14` label as
unsupported (`macos-14-arm64-us-default`); `macos-latest` was used and the arm64
assertion plus `sw_vers` output preserve the required tier. This replacement is
recorded here and in `I9-XPLAT-02`.

### Platform test scope

- The Linux/POSIX differential `test/compat.rs`, I5 skill/profile
  `test/integrations.rs`, POSIX receipt process-group suite and I4/I5
  store/workset suites are gated off Windows because they assert POSIX links,
  home layouts and shell commands. Windows runs the remaining suite plus
  `test/windows_journeys.rs` (init/update, list/show/new/validate, context,
  doctor and receipt exec/verify).
- macOS runs under a real `/private/tmp` root (`TMPDIR`) so symlink-refusing
  receipt/root checks are not confused by `/var`; the Linux-only `script` PTY
  test is not run on macOS.
- Windows hard-link counting is a documented no-op in stable std; process-tree
  cleanup is `child.kill()` only. These are explicit limits, not certified
  POSIX semantics.
