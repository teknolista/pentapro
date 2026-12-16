# I14 post-acceptance reconciliation — evidence

Run after the accepted, consolidated, archived and published I14 delivery. On 2026-12-15 the developer asked to evaluate the seven independent verification responses from other models, resolve any genuinely pending issue, confirm approval of the delivered set and publish the reconciliation through `factory-shipper`.

## Evaluation of the seven independent verification responses

All seven responses returned no blocking findings and the same set of residual observations. Assessment:

| Observation | Assessment | Resolution |
| --- | --- | --- |
| Hosted CI on the published revision was not observed | Valid observation at that time | Observed hosted CI for primary `ee3fa2a` and receipt `1ec9d1a`; primary had a transient Windows install-smoke failure (`Remove-Item` file-in-use race), receipt passed all jobs; added bounded cleanup retry |
| Full differential harness timed out after preflight | Valid observation at that time | Re-ran to completion; found and fixed missing I14-D-11 normalization for `update --dry-run --json`; harness now passes 322/322 cases (25 declared NORMALIZE lines, 0 failures) |
| Native Windows/macOS runtime and host/model trials were not executed locally | Valid limit | Hosted CI now observed Linux x86_64, macOS arm64 and Windows Server 2022 jobs; local native runtime and host/model trials remain unexecuted/not required by the I14 contract |
| Tag, release, deployment and merge were not performed | Correct; not authorized | No tag/release/deployment/merge performed; authority remains separate |
| Recorded divergences (`I14-D-02/09/11/14`, inherited `I13-D-13/17/19`) and 2.5.x/2.6.x exclusion | Accepted contract decisions, not pending defects | Preserved unchanged |

No Engine runtime behavior, dependency, schema or accepted contract decision changed.

## Corrections

- `test/differential.py` (`i5_norm_plan`): normalizes only the declared I14-D-11 `update --dry-run --json` divergence — drops the unsupported `globalSkills` object and replaces the partial `asks` boolean with a sentinel after asserting it is boolean — while keeping the supported plan fields and ordering exact; added an explicit NORMALIZE line and updated the human-plan comment.
- `.github/workflows/engine.yml` (Windows install/upgrade/remove/rollback smoke): added a bounded `Remove-WithRetry` helper (20 attempts, 250 ms apart) for removing the installed binary and temporary root after invoking the executable, addressing the transient Windows file-in-use failure seen on primary `ee3fa2a` (`Remove-Item: The process cannot access the file ... because it is being used by another process`).
- `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md`: clarified the historical round-9/round-13 "pending acceptance / no consolidation" wording and replaced the stale final limits with the observed reconciliation outcomes.
- Archived I14 contract/proof, five pillars, README/roadmap/index and the reconciliation run record: recorded the evaluation, full differential result, hosted CI observation, Windows smoke retry and installed collection refresh.
- Installed project collection refreshed from source: `.agents/skills/` from `skills/` (27 skills), `.agents/agents/` from the six Antigravity role templates, `.agents/plugin/` from `plugin/`, while preserving the existing OpenCode `model:` customizations and existing GitHub Copilot/OpenCode/Antigravity profiles.

## Commands and results

| Check | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all --check` | exit 0 |
| Linux clippy | `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| Windows-target clippy | `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | exit 0 |
| Windows-target check | `cargo check --locked --tests --target x86_64-pc-windows-msvc` | exit 0 |
| Full Rust suite | `cargo test --locked` | 24 result blocks, 774 passed / 0 failed (including 72 I14 and 5 parity tests) |
| Strict parity | `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 5 passed / 0 failed |
| Collection verification | `bash scripts/verify.sh` | exit 0 — 848 Markdown files, 2586 links/anchors, 27 version checks, 0 issues; 20 evaluation cases; Python/Node suites and whitespace checks passed |
| Differential preflight tests | `python3 -m unittest scripts.tests.test_differential_preflight` | 6 tests OK |
| Full differential harness | `python3 test/differential.py target/debug/pentapro /tmp/opencode/i14-verify07/oracle-src/bin/openspec.js "$(command -v node)"` | exit 0 — 322 PASS, 25 declared NORMALIZE lines, 0 failures; identity `288182470c89874d098609396b98ce129ff4d4ab`, `dist_tree_sha256 616a102b0b628be030aa60d9cb764c2170bfedb5dffd717e0a287b68fdc1a371`; includes `PASS I5 update/dry-run-json` under the I14-D-11 normalization; log `/tmp/opencode/verify-i14-full-differential-2.log` |
| Plugin metadata | `python3 scripts/package_plugin.py --check` | checked, exit 0 |
| Installed profiles | `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` | 18/18 `current` (GitHub Copilot, OpenCode, Antigravity); three OpenCode model customizations preserved (`factory-implementer`, `factory-verifier`, `factory-shipper`) |
| Installed skills/plugin bytes | `diff -rq skills .agents/skills`; `diff -rq plugin .agents/plugin` | no differences; 27 skills; catalog ids 27 and equal source |
| Workflow YAML | `python3 -c 'import yaml; yaml.safe_load(open(".github/workflows/engine.yml"))'` | valid |
| Whitespace/diff | `git diff --check` | exit 0 |

## Hosted CI observation

- Primary I14 commit `ee3fa2a46e00f9ab30e511b597dce80904faa55b`: “Validate skill collection” run `49672681846` succeeded; “Validate Rust engine” run `49672681817` passed `rust` and `macos` jobs and failed only the Windows job at the install-smoke cleanup (`Remove-Item $installed`: file in use by another process; Linux/macOS tests passed).
- Receipt closeout commit `1ec9d1ae72e7301bf5c6bbff4b6dc0abaf01f324`: “Validate skill collection” run `49672843019` succeeded; “Validate Rust engine” run `49672842991` succeeded (`macos`, `rust`, `windows`).
- Hosted CI for the reconciliation commit is recorded in `run.json` after publication; no tag, release, deployment or merge was performed.

## Limits

Native Windows/macOS runtime beyond hosted CI runners and host/model trials remain unexecuted; the designated oracle path `/tmp/opencode/openspec-2.4.1` is absent, so the identity-verified reconstruction `/tmp/opencode/i14-verify07/oracle-src` (`28818247…`, tree `616a102b…`) was used read-only. Declared divergences and parser/editor limits from the archived proof remain unchanged; 2.5.x/2.6.x is out of scope. The full differential uses the existing declared normalizations (including I14-D-11 and I5-D-03); it does not prove semantic compliance.
