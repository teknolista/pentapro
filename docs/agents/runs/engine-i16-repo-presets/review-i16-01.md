# Independent review — I16 implementation (i16-review-01)

**Verdict: FAIL** — 5 blocking findings, 3 non-blocking findings. All automated gates passed; independent source comparison/adversarial probes found concrete oracle/contract mismatches.

Snapshot: all `c97c49cdb4ffb9e9b36f65db709766d303a18136d2ce7fb8b81897645a995d1f`, source `2ec1ac9793b12d70892e5d4f95af7eb6d26bd251fab1212d5f0345996370c272`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`.

## Blocking findings

- **I16-REV-01 (P1):** `preset add` reads config before network work and writes stale text after; unrelated concurrent config edits made during `ls-remote`/download are silently lost. Oracle re-reads config at edit time (`add.ts`/`planConfigEdit`). Fix by re-reading/parsing/writing current config immediately before edit, preserving concurrent bytes; add fake-Git concurrent-edit regression test.
- **I16-REV-02 (P2, matches verifier B1):** `preset update` returns `preset_edit_failed` for valid concurrent link add/remove/removal because `edit_update_preset_shas` checks `ranges.len()` before `verify_current(source)`. Semantic link-state check must run first for parseable configs, yielding `preset_config_changed`; malformed config may surface parse/edit error. Add add/remove-entry/remove-key concurrency tests.
- **I16-REV-03 (P2):** Active I16 parity overlay rows 03/05/08 have mismatched matrix/requirement/surface/evidence mappings relative to `oracle-matrix.md` (e.g. matrix 03 is R1 error classification but row declares R2/add; 05 declares R3/update; 08 declares R4/prepare). Parity validation only checks sets, not row-to-matrix requirement equality. Re-map all 10 rows accurately to matrix behavior/requirement/surface/evidence and extend tests to assert each row's `(matrix, requirement)` matches parsed matrix plus negative control; ensure separate coverage for matrix 09/10 and no duplicate bookkeeping row.
- **I16-REV-04 (P2, matches verifier B2):** Cache directory name differs from upstream `repoNameFromGitUrl`: `preset_download.rs` uses Unicode `is_alphanumeric()` and `git.rs` strips `.git` case-sensitively. Upstream uses case-insensitive `/\.git\/?$/i` and ASCII `[^\w.-]` replacement with UTF-16-equivalent 40-unit truncation. Probe `https://github.com/acme/PRESETS.GIT` gave `PRESETS.GIT-...` instead of `PRESETS-...`; Unicode retained. Fix exact semantics and add uppercase/Unicode/truncation tests.
- **I16-REV-05 (P2):** If HOME/XDG data dirs are unset, `preset_download` falls back to `"."`, writing `<project>/presets/...` and making cache path cwd-relative. Must fail closed with clear preset/cache error (or approved home resolution), never relative cwd fallback; fix collection/download/latest/permission-message paths; add HOME/XDG-unset probe asserting no project-tree writes and deterministic error.

## Non-blocking

- **I16-REV-06:** Output-cap overflow is marked killed/timeout instead of oracle `ERR_CHILD_PROCESS_STDIO_MAXBUFFER` -> `other` reason `stdout maxBuffer length exceeded`/fix Check URL; separate overflow from timeout and test.
- **I16-REV-07:** Windows raw OS-code fallback uses POSIX errno numbers (1/13/30 and 13/16) rather than Win32 codes; can misclassify/retry. Use ErrorKind or Win32 constants and test.
- **I16-REV-08:** Stale `preset_download_disabled` comment in `presets.rs:1789-1791`; update.

## Checks/limits

All executed gates passed on snapshot: fmt, Linux/Windows clippy, Windows check-tests, full cargo test (16 i16/72 i14/7 parity), strict parity, script tests (21+1 skip), verify.sh, git diff --check. Isolated probes reproduced the blocking issues; Node `maxBuffer` semantic check for REV-06. Not run/claimed: live network/auth, native Windows/macOS runtime, differential harness, direct diffFolders profile assertion, 10-attempt placement exhaustion, GIT_SSH apostrophe integration, all-command JSON error coverage. No edits by reviewer.

PDSA: green aggregate gates coexisted with concurrency/order, stale snapshot, overlay mapping, cache naming, and missing-dir fallback gaps. Metadata: invocation `i16-review-01`, task `i16-t7-review`, attempt 1, session `ses_d7ee92d96ffeQnBKONrDpnjV05`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: validate semantic state before structural gates, re-read config before network-bound edits, mechanically cross-check matrix→requirement→evidence mappings.
