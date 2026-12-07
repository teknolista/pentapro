# I6 spec reconciliation — spec-i6-17

- Run: `engine-task-state`, record v50.
- Invocation: `spec-i6-17` (task `i6-spec-review-17`), role `factory_spec`, read-only.
- Input snapshot: `acfdb787d55e282cce403a10c6b83b3026743e04fe16a737dcea5af56a883c45`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **PASS WITH NOTES** — no blocking findings. The contract text is byte-identical to the `ae3ce291` snapshot that passed `spec-i6-16`; G-SPEC-REVIEW can pass on `acfdb787`.
- No file changes.

## Contract identity — decisive evidence

`spec-review-i6-16` pinned per-file SHA-256 prefixes. All nine recompute exactly on the current tree:

| file | now | review-16 |
| --- | --- | --- |
| change.md | `1aff4152` | `1aff4152` |
| oracle-matrix.md | `641fcc60` | `641fcc60` |
| process.md | `a5c65e7f` | `a5c65e7f` |
| production.md | `36d6b689` | `36d6b689` |
| product.md | `c6244813` | `c6244813` |
| project.md | `38a03dee` | `38a03dee` |
| proof.md | `f9be661b` | `f9be661b` |
| index.md | `c9c38545` | `c9c38545` |
| engine-roadmap.md | `6fea51b4` | `6fea51b4` |

Independent corroboration: `find -newermt "2026-12-06 22:33"` (excluding `.git/`, `target/`, `docs/agents/runs/`) returned exactly ten paths — `src/{events,plan,receipts,run_state,tdd}.rs` and `test/{events,plan,receipts,run_state,tdd}.rs`; all contract files are <= 2026-12-06 20:59:58, before the review-16 report (22:32). No requirements, decisions, authority, gate text or matrix row changed between `ae3ce291` → `150dcd48` → `acfdb787`; only human-output and scope-overlap source/test edits.

## Confirmations

1. Requirements/decisions/authority unchanged — PASS (hashes above). The human-output change is conformance recovery, not a requirement change: `product.md:74` (I6-R28) and `oracle-matrix.md:210` (I6-BOUND-05) already required plain human output.
2. I6-D-01..22 — PASS. `process.md` has exactly 22 numbered decisions; no `I6-D-23+`; no stale `D-01..21` range; approval range consistent in `change.md:3/6/10`, `process.md:17/23/46/57/66/93`, `proof.md:21`, `index.md:28/59`; D-22 carries "(developer-approved 2026-12-06)" and supersedes only the separate `test/differential_i6.py` expectation.
3. D-07 — PASS. `process.md:74` records the approved `time` preference and the selected in-tree `time_util` fallback ("`time` was not added"); `Cargo.toml` has `sha2` plus target-scoped `libc` only; no `time`/`time-core`/`time-macros` in `Cargo.lock`; `src/time_util.rs` exists.
4. Proof/production command consistency — PASS. Overlapping commands identical; `production.md:17` resolves to `proof.md#required-commands-fixed-snapshot`; `test/differential.py` exists with usage `ENGINE_BIN OPENSPEC_BIN NODE_BIN`; `differential_i6.py` appears only in negative/historical text.
5. Gate-state ownership — PASS. G-SPEC-REVIEW is "Tracked in `run.json` (authoritative)" in `process.md:56` and `proof.md:20`; `change.md:3`, `index.md:28/59`, `oracle-matrix.md:3` defer to the record. No file asserts "G-SPEC-REVIEW passed" (grep across `pentapro/`). G-DECISIONS is the only gate the contract marks Passed, matching `run.json`.
6. Matrix integrity — PASS. 181 rows, 181 unique IDs; families RUN/EVENT/RECEIPT/PLAN/EVID/TDD/ERR/BOUND/DEF/X; ENG-013–016/029 mapped S; I6-X-*/I6-DEF-* cannot collide with I6-D-*; D-22 test names exist.
7. Links/anchors — PASS. 83 internal links across nine files, 0 missing files/anchors; identical to review-16.
8. Run record — `run_state.py check` rc 0, v50, snapshot equals actual `acfdb787`, HEAD equals `base_commit`, history contiguous 1→50, contracts and gate evidence paths resolve, no passed gate off-snapshot or without evidence. `differential-i6-03` (passed, `acfdb787`, 322 PASS/0 FAIL, oracle clean) and `review-i6-05` (passed, `acfdb787`, PASS WITH NON-BLOCKING NOTES) match current snapshot; `verify-i6-11` pending with null evidence; no spec gate claims a pass on `acfdb787`. State/blockers/next_action consistent.

## Non-blocking notes

1. Stale status cells inside the contract (inherited). `process.md:47` I6-P6 Pending, `:48-50` P7-P9 Pending, `:58-60` G-IMPL/G-VERIFY/G-REVIEW Pending; `index.md:28/59` and `engine-roadmap.md:28` "final re-review / verification-review pending". G-VERIFY Pending is still truthful (`verify-i6-11` open), but I6-P6/I6-P8/G-IMPL/G-REVIEW now contradict v50 (implementation done; `review-i6-05` passed). Conservative, never a false pass. These files are inside the fingerprint, so correcting them invalidates this gate; reconcile them as reference-only labels ("tracked in `run.json`") in one edit and re-record the spec gate, or record that they remain historical at acceptance.
2. Residual implementation non-conformance to `project.md:152` (`review-i6-05` note 1): the `write_scopes` duplicate check is not normalization-aware, so one task may list both `src/x` and `src/x/` (`task plan init` rc 0). The contract requirement is clear; this is an implementation gap for `verify-i6-11` to flag or acceptance to record as a deviation. It must not be claimed as schema-conformant.
3. Gate row pairing: `spec-review-12` still carries `spec-review-i6-16.md`; there is no row for reviews 13-16 or this invocation. Record this gate as `spec-review-17` on `acfdb787` rather than reusing `12`.
4. Task ledger: `events.jsonl` references `task_id: i6-spec-review-17`, but `run.json.tasks` has no such entry yet; add it on the next save.
5. Narrative lag: `change.md:12` review history stops at review 13; `process.md` flow stops at review 11/12.
6. Inherited design-text drift (`spec-review-i6-15` note): `project.md:15-50` module tree (`run/`, `native_cli/`, `clock.rs`) vs flat `src/run_state.rs`/`src/time_util.rs`. Behaviour is governed by the matrix.
7. Inherited technical limits: differential used Node v26.14.0 vs CI Node 24; human-renderer test gaps; `receipt verify --repo` unused; deterministic receipt temp name; recursive `strict_json`; missing-`--run-id` exit class 1 vs usage 2; `task plan show` human output omits diagnostics (JSON shape per I6-PLAN-28); Linux-only assumptions.

## No file changes

Start/end fingerprint identical (`acfdb787`), HEAD unchanged, `git status --porcelain` 28 entries, `git diff --cached` empty, `git diff --check` rc 0. Evidence capture pending: this role did not write this file or update the run record; the orchestrator owns those writes.

## PDSA / lesson candidate

Plan: prove contract identity unchanged since `spec-i6-16` rather than re-auditing prose, then re-assert D-01..22/D-07/command ownership/gate ownership/links and record consistency on `acfdb787`. Do: recomputed nine pinned hashes, drift sweep, snapshot/check, full reads of change/process/proof/production and targeted product/project/oracle-matrix, link/anchor checker, ID/range greps, gate/report matrix, Cargo.toml/lock and D-22 test checks. Study: contract bytes identical, all confirmations hold, record passes truthful; residual issues are inherited status cells plus one implementation gap. Act: no edits; PASS WITH NOTES.

Lesson candidate: contract documents that embed execution status ("Pending" gate/task cells) become self-referentially unfixable once any gate passes on a snapshot that includes them — fixing them changes the fingerprint and invalidates the pass. Prevention: author status cells reference-only from the start, or reconcile them before the first implementation gate; never let acceptance depend on editing the contract. Confidence: high; limits: single run, one documentation pattern.
