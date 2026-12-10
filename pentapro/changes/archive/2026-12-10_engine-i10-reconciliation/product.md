# PRODUCT — I10 reconciliation requirements

## Purpose

Restore the truthfulness and operability of the I10 closure without changing accepted Engine behavior, and leave the installed collection consistent with the published 27-skill inventory.

## Requirements and scenarios

| ID | Requirement | Scenario |
| --- | --- | --- |
| REC-1 | The advisory review CLI runs successfully at the final snapshot, pins the database revision, reports that revision and fails closed with exit 2 for a missing, empty or malformed database. | Given a checkout whose `git rev-parse HEAD` equals `b6bd079d7ce4e1ea314929f0f34728f9a4bef488`, when the documented command runs, then the recorded `database_commit` equals the observed checkout and the result is `status: pass`; a newer database is a separate observation. |
| REC-2 | A test exercises `main()`/the CLI, not only `review()`, so an entrypoint regression cannot pass the suite. | Given the test suite, when `main` is broken before argument parsing, then the suite fails. |
| REC-3 | Independent verification and review exist for the corrected snapshot, and both reports name the base `HEAD` plus the `source` scope hash and the reviewed paths; the shipper records the shipped commit and proves the `source` hash is unchanged or records the delta. | Given the fixed worktree, when the verifier and reviewer run, then each report quotes the base `git rev-parse HEAD`, the `run_state.py scope` `source` hash and the reviewed paths; at publication the shipped commit and post-ship `source` hash are recorded. |
| REC-4 | I10 closure corrections use a dated errata note and the new run; they do not rewrite the frozen I10 `run.json`, gates, fingerprints, event history or evidence bytes. | Given the archived I10 change, when a reader opens it, then the frozen record is unchanged, the errata explains the stale pointer/next action, and every corrected pointer resolves. |
| REC-5 | All current-tense collection statements agree on 27 skills and plugin 3.6.1; historical snapshots may retain older counts when explicitly dated. | Given a repository-wide grep for current-tense `26 skills`, `3.5.x` and `I10 in progress`, when it runs with the documented historical exclusions, then no current statement remains. |
| REC-6 | The `pentapro-engine` skill documents a runnable, pinned advisory command and has an authored evaluation brief; the installed copy matches the source. | Given a developer following the skill, when they run the advisory command, then it works; the installed `.agents/skills/pentapro-engine` is byte-identical to the source except ignored caches. |
| REC-7 | Every maintained script is classified and has a documented test or an explicit maintenance-only rationale; the inventory guard covers `scripts/engine/`. | Given `scripts/engine/`, when the inventory guard runs, then those files are in scope and classified; a fixture that omits an engine script fails. |
| REC-8 | A completed run's invocation summary remains readable after the branch is merged or deleted, without changing output fields or weakening append-time branch identity checks. | Given an archived run recorded on a deleted branch, when `run_events.py summary` runs on another branch, then it returns the unchanged output for the recorded history; `append` still refuses a branch mismatch. |
| REC-9 | Lessons from the escaped regression and the stale-snapshot review are recorded in English with their limits. | Given the reconciliation run, when it closes, then the lessons record contains the reusable findings and their limits. |
| REC-10 | Any source change after a verifier/reviewer report invalidates the affected gates and requires fresh checks and a report naming the new snapshot; unresolved findings prevent closure. | Given a report at snapshot A, when source changes to B, then the acceptance gate is pending until a report names B. |
| REC-11 | The developer's result acceptance is recorded before the change is archived or shipped. | Given the independent reports and checks, when the developer accepts the result, then the run record states the decision and the shipper's scope; no tag, release or deployment is inferred. |

## Acceptance criteria

1. `scripts/engine/advisory_review.py --help` exits 0. The CLI probes are: fixture pass → 0 with output; finding → 1 with output; missing/empty/malformed database → 2 with `failed closed` and no stale output; invalid arguments → argument error with the existing output preserved. `scripts/tests/test_advisory_review.py` covers all probes.
2. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` and `bash scripts/verify.sh` pass.
3. `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` passes with 290 ledger rows, 92/92 registry surfaces, 241 matrix rows and zero unreferenced rows.
4. The verifier and reviewer reports name the base `HEAD` SHA and `source` hash, list reviewed paths and contain no unresolved blocking finding; no source change follows the reports. The shipper records the shipped commit and proves the `source` hash is unchanged, or records the exact link/record-only delta and re-runs validation.
5. A repository-wide grep for current-tense `26 skills`, `3.5.x` and `I10 in progress` is empty outside explicitly dated historical files; README, root pillars, `SKILL-ROUTING`, `plugin-distribution`, `host-readiness-checklist`, `SKILL-EVALUATION`, `evaluation-coverage` and `factory-script-inventory` agree on 27 skills and plugin 3.6.1 where they state a version, with no contradiction.
6. `python3 scripts/check_script_inventory.py` covers `scripts/engine/` and fails a fixture that omits an engine script; the manifest and human inventory list the four tools and their tests.
7. `run_events.py summary` succeeds for an archived run after a branch change without adding output fields; `run_events.py append` still refuses it. The fixture is `scripts/tests/test_factory_events.py::test_summary_reads_archived_run_after_branch_change_but_append_refuses`.
8. The installed collection contains the updated `pentapro-engine` skill and the six factory roles; `package_plugin.py --check` and collection validation pass; a final `validate_collection.py`/`verify.sh` runs after archival and link repair.
9. The developer's acceptance decision is recorded before archival/shipping; the order is acceptance → archive → post-archive validation → publish; no tag, release, deployment, force push or history rewrite occurs.
10. CI is green for the published revision, or an unavailable runner is recorded with its reason; local Linux checks are not presented as cross-platform certification.

## Limits

- This change repairs tooling, records and documentation; it does not reopen I1–I10 behavior or prove semantic correctness.
- The advisory review is one pinned database revision (`b6bd079d`), not a legal or exploitability ruling; a newer database is a separate observation.
- Independent means a separate review context, not a different human.
- Timing and native-platform claims retain the I10 scope; the reconciliation reruns Linux-local checks and relies on CI for macOS/Windows.
