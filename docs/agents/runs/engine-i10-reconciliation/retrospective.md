# Retrospective — I10 reconciliation

## Scope and sources

- Run: `engine-i10-reconciliation`; contract `pentapro/changes/archive/2026-12-10_engine-i10-reconciliation/change.md`.
- Reviewed baseline: published I10 closure at `adea540`; the earlier independent reports cover `b91ba57`.
- This report is provisional until the corrected verifier/reviewer reports and the publication receipt exist.

## Timeline

1. A read-only review reproduced an advisory CLI crash (`UnboundLocalError` before `parse_args`) and found the I10 independent reports bound to `b91ba57` while the final code was `de65ca3`.
2. The orchestrator opened this post-acceptance reconciliation, fixed the CLI, added `main()` tests, pinned the advisory database, extended script-inventory scope and made the read-only run-events summary tolerate branch drift.
3. The collection documents were synchronized to 27 skills/plugin 3.6.1; the `pentapro-engine` skill gained a pinned command and an authored evaluation brief; the local `.agents/` copy was refreshed.
4. A spec review found five evidence/record blockers; the contract and record mechanism were corrected, the frozen I10 `run.json` was left untouched and an `ERRATA.md` note was added. A second recheck found three binding/ordering/record blockers; the final contract recheck returned PASS WITH NOTES and the editorial notes were applied.
5. Independent verifier/reviewer roles were dispatched on the corrected snapshot; findings and final publication remain to be recorded.

## Outcomes and evidence

- Advisory CLI: `--help` exits 0; fixture probes cover 0/1/2; pinned recheck at `b6bd079d` reports `status: pass` with zero findings and five informational advisories.
- Regression checks: 645 Rust tests, Python suites, strict parity 290/92/241 with zero open, `scripts/verify.sh` rc 0, collection validation 0 issues, inventory 61 in-scope files, plugin 3.6.1, installed skill 1.0.1.
- Records: I10 `run.json` frozen; `ERRATA.md` records the stale next action/pointer; I10 prose has dated reconciliation notes; forward references say pending until reports exist.
- Collection: 27 skills; `pentapro-engine` 1.0.1; scenario brief added; installed copy equals source.
- CI/publication: pending the factory shipper.

## Escaped defects and observations

- The advisory crash escaped because the unit suite exercised `review()` but not `main()`/the CLI; the fix adds CLI probes.
- The I10 review gate was recorded as passed with a source hash from a later commit while the reports named an earlier snapshot; the reconciliation now requires HEAD + source hash + reviewed paths and invalidates a gate after source changes.
- The stale `next_action`/archive pointer could not be repaired by editing the frozen run record without contradicting its contract; an errata note is the chosen mechanism.

## Metrics

Observable: one blocking regression, two review/spec rounds, one contract recheck, final source freeze at `3ee8c7c…`. Token/cost usage is unavailable.

## Improvement proposals

1. Keep a CLI smoke for every evidence script (owner: Engine skill; verify with `--help` and fixture probes).
2. Record HEAD + source hash + reviewed paths with every independent report; reset gates on any source change (owner: software-factory/peer-review).
3. Treat snapshots as queries, not document lists, in maintenance criteria (owner: agent-instructions).
4. Prefer errata over in-place edits for frozen run records (owner: software-factory).

## Limits

The retrospective is based on the local tree and reports, not on different humans or live model telemetry. CI and the published revision must be observed after shipping.
