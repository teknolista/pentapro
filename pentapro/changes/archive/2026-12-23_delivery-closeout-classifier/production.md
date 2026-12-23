# PRODUCTION · Change: delivery-closeout-classifier

## Installation and operation

- No installation, service, dependency or release-channel change. Pro5 remains version `1.1.0` source (`Cargo.toml` unchanged); the published `v1.1.0` release assets at `847a65f2ee420fc8c62a88f29e423c12bed47041` and the immutable `v1.0.0-test.1` pre-release remain untouched. The new classifier behavior is available from source builds after this change; the local `~/.local/bin/pro5` is rebuilt from accepted source.
- Operators use `pro5 delivery receipt --base <sha> [--head <sha> | --staged] [--json] [--github-output] [--validate]` as before. CI classification now selects full checks for valid records-only direct-delivery commits and keeps malformed/unfinished records in the lightweight validation lane.
- Installed project collection copies under `.agents/skills`, `.agents/plugin`, `.agents/agents` and `.opencode/agents` are refreshed from canonical sources while preserving `model:` customizations where present; ignored copies are never committed.

## Compatibility and recovery

- All v1 record formats, receipt formats, exit classes and existing successful receipt-lane validations are preserved; no migration is required. Direct orchestrator delivery remains an ordinary full-checked commit per the delivery-closeout contract; no receipt-only lane or fabricated shipper event is introduced.
- Rollback is an ordinary Git revert of this maintenance change; frozen historical records and the published `v1.1.0` release remain intact. A failed classifier eligibility check fails closed to the receipt-validation lane rather than granting full-lane exemption; an unreadable target blob cannot silence validation.

## Verification and limits

- Deterministic local evidence: Rust fmt/clippy/test (including new classifier tests), strict parity, Windows-target check/clippy, Python/Node suites, collection validation, script inventory, host check, lessons check, and package metadata check. `scripts/verify.sh` local whitespace gate fails only for the two unrelated untracked developer files, which are excluded from this change.
- Hosted CI for the pushed commits, native macOS/Windows runtime and model/host trials are observed/reported separately and are not claimed when unavailable; the previously published `v1.1.0` binary predates this source fix.
