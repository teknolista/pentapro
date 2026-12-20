# Independent verification — frr-verify-01

- Invocation: `frr-verify-01` (role `factory-verifier`, read-only)
- Run: `factory-review-reconciliation` (`record_version 5`)
- Snapshot exercised: full `11be30a9d2e5a4342de7064363ba377a04db922ac03a336bc3624d18d4315f65`; source `82c56cc33bdcb20ee7bea43f0f495254c819788113396baeba027ab16a158859`; change `e3b0c442…` (empty); head `88a0d7fdd9176a50f5c53fe636808411168a650a`. Tree unchanged; no files edited.
- Observed model: `opencode-go/deepseek-v4.1-flash`; requested/effort/usage unknown.

## Verdict

- **FRR-R1:** PASS locally (hosted CI pending T6). `test/run_state.rs` isolates local excludes, asserts tracked fixture membership and `b1975490…` hash, canonicalizes both path sides; full Cargo/Windows-target/collection gates green.
- **FRR-R2:** **FAIL — blocking B-1.** Broad matrix passes, but `src/main.rs` unsupported-leading-`--project` branch scans `--json` after `receipt exec --` child delimiter, changing stderr mode. Regression tests also omit this edge.
- **FRR-R3:** PASS. All nine helpers/contracts/residuals/limits present; active-instruction search clean; links validated.
- **FRR-R4:** PASS WITH RECORD INCONSISTENCY **B-2** — newly archived `change.md` still says Draft/stale lifecycle/next action.
- **FRR-R5:** PASS WITH NON-BLOCKING GAPS — evaluation comprehensive; one minor run-scope human-output observation omitted; PROOF coverage wording overstates some encoded cases and claims manual probe matrix not recorded as artifact; parity doc wording implies plan owns current behavior; features text uses present tense for future shipment.

## Blocking findings

- **B-1:** In `src/main.rs` unsupported-leading-`--project` rejection, JSON mode computed from all `args` including after `--`; `pro5 --project . receipt exec -- true --json` emitted JSON instead of human usage error. Fix with option-region scan stopping at `--`; add regression test.
- **B-2:** Archived successor `change.md` status/lifecycle/next-action still pre-implementation Draft while baseline says accepted/archived. Update archived change status/lifecycle/next action with acceptance/pending publication facts; does not rewrite predecessor archives.

## Non-blocking observations

1. `tdd record` missing required options in non-Git dir returns `io_error` exit 1 before usage validation; validate record option presence before `project_root`.
2. PROOF FRR-R2 row overstates exact test coverage and lacks recorded manual probe matrix artifact; align wording/add artifact/cases.
3. External evaluation lacks explicit row for minor run-scope human count observation.
4. Parity doc line 3 wording implies historical plan owns current behavior; features FRR summary uses present tense for publication before shipper.
5. Hosted/native CI observation and non-Linux runtime pending T6.
6. Local Node `v26.15.1` vs declared Node 24 (Py/Node suites still passed); Rust/Cargo 1.100.1 vs CI 1.100.0.

## Checks executed

`cargo build`, snapshot/scope/check rc 0; targeted `run_state` 18/18 + `cli_robustness` 9/9; full `cargo test --locked` 33 groups/1160 passed/0 failed; strict parity 10; fmt/clippy Linux+Windows-target; Windows-target check; `scripts/verify.sh` rc 0 (1080 Markdown/2910 links/27 versions/0 issues; 54 inventory; 20 cases; 218 Python OK/14 skipped; Node 27+4); `package_plugin --check`; `host check` current 18/18/3 customized; clean mirrors/whitespace; manual CLI probes across all families. Read-only history/git status checks confirmed preserved predecessors and no staged files. PDSA: verified mostly correct with one delimiter edge and record/evidence hygiene gaps; no shared events encoded by role.
