# Engine I1–I3 Conformance Table (audit trail)

**Status:** informational audit aid. This table maps declared scope to evidence locations. It distinguishes **declared/recorded evidence** from **re-executed in this review**. This review did **not** re-run cargo/clippy/differential harnesses; it verified file presence, status alignment, and referenced artifacts.

| Increment | Declared scope (roadmap/change) | Primary evidence (declared/recorded) | Re-executed in this review (2026-12-04) | Known limits |
|---|---|---|---|---|
| I1 | Native Rust CLI `init/new/list/show/validate`, `--root/--json`, safe scaffolding, lock, CI, coexistence | `pentapro/changes/archive/2026-11-26_engine-foundation/change.md`, `docs/agents/runs/engine-foundation/run.json` | No (static review only) | Linux exercised; no semantic readiness claim from structural validate. |
| I2 | Compat OpenSpec read-only `list --specs`, `show ID --type spec` | `pentapro/changes/archive/2026-11-27_openspec-reading/change.md`, `docs/agents/runs/engine-openspec-read/run.json` | No (static review only) | Read-only slice; root/config/ID restrictions as documented. |
| I3 | Compat OpenSpec `validate ID --type spec [--json] [--strict]` | `pentapro/changes/archive/2026-12-02_openspec-validation/change.md`, `proof.md`, `docs/agents/runs/engine-openspec-validate/run.json` | No (static review only) | Bounded evidence; not exhaustive parity proof; Linux/Node provenance as recorded. |

## How to use

- Before claiming “Engine implements X”, cite the archive change + run record + test/gate evidence.
- If re-executing, record command, environment, commit/SHA, outcome, and logs.
- Do not upgrade “declared in archive” to “freshly verified now” without rerun evidence.