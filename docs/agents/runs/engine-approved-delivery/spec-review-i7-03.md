# I7 spec review — spec-i7-03

- Run: `engine-approved-delivery`, record v4.
- Invocation: `spec-i7-03` (task `i7-spec-review`, attempt 3), role `factory_spec`, read-only.
- Input snapshot: `a2b6c11d78960ae3b196a6d7e346e67df5b95ddb839ddf7117105448d6fce282`
- HEAD: `dafa06dd9c5dbd239c7638a243de66dbc01cc0d3`
- Verdict: **PASS WITH NOTES** — N9–N13 resolved; B1/B2 and N1–N8 remain resolved; three non-blocking precision notes (N14–N16).

## Blocking findings

None.

## N9–N13 status

- N9 resolved: `remote_observation.remote`/`ref` bind to the approval and `revision` to the push.
- N10 resolved: `ci_observation.workflow_run_id` replaces the colliding `run_id`; CI revision binds to commit/push or the effect-chain head.
- N11 resolved: cancelled archive requires `resolution: resolved` plus no `staged`/`applying`/`failed` transaction, no `planned`/`uncertain` delivery operation and no pending required gate.
- N12 resolved: `supersedes` is required for any active record; cancelled is terminal; rejected is not active.
- N13 resolved: non-`success` CI fails `delivery_incomplete` (exit 1).

## B1 / B2 and N1–N8

B1/B2 remain resolved. N1–N8 remain resolved with no regression.

## New non-blocking findings

- **N14 (production.md supersedes wording).** `production.md:41` says "active accepted approval" and `:71` says `change cancel` "may" name the prior active approval; align to the normative "any active record (accepted or cancelled)" and make cancel's supersedes mandatory to preserve the at-most-one-active invariant. Authoritative product/project/matrix records are consistent; production wording is narrower.
- **N15 (matrix CI fallback).** `I7-DELIVERY-06` states the CI revision must match commit/push "when one exists" but omits the "otherwise the current effect-chain head" fallback present in product/project/production.
- **N16 (proof SC05 wording).** `proof.md` uses "reported"/"fails or is reported" for non-success CI; tighten to "fails `delivery_incomplete` (exit 1)" for full N13 consistency.

## Completeness, authority and feasibility

- All five pillars plus the normative matrix are present and traceable; I7-R1..R21 map to SC01–SC10, design, operation, proof and matrix; ENG-017/018 covered without I8/I9 overreach.
- Decisions I7-D-01..17 remain Proposed; G-SPEC-REVIEW/G-DECISIONS were Pending at review time; no implementation/commit/push/merge/release/deploy authority is inferred.
- No new dependency; the design remains implementable with `sha2`, `regex`, `serde_json`/`strict_json` and the standard library.

## Coverage and limits

Executed `bash scripts/verify.sh` → exit 0: 633 Markdown, 1825 local links/anchors, 26 version checks, 0 issues; 20 evaluation cases; Python suites (188 tests, 1 skipped; plus 14/26/15) and Node suites (27 + 4) passed. Did not build or run Rust (implementation not started), run black-box trials or the run helper. No files edited; run record/events untouched.

## Process note

This is the second consecutive editorial-only round with no blocking finding. Per the software-factory contract, the orchestrator records N14–N16 and proceeds without another review round. The notes are non-blocking and do not alter the normative product/project/matrix behavior.
