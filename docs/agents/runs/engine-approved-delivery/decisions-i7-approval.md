# I7 decision approval and contract delta — 2026-12-08

- Run: `engine-approved-delivery`, change `engine-approved-delivery`.
- Developer decision: explicit approval of **I7-D-01..17** and authorization to implement SL1–SL5.
- Authority: developer message on 2026-12-08 after reviewing the specification and the reports of the two prior reviews. Publication (commit, push, merge, release, deploy) was not requested and remains unauthorized.
- Contract snapshot at approval: `1a54cf276d918c0ba3b69b2cc058b476777d241a46ccc995628964528c1afee4` (change scope). The later status/link/implementation-sync edits produced `6fabeafaae4edbc83ee97fe661c74e9ad0818cd50e0a9af974e3bf9874da40f8` without changing approved behaviour.
- Spec-review evidence: `spec-review-i7-01.md` (FAIL: B1/B2), `spec-review-i7-02.md` (PASS WITH NOTES: B1/B2/N1–N8), `spec-review-i7-03.md` (PASS WITH NOTES: N9–N13; N14–N16 editorial).

## Delta applied before approval

1. **N14 corrected beyond the original note.** The prior wording "any active record (accepted or cancelled) must be superseded" contradicted "a cancelled record cannot be superseded". The normative rule is now: an accepted approval supersedes the active accepted record; an active cancelled record closes the change identity and a new accepted approval fails `approval_conflict`; `change cancel` must name the prior active accepted record and is terminal. Product, project, production, process and matrix agree.
2. **N15.** `I7-DELIVERY-06` now includes the CI revision fallback to the current effect-chain head.
3. **N16.** `proof.md` now says a non-success CI fails `delivery_incomplete` (exit 1).
4. **Archive precondition.** The project effect chain no longer allows a completed archive to skip consolidation; it matches I7-R9 and `I7-ARCHIVE-01`.
5. **Removed IDs.** `removed_ids` is explicitly an array of `{id, reason}` objects with a nonempty reason.
6. **Status and roadmap sync.** `change.md`, `process.md`, `proof.md`, `oracle-matrix.md`, `engine-roadmap.md` and `process/index.md` now reflect spec review passed, decisions approved and implementation in progress.

No product behavior was expanded beyond the reviewed ENG-017/018 scope. The corrections remove ambiguity and internal contradiction.

## Result review and acceptance authorization — 2026-12-08

- The developer reviewed the delivered I7 result and the four previously reported observations, confirmed them, and instructed: correct what is genuinely pending, consider the whole implemented set approved, archive the change, and invoke the factory shipper to publish.
- Corrections applied under this authorization: push without `remote_observation` now fails `remote_unverified`; missing `--input`/`--transaction`/`--action` exit 2; consolidation compares stored plan bytes and reports `plan_conflict`; `delivery verify` checks every CI conclusion and revision. Regression tests cover all four.
- Observations assessed as contract-conformant and unchanged: `closeout status` ignores head drift after a confirmed commit because a local commit does not change the content fingerprint, and archive source removal is the declared `uncertain`/recoverable window exercised by rollback tests.
- Acceptance scope: the corrected I7 result, including consolidation of accepted behavior into the root pillars, archival of this change, one normal commit and normal push by the authorized shipper route. Merge, release and deployment are not authorized.
