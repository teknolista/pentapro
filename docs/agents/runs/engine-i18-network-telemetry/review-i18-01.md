# I18 implementation review `i18-review-01`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-01`; input snapshot `bfa084adae9ed9f8aca2ac1ad1c21696be8e60b7d76e7fbd76be28fc49c7fee6`; source snapshot `38dc9321d15103725fc25f3385396092902f6f671ddb44820c592918a41fe5cf`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- Verdict: **FAIL** — 2 blocking findings and 6 non-blocking findings. Read-only review; no project/run-record edits; temporary probes under `/tmp/opencode/i18-review-probe`; no live network.

## Blocking findings

- **B1 — Action-hook classifier disagrees with actual CLI parsers (I18-R2).** `src/main.rs:267-277` runs hooks from `classify_action(&args[2..])`; `src/compat/telemetry.rs:515-559,785-1048` is an independent approximation and scans raw tokens for `--json`/help. Isolated fake-curl probes observed notice/config-write/curl side effects on parser/usage failures: `preset add` (exit 1), `show` and `show missing --type=spec` (exit 2), `schema validate foo --verbose` (exit 1), `store unregister id --yes` (exit 2), `context --store=x` (exit 1), `new change foo --initiative x` (exit 1). Further drift: accepts `schema validate --verbose`, duplicate `--json`/`--store`, `--store=x` for commands rejecting attached forms, `--initiative`/`--areas` for `new change`; rejects accepted `schema which a b`/`schema fork a b c`. Raw token scans misclassify option values: `feedback msg --body --json` runs human path but hooks skip; `feedback msg --body --help` runs action but hooks skip. `test/i18.rs:1389-1415` covers only a handpicked subset (65/65 green is insufficient).
- **B2 — Absolute `OPENSPEC_INSTALL_NAME` bypasses collision refusal (I18-R5/I18-D-04).** `src/compat/version_check.rs:588-599,757-776,790-797`: `target.dir.join(&target.name)` resets the base when name is rooted. Probe `OPENSPEC_INSTALL_DIR=<engine dir> OPENSPEC_INSTALL_NAME=/pentapro compat openspec install latest` exited 0, invoked fake `sh`, and omitted refusal; POSIX installer literal `$OPENSPEC_INSTALL_DIR/$OPENSPEC_INSTALL_NAME` resolves to `<engine dir>/pentapro` (current Engine), so protected path is targeted. Same issue corrupts `<target>`/PATH outcome; Windows drive/rooted names analogous. No path-like name test.

## Non-blocking findings

- **N1** Product R1 migration trigger wording ("lacks either field and legacy provides at least one") differs from pinned implementation (`(missing anonymousId && legacy anonymousId) || (missing noticeSeen && legacy noticeSeen)`); partial-field probe lost legacy `enabled:false` and sent telemetry. Contract clarified; add regression test.
- **N2** Unreadable-path wording: implementation matches Node `existsSync` (inaccessible/non-directory ancestor -> missing/enabled; existing invalid/non-object/unreadable -> disabled); contract clarified; add/adjust test wording.
- **N3** `detectShell` error branch unreachable; test named `...shows_on_detect_error` exercises installer metadata error. Contract clarified and test name/seam need cleanup.
- **N4** Parity active-path locator rejection is bypassable by non-normalized tokens (`./pentapro/changes/...`); normalize tokens in `test/parity.rs` and `scripts/tests/test_capability_matrix.py`, add negative control.
- **N5** Release-notes limit wording says “opt-in” telemetry (actually opt-out/default-enabled); use accurate admin/telemetry/user-initiated/declared-endpoint wording.
- **N6** `test/i18.rs:1377` assertion `out.status.success() || out.status.code().is_some()` is tautological; replace with expected outcome.

## Checks run

- Read all seven contract records, overlay, impl reports, complete diff/new files against baseline.
- `git diff --check` clean; `git diff -- Cargo.lock` empty; working tree unchanged after review.
- `cargo test --locked --test i18` — 65 passed, 0 failed.
- Isolated probes `/tmp/opencode/i18-review-probe` with fake curl/sh, no live network, confirmed B1/B2/N1/N2.
- Limits: no live network, no native Windows/macOS runtime, full suites/strict parity/scripts not rerun by reviewer. Coverage gaps mean green suite gives false confidence for B1/B2.

## PDSA

- Plan: read contract/reports/diff; target hook, config, transport/install, feedback, parity paths.
- Do: static full diff review + isolated probes + i18 test run.
- Study: parser/classifier drift causes side effects on invalid commands; install join bypasses protected target check.
- Act: read-only findings reported for correction batch; no edits.

## Lesson candidate

Hand-maintained hook classifiers drift from command parsers; derive action eligibility from the actual parser's successful parse boundary, parse option values before JSON/help detection, use literal installer join semantics for safety checks, and add table-driven parser-rejected path-like tests.
