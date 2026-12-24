# Software Factory Capability Matrix (host/tooling)

**Purpose:** make host/tool assumptions explicit for factory runs. Mark each capability per host/project as `Available`, `Unavailable`, `Partial`, or `Unknown` with evidence. Do not assume capability from templates alone.

| Capability | Needed for | If unavailable | Evidence to capture |
|---|---|---|---|
| Subagent delegation / role dispatch | Factory role packets (spec/verifier/reviewer/shipper/etc.) | Orchestrator may do bounded authorized work directly; disclose self-review/independence limits; leave mandatory independent gates incomplete | Host agent list, dispatch result, session IDs |
| Fresh context / independent reviewer | Independent review gate | Report independence limitation; do not claim fresh independent review | Session/context separation evidence |
| Filesystem read/write/edit | All roles | Stop or narrow scope; no claim of completion | Tool errors/logs |
| Shell/command execution | Tests, builds, git, receipts | Mark checks unverified; do not claim pass | Command, exit, output summary |
| Git (local) | Status/diff/commit prep | No shipping/commit claims | `git status`, `git log` |
| Git remote push/auth | Publication | Stop at local commit or report blocked; no fake remote verification | push output, `git ls-remote` |
| CI visibility (GitHub Actions) | Post-push/merge confidence | Use `gh` CLI if MCP lacks Actions; record limitation | run URL/status or explicit gap |
| GitHub MCP Actions/runs tools | CI inspection via MCP | **Known gap in some environments**: use `gh run list/view` | MCP search/probe result |
| Durable run records (`docs/agents/runs`) | Substantial factory runs, invocation events, closeout | Use installed Pro5 as the standard route when the family is available; otherwise preserve an approved equivalent, record the reason and report the recovery/automatic-check gap; do not fake a record | `pro5 run check`, `pro5 events summary`, file paths |
| Pro5/Git/Python/Node/Rust toolchains | Runtime automation, validation and tests as applicable | Skip with explicit “not run” and reason; use an approved equivalent rather than claiming the automatic check | versions, command output |
| Bubblewrap/libseccomp | Some eval isolation paths | Skip isolated evals with explicit reason | probe result/test skip |

## Known observed gap (host-dependent)

- Some host sessions have exposed GitHub MCP (`tools.github.*`) repository/PR/issue/file operations but **no Actions workflow run/log/rerun tools**, requiring the `gh` CLI for CI inspection; other harnesses expose no `tools.github.*` namespace at all. Treat MCP CI availability as `Unavailable/Partial/Unknown` until probed in the actual host/session, record the probe evidence, and use the approved `gh` CLI or another verified route rather than assuming the namespace exists.
