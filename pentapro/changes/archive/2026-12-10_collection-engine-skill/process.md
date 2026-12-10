# PROCESS — tasks

## Decisions

| ID | Decision |
| --- | --- |
| CSE-D-01 | One dedicated skill instead of expanding `software-delivery`. |
| CSE-D-02 | Route lifecycle to `software-factory`, assessment to `peer-review`, security to `cybersec`. |
| CSE-D-03 | Minor plugin bump `3.5.0` → `3.6.0`. |

## Tasks

- [x] CSE-T1 — author `skills/pentapro-engine/SKILL.md`, the parity reference and the licence.
- [x] CSE-T2 — register the skill in `plugin.json` and bump the plugin version.
- [x] CSE-T3 — synchronize generated metadata (package.json, catalog, host manifests).
- [x] CSE-T4 — update the README catalog, skill count and table of contents.
- [x] CSE-T5 — install the copy under `.agents/skills/`.
- [x] CSE-T6 — run `scripts/verify.sh` and record the result.

## Stop conditions

Stop if the collection validator rejects the new package, if the plugin version gate fails, or if synchronizing metadata would overwrite unrelated host files.
