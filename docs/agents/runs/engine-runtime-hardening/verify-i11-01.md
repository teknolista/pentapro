# Independent verification — I11 (`i11-verify-01`)

Reviewed snapshot: `HEAD 5eb71a91c6eebc6f67f8c50604ba7e3d0e5e1ab9` with the
uncommitted I11 change. Source `85e40917b87e93400da8bb61dd783a1f42da48a1d0d4e6ac6f049bc4624338b3`,
change `6a39500dc4728783ec913deb9a8d6abec97f2217f96d81f3c18436c6599a8359`,
all `2eceb8cd2bf4cdce03a342cecca9f0481da2673d209880c99263393ebf858af4`.

## Verdict

**Incomplete** — no blocking source defect was found and every safe Linux gate
passed, but acceptance cannot complete without the Windows journeys, CI evidence
and the independent reviewer report. Verifier-executed probes covered the caller
error codes that lacked committed tests.

## Criterion results

| Criterion | Verdict |
| --- | --- |
| 1, 2 (Windows link/tree) | NOT VERIFIED: journeys cannot run on Linux; source reviewed |
| 3 (strict JSON + caller codes) | PASS: parser tests pass; all six caller probes matched by execution |
| 4 (five `run` forms) | PASS |
| 5 (receipt publication/cleanup) | PASS (Linux unit evidence) |
| 6 (`--repo`) | PASS behavior; absolute-external and `cwd != repo` cases verified by execution, not committed |
| 7 (no surface/dependency change) | PASS |
| 8 (fmt/clippy/check/test/parity/verify) | PASS |
| 9 (CI on three targets) | NOT VERIFIED: no CI run |
| 10 (verifier + reviewer) | NOT VERIFIED: reviewer half pending |

## Blocking findings (acceptance, not source defects)

- **B1** Windows journeys not executed (`test/windows_journeys.rs` is `#![cfg(windows)]`; 0 tests run on Linux). Cross-target check/clippy prove compilation only.
- **B2** No CI evidence; `i11-ci` is `unavailable`.
- **B3** Independent reviewer report absent at verification time.

## Non-blocking findings

- **N1** The four caller probes and two history-read probes are executed evidence but not committed CLI regression tests.
- **N2** `test/receipts.rs` does not cover absolute-external receipts or `cwd != repo`; both were verified by execution.
- **N3** The Windows invalid-handle seam calls the FFI directly instead of the production query helper, so a fail-open regression in the helper would not fail the test. The symlink journey is refused by the caller's `is_symlink` check, leaving the helper reparse branch untested on Windows.
- **N4** `TempGuard` is constructed before `create_new`; the `AlreadyExists` branch drops it and removes the colliding pre-existing file. The name makes a real collision practically unreachable, but the guard should be created only after a successful open.
- **N5** Traceability drift: `oracle-matrix.md` status line and `process.md` checkboxes lagged the run record; the evidence summary predated this report.
- **N6** The `i11-spec` gate hash differs from the hash named in the spec-review report; the run record states the post-review batch was status/traceability only and developer-authorized.
- **N7** The 32-attempt retry bound is source-inspected only; Windows temp behavior is explicitly not claimed.

## Coverage executed by the verifier

`cargo test --locked` (215 unit tests; all suites ok, `windows_journeys` 0), strict parity, Linux clippy, Windows-target check/clippy, `cargo fmt --check`, `scripts/verify.sh` (0 collection issues), six caller probes, receipt `--repo` cases including relative/absolute-external, depth measurement (max 5), and the two-sided call-site inventory (22 sites / 13 files).

## Limits

Windows runtime, macOS runtime and the CI matrix remain unverified. This report
is not an approval and does not cover the later fix batch.
