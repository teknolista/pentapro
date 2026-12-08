# I7 behavior and oracle matrix

Status: **Accepted normative contract — implemented, verified, reviewed, archived and published on 2026-12-08 (primary `63dd8a27648c83cf14f25cdbce9cda7c69767181`).** Where an implementation convenience disagrees with a row, the row wins unless the developer accepts a recorded divergence.

## Oracle identity and recovery method

- **Contract oracle:** this change's [PRODUCT](product.md), [PROJECT](project.md) and [PRODUCTION](production.md), plus the software-factory [closure](../../../../skills/software-factory/references/closure.md), [delivery closeout](../../../../skills/software-factory/references/delivery-closeout.md), [change records](../../../../skills/software-factory/references/change-records.md) and [run records](../../../../skills/software-factory/references/run-records.md) contracts.
- **No external oracle:** approval, consolidation, archive, delivery and journal formats are new Engine-owned v1 formats. Targeted Rust and black-box tests are the evidence; no upstream comparison is fabricated.
- **Regression oracle:** accepted I1–I6 suites and Python-helper fixtures for `run.json`/`events.jsonl` v1.
- **Method:** disposable Git projects with seeded pillars, active change records, run records, plans, staged content and synthetic refs. Normalize only temporary roots, timestamps, durations and absolute paths in messages; never normalize keys, field presence, IDs, hashes, statuses or modes.

Legend: **S** supported in I7; **D** deferred/refused with an explicit diagnostic; **O** out of I7 with another owner.

## ENG mapping

| Requirement | I7 rows | Disposition |
| --- | --- | --- |
| ENG-017 approval tied to reviewed result/snapshot and explicit effects; no inferred approval; bounded delivery closeout | `APPROVAL-*`, `DELIVERY-*`, `STATUS-*` | S; Git publication remains external |
| ENG-018 loss-aware pillar consolidation, retained IDs, archive collision refusal, migration plans/backups and round-trip/recovery checks | `CONSOL-*`, `ARCHIVE-*`, `TX-*` | S |
| ENG-027/028 mutation safety, no implicit activation | `STATUS-*`, `BOUND-*` | S for I7 scope |
| I1–I6 accepted behavior/formats | `BOUND-*` | regression only |

## 1. Approval and authority

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-APPROVAL-01 | `change approve` creates an approval only from an explicit input file; no review verdict, test, task count, role return, silence or elapsed time creates one. | [I7-R1](product.md#approval-and-authority) | `i7-approval-explicit` |
| I7-APPROVAL-02 | Approval schema is strict v1 with approval/run/change IDs, decision, optional `supersedes`, authority, reviewed snapshot, effects, paths, branch/remote/ref, evidence and recorded time; a `cancellation` object is required for `cancelled` and forbidden otherwise; unknown fields fail. | [project.md](project.md#approval-record-engine-owned-v1) | `i7-approval-schema` |
| I7-APPROVAL-03 | `change approve` records `accepted` or `rejected`; `change cancel` records `cancelled` with the cancellation object. Only `accepted` permits effects; rejected/cancelled records are audit evidence. | [I7-R1](product.md#approval-and-authority), [I7-R21](product.md#status-interface-and-safety) | `i7-approval-decision` |
| I7-APPROVAL-04 | `effects` is a duplicate-free subset of `consolidate`, `archive`, `commit`, `push`; each effect is required independently. | [I7-R2](product.md#approval-and-authority) | `i7-approval-effects` |
| I7-APPROVAL-05 | `paths` are nonempty project-relative prefixes that gate consolidation targets, archive sources/targets/updates and delivery paths; outside scope fails. Absolute paths, `..`, empty segments and backslashes fail. `branch`/`remote`/`ref` are required for commit/push and validated. | [project.md](project.md#approval-record-engine-owned-v1) | `i7-approval-scope` |
| I7-APPROVAL-06 | The reviewed snapshot must equal the current source/change snapshot when the approval is recorded; a mismatch fails `snapshot_stale`. | [I7-R3](product.md#approval-and-authority) | `i7-approval-snapshot` |
| I7-APPROVAL-07 | A missing approval fails `approval_missing`; an existing approval ID with different bytes fails `approval_conflict` without overwrite. | [I7-R1](product.md#approval-and-authority) | `i7-approval-missing`, `i7-approval-conflict` |
| I7-APPROVAL-08 | A rejected/cancelled approval or an effect/path/branch/remote/ref outside scope fails `authority_denied`/`scope_denied`. | [I7-R2](product.md#approval-and-authority) | `i7-approval-denied` |
| I7-APPROVAL-09 | The approval is immutable after creation. A superseded record remains evidence but authorizes no new effect; the active record is authoritative. | [I7-R2](product.md#approval-and-authority), [I7-R3](product.md#approval-and-authority) | `i7-approval-supersede` |
| I7-APPROVAL-10 | Evidence references must be existing regular project files; they are recorded, not semantically authenticated. | [I7-R1](product.md#approval-and-authority), [I7-R4](product.md#approval-and-authority) | `i7-approval-evidence` |
| I7-APPROVAL-11 | The run and change identities must exist; the six active-change files must be present; `run.json` v1 is not modified. | [I7-R1](product.md#approval-and-authority) | `i7-approval-identity` |
| I7-APPROVAL-12 | Approval files live under `docs/agents/runs/<run>/approvals/`, are 0600 and refuse symlink/hard-link/non-regular paths and symlinked parents. | [project.md](project.md#storage-layout) | `i7-approval-file` |
| I7-APPROVAL-13 | An accepted approval must set `supersedes` to the active accepted record when one exists; if an active cancelled record exists the change identity is closed and approval fails `approval_conflict`. A cancelled record must name the prior active accepted record (if any), is terminal and cannot be superseded; a rejected record is not active. The latest active record is authoritative; a superseded record fails new operations as stale. | [I7-R2](product.md#approval-and-authority), [I7-R3](product.md#approval-and-authority) | `i7-approval-active` |
| I7-APPROVAL-14 | A cancelled approval requires `cancellation.reason`, `partial_effects`, `recovery_decision` and `resolution` (`pending|resolved`); archive with disposition `cancelled` requires `resolved`, no transaction in `staged`/`applying`/`failed`, no delivery operation in `planned`/`uncertain` and no pending required gate. | [I7-R21](product.md#status-interface-and-safety) | `i7-approval-cancellation` |

## 2. Loss-aware consolidation

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-CONSOL-01 | Consolidation requires an accepted approval with `consolidate` and the reviewed/expected snapshot. | [I7-R5](product.md#loss-aware-consolidation) | `i7-consol-approval` |
| I7-CONSOL-02 | The plan is strict v1 with plan/run/change/approval IDs; an existing plan ID with different bytes fails `plan_conflict`; an identical retry is idempotent. | [project.md](project.md#consolidation-plan-engine-owned-v1) | `i7-consol-schema`, `i7-consol-retry` |
| I7-CONSOL-03 | Targets are project-relative baseline files; staged paths are under the run closeout area; both are regular, single-link, non-symlinked and have no symlinked parent. No target is under `docs/agents/runs/`. | [project.md](project.md#consolidation-plan-engine-owned-v1) | `i7-consol-paths` |
| I7-CONSOL-04 | `operation` is `add` or `modify` only. A whole baseline file is never deleted. | [I7-R5](product.md#loss-aware-consolidation) | `i7-consol-operation` |
| I7-CONSOL-05 | `base_sha256` matches the current target (`add` has no base); `final_sha256` matches the staged bytes; a mismatch fails without write. | [I7-R5](product.md#loss-aware-consolidation) | `i7-consol-hashes` |
| I7-CONSOL-06 | `id_pattern` matches the declared `base_ids` exactly and the staged content's `final_ids` exactly; malformed/oversized patterns fail. | [project.md](project.md#link-and-id-validation) | `i7-consol-id-extract` |
| I7-CONSOL-07 | Every base ID is present in the final content or explicitly removed with a `{id, reason}` entry with a nonempty reason; removed IDs are absent; added IDs are declared; duplicates/undeclared IDs fail. | [I7-R6](product.md#loss-aware-consolidation) | `i7-consol-id-preserve`, `i7-consol-id-lost`, `i7-consol-id-duplicate` |
| I7-CONSOL-08 | Relative inline/reference links in staged content resolve from the target location under the bounded grammar; unresolved links fail. URLs, anchors, data URLs and fenced/inline code are ignored. | [project.md](project.md#link-and-id-validation) | `i7-consol-links` |
| I7-CONSOL-09 | No target appears twice; no file outside the plan changes; every declared file exists and is regular. | [I7-R5](product.md#loss-aware-consolidation) | `i7-consol-set` |
| I7-CONSOL-10 | Apply writes a journal with backups/staged copies, then applies each file via same-directory temp+fsync+rename. | [I7-R7](product.md#loss-aware-consolidation) | `i7-consol-apply` |
| I7-CONSOL-11 | After all files, final hashes/links are re-verified and the result snapshot/completion marker is recorded. | [I7-R7](product.md#loss-aware-consolidation) | `i7-consol-complete` |
| I7-CONSOL-12 | A failure leaves the transaction `uncertain`; archive/delivery are blocked; no automatic repair or retry. | [I7-R7](product.md#loss-aware-consolidation) | `i7-consol-uncertain` |
| I7-CONSOL-13 | Rollback restores pre-apply bytes and removes created files; apply→rollback reproduces the original bytes exactly. | [I7-R8](product.md#loss-aware-consolidation) | `i7-consol-rollback` |
| I7-CONSOL-14 | Structural ID/link checks do not prove semantic correctness or acceptance. | [I7-R4](product.md#approval-and-authority) | `i7-consol-limits` |

## 3. Archive

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-ARCHIVE-01 | Archive requires an accepted approval with `archive`, the expected effect-chain snapshot and a completed consolidation for `completed` (or a cancelled decision with no unresolved effects). | [I7-R9](product.md#archive) | `i7-archive-approval` |
| I7-ARCHIVE-02 | The plan is strict v1 with plan/run/change/approval IDs, explicit `YYYY-MM-DD` date, disposition and actions; an existing plan ID with different bytes conflicts. | [project.md](project.md#archive-plan-engine-owned-v1) | `i7-archive-schema` |
| I7-ARCHIVE-03 | The destination is exactly `pentapro/changes/archive/<date>_<change>/`; an existing destination or name collision fails without overwrite or suffix. | [I7-R10](product.md#archive) | `i7-archive-collision` |
| I7-ARCHIVE-04 | The active change exists; the six required files are present; every regular source file is declared; symlinks/hard links/non-regular files fail. | [I7-R10](product.md#archive) | `i7-archive-source` |
| I7-ARCHIVE-05 | Target paths are under the destination and inside the project; no escape or undeclared target. | [I7-R10](product.md#archive) | `i7-archive-target` |
| I7-ARCHIVE-06 | Source, staged and target SHA-256 values match; a mismatch fails without write. | [I7-R11](product.md#archive) | `i7-archive-hashes` |
| I7-ARCHIVE-07 | `update` entries preserve their declared IDs (same pattern and sets) and declare every changed link target. | [I7-R11](product.md#archive) | `i7-archive-update-ids` |
| I7-ARCHIVE-08 | Links in staged content resolve from the target location under the bounded grammar; the Engine does not rewrite links. | [I7-R11](product.md#archive) | `i7-archive-links` |
| I7-ARCHIVE-09 | `disposition` is `completed` or `cancelled` and matches the approval; a cancelled change is not consolidated as delivered; `resolution: resolved` plus no `staged`/`applying`/`failed` transaction, no `planned`/`uncertain` delivery operation and no pending required gate are required. | [I7-R9](product.md#archive), [I7-R21](product.md#status-interface-and-safety) | `i7-archive-disposition` |
| I7-ARCHIVE-10 | Apply creates the destination, applies updates then moves via temp+fsync+rename, verifies target hashes/links, and removes sources only after every target is complete. | [I7-R12](product.md#archive) | `i7-archive-apply` |
| I7-ARCHIVE-11 | A partial effect is `uncertain` and recoverable; rollback restores sources and removes the destination; no automatic cleanup. | [I7-R12](product.md#archive) | `i7-archive-rollback` |
| I7-ARCHIVE-12 | An archive does not prove commit, push, CI or deployment. | [I7-R16](product.md#delivery) | `i7-archive-limits` |

## 4. Delivery

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-DELIVERY-01 | `delivery plan` is read-only and requires an accepted approval, the expected effect-chain snapshot, passed required gates, complete required closeout and no blockers/uncertain operations. | [I7-R13](product.md#delivery) | `i7-delivery-plan` |
| I7-DELIVERY-02 | The plan emits effects, paths, branch, remote, ref, base revision, closeout state and findings; it runs no Git/network/model effect. | [I7-R13](product.md#delivery) | `i7-delivery-plan-output` |
| I7-DELIVERY-03 | Commit/push require their explicit effects; a path/branch/remote/ref outside scope fails. | [I7-R2](product.md#approval-and-authority), [I7-R15](product.md#delivery) | `i7-delivery-scope` |
| I7-DELIVERY-04 | `delivery record` appends canonical strict records with unique record/operation IDs to `delivery.jsonl`, including optional `remote_observation` and `ci_observation`; the file is regular/non-symlinked and append-only. | [project.md](project.md#delivery-ledger-engine-owned-v1) | `i7-delivery-record` |
| I7-DELIVERY-05 | Transitions are `planned → confirmed|failed|uncertain` and `uncertain → confirmed|failed`; terminal states are immutable; identical duplicates are idempotent; conflicts fail. | [project.md](project.md#delivery-ledger-engine-owned-v1) | `i7-delivery-transition` |
| I7-DELIVERY-06 | A confirmed commit requires a revision and observation. A confirmed push requires the commit revision plus a matching `remote_observation` (remote/ref/revision/observed_at). A confirmed CI record requires `ci_observation` with `workflow_run_id` and a revision matching the confirmed commit/push when one exists, otherwise the current effect-chain head. | [I7-R14](product.md#delivery) | `i7-delivery-revisions` |
| I7-DELIVERY-07 | `delivery verify` checks approval scope, effect chain, paths, branch/ref, commit/push revision, structured remote observation, optional CI observation and terminal status. | [I7-R15](product.md#delivery) | `i7-delivery-verify` |
| I7-DELIVERY-08 | Missing/failed/uncertain operations fail verification; a wrong revision/ref fails; a present non-success CI fails `delivery_incomplete` (exit 1); no false confirmation. | [I7-R15](product.md#delivery) | `i7-delivery-incomplete` |
| I7-DELIVERY-09 | A confirmed push without a matching `remote_observation` fails `remote_unverified` (exit 1); the Engine never queries or authenticates the remote. | [I7-R15](product.md#delivery) | `i7-delivery-remote-unverified` |
| I7-DELIVERY-10 | A local commit is not a push; an archive is not a push; a CI record is not deployment. | [I7-R16](product.md#delivery) | `i7-delivery-honesty` |
| I7-DELIVERY-11 | An uncertain effect blocks dependent effects until a later terminal record or explicit recovery; no automatic retry/confirmation. | [I7-R16](product.md#delivery) | `i7-delivery-uncertain` |
| I7-DELIVERY-12 | The Engine performs no Git mutation, network, model or host dispatch; delivery records are excluded from the fingerprint. | [I7-R19](product.md#status-interface-and-safety) | `i7-delivery-no-effects` |
| I7-DELIVERY-13 | The receipt-only Git diff classifier/lightweight CI lane is deferred (`I7-DEF-01`); I7 validates approval scope and recorded operations. | [process.md](process.md#matrix-deferrals) | `i7-delivery-defer-classifier` (D) |
| I7-DELIVERY-14 | A `ci` record is optional evidence; `success` passes, a present `failure`/`cancelled`/`skipped`/`unknown` fails `delivery_incomplete` (exit 1), and an absent CI record is not itself a failure. | [I7-R15](product.md#delivery) | `i7-delivery-ci` |

## 5. Transaction and recovery

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-TX-01 | Journal schema is strict v1 under `closeout/transactions/<tx>/journal.json`, 0600, regular and non-symlinked. | [project.md](project.md#transaction-journal-and-recovery) | `i7-tx-schema` |
| I7-TX-02 | Journal records intent, preconditions, files, backups, staged copies, hashes, status and optional result snapshot. | [project.md](project.md#transaction-journal-and-recovery) | `i7-tx-content` |
| I7-TX-03 | Mutations take the shared `.run.lock`; read-only status/reconcile do not. A held/stale lock fails and is not removed. | [I7-D-10](process.md#decisions-approved-before-implementation) | `i7-tx-lock` |
| I7-TX-04 | Status values are `staged`, `applying`, `complete`, `failed` and `rolled_back`; `closeout status` reports them. | [project.md](project.md#transaction-journal-and-recovery) | `i7-tx-status` |
| I7-TX-05 | `closeout recover` acts only on the named transaction under the same approval/expected snapshot; missing/mismatched transactions fail. | [project.md](project.md#transaction-journal-and-recovery), [I7-R7](product.md#loss-aware-consolidation) | `i7-tx-recover-scope` |
| I7-TX-06 | Rollback restores backups and removes created targets; it does not revert Git commits or source code. | [I7-R8](product.md#loss-aware-consolidation), [I7-R12](product.md#archive) | `i7-tx-rollback` |
| I7-TX-07 | Complete applies remaining staged files only if preconditions/hashes still match; otherwise it fails without force. | [project.md](project.md#transaction-journal-and-recovery) | `i7-tx-complete` |
| I7-TX-08 | Journals/backups are retained as evidence; no automatic cleanup, repair, retry or deletion. | [I7-R7](product.md#loss-aware-consolidation) | `i7-tx-retain` |
| I7-TX-09 | A crash at each journal boundary leaves an inspectable state; power-loss durability and multi-file atomicity are not claimed. | [project.md](project.md#transaction-journal-and-recovery) | `i7-tx-crash` |
| I7-TX-10 | Journals/backups are excluded from the fingerprint and never write outside the project/run directory. | [I7-R19](product.md#status-interface-and-safety) | `i7-tx-isolation` |

## 6. Status, errors and boundaries

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I7-STATUS-01 | `closeout status` exits 0 with findings; `closeout reconcile` exits 1 on findings. | [I7-R17](product.md#status-interface-and-safety) | `i7-status-exits` |
| I7-STATUS-02 | Status/reconcile are read-only, take no lock and accept a detached HEAD. | [I7-R17](product.md#status-interface-and-safety) | `i7-status-readonly` |
| I7-STATUS-03 | Errors use the native envelope on stderr with empty stdout and stable codes. | [I7-R18](product.md#status-interface-and-safety) | `i7-status-error-envelope` |
| I7-STATUS-04 | Exit classes are 0 success, 1 operational/validation/findings, 2 usage/configuration. | [I7-R18](product.md#status-interface-and-safety) | `i7-status-exits-classes` |
| I7-STATUS-05 | Human output is plain, deterministic and non-interactive; JSON has no ANSI. | [I7-R18](product.md#status-interface-and-safety) | `i7-status-human` |
| I7-BOUND-01 | I1–I6 commands and formats remain unchanged; `run.json`/`events.jsonl` v1 unaffected. | [I7-R20](product.md#status-interface-and-safety) | `i7-bound-regression` |
| I7-BOUND-02 | No network, telemetry, model, host dispatch, Git mutation, credential access or global write. | [I7-R19](product.md#status-interface-and-safety) | `i7-bound-no-effects` |
| I7-BOUND-03 | Paths stay in the project; symlink/hard-link/non-regular managed files fail with stable diagnostics. | [I7-R19](product.md#status-interface-and-safety) | `i7-bound-path-safety` |
| I7-BOUND-04 | The Engine validates structured run/approval/plan/ledger records; it does not parse free-text lifecycle headings. | [I7-D-15](process.md#decisions-approved-before-implementation) | `i7-bound-lifecycle` |
| I7-BOUND-05 | The Engine cannot authenticate a human, prove semantic quality, authenticate a remote or certify cross-platform behavior. | [I7-R4](product.md#approval-and-authority), [I7-R16](product.md#delivery) | `i7-bound-limits` |

## 7. Deferrals and limits

| ID | Disposition | Reason |
| --- | --- | --- |
| I7-DEF-01 | D | Receipt-only Git diff classifier/lightweight CI lane deferred to I8 or the existing Python helper. |
| I7-DEF-02 | D | Automatic link rewriting and full Markdown/HTML parsing deferred; bounded validation only. |
| I7-DEF-03 | D | Automatic recovery/cleanup and multi-file power-loss transactions deferred; explicit journal only. |
| I7-DEF-04 | D | Remote/CI authentication and network verification deferred to the shipping route/I9. |
| I7-DEF-05 | D | Cross-platform certification deferred to I9. |
| I7-DEF-06 | O | I8 host/setup/packaging/lessons/metrics automation; not designed here. |
| I7-DEF-07 | O | I9 complete parity, release, 1.0 and distribution; not claimed here. |
