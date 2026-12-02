# Review — I3 harness corrections at snapshot 88781a2

- Run `engine-openspec-validate`; invocation `review-i3-11`; task `review-i3-01`; attempt 11; role `factory_reviewer`; record version 24.
- Repository `/home/dever/workspace/teknolista/pentapro`, branch `main`, HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`, uncommitted working tree; index empty (`git diff --cached --quiet` exit 0).
- Input snapshot `88781a2de5897ede6b8edc07d626e84a4c02ed4be8245006fdf71b7e751d5af5`; `run_state.py snapshot --project .` reproduced it before this receipt, and `run_state.py check --run-id engine-openspec-validate` exited 0. This receipt is under the helper-excluded `docs/agents/runs/` path.
- Author `opencode-go/muse-spark-1.3-contributor` (agent `factory_reviewer`, host `unknown`). Provider-side model/effort and token usage were not independently observed.

## Verdict

**No blocking findings.**

The five harness corrections are legitimate, complete for their stated purpose, and introduce no regression or overclaim at this snapshot. The no-model agent schema change is real across all six Codex templates with matching test updates; the description-customization test correctly replaces the obsolete model-mutation simulation; the new `test_eval_isolation.py` adds genuine (bounded) coverage rather than a tautology; `scripts/cli/` is fully removed with no dangling references; and `process.md`/`README.md` wording is now accurate. Remaining items are documentation-sync and record-hygiene notes, not source, test, or documentation overclaims.

## Scope reviewed

Read the actual current files: `scripts/tests/test_factory_agents.py`, `scripts/tests/test_agent_profiles.py`, `scripts/tests/test_eval_isolation.py`, `scripts/eval_isolation.py`, `skills/setup-pentapro/assets/agents/*/codex.toml`, `skills/setup-pentapro/scripts/check_agent_profiles.py`, `skills/setup-pentapro/references/factory-setup.md`, `pentapro/changes/openspec-validation/{product,process}.md`, `README.md`, `src/main.rs`, `skills/` directory listing, `run.json` (read-only), `events.jsonl` tail (read-only), prior `review-i3-10.md`, `spec-confirm-i3-10.md`, `verification-i3-10.md`. Ran targeted probes: the three affected Python test modules, `scripts/validate_collection.py`, `scripts/run_skill_evals.py --check-cases`, `scripts/package_plugin.py --check`, `git diff --check`, snapshot/check helper, and grep audits for `model`/`scripts/cli`/validate wiring. I did not trust summaries for counts or test outcomes. Engine `src/` and `test/` mtimes are unchanged since `f1d0105` (`src/*` 2026-11-27/29, `test/compat.rs` 2026-12-02 04:40, `test/differential.py` 2026-11-30), so no fresh engine differential was required for this harness-focused review.

## Corrections verified

1. **No-model Codex schema change is legitimate and complete.** All six `skills/setup-pentapro/assets/agents/*/codex.toml` now contain exactly `name`, `description`, `developer_instructions` (verified e.g. `skills/setup-pentapro/assets/agents/factory-shipper/codex.toml:1-5` parses to `['description', 'developer_instructions', 'name']`; `grep -c "^model"` returns 0 for all six). `scripts/tests/test_factory_agents.py:17-21` requires the three string keys and asserts `assertNotIn("model")` / `assertNotIn("model_reasoning_effort")`; `:38-40` applies the same guard to the shipper profile; `:110-115` restricts the allowed set to the three keys with no effort-enum check. The 7-test module passes. No remaining source reads `role["model"]`: the only `model_reasoning_effort` hit in executable code is `scripts/run_skill_evals.py:121`, which passes `--model`/`-c model_reasoning_effort=` to the external eval CLI, unrelated to the factory-agent template schema. `check_agent_profiles.py:35-46,67-75` compares metadata dicts generically and does not assume a `model` key, so removal does not break profile checking. Developer authorization is carried in the packet (`Codex unused, model pins removed`) and corroborated by the logged developer direction to drop the unused CLI subtree; the template diff itself (`-model = ...`, `-model_reasoning_effort = ...` across all six roles) matches that authorization exactly.
2. **Description-customization test change is correct.** `scripts/tests/test_agent_profiles.py:41-49` replaces the obsolete `gpt-6-luna`/`"high"`→`"medium"` mutation (which would no longer touch metadata after model removal) with `authorized Git commit`→`project-selected commit` in the description. This exercises the real `metadata_customized` path: `check_agent_profiles.py:69` sets `metadata_customized = actual_meta != expected_meta` where codex metadata is `{name, description}` (`:37`), while `:70-75` keeps `status == current` when the body is unchanged. The test asserts `code == 0`, `metadata_customized` true, and byte-identical body. All 10 tests in the module pass, including `test_all_six_hosts_match_without_writes` and `test_tracked_checkout_roles_match_the_packaged_body_and_settings`.
3. **New `test_eval_isolation.py` is genuine bounded coverage, not a tautology.** `scripts/tests/test_eval_isolation.py:27-34` pins `WORKSPACE == "/workspace"`, scratch/address-space ordering, and bootstrap rlimit/exec tokens; `:36-50` exercises `has_direct_path` on a real file, a symlink (rejected), and a missing non-symlink; `:52-57` proves `command()` refuses without Bubblewrap; `:59-74` (with `bwrap`/`is_file` mocked) asserts `--unshare-user`, `--unshare-pid`, `--die-with-parent`, `--clearenv`, `/workspace` mapping, trailing `true`, and `--ro-bind` vs `--bind` for read-only. `:76-80` inspects `probe_offline` source for `EROFS`, `AF_INET`, `os.fork()`, `RLIMIT_AS`, `ST_RDONLY`. These assertions would fail on real regressions (changed workspace, writable read-only bind, symlink acceptance, dropped bootstrap/probe controls) because they check `scripts/eval_isolation.py:13-15` constants, `:36-42` symlink logic, `:44-79` argv construction, and `:124-179` probe controls against independently written expectations. All 6 tests pass. The bound is explicit: host-safe only, no live `bwrap`/seccomp execution (finding 4).
4. **`scripts/cli/` removal is complete with no dangling references.** `ls scripts/cli` fails (no such directory); `git ls-tree -r HEAD --name-only | grep scripts/cli` is empty (nothing tracked at HEAD to leave behind); `grep -rn "scripts/cli"` over the tree returns no matches. Packaging and validation do not reference it (`scripts/package_plugin.py --check` passed; `scripts/validate_collection.py` passed with 421 Markdown files / 1513 links / 26 version checks / 0 issues). The logged developer direction (`AGENTS.log` tail: `remover subdiretório cli, não será mais necessário`) authorizes the removal.
5. **`process.md`/`README.md` wording is accurate.** `pentapro/changes/openspec-validation/process.md:3` now says "Five unrelated untracked numbered developer notes", fixing the stale "Three" flagged in `spec-confirm-i3-10` finding 3 (`docs/1-*` … `docs/5-*` present; `HANDOFF.md:35` lists five). `README.md:33` describes `validate ID --type spec [--json] [--strict]`, warning-fails-only-with-`--strict`, and the capability-directory symlink trust boundary; this matches `src/main.rs:79,116` usage wiring and `product.md:17` I3-006 (validate reads through the selected symlink, content outside the project possible, trusted-project/isolation guidance). `README.md:37` says the bundle has 26 skills while project installations show 24 because the three `ui-design-*` variants present as one `ui-design` role; `ls -d skills/*/` confirms 26 entries including `ui-design-android`, `ui-design-terminal`, `ui-design-web`. `scripts/run_skill_evals.py --check-cases` still validates 20 evaluation cases and `git diff --check` is clean.

## Findings — informational, non-blocking

### INFORMATIONAL 1 — `factory-setup.md:28` still describes Codex model pins

`skills/setup-pentapro/references/factory-setup.md:28` says "Codex templates retain their selected model settings" and "Preserve the selected role model and effort as cost-conscious defaults." After the authorized removal, the shipped `codex.toml` files carry no `model`/`model_reasoning_effort` keys. The preservation guidance still applies to pre-existing project-local profiles that may retain legacy keys, but the "templates retain" clause is now inaccurate for the bundle itself. Doc-sync note only; tests and `check_agent_profiles.py` do not depend on the sentence.

### INFORMATIONAL 2 — `README.md:597` model example post-dates the pin removal

`README.md:597` still uses `gpt-6.1-terra` / `gpt-6.1-sol` as an example arrangement. This is an illustrative example, not a template pin, and the surrounding paragraph states setup "does not select a model". No correction required for this gate, but a future maintenance pass should confirm the example does not read as a recommended pin now that templates are model-free.

### INFORMATIONAL 3 — `run_skill_evals.py:121` model flags are unrelated to the template schema

`scripts/run_skill_evals.py:121` forwards `--model` / `-c model_reasoning_effort=` to the eval harness CLI. This is eval-execution plumbing, not a factory-agent template override, and does not conflict with the `codex.toml` schema change. Noted only to prevent future readers from conflating the two `model_reasoning_effort` strings.

### INFORMATIONAL 4 — `test_eval_isolation.py` coverage is pure/host-safe by design

The new tests mock `shutil.which`/`Path.is_file` and use `inspect.getsource` for `probe_offline` tokens; they do not execute Bubblewrap, seccomp, or the offline probe. This is the correct host-safe scope for a unit test, and `test_run_skill_evals.py` retains the integration path, but the probe-token check (`test_eval_isolation.py:76-80`) is string-presence guarding rather than behavioral proof of the sandbox. Genuine coverage with an explicit execution bound.

### INFORMATIONAL 5 — Gate snapshot/evidence fields still name the prior round

`run.json:26,35,44` still carry snapshot `f1d01058…` and `:27,36,45` still point to `spec-confirm-i3-10.md` / `verification-i3-10.md` / `review-i3-10.md`, while the `reason` fields at `:28,37,46` and `next_action` request final gates for `88781a2de589`. Gates remain `pending`, so there is no false pass. Orchestrator-only bookkeeping: rebind all three gates to this snapshot when this round's receipts land.

### INFORMATIONAL 6 — Prior engine limits and provenance notes persist unchanged

Hosted CI has not run for the uncommitted snapshot; Linux x86_64 / uid 1000 only; finite 45/90 corpus, 450-entry matrix, and 180-comparison differential do not prove complete source-branch equivalence; the 43-case predecessor and original RED-before observation remain non-retained provenance as previously disclosed. Engine `src/` and `test/` are unchanged since `f1d0105`, so these carry over without new effect.

## Prior notes check

| Note | Status on this snapshot |
|---|---|
| 24-permutation engine-level scope (`review-i3-10` 4) | Unchanged; engine files untouched since `f1d0105`. |
| Gate snapshot/evidence binding (`review-i3-10` 1) | Persists; now points at `f1d0105` receipts while `88781a2` is requested (finding 5). |
| "Current gate receipt" count pointer (`review-i3-10` 2) | Current tree validates 421 Markdown files (419 + 2 receipts in flight) / 1513 links / 26 version checks / 0 issues; pointer precision remains orchestrator-side. |
| Stale "Three notes" (`spec-confirm-i3-10` 3) | Resolved: `process.md:3` now says "Five". |
| No-BOM twins / RED-before / historical counts (`review-i3-10` 5-6) | Persist as disclosed provenance/coverage notes (finding 6). |
| Hosted CI (`review-i3-10` 7) | Persists; no new hosted run claimed. |

## Checks performed

All commands from the repository root.

| Check | Result |
|---|---|
| `run_state.py snapshot --project .` | `88781a2de589…751d5af5` at `3ab2841c…`, matching the supplied input |
| `run_state.py check --run-id engine-openspec-validate` | exit 0 |
| `python3 -m unittest scripts.tests.test_factory_agents` | exit 0: 7 tests passed |
| `python3 -m unittest scripts.tests.test_agent_profiles` | exit 0: 10 tests passed |
| `python3 -m unittest scripts.tests.test_eval_isolation` | exit 0: 6 tests passed |
| `scripts/validate_collection.py` | exit 0: 421 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues |
| `scripts/run_skill_evals.py --check-cases` | exit 0: `Validated 20 evaluation cases.` |
| `scripts/package_plugin.py --check` | exit 0: `PentaPRO plugin metadata checked` |
| `git diff --check` / index | exit 0 / index empty |
| Codex template key audit (6 files) | each parses to exactly `description, developer_instructions, name`; zero `^model` lines |
| `grep -rn "scripts/cli"` | no matches; `scripts/cli` absent; no HEAD-tracked path |
| Skill-count audit | `skills/` has 26 entries including the three `ui-design-*` variants, consistent with `README.md:37` 26-vs-24 wording |
| Validate wiring grep | `src/main.rs:79,116` supports the `README.md:33` validate usage; trust-boundary wording matches `product.md:17` |

## Limits

- Harness-focused review: I re-executed the three affected Python modules plus collection/eval/plugin/`diff-check` gates. I did not re-run the 180-case engine differential, corpus/fuzz regenerations, permission/concurrency probes, or `cargo test`/fmt/Clippy, because engine `src/` and `test/` are unchanged since the fully verified `f1d0105` snapshot; those remain prior-receipt evidence.
- Linux x86_64, uid 1000, Rust/Cargo and Node versions as in prior receipts; hosted CI, Windows/macOS, non-owner/group permissions, transient writes, and hostile races were not exercised.
- I did not revert the BOM correction, re-derive the non-retained 43-case predecessor, or execute a live Bubblewrap/seccomp sandbox; the new isolation tests are host-safe by design.
- Provider-side model/effort and token usage are unknown; the requested model is shown above.
- This is an independent review receipt, not developer acceptance, not the verification gate, and not consolidation. Only the orchestrator updates `run.json`/`events.jsonl`; no source, test, fixture, contract, `HANDOFF.md`, run record, or Git state was modified. The required local `AGENTS.log` entry was appended per repository instructions.

## PDSA

- **Plan:** verify the five claimed harness corrections against actual diffs and current files; confirm the no-model change is authorized, complete, and unbroken; decide whether the new isolation test is genuine; confirm CLI removal has no dangling references; check `process.md`/`README.md` for overclaims; use targeted probes rather than the full engine suite.
- **Do:** read the three test modules, `eval_isolation.py`, all six `codex.toml` files, the profile checker, factory-setup guidance, pillars, README, and run record; ran the three test modules, collection/eval/plugin checks, `git diff --check`, snapshot/check, and grep/key audits.
- **Study:** all re-executable harness checks pass (7 + 10 + 6 tests, 20 eval cases, 0 collection issues); the no-model schema is uniform; the description test exercises the correct metadata path; the isolation test asserts real invariants within host-safe bounds; CLI removal is clean; `Five` and 26-vs-24 wording reproduce. Unexpected result: none material; the main residual is the stale `factory-setup.md:28` Codex-model sentence, routed as documentation sync.
- **Act:** no repository correction made (read-only role); findings routed to the orchestrator/consolidation. No same-failure retry was needed.

**Lesson candidate (English, for the orchestrator):** Context: a final harness correction removed model pins from agent templates after the host stopped using them. Evidence: the tests were updated to assert key absence and the description test was re-targeted, but a setup reference still stated that Codex templates retain model settings. Cause (confidence: high): template schema and guidance were updated in different edits without a cross-check for the word "model". Correction/result: verified the schema change is complete and the stale sentence is now the only inconsistency. Prevention: when a template key is added or removed, grep the skill references and tests for that key name before closing the change. Limits: does not apply to host-runtime model selection, which remains outside template bytes.
