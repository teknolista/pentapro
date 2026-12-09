# I8 independent spec review — round 1 (`spec-i8-01`)

- Run: `engine-host-automation`; reviewer: independent `factory-spec` dispatch; read-only.
- Reviewed snapshot: HEAD `d4ed94330592ce364e721a1a6595c4fbb9c94890`; `source` `7f42033e565d5d847304c246bbd0d131454feb444d4ea97b16214a260bb29e20`; `change` `b6ce7f935c037542adadbb6e4de1fb567bfaa660613c5c921d5abbb1a5afc0c0`; `all` `61702679ec3dbe894783b30e3211ff4d51b6f399ea0df7e6ee4001c0dabfb874`.
- Verdict: **FAIL** — three blocking findings and nine non-blocking findings. No file was modified.

## Blocking findings and dispositions

| ID | Finding | Disposition |
| --- | --- | --- |
| B1 | Setup recovery/retry snapshot lifecycle was self-contradictory: plan/authorization bound the pre-apply `source` snapshot, but apply mutates it; recovery referenced "the same snapshot"; the journal omitted the referenced result snapshot. | **Corrected.** `S0` is pre-apply provenance; the first apply checks current == `S0`; the journal records `pre_apply_snapshot` and `result_snapshot` `S1`; recover validates per-action `before_sha256`/`after_sha256`/state, not `current == S0`; identical completed retry uses `S1` or a fresh authorization. |
| B2 | Declared-name comparison would false-positive the shipped `factory_spec` templates against hyphenated destination filenames. | **Corrected.** Both declared name and filename stem are normalized (`_`→`-`; strip `.agent.md`/`.md`/`.toml`); only a normalized mismatch is a finding. |
| B3 | PP-15 was cited as governing with no requirement/matrix/evidence, and PP-09 was only partially covered without a disposition. | **Corrected.** Added a PP↔I8 traceability table with partial/deferred dispositions; PP-15 is explicitly deferred to I9 and removed from the I8 governing list. |

## Non-blocking findings and dispositions

| ID | Finding | Disposition |
| --- | --- | --- |
| N1 | Lessons field vocabulary diverged from the record contract; record vs candidate cause enums and extra fields were unspecified. | **Corrected.** Record fields now use the record's own entry format with aliases and permitted extra fields; record cause is `confirmed|hypothesis`; candidates may add `unknown`. |
| N2 | `skip` decision domain inconsistent (`agents_md` vs `claude_md`). | **Corrected.** `skip` is limited to `claude_md`; `none` is limited to `license`; rationale recorded. |
| N3 | `profile_id` was undefined. | **Corrected.** Required lowercase hyphenated report label, not a path. |
| N4 | PDSA `stop_reason` was not mechanically checkable. | **Corrected.** Added `pdsa.outcome` (`succeeded|stopped|unknown`); non-success outcomes require `stop_reason`. |
| N5 | `transaction_id` vs `plan_id` ambiguity. | **Corrected.** I8 uses one transaction per plan; `transaction_id == plan_id`; `--transaction` selects it. |
| N6 | Metrics ledger creation/empty-state unspecified. | **Corrected.** First append creates the 0600 ledger; absent ledger yields an empty summary with exit 0; malformed/unsafe fails. |
| N7 | `source` fingerprint imprecision for `docs/agents/` targets. | **Corrected.** `source` excludes all `docs/agents/`; `all` excludes `docs/agents/runs/`; target effects are stated precisely. |
| N8 | Free-text cause made unknown-cause dedup unstable. | **Corrected.** Unknown cause requires `cause: "unknown"`; dedup key includes `cause_confidence`. |
| N9 | Run-record snapshot was stale after post-dispatch contract edits. | **Corrected by the orchestrator** in the next run-record checkpoint; the reviewed hash is bound at the delta recheck. |
| N10 | `.agent.md` stem extraction was undefined. | **Corrected.** Strip `.agent.md` before taking the stem; normalize both sides. |

## Unresolved decisions

- I8-D-01..15 remain unapproved; no implementation is authorized.
- I7-DEF-01 re-deferral (I7 named I8; I8 proposes I9/Python helper) requires explicit developer confirmation; recorded as I8-D-15.
- PP-09/PP-15 dispositions are recorded in the traceability table; PP-15 is deferred to I9.
- `skip` asymmetry is resolved in the contract (claude_md only) and recorded as a decision for approval.

## Limits

The review was contract-only and read-only: no build, test, `scripts/verify.sh`, behavioral trial or cross-platform check was run. Passing this review is not implementation or result acceptance.
