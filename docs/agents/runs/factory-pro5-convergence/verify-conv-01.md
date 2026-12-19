# Verification conv-verify-01

Read-only `factory-verifier` assessment of run `factory-pro5-convergence` on supplied source snapshot `c014c1578cf65ce15e8a8e8a6529969db24440668e2c31135bb573912497fbba` (change `b5ef82a5502bff0550c1cabb12cf76d5e67e93bedd0adea72e3f32f1db50b600`, run record v4 state `VERIFY`), 2026-12-19.

Verdict: **FAIL** — one blocking finding, four non-blocking notes. All declared deterministic gates passed on the exercised snapshot.

- Blocking B1: live removed-helper command `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` remained in `pentapro/production/operations.md:109` and stale present-tense `run_events.py summary` wording at `:62`, contradicting the clean active-reference proof claim.
- Notes: NB1 status wording; NB2 local source install pending post-acceptance; NB3 missing direct unconfirmed-primary delivery-receipt rejection test; NB4 historical differential/timing evidence limits disclosed.

Corrections recorded: operations guide now uses `pro5 host check`/`events summary`; proof active-reference scope clarified; status/gate wording updated; unconfirmed-primary receipt regression added; historical evidence remains explicitly labeled non-rerunnable; local source install remains pending post-acceptance. Re-verification required on the corrected snapshot. See run record and `events.jsonl`.
