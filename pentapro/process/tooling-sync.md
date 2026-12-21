# PentaPRO tooling synchronization — 2026-11-23

Status: synchronized locally from collection `664e1451b0f1a33dabd80a7b8887024546954e82` (plugin 2.2.0). The Skills shipper confirmed that revision at GitHub main before this maintenance. This is installed tooling provenance, not publication of this consuming project or new product acceptance. It is a dated 2026-11-23 snapshot; current inventory is in [plugin distribution](../../docs/reference/plugin-distribution.md).

- Installed packages: 24; source package files checked: 234.
- Existing host definitions reconciled: 24; configured host families: codex, github-copilot, opencode, antigravity.
- Canonical workflow bodies match the current packaged profiles. Existing frontmatter/TOML model, reasoning-effort and host custom settings are preserved; no additional host was selected or globally configured.
- Preserved additional runtime-model requirements (2026-11-23 snapshot): .opencode/agents/factory-shipper.md, .agents/agents/factory-shipper.md. Correction note (2026-12-20): after the template refresh, `.opencode/agents/factory-shipper.md` retains the local model line while `.agents/agents/factory-shipper.md` is template-identical; the three OpenCode model lines are local metadata preserved by `host check`.
- Source package resources match the recorded revision. Existing extra resources, project documentation, historical prompt logs, lessons and run events remain in their existing owners.

The maintenance author checks installed content, role bodies, local Markdown targets/anchors, configuration parsing and an unchanged second synchronization plan. Actual host discovery/inference, model selection, application runtime and production effects are not established by file synchronization.

## Factory determinism follow-up refresh — 2026-12-21

After the accepted `factory-determinism-followup` source changes, ignored project installation copies were refreshed from canonical `skills/` and `plugin/`: `.agents/skills` and `.agents/plugin` diffs are empty; `.opencode/agents` and `.agents/agents` retain the three local `model: opencode-go/deepseek-v4.1-flash#high` lines while `pro5 host check --templates skills/setup-pentapro/assets/agents --json` reports 18/18 current with three metadata-customized profiles; tracked `.github/agents` remains canonical. A fresh `cargo build --release --locked` plus `cargo install --path . --locked --root "$HOME/.local" --force --no-track` matched `target/release`/installed SHA-256 for `pro5` `299c1a93f7e2e30a1b025a4107ac51fde181c3ef56e24671864f7b499c28a681` and `openspec` `f3ab226f9bcbf313501ac10ee2d582dc05493aaaf490886f057fd98bd53058fe`, with pre-existing `.crates2.json`/`.crates.toml` hashes unchanged. This records derived local synchronization only; no host-global configuration or release was changed.

## Instruction token-reduction maintenance — 2026-12-06

Direct developer-authorized maintenance of the `setup-pentapro`, `agent-instructions`, `penta-pro` and related instruction artifacts. No product behavior, runtime specification or Engine source changed. This was a main-session documentation/process maintenance, not a new factory role run or native change, so no active change or run record was opened retroactively. Prompt logging, the permanent manifesto and the obsolete setup section planner were removed; the template, README, host checklist, script inventory and ADRs were reconciled. Validation evidence: collection link/version gate, package metadata check, script inventory, evaluation cases, factory journey, template/ownership/factory tests and `git diff --check`. This note is the durable process record; no historical run or event was fabricated.
