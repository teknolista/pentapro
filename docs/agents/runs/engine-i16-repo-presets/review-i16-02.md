# Re-review — corrected I16 (i16-review-02)

**Verdict: FAIL** — prior REV-01..05 (including verifier B1/B2) and REV-06..08 resolved with tests/probes, but one new blocking regression in shared `git::repo_name_from_git_url` plus two non-blocking edge notes.

- Snapshot: all `6b1cf238dce6cb732d471f3f179a8688a7525c053a19fce14b073d55bfbd921f`, source `68a7e91d417661514f53a0fc0ba5b5110a49cae82fbb447cf075327b600afae6`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`.
- Executed checks all passed: fmt, git diff --check, Linux/Windows clippy, Windows check-tests, full cargo test (240 unit, 20 i16, 72 i14, all suites), strict parity 7, Python scripts 22 (1 skip), verify.sh (245 Python, 2 skips), dependency diff. Probes: add concurrent edit preserved; update link-add `preset_config_changed`; HOME/XDG unset fails closed; cache case/café/astral observed; Node maxBuffer; `file://` origin hint regression.

## Blocking finding

- **I16-REV2-01 (P2):** `git::repo_name_from_git_url` now returns `None` for any `scheme://` URL with empty authority, so `file:///srv/git/team.git` no longer resolves `team`; `root::suggest_store_from_git_remote` loses origin-match hint/fix for registered store (base and pinned oracle fall through to scp-like branch and return `team`). Fix branch fallback: try URL-like regex; if it fails to match/path absent, fall through to scp-like `host:path` extraction; only None if neither yields valid last segment. Add tests for `file:///srv/git/team.git` → `team` and CLI/root origin-hint regression using file origin; keep existing https/scp tests.

## Non-blocking

- **I16-REV2-02 (P3):** Cache name astral chars: upstream JS regex replaces UTF-16 code units, so non-BMP char becomes two `-` before 40-unit truncation; Rust char replacement produces one `-`. Perform replacement/truncation over UTF-16 units (or emit two `-` per astral scalar before 40-unit slicing) and add astral/long truncation tests.
- **I16-REV2-03 (P3):** `diff_folders` accepts exit code 1 + nonempty stdout before checking overflow/killed; huge diff overflow could return partial diff. Require `overflow.none && !killed` before accepting normal exit-1 diff (or classify overflow/killed first); add classification test for exit1+overflow+partial stdout.
- Prior findings verified resolved; overlay reviewer/verification evidence/acceptance records still orchestrator follow-up.

PDSA: green aggregate gates missed `file://` scheme regression in shared helper. Metadata: invocation `i16-review-02`, task `i16-t7-review`, attempt 2, session `ses_d7ee92d96ffeQnBKONrDpnjV05`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: mirror paired regex branch fallbacks and add fixtures for every scheme/existing caller of shared helper.
