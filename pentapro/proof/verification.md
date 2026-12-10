# PROOF — accepted migration evidence

Status: the owner accepted the reviewed migration result on 2026-11-22. Acceptance does not transform unavailable evidence into a passing check.

The [maintenance review](../../docs/native-sdd-review.md) maps maintained helpers to direct/indirect tests and optional/legacy limits. [Integrated evidence](../../docs/agents/runs/native-sdd-process/integrated-evidence.md) records the pre-closure snapshot, findings/corrections and scoped rechecks. The [execution record](../../docs/agents/runs/native-sdd-process/run.json) records later closure/publication observations separately.

The integrated migration passed 130 Python tests, 47 Node controls, isolated grader probes, package metadata/export checks, 15 case-definition checks, and collection link/version/whitespace checks. Independent review identified and rechecked baseline-authoring and mandatory-helper wording defects, then reported no blocking findings. Closure documentation receives its own structural/preservation checks and focused review.

Three agent-constructed synthetic artifact walkthroughs exercised specification-only, cancellation with partial effects, and local consolidation/archive. A separate verifier inspected their saved effects and reran two fixture tests; their provenance and limits are recorded. The first closure attempt without implementation tests remains incomplete evidence, not a passing gate. These are not all-host benchmarks, controlled model comparisons or real developer approvals.

Exact CI Node 24 execution, native inference in all six clients, optional MCP SDK smoke, consuming Android/browser/accessibility journeys and live deployed security/PR-workflow behavior were not established. Historical evidence retains its tested scope. No universal correctness, security, reliability or savings claim follows.


## Engine I1 verification

The independent [verification](../../docs/agents/runs/engine-foundation/verification-final.md) and [review](../../docs/agents/runs/engine-foundation/review-final.md) passed on fingerprint `4e1d6e2b83dcee29bdcc6f4964ba7c80b616010df423117325dd430c8ed49ebc`: 11 CLI integration tests, fmt, clippy, release build, native journey and collection controls. Two earlier path-resolution defects were corrected with observed failing and passing regression assertions. This evidence does not establish OpenSpec parity, other OS support, hostile-race safety or hosted CI.


## OpenSpec read compatibility I2 verification

The independent [verification](../../docs/agents/runs/engine-openspec-read/verification-reconciled.md) and [review](../../docs/agents/runs/engine-openspec-read/review-reconciled.md) cover the verified candidate snapshot `bcc12d2a4fefc6fa009286f9acdb1bc58d7caa45c7bdaa17413d65dd8369f3ad`: 23 Rust integration tests, 43 executable differential comparisons plus an intentional refusal, formatting, Clippy and collection checks on Linux. The [permission follow-up](../../docs/agents/runs/engine-openspec-read/eacces-followup.md) was inherited as recorded. This does not establish full parser equivalence, OpenSpec parity, all permission cases or non-Linux behavior.


## OpenSpec validation I3 verification

The independent spec, verification and review gates passed on snapshot `294067d13640a811200c3fa50f39c15484250d94e194e35cce0d9512840de35e`; see the [run record](../../docs/agents/runs/engine-openspec-validate/run.json). Evidence includes 36 Rust tests, formatting and Clippy, 180 differential comparisons on Node 26.10.0 and 24.22.3, the 450-case generated matrix, the 24 supported option permutations, the collection validator and plugin checks. A BOM-strip defect was observed failing before correction and matching the pinned oracle after it. Limits: Linux/Node only; differential permission cases are oracle-only; no source-branch equivalence or non-Linux claim.


## OpenSpec stores and worksets I4 verification

The independent [verification](../../docs/agents/runs/engine-stores-worksets/verification-i4-02.md) and [review](../../docs/agents/runs/engine-stores-worksets/review-i4-02.md) cover the fixed candidate snapshot `92678f79…`: 221 Rust tests, 314 differential PASS/0 FAIL with 24 declared normalizations, formatting, Clippy, collection validators and plugin checks on Linux. Documented gaps and residual limits are inherited as recorded; the evidence does not establish Windows/macOS runtime, upstream version breadth or full OpenSpec parity.


## Engine extended parity I5 verification

The independent [verification](../../docs/agents/runs/engine-extended-parity/verification-i5-09.md) and [review](../../docs/agents/runs/engine-extended-parity/review-i5-09.md) cover the frozen snapshot `204d86d93e960d9da7016b4f2581b7dd1f5d6395bc8095953e426a0f12ea401e`: 477 Rust tests, 322 differential PASS/0 FAIL with 24 declared normalizations, formatting and Clippy, the collection validators, evaluation cases and script inventory on Linux. Residual limits remain explicit: Windows/macOS modeled only, prompt rendering not byte-identical (I5-D-05), metadata-to-open TOCTOU, no `cargo audit`, FIFO tests are non-hang assertions, and the differential harness does not exercise FIFOs. This evidence does not establish full OpenSpec parity or non-Linux behavior.


## Engine task state I6 verification

The accepted I6 result was reviewed on snapshot `92c10b69e82faccf5ea6a0750e3727ff629b12e29cd3dca33af6cb3cf531eaa0` and accepted with notes on 2026-12-07; the archived contract is [2026-12-07_engine-task-state](../changes/archive/2026-12-07_engine-task-state/change.md). Evidence includes 551 Rust tests (66 in the `run_state`, `events`, `receipts`, `plan` and `tdd` suites), the embedded Python-helper differential suites (I6-D-22), formatting and Clippy, the collection validators, and the recorded external differential run (322 PASS / 0 FAIL, oracle `f1cd852f…`). A 2026-12-07 post-acceptance re-execution of the delivered binary in disposable projects passed 59/59 contract scenarios and 23/24 negative scripts; the single script failure asserted a different error channel, while the required behavior was confirmed manually. The external differential harness was not re-run after the pinned oracle checkout disappeared; that historical evidence retains its original scope. Limits: Linux only, Node 26 local vs Node 24 CI, human error paths lack dedicated tests, and the evidence does not prove semantic test quality or acceptance. See the [post-acceptance reconciliation](../changes/archive/2026-12-07_engine-baseline-reconciliation/change.md).

## Engine approved delivery closeout I7 verification

The independent verification and review cover the frozen source snapshot `05ccf4883b0c7520478f5c104282904b04d910e8b5273d1fe8c369980fc9805f`; the developer accepted the result on 2026-12-08 and the change is archived at [2026-12-08_engine-approved-delivery](../changes/archive/2026-12-08_engine-approved-delivery/change.md). Evidence: 588 Rust tests across 19 suites (35 closeout/delivery integration journeys including negative, tampered-record, blocker, symlink and byte-exact rollback cases), formatting, Clippy, the collection validators (637 Markdown, 1829 links/anchors, 26 version checks) and black-box CLI journeys in disposable projects. The reports are [verification](../../docs/agents/runs/engine-approved-delivery/verification-i7.md) and [review](../../docs/agents/runs/engine-approved-delivery/review-i7.md). Limits: Linux only; the Engine observed no real remote, CI or deployment; structural validation and recorded evidence do not prove semantic correctness, human identity or remote truth; journal-boundary fault injection (TX-09) remains a recorded gap.

## Engine host/setup/bundle/lessons/profile/metrics I8 verification

Independent verification (`verify-i8-09`, PASS) and review (`review-i8-03`, PASS after three rounds) cover source snapshot `36bae45d4a32109c7878f8410588a34d996681c9e6fddb05f1696eb04adb731b` and reviewed `all` snapshot `ffad0708e624f8e0975559c2829911ed336191f25949b443a8006b5309797cb8`. The developer accepted the result on 2026-12-09 and the change is archived at [2026-12-09_engine-host-automation](../changes/archive/2026-12-09_engine-host-automation/change.md). Evidence: 20 Rust suites / 621 tests at acceptance (27 I8 integration tests; the 2026-12-09 maintenance snapshot adds two CLI-help tests for 623 total), formatting, Clippy, the collection validators (653 Markdown, 1969 links/anchors, 26 version checks, 0 issues) and black-box journeys in disposable projects covering setup apply/retry/rollback, path refusal, bundle drift, lesson aliases/PDSA bounds, profile policy and metrics idempotency/unknown handling. The reports are [verification](../../docs/agents/runs/engine-host-automation/verification-i8.md) and [review](../../docs/agents/runs/engine-host-automation/review-i8.md). Limits: Linux only; no live host/model, network, legal-license or cross-platform verification; structural checks do not prove semantic quality.

## Engine full parity, cross-platform and 1.0 readiness I9 verification

The developer accepted the implemented set on 2026-12-10 and the change is archived at [2026-12-10_engine-full-parity](../changes/archive/2026-12-10_engine-full-parity/change.md). Evidence at closure: 645 Rust tests in 20 declared integration targets plus unit tests, `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `scripts/verify.sh` rc 0, and the parity test reporting 287 ledger rows, 92/92 registry surfaces and 241 matrix rows with three unreferenced rows. Native CI runs 48424795215, 48427361067 and 48429867124 passed on Linux x86_64, macOS arm64 and Windows x86_64, the latter two including `cargo build --release --locked` with per-target sizes below the 25 MiB guardrail. The differential harness against the pinned OpenSpec 2.2.0 oracle last passed on Linux; it was not re-executed after the oracle checkout disappeared. Limits: independent verifier and reviewer reports were not separately produced for this acceptance (orchestrator-executed checks and self-review only); `I9-PERF-07`, `I9-BOUND-12` and `I9-REL-01` remain open; structural and differential evidence does not prove semantic correctness, legal compatibility or non-exercised platform behavior. See [s14-closure.md](../../docs/agents/runs/engine-full-parity/s14-closure.md).


## Engine 1.0 readiness I10 verification

Accepted on 2026-12-10 and archived at [2026-12-10_engine-release-readiness](../changes/archive/2026-12-10_engine-release-readiness/change.md). Evidence: 645 Rust tests, formatting and clippy on Linux and the Windows target, `scripts/verify.sh` rc 0, strict parity with 290 ledger rows / 92 registry surfaces / 241 matrix rows and zero unreferenced rows, archive planning p50 2.88 ms / p95 3.20 ms, an advisory review at RustSec `b6bd079d` with the `serde_json` remediation, CI run 48537479261 green on Linux x86_64, macOS arm64 and Windows x86_64 with the install/upgrade/remove/rollback smoke, and independent reports [verification](../../docs/agents/runs/engine-release-readiness/verification.md) and [review](../../docs/agents/runs/engine-release-readiness/review.md) with no remaining blocking finding. Limits: timing is Linux-reference only; the differential harness was not re-executed; verification and review are separate contexts, not different humans, and do not prove semantic correctness.
