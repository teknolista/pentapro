# Implementation review — `mcl-review-01` (NO BLOCKING FINDINGS)

- Run/task: `multi-change-sprint`, `MCL-T3-review`, attempt 1; role `factory-reviewer`; context `fresh assignment`; invocation `mcl-review-01`; observed session `ses_d52c5ec63ffeprCfUO1NW72Wfe`.
- Runtime observed by session: `opencode-go` / `deepseek-v4.1-flash`; effort/usage unknown. Read-only; no project/index/run/event edits; temporary probes under `/tmp/opencode`.
- Snapshot: HEAD `229059b7182f773b4a78320e3d963aa037ca9220`; snapshot/all `1144c798696dedacf62e05cc60c2dc1499faf35d5e42128debe84585f9b1e533`; source `5bff13b4f7f40e9c34e18a0b806139ce759047a9615f0ca973de9c09008d0149`; change aggregate `51ad5b002f6c425b3c696d8a3d8e3a0c6a5d548bead47e33d3a57616fbc24c58`; run record v8.
- Verdict: **NO BLOCKING FINDINGS** — MCL-R1..R5 substantively implemented and synchronized on the fixed snapshot; six non-blocking P3 notes retained for T4/closure batch.

## Non-blocking findings

1. **MCL-REV-01 (P3)** — `proof.md` claims announcement-before-opening mutation coverage, but tests pin only `"announce the plan in the response"`; isolated mutation to "After opening..." stayed green. Add `"Before opening the first change"` to the clause matrix and scenario assertion.
2. **MCL-REV-02 (P3)** — `current_changed_paths()` uses `git diff HEAD` + untracked; after commit/CI a clean checkout makes it empty, so scope/protected-path checks are dirty-worktree-relative only. Label evidence accordingly (or compare to explicit base for persistent CI).
3. **MCL-REV-03 (P3)** — `test_setup_pentapro_template.py` proximity assertions (`len(template + "x"*20) > 19500`, `len(root_section + "x"*10) > 1800`) are brittle under harmless shrinkage; remove them and keep `<=` guards or test a synthetic threshold helper.
4. **MCL-REV-04 (P3)** — Active-change lifecycle/proof prose still describes pre-implementation state; reconcile in T4/closure batch.
5. **MCL-REV-05 (P3)** — README line 892 "runs as one sprint:" and execution line 20 "is one sprint;" conflict with the new multi-change sequence wording; reword to "one sprint, or its announced multi-change sequence/plan…".
6. **MCL-REV-06 (P3)** — Mutation negation controls only test immediate `never ` prefix within 32/28 chars; qualify proof claim to immediate-prefix mutations or add realistic exception/postfix mutations.

## Checks exercised

`bash scripts/verify.sh` exit 0 (1275 MD/3337 links/27 versions/0 issues; 273 Python OK/14 skipped; Node 27+4; host profile/whitespace clean); package check rc 0; `pro5 validate` valid/0 diagnostics; host check 18 current/3 customizations + exact three model lines; lessons `--lessons ... --strict` 28/0; `pro5 run check`/`check-records` exit 0; ownership tests 22 OK; template tests 16 OK; mirror diffs empty; protected paths unchanged; isolated mutation/tamper probes confirmed MCL-REV-01/02 behavior.

PDSA: plan/implementation diff/test probes inspected; no blocking defects; remaining P3 findings are regression-protection/precision/bookkeeping notes; no project edits. Lesson candidate (English): pin ordering/timing words in the same mutation-pinned clause and treat `git diff HEAD` guards as dirty-worktree evidence only; test byte-budget guards via threshold logic/synthetic boundaries.
