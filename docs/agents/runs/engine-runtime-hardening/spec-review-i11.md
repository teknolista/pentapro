# Specification review — I11 runtime hardening

## Round 1 — `i11-spec-01`

Verdict: **reviewable, not approved** — seven blocking findings.

1. R1 (Engine `events summary` parity) reversed accepted I6-EVENT-01/I6-EVENT-23 without superseding the canonical reference.
2. Windows hard-link helper lacked open flags, reparse/fail-closed semantics and a complete call-site inventory.
3. Windows `taskkill` was not pinned to an absolute System32 path, had no bounded execution and did not address repo-local executable search.
4. Delayed-grandchild oracle could false-pass without a readiness marker/positive control.
5. Stale-temp receipt test was not meaningful and cleanup was incomplete on error paths.
6. Strict-JSON caller error codes were wrong for `events append`/`tdd record`.
7. R9 and acceptance 10 disagreed on an unavailable Windows runner.

## Revision

- Engine `events summary` was removed from I11; it remains an accepted I6 divergence and requires a separate supersession change.
- Windows helper/taskkill, readiness/positive control, receipt cleanup/testability, exact error codes, hard Windows gate, I6/I7 citations and `run-records.md` qualification were specified.
- TOCTOU/race, `TX-09` and durability remain I12.

## Round 2 — `i11-spec-04`

Verdict: **PASS WITH NOTES** on contract `74a9fb0a…`.

## Additional adversarial review — `i11-spec-03`/`05`

Found four further blockers, all corrected:

1. The migration gate used the old `single_link(` symbol and could miss a deleted guard. Corrected to a two-sided gate: old symbol empty/Unix-only; new helpers show 22 sites in 13 files; Windows build fails on a metadata-only guard.
2. A failed `taskkill` could leave `child.wait()` blocked. Corrected: unconditional `child.kill()` after any helper result, before `wait`; failed-helper test returns 124 within an 8s timeout.
3. Post-kill window was unspecified. Corrected: wait ≥2× final-marker delay and assert the recorded grandchild PID is not alive.
4. The repo-local `taskkill.exe` marker was not executable. Corrected: copied `cmd.exe` negative control plus source inspection forbidding a bare `taskkill`.

Also corrected: proof-pillar exact CLI code propagation, 22-site count, gate names, symlink privilege/fallback, query-failure unit seam, best-effort temp removal, depth measurement set, `--repo` validation order, oracle anchors, Rust Engine vs Python helper wording, and I9/I6/I7 residual origins.

## Round 3 — `i11-spec-06`

Verdict: **PASS WITH NOTES** on the current contract (`change` `2d815578…`, `all` `e666fb09…`); no blocking finding. The 11 editorial/traceability notes were applied to the contract; current `change` is `14b841b1…`. No normative requirement changed.

## Post-review editorial batch and closure

The 11 notes were applied after the reviewer returned. They changed status/traceability text only (status wording, `I9` origin of the link guard, five-form probe list, two-sided inventory wording, task-ID mapping); no requirement, scenario, boundary or oracle changed. The developer reviewed this batch and authorized implementation on 2026-12-10. The `i11-spec` gate records the final `change` hash together with that scope statement.

## Review event note

Several reviewer invocations overlapped while the session was slow; some were cancelled and later returned. The clean final gate evidence is `i11-spec-06`; the earlier cancellations are process noise, not additional approvals. No implementation was performed before this report existed.

## Limits

This is a contract review, not implementation verification. Windows/macOS execution, full tests, CI and the implementation remain future.
