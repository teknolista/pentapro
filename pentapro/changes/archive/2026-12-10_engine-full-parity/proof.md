# PROOF — I9 verification and release evidence plan

## What must be proven

I9 is proven when, on a fixed reviewed snapshot:

1. The parity ledger covers every pinned OpenSpec command, subcommand, option, alias, default, JSON shape, exit status and material filesystem effect through canonical `surface_key`/`kind` rows and a checked probe manifest; the mechanical inventory check passes, the active-change→consolidated path transition is tested, and no required row lacks evidence.
2. Every `implemented-pass` row has a targeted differential or black-box case on the pinned oracle and matches after only declared normalizations.
3. Every `approved-safety-divergence` row names a developer decision, produces the documented refusal and never fakes success.
4. The delta engine validates `ADDED`, `MODIFIED`, `REMOVED` and `RENAMED` operations, detects conflicts and preserves unaffected requirements/scenarios.
5. Archive validates, holds the root lock, writes a durable `.pentapro/archive/` journal/backups for every transaction, stages writes, reports partial effects honestly and supports explicit rollback/complete recovery; a refused, failed or concurrent archive does not silently lose specification content.
6. `status`, `instructions`, `templates`, `schemas` and `schema which|validate|fork|init` implement the pinned workflow/schema behaviour and write only project-local schemas.
7. `context` and `doctor` implement root/store context and relationship diagnostics without repair or silent root changes.
8. `list`, `show`, `validate`, deprecated `change`/`spec` aliases, `new change` and `archive` match the pinned command surface, JSON and exit classes.
9. `view` passes PTY journeys for navigation/quit/cancel and deterministic static output for non-TTY; the approved dependency/fallback is recorded.
10. `init`/`update`, `completion`, `config`, `version`, `install`, `feedback` and the accepted I4/I5 store/workset effects preserve accepted behaviour and the approved offline refusals.
11. Linux x86_64 (`x86_64-unknown-linux-gnu`), macOS arm64 (`aarch64-apple-darwin`) and Windows x86_64 (`x86_64-pc-windows-msvc`) each pass the native suite and representative journeys on their own pinned runner image, with exact commit/toolchain/run IDs.
12. Release artifacts, checksums, deterministic licence inventory/SBOM, release notes and install/upgrade/remove/rollback journeys exist and are verified.
13. Performance is measured on the recorded reference environment and compared with the approved budgets; misses are recorded with a decision.
14. `audit report` composes existing run evidence read-only, preserves unknown values and scans only the requested run.
15. I1–I8 behaviour, formats and regression suites remain unchanged.
16. Independent spec review, verification and review cover the increment, followed by explicit developer result acceptance.

## Gates

| Gate | Required before | Evidence | Status |
| --- | --- | --- | --- |
| G-SPEC-REVIEW | Dependent implementation planning | Independent spec-review report on this saved contract; blocking findings resolved; reviewed contract snapshot recorded | **Passed 2026-12-09** (`spec-i9-01` FAIL → `spec-i9-02` PASS WITH NOTES) |
| G-DECISIONS | Implementation | Explicit developer approval of I9-D-01..25, including `crossterm`, accepted external effects, archive recovery, parity ledger design and platform/licence/performance/security scope | **Passed 2026-12-09** (`decisions-i9-approval.md`) |
| G-IMPL | Parity/platform verification | Implemented slices, targeted tests, `fmt`/`clippy`/build results and changed-path list | **Passed 2026-12-09** (S1–S13; 645 Rust tests, fmt/clippy clean, `scripts/verify.sh` rc 0) |
| G-PARITY | 1.0 readiness | Ledger inventory check, probe manifest, matrix cross-reference, differential/black-box evidence for every required row, no required row lacking evidence, approved divergences recorded | **Pending — 3 required rows open** (`I9-PERF-07`, `I9-BOUND-12`, `I9-REL-01`); structural run passes 287 rows / 92 surfaces / 241 matrix rows |
| G-XPLAT | 1.0 readiness | Native CI evidence for Linux x86_64, macOS arm64 and Windows x86_64; build-only/roadmap rows labelled | **Passed 2026-12-09** (runs 48424795215, 48427361067, 48429867124) |
| G-DIST | 1.0 readiness | Release artifacts, checksums, install/upgrade/remove/rollback journeys, compatibility matrix | **Pending** — per-target release builds and sizes pass; per-target install/upgrade/remove journeys not run |
| G-LICENSE | 1.0 readiness | MIT/OpenSpec notices, dependency licence inventory, SBOM, unknown-licence disposition | **Passed 2026-12-09** for the Linux artifact (86 dependencies, 0 unknown) |
| G-PERF | 1.0 readiness | Reference environment, measured p50/p95, binary size, budget dispositions | **Pending** — Linux budgets and per-target sizes pass; archive planning unmeasured (`I9-PERF-07`) |
| G-VERIFY | Result acceptance | Independent verifier report on a fixed snapshot with commands, exit codes, coverage and gaps | **Not run** — orchestrator-executed checks recorded; no independent verifier dispatched |
| G-REVIEW | Result acceptance | Fresh independent reviewer report; blocking findings resolved | **Not run** — orchestrator self-review recorded; no independent reviewer dispatched |
| G-SECURITY | 1.0 readiness | Threat-model report, parser/resource limits, dependency advisories, cross-project references and critical security regressions | **Pending** — threat-model delta and controls recorded; `I9-BOUND-12` advisory review open |
| G-ACCEPT | Consolidation/archive/publication | Explicit developer acceptance of the reviewed result and stated closure scope | **Passed 2026-12-10** — developer accepted the implemented set, with the three open 1.0 rows and the missing independent verify/review disclosed |
| G-CLOSE | Programme closure | Consolidation/archive/publication receipts per accepted authority; roadmap/index reconciled | **Passed 2026-12-10** — consolidated, archived, committed and pushed |
| G-RELEASE | Tag/release/deploy/merge | Separate explicit developer release authority and recorded published identity | Not granted by I9: normal push/merge authorized; no tag, release or deployment |

A gate is not passed by a plan, a review verdict, a test count or elapsed time. G-SPEC-REVIEW is not result acceptance. G-DECISIONS is not release authority. G-RELEASE is outside the I9 acceptance unless the developer explicitly grants it.

### Target-spec gate mapping

| Target §9.4 gate | I9 contract gate(s) | Run-record gate IDs |
| --- | --- | --- |
| G0 — sources | Pinned oracle, registry hash, reconciled contract | `spec-review-i9` |
| G1 — spec | Independent specification review and explicit decisions | `spec-review-i9`, `decisions-i9` |
| G2 — core | Implemented slices, format/invariant tests, build/lint/format | `implementation-i9` |
| G3 — parity | Complete ledger, probes, differential/black-box evidence, approved divergences | `parity-i9` |
| G4 — factory | PP traceability, authority/gates/recovery scenarios | `implementation-i9`, `verification-i9` |
| G5 — security/operation | Threat model, licence/SBOM, rollback/upgrade/docs | `security-i9`, `license-i9`, `dist-i9` |
| G6 — platform/performance | Native platform CI and measured performance | `xplat-i9`, `perf-i9` |
| G7 — acceptance | Developer result acceptance, limitations, separate release authority | `acceptance-i9`, `close-i9`, optional `release-i9` |

### Target §9.1 test-layer mapping

| Layer | I9 disposition |
| --- | --- |
| Unit/property | Added for delta, schema graph, journal, ledger comparison and audit composition; random property tests only where an existing dependency supports them without a new crate |
| Parser/fuzz | Bounded YAML/Markdown/spec parsing, size/nesting/alias/time limits, duplicate-key rejection, malformed-input tests; no new fuzz dependency is added, so fuzz is represented by a generated corpus plus targeted invalid inputs |
| Contract | CLI/JSON/exit snapshots and the parity probe manifest |
| Differential | Linux/POSIX OpenSpec oracle families; macOS/Windows use native behavioral journeys |
| Integration | Disposable Git projects, filesystem, locks, transactions, stores and worksets |
| Recovery/fault injection | Archive mid-write/process-kill/stale-lock, setup/closeout inherited evidence, atomic-write failures where testable |
| End-to-end | Native CLI journeys and PTY view; no live host/model execution is claimed |
| Security | Threat model, path/parser/resource tests, dependency advisory review |
| Skill/agent evals | Collection-owned, not Engine behaviour; out of I9 scope |
| Performance | Named reference environment, cold/warm runs, RSS, binary size |

## Planned verification

| Area | Planned check |
| --- | --- |
| Parity inventory | `test/parity.rs` maps every registry command/subcommand/flag to exactly one canonical `surface_key`; duplicate/orphan keys fail; probe manifest covers JSON/exit/filesystem rows; active-change→consolidated path transition tested; every matrix row cross-references ledger keys. During implementation the default run validates structure and prints the remaining gap; G-PARITY runs the same test with `PENTAPRO_PARITY_STRICT=1`, which fails on any missing, malformed or mismatching row/probe. |
| Accepted surfaces | I4 store lifecycle and `store setup --init-git`, I5 workset/`workset open`, completion/`__complete`, config/profile, init/update `projects.json`/profile migration and I6 `receipt exec` are inventoried and regression-tested as accepted behavior |
| Differential read/validate | `list`, `show`, `validate` (including `--store`), deprecated `change`/`spec` aliases across changes/specs/archived/all, type ambiguity, sort/order, JSON, exits and no-write assertions |
| Delta model | ADDED/MODIFIED/REMOVED/RENAMED, capability creation/retirement, empty main spec, unchanged-scenario preservation, duplicate/missing target, rename collision, malformed headings, unknown content, `--no-validate`+`--skip-specs`, no partial write |
| Archive | Valid/invalid change, `--skip-specs`, `--no-validate`, `--yes`, dated layout, main-spec consolidation, collision, exclusive root lock, durable journal/backups, mid-transaction failure injection, process-kill/stale-lock preflight, cross-cwd recovery, concurrent archive refusal, absent-target rollback, partial-effect report, untouched unrelated content |
| Workflow/schema | `status` states/order, `instructions` artifact/apply/archive, `templates` paths, `schemas` origin, `schema which/validate/fork/init`, `schema init --force`, `schema fork` optional destination, cycles, missing templates, force/backup, bounded parsing/duplicate keys, unsafe paths |
| Context/doctor | Root/store precedence, composite context, missing/invalid references, `--code-workspace` inside-root write/force, outside-root/symlink/unsafe destination refusal, no repair |
| View | PTY navigation/quit/cancel/empty/width; non-TTY static output; `--no-color`; store selection; no terminal corruption or lost terminal state on exit |
| Existing completion | `init`/`update` options, dry-run/json, legacy migration, integration catalog; completion covers native `audit`/`archive recover` and all new compat commands/flags; `config` subcommands; version/install/feedback refusals; `version --json`; `feedback --body` |
| Cross-platform | Native `cargo test`, CLI journeys, path/lock/process/completion/editor cases on the pinned Linux/macOS/Windows triples; exact runner images; build-only targets labelled |
| Distribution | Artifact naming, checksums, deterministic licence inventory/SBOM, release notes, local-path/credential scan, install/upgrade/remove/rollback smoke on each certified platform |
| Performance | Named reference environment; fresh-process `--version`, `list`, `show`, `validate --all` (10k requirements), `status`, `task next`, archive planning/execution; p50/p95, peak RSS, binary size |
| Audit | `audit report` over a real run: gates, invocations, tasks, metrics, failures, unknown values, observed-only skill usage, bounded scope, read-only, help/completion |
| Security | Threat-model review for `new change`, archive/recover, schema/context; path escape, symlink/hard-link, injection-shaped input, YAML/Markdown resource limits/duplicate keys, dependency advisories, cross-project references, secret/instruction disclosure |
| Boundaries | No new network/telemetry/model/host dispatch/Git mutation/global write; accepted I4/I5/I6 effects tested as accepted; JSON envelope; exit classes; no ANSI in JSON; unsafe path refusal |
| Regression | Full I1–I8 suites (including ENG-030–034), native records unchanged, collection `scripts/verify.sh` after documentation changes |
| Collection | Markdown/link/anchor/version checks after contract and archive moves; links resolve from the change directory |

## Differential method

- Oracle: OpenSpec 2.2.0 at commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean checkout, built `dist/cli/index.js`, Node version recorded.
- Differential parity is certified on Linux/POSIX only. macOS and Windows certification uses native black-box journeys, not the Node oracle harness; this limitation is reported with every platform claim.
- Use separate temporary project and HOME/XDG trees for Engine and oracle; compare exit status, stdout, stderr and file-tree bytes/modes.
- Normalize only non-deterministic values (temporary roots, absolute temp paths, durations, parser-detail text, declared platform/config differences). Never normalize a semantic difference, ordering, key, field presence, ID or hash away.
- Record the oracle identity hash, Engine binary identity, Node version, command, fixture and result for each family.
- A differential pass is evidence for the recorded oracle commit, Node version and Engine binary only; it is not a universal parity proof.

## Evidence to record

- Contract files in this directory and the reviewed contract snapshot.
- The independent spec-review reports and finding dispositions (including `spec-review-i9-01`).
- The parity ledger, inventory-check output, probe manifest and matrix cross-reference check.
- Implementation changed-path list, RED/GREEN observations for behaviour changes, and exact commands with exit codes.
- Differential results and the oracle identity.
- Per-platform CI run IDs, exact target triple, runner image, commit, toolchain and journey results.
- Release manifest, checksums, deterministic licence inventory/SBOM, release notes, local-path/credential scan and install/upgrade/remove/rollback results.
- Named performance environment, raw measurements and p50/p95.
- Independent verifier and reviewer reports, including tested scope hash and residual gaps.
- Developer result acceptance and exact closure scope; separate G-RELEASE authority if granted.

## Residual limits (planned)

- Differential parity is bounded by the pinned oracle commit, exercised fixtures and declared normalizations; it is not a proof of all upstream behaviour or future versions, and it runs on Linux/POSIX only.
- Archive safety uses a project-local journal, root lock and explicit recovery, but no multi-file power-loss atomicity or distributed locking is claimed.
- Cross-platform certification covers the recorded OS/architecture/toolchain and runner image; build-only and roadmap targets are not certified.
- Performance results apply to the named reference environment and scenarios; no universal speed or cost claim follows.
- Licence inventory and SBOM are structural evidence, not legal advice.
- The Engine cannot prove semantic specification correctness, human identity, remote/CI truth, host capability or model behavior.
- A TTY dashboard cannot be byte-identical across terminals; only the documented interaction and deterministic non-TTY output are asserted.
