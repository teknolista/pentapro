# S13 readiness gap (2026-12-09)

## Snapshot

- Source: I9 primary commit `94228d14b256b5f8402b94dc5f2ee25b370dde7c` (base `43f833fc8a73b323d7d1ecff79870ee0e5dd7224`).
- Rust: 645 tests pass; `fmt` and `clippy -D warnings` clean; `scripts/verify.sh` rc 0.
- Differential harness against pinned OpenSpec 2.2.0 (`f1cd852f…`): PASS on Linux.
- Ledger: 272 rows, 92 registry surfaces, 0 missing registry surfaces.
- Matrix: 241 rows, **18 unreferenced** (was 132 before S13).

## Still open (18 matrix rows)

### Platform certification — 13 rows

`I9-XPLAT-01`, `02`, `03`, `05`–`14`.

The code compiles for Linux, macOS arm64/x86_64 and Windows x86_64, and the CI
workflow defines `ubuntu-24.04`, `macos-14` (arm64 assertion) and
`windows-2022` jobs. **None of the macOS/Windows jobs has executed**, so no
native run ID, toolchain or journey evidence exists. Linux local execution is
recorded but is not a CI runner certification. Per-platform path, mode/ACL,
link, atomic-replace, lock, process-tree, completion, opener and CRLF behaviour
therefore remains uncertified.

### Distribution and release — 2 rows

`I9-DIST-01`, `I9-REL-01`.

- Only the Linux x86_64 release artifact was built; per-certified-target
  artifacts, checksums and smoke journeys are incomplete.
- Native version remains `0.1.0`; the 1.0.0 gate is not met.

The Linux container now includes `THIRD-PARTY-NOTICES.md`, and a real
previous-artifact rollback smoke passed on Linux. The capability matrix and
release-notes draft are generated from the ledger by
`scripts/engine/capability_matrix.py`.

### Performance — 2 rows

`I9-PERF-07`, `I9-PERF-08`.

- The Engine has no separate archive-planning mode; only archive execution was
  measured. Planning is recorded as not measured rather than inferred.
- Binary size was measured only for Linux x86_64 (14.555 MiB); other targets
  have no artifact.

### Supply chain — 1 row

`I9-BOUND-12`.

No advisory database tooling is available offline in this environment. The
dependency set is inventoried, but the advisory/supply-chain review and its
disposition remain outstanding. The I9 threat-model delta is recorded in
[security-threat-model.md](security-threat-model.md); advisory review is still
part of the pending `security-i9` gate.

## Gate consequences

- **G-PARITY**: fails in strict mode (`PENTAPRO_PARITY_STRICT=1`) because the 18
  rows above are unreferenced. The default structural run passes and reports the
  exact gap.
- **G-XPLAT**: pending native runner evidence.
- **G-DIST**: pending per-target artifacts and checksums; Linux artifact,
  notices, rollback and generated notes are complete.
- **G-LICENSE**: MIT/OpenSpec notices, third-party inventory, SBOM and the
  no-unknown-licence disposition are verified for the Linux artifact.
- **G-PERF**: Linux reference budgets pass; target coverage and archive planning
  stay open.
- **G-VERIFY / G-REVIEW / G-SECURITY / G-ACCEPT / G-CLOSE**: not started.
- **G-RELEASE**: not granted.

## Next actions

1. Execute the three-platform CI matrix from an authorized revision and attach
   the run IDs to the XPLAT rows.
2. Build and smoke-test every certified target artifact.
3. Record an explicit archive-planning decision (measure a new mode or approve
   the documented gap) and complete the advisory review.
4. Re-run strict G-PARITY; only then consider the 1.0.0 version gate, independent
   verification/review and developer acceptance.
