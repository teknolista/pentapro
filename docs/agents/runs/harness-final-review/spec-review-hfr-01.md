# Specification review report `hfr-spec-01`

- Invocation: `hfr-spec-01` (`factory-spec`, session `ses_d6e912425ffeXb2LQ3y8VoLzTh`)
- Run: `harness-final-review`, run record version 2, state CONTRACT
- Reviewed contract snapshot: `8a05863fe5029ec2cd80b13bedc2db2c5c66ed86e83f8ee3ad746b20690606eb`; HEAD `4e9ff916d9c872e052e1f9ad4dfbf8de527298c6`
- Change-scope hash: `2b995cf956668c86e2c77bb453fe96c37f5ba9c320db2d32ded63628e7fa999a`
- Six-file combined SHA-256: `c747bc8b990805806a23ff536527827b8b08c1bd780fa044857aba8d66a90d51`
- Verdict: **PASS WITH NOTES** — contract reviewable; 0 blocking findings; no files modified.

## Non-blocking findings

- **N-01** — `docs/reference/plugin-distribution.md:3` current-bundle sentence must be included in the version-sync scope and proof; historical `pentapro/product/features.md` CONV-R5 version list stays unchanged.
- **N-02** — Host-readiness update must include the third current-status owner, `docs/reference/plugin-distribution.md` validation-status table, while preserving the 2026-11-21 historical record and stating where the prior README observation remains.
- **N-03** — Review-history targets are not enumerated: link the delivered `harness-review-second-pass`, `sprint-delivery`, `sprint-followup`, `pro5-linux-installer`, `factory-pro5-convergence` and `factory-review-reconciliation` reports/records, add this change after its reports exist, and define the completion predicate.
- **N-04** — A local Pro5 hash check against stale `target/release/pro5` can pass misleadingly; require pre/post hashes against a freshly rebuilt binary. `cargo install` also writes `.crates2.json`/`.crates.toml`; use `--no-track` or describe the actual effect.
- **N-05** — Preserved-behavior wording must acknowledge the intentionally modified Setup PentaPRO templates/version/docs/metadata; replace "matching source hashes" with hash equality against the fresh release build.
- **N-06** — Name exact test owners/assertions (including absence of the repository-specific CI sentence in the template) and add a real negative control for the Python byte-comparison invariant; state why eval cases change or remain unchanged.
- **N-07** — Clarify orchestrator-only writes for lessons/run/events and implementer read/write boundaries; quote actual developer authorization in `hfr-accept` before SHIP/DONE.
- **N-08** — Add pre/post evidence for the three OpenCode `model` values and a final stale-cache check after tests; list exact values.

## Checks performed

Read-only verification of contract/references, `pro5 run scope --json`, `validate_collection.py` (1088 Markdown, 2924 links/anchors, 27 version checks, 0 issues), `check_script_inventory.py` (54 in-scope), `pro5 host check` (18/18 current, 3 metadata-customized), `.github/agents` byte-equality, ignored mirrors clean, `pro5 lessons check` (54 entries; zero findings after LL-030), versions and host CLI versions. Not run by this read-only role: full `scripts/verify.sh`, Cargo gates, host discovery probes, hosted CI or local rebuild/install.

## Lesson candidates

1. Verify local installed-binary refresh against a freshly rebuilt artifact, not an existing release target that may share the same version string/hash.
2. Inventory every current-status owner document (README, host checklist, distribution reference) when updating dated host-discovery evidence.
