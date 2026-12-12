# I12 documentation synchronization — evidence

Maintenance run after the I12 increment closed. Scope: synchronize current-tense documents with the accepted/archived/CI-verified I12 state, close the documentation debt reported in the collection review, add two evaluation briefs, and refresh the installed project collection.

## Changes

- `README.md`: I1–I12 statement plus an I12 summary and archived-change link.
- `docs/README.md`: roadmap line now says I1–I12.
- `pentapro/README.md`: removed the stale hardcoded 24-package count.
- `pentapro/proof/verification.md`: added the I11 and I12 verification sections, including the I12 source snapshot, CI runs and residual limits.
- Archived I12 change: corrected the round/source citations to `7826e4d4`/round 7 and recorded the published CI runs; `I12-CI` is now passed instead of a pending deviation.
- `skills/software-factory`: logical role IDs standardized with hyphens; the underscore host `name` form is documented as a mapping, not a second logical identity.
- Evaluation: authored briefs for `agent-instructions` and `pr-quiz`; `docs/reference/evaluation-coverage.md` updated. The eight Android implementation/testing routes remain documented no-brief gaps.
- Versions: `agent-instructions` 1.2.2, `pr-quiz` 2.0.1, plugin 3.6.3; generated plugin metadata synchronized.
- Installed collection refreshed: `.agents/skills` and `.agents/plugin` copied from this source tree; the six role profiles remain current for OpenCode and Antigravity.

## Commands actually executed

| Command | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 768 Markdown, 2528 local links/anchors, 27 version checks, 0 issues (the count includes this evidence file); Python 223 tests OK (1 skipped); 14/26/15 helper suites; Node 27 + 4; `git diff --check` clean |
| `python3 scripts/package_plugin.py --check` | exit 0 |
| `python3 scripts/validate_collection.py` | exit 0, 0 issues |
| `python3 scripts/check_script_inventory.py` | exit 0, 61 in-scope files classified |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project . --host opencode --host antigravity` | `status: current`, 12/12 profiles |
| `diff -rq skills .agents/skills` / `plugin .agents/plugin` | no differences |

## Limits

Documentation, skill-resource and installed-copy maintenance only: no Rust source, test, dependency, workflow, journal, CLI or accepted contract changed. The I12 runtime claims keep their recorded scope (three CI runners; Unix-gated crash/read matrices; no empirical power loss or unsupported-hard-link filesystem). New evaluation briefs are authored scenarios, not executed model trials.
