# PROCESS — Harness review second pass

## Authority and baseline

- Developer request (2026-12-19): review the previous work and latest modifications, skills/agents/subagents/factory process, script coverage and all artifacts; make corrections; update the installed collection; invoke `factory-shipper` at the end. Recorded as advance delivery authorization and acceptance-gate waiver for this bounded maintenance change; the final report still presents result and limits. No merge/tag/release/deploy/force-push/amend is authorized.
- Baseline `main` `41ce17b135496aec58c3049a30050c36f9a1c627`, clean and synchronized with `origin/main`; prior changes archived and frozen.

## Tasks

- [x] HR2-T1 — Record the six change files and the run record; obtain independent spec review before implementation and a targeted delta recheck if the contract changes (`hr2-spec-01`/`02` NOT PASS corrected; `hr2-spec-03` PASS WITH NOTES; delta `hr2-spec-04` PASS WITH NOTES after the LL-054 contract correction).
- [x] HR2-T2 — Append `LL-053` and `LL-054` to `docs/agents/lessons-learned.md` (orchestrator-owned) and update the README maintenance pointer.
- [x] HR2-T3 — Run collection and Cargo gates, the filtered lessons check, inventory/link checks and diff checks; capture evidence.
- [x] HR2-T4 — Confirm the project-local installed collection remains synchronized with 18/18 current profiles (`python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .`).
- [ ] HR2-T5 — Independent verification and review on the fixed snapshot; correct blocking findings and recheck.
- [ ] HR2-T5b — Record the developer's 2026-12-19 advance authorization/waiver as a passed run-record gate `hr2-accept` (kind `review`, required, basis `all`, snapshot matching the acceptance-time all basis, evidence quoting the developer request, reason noting the waiver) before SHIP/DONE; confirm `run_state.py check` exits 0.
- [ ] HR2-T6 — Update the `docs/reviews.md` entry to reference the final verification/review reports (`verify-hr2-02.md`, `review-hr2-02.md`), consolidate affected baseline records (`pentapro/proof/verification.md`, `pentapro/process/index.md`; PRODUCTION/PRODUCT/PROJECT unchanged per the recorded rationale), archive the change, deliver through `factory-shipper` under the recorded authorization, observe hosted CI afterward, and complete bounded receipt closeout.

## Write scope

- `docs/agents/lessons-learned.md`, `README.md`, `docs/reviews.md`.
- `pentapro/changes/harness-review-second-pass/*`, `docs/agents/runs/harness-review-second-pass/*`, the archive destination `pentapro/changes/archive/<date>_harness-review-second-pass/`, and affected baseline evidence/process records (`pentapro/proof/verification.md`, `pentapro/process/index.md`).
- No Rust source, Cargo, parity ledger, dependency, workflow or skill-instruction changes. No rewrite of the completed `harness-review-followup` run or archived changes.

## Review/resumption

- Spec gate before implementation; independent verify/review before acceptance; ship only under the granted request. Stop on conflicting edits or a failed required check.
