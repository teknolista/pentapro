# I6 verification — verify-i6-07 (final)

- Run: `engine-task-state`, invocation `verify-i6-07`.
- Tested snapshot: `2e67320e84c1d6c9ca15d6d179eb1fe28a5bac3dae090e55be9da4f933f35e4a`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES**
- Blocking findings: none. B23 is fixed for receipt and document evidence; the positive non-symlink path still reaches `done`.
- Record at start: v32; at end: v33 (parallel spec update); source fingerprint remained `2e67320e`.
- Read-only: no repository source, test, contract or Git-index writes. Probes used `/tmp/opencode/verify-i6-07`.

## B23 result — PASS

`src/plan.rs:603-610` calls `symlink_metadata` on the locator and rejects a final symlink before `canonicalize`; `read_regular` still enforces regular file + `nlink == 1`; `verify_evidence` uses the same `locator_path`. Tests: `test/plan.rs:642` and `test/plan.rs:674`.

| Probe | Actual result |
| --- | --- |
| `task evidence --kind receipt --locator receipt-link.json`, `receipt-link.json -> .git/receipt.json` | exit 1, `unsafe_path`, `Evidence target must not be a symlink` |
| After rejected add, `task status --status running --expect-version 1` | exit 0 — plan still version 1 |
| `task status --status done --expect-version 2` | exit 1, `evidence_missing` |
| Final `task plan show` | `plan_version: 2`, task `running`, `evidence: []` |
| `task evidence --kind document --locator doc-link.txt`, `doc-link.txt -> doc.txt` | exit 1, `unsafe_path`; same running/done/empty-evidence result |
| Positive non-symlink receipt `real-receipt.json` | add 0; running 0; `done` 0; plan v4, task `done`, one receipt entry with `receipt_sha256` and `observed` |
| Hard-linked receipt evidence | exit 1, `evidence_missing`; plan v1, evidence `[]` |

## B11-B23 criterion table

| ID | Probe | Result |
| --- | --- | --- |
| B11 | External receipt child exit 3; `receipt verify --expect-exit 3`; then mismatch | PASS — create rc 3; verify rc 0; mismatch rc 1 `receipt_mismatch` |
| B12 | `run status` after `snapshot: 42` | PASS — rc 1 `invalid_content`, no panic |
| B13 | `show compat --json`; `compat openspec version`; `compat openspec list --specs` | PASS — non-leading reaches native `project-not-found`; leading version rc 0; list routes through facade |
| B14 | Python vs Engine snapshot over ASCII JSON metacharacters, C0, CR, DEL, space, non-ASCII, invalid UTF-8; argv `/bin/echo` + metacharacters | PASS — fingerprints both `06689f58…`; argv SHA-256 both `29cb9a47…`; count 14 |
| B15 | TDD `evidence: []` then done; then add GREEN receipt and done | PASS — done rejected `evidence_missing`, status running, evidence `[]`; after evidence done rc 0 |
| B16 | `task plan show`/`validate`/`next` with symlinked and hard-linked `plan.json` | PASS — all six rc 1 `unsafe_path` |
| B17 | `task plan init` with write scope `link/sub/`, `link -> src` | PASS — rc 1 `plan_invalid`; no plan created |
| B18 | Receipt evidence file containing only `{"git": {...}}` | PASS — rc 1 `invalid_content`; plan v1; evidence `[]` |
| B19 | `tdd record --receipt red-link.json` | PASS — rc 1 `unsafe_path`; no `tdd.jsonl` |
| B20 | Non-ASCII timestamps in events/receipts/TDD | PASS — rc 1 `invalid ISO 8601 timestamp`; no panic, no partial write |
| B21 | `receipt exec --timeout 1e308` | PASS — rc 2 `usage_error`; no receipt, no panic |
| B22 | `receipt exec --repo` existing non-git and missing path | PASS — both rc 2; Python helper rc 2 |
| B23 | Final-symlink receipt/document add, done gating and positive path | PASS — see above |

## SL1-SL6 criterion table

| Criterion | Evidence | Result |
| --- | --- | --- |
| SL1 — Git identity, fingerprint, run init/check/save/status/reconcile, lock, strict JSON | 11 `run_state` tests; B14 fingerprint; B12; `init_bytes_match_python_helper` | PASS |
| SL2 — Events schema/transitions, append/summary, canonical JSONL | 5 `events` tests; B20 events; `event_bytes_match_python_helper` | PASS |
| SL3 — Receipt exec/verify, timeout/signals, publication, ancestry | 10 `receipts` tests; B14 argv; B11; B21; B22; `receipt_fields_match_python_helper` | PASS |
| SL4 — Plan schema/DAG/scopes/next/status/evidence | 8 `plan` tests incl. both final-symlink tests; B16/B17/B18; B23; positive path | PASS |
| SL5 — TDD append/order/classification/verify/plan integration | 5 `tdd` tests; B15/B19/B20; positive TDD-done-with-evidence | PASS |
| SL6 — Differential/black-box/regression/security sweep | 524 tests; `verify.sh`; fmt/clippy; `git diff --check`; embedded differentials | PASS for executed gates; **PARTIAL** against the full contract command list because `test/differential.py` could not run (no pinned OpenSpec oracle checkout) |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0 |
| `cargo test --offline` | exit 0; 524 passed, 0 failed, 17 binaries |
| `cargo test --locked --offline` | exit 0; 524 passed, 0 failed |
| `cargo test --offline --test run_state --test events --test receipts --test plan --test tdd` | exit 0; 11/5/10/8/5 passed |
| `bash scripts/verify.sh` | exit 0; 540 Markdown files, 1674 links/anchors, 20 eval cases, Python/Node suites pass (one pre-existing skip) |
| `run_state.py check` | start rc 0, record v32; end rc 0, record v33; snapshot `2e67320e` both |
| `git diff --check` | exit 0 |
| `python3 test/differential.py <engine> <oracle> <node>` | NOT RUN — no pinned OpenSpec `bin/openspec.js`/`dist` checkout found; inherited environment gap |
| `git diff --cached` | empty |

Environment: Linux 6.8.0-155-generic x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0; Git 2.56.1. CI specifies Node 24; this run used Node 26.14.0.

## Non-blocking notes and inherited gaps

1. N1 / I6-PLAN-15: `task next` returns blocked responsible IDs in authored order, not sorted. Probe: tasks `z,a` depending on running `r` produced `tasks:["z","a"]`, while `project.md:188` and `I6-PLAN-15` require `["a","z"]`. Prior cycles triaged this non-blocking; it does not change set membership, status, exit code or safety. Recommend sorting or a recorded developer divergence before acceptance.
2. N2 / I6-PLAN-23: missing plan gives `io_error` from `task plan show`/`task validate`, while `task next` gives `plan_missing`. Contract says missing plan yields `plan_missing`. Prior non-blocking.
3. Unrun contract command: `test/differential.py` requires the pinned OpenSpec oracle, absent in this environment. The I6-D-22 embedded differentials exist and pass against the installed Python helpers.
4. N3: `task plan show/init/update` envelopes use `command: "task plan"` rather than the full subcommand. Inherited.
5. N4/N6/N7: receipt `started_at` can carry more fractional digits than Python (I6-X-01 normalization); `plan_version: 0` is not rejected by `validate_plan`; `validate_observed` does not type-check `interruption_signal`. Inherited, not individually re-probed.
6. Coverage/limits: the Rust argv differential fixture covers quote/backslash/tab but not DEL or invalid UTF-8; the independent B14 probe covered both. No adversarial filesystem-race testing; Linux only; Node differs from CI; one pre-existing unittest skip.
7. Record/bookkeeping drift: during verification `spec-review-i6-15.md` landed and run.json advanced v32→v33; source snapshot did not drift. `change.md` still says the final spec review is pending; `process.md` I6-P6/G-IMPL still say Pending; the `spec-review-12` gate row carries review-15 evidence. These are status/bookkeeping items, not code findings.

## No-change confirmation

Start: snapshot `2e67320e` current; `run_state.py check` rc 0 at v32. End: rc 0 at v33; snapshot still `2e67320e`, HEAD `77958ec2`. The v32→v33 advance was the parallel spec/orchestrator update, not a source change. No repository writes; `git status --porcelain` had the same 28 top-level entries; `git diff --cached` empty; `git diff --check` clean.

## PDSA / lesson candidate

Plan: verify B23 and re-run B11-B22/SL1-SL6 on `2e67320e`. Do: fmt, clippy, 524-test suites, `verify.sh`, run-state checks, and 16 black-box probe scenarios. Study: B23 is fixed for receipt and document final symlinks; rejected add leaves plan version 1 and evidence empty; positive path reaches `done`; all B11-B22 rechecks and SL1-SL6 executed gates pass; no blocking findings. Act: no source/test edits; report to orchestrator.

Lesson candidate: a "non-symlinked evidence target" rule must inspect the locator with `symlink_metadata` before any `canonicalize`/`read`; canonicalizing first silently converts a final symlink into its target and defeats the rule. Pair negative cases with a rejected-add plan-version assertion, a post-rejection `done` attempt, and a positive non-symlink path. Confidence: high; limits: Linux only; no adversarial race testing.
