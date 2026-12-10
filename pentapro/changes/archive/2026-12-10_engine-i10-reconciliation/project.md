# PROJECT — design of the reconciliation

## Architecture

No Engine command or module changes. The correction is bounded to evidence tooling, records and collection assets:

- `scripts/engine/advisory_review.py` moves `parse_args` before the stale-output deletion so the CLI parses before touching the filesystem. The deletion remains before `review()` so a failed review cannot leave a previous `status: pass`.
- `scripts/tests/test_advisory_review.py` adds `main()` coverage for help/parse, successful output, finding exit 1, fail-closed exit 2, stale-output removal and preserved output on argument error.
- `skills/software-factory/scripts/run_events.py` separates read-only summary from append-time identity enforcement: `summary` may read a completed run after a branch change; `append` still requires the recorded branch. The output fields are unchanged.
- `scripts/check_script_inventory.py` adds `scripts/engine/*.py` to its scope; the manifest and the human inventory already gained the four tools and their tests in this correction.
- The frozen I10 `run.json`, gates, fingerprints and event history are not edited. A dated `ERRATA.md` in the I10 run directory and this reconciliation run own the stale pointer/next-action correction. The archived I10 change receives dated notes, not rewritten evidence.
- `skills/pentapro-engine` gains the corrected pinned advisory command and an authored evaluation brief; the skill patch version and plugin patch version move together.

## Data and formats

The advisory JSON format is unchanged, but the record must prove the database checkout revision: the documented command performs an explicit `git -C <db> rev-parse HEAD` equality check before running. The run-events format and summary output are unchanged. The new run record `docs/agents/runs/engine-i10-reconciliation/` owns this correction's evidence; the I10 record remains frozen.

## Decisions

- **REC-D-01** — Use a new post-acceptance reconciliation change instead of reopening I10; accepted I10 decisions and evidence remain authoritative.
- **REC-D-02** — Rerun independent verification/review on the corrected source snapshot before archiving; the earlier `b91ba57` reports are retained as historical evidence and are not relabeled. Each report must name `git rev-parse HEAD` plus the `run_state.py` `source` hash and reviewed paths.
- **REC-D-03** — Do not edit the frozen I10 `run.json`; record errata separately. Archived I10 prose receives dated notes only.
- **REC-D-04** — Bump `pentapro-engine` to 1.0.1 and the plugin to 3.6.1 for the documentation/asset update; the skill inventory stays 27. Software Factory stays 1.4.0 because this is a script/test fix, not a behavioral contract change.
- **REC-D-05** — Keep the `run_events.py` append identity check strict; only the read-only summary tolerates branch drift, with unchanged output.
- **REC-D-06** — A source or skill change after a verifier/reviewer report invalidates the affected gates; obtain a report naming the new snapshot or leave the gate pending. The AC4 delta exception is limited to link/record-only changes; content edits always require a recheck.
- **REC-D-07** — The advisory recheck pins `b6bd079d`; a newer database is a separate observation, not evidence for the accepted revision.

## Compatibility

No CLI surface, stored format or dependency changes. Existing callers of `run_state.py`/`run_events.py` keep the same commands and schemas. The installed `.agents/` copy is refreshed from `skills/` and remains untracked.

## Risks

- Rerunning the advisory tool could produce a different result if the caret fix changes a match; the recheck compares and records any delta instead of assuming equality.
- Editing archived I10 prose can erase context; only dated notes are added, and the frozen run record is untouched.
- A broad documentation sweep can miss a consumer; the invariant grep, collection validator and link checks are the guard.
