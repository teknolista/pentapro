# PRODUCTION · Change: factory-metrics-pilot

## Installation and operation

- No installation, service, dependency, runtime, CLI, CI or release-channel change. Pro5 remains source `1.1.0`; the published `v1.1.0` and immutable `v1.0.0-test.1` releases stay untouched. The local `~/.local/bin/pro5` is rebuilt from accepted source and verified (`1.1.0`, metrics and existing commands).
- Operators continue using existing `pro5 metrics record|summarize`, `events summary` and `audit report`; the guidance defines a small optional pilot at change completion for representative changes, with orchestrator-only writes and read-only retrospective. Unknown values remain `null`/`unknown`; observed values come only from real timestamps/event summaries/host/CI evidence.
- The `pentapro` skill intake and `software-factory` sprint orchestration remain unchanged. Ignored local collection mirrors (`.agents/skills`, `.agents/plugin`, `.agents/agents`, `.opencode/agents`) are refreshed preserving model customizations.

## Compatibility and recovery

- All v1 formats (`run.json`, `events.jsonl`, receipts, metrics ledger) and command behavior/exit classes are unchanged; no migration is required. Rollback is an ordinary Git revert of this documentation/instruction sprint; frozen historical records stay intact.
- Pilot guidance does not replace mandatory gates or authorize changes to CI/queues/tests. Missing/unavailable measurements are reported honestly, never converted to zero or success; no efficiency claim is inferred from one run.

## Verification and limits

- Deterministic local evidence: Cargo fmt/clippy/test, strict parity, Windows-target check/clippy, Python/Node suites, collection validation, inventory, host check, lessons check, package metadata check; `verify.sh` local failure only the unrelated untracked developer file whitespace; pilot `metrics record`/`summarize` results and read-only baseline recorded in run evidence.
- Hosted CI, native macOS/Windows runtime, model/host trials and multi-run efficiency comparison are not claimed here; the pilot provides only the process and first observed data point.
