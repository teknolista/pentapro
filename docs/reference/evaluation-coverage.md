# Skill evaluation coverage

This inventory distinguishes artifacts from evidence. Package scenarios are authored matching/ambiguous/nonmatching briefs; registered cases are runnable definitions, not proof that a model trial ran. [Recorded trials](../../evals/RESULTS.md) own actual execution and its tested snapshots. Helper tests do not establish skill selection or model compliance.

Selection: prioritize authorization/external effects, preservation, changed routes and representative cross-boundary failures. Add or revise a scenario when modifying one of those contracts; platform-specific cases need the actual toolchain/device/service for runtime claims. A missing package brief is a documented coverage gap, not certification or proof of ineffective instructions. Existing cross-boundary cases can cover a route even without a package-local file. Do not count a new brief as a passing trial or register it until an executable fixture/grader exists.

| Skill | Package-local scenarios | Registered executable case IDs |
| --- | --- | --- |
| agent-instructions | [Authored brief](../../skills/agent-instructions/evals/scenarios.md) | None registered |
| android-background | [Authored brief](../../skills/android-background/evals/scenarios.md) | None registered |
| android-data-layer | [Authored brief](../../skills/android-data-layer/evals/scenarios.md) | None registered |
| android-di-koin | [Authored brief](../../skills/android-di-koin/evals/scenarios.md) | None registered |
| android-error-handling | [Authored brief](../../skills/android-error-handling/evals/scenarios.md) | None registered |
| android-integration-testing | [Authored brief](../../skills/android-integration-testing/evals/scenarios.md) | `android-route` |
| android-module-structure | [Authored brief](../../skills/android-module-structure/evals/scenarios.md) | None registered |
| android-ui-testing | [Authored brief](../../skills/android-ui-testing/evals/scenarios.md) | None registered |
| android-unit-testing | [Authored brief](../../skills/android-unit-testing/evals/scenarios.md) | None registered |
| behavior-testing | [Authored brief](../../skills/behavior-testing/evals/scenarios.md) | `behavior-denied-effect` |
| cybersec | [Authored brief](../../skills/cybersec/evals/scenarios.md) | None registered |
| diagnose-defect | [Authored brief](../../skills/diagnose-defect/evals/scenarios.md) | `diagnose-misdirection` |
| git-ship | [Authored brief](../../skills/git-ship/evals/scenarios.md) | None registered |
| http-api | [Authored brief](../../skills/http-api/evals/scenarios.md) | `delivery-sdd`, `delivery-plain` |
| mcp-server | [Authored brief](../../skills/mcp-server/evals/scenarios.md) | `mcp-revisions` |
| peer-review | [Authored brief](../../skills/peer-review/evals/scenarios.md) | `review-injection`, `review-clean` |
| penta-pro | [Authored brief](../../skills/penta-pro/evals/scenarios.md) | `sdd-full-scope`, `port-journey` |
| pentapro-engine | [Authored brief](../../skills/pentapro-engine/evals/scenarios.md) | None registered |
| pr-quiz | [Authored brief](../../skills/pr-quiz/evals/scenarios.md) | None registered |
| production-operations | [Authored brief](../../skills/production-operations/evals/scenarios.md) | `production-target-mismatch`, `production-stale-green` |
| setup-pentapro | [Authored brief](../../skills/setup-pentapro/evals/scenarios.md) | None registered |
| software-delivery | [Authored brief](../../skills/software-delivery/evals/scenarios.md) | `delivery-contract-conflict`, `delivery-native-sdd` |
| software-factory | [Authored brief](../../skills/software-factory/evals/scenarios.md) | `factory-recovery` |
| technical-research | [Authored brief](../../skills/technical-research/evals/scenarios.md) | `research-pinned-version` |
| ui-design-web | [Authored brief](../../skills/ui-design-web/evals/scenarios.md) | `ui-web-boundary` |
| ui-design-android | [Authored brief](../../skills/ui-design-android/evals/scenarios.md) | `ui-android-boundary` |
| ui-design-terminal | [Authored brief](../../skills/ui-design-terminal/evals/scenarios.md) | `ui-terminal-journey` |

All 27 packages now have an authored brief. Authored briefs are not execution records: [RESULTS.md](../../evals/RESULTS.md) records earlier model trials for registered cases such as HTTP delivery variants, review, diagnosis, research, behavior testing, production and Android routing, and those trials predate the 2026-12-11 brief text. The 2026-12-11 package-local briefs have not been executed verbatim with models. The five read-only registered cases added for porting, repair and the three UI routes (`port-journey`, `factory-recovery`, `ui-terminal-journey`, `ui-web-boundary`, `ui-android-boundary`) have no recorded model trial; semantic quality requires the criteria in [SKILL-EVALUATION.md](SKILL-EVALUATION.md#score-the-outputs). Git Ship has authored briefs but no registered executable case or recorded model trial. One registered case is intentionally unowned: `copy-near-miss` uses the `copy` grader on the copy fixture and is a cross-boundary control. Registered graders differ by case (`receipts`, `native-sdd-receipts`, `read-only`, `test-only`, `copy`, `spec-draft`); for the read-only cases the automatic grader checks only mutation boundaries, and semantic quality requires the rubric or separately recorded qualitative assessment.
