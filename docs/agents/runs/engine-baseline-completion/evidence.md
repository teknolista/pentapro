# Baseline completion and documentation synchronization

Maintenance run `engine-baseline-completion`. The developer approved the audited set and requested the correction of the review findings, publication, and refresh of the project-local PentaPRO collection.

## Scope

Read-only verification of the seven prior review reports followed by documentation-only corrections. No Rust source, test, workflow, dependency, skill package or agent body changed. The baseline is `0ece4cb`; the changes below are uncommitted until the authorized shipper publishes them.

## Findings confirmed and corrected

1. **I11 was missing from three pillars.** `pentapro/product/features.md`, `pentapro/project/architecture.md` and `pentapro/production/operations.md` had no accepted I11 section while the archive, PROOF and README did. Added the I11 behavior/design/operating sections with the accepted requirements, CI run 48630821476 and the explicit limits.
2. **Stale current-tense limits.** The I6 and I9 paragraphs still asserted the receipt-temp, `strict_json`, missing-`--run-id` and `--repo` limits and the Windows hard-link/process-tree limits that I11 superseded. Reworded them as historical and linked the I11 supersession.
3. **README range.** `README.md` named I9–I11 as current Engine evidence and omitted I12. Corrected to I9–I12 and cited the I12 CI runs.
4. **I12 still described as pending CI.** `pentapro/process/index.md` and `pentapro/process/engine-roadmap.md` described `i12-ci` as closing in the future. Recorded the actual closure on `e8babd2` by runs 48780891534 and 48780891443.
5. **Oracle-matrix rule lacked its exception.** `pentapro/changes/archive/README.md` said the matrix is required from I4 onward, but `2026-12-10_engine-release-readiness` has none. Documented that readiness/evidence-only changes record the reason in `proof.md`; I10 is the named exception and reconciliations preserve the original matrix.
6. **Bundle history stopped at 3.6.2.** `docs/reference/plugin-distribution.md` omitted the published 3.6.3, 3.6.5 and 3.6.6 changes and the skipped 3.6.4. Added the three entries and explained the gap. Also replaced the stale "27-skill native revalidation pending" table with the 2026-12-11 project-local discovery evidence and its route limits.
7. **Lesson persistence.** Added `LL-035` (consolidate every accepted increment into all five pillars) and extended the triage scope note, because the drift had no automated guard.

## Checks executed

| Command | Result |
| --- | --- |
| `python3 scripts/package_plugin.py --sync` / `--check` | synchronized / checked |
| `python3 scripts/validate_collection.py` | 788 Markdown, 2557 local links/anchors, 27 version checks, 0 issues |
| `python3 scripts/check_script_inventory.py` | 63 in-scope files classified |
| `python3 scripts/run_skill_evals.py --check-cases` | 20 evaluation cases validated |
| `cargo fmt --all --check` | clean |
| `cargo clippy --all-targets --locked -- -D warnings` | clean |
| `cargo test --locked` | 678 passed, 0 failed |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | passed |
| `bash scripts/verify.sh` | exit 0 |
| `target/debug/pentapro lessons check --lessons docs/agents/lessons-learned.md` | 35 entries; no findings for LL-031..LL-035 (legacy LL-001..LL-030 findings remain the documented frozen boundary) |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` | 12/12 profiles current |
| `target/debug/pentapro host diagnose --project .` | 0 invalid, 0 missing, 0 shadowed |

## Installed collection refresh

The project-local collection was reconciled from the canonical source: `skills/` to `.agents/skills`, `plugin/` to `.agents/plugin`, and all six role bodies from `skills/setup-pentapro/assets/agents/<role>/opencode.md` into `.agents/agents/` and `.opencode/agents/`, preserving each host's frontmatter and local model pins. A byte comparison after the refresh reported no remaining differences outside generated `__pycache__`. The installed tree is intentionally Git-ignored; the source packages are the distributed artifacts.

## Independent review

Round 1 returned five blocking findings and four notes; all were corrected in one batch and recorded in `review-round-1.md`. Round 2 re-reviewed the corrected final tree and returned **no blocking findings, ready for publication** (`review-final.md`). The reviewer ran the collection validator (788 Markdown, 2557 links, 0 issues) and `git diff --check`; the Rust suites had already passed on the unchanged source snapshot.

## Developer acceptance

The 2026-12-11 instruction approved the reviewed set, authorized correction of the findings, archiving of any remaining change, publication through `factory-shipper`, and refresh of the installed collection. No active change remained: `pentapro/changes/` contains only `archive/`, and `2026-12-11_engine-transaction-assurance` is already archived. This run records the maintenance; it does not reopen an archived change.

## Limits

Documentation-only verification: no Windows job was rerun locally; the CI citations are the recorded runs 48630821476 (I11) and 48780891534/48780891443 (I12). The host discovery table records project-local discovery, not native plugin-cache behavior. `LL-035` is proposed, not validated by a later increment.
