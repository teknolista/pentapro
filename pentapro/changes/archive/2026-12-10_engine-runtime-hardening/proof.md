# PROOF — evidence and gates

| Gate | Scope | Meaning | State |
| --- | --- | --- | --- |
| I11-SPEC | Contract | Five pillars and the behavior/oracle matrix are reviewable and cover I11 | Passed — see `docs/agents/runs/engine-runtime-hardening/spec-review-i11.md` |
| I11-WIN-LINK | Portability | Windows hard-link guard is handle-based, fail-closed and tested | Passed — CI run 48630821476 (`windows-2022`): `hard_link_guard_refuses_two_links_and_symlinks` and `windows_helpers_refuse_two_links` ok |
| I11-WIN-TREE | Portability | Windows tree termination is absolute, bounded and tested with readiness/positive control | Passed — CI run 48630821476 (`windows-2022`): `delayed_grandchild_tree_is_terminated` ok; System32 resolution and failed-helper tests ok |
| I11-JSON | Robustness | Depth 128 accepted; 129 rejected; caller probes: run save --input → invalid_content/1; events append --input → invalid_content/1 (history → events_invalid); task plan update --input → plan_invalid/1; tdd record --receipt → tdd_receipt_mismatch/1 (history → tdd_invalid_phase) | Passed (source) — `implementation-evidence.md` |
| I11-CLI | Compatibility | Missing `--run-id` exits 2 for the listed run forms | Passed (source) — `implementation-evidence.md` |
| I11-RCP | Robustness | Unique receipt temp + cleanup; `--repo` validation without path change | Passed (source) — Linux unit/CLI evidence |
| I11-REG | Regression | No schema/format/dependency change; Linux/macOS/Windows gates pass | Passed (source) — cargo test, strict parity, `scripts/verify.sh` |
| I11-VERIFY | Acceptance | Independent verifier report on the fixed source snapshot | Passed (`i11-verify-03`): no blocking findings; Windows/CI tracked by their own gates |
| I11-REVIEW | Acceptance | Independent reviewer report on the fixed source snapshot | Passed (`i11-review-03`): no blocking findings; Windows rows unverified |
| I11-CI | Regression | CI green on the three certified targets; Windows journey actually executed | Passed — run 48630821476: `ubuntu-24.04` x86_64, macOS 26.7.3 arm64 and `windows-2022` x86_64 all green; see `docs/agents/runs/engine-runtime-hardening/ci-i11-01.md` |

## Test plan

- `test/windows_journeys.rs`: hard-link one/two-link/symlink black-box cases; delayed-grandchild with readiness marker, PID, post-kill wait ≥2× delay and longer-timeout positive control; copied `cmd.exe` named `taskkill.exe` is not used. The negative case uses a 12 s final-marker delay, a 6 s receipt timeout, a 4 s readiness deadline and a 25 s post-kill wait, so the marker cannot be written before the kill. Query-failure uses a `#[cfg(all(test, windows))]` unit test in `src/platform.rs` with an invalid/closed handle; the symlink case records the Windows privilege or a junction fallback, and unavailable privilege blocks I11-WIN-LINK. The hard-link migration gate is two-sided: old `single_link(` empty/Unix-only; new helpers show 22 sites in 13 files. The failed-helper tests force `taskkill` to be unavailable and assert the direct child is reaped and `receipt exec` returns 124 within an 8 s overall check (2 s exec timeout).
- `src/receipts.rs` `#[cfg(test)] mod tests`: in-process publication with stale/same-pid temp names and cleanup after injected write/sync/link failure via a private `#[cfg(test)]` seam (Linux-only unit evidence). `test/receipts.rs` (non-Windows): black-box `--repo` existing/missing/regular-file and relative/absolute-external receipt cases.
- `src/strict_json.rs` unit tests: depth 127/128/129; representative committed records (max depth ≤5) parse.
- Caller CLI probes/codes: `run save --input` → `invalid_content`/1; `events append --input` → `invalid_content`/1 (existing history read → `events_invalid`); `task plan update --input` → `plan_invalid`/1; `tdd record --receipt` → `tdd_receipt_mismatch`/1 (existing history read → `tdd_invalid_phase`).
- `test/run_state.rs`: missing `--run-id` exits 2 for `run init/check/save/status/reconcile`; `run init` supplies `--objective`.
- Existing tests: all Rust tests, strict parity, `scripts/verify.sh`, collection validation and plugin check.
- Call-site inventory (two-sided gate): `grep -rn "single_link(" src` is empty or only the documented Unix-only body; `grep -rn "single_link_path\|single_link_file" src` shows the 22 migrated consumer sites in 13 files; no Windows metadata-only no-op remains.

## Evidence expected

- Test names and actual commands with exit codes.
- Linux and Windows-target fmt/clippy/check output.
- Windows journey run ID and the readiness/positive-control evidence.
- `cargo test --locked` count; strict parity 290/92/241/0; the committed-record depth measurement over `docs/agents/runs/**/run.json` and `pentapro/proof/parity-ledger.json` (max ≤5) and the unrelated fixture depth 10 (not parsed). `pentapro/proof/parity-probes.json`, run `performance.json` and `advisory-*.json` are not `strict_json` inputs; if included, they are measured separately. Record the exact file list/command and maximum in verification.
- Independent verifier/reviewer reports naming the tested `HEAD` and source hash.
- CI run IDs for the three targets.

## Limits

Windows is the only evidence for link/process behavior; Linux tests cannot see `cfg(windows)` code. The Windows journey is a hard gate: an unavailable runner leaves I11-WIN-LINK/I11-WIN-TREE/I11-CI `unavailable`, never a pass. This increment was first accepted with those rows unavailable as a declared [developer deviation](change.md) and the deviation was closed by CI run 48630821476, which executed `test/windows_journeys.rs` on `windows-2022` (3/3) and passed the Linux and macOS jobs. The claim remains scoped to those runners: Windows Server 2022 x86_64, no 32-bit or other Windows versions, and no guarantee against processes that deliberately escape the tree. Final temp removal after a successful hard link is best-effort; a removal failure may leave a temp but does not invalidate the target. The JSON bound and taskkill fallback are documented behavior, not universal security guarantees. No I12 durability or TOCTOU claim is made. No Engine `events summary` change is included.
