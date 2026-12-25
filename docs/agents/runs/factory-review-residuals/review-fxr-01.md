# Implementation review — `review-fxr-01` (CHANGES REQUESTED)

- Run/task: `factory-review-residuals`, `FXR-T3-review`, attempt 1; role `factory-reviewer`; fresh assignment; observed session `ses_d5184c6b2ffeTKs01jCoJ3wuuA`.
- Snapshot: HEAD `42e204e93b2edd60e32457703439fae107abc8e1`; source `24638cebcbd9c7815a9e95809edf814e0dd33a2e9ed578bb77130916aa43e8d6`; all `0502c36e4c8845edba66d24829f0316afe52ca3faa8e84d59aa36a8a77f1dea4`; change `72cf4d5720bdde83ea302f6b636e711ab29b2a11c50d77e48b7c3a183e2101e1`. Read-only.
- Verdict: **CHANGES REQUESTED** — 1 blocking test-effectiveness finding, 2 non-blocking findings; runtime implementation substantively correct.

## Findings

- **B-1 blocking:** `scripts/tests/test_release_distribution.py` checked raw classifier fragments, so `&&`→`||` or commented guards with an unguarded receipt invocation passed; a receipt-only PR merge could then skip heavy jobs despite FXR-R3. Correction: validate `active_workflow_lines` against exact expected guard/classifier/fallback lines and add conjunction/comment/unguarded mutations.
- **NB-1:** `docs/agents/runs/README.md` sentence claimed both validate and engine workflows keep PRs/manual dispatch full, but `validate.yml` classifies PRs too. Correction: accurately scope the push-only restriction to the Engine workflow.
- **NB-2:** Archive-contract fixture derived expectations from the implementation tuple, so removing a filename from `ARCHIVED_CONTRACT_FILES` stayed green. Correction: independent literal six-file expectation and per-file deletion negatives.

Commands: focused tests 26/7/12/7 and full Python suite 280 OK/14 skip, Node 27+4, collection/inventory/package/Pro5 checks, mirror diffs, classifier/PR probes; all current tests passed but in-memory mutations confirmed false-green. PDSA: adversarial test-effectiveness review found test gaps; no source edits; corrections routed to implementer. Lesson candidate: pin normalized active workflow lines and use independent fixture expectations.
