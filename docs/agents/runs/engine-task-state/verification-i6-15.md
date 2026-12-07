# I6 verification — verify-i6-15 (literal qualifier)

- Run: `engine-task-state`, invocation `verify-i6-15`.
- Tested snapshot: `962aa1a46bde8ceeb86be0c53bf6607efdc880d54811e1e12a0a51ab1f278622`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS** — no blocking findings.
- Rebuilt binary SHA-256 `1afcb9e3…f78b`, identical to differential-i6-06/07 and verify-i6-14.
- Read-only: no repository writes. Effects under `/tmp/opencode/verify-i6-15`.

## Wording results

Rule: I6-PLAN-07 / I6-R9 — duplicate write scopes after normalization within a task's list. Source: `project.md:152` (`project.md#plan-v1` resolves).

| Surface | Exact phrase | Accurate? |
| --- | --- | --- |
| `oracle-matrix.md:137` I6-PLAN-07 | "there are no duplicate write scopes after normalization within a task's list (`src/x` + `src/x/` fails)" | Yes |
| `proof.md:10` item 4 | "duplicate write scopes after normalization within a task's list (`src/x` + `src/x/`)" | Yes |
| `proof.md:49` `i6-plan-*` | "duplicate write scopes after normalization within a task's list" | Yes |
| `product.md:43` I6-R9 | "duplicate write scopes after normalization within a task's list" | Yes |

Exact phrase occurs 4 times; `project.md` is the source rule. No residual `within a task` (without "'s list"), `normalized-duplicate`, `duplicate-normalized`, or old "a task's list has no…" variants in the seven contract files. No new requirement/contradiction; cross-task reuse/overlap remains an eligibility diagnostic. Consumer trace: `src/plan.rs:128-135` inserts `normalized_scope(scope)` into `seen_scopes`, returns `plan_invalid`/"Duplicate write scope"; `normalized_scope` strips one trailing `/`; `validate_scope` rejects empty/absolute/`\`/`.`/`..`/symlink-escaping scopes. `src/x//` remains a grammar error. All four files LF-only, final newline, 0 trailing whitespace.

## Traceability snapshots

`traceability-i6-03.md` records input `802f31f2` (v69) and result `962aa1a4` (first recorded at v70), HEAD `77958ec2` — correct per history. Its header was corrected during verification from "record v69" to "record v69 (resulting snapshot first recorded at v70)", matching the -01/-02 convention.

## Code-unchanged evidence

- Source aggregate over sorted `src/**`, `test/**`, `Cargo.toml`, `Cargo.lock` = `638b9240…d56a`, identical to differential-i6-06/07.
- `.rs` aggregate over `src test` = `f719bc4b…e24ed6`, identical to verification-i6-14 on 802f31f2.
- Rebuilt Engine SHA-256 `1afcb9e3…f78b`, 72,126,800 bytes — identical to prior binaries.
- Drift sweep: newest src/test = `src/plan.rs` 08:57 / `test/plan.rs` 08:56; edited contract docs 10:07. No src/test file newer than the traceability edit.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 17 suites, 550 passed, 0 failed |
| `cargo test --locked --offline` | rc 0; 550 passed, 0 failed |
| `cargo build --locked --offline` | rc 0; binary `1afcb9e3…f78b` |
| `bash scripts/verify.sh` | rc 0; 582 MD / 1674 links / 26 versions / 0 issues; 52 inventory; 20 eval; Python 182 (1 pre-existing skip), 14, 26, 15; Node 27/27, 4/4 |
| `run_state.py check` | rc 0; record v70→v72, snapshot `962aa1a4`, HEAD `77958ec2` |
| `run_state.py snapshot` | `962aa1a4`/`77958ec2`; unchanged before/after |
| CLI duplicate/overlap probe | 23/23 assertions pass |

Probe detail: init rejects `["src/x","src/x/"]`, reverse and exact duplicates → rc 1 `plan_invalid`/"Duplicate write scope", no plan; `src/x//` → `plan_invalid`/"Invalid write scope"; `["src/x","src/y"]` accepted; cross-task `src/x` + `src/x/` accepted at init; `task next --all` → rc 1 `scope_overlap` with `[["a","b"]]`; `task plan update` rejects appended normalized duplicate. `test/plan.rs` has both-order regressions.

## Differential

`differential-i6-07` on `962aa1a4`: PASS, 322 PASS/0 FAIL/0 SKIP, 24 expected NORMALIZE; oracle `f1cd852f` clean before/after; source aggregate `638b9240`; Engine `1afcb9e3` identical to this rebuild. Not rerun here.

## Non-blocking notes

1. `traceability-i6-03.md` cites `git diff --check`, which does not inspect untracked contract files; independent untracked-aware whitespace/CRLF/final-newline checks passed.
2. Record advanced v70→v72 during verification (parallel gate recording); traceability header corrected in flight; snapshot stayed `962aa1a4`.
3. Inherited limits: Node v26.14.0 vs CI Node 24; one pre-existing Python skip; single Linux snapshot; differential authenticates build bytes, not dist provenance; I4 root guard unit-tested only.

## Tested snapshot and no-change confirmation

Tested/resulting snapshot `962aa1a4`, HEAD `77958ec2`; `run_state.py check` matches the record; `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty. No repository/test/index/run-record/event writes by this role; all effects under `/tmp/opencode/verify-i6-15`.

## PDSA / lesson candidate

Plan: verify a docs-only literal-qualifier edit by confirming the four exact surfaces against `project.md:152`, validating traceability labels against history, and proving code/binary identity plus duplicate rejection on the real CLI. Do: fmt/clippy/build/two test modes/verify.sh/run_state checks, aggregates, binary hash, drift sweep, 23-assertion CLI probe, differential-i6-07 reuse. Study: all green; identical aggregates/binary; uniform, non-contradictory wording; record labels now correct. Act: PASS with notes; no edits.

Lesson candidate: a verifier on an untracked change directory should not accept `git diff --check` as whitespace coverage; pair it with untracked-aware checks (or predecessor-fingerprint reconstruction) and re-derive `record vN` from run.json history rather than trusting the traceability header. Evidence: `git diff --check` rc 0 inspected zero contract files, while explicit LF/trailing-whitespace checks and the v69→v70 history check caught the only label gap. Confidence: high; limits: one run, project-local versioning; does not replace reading content.
