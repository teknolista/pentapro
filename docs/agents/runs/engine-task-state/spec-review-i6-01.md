# I6 spec review 01

- Invocation: `spec-i6-01`
- Role: `factory_spec`
- Run: `engine-task-state`
- Input snapshot: `09d8fbe3a04ea0925262da61e7edcb1469e786cb0c0d4ecd2542665d44bec5dc`
- HEAD: `77958ec23c73294faf0f3a8248fb28503dd7f66f`
- Verdict: **FAIL** — G-SPEC not review-complete; developer approval of I6-D-01..16 remains separate and unfulfilled.
- File changes: none.

## Blocking findings

| ID | Summary | Required correction |
| --- | --- | --- |
| B1 | `plan.json` and `run.json.tasks` both carry task status without defined authority or projection. | Define authority explicitly; no automatic cross-file sync; add matrix coverage of the relationship and `DONE` semantics. |
| B2 | Evidence schema has no fields for the observed exit/timeout/snapshot it promises. | Add an `observed` object for receipt evidence with validation/immutability rules. |
| B3 | Write-scope overlap is both a structural error and a `task next --all` diagnostic; `task validate` cannot run on the invalid plan. | Make overlap an eligibility diagnostic; keep the plan operable; allow read-only diagnostics on invalid plans. |
| B4 | `receipt exec` propagates child status but is covered by the 0/1/2 native exit claim. | Scope the claim and add an explicit exception row. |
| B5 | A signal-terminated child (negative wait status) can pass as assertion RED. | Define negative exit semantics; reject any signal termination as environment failure. |
| B6 | `tdd verify` cannot report `environment_failure` because rejected attempts are never persisted. | Remove the unreachable status or persist environment records. |
| B7 | `run snapshot` is specified to reject detached HEAD, but the Python oracle accepts it. | Keep branch checks only in run init/check/save; accept detached snapshots; add parity fixture. |
| B8 | Existing `events.jsonl` mode 0600 is claimed as a read rule; Python does not validate it. | State creation mode only; do not validate existing mode. |
| B9 | `outcome` is described as an enum; Python accepts arbitrary nonempty text. | Define `outcome` as free text; the enum applies to `event_type`. |
| B10 | “No network/publication/credential access” is overbroad because `receipt exec` runs arbitrary argv. | Scope the guarantee to Engine code paths; declare the child effect caller-owned and outside a sandbox. |
| B11 | “Native commands never read `openspec/` files” is false: the fingerprint reads inventoried bytes. | Reword to “do not parse/interpret/write”; fingerprint reads bytes without interpretation. |
| B12 | `tdd.jsonl` requires `record_id`, but no command supplies or derives it. | Add required `--record-id` with uniqueness/idempotency rules. |
| B13 | Matrix deferral IDs `I6-D-01..05` collide with process decision IDs `I6-D-01..16`. | Rename deferrals to `I6-DEF-*`. |

## Non-blocking findings

| ID | Summary |
| --- | --- |
| N1 | Timestamp grammar is not pinned; Python `fromisoformat` accepts more forms than strict RFC 3339. |
| N2 | Non-UTF-8 path/argv handling is unspecified for fingerprint and argv hashes. |
| N3 | `run save` byte compatibility requires candidate key-order preservation and Python-compatible JSON formatting. |
| N4 | “Audited / no unsafe” dependency claims are inaccurate; crates contain `unsafe`/FFI internals and no audit is cited. |
| N5 | Read-only status/reconcile versus lock creation and stale-lock behavior is ambiguous. |
| N6 | `task next` behavior with only running/blocked tasks is undefined. |
| N7 | GREEN-before-RED and refactor-before-GREEN are not explicitly rejected. |
| N8 | `task plan update` allowed fields, new-task defaults and done-task evidence rules are unspecified. |
| N9 | No-op CAS and `plan_version` effects are undefined. |
| N10 | CLI documentation omits `--project`/`--json` on several commands and leaves `receipt exec` output unspecified. |
| N11 | `main.rs` rejects any argument equal to `compat`, not only a leading token; valid I6 values can fail. |
| N12 | “Owner names exactly one role” and tamper-proof immutability claims exceed what the Engine can enforce. |
| N13 | Stable error codes are required but not catalogued. |
| N14 | `plan_missing`/invalid-plan recovery and diagnostics lack matrix coverage. |
| N15 | ADR-005 citation is ambiguous versus the target specification; target sections are not cited. |
| N16 | `S` is overloaded for matrix disposition, slices and acceptance scenarios. |
| N17 | `receipt verify`/`tdd verify` output shape, snapshot meaning and exit classes are under-specified. |
| N18 | Evidence symlink/hard-link rules are inconsistent between plan and error rows. |
| N19 | `run init` defaults and initial content are not stated. |
| N20 | TDD line serialization and mode are not stated. |
| N21 | G-SPEC conflates contract review with developer decision approval. |
| N22 | Several matrix rows overlap or lack a negative counterpart. |

## Verified

- Contract files, run record v2 and the two real events.
- Independent snapshot `09d8fbe3…` matches the run record and HEAD `77958ec…`.
- Python helper source/tests: detached `snapshot` accepted; existing 0644 `events.jsonl` appended; arbitrary `outcome` accepted; broad timestamp forms accepted.
- Links/anchors resolve; dependencies are cached; Rust/Python/Git versions confirmed.
- No I7–I9 authority found; scope is bounded to I6.

## Not verified

- Differential behavior (no implementation exists), macOS/Windows process behavior, `cargo audit`/RustSec, license-notice update, full offline build/tests, host/model attestation, developer approval.

## Lesson candidate

Compatibility rules must be derived from paired oracle probes (accepted and rejected), not from a stricter assumed policy. Evidence: detached snapshot, existing 0644 event file, free-text outcome and timestamp grammar differed from the contract. Limits: Linux/Python 3.12.6/current helper only.
