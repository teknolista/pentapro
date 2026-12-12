# Final review — I12, collection and harness

Read-only audit of the delivered I12 increment, the follow-up maintenance, the collection packages, the factory roles/process, the harness and the documentation. Two documentation gaps were found and corrected; no functional defect was found.

## Conformance of the delivered work

- I12 requirements R1–R8 and acceptance criteria AC1–AC10 remain satisfied: crash matrices, no-clobber publication, no-follow reads, Unix directory sync, debug-only seam, no CLI/schema/dependency change; independent round-7 verification/review; CI green on the published commit. Evidence: `pentapro/changes/archive/2026-12-11_engine-transaction-assurance/` and `docs/agents/runs/engine-transaction-assurance/`.
- The follow-up items are closed: Android/technical-research briefs (27/27 packages), lesson-schema policy, host discovery evidence and the Windows journey timing margins.

## Findings and corrections

1. **Unowned case undocumented.** `evals/cases.json` registers 20 cases; `docs/reference/evaluation-coverage.md` mapped 19. `copy-near-miss` has `owner: null` and is a cross-boundary preservation control. Corrected with an explicit paragraph; the table stays per-skill.
2. **Late lesson not persisted.** The coupled test-timing lesson from the Windows flake was left in the run return. Persisted as `LL-034` with the current schema, and the triage scope now says it covers the 33 entries present at review time.
3. **Whitespace defect in the new lesson entry.** The first append left a blank line at EOF; `verify.sh` caught it and it was normalized. Final `git diff --check` is clean.

Everything else checked was consistent: README (I1–I12, 27 skills), `docs/README.md` (triage linked), baseline PROOF I11/I12 sections, archived I12 round-7/CI citations, host evidence (Copilot 27/27 skills; OpenCode/Antigravity 6/6 roles), plugin 3.6.6 and 27 version checks.

## Scripts and tests

`check_script_inventory.py` classifies 63 in-scope files. Every maintenance helper has a direct test or a documented, proportionate exception: `test/differential.py` has preflight tests but its full comparison needs the pinned oracle; the I3 fixture generator is deterministic and recorded by hash; `capture_integrations_assets.py` now has CLI help/refusal tests. No unclassified script.

## Harness and factory process

- Six roles resolve on OpenCode and Antigravity (12/12 profiles `current`); `host diagnose` reports no missing or invalid profile.
- The factory contract matches observed behavior: gate binding, run/event ownership, receipt-lane strictness, lesson persistence before acceptance and the shipper packet's dispatch-event scope.
- CI runs both workflows on push and pull request; the current head is green.

## Commands executed

| Command | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 785 Markdown, 2543 links/anchors (includes this evidence file), 27 version checks, 0 issues; Python 227 OK (1 skip); Node 27 + 4 |
| `cargo test --locked` / strict parity | 678 passed / matched |
| `package_plugin.py --check`, `check_script_inventory.py`, `check_agent_profiles.py`, `host diagnose` | 0 / 63 files / current 12/12 / no findings |
| `pentapro lessons check` | 34 entries; `LL-034` conforms |
| `test_lessons_triage` | summary equals matrix; 33 review IDs |

## Limits

The review is artifact-level: it does not re-run Windows-specific journeys locally, does not execute the authored evaluation briefs with models, and treats host probes as discovery evidence only. CI on the final commit is observed after publication.
