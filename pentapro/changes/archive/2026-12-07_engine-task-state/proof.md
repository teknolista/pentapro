# PROOF — I6 verification and evidence plan

## What must be proven

I6 is proven when, on a fixed reviewed snapshot:

1. Every **S** row in [oracle-matrix.md](oracle-matrix.md) has a fixture-backed differential or targeted case, and the Engine matches the stated behavior after only the declared normalization. Slices are `SL1–SL6`; acceptance scenarios are `SC01–SC08`; `S` is reserved for the matrix disposition.
2. `run.json` and `events.jsonl` bytes and validation outcomes match the existing Python helpers for equivalent operations; no schema field is added or lost.
3. Command receipts match the Python receipt v1 shape and execution semantics for exit, missing executable, permission denial, timeout, interruption and non-overwrite.
4. The plan DAG rejects cycles, unknown dependencies, duplicate IDs, invalid scopes and duplicate write scopes after normalization within a task's list (`src/x` + `src/x/`), and returns deterministic next/all results. Scope overlap is an eligibility diagnostic, not a structural error. Criterion IDs and statements cannot be mutated or removed.
5. TDD records reject environment-class RED, out-of-order/backfilled phases, hash mismatches and missing receipts; GREEN/refactor require passing receipts.
6. No record/plan/evidence text is executed; only the explicit `receipt exec` argv is spawned. Engine-controlled paths perform no network, telemetry or host/model effect; the child's effects are caller-owned and outside that guarantee.
7. Accepted I1–I5 behavior is unchanged, including the compat facade, native I1 commands and accepted OpenSpec parity. I6-D-18 intentionally changes the previously rejected non-leading `compat` token value class; no accepted invocation changes.
8. An independent spec review, verification and review, followed by explicit developer acceptance, cover the increment.

## Gates

| Gate | Required before | Evidence | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Five-pillar contract and matrix complete; ENG-013–016/029 mapped; findings resolved; reviewed contract snapshot; decisions approved 2026-12-06 | **Tracked in `run.json` (authoritative)** |
| G-DECISIONS | Dependent implementation | Explicit developer approval of I6-D-01..22, the `I6-X-02` timestamp narrowing and the dependency additions | **Passed (2026-12-06)** |
| G-IMPL | Verification/review | SL1–SL6 implemented with real RED/GREEN where behavioral; tests and fixtures; no unapproved dependency | **Tracked in `run.json` (authoritative)** |
| G-VERIFY | Developer acceptance | `factory_verifier` report on the fixed snapshot with commands/results/limits | **Tracked in `run.json` (authoritative)** |
| G-REVIEW | Developer acceptance | Fresh `factory_reviewer` on the same snapshot; blocking findings resolved | **Tracked in `run.json` (authoritative)** |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed — developer acceptance 2026-12-07** |
| G-CLOSE | I7 start | Archive/publication receipts per authority; roadmap/index updated | Archive 2026-12-07; publication tracked in run record |

A gate cannot pass on a snapshot other than the current fingerprint. Spec review is not result acceptance; passing tests are not approval.

## Oracle identity and recovery method

- **Primary oracle for run/events/receipts:** the repository's accepted Python helpers at the I6 base commit:
  - `skills/software-factory/scripts/run_state.py`
  - `skills/software-factory/scripts/run_events.py`
  - `skills/software-factory/scripts/command_evidence.py`
- Record the helper SHA-256 hashes, Python version, Git base commit and fixture corpus hash in the run evidence before capture. A helper change during I6 is an oracle change and requires re-capture and review.
- **Normative oracle for plan/TDD:** this change's [project.md](project.md#plan-v1) and [project.md](project.md#tdd-v1). They are new formats with no prior implementation; targeted Rust and black-box CLI tests are the evidence, not a fabricated "upstream" comparison.
- Differential method: create two isolated temporary Git projects with identical seeded content; run the Python helper in one and the Engine in the other; compare exit code, stdout/stderr category, record/event bytes normalized only for temporary roots and observed timestamps/durations, and the resulting file tree (paths, bytes, modes, link targets).
- Normalize only: temporary absolute roots, ISO timestamps, durations, receipt `started_at`/`duration_seconds`, and absolute paths embedded in error messages. Never normalize JSON keys, field presence, null-vs-zero usage, event order, exit classes, record versions, history, fingerprints or file modes.
- The Engine never needs the network. The differential harness sets isolated `HOME`/XDG, `LC_ALL=C`, `TZ=UTC`, disables telemetry/update checks and uses a temporary Git identity.

## Differential and targeted evidence families

| Family | Approx. cases | Coverage |
| --- | --- | --- |
| `i6-run-*` | 30+ | snapshot/fingerprint corpus, init/check/save, CAS conflicts, immutable identity, history, stale gates, blockers, uncertain operations, branch/root drift, corrupted records |
| `i6-events-*` | 25+ | every transition, idempotent duplicate, conflicting duplicate, attempt order, backward timestamps, usage null/zero, requested/observed, truncation, non-regular files, summary shape |
| `i6-receipt-*` | 20+ | argv hash/count, exit 0/1/2/126/127, timeout 124, SIGINT/SIGTERM, no-overwrite, symlink parent, null streams, snapshot, verify mismatches |
| `i6-plan-*` | 25+ | schema, IDs, cycles, unknown/self deps, depths, next/all, scope disjointness, escaping scopes and duplicate write scopes after normalization within a task's list, additive update, immutable criteria, CAS |
| `i6-evidence-*` | 12+ | receipt link/hash, missing target, duplicate idempotency, done-without-evidence refusal, evidence never executed, review/document links |
| `i6-tdd-*` | 18+ | red/green/refactor ordering, environment exit classes, timeout/interruption, hash mismatch, backfill refusal, ancestry, verify output |
| `i6-err-*` | 12+ | envelope/codes/channels, usage errors, missing run/plan, lock conflicts, unsafe paths |
| `i6-bound-*` | 10+ | I1–I5 regression, compat untouched, no writes outside project/receipt, no network/telemetry, Python/Rust sequential interop |

Exact counts are finalized when fixtures are captured; a matrix row is the unit of coverage, not a test count.

## Test layers

### A. Pure unit tests (no filesystem)

- ID grammars; strict JSON duplicate-key/finite-number reader; canonical serialization.
- Fingerprint item hashing and exclusion rules; SHA-256 known vectors.
- Run schema validation and every rejection rule; history/version comparison.
- DAG depths, cycle member reporting, deterministic eligibility, scope normalization/overlap.
- Event transition graph, attempt sequencing, usage validation, summary aggregation.
- Receipt argv canonicalization/hash; timestamp parse/format including the `I6-X-02` accepted/rejected corpus; TDD phase/exit classification.

### B. Filesystem integration tests (temporary Git roots, isolated env)

- Fingerprint fixtures: exec bit, symlink, deletion, ignored/untracked, non-ASCII, nested root, run-dir/log exclusions.
- Run lifecycle: init → snapshot → save → check; CAS race with two candidates; stale gate; uncertain operation; symlink/hard-link record; lock leftover.
- Events: append all valid transitions; duplicate/conflict; truncated tail; mode checks; summary.
- Receipts: real `sh -c` argv, missing program, non-executable file, timeout, SIGINT/SIGTERM, receipt collision, symlink parent.
- Plans: init/update/status/evidence/next; cycle and overlap diagnostics; done gating; TDD chain.
- Interop: Python helper writes, Engine reads/appends sequentially, and the reverse; both refuse concurrent lock.

### C. Black-box CLI tests

Execute the compiled binary in disposable projects and assert exit/status, stdout/stderr channels, JSON envelope and persistent tree. Test help/usage and `--json` before/after subcommands.

### D. Negative and security cases

- Traversal/absolute/`..`/backslash scopes; symlinked parent; hard-linked record/event/TDD/receipt/evidence; non-regular target; evidence target outside the project.
- Detached HEAD accepted by snapshot/receipt but rejected by run init/check/save; existing 0644 event file accepted; free-text outcome accepted.
- Negative/signal exit receipts rejected as TDD RED; timeout/interruption rejected; green-before-red and refactor-before-green rejected. A child exit 2 propagates and publishes a receipt; pre-spawn validation exits 2 without one.
- Non-UTF-8 path/argv hashing compared with the Python surrogateescape behavior; candidate key order preserved on `run save`.
- Plan containing `$(...)`, backticks, newlines or shell metacharacters is never executed (assert no side effect).
- Receipt path inside a symlinked directory; existing destination; read-only parent; partial publication failure.
- Event/TDD truncated or malformed JSON, duplicate keys, NaN, negative usage, unknown fields.
- Lock held by another process; stale lock; branch switch; detached HEAD; active merge.
- No Engine-path network/telemetry: run status/validate/next/verify/append/save under a network-denied environment and assert no outbound attempt and no global writes. `receipt exec` is excluded because the child may legitimately perform caller-authorized effects.

### E. Regression

- `cargo test --locked --offline`, clippy and fmt.
- `run save` with non-leading `compat` values and `receipt exec -- tool compat` after narrowing the compat router; all existing I1–I5 valid invocations still pass.
- I2–I5 differential suite and I1 native/journey tests unchanged.
- `bash scripts/verify.sh` for the collection and documentation gates.
- No protected test weakened; no existing fixture changed except additive I6 fixtures.

The collection `scripts/verify.sh` does not run Rust checks; I6 keeps the cargo commands below as separate required gates. Differential parity is embedded in the Rust integration suites (I6-D-22), not a separate `differential_i6.py`.

## Required commands (fixed snapshot)

```bash
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
python3 test/differential.py <engine> <openspec-oracle> <node>
cargo test --offline --test run_state --test events --test receipts --test plan --test tdd
bash scripts/verify.sh
git diff --check
```

Report the exact commands, environment, snapshot and results. A check that could not run is reported as blocked with the reason, not as passed.

## Acceptance scenarios

- **SC01 Run lifecycle.** In a seeded project, Engine init/check/save produces a record byte-equivalent to the Python helper after path/timestamp normalization, including candidate key order and non-ASCII text; a second save with the old version fails; a source edit makes a passed gate stale until re-gated; detached-HEAD `snapshot` matches the helper.
- **SC02 Deterministic plan.** A plan with a fork and a join returns the expected first task, then the eligible sibling, then the join. A cycle fails structurally; overlapping sibling scopes are accepted by the plan and rejected by `task next`/`--all` with data status `scope_overlap`, `conflicts` and exit 1 (the running transition uses error `task_scope_overlap`); `task validate` still reports diagnostics on an invalid plan.
- **SC03 Evidence gate.** A task with an unevidenced criterion cannot become done. Adding a valid receipt link (hash, observed exit/timeout/snapshot intact) allows it; deleting or altering the receipt later is detected by verification. Evidence is regular, single-link and non-symlinked.
- **SC04 TDD honesty.** A timeout, missing-tool, permission-denied, interrupted or signal-terminated receipt cannot be RED. A real failing then passing pair yields `green_observed`; GREEN-before-RED and refactor-before-GREEN are rejected; a backfilled RED after GREEN is rejected; `tdd verify` never reports an unpersisted environment status.
- **SC05 Receipt safety.** A plan criterion containing shell metacharacters is never executed. Only `receipt exec` runs the explicit argv, and an existing receipt is never overwritten. The child's own effects are outside the Engine guarantee.
- **SC06 Interop.** Python writes a run; Engine appends events and saves a checkpoint sequentially; Python still reads the result. Concurrent writers are excluded by the shared lock, and no helper schema changes. Free-text `outcome` and existing event modes remain accepted; canonical helper timestamps are accepted, while exotic `fromisoformat` forms rejected by the Engine are the recorded `I6-X-02` narrowing, covered by paired fixtures.
- **SC07 Boundary.** I1–I5 commands and the compat facade pass their existing suites; I6 does not parse, validate, interpret or write OpenSpec content. The fingerprint may read inventoried bytes under `openspec/` without interpreting them.
- **SC08 Plan channels and evidence depth.** A readable invalid plan yields `{valid,plan}` from `task plan show` (exit 0) and `{valid,diagnostics}` from `task validate` (0/1); `task status/evidence` use an error envelope with no write; `task next` returns data `invalid`; `task validate`/`done` re-hash receipt evidence while `next` does not; `run status` exits 0 on a report and `run reconcile` exits 1 on findings.

## Limits and non-claims

- Structural and receipt evidence does not prove semantic correctness, test quality, reviewer independence or developer acceptance. Plan/TDD immutability is enforced on Engine writes, not tamper-evident.
- Plan tasks and `run.json.tasks` are separate records without automatic projection or multi-file atomicity; `run reconcile` reports the separation.
- Filesystem atomicity is best-effort per file; multi-file transactions and power-loss durability are not claimed.
- A cooperating lock is not a security boundary. Adversarial races, hostile shared roots, macOS/Windows process-group behavior and cross-platform certification remain unproven.
- No performance, token-savings or universal reliability claim follows from these checks.
