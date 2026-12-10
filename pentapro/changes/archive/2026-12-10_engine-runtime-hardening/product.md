# PRODUCT — Engine runtime hardening

## Purpose

Close the deterministic runtime and portability gaps left by I10 without adding a CLI surface, changing accepted record formats or taking on a new runtime dependency. I11 deliberately excludes accepted-behavior reversals and I12 transaction/race assurance.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| I11-R1 | On Windows, the managed-file guard must refuse a file with more than one hard link, fail closed when the handle query fails, and not rely on the unstable `MetadataExt::number_of_links`. Unix keeps the caller’s existing `metadata.nlink()`. | Given one-link and two-link files on Windows, when the guard checks them, then the one-link file passes and the two-link file is refused; a handle/query failure is an error, not a pass. The path helper and the Windows `nofollow` open do not follow a reparse point; a concurrent swap between the caller’s metadata check and the helper/open remains I12 TOCTOU scope. |
| I11-R2 | On Windows, a receipt timeout terminates the child and its descendants through an absolute, bounded `taskkill` invocation; `child.kill()` is applied unconditionally after `taskkill` returns for any reason, before `child.wait()`. Windows interruption remains unsupported and is stated as such. | Given a child that starts a grandchild, the grandchild writes a readiness marker and a PID, then writes a final marker after a delay; when the receipt times out after readiness, then the final marker is absent after a wait of at least twice the delay, the grandchild PID is not alive, and the direct child has exited. A longer-timeout positive control observes the final marker. |
| I11-R3 | `strict_json` rejects nesting deeper than 128 containers with a deterministic parser-level error; each caller keeps its existing error code. | Given parser input at 128 and 129, then 128 is accepted and 129 fails. Caller probes: deep `run save --input` → `invalid_content`/1; deep `events append --input` → `invalid_content`/1 (a deep existing `events.jsonl` read remains `events_invalid`); deep `task plan update --input` → `plan_invalid`/1; deep `tdd record --receipt` → `tdd_receipt_mismatch`/1 (a deep existing `tdd.jsonl` read remains `tdd_invalid_phase`). No abort or stack overflow. |
| I11-R4 | A missing required `--run-id` on the native `run` family exits with usage class 2, not `invalid_content`/1. Other required-option errors keep their existing classes. | Given `run init`, `run check`, `run save`, `run status` and `run reconcile` without `--run-id`, then each exits 2 with a usage diagnostic; `run init` also supplies `--objective` so the run-id diagnostic is isolated. |
| I11-R5 | Receipt publication uses a unique, collision-resistant temp name, retries `create_new` a bounded number of times, and removes the temp on every error path. | Given a stale old-style `.receipt-<pid>-<name>` file and a same-pid publication, then publication succeeds with a different temp name; after success or a write/sync/hard-link failure, no temp file remains. |
| I11-R6 | `receipt verify --repo PATH` is no longer nominally ignored: `PATH` must be an existing directory; missing or non-directory input is a usage error (exit 2). Relative/absolute receipt resolution stays cwd-based, so `exec` and `verify` agree; absolute external receipts remain valid. | Given an existing repo, a relative receipt and an absolute external receipt, verification succeeds; a missing path or a regular file passed as `--repo` exits 2; `--repo` does not change which relative file is opened. |
| I11-R7 | The increment adds no CLI flag, output field, record-schema field or runtime crate; accepted formats and the pinned OpenSpec facade remain unchanged. | Given the full suite and parity test, then `run.json`/`events.jsonl`/receipt formats and the facade are unchanged; `Cargo.toml`/`Cargo.lock` have no new dependency. |
| I11-R8 | Platform-gated code is compiled and linted for Windows, and the Windows journeys are executed before acceptance. A missing Windows runner blocks acceptance; it is not converted into a pass. | Given the I11 snapshot, when CI runs, then Windows target check/clippy and the Windows journey pass; if the runner is unavailable, I11-WIN-LINK, I11-WIN-TREE and I11-CI remain failed/unavailable and the change cannot be accepted/archived. |

## Acceptance criteria

1. R1 has Windows tests for one-link, two-link, symlink/reparse-point, and query-failure behavior; the symlink case records the privilege/fallback, and the query failure uses an invalid-handle unit seam. The migration gate is two-sided: `grep -rn "single_link(" src` is empty or only a documented Unix-only wrapper; `grep -rn "single_link_path\|single_link_file" src` shows the measured 22 sites in 13 files; and the Windows build fails if a metadata-only guard remains.
2. R2 has a Windows journey with a readiness marker, a final-marker negative case and a longer-timeout positive control. The post-kill wait is at least twice the final-marker delay, records the grandchild PID and asserts it is not alive. A copied `cmd.exe` named `taskkill.exe` in the project cwd must not be used; the tree is still killed, and source inspection forbids a bare `taskkill`.
3. R3 has parser boundary tests at 128/129 and the exact caller probes/codes listed in R3; representative committed records (measured maximum depth ≤5) parse under the bound.
4. R4 has CLI exit-code tests for the five `run` forms; `run init` supplies `--objective`.
5. R5 has in-process publication tests for stale/same-pid temp collisions and injected write/sync/hard-link failure in a `#[cfg(test)] mod tests` inside `src/receipts.rs`, using an internal `publish_with`/stage seam; `test/receipts.rs` stays black-box CLI for `--repo`/receipt cases. Final temp removal after a successful hard link is best-effort; the normal-success and pre-publication error cases must leave no temp, and the residual removal-failure limit is documented. The evidence is Linux-only unit evidence; Windows temp path behavior is not separately claimed.
6. R6 has tests for existing repo, missing path, regular file, relative and absolute-external receipts; the relative path still resolves from cwd.
7. R7 is demonstrated by schema fixtures, an unchanged dependency diff and strict parity.
8. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, Windows-target clippy/check, `cargo test --locked`, strict parity and `scripts/verify.sh` pass.
9. CI is green on Linux x86_64, macOS arm64 and Windows x86_64; the Windows journey is actually executed. If unavailable, the increment is not accepted and the affected row remains unverified.
10. Independent verifier and reviewer reports name the tested `HEAD` and source hash and contain no unresolved blocking finding.

## Limits

- I11 does **not** change Engine `events summary`; that would reverse accepted I6-EVENT-01/I6-EVENT-23 and requires a separate supersession change with explicit developer authorization.
- I11 does not attempt race-free TOCTOU hardening, multi-file atomicity, power-loss durability or `TX-09`; I12 is the planned owner.
- Windows process-tree termination is timeout-only and best-effort; a process that deliberately escapes the tree may survive. Windows interruption is not implemented.
- The strict JSON bound is an Engine safety limit; valid PentaPRO records are shallow and the Python helpers do not impose the same bound.
- `taskkill` is an absolute System32 executable invoked without a shell; its own execution is bounded and falls back to `child.kill()`.
- No new dependency is allowed. If the Windows handle/link-count or tree termination cannot be implemented without one, implementation stops for explicit approval.
- Declared deviation (2026-12-10): the developer accepted I11 while I11-WIN-LINK, I11-WIN-TREE and I11-CI were `unavailable`. CI run 48630821476 closed it the same day by executing the Windows journeys on `windows-2022` and passing the Linux and macOS jobs; the claim stays scoped to those runners.
