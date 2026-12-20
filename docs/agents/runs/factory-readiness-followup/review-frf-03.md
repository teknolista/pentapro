# Delta Re-review — `frf-review-03`

- **Invocation ID:** `frf-review-03`; Run `factory-readiness-followup`, record_version 7.
- **Tested snapshot:** `696ea191dfa3c975880820d0610db38b1e7309797112806712d73903a2bf1204` at HEAD `132b5ed81956686a6745d1c89caf1bdb02e21375`; scope source `ed44627f…bf1a5`, change `55901d0d…4132`.
- **Verdict:** **No blocking findings.** FR2-01/FR2-02 triggers resolved; no new regression/finding in targeted scope. FR2-03/F-04 closure counts remain closure work.

## Verification

- **FR2-01 resolved:** ordered active preamble prefix and reorder mutation controls fail when `set`/`cd`/`export` moved or altered; focused verify 4 tests pass; independent mutation probes current rc0, six mutations rc1 failure.
- **FR2-02 resolved:** `tree_hash` handled `ValueError`; pre-try mkdir/mkdtemp clean exit2; symlink dist with `--record` rc2/no traceback/prior output preserved/record absent/no staging leftovers; parent-file and unwritable-parent probes rc2 clean; 10 capture tests pass.

## Checks and limits

Focused Python suites 14 tests OK; mutation and capture failure probes expected; `package_plugin.py --check` rc0, `validate_collection.py` 0 issues, `check_script_inventory.py` 55 in-scope, `git diff --check` clean. Live Markdown count 1107 due closure/report artifacts belongs to deferred FR2-03/F-04. Targeted Linux-local delta only; no full Cargo/collection rerun, native Windows/macOS runtime, pinned-oracle replay or model/host trials in this round. No files edited.

PDSA: rechecked only FR2-01/FR2-02; corrected ordered preamble and clean pre-staging/symlink handling with negative controls; no new regression. Lesson summary: prior boundary/order control lesson verified effective; no new lesson identified.
