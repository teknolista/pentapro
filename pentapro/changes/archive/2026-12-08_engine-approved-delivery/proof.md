# PROOF — I7 verification and evidence plan

## What must be proven

I7 is proven when, on a fixed reviewed snapshot:

1. Every **S** row in [oracle-matrix.md](oracle-matrix.md) has a targeted Rust or black-box case and the Engine matches the stated behavior after only declared normalizations.
2. Approval is explicit and snapshot-bound: no review verdict, test, role result, silence or elapsed time creates approval; missing/rejected/out-of-scope authority fails; a changed source or contract invalidates the effect chain; a superseded approval is inactive.
3. Consolidation is loss-aware: base hashes and declared ID sets match, every base ID is preserved or explicitly removed with a reason, added IDs are declared, duplicates/undeclared IDs fail, links resolve, apply is journaled, and rollback reproduces the pre-apply bytes.
4. Archive refuses collisions, uses the explicit local date, moves all declared change files, applies declared incoming-link updates, verifies target hashes/links, removes sources only after every target is complete, and supports exact rollback.
5. Delivery is plan/record/verify only: no Git/network execution, commit/push scope is enforced, revisions/refs and structured remote/CI observations are consistent, missing/uncertain evidence fails and non-success CI fails `delivery_incomplete` (exit 1), and a remote is never assumed verified.
6. Uncertain transaction/delivery effects block dependents and are recovered only by the exact transaction/journal action under the same approval; no automatic retry, repair or deletion occurs.
7. Cancellation is recorded with reason, partial effects, recovery and disposition; abandoned intent is never consolidated as delivered; unresolved transaction/delivery/gate effects block archival.
8. I1–I6 behavior and formats remain unchanged: `run.json`/`events.jsonl` v1, run/plan/events/receipts/TDD commands, no network/Git mutation and no path escape.
9. An independent spec review, verification and review, followed by explicit developer acceptance, cover the increment.

## Gates

| Gate | Required before | Evidence | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Five-pillar contract and matrix complete; ENG-017/018 mapped; findings resolved; reviewed contract snapshot | **Passed** |
| G-DECISIONS | Dependent implementation | Explicit developer approval of I7-D-01..17 and any dependency change | **Passed** |
| G-IMPL | Verification/review | SL1–SL5 implemented with real RED/GREEN where behavioral; tests and fixtures; no unapproved dependency | **Passed** |
| G-VERIFY | Developer acceptance | `factory_verifier` report on the fixed snapshot with commands/results/limits | **Passed** (2026-12-08) |
| G-REVIEW | Developer acceptance | Fresh `factory_reviewer` on the same snapshot; blocking findings resolved | **Passed** (2026-12-08) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed** (2026-12-08) |
| G-CLOSE | I8 start | Archive/publication receipts per authority; roadmap/index updated | **Passed** (2026-12-08) |

A gate cannot pass on a snapshot other than the current source/effect-chain snapshot. Spec review is not result acceptance; passing tests are not approval.

G-IMPL deviation (2026-12-08): behavioural tests were authored with the implementation and no RED-first capture was preserved. The gap is recorded in [implementation evidence](../../../../docs/agents/runs/engine-approved-delivery/implementation-i7.md) and accepted by the developer with the result review; negative journeys and exact round trips remain exercised. The independent review later found a fail-open in `delivery plan` and three secondary defects; all were corrected with regression tests before the verification gate.

## Oracle identity and recovery method

- **Contract oracle:** this change's [PRODUCT](product.md), [PROJECT](project.md), [PRODUCTION](production.md) and [behavior/oracle matrix](oracle-matrix.md), plus the software-factory [closure](../../../../skills/software-factory/references/closure.md), [delivery closeout](../../../../skills/software-factory/references/delivery-closeout.md), [change records](../../../../skills/software-factory/references/change-records.md) and [run records](../../../../skills/software-factory/references/run-records.md) contracts.
- **No external oracle:** approval, consolidation, archive, delivery and journal formats are Engine-owned v1 formats with no prior implementation. Targeted Rust unit/integration tests and black-box CLI tests are the evidence; do not fabricate an upstream comparison.
- **Differential method for existing surfaces:** I1–I6 regression uses the existing Python-helper fixtures and Rust suites. I7 does not change `run.json`/`events.jsonl` v1.
- **Fixtures:** disposable Git projects with seeded pillars, active change records, run records, plans, staged content and synthetic remotes/refs. Normalize only temporary absolute roots, timestamps, durations and absolute paths embedded in messages. Never normalize JSON keys, field presence, IDs, hashes, exit classes, operation statuses or file modes.
- The Engine never needs the network. Tests isolate `HOME`/XDG, `LC_ALL=C`, `TZ=UTC` and temporary Git identity.

## Test layers

### A. Pure unit tests

- Approval schema, effect/path/ref validation, decision semantics, duplicate/superseded IDs.
- Effect-chain snapshot comparison and stale detection.
- Consolidation ID-set extraction/comparison, duplicate/lost/undeclared detection, bounded link grammar.
- Archive destination/date/collision/index rules and action validation.
- Delivery ledger transitions, idempotency/conflict, revision/ref consistency.
- Journal schema/status transitions and recovery preconditions.

### B. Filesystem integration tests

- Approval write/read/immutability and run-lock exclusion.
- Consolidation apply with backups, exact rollback and round-trip byte comparison.
- Archive move/update, incoming-link resolution, collision refusal, rollback and source preservation.
- Delivery append/idempotency and verify with synthetic commit/push/CI records.
- Symlink/hard-link/non-regular/path-escape refusals; missing/extra files; stale/duplicate IDs.
- Journal interruption at each boundary (before/after journal, backup, first file, partial files, completion marker).

### C. Black-box CLI tests

- Execute the compiled binary in disposable projects; assert exit, stdout/stderr, JSON envelope, human output and persistent tree.
- `--json` before/after subcommands; missing/invalid arguments; unsupported commands.
- Full journey: approve → consolidate → archive → delivery plan → record commit/push → verify.
- Denied authority, stale snapshot, collision, uncertain effect and cancellation journeys.

### D. Negative and security cases

- Rejected/cancelled approval, missing approval, effect/path/ref outside scope.
- Base/staged/target hash mismatch; lost/duplicate/undeclared ID; removed ID without reason; unresolved link.
- Archive destination exists; date mismatch; undeclared source; source/target escape; symlink/hard link.
- Delivery record conflict, terminal change, commit without push, wrong revision/ref, missing observation, `remote_unverified`.
- Journal tamper/corruption; recover wrong transaction; recover without approval; journal symlink/hard link.
- No network/Git mutation; no process spawn; no global write.

### E. Regression

- `cargo test --locked --offline`, clippy and fmt.
- I1–I6 suites: run, plan, events, receipts, TDD, compat and CLI.
- `bash scripts/verify.sh` and `git diff --check`.
- No protected test weakened; no existing fixture changed except additive I7 fixtures.

## Required commands (fixed snapshot)

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --offline --test closeout --test delivery
bash scripts/verify.sh
git diff --check
```

Report the exact commands, environment, snapshot and results. A check that could not run is reported as blocked with the reason, not as passed.

## Acceptance scenarios

- **SC01 Explicit approval.** Accepted approval authorizes only declared effects; rejected and accepted use `approve`, cancelled uses `cancel` with its required metadata; missing/rejected/cancelled/superseded/out-of-scope fails; review/tests/role/silence never create approval.
- **SC02 Stale snapshot.** Source/contract change after approval invalidates consolidation/archive/delivery; status reports it; a new approval restores the chain.
- **SC03 Loss-aware consolidation.** Affected pillars update, existing IDs survive, added IDs are declared, lost/duplicate/undeclared IDs fail; rollback is byte-identical.
- **SC04 Archive.** Dated move succeeds, incoming links resolve, existing destination is refused, source removal follows target verification; rollback restores.
- **SC05 Delivery evidence.** Plan requires approval/gates/closeout; commit/push records are consistent; a confirmed push needs a matching `remote_observation`; a present non-success CI fails `delivery_incomplete` (exit 1); missing/wrong/uncertain evidence fails; no Git/network effect.
- **SC06 Denied authority.** Consolidation-only approval cannot archive/commit/push; wrong path/branch/remote/ref denied.
- **SC07 Uncertain effect.** Simulated/unknown effect stays uncertain, blocks dependents and needs explicit reconciliation; no auto-retry.
- **SC08 Cancellation.** Cancelled change is not delivered; the cancellation object records reason, partial effects, recovery decision and resolution; only `resolved` with no unresolved transaction/delivery/gate archives as cancelled.
- **SC09 Recovery.** Crash at each boundary leaves an exact journal; status reports it; rollback/complete only that transaction; no auto-repair.
- **SC10 Regression/safety.** I1–I6 behavior and v1 formats unchanged; no network/Git mutation; path safety; plain/JSON channels intact.

## Limits and non-claims

- Structural and recorded evidence does not prove semantic correctness, human identity, review independence, remote truth or CI authentication.
- Consolidation/archive are per-file atomic with journaled recovery; multi-file atomicity, power-loss durability and adversarial path replacement are not claimed.
- Link/ID extraction is a bounded structural subset; exotic Markdown/HTML and automatic link rewriting are out of I7.
- Delivery records external observations; the Engine never queries a remote or performs Git publication.
- Linux is the exercised runtime; macOS/Windows behavior is modeled only.
- The receipt-only Git diff classifier and I8/I9 automation remain deferred.
