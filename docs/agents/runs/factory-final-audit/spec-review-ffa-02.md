# Specification review `ffa-spec-02` — READY WITH NOTES

- **Invocation:** `ffa-spec-02` · task `FFA-T1` attempt 2 · run `factory-final-audit`
- **Context:** `fresh assignment`; observed session/agent ID `ses_d5685883fffecRE9y38X4ebdJJ` (matches `ffa-spec-02-dispatched`); host/model `opencode-go` / `deepseek-v4.1-flash`; requested effort/usage unavailable.
- **Read-only:** no tracked files, Git index or shared run/event records modified.
- **Exercised snapshot:** `change.md` digest `3bb4946caa804919dc33431bd16b2ab5ad8f494d57cc346299897f51ecb850df`; aggregate change-basis hash `eeb7ec5bf797307a85f19c07dafbb0ad967618b3f7c6dd4559875cc6de3e0d8e`; source `c8935c4e3570fe9cf101ef484bc2f2d0e1dab301cbd12174439c3d7121c6f46b`; all `d3b63303e62290f61346697804fe63e8aab225392afa43dbc8b3af6abe89bf17`; HEAD `fee1803a55a7d33076ecaa4b2bf462ee8b2439cf`; run record v3, state `CONTRACT`, `snapshot_stale: false`.

## Verdict

**READY WITH NOTES** — 0 blocking, 3 non-blocking notes. All prior blocking/non-blocking findings are resolved; no further specification round required.

## Prior findings resolution

- **B-01 resolved:** `README.md:1133` already names all four state paths; contract premise and acceptance preserve/assert it and align the actual interrupted-operation paragraph `README.md:33`.
- **B-02 resolved:** current CI confirmed at observation: `Validate skill collection` run `51639782132` completed/success `18:03:35Z`; `Validate Pro5` run `51639782247` completed/success `18:19:58Z` with rust/windows/macos all success on `bca34fbf…`; earlier `18:08:42Z` pending observation labeled historical.
- **B-03 resolved:** exact `pro5 run check-records --project . --run-id factory-final-audit --json` ran exit 0 (scope active, 5 tasks checked, no findings) and is specified for active/post-archive checks.
- **N-01 resolved:** exact metrics `record`/`summarize` and `audit report --run ... --root . --json` forms verified read-only.
- **N-02 resolved:** `evals/check_mcp_sdk.py` path corrected.
- **N-03 resolved:** cause-unconfirmed qualification for the observed PTY failure is consistent.
- **N-04 resolved:** closure reports (`verify-ffr-02` PASS WITH NOTES, `review-ffr-02` NO BLOCKING FINDINGS on source `c8935c4e…`/all `0c51f026…`) separated from post-closure facts owned by follow-up run record/operations/Git/CI (primary `bca34fbf…`, receipt closeout `fee1803a…`).
- **N-05 resolved:** mirrors wording preserves exact three OpenCode model overrides; skills/plugin/agents match canonical; host check 18/18 current/3 metadata customized.

## Remaining non-blocking findings

1. **N-01 — Gate snapshot hash identity (handoff correction before `ffa-spec` stamp).** The supplied file-only `change.md` digest `3bb4946…` is not the change-basis gate hash; `pro5 run scope` aggregate `change` is `eeb7ec5b…` and must stamp the `ffa-spec` (`basis: change`) gate. Recapture if a contract edit occurs first.
2. **N-02 — Residual partial stale-state wording.** `README.md:346` (Pro5 binary removal/rollback bullet) names only `.pentapro-engine.lock`/`.pentapro-stage-*`; optionally align it to the four-path/manual-recovery wording and assert consistency.
3. **N-03 — Enumerate six software-factory files.** Acceptance says "six software-factory files"; name `skills/software-factory/{SKILL.md,references/roles.md,references/retrospective.md,references/delivery-closeout.md,references/execution.md,evals/scenarios.md}` to avoid ambiguity.

## Verified baseline and limits

Supported: 48 archive dirs, 27 skills, 6 role directories, 25 lessons ending `LL-095` (25/0 strict), 59 inventory entries, 20 eval cases, 18/18 current profiles with 3 customizations, tags only `v1.0.0-test.1`/`v1.1.0`, Pro5 source `1.1.2`, openspec `2.4.1`, installed hashes match target. Planned 49th archive, README lines 33/346/1133, archive notice, version owners (`3.11.3`/`1.9.6`), and missing timestamp-gap exception accurately described. Read-only checks: `validate_collection.py` 1258 Markdown/3300 links/27 versions/0 issues; ownership tests 14 OK; package check exit 0; `run check-records` clean. Coverage limits: read-only review; no full verify/Cargo/parity/Windows builds, archive, shipper, install, host/model trials or new-change CI; script coverage at inventory/test-reference level; CI observation at `2026-12-24T19:17Z` only.

**PDSA:** Plan — verify corrected contract against prior findings, policies, baseline evidence, CLI help and CI. Do — inspected contract/records/docs/tests and ran read-only probes. Study — all prior findings resolved; only three non-blocking clarities remain. Act — READY WITH NOTES; no edits.

**Lesson candidate (English; persistence pending):** Distinguish Pro5 aggregate change-basis hash (`pro5 run scope` `change`) from single-file digest when stamping change gates; recapture after any contract edit. Candidate for persistence as `LL-098` in implementation.
