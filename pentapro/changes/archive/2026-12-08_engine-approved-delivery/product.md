# PRODUCT — I7 approval-bound, loss-aware closeout

## Intent

I7 makes closing an accepted change deterministic and honest. The Engine records an explicit approval tied to the reviewed snapshot, applies a loss-aware consolidation to the maintained pillars, archives the change without collisions and with resolved links, and records authorized delivery evidence. It never infers approval, never rewrites semantic meaning, never runs Git or network effects, and never hides an uncertain effect.

The increment delivers five observable outcomes:

1. **Explicit, snapshot-bound approval.** A developer decision is recorded as an immutable approval artifact with its authority, accepted snapshot, effects, paths and refs. Review verdicts, passing tests, role returns, silence and elapsed time never create approval.
2. **Loss-aware consolidation.** A staged-file plan preserves every existing stable ID unless an explicit removal is recorded, rejects duplicate or undeclared IDs, applies per-file with backups and a journal, and records the resulting snapshot.
3. **Collision-safe archive.** A dated archive plan moves the change, updates declared incoming links and verifies links from the destination. It refuses an existing destination, does not invent a suffix and never overwrites.
4. **Delivery planning and evidence.** The Engine derives the authorized delivery plan, records observed external commit/push/CI results and verifies scope, revision and ref consistency. It does not execute Git publication or authenticate a remote.
5. **Denied authority, stale snapshot and uncertain effects.** Missing, rejected or out-of-scope authority fails closed. A changed snapshot invalidates the effect chain. An unconfirmed external effect blocks dependents until explicitly reconciled.

The product goal is **ENG-017** and **ENG-018**, not the full I8/I9 automation programme.

## Users and journeys

- **Orchestrator after developer acceptance.** Records the explicit decision with its authority, reviewed snapshot, authorized effects and scope; no approval is inferred from a review report.
- **Consolidator.** Prepares staged final content for affected baseline files plus a consolidation plan that declares IDs and hashes; reviews the Engine report and recovers if the transaction is interrupted.
- **Archivist.** Prepares link-corrected staged content plus an archive plan that includes incoming-link updates; verifies the dated destination and resolved links.
- **Shipper/orchestrator.** Uses `delivery plan`, delegates the actual Git work to the authorized shipping route, then records the observed commit/push/CI evidence; the Engine validates the record.
- **Auditor.** Uses `closeout status`/`reconcile` to inspect approval, staleness, gates, transaction and delivery state without mutation.
- **Recovery owner.** Uses `closeout recover` on the exact transaction after an interruption; no automatic repair or untracked retry.

## In-scope contract

The normative behavior table is [oracle-matrix.md](oracle-matrix.md). These requirements bind the increment.

### Approval and authority

- **I7-R1** `change approve --run-id ID --input PATH` validates and stores an immutable approval record under `docs/agents/runs/<run-id>/approvals/<approval-id>.json`. The record contains schema 1, approval/run/change IDs, decision (`accepted` or `rejected`), optional `supersedes` approval ID, authority reference, accepted reviewed snapshot `{fingerprint, head}`, authorized effects (subset of `consolidate`, `archive`, `commit`, `push`), authorized project-relative paths, branch, remote, full ref, evidence references and recorded time. `change cancel` is the only path that records `decision: cancelled`, with a required `cancellation` object. `run.json` v1 is unchanged. The Engine derives no approval from a review verdict, test, task count, role result, silence or elapsed time.
- **I7-R2** A missing approval fails `approval_missing`. A rejected/cancelled approval, or an effect/path/branch/remote/ref outside its scope, fails `authority_denied`. Each effect requires its explicit grant: `consolidate`, `archive`, `commit` and `push` are independent. An approval is authoritative only while active: a later accepted record may name it in `supersedes`, making the earlier record inactive without editing it. An accepted approval must set `supersedes` to the active accepted record when one exists; if an active `cancelled` record exists the change identity is closed and the new approval fails `approval_conflict`. A `cancelled` record must name the prior active accepted record (if any) in `supersedes`, is terminal, and cannot itself be superseded; a `rejected` record is audit evidence and is not active. Operations must reference the active approval; a superseded or otherwise non-active approval fails `approval_stale`.
- **I7-R3** Approval is bound to the reviewed snapshot. The current source/change snapshot must equal the expected pre-effect snapshot: the reviewed snapshot before consolidation, the recorded consolidation result before archive, and the last approved effect result before delivery. Any other source, contract or baseline change fails `approval_stale` or `snapshot_stale`; the Engine never re-stamps an approval. An accepted approval for the same change must set `supersedes` when an active accepted record exists, so the latest record is unambiguous; an active cancelled record instead closes the change identity. The superseded record remains immutable evidence but authorizes no new effect.
- **I7-R4** An approval does not authenticate a human identity, a review's semantic quality or a remote observation. It records the authority reference supplied by the caller; the residual trust remains with the developer, reviewer and shipping route.

### Loss-aware consolidation

- **I7-R5** `change consolidate --run-id ID --input PATH` accepts a v1 consolidation plan with plan/run/change/approval IDs and files. Each file declares target, operation (`add` or `modify`), base and final SHA-256, staged path, an ID pattern and the base, final and removed ID sets; `removed_ids` entries are `{id, reason}` objects with a nonempty reason. The Engine refuses an unknown/missing file, path escape, symlink, hard link or non-regular target/staged file, base-hash mismatch, staged-hash mismatch, duplicate target, duplicate ID, lost or undeclared ID, removal without a reason, or an unresolved relative link.
- **I7-R6** Every base stable ID matching the declared pattern must appear in the final content or be explicitly listed as removed with a reason and approval scope. Every added ID must be declared; no ID may be duplicated. Unrelated content and files are preserved; a baseline file is never deleted as a whole. This is structural loss-awareness, not semantic correctness.
- **I7-R7** Consolidation applies per file through a same-directory temporary, fsync and rename, after backing up the pre-apply bytes in a journal. After all files, the Engine verifies final hashes and links, writes a completion marker and records the resulting snapshot. A failure leaves the transaction `uncertain`, blocks archive/delivery and requires explicit recovery; there is no automatic repair.
- **I7-R8** A retry with the same plan ID resumes or rejects the existing transaction idempotently; a different plan or target set conflicts. A rollback restores the pre-apply bytes and removes created files; an apply-then-rollback round trip must reproduce the original bytes exactly.

### Archive

- **I7-R9** `change archive --run-id ID --input PATH` accepts a v1 archive plan with plan/run/change/approval IDs, explicit local date (`YYYY-MM-DD`), disposition (`completed` or `cancelled`) and file actions. It requires the corresponding approval effect, a completed consolidation for a completed disposition, and no blockers or uncertain operations. A cancelled change is never consolidated as delivered; unresolved partial effects block its archive.
- **I7-R10** The destination is exactly `pentapro/changes/archive/<date>_<change>/`. The Engine refuses an existing destination, a name collision, a different date, path escape, symlink, hard link, non-regular source/staged/target, an undeclared source file or a missing required change file. It never overwrites or invents a numeric suffix.
- **I7-R11** The archive plan includes `move` entries for the change files and `update` entries for declared incoming-link files. Source/staged/target hashes are verified. The Engine validates that relative inline and reference links in staged content resolve from the destination (bounded Markdown subset; URLs, anchors and fenced code are excluded). It does not rewrite links itself; the caller supplies the link-corrected staged content.
- **I7-R12** Archive applies in one journal: updates and moves are written by temp+fsync+rename, target hashes and links are verified, and source files are removed only after every target is complete. A partial effect is `uncertain` and recoverable; rollback restores the source and removes the destination; no automatic cleanup. An archive does not prove a commit or push.

### Delivery

- **I7-R13** `delivery plan --run-id ID` is read-only. It emits the authorized effects, paths, branch, remote, ref, approved snapshot, closeout state and findings. It requires an accepted approval, the expected effect-chain snapshot, passed required gates, complete consolidation/archive as required, and no blockers or uncertain operations. It never runs Git, network or a model.
- **I7-R14** `delivery record --run-id ID --input PATH` appends canonical records to `docs/agents/runs/<run-id>/delivery.jsonl` with schema 1, record/operation IDs, kind (`commit`, `push` or `ci`), status (`planned`, `confirmed`, `failed` or `uncertain`), expected revision, optional `remote_observation` (`remote`, `ref`, `revision`, `observed_at`) and optional `ci_observation` (`workflow`, `workflow_run_id`, `conclusion`, `revision`), free-text observation and recorded time. Identical duplicates are idempotent; conflicting terminal records fail. A confirmed commit requires a revision and observation. A confirmed push requires the same revision as the confirmed commit and a `remote_observation` whose `remote`/`ref` match the approval and whose `revision` matches the push. A confirmed CI record requires `ci_observation` with a defined conclusion; its `revision` must equal the confirmed commit/push revision when one exists, otherwise the current effect-chain head.
- **I7-R15** `delivery verify --run-id ID` validates the approval scope, effect chain, paths, branch/ref, commit revision, push revision, structured remote observation, optional CI observation and terminal statuses. It fails on a missing/uncertain operation, an out-of-scope path or ref, or a revision mismatch. It fails `remote_unverified` (exit 1) when a confirmed push lacks a matching `remote_observation`; it does not query or authenticate the remote. A present CI record whose conclusion is not `success` fails `delivery_incomplete` (exit 1); an absent CI record is not itself a failure.
- **I7-R16** A local commit is not a push; an archive is not a push; a receipt or CI record is not proof of deployment. An unconfirmed effect is `uncertain` and blocks dependent effects until a later terminal record or explicit recovery. The Engine never retries, confirms or deletes an uncertain effect automatically.

### Status, interface and safety

- **I7-R17** `closeout status --run-id ID` reports approval, staleness, gates, consolidation/archive transaction state, delivery operations and uncertain effects; it exits 0 with findings. `closeout reconcile --run-id ID` exits 1 on findings. Both are read-only, take no shared lock and accept a detached HEAD.
- **I7-R18** All I7 commands use the native I1 envelope, plain non-interactive human output and exit 0 success, 1 operational/validation/findings, 2 usage/configuration. Errors use stable codes and the JSON error envelope on stderr with empty stdout.
- **I7-R19** I7 performs no network, telemetry, model call, host dispatch, Git commit/push/merge/release/deploy, credential access or global write. Only read-only local Git identity probes are allowed. Paths stay inside the project; managed files are regular, single-link and non-symlinked. Run-directory records are excluded from the source fingerprint.
- **I7-R20** Accepted I1–I6 behavior and formats remain unchanged. `run.json` and `events.jsonl` stay v1; I7 adds only Engine-owned closeout records. The receipt-only Git diff classifier, lightweight CI lane and I8/I9 automation are deferred.
- **I7-R21** `change cancel --run-id ID --input PATH` records an immutable approval with `decision: cancelled`, no effects, and a required `cancellation` object: `reason` (nonempty text), `partial_effects` (list of nonempty strings, possibly empty), `recovery_decision` (nonempty text) and `resolution` (`pending` or `resolved`). It never consolidates abandoned intent as delivered behavior or automatically rolls back source or Git. A cancelled change may be archived with disposition `cancelled` only when `resolution: resolved` and the Engine independently finds no unresolved effect: no transaction in `staged`/`applying`/`failed`, no delivery operation in `planned`/`uncertain`, and no pending required gate. `pending` or any unresolved effect blocks archival.

## Out of scope

- I8 host capability discovery, setup/package automation, skill/agent manifests, lesson adoption, profile diagnostics and metrics.
- I9 complete OpenSpec parity, cross-platform certification, release packaging, performance measurement and 1.0.
- Actual Git mutation (commit, push, PR, merge, release, deploy), network queries, CI authentication and remote truth.
- Semantic evaluation of Markdown prose, automatic link rewriting, arbitrary Markdown/HTML parsing and automatic source rollback.
- OpenSpec migration, schema CRUD, background services, databases, telemetry and model calls.
- Rewriting or migrating existing run/event records; making Rust and Python writers operate the same run concurrently.

## Acceptance scenarios

- **SC01 Explicit approval.** An accepted approval with the reviewed snapshot authorizes only its declared effects. Missing, rejected, cancelled or out-of-scope authority fails; a review verdict, tests, role return or silence alone never satisfies approval.
- **SC02 Stale snapshot.** After approval, a source or contract change makes consolidation/archive/delivery fail stale and status reports it; a new approval restores a valid effect chain.
- **SC03 Loss-aware consolidation.** A plan updates affected pillars, preserves all existing IDs, adds declared IDs, rejects lost/duplicate/undeclared IDs and applies with backups; rollback restores the exact pre-apply bytes.
- **SC04 Archive.** A completed change moves to the dated archive, incoming links resolve, an existing destination is refused, and source removal happens only after all targets verify; rollback restores the original tree.
- **SC05 Delivery evidence.** The plan requires approval, gates and closeout; a commit record without push, a wrong revision/ref, or an unverified remote is rejected or reported honestly; no Git or network effect executes.
- **SC06 Denied authority.** Consolidation-only approval cannot archive, commit or push; a path, branch, remote or ref outside scope is denied.
- **SC07 Uncertain effect.** A simulated commit/push failure or unknown outcome remains `uncertain`, blocks dependents and requires an explicit record/recovery; no automatic retry or false confirmation.
- **SC08 Cancellation.** A cancelled change is not consolidated as delivered; a resolved cancellation archives with disposition `cancelled`; unresolved effects block archival.
- **SC09 Recovery.** A crash at each transaction boundary leaves an exact journal; status reports it; rollback/complete acts only on that transaction and no automatic repair occurs.
- **SC10 Regression and safety.** I1–I6 behavior, `run.json`/`events.jsonl` v1, no network/Git mutation, path safety and plain/JSON channels remain intact.
