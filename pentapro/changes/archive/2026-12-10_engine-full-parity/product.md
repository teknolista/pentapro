# PRODUCT — I9 complete parity and 1.0 readiness

## Intent

I9 closes the PentaPRO Engine programme. It turns the incrementally delivered Engine into a 1.0 candidate with an auditable claim: every pinned OpenSpec 2.2.0 surface has a disposition, every remaining safe offline surface works, every accepted safety divergence is explicit, Linux/macOS/Windows support is individually evidenced, distribution and licensing artifacts are reproducible, and performance is measured rather than asserted.

The increment delivers six observable outcomes:

1. **A complete parity ledger.** Every pinned command, subcommand, option, alias, default, JSON shape, exit status and filesystem effect has a row with a disposition and evidence. A deterministic inventory check fails when the embedded command registry gains an unaccounted entry.
2. **Complete offline compatibility.** The remaining offline, project-scoped OpenSpec read, validation, delta, change, archive, workflow, schema, context and diagnostics surfaces work against the pinned baseline. Network, global-write, telemetry, host-launch and other unsafe behaviours are explicit approved divergences, never fake success.
3. **Certified platforms.** Linux, macOS and Windows build and pass native journeys on their own runners. Build-only targets and unsupported architectures are labelled as such.
4. **Reproducible distribution.** Release artifacts, checksums, SBOM, licenses, install/upgrade/remove/rollback instructions and a compatibility matrix are produced and verified without publishing a release by default.
5. **Licensing and third-party evidence.** The Engine remains MIT, preserves the OpenSpec notice and ships a complete, machine-generated dependency licence inventory and SBOM. The Engine makes no legal-compatibility ruling.
6. **Measured performance and honest 1.0.** Startup, list, show, validate, status and archive scenarios are measured on a recorded reference environment against recorded budgets; version 1.0.0 is claimed only after every required gate passes, and release publication remains a separate explicit authority.

The product goal is **ENG-025 and ENG-026** plus the residual parity surfaces already owned by I9, not a new product direction. Native PentaPRO behaviour accepted through I8 remains authoritative.

Requirement IDs are stable. `I9-R54`–`I9-R56` were appended after `I9-R53` during contract review to preserve existing identifiers, so their section order is not numeric; the ID is the identity, not the position.

## Users and journeys

- **Developer replacing OpenSpec.** Runs the same command shapes under `pentapro compat openspec …`, gets the pinned behaviour for offline project work, and sees an explicit safe refusal instead of a network or global effect.
- **Maintainer certifying a release.** Reads one ledger that maps every pinned surface to its disposition, runs the recorded differential and platform checks, and inspects per-OS CI runs and release artifacts.
- **CI or headless consumer.** Uses only noninteractive commands with stable JSON, exit statuses and no hidden prompt. Ambiguity fails with an actionable diagnostic or an explicit `--type` requirement.
- **Developer upgrading or rolling back.** Follows documented install/upgrade/remove/rollback steps that never delete project specifications or accepted records.
- **Reviewer or verifier.** Reproduces a parity row, a platform run or a performance measurement from the recorded command, environment and snapshot, and distinguishes native execution from inherited or build-only evidence.

## Command surface

All OpenSpec compatibility work stays under the existing opt-in facade `pentapro compat openspec …`. Native `pentapro` commands keep their accepted I1–I8 contracts. I9 completes or adds the following facade commands; the matrix owns the exact row-level contract.

| Area | I9 commands | Mutation |
| --- | --- | --- |
| Listing and reading | `list` (changes/specs/archived/all/sort), `show` (change/spec/type/deltas/diff/requirement), deprecated `change list|show`, `spec list|show` | none |
| Validation | `validate` (item/all/changes/specs/archived/type/report/concurrency), deprecated `change validate`, `spec validate` | none |
| Change lifecycle | `new change`, `archive`, native `archive recover` | `openspec/` plus the project-local `.pentapro/archive/` journal/lock during a transaction |
| Workflow artifacts | `status`, `instructions`, `templates`, `schemas`, `schema which|validate|fork|init` | `schema fork|init` writes project-local schemas |
| Root context | `context`, `doctor` | `context --code-workspace` may write the requested workspace file |
| Existing completion | `init`, `update`, `view`, `config`, `version`, `install`, `feedback`, `completion` | as already accepted, with I9 completions and explicit refusals |

Existing `store`, `workset` and `completion` behaviour is preserved; I9 extends completion coverage to new commands and flags. `feedback` and networked `version --check`/`install` are safety divergences (I9-D-03), not parity implementations.

## Parity ledger and the 1.0 claim

### I9-R1 — Complete ledger

The change maintains a parity ledger with one row per pinned top-level command, subcommand, option, alias, default, environment variable, JSON shape, exit status and material filesystem effect. Each row has an ID, a machine-readable `surface_key`, a `kind` (`command`, `subcommand`, `flag`, `alias`, `default`, `env`, `json`, `exit` or `effect`), a matrix row reference, a disposition, the pinned source anchor or registry entry, a decision reference when divergent, a test or evidence locator, an owner, and either a `probe` or an explicit `human_review` object with reviewer and reason. The canonical `surface_key` grammar is: `command path` for command/subcommand rows (for example `schema fork`), `command path --flag` for flags, `command path#default.<name>`, `command path#env:<NAME>`, `command path#json`, `command path#exit` and `command path#effect:<name>` for non-command kinds. A row is never blank or "assumed".

### I9-R2 — Pinned baseline

The parity baseline is OpenSpec 2.2.0 at commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`. The ledger records that commit and the SHA-256 of the embedded command registry (`c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810` at the accepted baseline). No `latest`, floating tag or future version is used to define 1.0 parity.

### I9-R3 — Mechanical inventory check

A repository test compares the ledger's `surface_key` inventory with the embedded pinned command registry and fails when the SHA-256 of `src/compat/completion/assets/command-registry.json` differs from `upstream.registry_sha256`. Every registry command, subcommand and flag must match exactly one row of the corresponding kind; every alias documented by the pinned surface must match one `alias` row; missing, duplicate or orphan keys fail. The registry does not describe defaults, environment variables, JSON shapes, exits or filesystem effects: those rows are covered by a checked probe manifest at `pentapro/proof/parity-probes.json` (or the active-change equivalent) with a strict schema naming fixture, argv, expected stdout/stderr/exit/file-tree or an explicit `human_review` with reviewer and reason. The test executes every probe or records the rationale and fails on a missing, malformed or mismatching probe. Removing a row without an approved divergence also fails.

### I9-R4 — Allowed dispositions

Every row is exactly one of: `implemented-pass`, `implemented-divergence` (an approved, documented difference within an implemented command), `approved-safety-divergence` (intentionally not implemented for safety), or `not-required-1.0` (explicitly outside the 1.0 core with a reason). A row without an evidence locator is invalid, and no `pending`, `unknown` or `TBD` disposition exists. Approved divergences name the developer decision that authorizes them.

### I9-R5 — No hidden parity claim

Human and JSON release output, release notes and documentation may claim full parity only when G-PARITY passes and every required row is `implemented-pass`; otherwise they must state the exact approved divergences and limits. Nominal command coverage is never presented as behavioural proof.

## Reading, showing, validation and deltas

### I9-R6 — `list` parity

`list` defaults to active changes; `--specs`, `--changes`, `--archived` and `--all` select the documented item class; `--sort recent|name` applies the pinned ordering; `--json` and `--store` behave as pinned. Empty projects, archives, dot directories, control-character sanitisation, progress/task counts and failure channels match the ledger rows.

### I9-R7 — `show` parity

`show` resolves a change or spec, requires `--type` when ambiguous in noninteractive mode, and supports `--deltas-only`, `--requirements-only`, `--diff`, `--requirements`, `--no-scenarios`, `--requirement`/`-r`, `--json`, `--no-interactive` and `--store`. A missing or ambiguous item fails with the pinned diagnostic and exit class.

### I9-R8 — Deprecated read aliases

`change list|show` and `spec list|show` remain available with their pinned deprecated behaviour and flags (`--long`, `--deltas-only`, `--requirements-only`, `--diff`, `--requirements`, `--requirement`, `--no-interactive`, `--json`). Deprecation text does not change stdout parsing or exit status.

### I9-R9 — `validate` parity

`validate` supports one item, `--all`, `--changes`, `--specs`, `--archived`, `--type change|spec`, `--report full|findings`, `--strict`, `--json`, `--concurrency`, `--no-interactive` and `--store`. Aggregation, ordering, per-item results, JSON shape and exit status match the pinned contract; validation never writes.

### I9-R10 — Delta model

The parser and validator understand `ADDED`, `MODIFIED`, `REMOVED` and `RENAMED` deltas, requirement/scenario identity, unchanged-scenario preservation, malformed headings, duplicate or conflicting operations and unknown content. A delta either validates with precise diagnostics or fails without inventing a requirement.

### I9-R11 — Deprecated validate aliases

`change validate` and `spec validate` keep their pinned per-item behaviour, `--strict`, `--json` and `--no-interactive` semantics and do not silently acquire the bulk options of `validate`.

## Change creation and archive

### I9-R12 — `new change` parity

`new change <name>` creates the pinned OpenSpec change structure for the selected schema, with `--description`, `--goal`, `--schema`, `--json` and `--store`. Names, collisions, path traversal, unsafe roots and existing destinations fail without partial writes. It is distinct from the native `pentapro new`, which creates a PentaPRO change.

### I9-R13 — Archive validation

`archive <change>` refuses an unknown, incomplete or invalid change unless the pinned flags allow otherwise; `--no-validate` skips validation explicitly, `--skip-specs` skips main-spec updates explicitly, `--yes`/`-y` is required where the pinned command prompts, and `--store` selects the pinned store. Noninteractive ambiguity fails rather than guessing.

### I9-R14 — Loss-aware consolidation

Archive applies the change's deltas to the main specs without losing unaffected requirements or scenarios, refuses conflicting or ambiguous operations, preserves unrelated content and writes a dated archive entry with the pinned naming. The whole transaction holds the accepted project/root exclusive lock file (`.pentapro-engine.lock`, accepted I6 semantics: a concurrent writer fails with the accepted lock diagnostic and never interleaves). Before the first write it creates a durable, project-contained journal under `.pentapro/archive/<transaction>/` with per-target pre-state (`absent`, `file` or `directory`), `before_sha256`/`after_sha256`, staged bytes and a recovery state; if that journal cannot be created, archive refuses rather than proceeding unprotected. Capability creation/retirement, an empty main spec and `RENAMED` reference updates follow the pinned oracle behaviour captured as matrix rows before implementation. A successful archive removes its transaction directory; a failed or interrupted archive preserves the journal and reports the exact applied set. No silent loss is allowed.

### I9-R15 — Archive output and exit parity

Human and JSON output, warnings, task-progress handling, exit status and post-archive tree layout match the ledger. A refusal leaves the pre-archive tree byte-identical unless the pinned command documents a partial effect; any partial effect is reported exactly.

### I9-R55 — Explicit archive recovery

`pentapro archive recover --transaction <id> --action rollback|complete` is a native, project-contained recovery command. It first requires a documented crash/stale-lock preflight: confirm no writer is active, then remove the stale lock only through the accepted explicit recovery action (or the documented manual step); it never assumes the lock is stale. It reads only the named journal, verifies the current tree against the recorded per-target pre-state and hashes, restores the recorded bytes for rollback, deletes transaction-created paths whose pre-state was `absent`, or applies only still-matching pending actions for completion, then records the terminal state. It resolves the journal from the selected OpenSpec/store root so recovery works from a different cwd, requires the same root, never runs automatically, and refuses a journal whose identity or hashes no longer match.

### I9-R56 — Accepted external effects remain unchanged

Accepted I4/I5/I6 effects remain authoritative and are not I9 violations: `store setup --init-git` may create a scoped Git repository and initial commit; `workset open` may spawn the configured editor/agent and write its global `.code-workspace`; `receipt exec` may run one explicit argv; `config`/profile writes the global config; store registration writes the global registry; worksets write `<global data dir>/worksets/worksets.yaml`; completion install/uninstall may edit the supported shell profile and write the completion script plus backup in the user completion directory; and project `init`/`update` may write `projects.json` and perform the accepted profile migration. I9 adds no new external effect beyond this inventory and the archive/context/schema writes defined here, including the inside-root `context --code-workspace` output.

## Workflow artifacts and schemas

### I9-R16 — `status` parity

`status` reports artifact completion and readiness for one change (`--change`), all changes (`--all`) or a selected `--schema`, with the pinned state vocabulary (`ready`, `blocked`, `done`, `skipped` as applicable), ordering, JSON shape and exit status.

### I9-R17 — `instructions` parity

`instructions [artifact]` emits the pinned enriched instructions for an artifact, `apply` or `archive`, honouring `--change`, `--schema`, `--json` and `--store`. It is read-only and does not execute instructions or call a model.

### I9-R18 — `templates` parity

`templates` reports the resolved template paths for every artifact in the selected schema, with pinned ordering, JSON shape and missing/unsafe path diagnostics. It is read-only.

### I9-R19 — `schemas` parity

`schemas` lists the available built-in, project and applicable user schemas with descriptions, resolution origin, JSON shape and `--store` behaviour. It does not create or modify a schema.

### I9-R20 — Schema commands

`schema which`, `schema validate`, `schema fork` and `schema init` implement the pinned resolution precedence, structural validation, project-local copy and creation semantics, including `--all`, `--verbose`, `--force`, `--description`, `--artifacts`, `--default`, `--no-default`, `--json`, the optional `schema fork` destination name and `schema init --force`. Writes stay inside the selected root or project-local schema directory; no global schema is written.

### I9-R21 — Behaviour-preserving schema failures

Unknown schemas, duplicate names, cycles, missing templates, invalid artifact declarations, unsafe paths and conflicting `--default`/`--no-default` fail with pinned diagnostics and exit classes. A failed fork or init leaves no partially published schema.

## Root context and diagnostics

### I9-R22 — `context` parity

`context` prints the working context for the resolved OpenSpec root, honouring `--store`, `--json` and `--code-workspace`. `--code-workspace` writes only the explicitly named workspace file and only inside the selected root; an absolute path outside the root, symlinked/hard-linked/non-regular target or unsafe parent fails. Without `--code-workspace` the command is read-only. `--force` follows the pinned overwrite semantics.

### I9-R23 — `doctor` parity

`doctor` reports relationship health for the resolved root, including configured stores, missing or invalid references, root-selection conflicts and actionable fixes. `--store` and `--json` follow the ledger; the command is read-only and never repairs automatically.

### I9-R24 — Root and store isolation

Every new command uses the accepted root precedence and store selection, treats external store references as read-only context unless the pinned command explicitly writes, refuses symlinked/escaping managed paths and never selects a different repository silently.

## Existing surface completion and safety divergences

### I9-R25 — Project-scoped `init`/`update` completion

Project-scoped `init` completes the pinned tool selection, language, profile, `--force`, `--no-animation` and Copilot-cloud options; `update` completes `--force`, `--dry-run` and `--json`. Both preserve custom instructions and files, are idempotent where pinned, support all pinned project integrations and perform only the accepted bounded global effects (`projects.json` and profile migration) already recorded in I9-R56. They perform no other global/user write.

### I9-R26 — Interactive `view`

`view` is an interactive dashboard on a TTY and a deterministic static view on a non-TTY or `--no-color` surface. Selection, navigation, quit/cancel, empty state, store selection and terminal-width behaviour follow the ledger; PTY tests cover the interactive path. No model or network is called.

### I9-R27 — `config` completion

The pinned `config path|list|get|set|unset|reset|edit|profile` surface remains available with its accepted behaviour. `config edit` may remain an explicit `unsupported_editor_launch` refusal under I9-D-05; if refused, `config path` gives an actionable edit location. No new global write is introduced.

### I9-R28 — Networked version and install remain safe refusals

`version --check` performs no network request and reports the documented disabled/offline status; `version --json` keeps the pinned shape; `install [version]` refuses before any download, subprocess or write. The refusal message names the supported installation routes. These are approved safety divergences, not parity failures.

### I9-R29 — `feedback` safety refusal

`feedback` (including `--body`) performs no network request and returns an actionable offline refusal with the pinned-compatible exit class and a documented destination for feedback. It never sends or stores the body, opens a browser, spawns a process or writes outside the project.

### I9-R30 — Completion coverage

Shell completion scripts and the hidden `__complete` surface cover every I9 native command (including `audit` and `archive recover`) and every I9 compat command, subcommand and flag that the pinned registry exposes, including aliases, in the accepted engine-native form. Install/uninstall, markers, backups and shell-path handling remain unchanged.

### I9-R31 — `openspec` invocation compatibility

Pinned skill instructions that invoke `openspec` are executable through the documented alias `openspec='pentapro compat openspec'`; the Engine does not silently install a second executable under the upstream name. Documentation records the alias and states that a missing alias is a shell `command not found`; `pentapro compat openspec` itself never fakes success for an unsupported form.

## Output and exit parity

### I9-R32 — Output and exit parity

Every new or completed command follows the accepted facade output contract: one JSON document on stdout for `--json`, diagnostics on stderr, pinned status/null shapes, the pinned exit classification, no ANSI in JSON, stable key order and deterministic ordering. Human output remains plain and noninteractive.

## Cross-platform certification

### I9-R33 — Native build and test matrix

CI builds and tests the Engine on native Linux x86_64, macOS arm64 and Windows x86_64 runners. The full Rust test suite and representative black-box journeys run on each certified target; a target is not certified by cross-compilation alone.

### I9-R34 — Additional target tiers

Linux aarch64, macOS x86_64 and Windows aarch64 are either natively tested or explicitly marked build-only/roadmap with no certification claim. The release matrix states each target, its tier and its evidence.

### I9-R35 — OS-specific behaviour

The Engine handles platform-specific paths, separators, home/XDG equivalents, file modes, symlink/hard-link checks, the accepted exclusive lock, process groups, CRLF text, shell completion paths, editor/openers and Git invocation per documented platform rules. Targeted tests cover the material differences.

### I9-R36 — Platform honesty

Every platform claim names the OS, architecture, Rust toolchain, commit and CI run. Build-only, unavailable, flaky or skipped checks remain explicit and never become a green certification.

## Distribution and installation

### I9-R37 — Release artifacts

A release build produces the per-target binary, SHA-256 checksums, license notices, SBOM, release notes and a compatibility matrix. Artifact names, target triples and contents are deterministic and recorded.

### I9-R38 — Install, upgrade, remove and rollback

Documentation and smoke journeys cover installing from source and from a built binary, upgrading, removing the binary without deleting project data, and rolling back to the previous version. Version pinning and `--locked` builds are documented.

### I9-R39 — Reproducible provenance

Each artifact records the source commit, Rust toolchain, target triple, build profile and checksum. The build performs no network access beyond dependency retrieval already required by Cargo; no artifact embeds credentials or local paths.

### I9-R40 — Release publication is separate

Preparing and verifying release artifacts is in scope. Creating a tag, publishing a GitHub release, uploading to a package registry, merging or deploying requires explicit developer authority at G-RELEASE; I9 does not infer it.

## Licensing, attribution and SBOM

### I9-R41 — MIT and upstream notice

The Engine remains MIT-licensed. The OpenSpec MIT notice in `src/OPENSPEC-LICENSE` and the repository third-party notices are preserved in source and in every distributed artifact.

### I9-R42 — Dependency licence inventory

A deterministic inventory derived from `Cargo.lock`/`cargo metadata` lists every dependency with its declared licence and origin. An unknown or missing licence fails the licence gate until the developer records an explicit disposition in the release manifest; the Engine does not maintain an automated legal allow/deny list or make a legal-compatibility ruling.

### I9-R43 — SBOM

A machine-readable CycloneDX 1.5 JSON SBOM is generated deterministically and shipped with release artifacts. Deterministic means a fixed `serialNumber` derived from the Engine version and source commit (SHA-256 formatted as a UUID-shaped value), no wall-clock `metadata.timestamp` field, and stable dependency ordering. It identifies the Engine version, commit, dependencies and declared licences, and its dependency set and versions are verified against the lockfile.

## Performance

### I9-R44 — Reproducible harness

A performance harness measures fresh-process `--version`, `list`, `show`, `validate --all` (10,000 requirements across 100 changes with a dependency graph and links), `status`, `task next` where present, archive planning and archive execution on synthetic fixtures, plus peak RSS and release binary size. It records p50/p95, iterations, OS, CPU, memory, disk, Rust version, build profile and commit in a named reference-environment record that exists before measurement.

### I9-R45 — Recorded budgets

The target-spec §9.2 budgets are approved guardrails: startup p95 ≤ 30 ms on Linux, `status`/`next` p95 ≤ 150 ms cold and ≤ 75 ms warm where warm means a repeated run with the OS file cache (the Engine owns no persistent cache and makes no cache-hit claim), `validate --all` p95 ≤ 2 s on the reference hardware for the 10,000-requirement corpus, peak RSS ≤ 150 MiB for that corpus, and release binary ≤ 25 MiB per target. `list`, `show` and archive-planning p95 values are non-gating observations, not §9.2 commitments. Memory, bounded-parallelism gain and the ≥2× parity/performance aspiration are measured and reported; the 2× target is a stretch goal, not a 1.0 gate. Measurements are recorded; a miss requires a documented decision, not a silent threshold change.

### I9-R46 — No performance theatre

Results are reported only for the measured environment and scenario. The Engine makes no universal speed, cost or model-performance claim, and no optimisation may weaken correctness, safety or accepted behaviour. A new runtime dependency requires explicit approval.

## 1.0 readiness and release authority

### I9-R47 — Version 1.0.0 gate

`Cargo.toml` and native `pentapro --version` may report `1.0.0` as a candidate only after G-PARITY, G-XPLAT, G-DIST, G-LICENSE, G-PERF, G-VERIFY and G-REVIEW pass; a released 1.0 claim additionally requires G-ACCEPT, G-CLOSE and separate G-RELEASE authority. The compatibility facade continues to report the pinned OpenSpec target `2.2.0`.

### I9-R48 — Release documentation

Release notes, a capability/compatibility matrix, known limitations and upgrade/rollback guidance are prepared from the ledger and evidence. Documentation distinguishes tested, build-only, unavailable and approved-divergence rows.

### I9-R49 — Separate release decision

The 1.0 readiness state and the 1.0 publication decision are distinct. Tagging, release publication, deployment and merge require separate explicit authority and are recorded as their own operations.

## Security and privacy review

### I9-R50 — Security and privacy review

New mutation and parsing surfaces (`new change`, archive, archive recovery, schema fork/init, context workspace output) receive a threat-model review covering path containment, symlink/hard-link/reparse escape, partial effects, untrusted content, resource exhaustion, secret exposure and injection-shaped input. Schema/spec parsing enforces bounded size, nesting, alias expansion and time, and rejects duplicate keys where the pinned contract requires it. The review includes dependency advisory/supply-chain status for the approved dependency set and the accepted cross-project store/workset references (read-only unless the pinned command writes). It reports findings and residual limits; no network, model, host dispatch or telemetry is added.

## Process audit

### I9-R54 — Read-only run audit

`audit report --run <run-id>` (native, read-only) composes the existing run record, invocation events, metrics ledger and referenced gates into one bounded report: state, gates and outcomes, invocations and available requested/observed metadata, tasks, authority references, PDSA/lesson references, failures and coverage gaps. Skill usage is reported only when the host/run evidence provides it; otherwise it stays `unknown`. The report never fabricates missing events, usage or timestamps and never scans unrelated runs. It performs no write, network, model or host call. Native help/completion covers the command. This closes the `PP-15` deferral recorded by I8. The requirement number was appended after I9-R53 to preserve stable IDs; it is not out of order in the lifecycle.

## Cross-cutting contract

### I9-R51 — Accepted behaviour remains stable

I1–I8 commands, JSON shapes, exit classes, native records (`run.json` v1, `events.jsonl` v1), plans, receipts, TDD, closeout/delivery and setup/metrics formats remain unchanged, including the requirements ENG-030–ENG-034 that extend the accepted baseline. Regression suites continue to pass on every certified platform.

### I9-R52 — No new external or global effects

I9 adds no new telemetry, model call, host dispatch, credential access, deployment, Git mutation or subprocess surface. Runtime network access remains refused. The accepted I4/I5/I6 effects listed in I9-R56 remain unchanged and are verified as accepted behavior, not as I9 violations. New I9 writes stay inside the selected root/project, except the already-accepted global config/store-registry/workset/completion/init-update effects and the explicitly named workspace file; no other global/user write is introduced. Unsafe paths and non-regular managed files are refused.

### I9-R53 — Honest limits

The Engine cannot prove semantic correctness of specifications, authenticate a developer, establish remote or CI truth, interpret licences legally, certify an untested platform or model, or guarantee power-loss durability. These limits are reported, not hidden.

## Acceptance summary

I9 is acceptable only when every required row in [oracle-matrix.md](oracle-matrix.md) has a target or documented disposition on a fixed snapshot, the parity inventory check passes, all three certified platforms have native evidence, distribution/licensing/SBOM and performance evidence exist, I1–I8 regression remains green, independent verification and review pass, and the developer explicitly accepts the result. Passing structure checks do not authorize result acceptance, a 1.0 release or publication.
