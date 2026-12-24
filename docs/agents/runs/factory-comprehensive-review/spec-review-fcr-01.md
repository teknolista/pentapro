# Spec review `fcr-spec-01` — NOT READY

- **Invocation:** `fcr-spec-01`, task `FCR-T1` attempt 1; run `factory-comprehensive-review`, record v2, state CONTRACT; fresh read-only `factory-spec`; HEAD `994f8193f99c7cd895928e54e83690b639acbc10`.
- **Host/model metadata:** supplied `opencode-go` / `deepseek-v4.1-flash`; requested effort/usage unavailable; observed session identity not independently verified by role.
- **Scope hashes:** source `7d8e4024cbfbb15ea43e19d975f8a34112597dfe0d2f16183c7e8cb6ecdbfc78`; change `a9e829ac24b6bcef549c151ef11f0436074ec6b27ba25b1d75c39187bb40cf3c`; all `79c269437942d0fe8c27dcf328e12153979404e8f3da3bbab798579ee0406d0b`; contracts `a88f035d…` change, `4eb296a6…` product, `705e825f…` project, `0a1e96e0…` production, `30b1c9fb…` proof, `b1a04405…` process.
- **Verdict:** **NOT READY** — 4 blocking, 10 non-blocking.

## Blocking
- **FCR-SPEC-B1:** Pro5 1.1.2 bump leaves no current-version capability artifact; `test_repository_artifacts_are_current` requires a matching artifact when no overlay exists and current frozen artifact is 1.1.1; `verify.sh` would fail. Need explicit fresh `1.1.2` `capability-matrix.md`/`release-notes-draft.md` generation in run dir.
- **FCR-SPEC-B2:** Declared write scope omitted `skills/agent-instructions/SKILL.md` needed for Agent Instructions 1.2.2→1.2.3 frontmatter/catalog sync.
- **FCR-SPEC-B3:** Closure baseline/archive/review-index/README edits occur after final verification/review and change source; contract lacked planned closure-delta verification/fresh closure review before shipper/final gates.
- **FCR-SPEC-B4:** Disclosed-self-review `passed` fallback convention conflicted with `closure.md:7` absolute prohibition on converting unresolved gates to passes; closure.md reconciliation must be explicit and tested.

## Non-blocking
- **N1:** Mirror/Pro5 refresh order contradicted across records vs receipt freeze; standardize refresh/install/verification before retrospective/closeout so outcomes recorded before freeze.
- **N2:** Setup directory-only scope not reflected in both eval rows/repository-setup; exact outputs and explicit authorization for `pro5 init` pillar scaffolds needed.
- **N3:** Evaluation coverage wording/rubric criteria underspecified (authored briefs vs registered cases vs recorded trials, grader scope, five unexecuted read-only cases criteria).
- **N4:** Audit `durationSeconds` had unresolved absent-dispatch wording and `skillUsage` documentation owner unspecified.
- **N5:** CycloneDX exact shapes (simple nested license id, top-level expression, fallback) and package test scope incomplete.
- **N6:** FCR-S2 conflated local metadata-diverged mirrors with canonical template equality; clarify host check 18/18/3 customizations vs tracked byte-match.
- **N7:** Lessons `--strict` guidance left active README default example; update examples/guidance and tests.
- **N8:** Wording conflated final closure review with developer acceptance gate; distinguish human acceptance and fresh closure review; require truthful context labels.
- **N9:** Host-check acceptance/proof under-specified symlink parents and raw output mode; define direct path behavior and existing parent-symlink policy.
- **N10:** Collection bundle/skill version synchronization missing from FCR-S4/S5 acceptance/proof; add explicit metadata/history/test/package check criteria.

## Checks executed
`pro5 validate factory-comprehensive-review --json` valid; `run status`/`scope`/`check-records` (active, 5 tasks, 0 findings); `pro5 host check` current 18/18, 3 metadata_customized; `pro5 lessons check` 21/0; `git diff HEAD --check`/untracked whitespace clean; read-only source/test inspection. Limits: no full Cargo/clippy/parity/verify/package sync/network/model/tag actions.

## PDSA summary
Plan verify contract against current source/tests/validation; Do inspect and run read-only Pro5/collection checks; Study core direction valid with 4 blocking contract gaps + 10 precision notes; Act NOT READY with one correction batch, no edits.

## Lesson candidate (pending orchestrator)
For version bumps/generator changes, trace dynamic repository-artifact tests and list required regenerated files in write scope/proof before implementation; verify frozen historical fixtures don't mask missing current-version artifacts. Confirmed from `test_capability_matrix.py`; next check is re-review corrected contract and artifact freshness test.
