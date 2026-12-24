# Durable execution records

Use one record for each factory run or substantial dependent multi-agent change, including a standalone shipping operation when recovery evidence warrants it. Ordinary bounded single-agent edits can use the existing task/handoff. When an installed `pro5` provides the record commands, it is the standard deterministic route; reuse an approved equivalent tracker/ledger only when Pro5 or the needed command family is unavailable or incompatible, with the same identity, ownership and revision checks. Do not create competing records. A project policy that prohibits persistence leaves resumability unavailable: report the gap and keep dependent recovery pending rather than presenting conversation memory as durable state.

## Ownership and placement

Default: `docs/agents/runs/<run-id>/run.json`. Setup creates only a README describing this location, not a fictional active run. The software-factory package owns this format and the Pro5 `run` command family; the optional setup-pentapro companion owns the directory guide installed at project initialization. Use an installed `pro5` binary that provides the `run`, `events`, `receipt` and `delivery receipt` commands. Resolve the project checkout and `pro5` executable from the actual environment, never a plugin cache path. Run commands against the actual target Git root. If `pro5` or the needed family is unavailable or incompatible, preserve the record with an approved equivalent reviewed mechanism, record the reason and report the missing automatic checks.

## Standard deterministic route

When the installed `pro5` binary provides the applicable command or family, use it as the standard route for deterministic factory operations. Fallback to an approved project equivalent or ordinary file tools is allowed only when `pro5` or that command/family is unavailable or incompatible; preserve the same inputs, format and identity expectations, record the reason and report the missing automatic checks. Fallback never waives a gate or authorizes claiming that a Pro5 check ran.

| Operation | Standard Pro5 route when available | Fallback only if unavailable/incompatible | Remains semantic or human |
| --- | --- | --- | --- |
| Open/validate change records | `pro5 init`, `pro5 new`, `pro5 list`, `pro5 show`, `pro5 validate` | Ordinary file tools under the six-file contract; record missing automatic checks | Scope, wording, completeness and acceptance of the six records |
| Run state and checkpoints | `pro5 run init|snapshot|scope|save|check|check-records|status|reconcile` | Approved equivalent preserving format v1, identity, compare-and-save/version and lock expectations; report missing checks | Objective, scope, authority, gate decisions and evidence truth |
| Run/change prose consistency | `pro5 run check-records --run-id <id>` | Approved read-only equivalent comparing `process.md` task checkboxes with `run.json.tasks` and state; report missing automatic checks | Semantic lifecycle narrative, human review and acceptance |
| Invocation events | `pro5 events append|summary` | Preserve sanitized event JSON and report capture pending; never fabricate events | Actual dispatch/outcome, model and usage observations |
| Command evidence | `pro5 receipt exec|verify` | Record command/result/revision in evidence; report missing receipt validation | Which checks to run, interpretation and acceptance |
| Delivery closeout classification | `pro5 delivery receipt --base ... [--head ...] [--staged] [--validate] [--github-output]` | Approved equivalent validation; report the missing deterministic check and keep the full lane when uncertain | Git-ship review, commit/push authority and remote truth |
| Setup, profile and local automation | `pro5 host check`, `pro5 setup git-templates`, `pro5 lessons check`, `pro5 profile resolve`, `pro5 metrics summarize`, `pro5 audit report` (applicable commands) | Same documented contract with ordinary tools or a reviewed equivalent; report unavailable automatic checks | Host discovery/capability, method choices, lesson content and retrospective judgment |
| Run-local metrics | `pro5 metrics record|summarize` (orchestrator-only writes; read-only retrospective may summarize) | Preserve input records and report unavailable automatic checks; never invent numeric values | Bounded pilot set and schema rules in [retrospective.md](retrospective.md), interpretation and unknown values kept `null` |
| Engine approval/plan closeout (only projects adopting those records) | `pro5 change approve|consolidate|archive|cancel`, `pro5 closeout status|reconcile|recover`, `pro5 delivery plan|record|verify` | Projects using only the native six-file contract continue with ordinary file tools under closure.md; if an adopted ledger loses Pro5, use an approved equivalent and report missing checks | Acceptance, disposition, baseline reconciliation and publication authority |

Record unavailable or incompatible status and missing automatic checks in the run record or referenced evidence. Do not invent successful checks. `pro5 lessons check` prints findings but exits 0 without `--strict`; use `pro5 lessons check --strict` or inspect reported findings explicitly before claiming a clean lessons record. Native semantic authoring, specification review, implementation, evidence sufficiency, review findings, acceptance and publication remain outside Pro5.

`pro5 run check-records --run-id <id>` is a read-only deterministic cross-check between a run record and its linked change. While the change is active it compares every `run.json.tasks[].id` with the `process.md` checkbox lines: a `done` task requires `[x]`, a `pending`/`running`/`blocked` task requires `[ ]`, and missing, duplicate, conflicting or mismatched checkboxes plus a `DONE` run whose change is still active are reported as findings (exit 1). A linked archived change is a frozen pre-publication snapshot, so the command reports `scope: archived`/`applicable: false` and exits 0 without reading or rewriting prose; a run with no linked change reports `scope: none`. It never writes, does not replace semantic review, and does not change the other `run` commands. Probe actual command availability (the `run` help listing), never `--version`, because a pre-release source build or an installed `1.1.0` binary may lack the subcommand; when unavailable/incompatible, record the reason and missing automatic check without waiving the pre-archive gate.

The orchestrator alone writes the record. Agents receive run ID, path, record version, input fingerprint, contract references, scope and expected checks. They return evidence and resulting snapshot; they do not update shared state. Record documents and fields are in English; specifications may use the project's chosen language. Persist summaries and references, not raw prompts, credentials or full tool traces. The record indexes PentaPRO baseline/change artifacts, issues and checks; their owning records retain their authority. For a native change, `process.md` numbered tasks own the task list; `run.json.tasks` indexes their status and evidence without replacing them, and an Engine `plan.json` managed by `pro5 task` is optional run-local planning state (never a silent competing task store). Never store permission-bearing secrets or treat an authorization reference as a new grant.

The Pro5 record commands are the standard route for record integrity when available. The native SDD lifecycle can also be executed by agents with ordinary file tools and a reviewed equivalent record; it does not depend on an SDD CLI or schema engine. `pro5 run check` cannot validate the truth of referenced evidence.

## Invocation events and run reuse

Keep one execution identity for the same ongoing assignment across prompts, sessions, role calls and retries. A fresh independent assignment can start a new run; a new prompt alone cannot. Each explicitly invoked factory role, including a standalone role, uses that identity or a minimal real assignment run maintained by its invoking main session. This does not impose a full factory lifecycle on ordinary skill calls or bounded edits.

Keep append-only `events.jsonl` alongside `run.json` under the same existing run directory. [Invocation events](invocation-events.md) owns that separate versioned format, recording/recovery procedure and `pro5 events` summary command. The state/checkpoint format below remains version 1; never add event fields to its strict envelope or rewrite completed historical records. Events describe dispatches and observed outcomes; `run.json` still owns execution state, and lessons retain long-lived learning. The Pro5 commands are the standard route for events and summary; if Pro5 or the events family is unavailable or incompatible, use an approved equivalent preserving the same guarantees, record the reason and disclose missing automatic checks.

## Scoped gate evidence

`snapshot` returns the whole-project identity stored in `record.snapshot`. `scope` returns the same fingerprint plus three gate hashes: `all` (everything outside factory run logs), `source` (everything except `pentapro/changes/` and `docs/agents/` process records), and `change` (active change records only), with a per-file map of active contract hashes. A gate may declare an optional `basis`:

| Basis | Use for | Contract-only edit |
| --- | --- | --- |
| `all` | Repository-wide links, metadata and validation; legacy gates without a basis | Invalidates |
| `source` | Implementation, tests, runtime checks, code review and other evidence outside change and process records | Preserves |
| `change` | Specification review, requirement traceability and contract consistency | Invalidates |

This separates editorial contract work from executable evidence. Reviewing a contract edit reruns the `change` gates; code and review gates stamped with `source` remain valid when no source file changed. The command cannot judge whether wording changed behavior, so a normative contract or baseline-requirement edit still requires explicitly resetting the affected source gates, plus the specification gate when the baseline it reviewed changed. Never stamp a gate with a scope it did not actually exercise. Stamp specification (`change`-basis) gates while the change is active. When the active change scope is empty, Pro5 preserves an identical previously passed `change` gate across archival but rejects newly added or changed passed `change` gates on save, including empty-scope or restamped snapshots; after archive recapture the snapshot, update the `all` acceptance gate, tasks and operations, and keep the reviewed pre-archive specification gate unchanged. Historical frozen records with earlier empty-scope stamps are read as history and are not rewritten.

Keep one stable gate per required check for the whole run. A retry updates that gate's status, snapshot, evidence and reason in place; it does not create a new gate per attempt. Put historical failures in the evidence reference or the conversation, and create optional gates with `required: false` from the start instead of rewriting requirement flags at closeout.

## Start, checkpoint and resume

1. Initialize before the first delegation. Use a unique lowercase hyphenated ID. Confirm scope, required gates, owners, pending tasks and separately authorized operations. Add a gate for each required check/review; an empty initial record cannot enter SHIP or DONE.
2. Save before dispatch, after validating a returned result, before an external effect and after observing its outcome. Persist only at these boundaries or when blocked; do not record every interaction. Serialize overlapping integrations. Use a separate candidate JSON and compare-and-save version to detect outdated writers.
3. On any source change, capture the new snapshot. Recheck affected gates and reset only the scopes that changed. A passing gate must match the current hash for its declared basis; retain old evidence on the pending gate or link it separately. Pro5 rejects a passed gate associated with a different hash for that basis. A normative contract change can still invalidate code evidence through its meaning even when the source hash is unchanged: reset those source gates explicitly and record why.
4. Before resuming, reread the latest record and inspect actual source, branch, checks and operation effects. `check` compares local identity; it does not query remotes, read evidence targets or certify reviews. Unknown push/archive/deploy outcomes remain `uncertain` until inspected under actual authority. A successful effect followed by a failed record write must be reconciled before any retry.
5. Before SHIP or DONE, inspect the current record/identity and required owning-skill gates; run `pro5 run check` when Pro5 is available, or record its unavailability and missing automatic validation in the reviewed equivalent. Required checks must pass against the current hash for their declared basis. DONE also requires completed tasks and confirmed requested operations. A confirmed push needs the exact expected revision and a reference to a remote query showing that revision. Compare remote identity in git-ship; this local check cannot verify it. Record completion and publication separately.

Example (replace the project root and placeholders; never execute placeholders):

```sh
pro5 run init --project /project --run-id checkout-fix --objective "Repair checkout retries" --contract "issues/42" --json
pro5 run snapshot --project /project --json
pro5 run scope --project /project --json
# Copy the saved record to a separate candidate; edit facts and references there.
# Keep record_version and history unchanged: save advances both.
pro5 run save --project /project --run-id checkout-fix --input /temporary/candidate.json --expect-version 1 --json
pro5 run check --project /project --run-id checkout-fix --json
```

`--json` wraps successful data in `{"schema_version":1,"command":"run <subcommand>","data":{...}}` and errors on stderr with a stable code. Exit 0 means local validation succeeded; exit 1 reports an operational/validation error without replacing the previous record on rejected saves; exit 2 reports a usage/configuration error. Use the installed `pro5` and Git as the standard route; if either is unavailable or incompatible, preserve the record through an equivalent reviewed mechanism, record the reason and report the missing automatic checks. The Pro5 commands execute only fixed read-only Git queries; they never execute record strings, install hooks or change Git/host configuration. The native subcommands keep their own human/JSON wording and add `run status`/`run reconcile` diagnostics; the on-disk record remains format version 1.

## Completed records and later maintenance

A completed run remains evidence for its recorded source and publication, not a claim about every later worktree. After a new maintenance edit or after the bounded receipt-only closeout publishes the final administrative commit, `check` may correctly report snapshot/head drift against that completed run because the record retains the delivered source revision; this is expected historical state, not corruption. Do not reconcile, reopen, restamp, rewrite its passing fingerprints or repeat its confirmed effects merely to obtain a green check. Inspect its recorded structure/history without asserting current-source equivalence, and use a new run or proportionate task record for new work. A genuinely resumed unfinished operation still follows the actual-state reconciliation above.

## Format version 1

`init` emits the complete envelope and initial history. `save` preserves schema, run/repository/orchestrator identity and earlier history, increments `record_version` and appends a checkpoint (state, fingerprint and owner). Field sets are strict so misspellings fail. History is a checkpoint index, not a full audit log or a replay of every former task/gate value. Keep historical detail in the referenced evidence.

| Field | Contents |
| --- | --- |
| `schema_version`, `run_id`, `record_version` | Format 1, unique execution ID, monotonically increasing record version. |
| `objective`, `contracts`, `repository`, `orchestrator` | English objective, canonical references, Git root/branch/base commit, sole writer identity. A clone/move or branch switch needs explicit identity reconciliation; do not silently repoint a run. |
| `state` | Existing execution states, from INTAKE through DONE/BLOCKED; phase order follows project requirements. The Pro5 command validates gates at SHIP/DONE, not every workflow-specific transition. |
| `snapshot` | Whole-project `fingerprint` and `head` observed at capture. Re-capture HEAD after commit; unchanged source retains its fingerprint. Gates use a separate scope hash for their basis. |
| `gates` | `id`, `kind` (`check`, `review`, `spec-review`), boolean `required`, `status` (`pending`, `passed`, `failed`, `unavailable`, `not-applicable`), optional `basis` (`source`, `change`, `all`), `snapshot`, `evidence`, `reason`. Snapshot/evidence/reason can initially be null; an absent basis means `all` for compatibility. Passing requires the current hash for its basis and a nonempty evidence reference. Only optional gates can be not applicable, with a reason. Keep one gate per required check across retries. |
| `tasks` | `id`, `owner`, `status` (`pending`, `running`, `done`, `blocked`), `evidence` (null until available). Completed tasks require evidence. Link canonical task lists instead of reproducing them wholesale. |
| `operations` | `id`, `kind` (`commit`, `push`, `pr`, `merge`, `archive`, `release`, `deploy`), `authorization` reference, `status` (`planned`, `uncertain`, `confirmed`, `failed`), `expected_revision`, `observation`. Last two can initially be null; Git confirmation requires a revision and all confirmations need observation evidence. |
| `blockers`, `next_action`, `history` | Concrete blockers, next authorized action (or completion handoff), record-maintained checkpoint history. |

Example gate and operation values:

```json
{
  "gate": {
    "id": "independent-review", "kind": "review", "required": true,
    "status": "pending", "snapshot": null, "evidence": null, "reason": null
  },
  "operation": {
    "id": "publish-main", "kind": "push", "authorization": "issue 42 delivery approval",
    "status": "planned", "expected_revision": null, "observation": null
  }
}
```

Changing requirements, gate applicability or authority needs an owning decision and review; editing JSON alone cannot waive a gate. The Pro5 commands cannot prove that a referenced check ran, detect a fabricated review, infer missing requirements or enforce agent honesty. They validate structure, identity and specified conditions. Prefer an existing deterministic CI check for actual product acceptance.

## Source identity and safe persistence

The SHA-256 hashes cover Git-inventoried tracked and unignored untracked files, their relative paths, executable bit and bytes (or symlink target without following it). Deleted files are absent so committing a deletion preserves identity. Gitignored untracked outputs, submodule contents, external services, environment variables and model context are outside it; capture those identities in evidence or stop if required inputs cannot be established. Unsupported inventory entries fail explicitly. The `all` hash remains deliberately conservative; `source` and `change` narrow invalidation without restamping evidence. A gate still needs a fresh hash for its declared basis, and a changed basis is a requirement change, not a bookkeeping shortcut. Preserve the original receipt and provenance.

Only `docs/agents/runs/` and a historical root `AGENTS.log`/`AGENTS.log.*` are excluded from the fingerprint. Current setup no longer creates prompt logs; the exclusion remains for projects that still carry an ignored historical log. Keep executable source or acceptance criteria out of that record directory. Record integrity changes do not demonstrate source changes. Hashing exclusion is not permission to publish a log.

Initialization refuses an existing run. Save acquires an exclusive per-run `.run.lock`, checks the expected version, validates and replaces JSON atomically after flushing the file. Failed validations preserve the saved bytes and release the lock. A crash can leave a lock or temporary file; inspect ownership and actual process/effect state before separately authorized recovery. Do not automatically delete a lock or start a replacement run to bypass a conflict. Atomic replacement protects readers from partial JSON; it is not distributed locking, power-loss durability or a security boundary against another writer ignoring this protocol. Symlinked paths and hard-linked/non-regular record files are refused.

Choose the project's versioning policy for sanitized summaries; no Pro5 command stages or publishes records. Keep sensitive/transient evidence local. A checkpoint written after commit/push may remain local for the next authorized commit. Do not chase a self-referential commit hash with repeated commits: the record describes observed product snapshots and remote refs, and record files are excluded from the source fingerprint. A new session first reconciles those observations. Lessons remain in their separate long-lived record and can link back to the run.

## Optional command receipts

For a trusted, explicitly authorized argv command on POSIX, `pro5 receipt exec` records the actual input Git snapshot, UTC start time, elapsed duration, exit code and timeout in the version 1 receipt format. Use `pro5 receipt exec --repo /actual/git/root --receipt /existing/parent/new-receipt.json --timeout 60 -- command arg...`; add `--json` to suppress the human status line. It does not accept a shell program from a record, does not store stdout/stderr/environment or raw arguments, and does not overwrite an existing receipt. Nonzero status propagates; timeouts kill the process group and report 124. SIGINT/SIGTERM cancel the owned group, reap the command, record interruption where possible and preserve the wrapper signal status. SIGKILL, host failure and descendants that deliberately create new sessions escape this best-effort process-group cleanup; inspect effects before retrying. Signals arriving during atomic publication may leave an already-completed receipt without an interruption field; the caller signal still matters. Inspect command effects before use.

The argv hash and argument count identify the invocation without exposing raw arguments; hashes are guessable and are not anonymization. Keep a reviewed sanitized command description and receipt locator in PROOF when needed. An intentionally invoked shell can still run arbitrary code: trusted argv and user authority remain required. Receipts prove only the observed subprocess outcome, not acceptance truth, environment completeness, live service state or absence of side effects. Fingerprints exclude ignored/external inputs; record material dependencies separately. Windows cleanup of the Pro5 receipt path is exercised only by the I11 journey's delayed-grandchild timeout on Windows Server 2022 x86_64 in CI; broader Windows cleanup remains unvalidated. Evidence reuse keeps the original receipt and snapshot plus delta justification; the receipt commands never update gates.

## Delivery receipt-only publication

Follow [bounded delivery closeout](delivery-closeout.md). The read-only `pro5 delivery receipt` command classifies actual staged/committed changes and validates schemas, identities, preserved gates/source fingerprints, append-only event/checkpoint history and recorded primary publication. Use `--json` for the structured envelope or `--github-output` for the single `receipts_only=true|false` classification line; `--validate` exits 2 unless the comparison is a valid receipt-only closeout. It authenticates no remote observation. A final administrative commit points to the already confirmed primary SHA and never contains its own future SHA. After its push, confirm externally and stop tracked writes for that delivery. Gates still retain their original source evidence; metadata closeout cannot restamp them as new execution.
