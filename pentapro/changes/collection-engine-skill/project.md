# PROJECT — skill design

## Structure

`skills/pentapro-engine/SKILL.md` is the single entrypoint. It orients the agent in the Engine module map, states the parity and platform-test invariants, names the evidence tooling, and lists the definition-of-done commands. Conditional detail lives in `references/parity-ledger.md` (schema, surface-key grammar, adding a row, gate commands). `LICENSE` mirrors the collection MIT licence.

## Decisions

- **CSE-D-01** — One skill, not a revision of `software-delivery`, because Engine-specific invariants (ledger, declared targets, platform lint, release evidence) would bloat the generic delivery owner.
- **CSE-D-02** — Route lifecycle to `software-factory`, independent assessment to `peer-review` and security to `cybersec`; the new skill owns Engine implementation knowledge only.
- **CSE-D-03** — Minor plugin version bump (`3.5.0` → `3.6.0`) because the skill inventory changes.

## Compatibility

Skill selection is by description, so the new description must not overlap the delivery, review or security owners. The installed collection is a local copy; the canonical source stays under `skills/`.
