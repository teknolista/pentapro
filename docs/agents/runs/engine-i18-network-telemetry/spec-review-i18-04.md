# I18 specification review `i18-spec-04` (round 4 delta)

- Invocation: `i18-spec-04`; run `engine-i18-network-telemetry`; record_version 8; input snapshot `e8dfca31adb946493df41718045a85a3500126c1ee054d21ba129746f44254b0`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Verdict: **PASS WITH NOTES** — 0 blocking findings; 7 non-blocking editorial/traceability notes. All targeted clarifications (migration corresponding-field trigger, `existsSync` unreadable semantics, installer host join semantics, infallible detectShell vs installer-metadata error, parser-boundary hooks, locator normalization + explicit 376 assertion, acceptance reference note) align with pinned 2.4.1 source and Engine limits. No additional spec-only round required. Read-only; no edits.

## Non-blocking notes

- N-1 `project.md:10` still says `detectShell/installer exception => show` conflicting with infallible detectShell; clarify; `(does not retire)` still writes seen flag before print; refresh overlay/proof evidence wording after `i18-impl-03`.
- N-2 `production.md:10` “home needed only for defaults without LOCALAPPDATA” ambiguous for POSIX; use three-case wording (POSIX default always home; Windows default home only without LOCALAPPDATA; env-dir never home).
- N-3 Add observable regression cases to product R2 scenario/oracle matrix for parser-rejected duplicate/attached options and option values `--json`/`--help`.
- N-4 Align product/project summary lines with D-08 normalization qualifier for active-path locator rejection.
- N-5 Reconcile stale status/lifecycle lines (`change.md:3,19,20`, `oracle-matrix.md:3`) with verify/review FAIL + correction pending; change.md line 19 says corrected before batch done; update after correction.
- N-6 Overlay rows 35/39 attribute hooks/tips to `network.rs`; update evidence/reason wording to `telemetry.rs`/`tips.rs`/`main.rs` + `test/i18.rs`.
- N-7 Include stale row counts/missing I16/I17 flags in acceptance reconciliation note for `skills/pentapro-engine/references/parity-ledger.md`; standardize timestamp placeholder `<...>`; include reference in acceptance docs lists.

## Verification and limits

- Checked pinned oracle sources (`telemetry/config.ts`, `core/global-config.ts`, `completion-tip.ts`, `shell-detection.ts`, `install-standalone.ts`, `scripts/binary/install.{sh,ps1}`, `cli/index.ts`) and Node path/existsSync probes.
- Mechanical checks: base 470/376 -> merged 482/388; overlay 12 rows/7 reqs unique; exact five supersedes; D-08 mapping; upstream hash; literals; markdown pipes/links/whitespace; acceptance-only baseline untouched.
- Limits: static contract review; concurrent source/test edits after snapshot excluded; no cargo/full tests rerun; no live network/native Windows runtime.
- PDSA/lesson: target clarifications present; remaining editorial/traceability drift; update summaries/status/observable test notes when revising contract after failed verification.
