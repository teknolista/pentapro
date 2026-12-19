# Review report — sprint-followup / follow-review-01

- Invocation: `follow-review-01`; run `sprint-followup` v4 VERIFY
- Reviewed source `87cf5bfe...`; change `4fb446b8...`; all `04d599b1...`
- Verdict: **Changes requested** — 1 blocking, 4 non-blocking.
- FR-01 blocking: active-change/run records stale and contradicted actual stage evidence; proof lacked executed results/snapshot. Correction: reconcile change/process/proof/run tasks and gates.
- FR-02 non-blocking: proof did not detect coherently stale bundle manifests; add direct `3.7.1` manifest equality assertion.
- FR-03 non-blocking: scope guard was blocklist; use positive allowed-path assertion with negative sample.
- FR-04 non-blocking: later CI observation needed repository evidence locator; record in follow-up run evidence and cite.
- FR-05 non-blocking: current Portuguese guides summaries narrower than refinements; minimal sync.
- All findings were addressed in one correction batch before re-verification/re-review.
