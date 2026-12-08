# PRODUCTION — I7 operation, recovery and security

## Runtime and build

- Linux is the exercised runtime. macOS/Windows path, link and filesystem behavior is unit-modeled; no native certification is claimed.
- Rust 1.100.x with Cargo, edition 2024, offline locked builds. No Node.js or Python is required to use I7; Node is needed only for the existing collection/plugin tests.
- Build and check:

```bash
cargo build --locked --offline
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
bash scripts/verify.sh
git diff --check
```

- Installation remains `cargo install --path . --locked`. I7 performs no registry, network, model or host call at runtime.

## Files, ownership and modes

| Surface | Location | Mode and publication |
| --- | --- | --- |
| Run record | `docs/agents/runs/<run-id>/run.json` | existing v1, unchanged |
| Invocation events | `docs/agents/runs/<run-id>/events.jsonl` | existing v1, unchanged |
| Approval record | `docs/agents/runs/<run-id>/approvals/<approval-id>.json` | 0600; temp + fsync + atomic rename; immutable after creation |
| Plan copy | `docs/agents/runs/<run-id>/closeout/plans/<plan-id>.json` | 0600; temp + fsync + atomic rename; protected by the plan ID |
| Journal | `docs/agents/runs/<run-id>/closeout/transactions/<tx>/journal.json` | 0600; atomic replacement; exact transaction state |
| Backups | `docs/agents/runs/<run-id>/closeout/transactions/<tx>/backups/` | 0600; pre-apply bytes; retained as evidence |
| Delivery ledger | `docs/agents/runs/<run-id>/delivery.jsonl` | created 0600; append + fsync; no rewrite |
| Shared lock | `docs/agents/runs/<run-id>/.run.lock` | existing I6 lock; never auto-removed |

- The run directory is excluded from the source fingerprint. Closeout records are execution evidence, not a place to hide source or acceptance criteria.
- Existing files are read without rewriting. I7 never adds fields to `run.json` or `events.jsonl` and never rewrites completed history.
- Refuse symlinked, hard-linked or non-regular managed files and symlinked parents inside the project. Refuse active merge/cherry-pick/revert/rebase states for mutations.
- Approvals, plan copies and journals are immutable or append-only; a retry with different bytes conflicts. Backups and journals are never deleted automatically.

## Approval operation

1. `change approve` validates the run/change identity, the six active-change files, the strict approval schema, the reviewed snapshot, the effect set, project-relative paths, branch/remote/ref and evidence references.
2. It accepts `accepted` or `rejected`; `cancelled` is recorded only by `change cancel`. A rejected record is stored for audit and authorizes nothing. An accepted approval must set `supersedes` to the active accepted record when one exists; an active cancelled record closes the change identity and makes a new accepted approval fail `approval_conflict`. A superseded record authorizes no new effect.
3. It refuses an existing approval ID with different bytes and writes the approval atomically under the run directory.
4. It does not infer approval from reviews, tests, task counts, role returns, silence or elapsed time. The caller supplies the authority reference; the Engine records it without authenticating a human identity.

## Consolidation operation

1. Read and validate the plan, the approval and the current effect-chain snapshot. Require approval `consolidate` and no blockers/uncertain operations.
2. Verify every target/staged path, base/final hash, declared ID set, removed-ID reason and bounded link resolution. Refuse any undeclared file, duplicate target/ID, lost ID or unsafe path.
3. Create the transaction journal with preconditions, backups and staged copies. Apply each file through a same-directory temporary, fsync and rename; update `applied`.
4. After all files, re-verify final hashes and links, write `complete` and the result snapshot.
5. A failure leaves `applying`/`failed`; `closeout status` reports it and archive/delivery are blocked. `closeout recover --transaction ID --action rollback|complete` acts only on that transaction under the same approval.

## Archive operation

1. Require approval `archive`, the expected effect-chain snapshot, a completed consolidation for `completed`, or a cancelled approval with `resolution: resolved` and no unresolved effects for `cancelled`.
2. Verify the explicit local date, destination `pentapro/changes/archive/<date>_<change>/`, absence of the destination, all declared source files, target containment, source/staged/target hashes, updated-file IDs and link resolution from the target.
3. Create the destination and journal; apply `update` entries by temp+fsync+rename; apply `move` entries by copying staged bytes to target; verify target hashes/links; remove source files only after every target is complete.
4. Record the archive result snapshot. A partial effect is `uncertain` and blocks delivery; rollback restores sources and removes the destination.
5. An archive does not prove a commit, push, CI result or deployment.

## Delivery operation

1. `delivery plan` is read-only. It requires an accepted approval, current effect-chain snapshot, passed required gates and complete required closeout. It prints the authorized effects, paths, branch, remote, ref, base revision, findings and readiness.
2. Perform the actual Git review/commit/push through the authorized `git-ship`/`factory_shipper` route, outside the Engine. The Engine never runs Git mutation or network.
3. `delivery record` appends canonical commit/push/CI observations. A confirmed commit requires a revision and nonempty observation. A confirmed push requires the same revision as the commit plus a matching `remote_observation` (`remote`, `ref`, `revision`, `observed_at`). A confirmed CI record requires `ci_observation` (`workflow`, `workflow_run_id`, `conclusion`, `revision`); only `success` passes, a present non-success fails `delivery_incomplete`, and the CI revision must match the confirmed commit/push revision when one exists, otherwise the current effect-chain head.
4. `delivery verify` validates scope, effect chain, path/ref/revision consistency, structured remote observation and terminal status. Missing/uncertain operations fail; a confirmed push without a matching remote observation fails `remote_unverified` (exit 1). The Engine never queries or authenticates the remote.
5. An uncertain effect blocks dependents until a later terminal record or explicit recovery. The Engine never retries, confirms or deletes an uncertain effect automatically.

## Cancellation operation

1. `change cancel` records an immutable approval with `decision: cancelled`, no effects and a required `cancellation` object: `reason`, `partial_effects`, `recovery_decision` and `resolution` (`pending` or `resolved`). It must name the prior active accepted approval in `supersedes` when one exists; a cancelled record is terminal and cannot be superseded.
2. It never consolidates abandoned intent as delivered behavior and never reverts source or Git automatically.
3. A resolved cancelled change may be archived with disposition `cancelled`; `resolution: pending` and unresolved effects keep archival pending and are reported by `closeout status`.

## Recovery and support

- **Interrupted consolidation/archive.** Inspect `closeout status`; identify the exact transaction and applied files. Use `closeout recover --transaction ID --action rollback` to restore pre-apply bytes or `--action complete` to apply the remaining staged bytes when preconditions still match. Do not edit the journal to force success.
- **Stale approval.** Capture the new snapshot, review the changed source/contract, and record a new explicit approval. Do not re-stamp or edit the old approval.
- **Denied authority.** Treat as a stop condition. Request the missing explicit effect/path/ref; do not reinterpret a review, test or prior approval.
- **Uncertain delivery.** Query the actual remote/CI through the authorized external route, record the observed terminal outcome, and never repeat a confirmed effect to obtain a cleaner record.
- **Journal/backup leftovers.** Retain them as evidence. Remove only after explicit review and authority; the Engine does not clean them automatically.
- **Lock or temporary file.** Inspect ownership and the actual operation. Do not delete a lock, start an untracked replacement transaction or bypass the gate.

## Security and privacy

- Approval, plan, journal and delivery content is never executed. The Engine spawns no process and performs no network, telemetry, model or host call.
- Only the explicit caller-supplied plan/staged content is written to declared targets; no record field is interpreted as a shell command or arbitrary path.
- Path traversal, symlink/hard-link substitution and concurrent cooperating writers are rejected or serialized. Adversarial path replacement between check and use is not fully prevented; descriptor-relative confinement remains a later hardening gate.
- The Engine does not authenticate a developer, a review or a remote. It records the supplied authority and observations; acceptance and remote truth remain human/role responsibilities.
- No credentials, environment dumps, prompts, raw commands or unrelated personal data are stored. Approval evidence references are paths, not copied review content.

## Capacity and compatibility

- Operations are linear in the number of declared files and bytes hashed; no cache is added in I7.
- Approvals, plans and delivery records are run-scoped and do not change the Python helper formats. The Python helpers remain usable for runs without I7 closeout.
- Existing run/event records are read without migration. A run that predates I7 simply has no approvals/closeout; status reports that state.
- Linux is the exercised platform; macOS/Windows behavior is modeled only. No performance, security certification, release or 1.0 claim follows.
