# I18 fresh independent verification `i18-verify-05`

- Run: `engine-i18-network-telemetry`; invocation `i18-verify-05`; record_version 17; input snapshot `4a98c31351a73abbf7d45d41f3b6fb35148be6a7f0fc9fe82d66abd63c2d18a2`; source snapshot `e23e5a8b36168b6ff862a2fd6f5db4497f351e847f21c88464884642e999054d`; contract snapshot `31b55d9a50b2e5fc7904c4a2068eff7c04d4b87f661ae3ae9947a6ef73098249`; baseline HEAD `a52e646884d21d61ad3c9ba9ef880955e355d991`.
- **Verdict: PASS WITH NOTES** — 0 blocking findings; 2 non-blocking coverage/evidence observations. `run_state.py check` exit 0 before/after; snapshots match. Read-only; no edits/commit/push/run-record writes; probes `/tmp/opencode`.

## Observations

1. Markdown count drift remains dynamic: impl-05 record 954; fresh `verify.sh` printed 955 Markdown/2658 links/27 version checks/0 issues with unchanged snapshots; acceptance docs should avoid brittle static count or quote final run.
2. Declared limits remain unexecuted: native Windows/macOS runtime unavailable (Windows resolver/fail-closed verified by source trace, pure shape unit test, Windows-target clippy/check-tests only); full Node differential not run; no live network/upstream/gh verification; no developer acceptance/publication.

## impl-05 retest

- Configured `target.name` outcome: `version_check.rs:940-974`; independent probes default-name symlink prints default outcome, custom `./openspec`/`sub/openspec` omit outcome lines; fake sh once per success.
- Reserved config runtime paths/container objects: config_cmd.rs:184-206,634-652; `telemetry.anonymousId.extra`, `telemetry.noticeSeen.extra`, `completionTipSeen.extra`, `standaloneTipSeen.extra`, whole-telemetry JSON object assignments rejected with bytes unchanged/no bypass hint; arbitrary unknown nested/dotted accepted.
- Windows resolver: network.rs:395-425,474-564 classifies absolute/root-relative/relative/unsupported shapes, root-relative resolves against current volume root, drive-relative/malformed UNC/reparse-read/canonicalize failures Err; Windows existing non-symlink canonicalization follows junctions; symlink loop bound fail-closed; try_resolved_path/install fail closed exact refusal before spawn; pure shape test + Windows-target compile pass.
- Missing-home isolation: test/version.rs:209-227 uses localhost URL, isolated marker PATH, removes HOME/USERPROFILE/XDG/LOCALAPPDATA; probe exact error exit1 no marker.
- Collision/fuzz regression: symlink+.. Engine/shim and symlinked dir cases exact refusal zero spawn; parity 9/9, full suite 1095/0 failed, scripts 258 OK/6 skipped, overlay invariants, Cargo.toml only i18, Cargo.lock empty.

## Requirement matrix

R1 PASS | R2 PASS | R3 PASS | R4 PASS | R5 PASS | R6 PASS | R7 PASS.

## Checks executed (isolated, no live network)

- fmt, Linux clippy/check all-targets, Windows-target clippy/check-tests pass.
- `cargo test --locked`: 29 groups, **1095 passed / 0 failed / 0 ignored** (285 bin, 78 i18, 9 parity).
- strict parity 9; scripts tests 258 OK/skipped=6; `verify.sh` exit0 (955 Markdown/2658 links/27 version checks/0 issues, 66 inventory, 20 cases); py_compile; diff check; Cargo.lock empty.
- Independent probes passed all outcome/config/missing-home/collision cases.

## Limits / PDSA

- No live network/real GitHub/installer/PostHog/gh; no native Windows/macOS; no Node differential.
- Plan/Do: read reports/contract; full gates + probes for impl-05 and prior collision/parity.
- Study: all impl-05 fixes verified; only dynamic count/platform limits noted.
- Act: read-only PASS WITH NOTES; no source change required; orchestrator reconcile final evidence.
- No new lesson identified; impl-05 lessons supported.
