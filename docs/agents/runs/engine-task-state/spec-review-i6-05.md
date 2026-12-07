# I6 spec review 05

- Invocation: `spec-i6-05`
- Role: `factory_spec` (final narrow re-review)
- Run: `engine-task-state`
- Input snapshot: `04e318aca7b218c6facace869b6922b7d99db3af80ab979a89f48cbf962b6613`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL** — one new blocking contradiction (B1) introduced by the NB5 edit.
- G-SPEC-REVIEW: not review-complete on this snapshot. G-DECISIONS remains pending.
- File changes: none.

## NB1–NB5

- NB1 RESOLVED; NB4 RESOLVED.
- NB2/NB3 PARTIAL (non-blocking shorthand left in project/process/matrix).
- NB5 PARTIAL — blocking B1.

## B1 — `task next` overlap had two incompatible representations

`project.md` added data status `scope_overlap` + `conflicts`, while other rows still used error code `task_scope_overlap`. The exit mapping omitted `scope_overlap`, and the error envelope cannot carry `conflicts`.

Resolution: `task next`/`--all` return data status `scope_overlap` with `conflicts` and exit 1; only the `task status` running transition uses error `task_scope_overlap`. Product/project/matrix/proof/production aligned.

## Non-blocking

N1 old `--all` shorthand; N2 receipt-publication caveat; N3 D-03 omission; N4 SC02 assertion; N5 production status list. All addressed in the revision.

## Verified

- Contract files, record v9, review history/gates, events, fingerprint/HEAD.
- Baseline compat routing, helper behavior, links/anchors.
- No implementation/publication authority.

## Not verified

- No Rust implementation, differential I6 harness, cargo checks, `bash scripts/verify.sh`, cross-platform run or developer approval.
