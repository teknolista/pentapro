# I6 spec review 03

- Invocation: `spec-i6-03`
- Role: `factory_spec`
- Run: `engine-task-state`
- Input snapshot: `b8bef12c63dd1207e192f3d358c63744805f43584841083b22885200562e1f90`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL** — G-SPEC-REVIEW not review-complete; G-DECISIONS remains separate.
- File changes: none.

## Prior findings

- RB1–RB4: RESOLVED.
- NN1–NN12: RESOLVED except NN5 (trailing newline not yet explicit) and NN11 (normative I1–I5 row still unqualified).

## Blocking

| ID | Summary | Required correction |
| --- | --- | --- |
| SB1 | `receipt exec` claims exit 2 is exclusive to pre-spawn validation, but a child can exit 2 too. | Remove exclusivity; state propagation and receipt-publication distinction; add child-exit-2 case. |
| SB2 | `BOUND-08` and the ENG-006/012 row say I1–I5 behavior is unchanged although I6-D-18 changes the non-leading `compat` case. | Qualify as accepted behavior/invocations unchanged, with the I6-D-18 exception and regression coverage. |

## Non-blocking

N1 stale review status; N2 G-DECISIONS omits I6-X-02; N3 branch wording too narrow; N4 missing trailing-newline statement; N5 receipt digest ambiguous; N6 running-task overlap behavior; N7 status/reconcile detached HEAD; N8 summary shape not enumerated; N9 events summary lock exception.

## Verified

- Record v6, review gates, invocation events, fingerprint/HEAD.
- Helper behavior: child status propagation, `atomic_write` newline, summary lock, timestamp breadth, key order.
- Rust baseline compat rejection; links/anchors; no implementation authority.

## Not verified

- No Rust implementation, differential I6 harness, cargo checks, `bash scripts/verify.sh`, cross-platform run or developer approval.
