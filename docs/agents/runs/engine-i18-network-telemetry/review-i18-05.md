# I18 final fresh review `i18-review-05`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-05`; input snapshot `4a98c31351a73abbf7d45d41f3b6fb35148be6a7f0fc9fe82d66abd63c2d18a2`; reviewed source `e23e5a8b36168b6ff862a2fd6f5db4497f351e847f21c88464884642e999054d`; contract `31b55d9a50b2e5fc7904c4a2068eff7c04d4b87f661ae3ae9947a6ef73098249`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: FAIL** — 2 blocking (P2) and 1 non-blocking (P3) findings. Read-only; no project/run-record edits/commits/pushes; probes `/tmp/opencode/i18-review-05-*`.

## Blocking findings

- **B1 [P2] Fresh full-suite flake: copied-engine test races `ETXTBSY`.** `test/i18.rs:3339-3386` (`fs::copy` 3346; execute 3361-3373) copies `pentapro` and immediately executes it while parallel test threads fork children; stress `cargo test --locked --test i18` failed 3/12 with `ExecutableFileBusy` (`Text file busy`) at `.output().unwrap()` test/i18.rs:3373; first full `cargo test --locked` failed 77 passed/1 failed (second full run passed 1095). Fix: prefer same-filesystem hard link to original binary; fallback copy with close/retry spawn on `ExecutableFileBusy` bounded backoff; stress-run i18 repeatedly and full suite to confirm deterministic pass.
- **B2 [P2] Windows drive-relative `OPENSPEC_INSTALL_DIR` not absolute/fail-closed.** `network.rs:349-357` `make_absolute_preserving`, 427-439 `decompose_absolute`, 471-482/550-552 `try_resolve_potential_path`; `version_check.rs:667-672,731-741,900-931`. Windows `Path::is_absolute` false for `C:`, `C:.`, `C:relative`; `cwd.join("C:.")` returns `"C:."` because prefix replaces base; `decompose_absolute` base `"C:"` nonempty so `try_resolve_potential_path` does not fail closed, returns non-absolute `C:openspec.exe`, misses canonical `\\?\C:\engine\openspec.exe` shim collision when shim absent, and passes non-absolute env/display; `C:` literal join appends `\` causing env/display mismatch. Fix: resolve prefix-without-root/root-relative initial install dir using actual OS/current-drive semantics to absolute path, or reject/fail closed with refusal in `try_resolve_potential_path`/resolve target when base lacks root; keep env/display `<target>` absolute; add pure/Windows-target tests for `C:`, `C:.`, `C:relative` including missing-shim collision refusal and zero spawn.

## Non-blocking finding

- **N1 [P3] False `Pass --allow-unknown` hint for `telemetry` object container.** `config_cmd.rs:634-652`: `config set telemetry '{"anonymousId":"x"}'` without `--allow-unknown` prints hint, but adding `--allow-unknown` still rejects container; suppress hint when `contains_runtime_managed_paths(key)`/handle container rejection before hint; add no-hint test.

## Impl-05 verified

- Configured `target.name` outcome correct (`version_check.rs:940-957`, tests symlink-default/custom path-like).
- Runtime reserved exact/prefix/container rejection works; arbitrary unknown `experimental`/`telemetry.foo` accepted; only false hint N1.
- Missing-home isolation localhost/fake-sh marker no spawn; symlink+`..` safety preserved; test integrity/Cargo.lock/Cargo.toml only i18/baseline untouched.

## Checks run

- `run_state scope/check` pass; `cargo test --test i18` 78 pass initially then stress 3/12 ETXTBSY; full suite first failed 77/1, second 1095/0 pass.
- version/parity/config_profile 7/9/8 pass; bin 285 pass; strict parity 9; fmt/Linux clippy/Windows-target check/clippy pass; scripts 258 OK/6 skipped; verify.sh exit0 (955 Markdown/2658/27/0); py_compile; diff clean; Cargo.lock empty.
- Isolated probes config/container/symlink+..; native Windows unavailable (B2 source/compile-traced).

## PDSA / lessons

- Plan: full contract/report/diff review; probes resolver/config/tests.
- Do: gates + stress loop + probes.
- Study: impl-05 notes present; new copied-engine test flaky under parallel load; Windows drive-relative env dir bypass; false hint.
- Act: read-only FAIL; correction batch then full stress/gates and fresh review.
- Lessons: avoid copying+executing executable in parallel tests (hard-link/retry); apply fail-closed shape validation to initial user target paths and symlink targets; avoid misleading bypass hints on container guards.
