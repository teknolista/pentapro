# Delta specification review `frc-spec-02` — READY WITH NOTES

- **Invocation / task / run:** `frc-spec-02`, `FRC-T1` attempt 2, run `factory-review-consolidation`, record_version 2, state `CONTRACT`
- **Role / scope:** read-only `factory-spec`; no files modified
- **Reviewed revision:** `HEAD = 9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`; working tree contains only the untracked active-change and run-record directories.
- **Observed scope hashes:** source `66af393cdcaf3b78c0ceaae900fdcdab7cb6166957415f43769739bc4dd353f1`; change `5e34872a1f21ab6712d5ad15b28808be896899c62b40b16c23157eb84522b7cf`; all `5fc43323b7467a8479e7f28f7da1ea333af5efe2b3eca17445dee94965675670`; head `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`.
- **Verdict:** **READY WITH NOTES** — 0 blocking findings; prior B-01..B-03 and N-01..N-06 substantively resolved. Four non-blocking sequencing/bookkeeping notes remain.
- **Checks run (read-only):** `pro5 run scope --json`, `pro5 run snapshot --json`, `pro5 run check-records --run-id factory-review-consolidation --json` → 5 tasks checked, findings `[]`; `pro5 run status` → snapshot_stale true; `pro5 validate factory-review-consolidation --json` → valid; `pro5 lessons check --json` → 12 entries, 0 findings; path existence, `sha256sum`, and `git status`/ignore checks. Read all six updated records, planned owner-skill files, `engine.yml`, tests/scripts/workflows, and prior run evidence.

## Disposition of prior findings

- **B-01 — Resolved.** `process.md:19-20` names the new note, archive destination and exact archived post path; nonexistent path gone; frozen byte-unchanged requirement explicit; no tracked diffs.
- **B-02 — Resolved (residual notes NB-01/NB-03).** Metrics-before-primary ordering consistent in contract and planned owner-skill edits; post-delivery retrospective read-only/no tracked writes.
- **B-03 — Resolved.** LL-079 supersession deferred to FRC-T4 after fresh independent FRC-T3 reports exist, citing actual report paths.
- **N-01 — Resolved.** Engine workflow expected-version assertions and escaped sed/PowerShell rewrite patterns both update to `1.1.1` with test assertion.
- **N-02 — Resolved.** OpenCode `permission: edit: deny` limited to four read-only templates, positive/negative tests, included docs on v2.6.7 legacy mapping/shell/other-host limits.
- **N-03 — Resolved.** Explicit reconciliation targets/outcomes for archive README, roadmap, plan PDP-01/PDP-02/§5–§7/§9, product/production dated notes, README anchor `#pro5-111` and operations link, README route/onboarding, 2026-12-24 host probes/checklist, host-neutral capability matrix, `SECURITY.md` route, `CONTRIBUTING.md`, `.editorconfig`, history trim.
- **N-04 — Resolved.** YAML scope explicitly `.github/workflows/*.yml|yaml` and `skills/pr-quiz/assets/*.yml|yaml` only; metadata/config excluded; `.github/` refs validated; stale entries fail with tests/docs.
- **N-05 — Resolved.** Provenance note records available prefixes/sources, committed hashes, replacement hash, cause/date, full-digest limit, frozen diff proof.
- **N-06 — Resolved.** Authored scenarios required in three eval files; hardcoded version assertions updated; schema-mirror NaN/non-scalar controls and `test/*.rs` guard specified.

## Non-blocking findings

- **NB-01 — Retrospective return precedes receipt-only closeout freeze.** Sequence in `change.md`/`process.md` placed closeout before retrospective, conflicting with all-role-returns-before-closeout guidance. Correction: primary delivery → read-only retrospective return (orchestrator records its existing run.json/events.jsonl invocation events before freeze; role returns summary in conversation/run return and writes no files) → bounded receipt-only closeout/freeze; align owner wording.
- **NB-02 — Reconcile run-record snapshot and lifecycle/status wording after this review.** Save/reconcile `run.json` to current `all` fingerprint, stamp `frc-spec` with change snapshot `5e34872a…` (or final editorial hash with reviewed hash recorded) and this report as evidence, update T1/lifecycle text, recheck run status/check-records.
- **NB-03 — Make pre-primary metrics recording point explicit.** FRC-T2 may record partial observed baseline metrics; FRC-T4 (before shipper) records/appends final observed pre-primary metrics and runs summarize proof; clarify owner-skill timing.
- **NB-04 — Pin archive README index policy.** Choose one policy during implementation/acceptance and define expected edits/links.

## Coverage limits

Contract/planned-edit review only; read-only inspection and Pro5 scope/status/validation/lessons checks. No implementation, Cargo/parity gates, full verify.sh, hosted CI, network/release API calls or model/host trials.

## PDSA summary

- **Plan:** Delta-check corrected records against prior findings; verify paths/hashes/sequencing.
- **Do:** Read six records and affected guidance/scripts/tests/workflows; ran read-only Pro5/path/hash/Git checks.
- **Study:** Prior blocking findings resolved; six non-blocking addressed; four precision notes remain.
- **Act:** READY WITH NOTES; record NB-01..NB-04 and reconcile run record before implementation. No further spec round required solely for these notes.

## Lesson candidate (English; persistence pending)

When correcting an artifact/lane ordering rule, trace all adjacent dispatched-role returns and their event writes against the freeze boundary in the same pass.
