# I6 verification — verify-i6-14 (wording standardization)

- Run: `engine-task-state`, invocation `verify-i6-14`.
- Tested snapshot: `802f31f255a36b2902ab5fbb3c0b877e55c363c9d302e46945e8305b87ec236f`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NON-BLOCKING NOTES** — no blocking findings.
- Rebuilt binary SHA-256 `1afcb9e3…f78b`, identical to `75e93bc6`/`a2ab56fa`.
- Read-only: no repository writes. Effects under `/tmp/opencode/verify-i6-14`.

## Wording results

Common term `duplicate write scopes after normalization` is present and semantically identical on all four surfaces; `normalized-duplicate`/`duplicate-normalized` variants are gone from contract files.

| Surface | Phrase | Accurate to project.md:152? |
| --- | --- | --- |
| `oracle-matrix.md:137` I6-PLAN-07 | "a task's list has no duplicate write scopes after normalization (`src/x` + `src/x/` fails)" | Yes |
| `proof.md:10` item 4 | "duplicate write scopes after normalization within a task's list (`src/x` + `src/x/`)" | Yes |
| `proof.md:49` `i6-plan-*` | "duplicate write scopes after normalization within a task" | Yes |
| `product.md:43` I6-R9 | "duplicate write scopes after normalization within a task's list" | Yes |

`project.md:152` still owns the rule ("duplicate-free list of normalized project-relative POSIX prefixes"). No new requirement/error code/contradiction; cross-task overlap stays an eligibility diagnostic; intra-task duplicates remain invalid. `src/plan.rs:234` `normalized_scope` strips one trailing `/`; `seen_scopes` at `:134` rejects as `plan_invalid`/`Duplicate write scope`; `src/x//` remains a grammar error. Text matches implementation. No trailing whitespace/CRLF; `project.md#plan-v1` resolves.

## Record labels

- `traceability-i6-01.md`: "record v59 (resulting snapshot first recorded at v60; later versions are evidence-only)" — matches history (75e93bc6 = v54-59; a2ab56fa first at v60).
- `verification-i6-13.md` note 1: same clarification; tested-snapshot header unchanged.
- `traceability-i6-02.md`: header clarified to record v65/resulting v66 after this verification; both snapshots listed.

## Code/test unchanged evidence

- Source aggregate (`find src test -name '*.rs' | sort | xargs sha256sum | sha256sum`) = `f719bc4b…e24ed6`, identical to verification-i6-13 on a2ab56fa.
- Rebuilt Engine `/tmp/opencode/verify-i6-14/target/debug/pentapro`: SHA-256 `1afcb9e31228b52116856419a64185c92deccc0d3bbcf54935df4282f8ebf78b`, 72,126,800 bytes — identical to prior snapshots.
- Drift sweep: everything newer than 09:31 local is docs/records only; newest src/test = `src/plan.rs` 08:57 / `test/plan.rs` 08:56; Cargo files 12-06. No source/test/dependency drift.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --offline --all-targets -- -D warnings` | rc 0 |
| `cargo build --offline` | rc 0; binary `1afcb9e3…f78b` |
| `cargo test --offline` | rc 0; 17 suites, 550 passed, 0 failed |
| `cargo test --locked --offline` | rc 0; 550 passed, 0 failed |
| `bash scripts/verify.sh` | rc 0; 575 MD / 1674 links / 26 versions / 0 issues; 52 inventory; 20 eval; Python 182 (1 pre-existing skip), 14, 26, 15; Node 27/27 and 4/4 |
| `run_state.py check` | rc 0; v66; snapshot `802f31f2`, HEAD `77958ec2` |
| Duplicate/overlap CLI probe (fresh git repos) | 21/21 assertions pass |

Duplicate detail: init rejects `["src/x","src/x/"]`, reverse and exact duplicates → rc 1 `plan_invalid`/`Duplicate write scope`, no plan; `src/x//` → `plan_invalid`/`Invalid write scope`; `["src/x","src/y"]` accepted; cross-task identical scopes accepted at init, `task next --all` → rc 1 `scope_overlap`.

## Differential

`differential-i6-06` completed after this verifier's run: PASS, 322 PASS/0 FAIL, oracle `f1cd852f` clean, Engine binary `1afcb9e3` identical to the rebuilt binary here. The differential gate on `802f31f2` is satisfied by that separate report.

## Non-blocking notes

1. `traceability-i6-02.md` header lacked "resulting snapshot first recorded at v66"; corrected after this verification.
2. Qualifier variance is cosmetic (matrix negates; proof family "within a task"; item 4/product "within a task's list"); invariant term uniform and non-contradictory.
3. `verification-i6-13.md` table still quotes pre-standardization variants as historical evidence pinned to a2ab56fa; not a contract surface.
4. `git diff --check` cannot inspect untracked contract docs; untracked-aware whitespace/CRLF/link checks passed.
5. `verify.sh` Markdown count rose 569→575 from new records (expected).
6. Inherited limits: single Linux snapshot; Node v26.14.0 vs CI Node 24; no adversarial filesystem-race or macOS/Windows certification.

## Tested snapshot and no-change confirmation

Tested/resulting snapshot `802f31f2`, HEAD `77958ec2`, engine `1afcb9e3`. Snapshot identical before/after; `git status --porcelain` unchanged at 28 entries; `git diff --cached` empty; `run_state.py check` snapshot equals the record. No repository/test/index/record change by this role; only `/tmp/opencode/verify-i6-14` written.

## PDSA / lesson candidate

Plan: bound re-verification of a docs-only wording edit by proving code/test/binary byte identity from the prior snapshot, then check the four surfaces against `project.md:152`, record labels against history, and re-exercise duplicate rejection. Do: fmt/clippy/build/two tests/verify.sh/run_state check, source aggregate, binary hash, drift sweep, 21-assertion CLI probe. Study: all gates green; aggregate and binary match previously verified engine; labels corrected; differential-i6-06 completed after the run with identical binary. Act: PASS with notes, no edits.

Lesson candidate: a wording-only traceability edit still changes the run fingerprint and forces fresh gates, but a verifier can bound cost by matching the rebuilt binary hash and a reproducible source aggregate against the prior snapshot rather than rerunning the differential. Evidence: `1afcb9e3…f78b` and aggregate `f719bc4b…` equal across 75e93bc6/a2ab56fa/802f31f; newest src/test 08:57. Confidence: high; limits: hash equality assumes identical toolchain/profile/flags and covers the bin artifact, not oracle execution on the current snapshot.
