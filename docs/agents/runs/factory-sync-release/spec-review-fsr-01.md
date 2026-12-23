# Specification review `fsr-spec-01`

- **Task:** `FSR-T1`; **Run:** `factory-sync-release` (run record v2, `CONTRACT`); **Invocation:** `fsr-spec-01`
- **Snapshot inspected:** all `cae2eff9fadcf2df4bd0d2fa327a0262ad7527170f777564faa074381e842244` at HEAD `34b223099bc63e6e439475728634553386d6926a`; `change` hash `06e5a5ef99ec1fa17cceefd1599fb8e6ae960b3df1cbfd626a4a22f1875a0947`
- **Contract hashes:** `change.md` `b633da50cfaa2692796d7aca98b1a6d62e6cd479decbd4265ab568a5c6389f2d`; `process.md` `9a622b8a5865708131717a17f6bec2b7cf8ef7a85a47eb9e9bdc1675b9814b17`; `product.md` `df323adfd7f61a6cd7620fcd5a66bf0eb5968e6a89bc6b56dc708bbb6c6aab21`; `project.md` `06309f70926433ae7f53d272a22d7dabab634d7bb4cce56938ffffed718292a3`; `production.md` `6ae32beeb34441c685fbc65a5d4a3a19b08565900addf3c97d4f01d2fbaa3711`; `proof.md` `ae4218e9e3c61c246e6435a8de5116fcd06a60d4f57e54260c14c58880d9945c`
- **Verdict:** **NOT READY** — 5 blocking findings, 6 non-blocking findings.
- **Scope:** Read-only; no files modified by the reviewer.

## Blocking findings

- **B-01 — Checkbox uniqueness and bullet syntax conflict between PRODUCT and PROJECT.** `product.md:7` required every task ID to appear once as `- [x] <id>`/`- [ ] <id>`; `project.md:7` also allowed `*`, accepted at-least-one matches, and only flagged disagreeing duplicates. Correction: adopt one normative parser/acceptance rule (leading whitespace, bullet set, `[x]`/`[X]`/`[ ]`, token extraction, duplicate behavior, unrelated task IDs) across all contract files and tests.
- **B-02 — CLI result/error/finding schema and exit semantics underspecified.** Define exact JSON `data` fields (`run_id`, `state`, `scope`, `applicable`, `change`, `tasks_checked`, `findings`), finding object shape/codes/order, values for each scope (active/archived/none/missing), human output, stdout/stderr and exit-code mapping.
- **B-03 — Change-contract resolution and fail-closed path rules undefined.** Define normalization/recognition, precedence, deduplication, archive/active/missing outcomes, multiple-change behavior, symlink/non-regular refusal, ZIP/traversal/absolute/unrelated contract handling, missing `process.md`/`change.md`, invalid UTF-8, active+archived references, and archived early-return validation.
- **B-04 — Identity/branch validation conflicts with existing helpers and historical records.** Specify strict record validation without snapshot matching, stored `run_id` equality and its error code, canonical repository-root check and code, and an explicit branch-drift policy that keeps archived historical records readable; add tests.
- **B-05 — Shipped Setup PentaPRO run-directory guide stale.** `skills/setup-pentapro/assets/runs-readme.md` and `docs/agents/runs/README.md` list `run` commands without `check-records`; update both, bump Setup PentaPRO version metadata, synchronize README/plugin metadata/`plugin-distribution.md` history/tests/proof and include the changed package in ignored-mirror refresh. (Chosen path over claiming Setup templates unchanged.)

## Non-blocking findings

- **N-01:** Separate pre-delivery checks from post-release observations in `proof.md`; require live tag/workflow/asset/public-install evidence only after acceptance in T5; add primary-commit CI (`validate.yml`/`engine.yml`) observations.
- **N-02:** Enumerate exact help/doc locations (`src/main.rs:39`, `src/run_state.rs:1559`, README tables/paragraphs, parity reference, plugin distribution history, CLI test) and remove the `AGENTS.md` ambiguity (decide unchanged versus updated and record it); make the CLI help test assert the new full command list.
- **N-03:** Resolve installer wording for the stable `v1.1.0` release; update heading/anchor, warning, pin examples, installer comment/example, and all coupled assertions together while keeping truthful limits and historical `v1.0.0-test.1`.
- **N-04:** Add or explicitly decline authored `software-factory` evaluation scenarios for `check-records` matching findings, archived/no-op and unavailable fallback; note authored scenarios are not model trials.
- **N-05:** Do not hard-code the archive date as settled; state developer-local date at actual archival (expected 2026-12-22) and require disposition `completed`, acceptance basis/scope, archive date, preserved pre-archive `change` gate and publication observations in the owning records.
- **N-06:** Avoid capability inference from `--version` (pre-release/local 1.1.0 binaries lack `check-records`); define command-availability probing from help listing and verify the new command after local refresh.

## PDSA summary

- **Plan:** Review the saved six-file contract read-only against project/factory instructions, baselines and affected code/tests/release/installer files.
- **Do/Study:** Confirmed baseline facts, release workflow/`--check-tag v1.1.0` feasibility, and identified the contract gaps above.
- **Act:** No edits. Return findings in one response; revise contract and request a focused delta `factory-spec` review before implementation.

## Limits

No implementation, full test, Cargo, network, hosted CI or live release operations were run; read-only specification review only.
