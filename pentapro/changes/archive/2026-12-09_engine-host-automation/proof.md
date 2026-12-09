# PROOF — I8 verification and evidence plan

## What must be proven

I8 is proven when, on a fixed reviewed snapshot:

1. Every **S** row in [oracle-matrix.md](oracle-matrix.md) has a targeted Rust or black-box case and the Engine matches the stated behavior after only declared normalizations.
2. Host inventory is project-local and read-only: it discovers the six catalog directories, extracts only recognized metadata, preserves custom model/effort/instructions/permissions, reports instruction text as hash/length, reports capability as unverified, and never dispatches a host.
3. `host diagnose` reports missing, duplicate, invalid and shadowed conventional roles without claiming live discovery; `--strict` changes the exit class only.
4. Setup plans are strict and canonical; route/host exclusivity, create-only targets, idempotent ensure-lines, explicit README/license/instruction decisions, preserved legacy logs and manual items are enforced.
5. `setup apply` refuses a missing/stale/mismatched authorization before any write; applies only declared create/ensure-lines actions; preserves every other byte; writes a recoverable journal; and supports exact rollback or guarded complete with no automatic recovery.
6. Bundle inventory hashes every regular file, parses bounded frontmatter, inventories skills/resources/licenses, and reports duplicate/missing metadata without writing.
7. Bundle verification detects missing/extra/changed files, duplicate paths, ID/directory mismatches, missing `SKILL.md`/`LICENSE` and unsafe paths, and never replaces a file.
8. Lessons check validates headings/IDs/fields/status; candidate validation enforces PDSA attempt bounds, unknown-cause honesty and canonical deduplication; neither command writes the lessons record or claims English compliance.
9. Profile resolution shares one mandatory assurance policy across Vibe and SDD; cost/attempt limits cannot remove or weaken mandatory checks; `--strict` reports invalid policies.
10. Metrics records are strict, run-local, append-only and honest about unknown values; summaries aggregate only numeric values and never substitute zero or claim savings.
11. No I8 command performs network, telemetry, model, host dispatch, credential access, Git mutation or global/user writes.
12. I1–I7 behavior, formats and regression suites remain unchanged.
13. Independent spec review, verification and review cover the increment, followed by explicit developer result acceptance.

## Gates

| Gate | Required before | Evidence | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Independent spec-review report on this saved contract; blocking findings resolved; reviewed contract snapshot recorded | **Passed with notes** (2026-12-08; `spec-i8-01` FAIL → `spec-i8-02` PASS WITH NOTES; reports in the run directory) |
| G-DECISIONS | Implementation | Explicit developer approval of I8-D-01..15 | **Passed** (2026-12-08; approval record `decisions-i8-approval.md`; reconciled contract confirmed 2026-12-09) |
| G-IMPL | Verification | Implemented slices, tests, `fmt`/`clippy`/build results, changed path list | **Passed** (2026-12-09; SL1–SL6, 20 suites / 621 tests, build/fmt/clippy clean; changed paths in `implementation-i8.md`) |
| G-VERIFY | Result acceptance | Independent verifier report on a fixed snapshot with commands, exit codes, coverage and gaps | **Passed** (2026-12-09; `verify-i8-09` PASS on source `36bae45d…`; report `verification-i8.md`) |
| G-REVIEW | Result acceptance | Fresh independent reviewer report; blocking findings resolved | **Passed** (2026-12-09; `review-i8-03` PASS after three rounds; report `review-i8.md`) |
| G-ACCEPT | Consolidation/archive/publication | Explicit developer acceptance of the reviewed result and stated closure scope | **Passed** (2026-12-09; acceptance and scope in `decisions-i8-approval.md`) |
| G-CLOSE | I9 start | Consolidation/archive/publication receipts per accepted authority; roadmap/index updated | **Passed** (2026-12-09; published as `d4d6a097a1ea3d73fbf1c46c847106f6f9458759` to `origin/main` and remote-verified; receipts in `run.json`; roadmap/index updated) |

A gate is not passed by a plan, a review verdict, a test count or elapsed time. G-SPEC-REVIEW is not result acceptance. G-DECISIONS is not implementation authorization beyond the approved contract.

Executed-check evidence during implementation lives in the run directory (`docs/agents/runs/engine-host-automation/`) so that adding evidence does not rewrite this reviewed contract. The run record gate evidence remains authoritative for execution state.

## Executed checks (final)

| Check | Result |
| --- | --- |
| `cargo build --locked --offline` | passed |
| `cargo fmt --all --check` | rc 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | rc 0 |
| `cargo test --locked --offline` | 20 suites, 621 tests, 0 failed |
| `bash scripts/verify.sh` | rc 0 on the verified snapshot (653 Markdown, 1969 links/anchors); the reconciled tree validates at 654 Markdown, 1982 links/anchors, 26 version checks, 0 issues; 20 evaluation cases |
| `git diff --check` | rc 0 |
| Black-box journeys | host/bundle/lessons/profile/metrics plus setup plan/apply/retry/rollback in disposable Git projects pass |

The independent reports, including reproduced blocking findings and their corrections, are `verification-i8.md` and `review-i8.md`. Residual limits below remain in force.

## Planned verification

| Area | Planned check |
| --- | --- |
| Host inventory | Seed all six host directories with Markdown and TOML profiles; verify catalog order, metadata extraction, unknown/nested handling, scalar tool/permission lists, no-frontmatter bodies, instruction hash/length, permission keys, absent directories and unsafe files |
| Host diagnose | Seed missing/duplicate/shadowed roles; verify `_`/`-` and `.agent.md` normalization does not false-positive the shipped `factory_spec` templates; verify `--strict` exit and no writes |
| Setup plan | Valid plan round-trip and canonical hash; route/host exclusivity; decision/action consistency; `skip` only for `claude_md`; create-source hash; ensure-lines grammar; preserve/manual rules; unsafe paths; unknown fields |
| Setup apply | Missing/stale/mismatched authorization; first-apply `S0` check; preflight-before-write; create and ensure-lines; preserved bytes; `applying`/`failed` admission block; completed-journal retry via `S1`; conflict; journal states/`result_snapshot`; rollback exactness against per-action hashes; guarded complete; lock behavior; no writes outside scope |
| Bundle | Inventory of a synthetic bundle with `SKILL.md`/`LICENSE`/references/scripts; missing license; duplicate/unsafe paths; inventory-as-manifest round-trip including null identity metadata; missing/extra/changed drift; `--strict`; no replacement |
| Lessons | Valid/invalid entries with record-format aliases and extra fields; duplicate IDs; missing fields; record vs candidate cause enums; candidate attempts 1/2/3 and pdsa outcome/stop_reason; unknown cause stability; canonical dedupe; no writes |
| Profile | Required `profile_id`; Vibe/SDD mandatory sets; removal/downgrade attempts; invalid cost/attempt limits; `--strict`; no model selection |
| Metrics | Valid/unknown/null values; negative/non-finite; duplicate idempotency/conflict; first-append ledger creation; absent-ledger empty summary; append-only; summarize numeric-only aggregates and unknown counts; missing run |
| Traceability | Every cited PP-01/02/07/09/16/17/24 row has a partial disposition; PP-15 is explicitly deferred to I9 and not claimed |
| Boundaries | No network/host/model/Git/global effects; path escape/symlink/hard-link refusal; I1–I7 regression; JSON envelope; exit classes; no ANSI |
| Collection | `scripts/verify.sh` after documentation changes; links/anchors resolve from the new change directory |

## Evidence to record

- Contract files in this directory and the reviewed contract snapshot.
- The independent spec-review report and finding dispositions.
- Implementation changed-path list, RED/GREEN observations for behavior changes, and exact commands with exit codes.
- Independent verifier and reviewer reports, including tested scope hash and residual gaps.
- Developer result acceptance and the exact closure scope.
- Final `cargo test` suite counts, `scripts/verify.sh` output, `git diff --check` and any unavailable check with its reason.

## Residual limits (planned)

- No live host discovery, model execution, permission enforcement or isolation certification.
- No cross-platform filesystem/link certification; Linux is the exercised runtime.
- No legal license interpretation; bundle verification is byte/hash and presence evidence.
- No automatic lesson adoption, English-prose proof or semantic quality proof.
- No automatic metrics collection or provider price/savings inference.
- No multi-file power-loss durability; the setup journal is explicit, recoverable evidence.
- The receipt-only Git diff classifier remains deferred; no I8 claim covers it.
