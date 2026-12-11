# I12 independent review — round 3

Invocation: `i12-review-03`. Snapshot: HEAD `6a16c77654a70544c9a9318fc8b380cae0db165e` plus the I12 working tree; `source` `88a9a3eea5f6b1f89af8c8c0e73fcdf441133a6aceebf4d8fb2185f1367790e2`; `change` `051012ae7a4f3e74581889ccaaacd4b75fb3ca31418e1284d4d306512d71a9d4`; `all` `286b1a3d05840270a100b7a452d7668cc739db4a15758fd636897673ff7dab2c`.

Verdict: **PASS WITH NOTES** — no blocking functional or test-integrity findings.

## Checks executed

`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, Windows-target check/clippy, `cargo test --locked` (677 passed; unit 221, closeout 43, i8 40), strict parity, and `scripts/verify.sh` (754 Markdown, 2511 links, 0 issues; Python 223 OK/1 skip; Node OK). Fingerprints matched the packet and the run record.

## Findings

No functional regression was found in the publication, read-guard, reconciliation, move/rollback, setup-family, skip-state, directory-cleanup or debug-seam paths. Test integrity is intact: the diff removes only helper command construction, no required test or assertion, and no `#[ignore]`/skip was added.

Non-blocking notes:

1. Archive rollback in the crash matrix does not assert terminal `rolled_back`, per-file restored source bytes or a second rollback. The shared rollback/status path is covered by `closeout_interrupted_rollback_is_idempotent`, the modify/add matrices and the non-crash archive rollback test.
2. Setup refusal tests assert bytes/mode but not the post-refusal `failed` journal status; the code path was inspected and sets `failed`.
3. The before-publish external-change completion fixture (proof item 6) is source-inspected rather than separately exercised; the after-applied fixture covers the applied-target branch.
4. Evidence/docs should be refreshed at acceptance: add the setup hard-link/oversized test to the evidence inventory and update status text.

## Limits

Windows runtime, macOS runtime, power loss, unsupported-hard-link filesystems and CI run IDs remain unverified. The reviewer executed no source change and did not write shared records.
