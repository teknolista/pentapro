# S14 closure — I9 acceptance, consolidation and archive (2026-12-10)

## Acceptance basis

- Run: `engine-full-parity`; change archived at
  [2026-12-10_engine-full-parity](../../../../pentapro/changes/archive/2026-12-10_engine-full-parity/change.md).
- The developer reviewed the implementation and ordered the reported gaps
  corrected, then explicitly accepted the implemented set on 2026-12-10 and
  authorized consolidation, archive, commit and a normal push.
- The acceptance was presented and granted with three 1.0-readiness rows still
  open and with independent verifier/reviewer reports not separately produced
  (orchestrator-executed checks and self-review). Acceptance is of the
  implemented set, not of a 1.0 claim.

## Reported observations and dispositions

| Observation | Disposition |
| --- | --- |
| `test/windows_journeys.rs` not declared in `Cargo.toml` | **Confirmed and fixed**: added as a `[[test]]`; it now builds (0 tests on non-Windows by `#![cfg(windows)]`) and is formatted. |
| `run.json` snapshot head stale (`ae83d3f` vs branch HEAD) | **Confirmed and fixed**: record reconciled to the closure snapshot. |
| `implementation-i9` gate still pending | **Confirmed and fixed**: marked passed with the S1–S13 evidence. |
| `capability-matrix.md` / release notes anchored on `ae83d3f` | **Confirmed and fixed**: regenerated against the source revision and `--check` passes. |
| Roadmap "265 linhas" | **Confirmed and fixed**: corrected to 56 requirements and 241 effective matrix rows (268 lines including decisions). |
| `s10` contradicted its own certification section | **Confirmed and fixed**: the pre-certification section is retained as superseded history. |
| `security-threat-model.md` said macOS/Windows were not claimed | **Confirmed and fixed**: verification section now points to the certified runs and keeps the Windows limits. |
| `scripts/engine/README.md` omitted `perf.py` | **Confirmed and fixed**: documented with its real arguments and limits. |
| `events.jsonl` held only spec-review events | **Confirmed and fixed**: implementation, acceptance and shipping invocations are recorded. |
| `pentapro --help` omits `compat`/`audit` families | **Not a defect**: the compatibility facade and native families are routed before the clap parser and are documented in `README.md` and the roadmap; changing help output would alter a tested public string without a contract requirement. Recorded as a known discoverability limit. |
| `validate` returned exit 0 on failures; `show` suggested the exact name | **Not reproducible**: the exit-0 observation came from measuring a piped command. Re-measured without a pipe, `validate --all`, `validate <change>` and `validate --strict` exit 1 on findings, `show` of a missing item exits 1, and `show <change>` without `proposal.md` fails with the pinned not-found diagnostic. No change made. |

## Checks at closure

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets -- -D warnings` | pass |
| `cargo test` | 645 passed, 0 failed (20 integration targets plus unit tests) |
| `cargo test --test parity` | passes: 287 ledger rows, 92/92 registry surfaces, 241 matrix rows, 3 unreferenced |
| `PENTAPRO_PARITY_STRICT=1 cargo test --test parity` | fails only on `I9-BOUND-12`, `I9-PERF-07`, `I9-REL-01` (expected) |
| `scripts/verify.sh` | rc 0 |
| `scripts/engine/capability_matrix.py --check` | pass |
| Native CI | runs 48424795215, 48427361067, 48429867124 green on Linux x86_64, macOS arm64 and Windows x86_64 |
| Differential vs OpenSpec 2.2.0 | last PASS on Linux; not re-executed after the oracle checkout disappeared |

## Consolidation

- Baseline pillars updated: `pentapro/product/features.md`,
  `pentapro/project/architecture.md`, `pentapro/production/operations.md`,
  `pentapro/proof/verification.md`, `pentapro/process/engine-roadmap.md` and
  `pentapro/process/index.md`; `README.md` and the decisions approval record were
  reconciled.
- The parity ledger moved to its consolidated path
  [pentapro/proof/parity-ledger.json](../../../../pentapro/proof/parity-ledger.json)
  and `test/parity.rs`, `scripts/tests/test_capability_matrix.py`, the roadmap
  and the README were updated to the new location.
- The change directory moved to
  `pentapro/changes/archive/2026-12-10_engine-full-parity/`; in-file relative
  links gained the extra archive level and incoming links were repaired.
- Unaffected accepted I1–I8 requirements, scenarios and records were preserved.

## Post-publication correction (2026-12-10)

The primary shipment committed and pushed the closure, then the `Validate Rust
engine` CI run [48523591694](https://github.com/teknolista/pentapro/actions/runs/48523591694)
failed in the Windows job's `Check lints` step with
`error: unused import: Path` at `test/windows_journeys.rs:10`. The cause is
structural: `#![cfg(windows)]` excludes the file from Linux clippy, so declaring
the target exposed a file that had never been linted. The Linux clippy evidence
could not observe it, and the earlier Windows runs predate the declaration.

Correction: `Path` was removed from the `std::path` import (only `PathBuf` is
used), and the journey itself was corrected against the real surfaces:
`compat openspec update --dry-run --json` instead of a non-existent native
`update`; `list --specs --json` for the spec listing and `change["name"]` for
the default change listing; a written proposal plus `ADDED` delta so
`show --type change` and `validate --all` exercise a valid change; and a real
`git init`/commit before `receipt exec`, which requires a Git root. The full
journey was executed on Linux through a temporary cfg-free probe (with `true`
standing in for `cmd /c exit 0`) and passes end to end.
`cargo clippy --all-targets --target x86_64-pc-windows-msvc -- -D warnings`,
`cargo check --tests --target x86_64-pc-windows-msvc` and
`cargo fmt --all --check` pass locally. The failed runs are retained here as
evidence; Windows CI for the correction commit is the gate.

## Publication (2026-12-10)

- Primary closure commit: `2d7caedd8cf36e6e11658b877aafc951ac429288`
  ("chore(engine): archive I9 change and consolidate parity ledger"), created by
  the `factory-shipper` invocation `ship-i9-01`.
- Corrections found by the Windows job: `c7b9174889f0c75ff75cd0126b5bda33f019ed2f`
  (unused import) and `37732467dddbbee56deebdda623cf7752634e676` (journey against
  real `list`/`update`/receipt contracts).
- Green certification of the final tree: engine run
  [48527080753](https://github.com/teknolista/pentapro/actions/runs/48527080753)
  on Linux x86_64, macOS arm64 and Windows x86_64; collection run
  [48527080921](https://github.com/teknolista/pentapro/actions/runs/48527080921).
- Branch `i9/engine-full-parity-ci` and `main` both point at the published line;
  no merge commit, force push, tag, release or deployment.
- Red runs retained as evidence: [48523591694](https://github.com/teknolista/pentapro/actions/runs/48523591694)
  (unused import), [48525877421](https://github.com/teknolista/pentapro/actions/runs/48525877421)
  (journey contract mismatches).
- The run record is frozen at `record_version` 35 with `snapshot.head` naming the
  certified delivery commit `3773246`; the later administrative record updates are
  ordinary commits, not a receipt-only closeout, because the run still has
  required 1.0-readiness gates open.

## Still open (1.0 readiness only)

- `I9-PERF-07` — archive planning has no separate mode and is not measured.
- `I9-BOUND-12` — dependency advisory/supply-chain review is not completed.
- `I9-REL-01` — the 1.0.0 version gate depends on the rows above plus
  independent verification/review.

The native version stays `0.1.0`; the compatibility facade continues to report
`2.2.0`. No tag, GitHub release or deployment is authorized by this change.
