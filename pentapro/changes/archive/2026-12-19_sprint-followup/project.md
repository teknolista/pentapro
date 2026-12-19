# PROJECT — Sprint follow-up refinements

- **Predecessor boundary.** `pentapro/changes/archive/2026-12-19_sprint-delivery/` is accepted and frozen; this successor records only the post-evaluation refinements. No archived record, run ledger or report is rewritten.
- **Small, targeted text changes.** Update existing owners only: `software-factory` execution/roles/SKILL/evals; `penta-pro` SKILL/discovery/change-specification/assets-change/project template/`assets/process.md` readiness checklist + template version/evals; `software-delivery` SKILL/references/evals; README catalog and plugin bundle history/metadata; guide refinements only where needed.
- **Decision-record template.** Add a compact structured section to `penta-pro/assets/change/project.md`; do not impose structured records for routine choices.
- **Criteria/scenario wording.** Allow Given/When/Then or equivalent structured examples without forcing Gherkin; keep observable behavior and feasible checks as the requirement.
- **Verification integrity.** State expected failing check/reason when test-first applies and explicit no-weakening obligation; reviewers apply adversarial false-green/base-versus-changed lens with blocking status when evidence is invalidated. Preserve existing `peer-review`/`behavior-testing` ownership; no new role.
- **Validation record.** Add one dated validation record in `skills/software-factory/evals/scenarios.md` summarizing the actual executed `sprint-delivery` maintenance sprint and its limits; authored cases remain distinct from executed evidence and no universal behavioral claim is made.
- **Versions/metadata.** Advance `software-factory` to 1.5.1, `penta-pro` to 4.2.1, `software-delivery` to 2.2.1 and plugin bundle to 3.7.1; update `skills/penta-pro/assets/process.md` `Template version` to 4.2.1, README catalog, `docs/reference/plugin-distribution.md` history/current bundle, generated metadata via `package_plugin.py --sync`, and ignored `.agents/skills`/`.agents/plugin` mirrors. Keep `.opencode` model selectors and profiles untouched.

## Risks and mitigations

- Avoid duplicating long normative sentences across SKILL.md owners: keep additions concise and owner-specific; run ownership/template/collection tests.
- Avoid scope creep: no runtime code, no new roles/framework, no future PDP implementation; verify changed-path allowlist.
- Keep archived records and run evidence frozen; reference predecessor paths only.
- Ensure final untracked Markdown EOF has exactly one newline and staged candidate cleanliness is verified before shipping.
