# Review — option-C session-model wording at snapshot 82721639 (review-i3-12)

- Run `engine-openspec-validate`; invocation `review-i3-12`; task `review-i3-01`; attempt 12; role `factory_reviewer`; record v28, gates pending.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree; index empty (`git diff --cached --quiet` exit 0).
- Input snapshot `82721639b793133ad3702f7f538b587f2a08646a2acfe3487860ac3ff74743e5`; recomputed with `python3 skills/software-factory/scripts/run_state.py snapshot --project .` before review — fingerprint and HEAD match `run.json:16-19` exactly. `run_state.py check --run-id engine-openspec-validate` exited 0.
- Author `opencode-go/muse-spark-1.3-contributor` (agent `factory_reviewer`, host `unknown`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**Blocking finding — changes requested.** The option-C wording is correct everywhere it was applied, and both installed shipper profiles are clean and consistent, but one shippable text still imposes a specific-model prescription, so the round's "no specific-model gate remains in shippable text" criterion is not met (finding 1).

## Scope reviewed

Read the actual current files: `.opencode/agents/factory-shipper.md` (all 16 lines), `.agents/agents/factory-shipper.md` (all 17 lines), `skills/setup-pentapro/references/factory-setup.md` (`:28`, `:42`, `:48`, `:60`, `:72`), `skills/software-factory/SKILL.md:11`, `skills/software-factory/references/roles.md:31`, `README.md:249` and `README.md:594-597`. Diffed the working tree against HEAD for all six scope files (`git diff -- ...`). Audited all 36 files under `skills/setup-pentapro/assets/agents/` for model pins (`grep model|Terra|Sol|Luna|effort` — only run-record reporting language, no pins). Ran the agent/profile/eval suites, collection validator, eval-case check, plugin check equivalent, `git diff --check`, snapshot/check helper, and targeted greps for specific-model names and the four required guard strings. Engine `src/`/`test/` were not re-exercised (engine unchanged this round; prior i3-11 engine evidence carries over — stated limit).

## Findings

### BLOCKING 1 — `README.md:249` still prescribes specific models and demands respecting them

`README.md:249` states: "Codex templates use Terra for implementation and verification and Sol for specification review, code review and retrospective, with high effort except medium for retrospective. The shipper defaults to GPT-6 Luna with high effort. … Respect the configured model and effort, and do not silently substitute them."

Why blocking:

1. **Factually stale against this snapshot.** All six `skills/setup-pentapro/assets/agents/*/codex.toml` carry no `model`/`model_reasoning_effort` keys (the removal is in this working tree: `git diff` shows `-model = …` / `-model_reasoning_effort = …` across all six roles; `grep -c "^model"` returns 0 for all six). The sentence "Codex templates use Terra … Sol … shipper defaults to GPT-6 Luna" therefore describes templates that no longer exist.
2. **Contradicts the policy adopted in the other five scope files this round.** `factory-setup.md:28` now says "Roles use the current session model … no specific model is required and templates carry no model selection"; `SKILL.md:11` and `roles.md:31` say "current session model/effort"; both installed shipper profiles say "Use the current session model with its available reasoning effort; no specific model is required." README:249's "Respect the configured model and effort, and do not silently substitute them" re-imposes the old regime in the project's most-read shippable text.
3. **Same failure mode that stopped shipping.** `events.jsonl:133` records `ship-i3-01` STOPPED because the "shipper model gate requires proven gpt-6-luna/high". The run's `next_action` is "re-dispatch shipper with the relaxed session-model gate". A reader following README:249 would conclude the shipper must still be GPT-6 Luna/high — defeating the purpose of this round.

Correction required (implementer/orchestrator): reword `README.md:249` to session-model language consistent with `factory-setup.md:28` — e.g. roles use the current session model with its available reasoning effort, templates carry no model selection, developers may change project-local settings — and drop the Terra/Sol/Luna defaults and the "do not silently substitute" instruction. Historical run records and source-attribution notes that name models are provenance and are out of scope; this sentence is policy, not provenance.

### INFORMATIONAL 1 — `factory-setup.md:42` "stricter project-specific model guard" is intentional, not a gate

`factory-setup.md:42` says "Do not remove a stricter project-specific model guard merely because other hosts inherit their session model." Read in full context (setup-rerun preservation of customized project-local profiles alongside "Preserve custom identities, metadata, model/effort, permissions"), this protects a developer's own pre-existing customization from silent template replacement. It does not impose any bundle-required model. No change needed; noted only so a future grep for "model guard" is not mistaken for a leftover gate.

### INFORMATIONAL 2 — installed shipper profiles are gitignored generated copies

Both `.opencode/agents/factory-shipper.md` and `.agents/agents/factory-shipper.md` are gitignored (`.gitignore:270,276`) installed copies. Their bodies are byte-identical (verified by diff excluding frontmatter) and both carry the new session-model wording plus all four guard strings (`git-ship` ×3, `direct request to invoke factory_shipper` ×1, `commit` ×4, `normal push` ×1 per file). They are consistent with the tracked asset templates (`assets/agents/factory-shipper/*.md|toml` contain no pins). Regeneration from the bundle on the next setup/rerun preserves the wording; no action needed.

### INFORMATIONAL 3 — gate/evidence rebind still pending (orchestrator-only)

`run.json:22-47` gates still carry snapshot `88781a2d…` and evidence `*-i3-11.md` while their `reason` fields already name snapshot `82721639…` and the option-C wording. Gates remain `pending`, so there is no false pass. Only the orchestrator rebinds gates when this round's receipts land.

## Checks performed

| Check | Result |
|---|---|
| `run_state.py snapshot --project .` | `82721639b793…74743e5` at `3ab2841c…`, matches input and `run.json` |
| `run_state.py check --run-id engine-openspec-validate` | exit 0 |
| `python3 -m unittest scripts.tests.test_factory_agents scripts.tests.test_agent_profiles scripts.tests.test_eval_isolation` | exit 0: 23 tests passed (7 + 10 + 6) |
| `python3 -m unittest discover -s scripts/tests` | exit 0: 165 tests OK (skipped=1, pre-existing) |
| `scripts/validate_collection.py` | exit 0: 424 Markdown files, 1513 links/anchors, 26 version checks, 0 issues |
| `scripts/run_skill_evals.py --check-cases` | exit 0: `Validated 20 evaluation cases.` |
| `git diff --check` / index | exit 0 / index empty |
| Specific-model audit over the six scope files | only hit is `README.md:249` (finding 1); other five files clean |
| Asset-template audit (36 files) | no model pins; only run-record `model/effort` reporting language |
| Guard strings in both shipper profiles | all four present with the counts above; bodies identical |

## Limits

- Wording-focused review at snapshot `82721639…`: engine `src/`/`test/`, fixtures, differential, corpus/fuzz regenerations, `cargo test`/fmt/clippy, and hosted CI were not re-run; engine behavior evidence is carried over from the i3-11 round (spec-confirm/verification/review-i3-11), consistent with "engine unchanged".
- Linux x86_64, uid 1000 only. Provider-side model/effort and token usage unknown.
- No source, test, fixture, run record, or Git state was modified, staged, or committed. Only this receipt was written (plus the mandated local `AGENTS.log` entry handling owned by the host session).
- This is an independent review receipt, not developer acceptance and not the verification gate. Only the orchestrator updates `run.json`/`events.jsonl`.

## PDSA

- **Plan:** verify the option-C session-model wording is correct, complete, and consistent across the six scope files; confirm no specific-model gate remains in shippable text; confirm guard strings are preserved; run the agent/profile/eval suites.
- **Do:** read all six scope files in full, diffed working tree vs HEAD for each, audited all 36 asset templates, ran the 23 focused plus 165 full Python tests, collection/eval checks, `git diff --check`, snapshot/check helper, and targeted greps.
- **Study:** the wording change is correct and consistent in five of six files (both shipper profiles identical, all guard strings present, asset templates pin-free, all executable checks green). Unexpected result: `README.md:249` was missed — it still prescribes Terra/Sol/GPT-6 Luna and demands respecting them, which is both factually stale and the exact gate pattern this round was meant to remove.
- **Act:** no repository correction made (read-only role); blocking correction routed to the implementer/orchestrator as finding 1. No same-failure retry was needed (single-pass audit, first attempt).

**Lesson candidate (English, for the orchestrator):** Context: a session-model wording change touched five files but missed a sixth in-scope file. Evidence: `git diff` for this round updates `factory-setup.md`, `SKILL.md`, `roles.md`, and `README.md:597`, while `README.md:249` still prescribes Terra/Sol/GPT-6 Luna with "do not silently substitute them" even though all six `codex.toml` templates no longer carry model keys. Cause (confidence: high): the same concept ("configured/selected model") was reworded file-by-file, and the second README occurrence 350 lines from the fixed one was not cross-checked. Correction/result: flagged as the single blocking finding with file:line and replacement direction; all checks otherwise green. Prevention: when a policy phrase is removed, grep the full in-scope file list for the old characteristic tokens (here: `Terra`, `Sol`, `Luna`, `configured model`, `do not silently substitute`) before closing the change — the same technique that verified the `codex.toml` key removal. Limits: applies to shippable instruction/policy text; historical run records and attribution notes that name models are provenance and stay untouched.
