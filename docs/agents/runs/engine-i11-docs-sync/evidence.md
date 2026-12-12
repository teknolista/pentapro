# I11 documentation synchronization — checks

Maintenance run after the I11 increment closed. Scope: synchronize current-tense documents
with the accepted/archived/CI-verified I11 state, add a documentation index, and refresh the
installed project collection.

## Changes

- `README.md`: I1–I11 statement plus an I11 summary; removed the stale "only Linux has been
  exercised" claim in favor of the three-target CI statement; current Engine evidence now
  points at I9–I11 and the I11 CI record; added the documentation index link.
- `pentapro/process/engine-roadmap.md`: execution sequence through I11; I11 row records that
  CI run 48630821476 closed the acceptance deviation.
- `pentapro/process/index.md`: I1–I11 and an I11 closing sentence.
- `skills/software-factory/references/run-records.md`: the Windows cleanup qualification now
  says the journey is executed in CI instead of "planned".
- `docs/reference/host-readiness-checklist.md`: dated OpenCode discovery observation.
- `docs/agents/lessons-learned.md`: LL-028 moves to `validated in context`; LL-029 records
  that CI closed its open verification.
- `docs/README.md`: new index for every guide, owner document, review and planning snapshot.
- Installed collection refreshed: `.agents/skills` (27 skills) and `.agents/plugin` copied from
  this source tree; role profiles unchanged and already current.

## Commands actually executed

| Command | Result |
| --- | --- |
| `bash scripts/verify.sh` | exit 0 — 745 Markdown, 2457 local links/anchors, 27 version checks, 0 issues; Python 223 tests OK (1 skipped); Node suites OK; `git diff --check` clean |
| `python3 scripts/package_plugin.py --check` | exit 0 |
| `python3 scripts/validate_collection.py` | exit 0, 0 issues |
| `./target/debug/pentapro lessons check --lessons docs/agents/lessons-learned.md` | no findings for LL-028/LL-029/LL-030; earlier legacy statuses unchanged |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project "$PWD" --host opencode --host antigravity` | `status: current` for all six roles |

## Count note

The Markdown count is reported for the final file set, which includes this evidence file
(745); the first run before its creation reported 744.

## Limits

Documentation-only change: no Rust source, test, dependency, workflow or accepted contract
changed. Windows behavior remains claimed only for Windows Server 2022 x86_64 as verified by
CI run 48630821476.
