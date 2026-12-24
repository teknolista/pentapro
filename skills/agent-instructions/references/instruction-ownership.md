# Instruction ownership

Use one owner for each durable rule. Other layers link to that owner or state only their local decision; they do not repeat the normative sentence.

| Layer | Owns | Does not own |
| --- | --- | --- |
| Root `AGENTS.md` | Durable local commands, repository-specific conventions, project facts and scope | Portable workflow rules already owned by a skill or the setup template |
| Setup template (`skills/setup-pentapro/assets/AGENTS.md` in the collection checkout; installed as `assets/AGENTS.md` in that skill) | Portable project guidance installed into new projects | Facts that only the target project can confirm |
| Skill `SKILL.md` | Activation, workflow, stop conditions and essential invariants for that skill | Conditional detail or another owner's contract |
| Skill `references/` | Conditional procedures, formats and detailed checks belonging to that skill | Rules that must apply without loading the skill |
| `penta-pro/` records | Requirements, architecture, operations, evidence and process facts for the project | Reusable workflow instructions |
| `software-factory/references/` | Factory run, invocation, role, delivery and closeout contracts | Ordinary project coding conventions |
| `docs/` | Developer guides, maintenance evidence and historical reviews | Runtime instructions for a consumer project |
| Host configuration | Model, permissions, tools, session and compaction settings | Project requirements or agent workflow policy |

## Rules

- A portable rule belongs in the setup template. A project-specific application belongs in the root instructions.
- A skill's trigger, sequence and stop conditions belong in its `SKILL.md`. Conditional depth belongs in its references.
- A factory contract belongs in `software-factory/references/`; project instructions may keep only the authority rule and a pointer.
- Specification facts belong in `penta-pro/`; root instructions may summarize status and link the canonical records.
- When two layers seem to need the same sentence, keep it in the owning layer and make the other layer point to it. If both must remain self-contained, record why in the owning change.
- The shared `## Token Efficiency` section in root and template is the deliberate cross-layer duplicate; keep the two copies identical or choose one owner and link it.

Standalone packages may repeat family guidance. The native Android packages and the web/Android/terminal UI packages are intentionally self-contained; duplicates inside one family are allowed. A duplicate across different families, or between a skill and the root/template, is a defect unless the ownership map records an exception.

## Check

The PentaPRO collection checkout's maintenance script `scripts/tests/test_instruction_ownership.py` (not installed with the skill package) scans the root instructions, the setup template and every `skills/*/SKILL.md` entrypoint. It fails on new long duplicate sentences across owners while allowing the documented Token Efficiency and package-family exceptions. It does not scan skill `references/`; conditional detail there may restate an owner contract for standalone use. A failure means either move the rule to its owner and link it, or record an explicit exception with the reason.
