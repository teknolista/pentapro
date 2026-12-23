# Delegation packets

Roles are task packets for the host's actual subagent tools, not a promise of configured agent types. Prefer a fresh context and relevant skills; select only roles needed. Resolve logical role names against the actual host catalog and include that identity in the packet. Logical role IDs use hyphens (`factory-spec`, `factory-shipper`); some hosts require underscore `name` fields in their profile files, so map the two forms deliberately instead of assuming they are identical. Send an explicit bounded assignment and wait for its result. Do not ask a child to recursively create agents unless explicitly authorized and supported. A parent integrates and checks results. Include run ID, record path/version and input fingerprint in each packet when a durable run exists; agents return the tested/resulting fingerprint and evidence references. Only the orchestrator updates the record after reconciling those results. Independent reviews may run in parallel on a fixed snapshot; implementation writes must not overlap.

Every factory-role packet also carries its invocation ID and expected outcome. The orchestrator records dispatch requests, observed dispatch identities and returned/failed/interrupted results in the run's event history; roles return the invocation ID, evidence and observed metadata without writing that shared history. Distinguish requested model/effort from host-observed values and report unavailable timestamps/usage as unknown. Follow [invocation events](invocation-events.md), including minimal real runs for standalone roles and preservation after logging failures. Ordinary skill selection is not an agent dispatch.

## Compact packet and return

Carry the objective, exact authority, stop condition, owned paths and shared/exclusive resources, integration rule (serial write, parallel read-only or isolated parallel), contract and relevant criterion/scenario locators, snapshot and checks; link canonical records instead of copying entire histories. Include only relevant prior findings, evidence and verified environment preflight (working commands, versions, caches or permissions where relevant); refresh them when their conditions change. Return changed paths or inspected scope, outcome, actual checks with coverage and gaps, resulting snapshot, next action, invocation ID and available observed runtime/usage. Label configured values separately from host-observed values; unavailable attribution, token and cost data remain unknown. A dispatch or modified file is not a completed result. State facts, hypotheses and unknowns distinctly.

When a genuine decision or missing authority blocks progress, return a concise question, evidence and consequences, viable alternatives (one is sufficient if only one exists), recommendation where supported, exact missing authority and safe independent work. Routine choices and already authorized repairs do not need another approval.

## Batched findings and stable gates

Read-only roles return the complete finding set once, with blocking and non-blocking items separated. The orchestrator applies accepted corrections as one batch, reruns the affected gates on the new snapshot and requests one recheck. Gate IDs remain stable across attempts; a retry updates the same gate's evidence instead of adding an attempt-history gate. When two editorial-only rounds produce no blocking finding, present acceptance with the notes recorded rather than starting another round.

## Specification reviewer — read-only
Input: request, applicable policy, PentaPRO baseline and active-change source of truth, existing behavior and proposed acceptance checks. Inspect ambiguities, traceable criteria, data/contract changes, risk, feasibility, scope and alternative simpler solutions. Output blocking issues with evidence and concrete correction, unresolved decisions, checks and coverage. Do not invent product acceptance. Use penta-pro when available.

Return every finding in one response, labeled blocking or non-blocking. Do not withhold editorial or non-blocking observations for later rounds. If two consecutive rounds produce only non-blocking findings, the contract is reviewable; record the notes instead of demanding another full review.

## Planner — read-only

The host main session is the principal exploration/orchestration agent; it drafts with penta-pro, guides clarification and dispatches the existing specialists without a prompt for each stage. It performs planning by default and has no dedicated Planner profile among the six configured factory templates, so do not assume a standalone planner subagent exists. The packet can be delegated only if the host and scope expose a suitable agent.
Input: accepted contract and baseline. Return vertical slices with outcomes, ownership paths, dependencies, skill, acceptance checks, evidence and stop conditions. Identify safe parallelism; resolve shared interfaces first. Use software-delivery where available.

## Implementer — scoped writes
Input: one slice, relevant contracts, permitted paths and checks. Follow the reviewed native change, software-delivery and applicable platform skills. Return changed files, actual check outcomes, contract conflicts and resulting snapshot. Preserve unrelated edits; do not publish.

## Verifier — read-only source
Input: integrated snapshot, criteria, test plan and target. Execute safe checks, report exact commands, environment, status, tested snapshot and coverage gaps. Classify inherited failure versus introduced or unknown. Avoid commands that mutate external systems unless authorized. Skill selection follows the affected boundaries.

Report all criterion gaps and coverage observations in one return, separated into blocking and non-blocking. Include the scope hash actually exercised (`source`, `change` or `all`) so the orchestrator can preserve unaffected evidence.

## Reviewer — read-only, fresh context
Input: fixed base and final snapshot, governing requirements, policy, diff, tests and evidence. Use peer-review with an adversarial lens for false-green checks, tests weakened, skipped or removed merely to pass, boundary/failure cases, and base-versus-changed behavior where regression is suspected; inspect relevant callers, integration, boundaries, error paths and actual behavior. Findings invalidating acceptance evidence are blocking. Report findings with IDs, severity, concrete trigger and evidence, or no blocking findings with coverage and limitations. Independent means a distinct review context, not proof of an independent human or different model. If unavailable, record self-review.

Deliver all findings at once, each labeled blocking or non-blocking, against a stated snapshot and scope. Non-blocking findings are recorded, not escalated into another implementation round after the blocking set is resolved. Two review rounds that add only editorial notes do not justify a third.

## Records and ship
The integrator reconciles canonical records after accepted corrections. When shipping is authorized and `factory-shipper` is available, use the current session model and effort and delegate to it; wait for its result. A direct request to invoke a role with no narrower task requests its defined workflow in the current project and session; preserve that scope and authority in the packet. For the shipper this includes git-ship review, commit and normal push, subject to applicable permissions and stop conditions. The packet names the run's `run.json` and `events.jsonl`, including this invocation's dispatch events, so an intended append is not dropped as an unexpected diff. Do not restrict such a request to review by default. Otherwise report the limitation; the orchestrator may use git-ship for separately authorized shipping when the user has not required that specific agent. The shipper must use git-ship within recorded authority, check exact staged contents, publish only the permitted ref, verify remote identity and follow applicable CI. A changed snapshot after review requires appropriate recheck. Consolidate and archive through the native closure contract after explicit result acceptance; one approval covers normal commit/push by default unless the developer narrowed it. Track actual closure and publication revisions separately.

## Retrospective reviewer — read-only (`factory-retrospective`)
Input: prompt, ledger, stage outcomes and evidence, authorized history and final revision. Follow retrospective.md. Prefer a context separate from the orchestrator; if unavailable disclose that fact. Recommendations are proposals; modifying skills is a separate authorized task. This role never writes files: it may inspect or reference an existing metrics ledger or run read-only `pro5 metrics summarize`, but never invokes `pro5 metrics record`; the orchestrator alone records observed run-local metrics with unknown values kept `null`.

## PDSA handoff for every packet

Include project protocol/lessons paths, relevant lesson IDs, brief contextual plan, expected checks and corrective-attempt limit. Require an outcome, actual evidence and gaps, PDSA summary and optional lesson candidates at completion or blockage. Agents return candidates without editing the shared record. The orchestrator is the sole recording owner, including after an isolated invocation, and reports saved versus pending lessons and publication status separately. Persist every lesson in English regardless of the project specification language. Read-only roles route source corrections to the implementer.

## Administrative closeout by the invoking orchestrator

After the shipper returns primary publication evidence, the orchestrator completes all requested run recording/retrospective, validates only the selected run's existing `run.json`/`events.jsonl`, and makes one optional descriptive receipt-only commit/push under the same shipping authority. Follow [bounded delivery closeout](delivery-closeout.md). This is administrative git-ship work, not another factory-role dispatch: no new run, recursive event or repeated approval. Freeze the tracked records after the final push; report its remote SHA/check externally. Preserve unrelated work and existing consumer CI policy.
