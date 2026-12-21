# PRODUCTION · Change: factory-hygiene-followup

## Installation and operation

- No production runtime installation, service, host hook, dependency or release channel changes. Pro5 remains `1.1.0` source and the published installer remains the existing test release.
- Docs/collection consumers use `scripts/script-inventory-manifest.json` and `docs/history/reviews/README.md`; no old active path remains. The living lessons record starts empty while `docs/agents/lessons-learned-archive-2026-12-21.md` preserves the prior entries and IDs for audit.
- Developers must publish the archive and moved files together; setup/update behavior is unchanged.

## Compatibility and recovery

- All existing v1 records and native six-file change lifecycle remain compatible; Pro5 is unchanged. Rollback is an ordinary Git revert of this maintenance change, preserving historical records.
- The lessons reset was explicitly requested by the developer; no automatic reset or deletion behavior is introduced in skills or setup templates.

## Verification and limits

- Deterministic evidence: collection validation/links, script inventory, Python/Node suites, full Cargo tests, strict parity, repeated focused integration tests and Windows-target check/clippy. No native macOS/Windows runtime or model trial is claimed; branch publication is authorized, tag/release publication is not.
- Historical frozen records retain old path references as historical provenance; only active navigation/code/tests were updated. Optional provenance-link, manual differential-harness coverage and process-level metrics/security-routing observations remain documented non-blocking limits/roadmap items.
