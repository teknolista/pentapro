# PROCESS — tasks and decisions

## Decisions

| ID | Decision |
| --- | --- |
| REC-D-01 | New post-acceptance reconciliation; do not reopen I10. |
| REC-D-02 | Recheck independent verification/review on the corrected source snapshot; reports name base HEAD + source hash + paths. |
| REC-D-03 | Do not edit the frozen I10 `run.json`; use a dated errata note. |
| REC-D-04 | `pentapro-engine` 1.0.1 and plugin 3.6.1; inventory stays 27; Software Factory stays 1.4.0. |
| REC-D-05 | Summary tolerates branch drift with unchanged output; append keeps strict identity. |
| REC-D-06 | A source/skill change after a report invalidates that gate; AC4 permits only a link/record-only delta with validation. |
| REC-D-07 | Advisory recheck pins `b6bd079d`; newer databases are separate observations. |

## Tasks

- [x] REC-T1 — fix the advisory CLI and add `main()` regression tests.
- [x] REC-T2 — re-run the pinned advisory review with an observed `rev-parse` equality check.
- [x] REC-T3 — make the `run_events.py` read-only summary tolerant of branch drift and add the fixture test.
- [x] REC-T4 — extend the script-inventory guard, manifest, human inventory and fixture test.
- [x] REC-T5 — correct I10 closure status via dated notes and an `ERRATA.md`; keep the frozen record untouched.
- [x] REC-T6 — synchronize README, root pillars and process records.
- [x] REC-T7 — synchronize routing, distribution, host-readiness, evaluation and SKILL-EVALUATION docs.
- [x] REC-T8 — update `pentapro-engine` (pinned command, evaluation brief, version) and plugin metadata.
- [x] REC-T9 — refresh the installed `.agents/` collection and verify it.
- [x] REC-T10 — run local checks, strict parity and collection validation.
- [x] REC-T11 — dispatch independent verifier and reviewer; apply accepted findings and recheck if source changes.
- [x] REC-T12 — record lessons and retrospective.
- [ ] REC-T13 — present acceptance, archive, run post-archive validation, publish through `factory_shipper` and record receipts.

## Verification per task

| Task | Check |
| --- | --- |
| REC-T1 | `advisory_review.py --help` exits 0; `test_advisory_review` covers the CLI probes |
| REC-T2 | recheck JSON `database_commit` equals the observed checkout; status matches the expected result |
| REC-T3 | summary succeeds after branch change without new fields; append still refuses |
| REC-T4 | `check_script_inventory.py` includes engine files; fixture without them fails |
| REC-T5 | I10 frozen `run.json` unchanged; `ERRATA.md` and archived notes resolve |
| REC-T6/7 | invariant grep, `scripts/verify.sh` and link checks |
| REC-T8 | `package_plugin.py --check`; skill version/catalog |
| REC-T9 | `diff -r --exclude='__pycache__' skills .agents/skills`; role check |
| REC-T10 | fmt, clippy, cargo test, strict parity, verify |
| REC-T11 | two reports naming base HEAD + source hash, no unresolved blocking; no source change after |
| REC-T12 | lessons and retrospective exist |
| REC-T13 | archived path, post-archive validation, acceptance decision, remote SHA, source-hash equality (or recorded delta) and CI |

## Ordering

The contract was corrected after the first spec dispatch. `rec-spec` must pass against the current contract bytes; the implementation on disk is not acceptance evidence until the verifier/reviewer reports name the corrected snapshot. If a report is followed by a source or skill edit, the affected gate returns to pending.

## Stop conditions

Stop and report if the advisory recheck changes the accepted security result, if the independent reviewer raises a blocking finding that requires a contract change, or if the collection validator cannot be made green without deleting accepted content.
