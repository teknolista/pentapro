# I18 fresh implementation review `i18-review-04`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-04`; input snapshot `1a3475a4a61d0861316fbcd2cb6a7cd7484d462c3096e42270cd2ef5a9909715`; reviewed source `35fda52746e2f019137f51ee94354fe6fb521e7e79096168367aaccbe68066f0`; contract `667cb9e30d2dfc60e03a084c611722510c7f0e0d9877ab92b9a9c71bcbf06ae5`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings, 4 non-blocking findings. Read-only; no project/run-record edits; isolated probes `/tmp/opencode/i18-review-04-*`; no live network.

## Non-blocking findings

1. **[P3] Install default-name outcome uses resolved symlink basename instead of declared target name** (`version_check.rs:919-946`): default-name `openspec` symlinked to `othername` omits default outcome line; custom `./openspec` prints default outcome. Use `target.name` (with Windows case rule) for default-name decision; retain resolved path for collision/display/PATH; add symlink-target and `./openspec` tests.
2. **[P2] `config set --allow-unknown` nested runtime-key bypass** (`config_cmd.rs:184-192,620-630,244-258`): `telemetry.anonymousId.extra foo --allow-unknown` writes object clobbering anonymousId; `telemetry.noticeSeen.extra` writes object. Reject paths equal to/prefixed by reserved runtime paths before bypass; add nested negative tests. Also cover container-object `telemetry` mutation noted in verify-04.
3. **[P3] Windows resolver root-relative symlink/reparse edges** (`network.rs:399-408,446-463`): `decompose_relative` drops RootDir/Prefix for symlink targets that are root-relative but not absolute (`\dir\...`), and non-symlink junction/reparse points not followed; source-traced only (native Windows unavailable). Handle root-relative target using current volume root/prefix, canonicalize existing non-symlink/reparse components, document fail-closed residual; pure unit tests where possible.
4. **[P3] `test/version.rs:205-215` missing-home install branch not fail-closed on regression:** inherits system PATH/default installer URL; pass localhost-only source and fake-sh PATH marker/assert no spawn like collision loop.

## Verified corrections

- Review-03 B1 resolved: resolver probed vs Python realpath on 120 symlink/loop/dangling/missing-tail/`..` cases, 0 mismatches; complex symlink+`..` Engine/shim cases exact refusal + zero sh spawns.
- B2/B3 resolved source/compile: Windows names from CARGO_BIN_EXE_pentapro/EXE_SUFFIX, localhost isolation, host temp paths/POSIX gating, Windows-target checks pass; native Windows runtime unverified.
- N1-N4 resolved except nested-key residual above (N2); review-02 P3 resolved (root clamp, early validation/preset hook skips, alias symmetry).
- Integrity: no test weakening; Cargo.toml only `[[test]] i18`; Cargo.lock empty; no baseline/ledger edits/new deps.

## Checks run

- `cargo test --locked --test i18 --test version --test parity`: i18 76, version 7, parity 9 passed.
- Strict parity 9; `cargo test --locked --bin pentapro` 284 passed; scripts tests 258 OK/6 skipped.
- Windows-target check-tests; Linux and Windows-target clippy `-D warnings`; `git diff --check` clean; Cargo.lock empty.
- Isolated probes: resolver fuzz 120 cases, symlink/name outcome repro, nested runtime-key repro.
- Not rerun: full all-suite cargo test, scripts/verify.sh, Node differential, native Windows/macOS, live network.

## PDSA / lesson

- Plan: read contract/overlay/reports; full diff review; probes for resolver/hooks/config/cross-platform.
- Do: focused suites/checks + isolated probes.
- Study: all prior blocking findings resolved; residual P3/P2 notes exact output naming, nested runtime key bypass, Windows resolver edge, missing-home test isolation.
- Act: read-only PASS WITH NOTES; recommend follow-up correction/acceptance batch.
- Lesson: derive semantic flags from declared target name; validate reserved paths by prefix/candidate shape; isolate failure-path install tests fail-closed.
