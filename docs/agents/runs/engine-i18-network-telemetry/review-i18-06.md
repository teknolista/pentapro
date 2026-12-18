# I18 final independent review `i18-review-06`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-06`; record_version 20; input snapshot `852c19bc873a0cfc17c73ea280f4e407f992fb7426d85085731819442cb66aa8`; reviewed source `3447865a7c0405f99e567a6cb68bc77742218102a2adbab9268a5478b9fbaf51`; contract `3767f2fdf2c4fe7b21150d0d5e376a539ca1e5db34343809bb86fabf38d840d1`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings; 4 non-blocking P3 notes. Read-only; no edits/commit/push; probes/logs `/tmp/opencode/i18-review-06-*`; snapshots and `run_state check` unchanged.

## Verified resolution of review-05

- **B1 resolved:** `test/i18.rs:160-194` hard-link preference + permission-preserving copy fallback + bounded `ExecutableFileBusy` retry (10→25 ms up to 2 s); copied-engine symlink+.. test uses helper, preserves exec bit, cleans private copy. Independent stress 15/15 default-TMPDIR (cross-device copy-fallback branch) and 10/10 workspace-TMPDIR (hard-link branch), all 78/78; full suite 1096/0; no ETXTBSY.
- **B2 resolved source/compile/Windows-target:** `make_absolute_preserving_checked` `network.rs:355-377` uses `std::path::absolute` on Windows, requires rooted absolute; checked conversion in `try_resolve_potential_path` and `resolve_install_target`; `InstallTarget::try_resolved_path` rejects non-absolute/non-root Windows dirs; install refuses before spawn. Windows-only unit tests C:/C:./C:relative/\dir; Windows-only integration test missing shim `C:.` exact refusal/no shim/no spawn; pure shape tests; Windows-target check/clippy pass. Native Windows runtime unexecuted.
- **N1 resolved:** runtime exact/prefix/container keys rejected before load/write, hint suppressed for non-bypassable cases, ordinary unknown hint retained, arbitrary unknown accepted; probes bytes unchanged.
- **Prior fixes preserved:** target.name outcome, runtime config protection, symlink-aware resolution, missing-home isolation, strict UTF-8, feedback tautology removed, no test weakening, Cargo.toml only `[[test]] i18`, Cargo.lock empty, baseline untouched.

## Non-blocking P3 notes

1. Windows-only copied-engine test `test/version.rs:241-243` fallback copy executes without busy retry (same-volume CI uses hard link; low risk).
2. If `make_absolute_preserving_checked` OS resolution fails, `resolve_install_target` retains raw literal; `try_resolved_path` refuses before spawn (fail-closed), but rare refusal `<target>` may be non-absolute.
3. `current_exe()` failure skips Engine/shim collision guard (`version_check.rs:920-938`); fail-closed refusal preferable in unusual environment where executable path unavailable.
4. POSIX symlink expansion cap returns lexical `Ok` after 40 expansions (`network.rs:529-535`) while Windows errors; unresolved loops cannot execute/overwrite protected targets; optional alignment.
5. Declared limits: native Windows/macOS runtime, full Node differential, live network/upstream services unexecuted; dynamic Markdown count (958 at final verify.sh).

## Checks executed (isolated, no live network)

- `run_state.py snapshot/scope/check` exit 0, snapshots match.
- fmt, Linux clippy all-targets, Windows-target clippy/check-tests pass.
- i18 78 passed + stress 15/15 default TMPDIR + 10/10 workspace TMPDIR; full `cargo test --locked` 1096 passed/29 groups (286 bin, 78 i18, 9 parity).
- strict parity 9; scripts tests 258 OK/skipped=6; `verify.sh` exit0 (958 Markdown/2658 links/27 version checks/0 issues, 66 inventory, 20 cases); py_compile; diff clean; Cargo.lock empty.
- Targeted unit suites network 13/version_check 8/config_cmd 6; version 7; isolated config/collision probes passed.

## PDSA / lesson

- Plan: read all contract/overlay/reports/diff; focus impl-06 fixes/preservation; run static/full/stress/probes.
- Do: dual-filesystem stress, full gates, isolated probes, source trace Windows.
- Study: review-05 findings resolved, gates/stress clean, no blocking; P3 edge notes/limits remain.
- Act: read-only PASS WITH NOTES; no edits; orchestrator owns acceptance follow-up.
- Lesson: treat unavailable safety-reference queries/resolver-cap overflow as refusal rather than proceeding/lexical fallback (source-traced edge).
