# I6 spec review 04 — editorial note resolutions

- Review: `spec-i6-04`, PASS WITH NON-BLOCKING NOTES (NB1–NB5).
- Final snapshot: captured by `run.json` version 9 before review 05.

| ID | Resolution |
| --- | --- |
| NB1 | I6-D-18 now says “only a leading `compat` token is treated as the compat route, instead of rejecting any argument equal to `compat`.” |
| NB2 | PLAN-08, PLAN-14 and SC02 now attribute overlap rejection to eligibility time: `task next`, `--all` and the running transition, not `--all` alone. |
| NB3 | Exit-2 wording now says receipt publication is the normal-path distinction; a post-child publication failure is reported on stderr with no receipt. |
| NB4 | Proof now says the previously rejected non-leading `compat` value class; the `i6-receipt-*` family includes exit 2. |
| NB5 | `task next` data adds `scope_overlap` status and `conflicts` task-ID pairs; product/project/matrix aligned. |
