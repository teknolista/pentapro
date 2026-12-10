# PROOF — evidence

## Checks

| Check | What it proves |
| --- | --- |
| `python3 scripts/package_plugin.py --check` | plugin inventory and generated metadata agree with `skills/` |
| `python3 scripts/validate_collection.py` (inside `verify.sh`) | links, catalogs, versions and package portability |
| `python3 scripts/check_script_inventory.py` | no unclassified script |
| `bash scripts/verify.sh` | the collection gates pass together |
| `.agents/skills/pentapro-engine/SKILL.md` exists | the installed copy is present |

## Evidence to record

- The verify.sh transcript and the skill count before/after (26 → 27).
- The plugin version before/after (3.5.0 → 3.6.0).
- A smoke that an agent selecting by description finds the new skill (manual or evaluation case).

## Limits

Structural validation proves packaging, links and metadata, not that a host model selects the skill correctly. Host/model trials remain separate evidence.
