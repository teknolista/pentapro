# I11 implementation evidence (local)

Snapshot: working tree at `HEAD 5eb71a91c6eebc6f67f8c50604ba7e3d0e5e1ab9` plus the
uncommitted I11 change. No commit, push, tag, release or deployment was performed.

## Implemented behavior

| Requirement | Change |
| --- | --- |
| I11-R1 | `src/platform.rs`: removed the Windows metadata no-op. `single_link_path(path, metadata)` keeps Unix `metadata.nlink()` and, on Windows, opens with `FILE_READ_ATTRIBUTES` + `FILE_FLAG_OPEN_REPARSE_POINT` + `FILE_FLAG_BACKUP_SEMANTICS` and queries `GetFileInformationByHandle`. Reparse points and `nNumberOfLinks != 1` return `Ok(false)`; open/query failure returns `Err` (fail closed). `single_link_file` queries an open handle. `PlatformOpenOptions::nofollow()` sets the reparse flag on Windows. All 22 guarded call sites migrated. |
| I11-R2 | `src/receipts.rs`: Windows timeout termination resolves `%SystemDirectory%\taskkill.exe` with `GetSystemDirectoryW`, invokes `/PID <id> /T /F` with `CREATE_NO_WINDOW`, null stdio and a neutral working directory, bounds the helper to 5s, then always calls `child.kill()` so the direct child cannot keep `wait()` blocked. |
| I11-R3 | `src/strict_json.rs`: `MAX_DEPTH = 128`; arrays/objects deeper than 128 return `JSON nesting exceeds 128`; caller codes unchanged. |
| I11-R4 | `src/run_state.rs`: missing `--run-id` on `run init/check/save/status/reconcile` is `usage_error` and exits 2. |
| I11-R5 | `src/receipts.rs`: publication temp embeds pid, `SystemTime` nanoseconds, an atomic counter and the target name; `create_new` retries up to 32 times; a drop guard removes the temp on write/sync/hard-link failure. Hard-link publication and no-overwrite are unchanged. |
| I11-R6 | `src/receipts.rs`: `verify` validates `--repo` as an existing directory before the receipt; path resolution stays cwd-based. |

## Commands and results (actually executed)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 (type-check only; no Windows execution) |
| `cargo check --all-targets --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo test --locked` | all suites ok: 215 unit tests plus every integration suite (cli 12, closeout 35, compat 48, completions 11, config_profile 8, delivery 2, events 8, i8 29, integrations 118, parity 1, plan 20, receipts 15, run_state 18, store_mutate 32, store_setup 23, tdd 8, version 7, view 15, windows_journeys 0 on Linux, workset_open 10, worksets 17) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 1 passed |
| `bash scripts/verify.sh` | exit 0 (collection validation 0 issues, plugin check, evals, Python/Node suites, `git diff --check`) |

## Behavioral probes

| Probe | Exit | Code |
| --- | --- | --- |
| `run init --objective x` (no `--run-id`) | 2 | `usage_error: --run-id required` |
| `run check` (no `--run-id`) | 2 | `usage_error: --run-id required` |
| `run save --input x --expect-version 1` (no `--run-id`) | 2 | `usage_error: --run-id required` |
| `run status` (no `--run-id`) | 2 | `usage_error: --run-id required` |
| `run reconcile` (no `--run-id`) | 2 | `usage_error: --run-id required` |
| `run save --run-id deep --input deep.json` (129 nested) | 1 | `invalid_content: JSON nesting exceeds 128` |
| `run save --run-id deep --input deep128.json` (128 nested) | 1 | `run_not_found` (parse accepted; the run does not exist) |
| `receipt verify --repo ./missing --receipt r.json` | 2 | `usage_error: --repo must be an existing directory` |
| `receipt verify --repo . --receipt r.json` (invalid receipt) | 1 | `invalid_content: Invalid fields: receipt` |

## Call-site inventory (two-sided)

- `grep -rn "single_link(" src` outside `src/platform.rs`: none.
- `grep -rn "single_link_path(\|single_link_file(" src` outside `src/platform.rs`: 22 consumer sites in 13 files.
- `src/platform.rs` retains one documented `#[cfg(unix)] fn single_link` helper and the Windows handle functions.

## Tests added

- `src/platform.rs`: Unix one-link/two-link path and file helpers; Windows null-handle query through the production query helper is refused; Windows two-link path and handle helpers refuse (`cfg(windows)`).
- `src/strict_json.rs`: 127/128 accepted, 129 rejected, for arrays and objects.
- `src/receipts.rs`: stale old-style temp does not block publication; write/sync/hard-link failures leave no temp (`cfg(unix)`); Windows failed helper reaps the direct child and `receipt exec` returns 124 and still publishes (`cfg(windows)`).
- `test/run_state.rs`: missing `--run-id` exits 2 with `usage_error` for the five forms.
- `test/receipts.rs`: `--repo` existing/missing/regular-file/both-missing; relative receipt resolves from cwd with a different `--repo`; absolute external receipt.
- `test/windows_journeys.rs`: one/two-link and symlink/reparse guard cases; delayed-grandchild timeout with readiness, PID, post-kill wait >= 2x the delay (12 s delay, 6 s timeout, 25 s wait) and a 30 s positive control; decoy cwd `taskkill.exe`.

## Fix batch after independent review `i11-review-01`

- B1: negative-oracle timings corrected (marker delay now exceeds the timeout).
- N1: cwd-vs-`--repo` and absolute-external receipt tests added.
- N2: the Windows query helper is exercised by the production path; two-link handle test added.
- N3: exec-level failed-helper test asserts 124 and receipt publication.
- N4: the temp guard is armed only after a successful `create_new`.
- N5: `taskkill` always gets a temp-directory working directory.
- B2 (second review round): the exec-level Windows test canonicalizes its temp repo before calling `exec`, because Windows canonicalization yields a verbatim `\\?\` path; the failed-helper seam is a thread-local instead of a process environment variable; a Windows test asserts the production `taskkill` resolution is an absolute System32 path; the journey timeout is 6 s for a 2 s readiness margin.

## Limits (not verified here)

- The Windows journeys in `test/windows_journeys.rs` were **not executed**: this host is Linux. Their only evidence is cross-target compilation and clippy. `I11-WIN-LINK` and `I11-WIN-TREE` remain `unavailable` until a Windows runner executes them.
- The failed-helper path is covered by Windows unit tests: the direct-child reap and an exec-level 124 with receipt publication. The delayed-grandchild journey is the integration oracle and did not run here.
- Receipt temp/cleanup evidence is Linux unit evidence only.
- Because `taskkill` now runs with a temp-directory cwd, the project-cwd `taskkill.exe` decoy no longer covers inherited-cwd lookup; the absolute-path guarantee rests on source inspection plus the Windows `resolved_taskkill_is_system_absolute` test.
- No CI run exists; publication is not authorized.
- Independent verification `i11-verify-01` returned **Incomplete** (no blocking source defect; Windows/CI/reviewer gaps); see `verify-i11-01.md`.
- Independent review `i11-review-01` returned **Changes requested** (B1 timing oracle). The fix batch (B1, N1–N5) is applied; see `review-i11-01.md`.

## Closeout (2026-12-10)

- `i11-review-02` found B2 in the new Windows exec-level test (non-canonical temp parent); the fix batch canonicalized the temp repo, replaced the process-global seam with a `#[cfg(test)]` thread-local, added the System32 resolution test and moved the journey timeout to 6 s. See `review-i11-02.md`.
- `i11-verify-03` and `i11-review-03` returned **no blocking findings** on source `05804bfc…`; see `verify-i11-03.md` and `review-i11-03.md`.
- The developer accepted the increment on 2026-12-10 with `I11-WIN-LINK`, `I11-WIN-TREE` and `I11-CI` unavailable (declared deviation). The change is archived at `pentapro/changes/archive/2026-12-10_engine-runtime-hardening/`. No tag, release or deployment was performed.
- CI run 48630821476 closed that deviation the same day: the `windows-2022` job executed `test/windows_journeys.rs` (3/3 — `native_windows_journey`, `hard_link_guard_refuses_two_links_and_symlinks`, `delayed_grandchild_tree_is_terminated`) and the Windows-only unit tests (`windows_helpers_refuse_two_links`, `taskkill_resolution_is_absolute_system32`, `failed_helper_still_kills_the_direct_child`, `failed_helper_receipt_exec_returns_124`) passed; the `ubuntu-24.04` and macOS arm64 jobs were green. See `ci-i11-01.md`.
- Remaining scope limits: the Windows claim covers Windows Server 2022 x86_64 only; 32-bit Windows, other Windows versions, Windows receipt temp-path behavior and processes that deliberately escape the tree remain unverified.
