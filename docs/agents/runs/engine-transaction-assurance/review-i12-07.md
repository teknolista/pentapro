# I12 independent review — round 7

Invocation: `i12-review-07`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree (change archived); `source` `7826e4d4df79fac5b1382cccceb9de84403cc46cacac8b96abd64659ead68a20`; `change` `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (empty, archived); `all` `1a9d45af44dbb590b7521b875b02c80ed38da005a98c21dffa7b5b4e8d0622e2`.

Verdict: **PASS WITH NON-BLOCKING findings.** No blocking finding, no fingerprint drift, no test weakened or removed.

## Checks executed

`cargo fmt --all --check`, Linux clippy, Windows-target check/clippy, `cargo test --locked` (678 passed; unit 221, closeout 43, i8 41), strict parity, `scripts/verify.sh` (762 Markdown, 2523 links, 0 issues), `run_state.py scope/check` and `git diff --check` all pass. The archive move, the baseline mechanism text and the absence of CLI/schema/dependency changes were inspected.

## Oracle strength

1. The multi-file test asserts the pre-recovery first-file/second-absent/`applying` state in both directions; a seam firing at the wrong boundary fails.
2. The modify matrix proves mode preservation with a non-default `0o600` fixture; a `0o644` default fails.
3. The two-link unit asserts the foreign temp survives and `other.txt` still reads `planned` after the refusal.

## Non-blocking

- Closeout prose claimed publication before the operation was confirmed; the orchestrator corrected it to "publication authorized, recorded in the run".
- The run-record task evidence path and one archived `process.md` code span named the pre-archive path; corrected.
- The `proof.md` preamble understated the multi-file pre-recovery assertion; corrected.
- Rows for the final verification/review now name round 7 on `7826e4d4`.
- Residual mode coverage: a hypothetical hardcoded `0o600` in `publish_replace` would still pass; source inspection confirms the caller's mode is used. Accepted as a non-blocking residual rather than invalidating the frozen source with another round.

## Limits

AC9 CI remains the declared deviation and closes on the published commit. Windows/macOS runtime, empirical power loss, unsupported-hard-link filesystems and the pre-I12 non-terminal setup journal remain unverified. No mutation testing was performed.
