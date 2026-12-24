# Factory invocation events

Use this contract for factory-role dispatches, including isolated role assignments. It adds evidence for retrospective analysis without replacing execution state, product acceptance checks or long-lived lessons.

## Identity, ownership and scope

The invoking main session/orchestrator alone writes `docs/agents/runs/<run-id>/events.jsonl` beside the existing `run.json`. Roles receive and return their invocation ID and actual evidence; they do not write shared events. The event format is version 1, separate from unchanged run.json schema 1. The [run-record contract](run-records.md) owns root identity, checkpoints and recovery. Lessons remain in the project's existing lessons record and link to events as evidence.

Reuse the same ongoing execution across prompts, sessions, role calls and retries. A new prompt, agent, attempt or session does not create a directory. For a directly invoked standalone factory role with no applicable run, the main session creates one minimal real assignment run through the existing record procedure; this does not start a full specification/factory lifecycle. Ordinary skill use and bounded edits without a factory role remain outside this telemetry. A genuinely independent assignment can have a new run.

A clearly labeled inline orchestrator retrospective is analysis rather than a factory-role invocation and emits no events; its outcome/notes stay in existing run evidence/conversation. Do not generate historical events, terminal outcomes or runtime metadata that were not observed. If a role runs without a recording owner/capability, return an event candidate and mark capture pending. This is a declared coverage gap, not successful capture. An instruction-based record cannot prove complete host capture; compare host/tool receipts when available. Host instrumentation would require separately authorized integration; no hooks, global settings or telemetry services are installed here.

## Event lifecycle

Use lowercase hyphenated event, invocation and run IDs. Give each event a unique event_id and each actual invocation a unique invocation_id. Task attempts start at one and increment for a real retry; the attempt sequence is keyed by `task_id` within the run (not by role), so different roles or distinct assignments must use distinct `task_id` values. A resubmission of identical event_id/content is idempotent; conflicting reuse fails. A real retry of an assignment gets a fresh invocation_id and incremented task attempt, preserving the previous invocation.

| Current observation | Allowed next event |
| --- | --- |
| No invocation yet | dispatch_requested |
| dispatch_requested | dispatched, dispatch_failed, cancelled |
| dispatched | completed, failed, cancelled, interrupted |
| completed | result_accepted, result_rejected |
| dispatch_failed, failed, cancelled, interrupted, result_accepted, result_rejected | No further event for this invocation; a real retry has a new identity |

A request records the intent before the dispatch tool is called. `dispatched` requires the concrete agent identity returned by the host. Failed dispatch is distinct from an agent that ran and failed. Completion means a returned task outcome, not a passed product gate. `result_accepted` means the orchestrator accepted an agent return; it never means developer result acceptance, source consolidation authority or publication permission. An invocation with no observed terminal event remains open. After a crash inspect actual host/effect state before labeling it interrupted or retrying.

Capture `occurred_at` from the actual host clock when appending each event. Never prefill, backdate, copy from a plan or prior event, or round timestamps to make a timeline look regular; record `dispatch_requested` at the observed request instant before the dispatch tool call and `dispatched` at the observed dispatch/agent-identity instant. Request→dispatch waiting is handoff latency, not invocation duration. Treat gaps in preserved ledgers as component intervals and disclose unexplained or placeholder gaps rather than silently correcting or reinterpreting frozen bytes.

## Payload and measurements

All events carry schema_version=1, event_id, invocation_id, run_id, event_type and occurred_at as a timezone-aware ISO 8601 observed timestamp. Each dispatch_requested also carries role, task_id, positive attempt, concise reason, expected_outcome and input_snapshot (the source fingerprint). dispatched includes the observed agent_id. Terminal events include outcome. Optional evidence locators, output_snapshot, parent_invocation_id, model_requested/effort_requested and model_observed/effort_observed preserve their distinct meanings. Optional usage contains input_tokens, output_tokens and cost_usd; unknown values are null, never invented zeros. Use the reported `pro5 events` validation error to correct malformed or unsupported payloads; use only this version's documented fields.

Use English summaries and stable task/role/invocation IDs. Keep reasons short and specific: what expertise or required independence is needed, what input is handed off and what observable result is expected. Store sanitized references rather than raw prompts, full tool traces, credentials or unnecessary personal data. Redaction depends on the recording owner; the commands are not secret detectors or authenticity verifiers.

Within an invocation, timestamps must not go backward. Parallel invocations may append in a different chronological order. Record actual observed model/effort and usage only when the host exposes them; configured/requested values do not prove runtime selection. Invocation elapsed time is available only from observed dispatch→terminal timestamps, never from request→dispatch handoff time; report request→dispatch handoff waits separately. If an observed historical ledger contains a request→dispatch gap or placeholder timestamp, preserve its bytes, report the component intervals and disclose the unexplained wait rather than folding it into invocation duration. Sums of overlapping invocation durations are not project wall time, CPU time or proof of savings. Waiting, rework and cost comparisons require comparable tasks and evidence.

## Append and summary

The Pro5 `events` commands require an installed `pro5` binary and Git, use the existing run identity and do not create a run implicitly; when that family is available, they are the standard route. The target is the actual project checkout, never the plugin cache. Inspect event contents before submission. If `pro5` or the events family is unavailable or incompatible, preserve the sanitized event JSON, record the reason and report the missing automatic persistence; do not invent a recorded event.

```sh
pro5 events append --project /actual/project --run-id actual-run --input /temporary/sanitized-event.json --json
pro5 events summary --project /actual/project --run-id actual-run --json
```

Replace all placeholders. `--json` wraps successful data in a `schema_version` 1 envelope. The commands validate only the selected run/history, never enumerate other runs. Append serializes recording using the per-run `.run.lock`, rejects unsafe paths/files and malformed or truncated histories without truncation or automatic repair, and detects invalid ordering or conflicting identities. A successful local append proves only local persistence of the submitted observation; it does not prove that the described agent/check actually ran. No Git index/configuration changes, source renormalization, network access or execution of event text is performed.

Append-only events preserve prior facts. The summary is derived, not another authoritative record; it exposes counts, open/terminal status, attempts and available measurements. The Pro5 summary is read-only, creates no lock and may be run after the recorded branch is merged or deleted, so a completed run remains auditable; `append` still refuses a branch mismatch and requires the recorded identity. Read only the current run during ordinary work. Cross-run aggregation is a separate explicit audit and must be bounded to the requested scope. A large current-run ledger may eventually warrant an indexed design, but do not add compaction/sharding without observed need and a compatible migration.

## Recording failures and retention

Before managed dispatch, failed recording holds that dispatch: repair/reconcile persistence before starting the agent. After dispatch or an external effect has occurred, preserve the observed outcome and stable event identity in the current durable handoff, reconcile actual state, then retry only the recording. Never redispatch an agent, re-push, re-archive or repeat another effect to make its log appear complete. If the record itself is damaged, report the failure and preserve bytes for explicitly scoped recovery; do not truncate, overwrite, delete it or create a replacement run to bypass the conflict. A failed terminal append leaves capture pending, not an invented failure/success.

Choose the project's retention and sanitized Git versioning policy explicitly. No automatic rotation, movement, deletion or expiry is installed. Keep existing histories and lesson IDs during setup/update; finished historical records need not be backfilled. Any future archive/move must preserve incoming references. This directory remains execution metadata excluded from source fingerprints, not a place to hide executable source or acceptance criteria.

## Using the evidence

At change completion, the retrospective can inspect repeated assignments, rework, handoff waits, overlapping scope and available cost per verified result. Required independent checks retain their purpose even with no findings; fewer calls alone is not greater efficiency. Link useful observations into proposed lessons with context, cause confidence, correction, limits and a next experiment. A successful command test or synthetic pilot does not establish a universal process improvement.

## Final receipt boundary

A completed primary shipper invocation is recorded by its orchestrator before the [single administrative closeout](delivery-closeout.md). Complete every requested role return, including a delegated read-only retrospective, and record its events before the closeout commit/freeze; an inline retrospective emits no events and records only its outcome/notes in existing run evidence/conversation, and no retrospective writes tracked files. Administrative commit/push is direct bookkeeping, not another role invocation or event that requires another tracked confirmation. Finish all requested role returns first; freeze tracked records at the administrative push and use Git refs/CI plus the conversation to confirm that final publication. Preserve unknown/failed outcomes and resume only the unfinished operation. This exception never suppresses a real new role invocation or permits fabricated success.
