# I12 independent verification — round 7

Invocation: `i12-verify-07`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree (change archived); `source` `7826e4d4df79fac5b1382cccceb9de84403cc46cacac8b96abd64659ead68a20`; `change` `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` (empty, archived); `all` `1a9d45af44dbb590b7521b875b02c80ed38da005a98c21dffa7b5b4e8d0622e2`.

Verdict: **PASS WITH NON-BLOCKING findings.** No blocking finding, no fingerprint drift. The three round-7 oracle strengthenings are genuine and pass; the archive move and baseline consolidation are consistent.

## Commands executed

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo test --locked` | 678 passed, 0 failed, 0 ignored (22 suites; unit 221, closeout 43, i8 41) |
| Focused oracle runs (multi-file, modify, two-link) | all pass |
| `cargo clippy --all-targets -- -D warnings` | exit 0 |
| `cargo check --tests --target x86_64-pc-windows-msvc` | exit 0 |
| `cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 1 passed |
| `bash scripts/verify.sh` | exit 0; 762 Markdown, 2523 links/anchors, 27 version checks, 0 issues |
| `python3 scripts/validate_collection.py` | exit 0 |
| `run_state.py check` | exit 0 |

## Confirmed

1. The multi-file crash test asserts, before recovery in both directions: first file at staged `after` bytes, second target absent, journal `applying`.
2. The modify crash matrix uses a `0o600` fixture and asserts `0o600` after complete and rollback, so a `0o644` fallback fails.
3. The two-link cleanup unit asserts the foreign target bytes stay `planned` after an identity-mismatch refusal.
4. The active change directory is absent; the archive holds the seven records and 178 relative links plus 45 anchors resolve; roadmap/index/baseline links point to the archive.
5. No passed-CI claim; `i12-ci` is `unavailable` as a declared deviation until the published revision exists.

## Non-blocking

- Archive prose claimed publication before the operation was confirmed; corrected to "publication authorized, recorded in the run".
- The run record task evidence path and archived `process.md` still named the pre-archive path; corrected.
- `proof.md` preamble understated the multi-file pre-recovery assertion; corrected.
- Round-6 proof rows named `94c2b965`; the final rows now name `7826e4d4` with the round-7 reports.

## Unverified

AC9 CI (Linux/macOS/Windows) remains the declared deviation and closes on the published commit; Windows/macOS runtime, empirical power loss, unsupported-hard-link filesystems and the pre-I12 non-terminal setup journal remain unverified.
