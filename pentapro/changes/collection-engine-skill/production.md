# PRODUCTION — installing and maintaining the skill

## Maintainer

1. Edit `skills/pentapro-engine/SKILL.md` or its `references/`.
2. Bump the skill `metadata.version` for a behavioral change.
3. Bump the plugin minor version in `plugin.json` when the skill inventory changes.
4. Run `python3 scripts/package_plugin.py --check`; if it reports stale metadata, run the synchronize mode documented in the README.
5. Run `bash scripts/verify.sh`.

## Installed copy

The project-local installation under `.agents/skills/` is a copy, not a symlink. Refresh it after a source change by copying the package directory:

```sh
rm -rf .agents/skills/pentapro-engine
cp -R skills/pentapro-engine .agents/skills/pentapro-engine
```

The installed copy is untracked and never overrides the source of truth under `skills/`.

## Limits

Installation does not activate the skill in every host automatically; the host must discover `.agents/skills` or the exported plugin. This change does not modify host configuration, hooks, permissions or global settings.
