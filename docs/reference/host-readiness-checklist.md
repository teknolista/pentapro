# PentaPRO Host Readiness Checklist (Go/No-Go)

Use this checklist before claiming a host/project is ready for PentaPRO skills or factory roles. It is a **readiness aid**, not proof of identical behavior across models, hosts, or versions. Record evidence; do not infer pass from installation alone.

## How to use

- Evaluate **one host + one project + one scope** at a time.
- Mark each item: `PASS`, `FAIL`, `PENDING`, or `N/A` with evidence (command, log, screenshot reference, date, version).
- A **Go** decision requires no unresolved FAIL on mandatory items for the selected scope.
- A **No-Go** or **Conditional** decision must list fallback (usually `npx skills@latest ...` project-local skills install).

## Checklist

| # | Area | Check | Mandatory for | Evidence to record |
|---|---|---|---:|---|
| H-01 | Environment | Required runtimes/tools present (Git, Python/Node/Rust as needed by selected workflow). | All | Tool versions, OS, shell. |
| H-02 | Installation scope | Exactly one effective installation route selected per host/project (plugin or skills CLI copy/link), duplicates inspected. | All | Installed path, discovery output, duplicate check. |
| H-03 | Skill discovery | Host discovers expected PentaPRO skills; for current inventory expect **27 skills**. | Skills use | Host skill list/screenshot/log; count and missing IDs. |
| H-04 | Skill invocation | A representative skill loads and reads its own packaged resources. | Skills use | Skill invoked, resource read, no path escape. |
| H-05 | Setup | `setup-pentapro` ran in target project with project-local scope; existing files/decisions preserved. | Project setup | Files changed, preservation notes, unresolved prompts. |
| H-06 | Agent/role discovery | If factory roles used: 6 roles visible/resolvable in selected host; logical names map to host identities. | Factory | Host agent list, role IDs, model/effort config. |
| H-07 | Legacy prompt log (optional) | If the project still carries a historical `AGENTS.log`, verify it is local, ignored, non-symlink and append-only. Current Setup PentaPRO no longer creates one. | Projects with a legacy log | Log path checks, `.gitignore`/index check, append test (no history exposed). |
| H-08 | Git safety | No destructive git operations without explicit authority; branch/remote identity confirmed. | Delivery | `git status -sb`, remote, branch policy. |
| H-09 | MCP/externals | Required MCP servers/tools available; known gaps recorded (e.g., GitHub MCP may lack Actions runs). | MCP-dependent tasks | Tool probe result, fallback (`gh`, browser, etc.). |
| H-10 | Validation | Collection/project checks pass in the target environment (or gaps recorded). | Maintenance | Commands run, outputs, skipped checks. |
| H-11 | Factory run records | `docs/agents/runs/` writable when needed; installed Pro5 `run`/`events` commands available as standard route, or an approved equivalent with recorded unavailable checks. | Factory runs | Path check, `pro5 run check`, permissions. |
| H-12 | Publication path | If publishing: auth, remote ref verification, CI visibility, and closeout path understood. | Delivery | `gh auth status`/git remote, CI access, receipt closeout plan. |

## Known host caveats (record date when revalidating)

- **Codex**: Project-local plugin install may still involve user cache/scope behavior; verify effective scope. Skills CLI is the fully project-contained fallback.
- **GitHub Copilot CLI**: Native plugin behavior depends on installed CLI; `--plugin-dir` is useful for project-local session testing.
- **OpenCode V2**: Historical 2026-11-21 snapshot (24-skill bundle) observed empty plugin/skill registry on 2.0.31; treat native discovery as unproven until revalidated on target version. Use skills CLI fallback. A 2026-12-10 project-local OpenCode session discovered all 27 skills from `.agents/skills` and the six factory roles from `.opencode/agents`; record the client version when revalidating a later host.
- **Antigravity CLI**: Historical 2026-11-21 snapshot (24-skill bundle) passed strict validation; revalidate 27-skill export before claiming current pass.

## Revalidation observations (2026-12-11)

Historical project-local observation: `.agents/skills` (27 skills), `.agents/agents` and `.opencode/agents` (six roles). Read-only discovery probes on this host:

| Host / version | Probe | Observed |
| --- | --- | --- |
| GitHub Copilot CLI 1.0.124 | `copilot skill list` | 27/27 PentaPRO project skills listed |
| OpenCode 2.5.1 | `opencode debug agents` | 6/6 factory roles (`factory-spec`, `-implementer`, `-verifier`, `-reviewer`, `-shipper`, `-retrospective`) |
| Antigravity CLI 1.5.28 | `agy agent` | 6/6 factory roles from `.agents/agents` |

Not probed on this host: Codex CLI, Claude Code and Cursor (not installed). These observations establish discovery of the current project install on the named versions; they do not establish model behavior, permissions or skill selection quality. Re-probe after a host or scope change.

## Revalidation observations (2026-12-20)

Current project-local install: `.agents/skills` (27 skills), `.agents/agents` and `.opencode/agents` (six roles), `.github/agents` (six tracked Copilot roles). Read-only discovery probes on this host:

| Host / version | Probe | Observed |
| --- | --- | --- |
| GitHub Copilot CLI 1.0.129 | `copilot skill list` | 27/27 PentaPRO project skills listed |
| OpenCode v2.6.4 | `opencode debug agents` | 6/6 factory roles (`factory-spec`, `-implementer`, `-verifier`, `-reviewer`, `-shipper`, `-retrospective`) |
| Antigravity CLI 1.6.1 | `agy agent` | 6/6 factory roles from `.agents/agents` |

Not probed on this host: Codex CLI, Claude Code and Cursor (not installed). The 2026-12-11 table above remains a dated historical observation. This 2026-12-20 table is also historical after later host version changes; see the 2026-12-24 observations below. These observations establish discovery of the current project install on the named versions; they do not establish model behavior, permissions or skill selection quality. Re-probe after a host or scope change.

## Revalidation observations (2026-12-24)

Current project-local install: `.agents/skills` (27 skills), `.agents/agents` and `.opencode/agents` (six roles), `.github/agents` (six tracked Copilot roles). Read-only discovery probes on this host:

| Host / version | Probe | Observed |
| --- | --- | --- |
| GitHub Copilot CLI 1.0.129 | `copilot skill list` | 27/27 PentaPRO project skills listed |
| OpenCode v2.6.7 | `opencode debug agents` | 6/6 factory roles (`factory-spec`, `-implementer`, `-verifier`, `-reviewer`, `-shipper`, `-retrospective`) |
| Antigravity CLI 1.6.4 | `agy agent` | 6/6 factory roles from `.agents/agents` |

Not probed on this host: Codex CLI, Claude Code and Cursor (not installed). Re-probe after host or scope changes. The readable host-version observations above establish discovery only; model behavior, permission enforcement and skill-selection quality require separate evidence (for OpenCode read-only `permission: edit: deny`, see the factory setup guidance and verify with `opencode debug agents`).

## Evidence template

```text
Date:
Host/version:
Project/repo:
Scope (skills/setup/factory/delivery):
Inventory count observed:
Mandatory FAILs:
Fallback selected:
Decision: Go / Conditional / No-Go
Evidence links/paths:
```
