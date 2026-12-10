# I9 decision approval — 2026-12-09

- Run: `engine-full-parity`; change: `pentapro/changes/archive/2026-12-10_engine-full-parity/`.
- Authority: developer instruction in the main session on 2026-12-09.
- Decision: the developer reviewed the four read-only conformance reports, confirmed the contract after the requested corrections, **approved the whole specified set** and authorized starting implementation.
- Approved set: **I9-D-01..25** as listed in [process.md](../../../../pentapro/changes/archive/2026-12-10_engine-full-parity/process.md#decisions-approved-before-implementation), including the pinned OpenSpec baseline, accepted I4/I5/I6 external effects, safety divergences, archive lock/journal/recovery design, `crossterm` with its fallback, cross-platform tiers, distribution, licensing/SBOM, performance guardrails, security gate, parity-ledger design, 1.0 candidate gate and separate release authority.
- Corrections applied before approval: stale contract status/next-action text, stale spec-review/gate status, decision summaries D-23..25, `I9-DIST-10` requirement mapping, candidate-vs-released wording, exclusive-lock terminology, task IDs aligned with the run record, roadmap/index status, and persisted spec-review lessons.
- Scope of this approval: specification approval plus authorization to implement S1–S13 and run verification/review. It is **not** result acceptance.
- Still unauthorized: result acceptance (`G-ACCEPT`), consolidation, archive, commit, push, merge, release, tagging and deployment (`G-CLOSE`/`G-RELEASE`). Those require separate explicit developer authority on a reviewed snapshot.
- Review basis: [spec-review-i9-01.md](spec-review-i9-01.md) (FAIL, B1–B7/N1–N20) and [spec-review-i9-02.md](spec-review-i9-02.md) (PASS WITH NOTES, NB-1..16), both accepted as evidence.

No implementation, acceptance, consolidation, archive, publication, merge, release, tag or deployment authority is inferred beyond the scope above.
