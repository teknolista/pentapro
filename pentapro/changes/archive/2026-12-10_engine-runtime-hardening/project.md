# PROJECT — design of I11

## Architecture

No new command family or output schema. The increment is a set of bounded corrections in existing modules:

- `src/platform.rs`: replace the Windows hard-link no-op with handle-based link counting and migrate every guarded call site. Stable `MetadataExt::number_of_links` is unavailable in Rust 1.100 (`windows_by_handle`), so the implementation uses `OpenOptionsExt`/`AsRawHandle` plus a minimal `cfg(windows)` `GetFileInformationByHandle` FFI. No new crate.
- `src/receipts.rs`: Windows timeout termination uses an absolute System32 `taskkill` path and a bounded wait; receipt publication uses a unique temp name with cleanup on every error path; `verify` validates `--repo` as an existing directory without changing path resolution.
- `src/strict_json.rs`: add a parser depth parameter and a fixed maximum of 128 nested arrays/objects with a parser-level error; callers keep their existing error codes.
- `src/run_state.rs`: missing `--run-id` for `run init`, `run check`, `run save`, `run status` and `run reconcile` returns usage exit 2 before record logic.
- `skills/software-factory/references/run-records.md`: qualify “Windows cleanup is unvalidated” to state that I11 exercises only the Rust `pentapro receipt exec` delayed-grandchild timeout; the Python helper remains POSIX-only and other Windows cleanup remains unvalidated. This is an intentional documentation edit in the I11 scope.
- I12 owns concurrent-swap/TOCTOU, `TX-09` fault injection and multi-file/power-loss durability. I11 does not claim race-freedom.

## Windows hard-link helper contract

The helper must be precise because this is a security guard:

- `single_link_path(path: &Path, metadata: &Metadata) -> Result<bool>`:
  - Unix: use the caller’s existing `metadata.nlink()`; no extra stat and no behavior change. Symlink/non-regular handling remains with the caller.
  - Windows: use the path/handle query below; the metadata argument is not used for the link count.
  - Windows: open the path with `FILE_READ_ATTRIBUTES`, share read/write/delete, `OPEN_EXISTING`, `FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS`, and no follow-through. Query `GetFileInformationByHandle`; return `Ok(false)` for a reparse point or `nNumberOfLinks != 1`; `Err` on open/query failure (fail closed). Do not use PATH/current-directory lookup. Windows `PlatformOpenOptions::nofollow()` also sets `FILE_FLAG_OPEN_REPARSE_POINT` so open-handle call sites using the platform helper do not follow a swapped link; a raw open without `nofollow` remains best-effort and I12 owns race-free TOCTOU.
- `single_link_file(file: &File) -> Result<bool>`: use `AsRawHandle` and the same query for already-open files (notably event reads); reparse points and multi-links return `Ok(false)`; query failure is `Err`.
- Remove the Windows `single_link(&Metadata)` no-op. Keep the Unix metadata logic inside `single_link_path` or a Unix-only helper; make the Windows build fail if a metadata-only link check is used.
- Call sites: 22 `single_link` calls in 13 consumer files (19 metadata, 2 opened `File`, 1 record metadata; per-file list: `events.rs` 3, `run_state.rs` 3, `plan.rs` 2, `tdd.rs` 2, `metrics.rs` 2, `closeout/mod.rs` 2, `closeout/delivery.rs` 2, plus one each in `host.rs`, `setup.rs`, `receipts.rs`, `bundle.rs`, `closeout/archive.rs`, `closeout/approval.rs`). Each must use the path helper or the file helper. The migration gate is two-sided: `grep -rn "single_link(" src` must be empty or only a documented Unix-only wrapper; `grep -rn "single_link_path\|single_link_file" src` must show the measured 22 sites in 13 files; and removing the Windows metadata arm must make any residual metadata-only call fail to compile (a `#[cfg(not(unix))]` compile guard or equivalent).
- Tests: one-link pass, two-link refusal, symlink/reparse refusal, query failure fail-closed; a black-box guard test on a managed file. Factor the handle query so a `#[cfg(all(test, windows))]` invalid-handle unit test asserts `Err`. Windows `symlink_file` needs SeCreateSymbolicLinkPrivilege (admin or Developer Mode); if unavailable, use a junction or record I11-WIN-LINK unavailable and block acceptance. Windows target check/clippy is mandatory.

## Windows process-tree contract

- Resolve `taskkill.exe` with `GetSystemDirectoryW` and join `taskkill.exe`; validate the resulting path is absolute and exists. Do not use `Command::new("taskkill")`, PATH/current-directory lookup, a shell, or string interpolation.
- Invoke `taskkill /PID <child.id()> /T /F` with `CREATE_NO_WINDOW`, null stdout/stderr, and a working directory outside the repository (system temp or System32).
- Bound the `taskkill` process itself: poll `try_wait` for at most 5 seconds; if it does not exit, kill the `taskkill` process. After `taskkill` returns for any reason (success, nonzero or timeout), call `child.kill()` unconditionally, ignoring an already-exited error, before `child.wait()`. If spawn/query fails, the same unconditional `child.kill()` applies. This prevents a failed helper from leaving `child.wait()` blocked.
- Scope: timeout only. Windows interruption handlers remain no-ops; do not claim interruption support.
- Test: a child starts a grandchild which writes a readiness marker and PID immediately and a final marker after a delay; the test observes readiness before the timeout, waits at least twice the delay after the kill, asserts the final marker is absent and the recorded grandchild PID is not alive, and confirms the direct child exited. A longer-timeout positive control observes the final marker. Place a copy of `cmd.exe` named `taskkill.exe` in the project cwd; the test asserts the tree is still killed and the cwd copy was not used. Source inspection forbids `Command::new("taskkill")`.

## Receipt temp and `--repo`

- `publish`: temp name includes `SystemTime` nanoseconds, pid, an atomic counter and the target filename; `create_new` retries up to 32 times; use a cleanup guard so write/sync/hard-link failure removes the temp. Keep the hard-link publication and no-overwrite guarantee.
- `verify --repo`: validate `--repo` before receipt existence; if supplied, require an existing directory; missing or non-directory is `usage_error` exit 2. Path resolution stays cwd-based for both `exec` and `verify`; absolute external receipts remain valid. No containment rule is introduced. Test the case where both `--repo` and `--receipt` are missing.
- Tests: in-process publication in a `#[cfg(test)] mod tests` inside `src/receipts.rs` with stale and same-pid temp names; cleanup after injected write/sync/link failure through a private `#[cfg(test)]` stage/`publish_with` seam; `test/receipts.rs` remains black-box CLI for `--repo`/relative/absolute-external receipt cases. Final temp removal after a successful hard link is best-effort; a failure may leave a temp but does not invalidate the target. The evidence is Linux-only unit evidence; Windows temp path behavior is not separately claimed.

## Strict JSON and exit classes

- `strict_json` gets `MAX_DEPTH = 128`; array/object parsing increments depth and returns a deterministic parser-level error at 129. Caller probes and codes: `run save --input` → `invalid_content`/1; `events append --input` → `invalid_content`/1 (existing `events.jsonl` read remains `events_invalid`); `task plan update --input` → `plan_invalid`/1; `tdd record --receipt` → `tdd_receipt_mismatch`/1 (existing `tdd.jsonl` read remains `tdd_invalid_phase`).
- Measured committed record depth is ≤5; the deepest unrelated fixture is 10 and is not parsed by `strict_json`.
- `run init/check/save/status/reconcile` without `--run-id` print a usage diagnostic and return 2. `run init` tests also pass `--objective` so the diagnosis is isolated. Other required-option errors keep their current classes.

## Decisions

- **I11-D-01** — No new runtime dependency; Windows link count uses minimal `cfg(windows)` FFI from a handle.
- **I11-D-02** — Windows link detection is handle-based and fail-closed; the metadata-only no-op is removed.
- **I11-D-03** — Windows tree termination is timeout-only, absolute-System32, bounded, with `child.kill()` fallback.
- **I11-D-04** — `strict_json` depth bound is 128; caller error codes are unchanged.
- **I11-D-05** — Missing required `--run-id` is a usage error (exit 2).
- **I11-D-06** — Receipt temp is unique and cleaned on every error path; `--repo` is validated but does not change path resolution.
- **I11-D-07** — TOCTOU/race, `TX-09` and durability are deferred to I12, the planned successor. The residual limits originate in accepted I9 (Windows link guard, commit `94228d1`), I6 (`strict_json`, receipt temp, `--repo`) and I7 (closeout read guards), not I5.
- **I11-D-08** — Engine `events summary` parity is out of scope; it would supersede accepted I6-EVENT-01/I6-EVENT-23 and needs its own change and explicit authorization.

## Compatibility

The pinned OpenSpec facade and ledger are untouched. Native records stay v1-compatible. Windows hard-link/process behavior becomes stricter/better on a platform that previously documented no-op/child-only cleanup. `receipt verify --repo` gains existence validation but no path-resolution change. Missing `--run-id` moves from exit 1 to the usage class 2; scripts relying on the old class must update. No schema or output field changes.

## Risks

- Windows code is invisible to Linux clippy; cross-target check/clippy and the Windows journey are mandatory.
- The hard-link call-site refactor is broad (22 calls); a missed site leaves a Windows bypass. The grep inventory and review must trace every caller.
- `taskkill` itself can hang or be replaced if not absolute; the 5s helper bound plus 1s kill/wait grace and System32 resolution are security-critical. The failed-helper test uses an 8s overall receipt timeout.
- The delayed-grandchild test can false-pass if readiness is not asserted; the readiness/positive control is mandatory.
- The strict JSON bound could reject an unusually deep external record; committed records are ≤5 and the limit is documented.
- No new dependency is available for Windows APIs; unsafe FFI must be minimal, isolated and reviewed.
