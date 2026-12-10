# Installed collection check — 2026-12-10

## Inventory

| Check | Result |
| --- | --- |
| Source skills | 27 |
| Installed `.agents/skills` | 27 |
| Plugin version | 3.6.1 |
| `pentapro-engine` skill version | 1.0.1 |
| Source/installed diff (excluding `__pycache__`) | clean at final source `0416794`, verified by `verify-rec-05` |
| Installed factory roles | six |
| `check_agent_profiles.py --project .` | `current` (18 installed profiles) |
| `package_plugin.py --check` | pass |
| Catalog entries | 27 |

## Commands

```sh
rsync -a --exclude '__pycache__' skills/ .agents/skills/
cp plugin/catalog.json .agents/plugin/catalog.json
cp plugin/opencode.mjs .agents/plugin/opencode.mjs
diff -r --exclude='__pycache__' skills .agents/skills
python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .
python3 scripts/package_plugin.py --check
```

The installed `pentapro-engine` copy includes the corrected advisory command, the authored scenario brief and the final source wording. The `software-factory` reference includes the qualified Python-helper summary sentence. The diff was re-run by `verify-rec-05` after the final source edit. The six factory role profiles were already current and are unchanged.

## Limits

The installation is untracked and is not part of the published commit. Discovery and model selection remain host-dependent; this check proves file presence and content equality, not behavior in every host.
