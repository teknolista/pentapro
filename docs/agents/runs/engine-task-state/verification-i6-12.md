# I6 verification — verify-i6-12 (final normalized duplicates)

- Run: `engine-task-state`, invocation `verify-i6-12`.
- Tested snapshot: `75e93bc69e8a7012cfcd3af177a0b0212c644d2e6caeebe20cdb01692650b4da`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS** — no blocking findings.
- Rebuilt binary SHA-256 `1afcb9e3…f78b`, identical to the `differential-i6-04` engine.
- Read-only: no repository writes. Effects under `/tmp/opencode/verify-i6-12`.

## Duplicate / overlap / human results

- `plan init` rejects `["src/x","src/x/"]` and `["src/x/","src/x"]` → rc 1 `plan_invalid`, `Duplicate write scope`; no `plan.json`, no `.run.lock`, empty stdout.
- `plan update` rejects both orders → rc 1 `plan_invalid`; plan stays version 1, task count 1, no lock.
- Accepted: `["src/x","src/y"]`, `["src/shared/","src/sharedness/"]`, lone `["src/x/"]`, single `["src/x"]`; update control reaches version 2/2 tasks. Exact duplicates still rejected; `src/x//` invalid by grammar.
- Root cause fixed at `src/plan.rs:134` (`seen_scopes.insert(normalized_scope(scope).to_owned())`), shared `validate_plan`; init validates before lock/write, update inside `mutate` before version bump/write.
- Cross-task overlap legal at creation; `task next --all` → rc 1 `scope_overlap`, `conflicts: [["a","b"]]`, `tasks: []`; running transition → rc 1 `task_scope_overlap`, version unchanged; non-overlap → rc 0 `task`. Overlap harness 124/124.
- Human output plain text, no ANSI; duplicate error on stderr with empty stdout; overlap message intact. Human 92/92; JSON/exit parity vs pre-fix binary 69/69.
- Red-state check in an isolated copy: reverting only the one-line fix → plan suite 18 passed / 2 failed, exactly the two new tests; fixed suite 20/20.

## B1-B23 and named deviations

Harnesses: probe-1 67/0, probe-2 98/0, probe-3 58/0, B7-B10 28/0, B15 11/0, overlap 124/0, human 92/0, parity 69/0.

B1-B23 all PASS, including B14 Python parity, B15 TDD gate, B16/B17/B23 path safety, B20 no panic, B21/B22 exit classes. Named deviations all PASS: full envelopes, `plan_version: 0`, `interruption_signal` type, unknown flags rc 2, later-null usage retention, no-op shape/version, no `all_green`, malformed-plan reconcile.

## SL1-SL6

| Slice | Evidence | Result |
| --- | --- | --- |
| SL1 | run_state 16 tests; B4/B12/B14; probe-1 67/67 | PASS |
| SL2 | events 8 tests; B20; later-null summary | PASS |
| SL3 | receipts 13 tests; B11/B14/B21/B22; child suppression | PASS |
| SL4 | plan 20 tests (18+2 new); B1/B3/B5/B6/B8/B10/B16-B18/B23; overlap 124/124 | PASS |
| SL5 | tdd 8 tests; B15/B19/B20/B23 | PASS |
| SL6 | fmt, clippy, 550 tests x2, `verify.sh`; `differential-i6-04` 322 PASS/0 FAIL | PASS with limits |

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --offline` | rc 0; 17 suites, 550 passed, 0 failed |
| `cargo test --locked --offline` | rc 0; 550 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 565 MD files/1674 links/26 versions/0 issues; 20 eval cases; 182 Python tests (1 pre-existing skip); Node suites pass; `git diff --check` rc 0 |
| `run_state.py check` | rc 0; v56; snapshot `75e93bc6`, HEAD `77958ec2` |
| Differential (`differential-i6-04`) | inherited; identity/log re-verified: 322 PASS/0 FAIL/24 NORMALIZE, oracle `f1cd852f` clean, engine `1afcb9e3` = rebuilt binary |

Environment: Linux 6.8.0-155 x86_64; rustc/cargo 1.100.1; Python 3.12.6; Node v26.14.0; Git 2.56.1.

## Non-blocking notes

1. Contract traceability: duplicate-after-normalization is at `project.md:152` but not enumerated in `oracle-matrix.md` I6-PLAN-07, `proof.md` or product R9; spec-i6-18 treats this as a non-blocking documentation improvement for the next revision.
2. Inherited coverage gap: overlap regression covers slash/slash and plain/plain only, not asymmetric spellings or `conflicts` content; probes cover all.
3. Inherited wording/coverage: `receipt exec` human text says "child exit 124/127" for timeout/spawn failure; human error-path/`print_next` non-`task` branch coverage and receipt wording notes remain open.
4. Minor test strength: update distinct-scope control asserts success only, not version 2; probes confirmed version 2/2 tasks.
5. Limits: single Linux snapshot; no adversarial filesystem-race or macOS/Windows certification; differential Node v26 vs CI Node 24; dist provenance/runtime dependencies not authenticated; I4 filesystem-root guard unit-tested only.

## Tested snapshot and no-change confirmation

Tested/resulting snapshot `75e93bc6`, HEAD `77958ec2`, binary `1afcb9e3` (matches differential engine). `git status --porcelain` same 28 entries; `git diff --cached` empty; `git diff --check` rc 0; fingerprint/HEAD identical before/after. No repository file/test/index/record/event written; all effects under `/tmp/opencode/verify-i6-12`.

## PDSA / lesson candidate

Plan: independently re-verify the normalized-duplicate fix (init/update, both orders, side effects, accepts, cross-task overlap, guard, human output) and re-run B1-B23/named deviations/SL1-SL6 against the current binary, reusing pinned differential evidence. Do: inspected validator/tests/contract/records; ran fmt/clippy/2×550 tests/verify.sh/run-state check; 57 black-box assertions, 547 harness assertions, isolated red-copy experiment. Study: all assigned criteria pass; red copy fails exactly the two new tests; differential binary hash matches. Act: no edits; PASS with non-blocking notes.

Lesson candidate: when a contract says "duplicate-free after normalization", enforce it with the same normalizer used by grammar/overlap and prove test effectiveness in an out-of-repo copy by reverting only the one-line fix — expect exactly the new tests to fail and all pre-existing tests to pass. Evidence: red copy 18/2 (the two new tests), fixed 20/20, rebuilt binary equals differential engine hash. Confidence: high; limits: synthetic CLI probes on Unix, no adversarial filesystem/race testing.
