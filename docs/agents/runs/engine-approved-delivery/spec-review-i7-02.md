# I7 spec review — spec-i7-02

- Run: `engine-approved-delivery`, record v3.
- Invocation: `spec-i7-02` (task `i7-spec-review`, attempt 2), role `factory_spec`, read-only.
- Input snapshot: `d6bc972bf27508e02aafe991ee8db2483c28d10b00b2123836f73b589c302e51`
- HEAD: `dafa06dd9c5dbd239c7638a243de66dbc01cc0d3`
- Verdict: **PASS WITH NOTES** — B1 and B2 resolved; N1–N8 resolved; five non-blocking precision/edge-case notes remain.

## Blocking findings

None.

## B1 / B2 resolution

**B1 RESOLVED.** Cancellation metadata now lives in the strict immutable approval record as the `cancellation` object, required for `decision: cancelled` and forbidden otherwise: `reason`, `partial_effects`, `recovery_decision`, `resolution` (`pending|resolved`). `change approve` records only `accepted|rejected`; `change cancel` is the only cancelled path. Archive with disposition `cancelled` requires `resolution: resolved` and no unresolved effects. Product, project, production, proof and matrix rows agree.

**B2 RESOLVED.** Delivery records now carry structured `remote_observation` (`remote`, `ref`, `revision`, `observed_at`); a confirmed push requires it and `delivery verify` fails `remote_unverified` (exit 1) when absent/mismatched. The schema, rules and matrix agree.

## Prior non-blocking findings

- N1 resolved: TX-05/06/09 anchors now point to the transaction/consolidation/archive sections and requirements.
- N2 resolved: the consolidation example uses a coherent narrow pattern and declared base/final IDs.
- N3 resolved: approval paths include `pentapro/changes/` and `docs/agents/runs/`.
- N4 resolved: `change approve` (accepted/rejected) is separated from `change cancel` (cancelled).
- N5 resolved: `supersedes` and active-approval semantics are deterministic.
- N6 resolved: `ci` records have defined conclusions and verification behavior.
- N7 resolved: `approval_conflict`, `plan_conflict` and `transaction_conflict` are present.
- N8 resolved: `remote_unverified` explicitly fails with exit 1.

## New non-blocking findings

- **N9 (wording).** I7-R14 said the push `remote_observation` matches "the approval's remote/ref/revision", but the approval carries no `revision`; the authoritative rule is remote/ref ↔ approval, revision ↔ push/commit.
- **N10 (naming).** `ci_observation.run_id` collides with the top-level run ID; use `workflow_run_id` and state the CI revision relation.
- **N11 (structural tie).** "No unresolved effects" for cancelled archive needs a concrete check: no `staged`/`applying`/`failed` transaction, no `planned`/`uncertain` delivery operation, no pending required gate.
- **N12 (edge case).** Define supersession after cancellation and whether `supersedes` is required for any active record; the archive-as-cancelled flow suggests cancellation is terminal.
- **N13 (exit wording).** Make non-`success` CI explicitly fail `delivery_incomplete` with exit 1.

## Verified correct

- I7-R1..R21 map to SC01–SC10, project design, production operation, proof checks and matrix rows; ENG-017/018 are covered without claiming I8/I9; ENG-027/028 map to `STATUS-*`/`BOUND-*`.
- Decisions I7-D-01..17 remain Proposed; G-SPEC-REVIEW/G-DECISIONS are Pending; no implementation/commit/push/merge/release/deploy authority is inferred.
- No new dependency: existing `regex`, `sha2`, `serde_json` and standard library suffice.
- Six required change records plus the normative matrix are present and consistent.

## Coverage and limits

Executed `bash scripts/verify.sh` → exit 0: 632 Markdown, 1824 local links/anchors, 26 version checks, 0 issues; 20 evaluation cases; Python suites (188 tests, 1 skipped; plus 14/26/15) and Node suites (27 + 4) passed. Did not build or run Rust (implementation not started), run black-box trials or the run helper. No files edited; run record/events untouched.
