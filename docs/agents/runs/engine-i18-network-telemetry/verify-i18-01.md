# I18 independent verification `i18-verify-01`

- Run: `engine-i18-network-telemetry`; invocation `i18-verify-01`; input snapshot `bfa084adae9ed9f8aca2ac1ad1c21696be8e60b7d76e7fbd76be28fc49c7fee6`; source snapshot `38dc9321d15103725fc25f3385396092902f6f671ddb44820c592918a41fe5cf`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Verdict: **FAIL** — one blocking R2 gap (same root cause as review B1); R1/R3/R4/R5/R6 pass; R7 pass with notes. Read-only; probe artifacts under `/tmp/opencode/i18-verify/`; no live network; working tree unchanged.

## Blocking finding

- **B1 — R2 action-hook classifier accepts parser-rejected syntax, causing hook/telemetry side effects.** `src/compat/telemetry.rs:739-741` groups `store unregister`/`bind`/`remove` options including `--yes`, but `src/compat/store/cli.rs:353-367` and `src/compat/store/operations.rs:979-999` reject `--yes` for `bind`/`unregister`. Isolated probes `store bind /tmp/x --yes` and `store unregister foo --yes` exit 2 but printed telemetry notice, wrote config `noticeSeen`/`anonymousId`, and issued fake-curl POST. Related drift: `schema validate --verbose` (classifier accepts, parser rejects), `spec validate --strict` (parser accepts only for change), generic attached `--store=`/`--store-path=` forms rejected by `status`/`context`/`instructions`. Existing hook tests omit these forms. Correction requires parser-aligned hook eligibility and table-driven accepted/rejected tests.

## Non-blocking findings

1. `network.rs:145` stderr reader unbounded (`spawn_reader(stderr, None, None)`) while project says bounded stdout/stderr drain/kill; add explicit stderr cap/overflow handling or document exception.
2. Completion-tip detect-error clause only unit-tested through unreachable `Ok(...)` wrapper; `...shows_on_detect_error` test exercises installer metadata error. Clarify contract/test name; inherited limit.
3. Parity pre-merge matrix-row total `376` is not explicitly asserted anywhere; add assertion.
4. Release-notes wording “declared opt-in/admin/telemetry endpoints” is loose (telemetry opt-out/default); remove opt-in characterization.
5. `run_state.py check` exits 1: stale `i18-spec` change snapshot (`609140…` vs current `fd4edbd4…`); orchestrator to reconcile metadata.
6. Acceptance-only baseline reference `skills/pentapro-engine/references/parity-ledger.md:47` still lists only I9/I13/I14/I15 column-3 parsing; reconcile at acceptance with I16–I18 (do not edit baseline before acceptance).

## Requirement evidence

| Req | Status | Main evidence |
| --- | --- | --- |
| R1 | PASS | `telemetry.rs:18-487`, `global_config.rs`, `config_cmd.rs`, `network.rs`; `test/i18.rs`; full tests pass |
| R2 | **FAIL (B1)** | hooks classifier drift; compile/tests green but invalid syntax side effects reproduced |
| R3 | PASS | `version_check.rs`, `version.rs`; `test/i18.rs`; unit tests |
| R4 | PASS | `version_check.rs:444-561`; `test/i18.rs`; existing update suites green |
| R5 | PASS | `version_check.rs:563-812`, `network.rs`; `test/i18.rs`; Windows-target compile |
| R6 | PASS | `feedback_cmd.rs`; `test/i18.rs`; unit tests |
| R7 | PASS WITH NOTES | dependency/lockfile unchanged; transport hardening; env isolation; overlay validator; 482/388 simulation; notes above |

## Checks executed (isolated env, `CARGO_NET_OFFLINE=true`, no live network)

- `cargo fmt --all --check` — exit 0.
- `cargo clippy --locked --all-targets -- -D warnings` — exit 0.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — exit 0.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — exit 0.
- `cargo test --locked` — 1075 passed, 0 failed (278 bin, 65 i18, 9 parity, existing suites).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 9 passed.
- `python3 -m unittest discover -s scripts/tests` — 258 tests OK, skipped=6.
- `python3 -m py_compile test/differential.py` — pass.
- `bash scripts/verify.sh` — exit 0.
- `git diff --check` — clean; `git diff -- Cargo.lock` — empty.
- Isolated probe reproduced B1 and controls.
- Not run: live outbound network; full Node differential (oracle build absent); native Windows/macOS runtime; installer/remote services by design.

## PDSA

- Plan: read contract/overlay/reports, inspect code/tests/tooling, run local gates and targeted probes.
- Do: reproduced all claimed green gates plus isolated hook probe.
- Study: all claim gates pass, but invalid syntax triggers hook side effects, violating R2; non-blocking transport/coverage/record notes.
- Act: read-only FAIL reported for correction batch.

## Lesson candidate

Embed hook activation in actual parser success boundaries or share one grammar; parser-rejected forms must produce zero notice/config/network/tip side effects; add table-driven regression tests.
