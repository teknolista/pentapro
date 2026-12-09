# S13 readiness gap (2026-12-09)

## Snapshot

- Source: CI-certified commit `ce8cd2d879d95de6de012b8723bb74387748519c` on branch
  `i9/engine-full-parity-ci` (repository base `43f833fc8a73b323d7d1ecff79870ee0e5dd7224`).
- Native CI: [run 48424795215](https://github.com/teknolista/pentapro/actions/runs/48424795215)
  passed on Linux x86_64, macOS arm64 and Windows x86_64.
- Rust: 645 tests pass locally; fmt and clippy clean; `scripts/verify.sh` rc 0.
- Differential harness against pinned OpenSpec 2.2.0 (`f1cd852f…`): PASS on Linux.
- Ledger: 285 rows, 92 registry surfaces, 0 missing registry surfaces.
- Matrix: 241 rows, **5 unreferenced** (was 132 before S13).

## Still open (5 matrix rows)

### Distribution and release — 2 rows

`I9-DIST-01`, `I9-REL-01`.

- Only the Linux x86_64 release artifact was built and verified. Per-certified-
  target release artifacts and their install/upgrade/remove smoke journeys are
  not built.
- Native version remains `0.1.0`; the 1.0.0 gate is not met.

### Performance — 2 rows

`I9-PERF-07`, `I9-PERF-08`.

- The Engine has no separate archive-planning mode; only archive execution was
  measured. Planning is recorded as not measured rather than inferred.
- Binary size was measured only for Linux x86_64 (14.555 MiB); the macOS and
  Windows artifacts do not exist yet.

### Supply chain — 1 row

`I9-BOUND-12`.

No advisory database tooling is available offline in this environment. The
dependency set is inventoried (86 crates, 0 unknown licences), but the advisory/
supply-chain review and its disposition remain outstanding.

## Closed by native CI

The 13 XPLAT rows now reference run 48424795215 and record the runner OS,
architecture, toolchain, commit and job IDs in
[s10-platform-evidence.md](s10-platform-evidence.md). The macOS tier uses
`macos-latest` because this repository's hosted-runner configuration rejected
`macos-14`; an arm64 assertion and `sw_vers` output preserve the required tier.
Windows hard-link counting and process-tree cleanup remain explicit limits.

## Gate consequences

- **G-PARITY**: fails in strict mode (`PENTAPRO_PARITY_STRICT=1`) because the 5
  rows above are unreferenced. The default structural run passes.
- **G-XPLAT**: passed by the three-platform native CI run.
- **G-DIST**: pending per-target artifacts and checksums; Linux artifact,
  notices, rollback and generated notes are complete.
- **G-LICENSE**: passed for the Linux artifact; final distribution coverage
  depends on G-DIST.
- **G-PERF**: Linux reference budgets pass; target coverage and archive planning
  stay open.
- **G-VERIFY / G-REVIEW / security-i9 / G-ACCEPT / G-CLOSE**: not started.
- **G-RELEASE**: not granted.

## Next actions

1. Build and smoke-test every certified target artifact and close DIST-01.
2. Record an explicit archive-planning decision (measure a new mode or approve
   the documented gap) and complete the advisory review.
3. Re-run strict G-PARITY; only then consider the 1.0.0 version gate, independent
   verification/review and developer acceptance.
