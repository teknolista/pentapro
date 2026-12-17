# Re-verification — corrected I16 (i16-verify-02)

**Verdict: FAIL** — all requested corrections B1/B2 and REV-01..08 are substantively implemented, both direct probes pass, and all executed checks pass (Linux/Windows-target compile), but one blocking platform-test portability defect remains.

- Snapshot: all `6b1cf238dce6cb732d471f3f179a8688a7525c053a19fce14b073d55bfbd921f`, source `68a7e91d417661514f53a0fc0ba5b5110a49cae82fbb447cf075327b600afae6`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`.
- Environment: Linux x86_64, Git 2.56.1, Python 3.12.6, Node v26.15.0, cargo/rustc 1.100.1, Windows target installed.
- Logs: `/tmp/opencode/i16-verify-02-logs/`, probe `/tmp/opencode/i16-repro-02.sh`.

## Checks executed (all exit 0)

fmt; `scripts/verify.sh`; full `cargo test --locked`; i16 20 passed; i14 72 passed; strict parity 7 passed; Linux/Windows clippy; Windows check-tests; `git diff --check`; dependency diff (Cargo.lock unchanged, Cargo.toml only i16 target). Direct probes: update concurrent add/remove/remove-key links all return `preset_config_changed` exact message/fix with concurrent config unchanged; cache names `PRESETS.GIT` -> `PRESETS-a47d9b6cf8ce` and `café` -> `caf--ef563da37e31`.

## Blocking finding

- **NEW-B1:** `src/compat/preset_download.rs:1258-1299` (`placement_retries_transient_errors_and_accepts_existing_target`) is not gated `#[cfg(unix)]` and uses `from_raw_os_error(1)` transient rename fixture. On Windows Rust maps raw 1 to Uncategorized, production Windows branch accepts only Win32 5/32/33, so test panics; Windows CI runs `cargo test --locked` (`engine.yml`). Fix by gating errno assertions or using cross-platform ErrorKind/Win32-consistent errors; rerun Windows CI/test after change.

## Non-blocking / verified

- Verified REV-01..08/B1/B2 implemented with regression tests; overlay mapping strict validation passes; missing global data dir fails closed; overflow separated from timeout; stale comment fixed.
- `preset add` new-default race nuance (checks current empty before line) and new `add_config_changed_error` diagnostic are intentional race-path divergences to document/accept.
- Acceptance docs/ledger/archive/records pending; coverage limits remain (no direct diffFolders profile assertion/10-attempt placement exhaustion/GIT_SSH apostrophe integration/full JSON error-shape spread; live network, native Windows/macOS runtime, differential harness unclaimed).

PDSA: corrections verified; static platform trace found remaining Windows-runtime unit-test failure. Metadata: invocation `i16-verify-02`, task `i16-t7-verify-review`, attempt 2, session `ses_d7ee92dc8ffepNmfQRGmp09Vyr`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: pair platform-specific error-code branches with cross-platform or cfg-gated fixtures and check new unit tests under all CI runtime jobs.
