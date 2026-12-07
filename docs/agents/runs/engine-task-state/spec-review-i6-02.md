# I6 spec review 02

- Invocation: `spec-i6-02`
- Role: `factory_spec`
- Run: `engine-task-state`
- Input snapshot: `d66a5f9707fc183da97ff0cc42ec58f2198dad957be442c6f0b8e5a15c641400`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL** — G-SPEC-REVIEW not review-complete; G-DECISIONS remains separate.
- File changes: none.

## Blocking findings

| ID | Summary | Required correction |
| --- | --- | --- |
| RB1 | Pinned timestamp grammar is narrower than helper `fromisoformat`, contradicting the compatibility claim and SC06. | Accept full helper grammar or record an explicit narrowing divergence and remove broad-acceptance claims. |
| RB2 | Blanket detached-HEAD refusal survives in project/production preconditions, contradicting snapshot parity. | Scope branch refusal to run init/check/save and run-scoped plan/event/TDD; accept detached snapshot/receipt. |
| RB3 | “Plan commands never read run.json” conflicts with run identity/branch validation. | Permit read-only identity/branch lookup; forbid only rewriting and using run tasks as plan authority. |
| RB4 | Scope disjointness is not enforced against already-running tasks. | Include running tasks in the active set for `next`, `--all` and `pending/blocked → running`; add negative coverage. |

## B1–B13 status

- RESOLVED: B2, B4, B5, B6, B8, B9, B11, B12, B13.
- PARTIAL: B1 (RB3), B3 (proof wording), B7 (RB2), B10 (proof overclaim).

## Non-blocking

NN1 proof overlap wording; NN2 no-effect overclaim; NN3 owner role wording; NN4 events summary lock; NN5 run save trailing newline; NN6 target-spec citations; NN7 missing TDD error codes; NN8 receipt verify hash semantics/latest_receipt; NN9 invalid-plan recovery; NN10 receipt exec summaries; NN11 I1–I5 unchanged qualifier; NN12 component-wise scope and run-existence wording.

## Verified

- Run record v4, events request/dispatched, fingerprint and HEAD.
- Python helper probes: broad `fromisoformat` forms accepted; detached snapshot accepted; existing event mode not validated; free-text outcome accepted; summary takes the lock; run save preserves key order and trailing newline.
- Links/anchors; decisions `I6-D-01..18` vs deferrals `I6-DEF-01..05`.
- No implementation/publication authority in the contract.

## Not verified

- No Rust implementation, differential I6 harness, process-group behavior or cross-platform run; no `bash scripts/verify.sh`; no developer decision approval.
