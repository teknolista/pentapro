# Independent review — I11 (`i11-review-01`)

Reviewed snapshot: `HEAD 5eb71a91c6eebc6f67f8c50604ba7e3d0e5e1ab9` plus the
uncommitted I11 change, source `85e40917b87e93400da8bb61dd783a1f42da48a1d0d4e6ac6f049bc4624338b3`.

## Verdict

**Changes requested** — one blocking defect (B1) and six non-blocking findings.
The reviewer independently confirmed the platform FFI constants/layout, all 22
guard call sites, the strict-JSON bound, the exit-class mapping, receipt
publication/`--repo` behavior and compatibility.

## Blocking finding

- **B1 (P1)** — `test/windows_journeys.rs` produced a false oracle: the
  grandchild wrote its final marker 3 s after readiness while the receipt
  timeout was 8 s, so the marker normally existed **before** the kill. The
  negative assertion could not prove termination and was timing-flaky; the
  decoy control was masked for the same reason.

## Non-blocking findings

- **N1** The `--repo` test used the same directory for cwd and `--repo`, so it
  could not detect a wrong resolution rule; absolute external receipts were not
  exercised.
- **N2** The Windows invalid-handle seam called the FFI directly instead of the
  production query helper; the helper's reparse branch had no executed test.
- **N3** The failed-helper unit test passed a nonexistent path (helper never
  spawned), did not assert the child was alive first, and did not cover the
  exec-level 124 path.
- **N4** `TempGuard` was armed before `create_new`; on `AlreadyExists` it
  removed the colliding pre-existing file.
- **N5** `taskkill`'s working directory fell back to the inherited repository
  cwd if `temp_dir()` could not be canonicalized.
- **N6** `fail` maps every `usage_error` to exit 2 rather than only the five
  `run` sites (observable behavior matched; no regression required).

## Fix batch applied after this review

| Finding | Correction |
| --- | --- |
| B1 | Negative case now uses a 12 s final-marker delay, a 5 s timeout, a 4 s readiness deadline and a 25 s post-kill wait; positive control timeout 30 s. |
| N1 | New test runs verify from cwd A with `--repo B` and a relative receipt only in A, plus an absolute external receipt. |
| N2 | Windows query factored into `get_information(handle)`; the production helper uses it; the invalid-handle test calls it; a Windows two-link handle test was added. |
| N3 | The unit test asserts the child is alive before termination; an exec-level test forces the helper unavailable and asserts `receipt exec` returns 124 and publishes the receipt. |
| N4 | The guard is created only after a successful `create_new`; a collision leaves the foreign file untouched. |
| N5 | `taskkill` always gets `std::env::temp_dir()` as its working directory. |
| N6 | Accepted as declared behavior (only the five sites emit `usage_error`). |

Re-check after the fixes: `cargo fmt --check`, Linux and Windows-target clippy,
Windows-target check, `cargo test --locked` (215 unit + every suite),
strict parity and `scripts/verify.sh` all pass. Windows execution remains
unavailable on this host.

## Limits

Windows runtime and the CI matrix remain unverified. This report covers the
pre-fix snapshot; the fix batch needs a focused re-review.
