# Specification review — `mcl-spec-01` (NOT READY)

- Run/task: `multi-change-sprint`, `MCL-T1`, attempt 1; role `factory-spec`; context fresh assignment; observed session `ses_d52fb6612ffezuSvRSNh1OagVM`.
- Contract: `pentapro/changes/multi-change-sprint/`; exercised aggregate change hash `ceb488e6cfc771bbec8c57a5dcd104f5cd16d6a1fd6cddcc17848ac151ea1880`; input snapshot `b109272a01049bf903ce7e20d2d943a07874a2a60752680bb313552c915fff0f`; HEAD `229059b7182f773b4a78320e3d963aa037ca9220`.
- Verdict: NOT READY — 6 blocking, 4 non-blocking.

## Blocking findings

1. **B-01** — Proof planned invalid conditional `pro5 lessons check --strict`; installed Pro5 1.1.2 requires `--lessons docs/agents/lessons-learned.md`. Correct exact invocation and preflight it.
2. **B-02** — Baseline traceability omitted accepted `SPR-R1`–`SPR-R7` and `SFR-R1`–`SFR-R4` relations; map affected/preserved IDs alongside `REQ-SDD-*`.
3. **B-03** — Process task order placed pre-primary metrics/events after shipper publication; move metrics/lessons/event cutoff before primary shipper commit and add proof check.
4. **B-04** — Current owners omitted from write scope/checks: root `AGENTS.md` factory guidance, README behavior text, `docs/reference/SKILL-ROUTING.md`; keep 1,800-byte root/section guards.
5. **B-05** — Write scope omitted post-acceptance `pentapro/changes/archive/README.md`, `docs/agents/lessons-learned.md`/test count update, and review index; include explicitly.
6. **B-06** — MCL-R1/MCL-R4 checks lacked mutation/negative controls; add boundary-clause mutations and authored matching/ambiguous/non-matching cases.

## Non-blocking findings

- **NB-01** Lifecycle/next-action prose lagged dispatched state.
- **NB-02** Proof commands/mirror-model wording needed exact commands/expected values and archived check-records scope note.
- **NB-03** Collision mapping target and resumption scenario assertion ambiguous.
- **NB-04** Quote/link full original request rather than only approval sentence.

## Checks exercised

`pro5 list/show/validate`, `pro5 run snapshot|scope|check|check-records`, `pro5 host check` (18 profiles current, 3 customized), `pro5 lessons check --lessons ... --strict` (28/0), `python3 scripts/package_plugin.py --check`, `python3 scripts/validate_collection.py` (1271 MD/3336 links/27 versions/0 issues), `bash scripts/verify.sh` exit 0, mirror diffs empty. Read-only; no project edits. Lesson candidate pending orchestrator (baseline/consumer enumeration before contract review).
