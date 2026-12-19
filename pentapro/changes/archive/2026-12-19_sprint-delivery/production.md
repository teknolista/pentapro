# PRODUCTION — Sprint-oriented delivery

## Distribution and compatibility

- Skill instruction packages are distributed through existing collection/plugin routes; no new dependency, CLI, environment variable, host permission or runtime service is introduced.
- Existing installed projects adopt the changed guidance by updating the installed skill package and/or rerunning setup under their own authority; plugin updates do not overwrite customized project agents or existing records.
- New setup runs copy the updated project instruction template pointer; existing projects keep their current instructions until separately reconciled.
- Rollback is ordinary source revert of the instruction/doc/template/version changes; no stored format, migration or external state changes.

## Operational effects

- Sprint state remains in existing files, so projects do not need new directories or tools. Existing change/run files stay readable; template additions are guidance, not parsers.
- The saved Pro5 plan changes only developer planning documentation and grants no implementation/release authority.
- Ignored `.agents/skills` and `.agents/plugin` mirrors in this repository are refreshed to match canonical `skills/` and `plugin/` bytes. Role templates remain unchanged, so tracked `.github/agents`, ignored `.agents/agents` and `.opencode/agents` remain untouched; the three OpenCode model selectors stay verbatim.

## Verification environment

- Linux local host with Python 3.12.6, Node.js v26.15.1 (local delta from the declared CI Node.js 24 family) and Git 2.56.1; deterministic checks use existing `bash scripts/verify.sh`, packaging/generator tests, profile checker and exact shell/Python assertions in PROOF.
- No native Windows/macOS runtime or live host/model trial is claimed for this documentation/instruction change.
