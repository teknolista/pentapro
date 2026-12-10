# Independent verification — I10 reconciliation

## Snapshot

- Base `HEAD`: `adea54073a37d0f021783a5e1211d2a15e366662` (the correction is uncommitted)
- Source-scope fingerprint: `efad08ad1b3a0ad80957a629a7fef3dc004349198ca88af1d3c63f3496201c66`
- Change scope: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- All scope: `632362244f1644043abdfb0e37d7072dbda49562a58fd3cb11e4a42a35725853`
- Reviewed paths: `scripts/engine/advisory_review.py`, its tests, `scripts/check_script_inventory.py`, its tests, `skills/software-factory/scripts/run_events.py` and reference, `skills/pentapro-engine/**`, collection docs/pillars, the I10 archive notes and `ERRATA.md`, the reconciliation contract/run, plugin metadata and the installed `.agents/**`.
- Environment: Linux 6.8 x86_64; Python 3.12.6; Node 26.15.0 (local; CI family Node 24), cargo 1.100.1.

## Result

The executable gates pass on the final corrected source `efad08a`. One blocking finding was raised: the installed `.agents/` copy was stale in two files, contradicting `collection-smoke.md`. The install was refreshed from source; focused recheck `verify-rec-02` confirmed the diff, catalog and plugin entry are equal, all 18 installed profiles current and `collection-smoke.md` matches the tree. `verify-rec-03`/`04`/`05` confirmed the documentation/test deltas; `verify-rec-06` confirms the final heading-only source `efad08a` after archival. No code behavior changed.

| Check | Result |
| --- | --- |
| `advisory_review.py --help` | exit 0, includes `--db-commit` |
| Pinned review at `b6bd079d` | exit 0, `status: pass`, byte-identical to the recorded recheck |
| CLI fixtures | 0 pass / 1 finding / 2 missing / 2 empty / 2 parse failure; stale output removed on fail-closed, preserved on parse failure |
| Mutation: restore pre-parse `args` use | `test_advisory_review` fails with 5 errors — the regression test bites |
| `test_advisory_review` | 16 tests OK |
| `check_script_inventory.py` | 61 in-scope; includes four engine tools |
| `test_check_script_inventory` | 3 tests; omission fixture fails |
| `run_events.py summary` on I10 after branch change | 5 invocations; `append` refuses with `Branch changed` |
| `test_factory_events` | 11 tests OK |
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets -- -D warnings` | pass |
| `cargo test --locked` | 645 passed, 0 failed (22 binaries) |
| Strict parity | 290 rows / 92 surfaces / 241 matrix / 0 open |
| `scripts/verify.sh` | rc 0; 223 + 14 + 26 + 15 Python, Node 27 + 4 |
| `validate_collection.py` | 0 issues; 27 version checks |
| `package_plugin.py --check` | pass |
| `check_agent_profiles.py --project .` | 18 profiles current; six roles |
| `diff -r --exclude='__pycache__' skills .agents/skills` | initially 2 stale files (B1); clean after refresh |

## Findings

- **B1 (blocking, resolved)** — stale installed files: `pentapro-engine/SKILL.md` and `software-factory/references/invocation-events.md`. The install was refreshed; `collection-smoke.md` now reflects the observed tree. This repair does not alter the source fingerprint because `.agents/` is gitignored.
- **N1** — contract wording was stale about in-place I10 edits; the contract now uses the `ERRATA.md` mechanism.
- **N2** — the reconciliation run record was mid-update; it is reconciled at closeout.
- **N3** — the advisory recipe path was aligned to `/tmp/opencode/advisory-db` with an explicit clone/checkout.
- **N4** — a malformed or missing lockfile may surface as a traceback rather than exit 2; documented as a tool limitation, not a security pass.
- **N5** — collection docs agree on 27/3.6.1 where they state versions; no contradiction.
- **N6** — task checkboxes are completed at closeout.
- **N7** — `.agents/` is gitignored and outside every fingerprint; an installed-copy equality gate is a follow-up improvement. The smoke receipt is re-run after source edits.

## Limits

Linux-local checks plus CI for the other targets. The verifier did not execute the archive/publish steps. Independent means a separate review context, not a different human.
