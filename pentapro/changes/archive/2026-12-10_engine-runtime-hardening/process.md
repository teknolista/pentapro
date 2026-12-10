# PROCESS — tasks, decisions and authority

## Decisions

| ID | Decision |
| --- | --- |
| I11-D-01 | No new runtime dependency; Windows link count uses minimal `cfg(windows)` FFI from a handle. |
| I11-D-02 | Windows link detection is handle-based, reparse-aware and fail-closed; the metadata no-op is removed. |
| I11-D-03 | Windows tree termination is timeout-only, absolute-System32, bounded to 5 seconds, with `child.kill()` fallback. |
| I11-D-04 | `strict_json` nesting bound is 128; caller error codes are unchanged. |
| I11-D-05 | Missing required `--run-id` is a usage error (exit 2). |
| I11-D-06 | Receipt temp names are unique and cleaned on every error path; `--repo` is validated but path resolution stays cwd-based. |
| I11-D-07 | TOCTOU/race, `TX-09` and durability are deferred to the planned I12. The residual limits originate in accepted I9 (Windows link guard, commit `94228d1`), I6 (`strict_json`, receipt temp, `--repo`) and I7 (closeout read guards), not I5. |
| I11-D-08 | Engine `events summary` parity is out of scope; it would supersede accepted I6-EVENT-01/I6-EVENT-23 and needs a separate change/authorization. |
| I11-D-09 | The 2026-12-10 developer decision accepted the increment with `I11-WIN-LINK`, `I11-WIN-TREE` and `I11-CI` unavailable (declared deviation). CI run 48630821476 closed the deviation the same day: the `windows-2022` job executed `test/windows_journeys.rs` (3/3, including the hard-link and delayed-grandchild cases) and the Linux and macOS jobs passed. The claim stays scoped to those runners. |

## Tasks

- [x] I11-T1 — complete the five pillars and behavior/oracle matrix.
- [x] I11-T2 — independent spec review; accepted corrections applied.
- [x] I11-T3 — implement Windows hard-link detection and migrate every guarded call site.
- [x] I11-T4 — implement Windows tree termination and the readiness/positive-control journey.
- [x] I11-T5 — bound `strict_json` depth and add caller-specific error tests.
- [x] I11-T6 — correct missing-`--run-id` exit classes and add CLI tests.
- [x] I11-T7 — unique receipt temp, cleanup and `--repo` validation.
- [x] I11-T8 — run local, cross-target and Windows gates; fix in-scope failures. Local and cross-target compile/lint gates pass, and CI run 48630821476 executed the Windows journeys and passed all three target jobs; see `docs/agents/runs/engine-runtime-hardening/ci-i11-01.md`.
- [x] I11-T9 — independent verification and review on the fixed snapshot. `i11-verify-03` and `i11-review-03`: no blocking findings; Windows rows remain unverified.
- [x] I11-T10 — present acceptance, consolidate/archive and publish only as authorized. Accepted and archived 2026-12-10 with the declared Windows deviation; normal push authorized.

## Spec-review gate

`I11-SPEC` is **passed**: the independent `factory-spec` review returned PASS WITH NOTES on the current contract and the accepted corrections are applied. See `docs/agents/runs/engine-runtime-hardening/spec-review-i11.md`. Implementation is authorized for this increment; the reviewer inspected the five pillars, the matrix, the Windows handle/taskkill contract, the 22-call/13-consumer two-sided call-site inventory and the readiness/positive-control test plan.

## Stop conditions

Stop and report if:

- the Windows link-count or tree-termination requirement needs a new dependency without approval;
- the hard-link refactor cannot trace every guarded call site;
- the Windows journey cannot run, cannot prove the grandchild existed before the kill, or cannot prove the absolute `taskkill` path;
- the `taskkill` process itself cannot be bounded, or the direct child cannot be reaped after a failed helper;
- the strict JSON bound would reject an accepted record format;
- the exit-class correction conflicts with an accepted native contract;
- an independent reviewer raises a blocking finding.

## Authority

The developer authorized specification and spec review for I11 and, after the PASS, the implementation of this increment (2026-12-10). Commit/push and publication retain their normal scoped authority. No tag, release, deployment or merge is authorized by this change. Engine `events summary` parity is not authorized by I11 and requires a separate change.

## Task identifier mapping

The run record at `docs/agents/runs/engine-runtime-hardening/run.json` uses lowercase task IDs: `i11-t1-contract`, `i11-t2-spec`, `i11-t3-winlinks`, `i11-t4-wintree`, `i11-t5-json`, `i11-t6-exit`, `i11-t7-receipt`, `i11-t8-gates`, `i11-t9-review`, `i11-t10-close`. They map one-to-one to I11-T1–I11-T10 above.
