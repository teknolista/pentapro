# I6 independent re-review — review-i6-02

- Run: `engine-task-state`, record v36.
- Invocation: `review-i6-02`, role `factory_reviewer`, read-only.
- Input snapshot: `26421213ce769294e01766916373ffea51ae1e3e50d0926111f5163adc35daae`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- No source, test, contract, run-record or Git-index edits; no acceptance, commit, push, merge or publication authority inferred.

## Blocking findings

None. B1-B6 are resolved on the corrected snapshot, and the named low-risk deviations are addressed.

| Item | Evidence in corrected source | Independent result |
| --- | --- | --- |
| B1 plan init pending/empty | `src/plan.rs:1086-1101` rejects `plan_version != 1` and any task not `pending`/empty evidence before lock/write; `test/plan.rs:695-736` | PASS — done/empty and pending/evidenced candidates exit 1 `plan_immutable_change`; no `plan.json` written |
| B2 dangling receipt destination | `src/receipts.rs:116-120` uses `symlink_metadata`; `test/receipts.rs:157-183` | PASS — dangling symlink exits 2 before spawn; child marker absent; symlink untouched |
| B3 safe plan reads | `src/plan.rs:42-59` shared `read_plan` (`plan_missing`/`unsafe_path`); used by `next` (`:429`), `validate` (`:916`), `mutate` (`:595`), init path; `src/tdd.rs:262,377` | PASS — symlink, dangling symlink and hard link give `unsafe_path` for `next`, `tdd record`, `tdd verify`; no TDD write |
| B4 normative codes | `src/run_state.rs:672-684` (`run_not_found`), `src/plan.rs:45-47` (`plan_missing`), `src/receipts.rs:361-365` (`receipt_missing`), `src/tdd.rs:293-297` (`receipt_missing`), `src/events.rs:219-225,308-325` (`events_invalid`/`events_truncated`) | PASS — probes match |
| B5 sorted cycle members | `src/plan.rs:295-303`; `test/plan.rs:779-813` | PASS — `Dependency cycle: ["a","b"]` |
| B6 sorted responsible IDs | `src/plan.rs:483`; `test/plan.rs:816-928` | PASS — blocked and in-progress results `["a","z"]` |
| N3 envelope naming | `src/plan.rs:896-903`; `test/plan.rs:978-1002` | PASS — full subcommands |
| N6 `plan_version: 0` | `src/plan.rs:73-78`; `test/plan.rs:931-947` | PASS — `plan_invalid` |
| N7 `interruption_signal` type | `src/plan.rs:274-278`; `test/plan.rs:949-975` | PASS — string rejected |
| Unknown flags | `src/plan.rs:907-910,936-943,951-967,992-1015,1059-1071`; `test/plan.rs:1004-1025` | PASS — exit 2 |
| Event summary explicit null | `src/events.rs:405-432`; `test/events.rs:282-390` | PASS — later null skipped; Rust vs Python values match |
| No-op shape | `src/plan.rs:690-692,819-828,972,1023`; `test/plan.rs:1029-1119` | PASS — `{"status":"unchanged"}`; no version advance |
| `tdd verify` extra field | `src/tdd.rs:446`; `test/tdd.rs:193-198` | PASS — `{run_id,tasks}` only |
| `run reconcile` malformed plan | `src/run_state.rs:1016-1080`; `test/run_state.rs:343-379` | PASS — `plan_invalid:true`, diagnostics, exit 1; `run status` exit 0 |

## Non-blocking findings

1. Multi-invocation summary order differs from the Python helper (new observation, not introduced by fix-i6-07). `src/events.rs:457-461` sorts `invocations` by `invocation_id`; Python's `run_events.py:summary` iterates insertion order. Probe with `b` then `a`: Python `["b","a"]`, Engine `["a","b"]`; payloads otherwise equal after sorting. The contract specifies summary fields (`project.md:215`, `I6-EVENT-17`) but not array order. Recommend preserving encounter order or recording a divergence, with a multi-invocation differential test.
2. Human non-`--json` output is compact JSON, not plain English (`src/plan.rs:1046`, `src/events.rs:578`, `src/tdd.rs:578`, `src/run_state.rs:1236,1319`). This is an explicit contract norm (`project.md:296`, `I6-BOUND-05`) and remains a known deviation. It does not affect state or safety; acceptance should implement it or record an explicit developer-approved divergence. It should not be reported as conforming.
3. `already_exists` is outside the normative error catalog. Used by `src/run_state.rs:810` (run init), `src/plan.rs:1079` (plan init), `src/receipts.rs:117` (receipt destination); `project.md:307-324`/`I6-ERR-13` say additional codes require a contract update. Behavior/exit 2 matches Python, but the code should be cataloged or mapped before acceptance.
4. `receipt verify --repo` is accepted but unused (`src/receipts.rs:360`). `project.md:242`/`I6-RECEIPT-15` mention path validation. Read-only; use it or record the narrowing.
5. `run reconcile` reads the plan with raw `fs::read` (`src/run_state.rs:1022`), so a symlinked/dangling plan is read or reported absent rather than `unsafe_path`. Read-only and inherited; documented tamper limit, but not the shared safe reader.
6. Inherited platform/robustness limits: unconditional Unix-only imports; deterministic receipt temp name (`src/receipts.rs:254-258`); leftover temp on write/sync failure (`src/run_state.rs:734-746`); recursive `strict_json`.
7. Evidence/gate gaps (important for acceptance, not source defects):
   - `verification-i6-07.md` tested snapshot `2e67320e` (pre-fix), not `26421213`; its PASS was also contradicted by review-i6-01 on that snapshot. No independent verifier report exists for the corrected snapshot, so G-VERIFY evidence is stale; a fresh verifier run on `26421213` is required.
   - `python3 test/differential.py …` remains NOT RUN; no pinned OpenSpec checkout exists in the environment (searched). Under `proof.md:103-115` this must stay recorded as blocked/partial, not passed.
   - `run.json` v36 keeps `verify-i6-07` and `review-i6-02` pending; `change.md`/`process.md` still carry pending status text. Bookkeeping should be reconciled by the orchestrator.

## Test-quality assessment

The added regression tests are substantive: they assert exit classes, error codes, absence of side effects, `plan_version` preservation, sorted IDs, cycle members, and Python differential values. No test weakens a protected check; the `all_green` test was changed to assert its absence, matching the contract.

Remaining gaps: no multi-invocation summary comparison; no direct assertion for `task status`/`task evidence`/`plan update` missing-plan codes (shared reader covers behavior; probed); `tdd_commands_use_the_safe_plan_reader` does not assert `tdd.jsonl` absence (failure precedes append); `existing_receipt_is_never_overwritten` asserts only non-success while the newer test asserts exit 2; no adversarial filesystem-race coverage (declared out of scope).

## Inspected and executed

Read: `change.md`, `project.md`, `proof.md`, key `oracle-matrix.md` rows, `review-i6-01.md`, `fix-i6-07.md`, `verification-i6-07.md`; all new `src/{run_state,strict_json,time_util,events,receipts,plan,tdd}.rs`; `src/main.rs`; all five new test files; `Cargo.toml`; the Python helpers; `test/differential.py`.

Ran: `CARGO_TARGET_DIR=/tmp/opencode/review-i6-02/target cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` → exit 0; 12/7/12/16/6 = 53 passed, 0 failed. Independent black-box probes in `/tmp/opencode/review-i6-02/` for B1-B6, N3/N6/N7, unknown flags, no-op shape, `tdd verify` shape, `run reconcile` malformed plan, and multi-invocation summary vs Python. Recompute: snapshot `26421213`, HEAD `77958ec2`. Final checks: `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty; `git diff --check` clean.

Not run deliberately: full `cargo test`, clippy, fmt, `scripts/verify.sh`, `test/differential.py` (verifier scope; fresh verify-i6-08 required).

## PDSA / lesson candidates

Plan: re-check B1-B6 and the named deviations on `26421213` using the contract and Python helpers as oracles, with targeted probes; avoid duplicating full verification. Do: read contract/reports/source/tests; ran the five suites and targeted probes; compared a two-invocation summary to Python; recomputed the fingerprint; confirmed no repository changes. Study: all six blockers and named deviations are fixed with no new source regression found. Remaining issues are inherited parity/catalog deviations and evidence gaps, especially the stale verifier snapshot and the unrun differential. Act: no edits; report non-blocking notes, require fresh current-snapshot verification, and route divergence decisions to the orchestrator/developer.

Lesson candidate 1: helper iteration order. Python dict insertion order vs Rust explicit sort causes `["b","a"]` vs `["a","b"]`; payload otherwise equal. Recommend preserve encounter order or record a divergence; add a multi-invocation differential test. Confidence: high; limits: contract text does not mandate array order, single Linux probe.

Lesson candidate 2: bind gate evidence to the corrected snapshot. A fix landed after verification: `verification-i6-07` tested `2e67320e`, `fix-i6-07` produced `26421213`, and review-i6-01 found blockers on `2e67320e`. Require a fresh verifier report on the current fingerprint after any fix; fail or mark stale any gate whose evidence snapshot differs from the current fingerprint. Confidence: high; limits: process/evidence observation, not a code defect.
