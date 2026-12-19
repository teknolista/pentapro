# PRODUCTION — Sprint follow-up refinements

- Instruction/template/documentation-only patch release; no dependency, CLI, host configuration, migration or runtime service is introduced.
- Existing projects adopt changes by refreshing the installed skill package and optionally reconciling setup guidance under their own authority; plugin updates do not overwrite custom agents, model selectors, records or lessons.
- Rollback is an ordinary source/doc revert. Ignored `.agents/skills` and `.agents/plugin` mirrors are synchronized from canonical source; tracked/ignored agent profiles remain untouched.
- Verification environment: Linux local host, Python 3.12.6, Node.js v26.15.1 (local delta from CI Node 24 family), Git 2.56.1. No Windows/macOS runtime or live model/host trial is claimed.
