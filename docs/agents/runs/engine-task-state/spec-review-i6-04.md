# I6 spec review 04

- Invocation: `spec-i6-04`
- Role: `factory_spec` (narrow re-review)
- Run: `engine-task-state`
- Input snapshot: `081366b27ac9e15ec486a41feb26caf5ae66b1d900406ba3e444fb5306205e46`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- G-SPEC-REVIEW: review-complete on this snapshot. G-DECISIONS remains separate and pending.
- File changes: none.

## Results

SB1, SB2 and N1–N9: **RESOLVED**, with evidence across product/project/production/proof/process/matrix and direct helper probes (child exit 2 with receipt; invalid timeout without receipt; missing executable 127).

## Non-blocking notes

| ID | Note |
| --- | --- |
| NB1 | I6-D-18 wording says “rejecting only a leading compat token,” which literally contradicts the supported leading facade; intended meaning is “treat only a leading compat token as the compat route.” |
| NB2 | PLAN-08/project wording names only `task next --all` as the overlap rejection locus; single `next` and the running transition also enforce it. |
| NB3 | “Distinguished only by receipt publication” is not absolute when post-child publication fails; stderr reports the error. |
| NB4 | Proof wording “one case” understates a value class; add exit 2 to the `i6-receipt-*` family coverage. |
| NB5 | `task next` overlap reporting shape is not explicit in the status/data model. |

## Verified

- Record v7 identity/fingerprint/HEAD; gates/tasks/review history consistent.
- Helper semantics: child status propagation, spawn-failure publication, atomic_write newline, summary shape/lock, branch/snapshot asymmetry, Git-op rejection.
- Empirical exit-class cases in `/tmp/opencode/i6-sb1`.
- Links/anchors; no implementation/publication authority.

## Not verified

- No Rust implementation, differential I6 harness, cargo checks, `bash scripts/verify.sh`, cross-platform run or developer approval.
