# Final re-review — I16 (i16-review-03)

**Verdict: PASS WITH NOTES** — no blocking findings remain. NEW-B1 and I16-REV2-01/02/03 are resolved with regression tests; all prior findings (REV-01..08, verifier B1/B2) remain resolved. One non-blocking P3 regex-parity edge remains plus normal platform/live-runtime limits.

Snapshot: all `87bb5ad11602a28a27d7d4dd72ba8fc6bd4f4920e1eca5dcaf032ec5b4258f4a`, source `a957442119fb249edf7290da68eaff3c4a8a36a107dddc1b7bc74dfc8715b795`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`.

## Findings resolved

- **NEW-B1:** placement test now uses cross-platform ErrorKind fixtures; raw Unix/Win32 codes gated; Windows-target compile/clippy/check tests pass (native Windows runtime not executed).
- **REV2-01:** `file://` origin hint regression fixed by URL-like + scp-like fallback in `repo_name_from_git_url`; root unit and i14 integration tests pass, CLI probe returns origin-match hint.
- **REV2-02:** astral cache name uses UTF-16 code-unit replacement/truncation; probe `😀-repo` matches `---repo-<hash>`.
- **REV2-03:** `diff_folders` classifies overflow/killed before accepting exit-1 diff; classification tests pass.
- Earlier REV/B findings remain resolved.

## Non-blocking

- **I16-REV3-01 (P3):** `git::repo_name_from_git_url` scp-like regex uses Unicode-aware Rust `\w` while upstream JS `\w` is ASCII, so exotic non-ASCII scp-like origins (e.g. `git@café.com:user/repo.git`) may falsely match a store origin hint. Impact limited; valid preset URLs unaffected. Suggested `(?-u:\w)` or explicit ASCII class plus fixture; recorded as note for acceptance.

## Checks/limits

All executed gates passed: fmt, git diff --check, Linux/Windows clippy, Windows check-tests, full cargo test (242 unit, 20 i16, 73 i14, all suites), strict parity 7/7, Python script tests 22/1 skip, `scripts/verify.sh` 245/2 skip, dependency diff. Not run/claimed: live network/auth, native Windows/macOS runtime, differential harness, full per-command JSON error-shape spread, 10-attempt placement exhaustion, direct diffFolders profile assertion, GIT_SSH apostrophe integration. `test/i16.rs` POSIX-gated with fake/local Git.

PDSA: final snapshot has 0 blocking; non-blocking regex-dialect edge recorded. Metadata: invocation `i16-review-03`, task `i16-t7-review`, attempt 3, session `ses_d7ee92d96ffeQnBKONrDpnjV05`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: pin ASCII regex classes when translating JS regexes.
