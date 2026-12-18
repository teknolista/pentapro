# I18 independent verification `i18-verify-02`

- Run: `engine-i18-network-telemetry`; invocation `i18-verify-02`; input snapshot `8108784fbd8baf6bacc024095a95f7d8f7b5a9c0604aae17eb50814d7358a1b3`; corrected source snapshot `dd02c3c93124ff8c6e12052b7c8562cc09ea78e313a2ded178a9f3811faaa2d6`; contract snapshot `56e7fe838a7eb2f208e6db136a669ba02e3903982bb6abd9938ea4c82372d9c9`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings. All R1–R7 acceptance criteria satisfied on exercised snapshot. Read-only; no project/contract/run-record edits, no commit/push; artifacts under `/tmp/opencode/` only.
- Note: this completed result arrived after the developer requested interruption for restart; orchestrator run events recorded the invocation as interrupted before this result was received. Treat as independent verification evidence on the preserved snapshot; reconcile invocation accounting on resume.

## Non-blocking notes

1. Inherited PTY timing flake observed once in first full-suite run: `test/i17.rs:4803 update_switch_hosted_copilot_confirmation_paths` failed at `test/i17.rs:4898`; passed twice in isolation and full rerun 1084 passed/0 failed/29 suites. I18 only adds env isolation there; not I18 behavior.
2. Acceptance-only baseline `skills/pentapro-engine/references/parity-ledger.md` remains intentionally unreconciled (449 rows/I9-I15/old column-3 parsers).
3. Locator validators check “any stable token exists”; a mixed field with stable+active token could pass. Overlay has no active-path token; single-token active/alias negative controls covered.
4. Declared limits: no live outbound network; no native Windows/macOS runtime; Node differential not run; Windows-target compile/clippy/check-tests + pure unit tests only.

## Requirement-to-evidence

| Req | Status | Evidence |
| --- | --- | --- |
| R1 | PASS | `src/compat/telemetry.rs:18-487`, `global_config.rs:53-160`, `test/i18.rs:586-1285` including corresponding-field migration tests at 1150/1178 and existsSync cases 760/1030-1058; 71/71 i18 pass |
| R2 | PASS | parser-bound `begin_action` calls across handlers; `classify_action` removed; `test/i18.rs:1385-1590` covers rejected/attached/duplicate/option-value/accepted forms; independent probes zero side effects on invalid forms, hooks on accepted/option-value forms, recognized `show missing --type spec` hooked exit 1; completion-tip PTY tests 1604-1930 pass |
| R3 | PASS | `version_check.rs:250-440,62-190,162-260`, `network.rs:93-185`, `test/i18.rs:1946-2455` gates/feed/probe/status/report/key order/no npm |
| R4 | PASS | `version_check.rs:480-561`, `integrations/cli.rs:147-181`, `test/i18.rs:2493-2635` dry-run/early-json/Ok-exit1/IntegrationError/offline/current/disabled/no self-upgrade/tip suppression |
| R5 | PASS | `version.rs:120-160`, `version_check.rs:565-930` host-join `resolved_path` 662-674/refusal 865-884, `test/i18.rs:2723-3345`; independent path-like collision probes (`/pentapro`, `/openspec`, `./pentapro`, `sub/../pentapro`, `../debug/pentapro`, `foo/../../debug/pentapro`, `../debug/openspec`) all exit 1 exact target with `sh=0`; Windows unit/compile pass |
| R6 | PASS | `feedback_cmd.rs:405-560,645`, `test/i18.rs:3351-3685`; independent probes `--body --json`/`--help` value semantics preserved, no shell/file storage |
| R7 | PASS | `Cargo.toml:134-137` only `[[test]] i18`; `Cargo.lock` unchanged; bounded stdout/stderr (`MAX_STDERR_BYTES=64 KiB`) transport hardening; explicit 376 and normalized alias negative controls; release-notes wording/assertions; `run_state.py check` exit 0; acceptance docs untouched |

## Checks executed (isolated `CARGO_TARGET_DIR=/tmp/opencode/i18-verify-02-target`, temp HOME/XDG, fake curl/sh/which/gh, no live network)

- `cargo fmt --all --check` exit 0; Linux clippy `--locked --all-targets -- -D warnings` exit 0; Windows-target check-tests and clippy exit 0.
- `cargo test --locked`: first run exit 101 with one inherited `test/i17` PTY timing failure (1083/1); isolated rerun passed 2×; full rerun exit 0 **1084 passed, 0 failed, 29 suites** (281 bin, 71 i18, 9 parity).
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 9 passed.
- `python3 -m unittest discover -s scripts/tests` — 258 OK, skipped=6.
- `bash scripts/verify.sh` — exit 0 (947 Markdown/2658 links/27 version checks 0 issues, 66 inventory, 20 eval cases, suites, diff check).
- `python3 -m py_compile test/differential.py` exit 0; `git diff --check` clean; `git diff -- Cargo.lock` empty.
- Independent parser-rejected/option-value/collision probe scripts passed.

## PDSA

- Plan: reconcile corrected contract/overlay/reports; retest B1/B2/non-blocking fixes; run gates.
- Do: read records/reports/diff; ran all local gates and independent probes.
- Study: all R1-R7 pass; prior B1/B2/N notes resolved; one inherited PTY flake only.
- Act: read-only PASS WITH NOTES report; no edits.

## Lesson candidate

PTY signal-interaction tests with fixed millisecond schedules can flake under parallel load; synchronize on prompt output or isolate timing-sensitive checks.
