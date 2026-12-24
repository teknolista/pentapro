# Independent verification `frc-verify-01` — FAIL

- **Invocation ID:** `frc-verify-01` (attempt 1, task `FRC-T3`)
- **Run:** `factory-review-consolidation`, record_version 4, state `VERIFY`
- **Input fingerprint:** `a6776681405492a8214c20c11d68e2f0dc055596f95eb1ae098e42184a4069cb`
- **Exercised scope hashes:** source `a6776681…`; change `c3b165ff…`; all `d9962fb8…`; head `9c5af73d60339fce1f6b0fd362ddff9b46fb7a3e`
- **Host/model metadata:** provider `opencode-go`, model `deepseek-v4.1-flash`; requested effort/usage unavailable.
- **Role/constraints:** read-only `factory-verifier`; no project source/index/record modified; probes in `/tmp/opencode` or ignored `target/`.
- **Verdict:** **FAIL** — 3 blocking FRC-S1 criterion gaps; runtime/test gates all pass; prior `R-01/R-02` check-records notes remain non-blocking coverage gaps.

## Criterion results

| Criterion | Status | Summary |
| --- | --- | --- |
| FRC-R1 / S1 | **FAIL — blocking gaps** | Disclosure note adds prefixes/sources/old hashes/cause/limit and only named post replaced; frozen files unchanged; archive README release/exception wording and docs run README exceptions accurate. **Missing:** replacement hash wrong; archive README lacks complete index and claims one exists; packaged run-directory guide lacks exceptions. LL-079 correctly non-superseded until FRC-T4. |
| FRC-R2 / S2 | **PASS** | README heading/anchor `#pro5-111`, operations link, version distinctions, plan/roadmap/product/production/host/capability/root files verified; collection validator 0 issues. |
| FRC-R3 / S3 | **PASS** | Four read-only OpenCode templates only `permission: edit: deny`; implementer/shipper omit; tests/mirror/guidance/scenarios; CI direct host check/mutation tests; inventory YAML/.github/stale; engine version/rewrite patterns; test target guard/schema mirror. Prior R-01/R-02 check-records gaps remain non-blocking. |
| FRC-R4 / S4 | **PASS for T3 scope; T4/T5 pending** | Audit open classification matches summary; terminal probes/test pass; source/Cargo/CI smoke 1.1.1; tags unchanged; local gates pass; active check-records 0 findings. Metrics/LL-079/archive/publication/closeout/retrospective/local rebuild pending per contract. |

## Blocking findings

- **FRC-V3-B01 (blocking) — Recorded replacement hash does not match actual archived file.** Disclosure records `84ec647e…`; actual `sha256sum` of post is `41a8acd9904046e9f9c6000cc4ea5318d4fe0f05c17346d9285c7ba076bc3704` (changed after final link edit). Required: record actual final digest and recheck all recorded hashes via `sha256sum`/`git show HEAD`.
- **FRC-V3-B02 (blocking) — Archive README lacks complete directory index and claims one exists.** 45 archive dirs, only 10 linked; line 30 falsely says complete list below; validator only checks existing links. Required: generate/validated complete index (at latest before acceptance) and remove false completeness; consider completeness control.
- **FRC-V3-B03 (blocking) — Packaged run-directory guide omits historical exceptions.** `docs/agents/runs/README.md:23-29` has accurate exceptions; `skills/setup-pentapro/assets/runs-readme.md` lacks them (only closeout precondition). Required: add matching exceptions to packaged guide and keep synchronized.

## Non-blocking findings

- **FRC-V3-N01 (non-blocking) — Prior R-01/R-02 check-records coverage gaps remain test-coverage gaps.** Independent probes confirmed symlinked `change.md`/`process.md` -> `unsafe_path`, human output consistent/failed, mixed active+explicit-archive active wins; `test/run_state.rs` lacks direct assertions for these; optional hardening recommended.
- **FRC-V3-N02 (non-blocking) — Pending lifecycle work visible:** no metrics.jsonl yet/summarize proof, LL-079 not superseded, archive/publication/closeout/retrospective/local Pro5 rebuild pending T4/T5 (installed binary still 1.1.0).
- **FRC-V3-N03 (non-blocking) — Validator completeness observation:** collection validator does not verify every archive dir is indexed; ties to B02.

## Commands executed now and results

| Check | Result |
| --- | --- |
| git status/rev-parse; scope/snapshot | baseline HEAD `9c5af73…`; expected modified/untracked set; source `a6776681…`; change `c3b165ff…`; all `d9962fb8…` |
| cargo fmt --all --check | exit 0 |
| cargo clippy --locked --all-targets -- -D warnings | exit 0 |
| cargo test --locked | exit 0; all pass incl. new audit open test (compat 304/304) |
| PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity | exit 0; 10/10 |
| cargo check/clippy Windows target | exit 0 |
| bash scripts/verify.sh | exit 0; 1207 MD/3143 links/27 versions/0 issues; 59 inventory; 20 cases; 256 Python OK/14 skipped; Node 27+4; whitespace clean |
| pro5 host check | exit 0; current 18/18, 3 metadata_customized (model overrides preserved) |
| pro5 lessons check | exit 0; 16 entries/0 findings |
| pro5 run check-records --run-id factory-review-consolidation | exit 0; active 5 tasks/0 findings |
| pro5 audit report + terminal-state probe | exit 0; open only for dispatch_requested/dispatched |
| package_plugin --check; validate_collection; targeted Python suites | all pass (12/10/6/7/11 tests) |
| engine workflow mutation probe | changing 1\.1\.1→1\.1\.0 and pro5 1.1.1→1.1.0 both detected |
| opencode debug agents v2.6.7 | six roles; four read-only edit-deny; implementer/shipper omit; models observed |
| mirrors/template diffs | .agents/skills/plugin identical; .agents/agents match; .opencode differs only preserved model lines + permissions |
| sha256/git show archived inputs | proposal and HEAD post match; current post `41a8acd9…` differs from disclosed `84ec647e…` (B01) |
| frozen-file diffs | frozen files unchanged; only named post changed |
| tags/Cargo/versions | tags only v1.0.0-test.1/v1.1.0; source/Cargo/target 1.1.1; installed 1.1.0 pending T5 |
| events summary engine-i18-network-telemetry | exit 1 events_invalid as documented |

## Inherited vs executed evidence

Inherited: FRC-T1 spec reviews, FRC-T2 implementation notes/lessons, prior fsr R-01/R-02 notes checked against current source/tests. Executed now: table above, check-records/audit probes, workflow mutation, hashes/diffs, mirrors/OpenCode, Cargo/verify gates.

## Limits

Read-only local Linux x86_64; no hosted CI, remote query, model/host trial or native non-Linux runtime. verify.sh fallback not exercised because target binary present (covered by tests). T4/T5 items pending.

## PDSA summary

- **Plan:** inspect six records/run + all changed files; execute gates; re-verify check-records notes.
- **Do/Study:** gates green; three S1 evidence gaps (hash mismatch, archive index, packaged guide exceptions); R-01/R-02 remain non-blocking coverage gaps.
- **Act:** FAIL without edits; report corrections for orchestrator/implementer batch and affected recheck.

## Lesson candidates (English; persistence pending)

1. Recompute recorded artifact hashes after the artifact's last write and verify every recorded hash before proof.
2. Generate and assert completeness of directory-derived indexes and mirrored guides; avoid unverified completeness claims.
