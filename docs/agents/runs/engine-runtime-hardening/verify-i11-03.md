# Final verification confirmation — I11 (`i11-verify-03`)

Snapshot: source `05804bfc4c767e1c9f9a0c13eea524f3a9f7b163901748e49751bc1a7fb608dc`,
change `d68b8a47ffde404a6f644b94f8f9d026971514090048d17e9ef484120b815beb`,
all `c96858c75b083f54cf7c32fb0c0bb950241337a1b6bf5a0d8cf60935776afe77`.

## Verdict

**No blocking findings on this snapshot.** The fix batch preserves the earlier
verified behavior and the new or changed tests are non-vacuous. Acceptance
remains blocked only by the Windows journeys and CI, which have their own gates.

## Confirmations

- Guard inventory 22 sites / 13 files; no old `single_link(` outside `src/platform.rs`.
- `MAX_DEPTH = 128`; five `run` forms exit 2; `--repo` validated before the receipt.
- `TempGuard` armed after `create_new`; publication tests pass.
- cwd-vs-`--repo` and absolute-external receipt tests would fail on a wrong rule.
- Windows query seam uses the production helper; two-link test exists.
- Thread-local `#[cfg(test)]` failed-helper seam; exec-level test asserts 124 and
  receipt publication; `System32` resolution test exists.
- Journey timing 12/6/4/25/30 is arithmetically sound; the negative oracle cannot
  false-pass.
- No dependency, schema, CLI-surface or parity change.

## Gates

`cargo test --locked` (215 unit, receipts 15, all suites), strict parity,
Linux and Windows-target clippy, Windows-target check, `cargo fmt --check` and
`scripts/verify.sh` all pass.

## Remaining NOT VERIFIED

- I11-WIN-LINK-01..03 and I11-WIN-TREE-01..03: Windows journeys not executed.
- I11-REG-03 / I11-CI: no CI run.
- macOS runtime and Windows temp-path behavior: not verified / not claimed.
