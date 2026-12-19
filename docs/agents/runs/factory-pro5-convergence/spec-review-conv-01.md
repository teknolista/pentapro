# Specification review conv-spec-01

Read-only `factory-spec` review of run `factory-pro5-convergence`, contract snapshot change hash `70e7e4c14bdef93a1ee460805a98937dd2ee04a41321f5e6a584978fead96b6b` (run record v2 state CONTRACT), 2026-12-19.

Verdict: **NOT READY** — 5 blocking, 7 non-blocking findings.

Blocking: B1 plugin bundle metadata still `3.7.1` while docs/contract claimed `3.8.0`; B2 Windows engine CI smoke still pinned `1.0.0`; B3 project `docs/agents/runs/README.md` still instructed removed helpers; B4 historical-record link edits were undisclosed against the unchanged-history claim; B5 tag/release/local-install authority was overclaimed.

Non-blocking: N1 status wording contradicted progress records; N2 proof counts stale against final tree; N3 differential/timing evidence lacked durable locators and re-runnability; N4 exceptions lacked explicit owners; N5 OpenSpec feedback version-identity change not disclosed; N6 README claimed an unpublished release as current; N7 T5 CI-workflow exclusion deviation not acknowledged.

Orchestrator response: B1–B5 and N1–N7 corrected in the contract/docs/manifests/workflows (see process.md correction batch) and specification re-review dispatched as `conv-spec-02`. No project files were edited by the reviewer; only orchestrator recorded the review and corrections.
