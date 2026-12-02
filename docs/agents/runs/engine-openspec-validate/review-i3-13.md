# Review — README:249 session-model fix at snapshot 294067d1 (review-i3-13)

- Run `engine-openspec-validate`; invocation `review-i3-13`; task `review-i3-01`; attempt 13; role `factory_reviewer`; record v29, gates pending.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree; index empty (`git diff --cached --quiet` exit 0).
- Input snapshot `294067d13640a811200c3fa50f39c15484250d94e194e35cce0d9512840de35e`; recomputed with `python3 skills/software-factory/scripts/run_state.py snapshot --project .` immediately before finalizing — fingerprint and HEAD match `run.json:16-19` exactly. `run_state.py check --run-id engine-openspec-validate` exited 0.
- Author `opencode-go/muse-spark-1.3-contributor` (agent `factory_reviewer`, host `unknown`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**Pass — no blocking findings.** The review-i3-12 blocking finding (`README.md:249` prescribing Terra/Sol/GPT-6 Luna) is fixed in this snapshot with wording consistent with the other scope files, and the renewed sweep finds no remaining specific-model gate in shippable text. The round's "no specific-model gate remains in shippable text" criterion is met.

## Scope reviewed

Read the actual current files: `README.md:249` (fixed paragraph) and `README.md:594-597`, `skills/setup-pentapro/references/factory-setup.md` (`:28`, `:42`, `:48`), `skills/software-factory/SKILL.md:11`, `skills/software-factory/references/roles.md:31`, both installed shipper profiles in full (`.opencode/agents/factory-shipper.md`, `.agents/agents/factory-shipper.md`). Diffed the working tree against HEAD for the wording scope (`git diff -- README.md`). Swept `README.md` and `skills/` for `Terra|gpt-6|GPT-6|Luna|configured model|silently substitute` and audited all six `skills/setup-pentapro/assets/agents/*/codex.toml` for `^model` keys (0 in all six). Ran the agent/profile/eval suites, collection validator, eval-case check, `git diff --check`, snapshot/check helper, and guard-string counts. Engine `src/`/`test/` were not re-exercised (engine unchanged by this wording delta; prior verify-i3-12 engine evidence carries over — stated limit).

## Findings

No blocking findings. Notes supporting the verdict:

1. **`README.md:249` fix verified.** The paragraph now reads "Roles use the current session model with its available reasoning effort; no specific model is required and templates carry no model selection. Developers may change their project-local settings for their host. …" The `git diff` for this snapshot shows exactly the removal of "Codex templates use Terra … Sol … shipper defaults to GPT-6 Luna … Respect the configured model and effort, and do not silently substitute them" and its replacement with the session-model sentence. A targeted grep over `README.md` for `Terra|Sol|Luna|do not silently substitute|Respect the configured model` returns no hits. The wording matches `factory-setup.md:28` and the `SKILL.md`/`roles.md` session-model lines.
2. **Remaining model-name hits are provenance or generic, not gates.** `skills/` hits: `Terraform` substrings (false positives for `Terra`); `skills/cybersec/evals/scenarios.md:57,59,63` naming GPT-6 Astra for past trial audits (eval provenance, out of scope per the round brief); `skills/peer-review/references/sources.md:82` listing `GPT-6.1 Sol` / `GPT-6 Astra` explicitly as "model identifiers for the user's example" with the disclaimer that they "do not establish that one fixed pair is universally optimal" (attribution, not prescription). `README.md:732` ("configured models remain unverified in the tested host… Confirm those capabilities") and `README.md:1018` (eval runner "configured model service") are generic host-capability notes with no specific-model requirement. `factory-setup.md:28` retains "do not silently substitute a model" but scoped to preserving a developer's own project-local customization (the intentional guard noted in review-i3-12 informational 1), not a bundle-required model.
3. **Installed shipper profiles are gitignored generated copies and carry the session wording.** `.agents/` (`.gitignore:270`) and `.opencode/` (`.gitignore:276`) are both ignored. Both `factory-shipper.md` copies contain "Use the current session model with its available reasoning effort; no specific model is required." Their bodies (from `When directly invoked…`) are byte-identical; only host frontmatter differs (`mode: subagent` vs `name`/`subagent: true`). Guard strings per file: `git-ship` ×3, `direct request to invoke` ×1, `commit` ×4, `normal push` ×1 — same counts as review-i3-12.
4. **Gate/evidence rebind still pending (orchestrator-only).** `run.json:20-48` gates remain `pending` with snapshot `82721639…` / evidence `*-i3-11.md` while their `reason` fields name snapshot `294067d1…`; there is no false pass. Only the orchestrator rebinds gates when this round's receipts land.

## Checks performed

| Check | Result |
|---|---|
| `run_state.py snapshot --project .` | `294067d13640…0de35e` at `3ab2841c…`, matches input and `run.json` |
| `run_state.py check --run-id engine-openspec-validate` | exit 0 |
| `python3 -m unittest scripts.tests.test_factory_agents scripts.tests.test_agent_profiles scripts.tests.test_eval_isolation` | exit 0: 23 tests OK |
| `python3 -m unittest discover -s scripts/tests` | exit 0: 165 tests OK (skipped=1, pre-existing) |
| `scripts/validate_collection.py` | exit 0: 427 Markdown files, 1513 links/anchors, 26 version checks, 0 issues |
| `scripts/run_skill_evals.py --check-cases` | exit 0: `Validated 20 evaluation cases.` |
| `git diff --check` / index | exit 0 / index empty |
| Specific-model sweep over scope files + README + skills | no policy gate; only provenance/generic hits noted above |
| Asset-template audit (6 `codex.toml`) | `grep -c "^model"` returns 0 for all six |
| Guard strings in both shipper profiles | all four present with the counts above; bodies identical |

## Limits

- Wording-focused review at snapshot `294067d1…`: engine `src/`/`test/`, fixtures, differential, corpus/fuzz regenerations, `cargo test`/fmt/clippy, and hosted CI were not re-run; engine behavior evidence is carried over from the verify-i3-12 round, consistent with a wording-only delta.
- Linux x86_64, uid 1000 only. Provider-side model/effort and token usage unknown.
- No source, test, fixture, run record, or Git state was modified, staged, or committed. Only this receipt was written (plus the mandated local `AGENTS.log` entry handling owned by the host session).
- This is an independent review receipt, not developer acceptance and not the verification gate. Only the orchestrator updates `run.json`/`events.jsonl`.

## PDSA

- **Plan:** verify the `README.md:249` correction against the review-i3-12 required correction; sweep once more for any specific-model policy text in shippable files (`README`, `skills/`, installed agent copies); confirm guard strings; run the agent/profile/eval suites.
- **Do:** read the fixed paragraph and all scope lines in full, diffed `README.md` vs HEAD, ran the stale-token greps, the `codex.toml` key audit, the body/guard-string comparisons, and the 23 focused plus 165 full Python tests with the collection/eval checks.
- **Study:** the fix matches the required correction exactly and is consistent with the five other scope files; the renewed sweep surfaced only provenance (eval trials, source attribution), generic host-capability notes, `Terraform` false positives, and the intentional customization-preservation guard — no specific-model gate. All executable checks green on the first pass.
- **Act:** no repository correction needed or made (read-only role); no same-failure retry was needed (single-pass audit, first attempt).

**Lesson candidate (English, for the orchestrator):** Context: re-reviewing a one-paragraph policy fix for leftover specific-model gates. Evidence: `README.md:249` diff shows the exact Terra/Sol/Luna removal; greps for the old characteristic tokens (`Terra`, `GPT-6 Luna`, `configured model`, `silently substitute`) across `README.md` and `skills/` returned only eval-trial provenance, a source-attribution disclaimer, `Terraform` false positives, and one intentional customization-preservation guard. Cause (confidence: high): the first round's file-by-file rewording is now complete, and the token sweep that proved the `codex.toml` key removal generalizes to prose. Correction/result: pass with no blocking findings; all suites green. Prevention: keep the old-token grep list in the change record and re-run it verbatim on the fix round before closing. Limits: token sweeps catch known stale phrases, not novel prescriptions; provenance mentions in run records and eval scenarios must stay excluded from the gate.
