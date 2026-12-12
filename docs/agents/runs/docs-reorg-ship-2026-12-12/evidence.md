# Documentation reorganization verification and publication

Run: `docs-reorg-ship-2026-12-12`. Date: 2026-12-12. Orchestrator: main session.

## Scope

Verify the `docs/` reorganization present in the working tree, assess the findings attributed to the last seven responses, correct the actionable items, confirm that no Engine change remained active, refresh the installed collection and publish the approved set through `factory-shipper`.

## Assessment of the prior findings

No repository or session evidence records seven independent model reviews. The seven preceding responses were repeated orchestrator self-verifications of the same reorganized tree. Their substantive findings were:

1. `docs/README.md` did not link the raw requirements note by name. **Valid, corrected** by linking `history/source/requisitos-de-software.md` and `history/source/SDD_step-by-step.md`.
2. `docs/reviews.md` still said to preserve stable report paths while the reports had been consolidated into `history/`. **Valid, corrected** with the 2026-12-12 consolidation statement.
3. Historical `run.json` inputs retain pre-reorganization paths. **Not a defect**: completed records stay immutable evidence for their recorded inputs; the policy is now explicit in `docs/agents/runs/README.md`.
4. External bookmarks to old `main/docs/...` paths will break after publication. **Out of repository scope**; no internal link uses that form.

No Engine implementation, test or contract defect was reported or found. All 21 changes in `pentapro/changes/` are archived, including I1–I12; no active change remained to archive.

## Changes made

- `docs/README.md`: explicit source-note links.
- `docs/reviews.md`: report-path policy reconciled with the `history/` consolidation.
- `docs/agents/runs/README.md`: historical input-path immutability stated.
- Installed collection refreshed from `skills/` and `plugin/`; role profiles rechecked.

## Checks executed

| Check | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0; all Python and Node suites passed |
| `python3 scripts/validate_collection.py` | 777 Markdown files, 2456 local links/anchors, 27 version checks, 0 issues |
| `git diff --check` | clean |
| Installed collection comparison | no differences outside `__pycache__`/`.pyc`; 27 skills; plugin `catalog.json` and `opencode.mjs` equal to source |
| `check_agent_profiles.py --project .` | all installed profiles `current` (12/12) |
| Active changes | none; `pentapro/changes/` contains only `archive/` with complete five-pillar artifacts |
| Engine candidate | `1.0.0` remains a candidate; tag, release and deployment are separate authority |

## Limits

Publication is a normal commit and push on `main`; no merge, tag, release or deployment. External bookmarks are outside this repository's control. Model-trial or host-wide claims are not inferred from structural checks.
