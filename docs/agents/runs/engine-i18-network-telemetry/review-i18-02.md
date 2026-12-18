# I18 implementation review `i18-review-02`

- Run: `engine-i18-network-telemetry`; invocation `i18-review-02`; input snapshot `8108784fbd8baf6bacc024095a95f7d8f7b5a9c0604aae17eb50814d7358a1b3`; reviewed source `dd02c3c93124ff8c6e12052b7c8562cc09ea78e313a2ded178a9f3811faaa2d6`; contract `56e7fe838a7eb2f208e6db136a669ba02e3903982bb6abd9938ea4c82372d9c9`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings, 4 non-blocking P3 notes. Read-only; no project/run-record edits; working tree unchanged; no commit/push.
- Note: completed result arrived after restart interruption; orchestrator recorded invocation interrupted before result delivery. Preserve as review evidence; reconcile accounting/use current review-03 if needed.

## Prior findings resolution

- **B1 resolved:** `classify_action` removed; parser-boundary `begin_action` across handlers; `main.rs:267-277` reset/take; ~55 isolated rejected/help/usage/duplicate/attached/option-value probes zero notice/config/tip/curl; accepted/option-value forms track; schema accepted forms print notice before NOTE; `cli_init_with` seam preserves standalone compilation.
- **B2 resolved:** `resolved_path` POSIX literal concat/Windows append normalization (`version_check.rs:643-674`) used for collision/display/PATH/default-name (`865-914`); isolated `/pentapro`, `/openspec`, `//pentapro`, `./pentapro`, dot-segments, surplus `..`, symlink dir all refused `sh=0` exact target before spawn.
- **N1–N6 resolved:** corresponding-field migration tests; existsSync cases; infallible tip decision/metadata error naming; normalized active-path locators + negative controls; release-notes wording; tautological assertion replaced; bounded stderr cap; explicit 376; acceptance baseline untouched.

## Non-blocking findings

- **N1 (P3) `normalize_absolute` surplus `..` above root** (`src/compat/network.rs:358-369`): rooted absolute path pushes `..` instead of ignoring at root; collision still detected via canonical `same_path_potential_with_platform`, but `<target>` can display `/../home/...` for deep dot-segment names. Fix: ignore surplus ParentDir for rooted absolute; add odd-surplus unit/display test.
- **N2 (P3) early validation hook classification ambiguity** (`version_check.rs:515-519` update --json without dry-run, `version.rs:141-149` invalid release version, `config_cmd.rs:718-723` reset without --all return before `begin_action`, while analogous post-parse errors run hooks). Safe/intended “usage checks before begin_action” per impl-03 but not explicitly documented/tested; either move hook or document/test.
- **N3 (P3) variadic preset help/option edge** (`preset_cmd.rs:374-391,1690-1700`): `preset add --help repo`, `preset add foo --help`, `preset add --bad repo`, `preset extract --help folder` treated as positionals and run hooks before failing; canonical `preset add --help` skips hooks. Reject option-like/help tokens before begin_action or document inherited parser limitation.
- **N4 (P3) Rust review negative-control alias omission** (`test/parity.rs:1713-1716`): review reason loop covers `./`/mid-segment but not `pentapro/changes/openspec-network-telemetry/../openspec-network-telemetry/oracle-matrix.md`, covered for evidence and Python; add third alias.

## Checks run

- Read all 7 contract records, overlay, impl-01..03, spec-review-04, verify-01, review-01, run record/events, complete diff vs baseline.
- `cargo test --locked --test i18` 71 passed; `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` 9 passed; full `cargo test --locked` all suites 0 failed; scripts tests 258 OK/skipped 6; `scripts/verify.sh` exit 0; fmt; Linux+Windows clippy/check; `git diff --check` clean; Cargo.lock empty; Cargo.toml only `[[test]] i18`.
- Isolated fake-transport probes for hooks/accepted forms/install path-like/symlink/edge cases passed.
- Limits: no live network in harness; no native Windows/macOS; Node differential not run; Linux PTY via `script(1)`. One early exploratory direct `pentapro` invocation used isolated temp HOME but inherited system `curl`, so it may have attempted a telemetry POST containing only standard anonymous event fields (no secrets/args/paths); all subsequent probes used fake transport.

## PDSA

- Plan: trace changed hooks/installer/transport/tips/parity paths; independently verify gates.
- Do: static diff review + broad probes + full checks.
- Study: B1/B2/N1-N6 resolved; residual P3 normalizer/hook-boundary/preset-help/test-alias notes.
- Act: read-only PASS WITH NOTES; no edits.

## Lesson candidate

Parser-boundary hooks still need explicit per-handler usage-vs-action classification and option-like token tests; safety-path normalizers must clamp root traversal for display/fallback comparisons.
