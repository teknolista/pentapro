# I8 independent verification report — final PASS (`verify-i8-09`)

- Run: `engine-host-automation`; reviewer role: `factory-verifier`; read-only.
- Verified snapshot: HEAD `d4ed94330592ce364e721a1a6595c4fbb9c94890`; `source` `36bae45d4a32109c7878f8410588a34d996681c9e6fddb05f1696eb04adb731b`; `all` `ffad0708e624f8e0975559c2829911ed336191f25949b443a8006b5309797cb8`.
- The history below preserves the earlier rounds and their own snapshots; the final PASS applies to the snapshot above.
- Final verdict: **PASS**, no residual blocking finding. Final checks: 20 suites / 621 tests, `verify.sh` rc 0, I1–I7 regression green.

## History

| Round | Invocation | Verdict | Blocking findings |
| --- | --- | --- | --- |
| 1 | `verify-i8-01` | FAIL | B1 symlinked setup target parent, B2 symlinked host catalog, B3 symlinked metrics run dir, B4 failed-vs-applying journal, B5 rollback tamper check, B6 multiline metadata |
| 2 | `verify-i8-02` | FAIL | R1 setup run-directory read/lock escape; N1 human finding role |
| 3 | `verify-i8-03` | FAIL | R2 setup journal subpath containment |
| 4 | `verify-i8-04` | PASS WITH NOTES | N2 journal-derived reads in the apply verification loop (read-only) |
| 5 | `verify-i8-05` | FAIL | N2 final-component symlink on a journal action path (false complete) |
| 6 | `verify-i8-06` | **PASS** | none |

All blocking findings were corrected and covered by regression tests; the final round re-ran every prior reproduction plus adjacent path probes.

## Final PASS on the review-fixed snapshot (`verify-i8-08`)

After the independent review's blocking B1 and notes were fixed, verification rounds 7–8 re-ran on source `33a3c77ebaaba12bc6573982cc009fe90f02252f98c0d10488805cd3ebb5a80f` (all `5efeaa61ea91f275f24ff2e2b128e6fb1078ba85c68c291fdc4c08e30863ccca`). Round 7 returned PASS WITH NOTES because the claimed N8 human-output sanitization was absent; it was implemented with `factory::plain` and independently confirmed in round 8. Final verdict on that snapshot: **PASS**, 20 suites / 620 tests, `verify.sh` rc 0, I1–I7 regression green.

## PASS after review round 2 (`verify-i8-09`)

On source `36bae45d4a32109c7878f8410588a34d996681c9e6fddb05f1696eb04adb731b` (all `ffad0708e624f8e0975559c2829911ed336191f25949b443a8006b5309797cb8`), verification returned **PASS**: empty `ensure_lines` is rejected at plan validation, and five non-empty/no-op action variants (new lines, already-present lines, absent target, empty source, byte-identical target) retry idempotently with zero writes. Full regression green; 20 suites / 621 tests; `verify.sh` rc 0.

## Final evidence

- N2 forms (`../` path, inside-root symlink, outside content matching `after_sha256`, `../` backup, symlink backup) all return `unsafe_path` and leave the journal `failed`.
- B1–B6, R1, R2, N1, symlinked/hard-linked `run.json`, the nine non-blocking items, and the adjacent `backups`/`staged`/`authorization.json`/`.gitignore`/`journal.json`/`metrics.jsonl` probes pass.
- `cargo fmt --all --check` rc 0; `cargo clippy --locked --offline --all-targets -- -D warnings` rc 0; `cargo test --locked --offline` 20 suites / 617 tests; `bash scripts/verify.sh` rc 0 (651 Markdown, 1969 links, 26 versions, 0 issues); `git diff --check` rc 0.
- I1–I7 regression suites pass.

## Limits

- Linux runtime only; no cross-platform, live host discovery, model availability, network, legal-license or provider-cost verification.
- The verification role did not edit the repository; effects were limited to ignored `target/` output and scratch fixtures under `/tmp/opencode`.
- Verification is not developer result acceptance or publication authority.
