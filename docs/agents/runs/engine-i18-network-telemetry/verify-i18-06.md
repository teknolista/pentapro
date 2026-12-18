# I18 final independent verification `i18-verify-06`

- Run: `engine-i18-network-telemetry`; invocation `i18-verify-06`; record_version 20; input/all snapshot `852c19bc873a0cfc17c73ea280f4e407f992fb7426d85085731819442cb66aa8`; source `3447865a7c0405f99e567a6cb68bc77742218102a2adbab9268a5478b9fbaf51`; contract `3767f2fdf2c4fe7b21150d0d5e376a539ca1e5db34343809bb86fabf38d840d1`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings; 4 non-blocking observations. `run_state check` exit 0 before/after, snapshots unchanged. Read-only; isolated env/target `/tmp/opencode/i18-verify-06`, offline, no live network/edits/commit/push.

## Non-blocking observations

1. Native Windows/macOS runtime unexecuted: Windows drive/root-relative resolution, fail-closed missing-shim collision/reparse verified by source trace, pure unit tests, Windows-target compile/clippy/check-tests only.
2. Dynamic Markdown count: `verify.sh` reports 958 Markdown/2658 links/27 version checks/0 issues (impl-06 957; verify-05 955); acceptance docs should quote final run or avoid static count.
3. Windows-only test copy fallback `test/version.rs:241-243` uses copy if hard_link fails then single spawn without ExecutableFileBusy retry; standard same-volume CI uses hard link; low-risk cross-volume race; harden if native CI shows.
4. If `make_absolute_preserving_checked` OS resolution fails, `resolve_install_target` retains raw literal and `try_resolved_path` rejects before spawn; safety fail-closed/zero side effects, rare refusal `<target>` not absolute.

## impl-06 retest

- B1 ETXTBSY resolved: hard-link/copy+permission fallback + bounded retry (`test/i18.rs:164-197`), copied-engine symlink+.. test uses both and checks exec bit; fresh stress i18 **15/15 clean 78/78**, full suite 1096/0; no ETXTBSY.
- B2 Windows drive/root-relative resolved source/compile: `network.rs:355-376,507-514` checked absolute via `std::path::absolute` requiring absolute+root; `InstallTarget::try_resolved_path` rejects non-absolute/non-root dirs on Windows; `resolve_install_target` resolves initial env dir; install fails closed before spawn; Windows-only unit/integration tests cover C:, C:., C:relative, \dir and missing shim; Windows-target checks pass.
- N1 false container hint resolved: config_cmd suppress hint for runtime prefix/container; independent probes telemetry object with/without allow-unknown exit1 no hint, exact runtime prefix rejected no hint, ordinary unknown prints hint, experimental true accepted.
- Copied-engine symlink+.. probes 4 cases exact refusal/zero spawn; preserved target.name outcome, runtime config rejection, strict UTF-8, mixed-token parity, hook boundaries.

## Requirement matrix

R1 PASS | R2 PASS | R3 PASS | R4 PASS | R5 PASS WITH WINDOWS RUNTIME LIMIT | R6 PASS | R7 PASS.

## Checks executed (fresh isolated offline)

- `cargo fmt --all --check` pass.
- `cargo test --locked` — 29 groups, **1096 passed / 0 failed / 0 ignored** (286 bin, 78 i18, 9 parity).
- `cargo test --locked --test i18` stress ×15 — 15/15 all 78/78 passed.
- strict parity 9; Linux clippy `--all-targets -D warnings` pass; Windows-target clippy/check-tests pass.
- scripts tests 258 OK/skipped=6; `scripts/verify.sh` exit 0 (958 Markdown/2658 links/27 version checks/0 issues, 66 inventory, 20 cases); py_compile; git diff check clean; Cargo.lock empty; Cargo.toml only `[[test]] i18`.
- Independent config/symlink probes pass; `run_state check` pass.

## Limits / PDSA

- No native Windows/macOS runtime, full Node differential, live network/upstream installer/GitHub/PostHog/gh, acceptance/archive/publication.
- Plan/Do/Study/Act: fresh gates, stress 15/15, probes, Windows source trace; all impl-06 fixes verified; only declared limits/dynamic count/edge notes; read-only PASS WITH NOTES; no source changes required.
- No new lesson identified; impl-06 lessons supported.
