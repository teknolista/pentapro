# I9 behavior and oracle matrix

Status: **Reviewed contract and oracle — 2026-12-09. Round 1 spec review (`spec-i9-01`) returned FAIL; corrections were applied; round 2 (`spec-i9-02`) returned PASS WITH NOTES with no blocking findings, and the notes were dispositioned. The developer approved I9-D-01..25 and implementation started.** Where an implementation convenience disagrees with a row, the row wins unless the developer approves a recorded divergence. This matrix and [product.md](product.md) are the behavioural contract. Slice S1 authors the machine-readable `parity-ledger.json` inventory from this matrix and the embedded pinned registry; the ledger and this matrix must agree before G-PARITY.

## Oracle identity and recovery method

- **Contract oracle:** this change's [PRODUCT](product.md), [PROJECT](project.md) and [PRODUCTION](production.md), the accepted I1 stable requirements [`ENG-001`–`ENG-034`](../archive/2026-11-26_engine-foundation/product.md#stable-requirements-all-additions-pending-implementation-unless-i1), the target specification [§3–§9](../../../docs/pentapro-engine-especificacao-inicial-rust.md) (`OS-01`–`OS-18`, `PP-01`–`PP-26`), and the accepted I8 [change](../archive/2026-12-09_engine-host-automation/change.md).
- **Compatibility oracle:** OpenSpec 2.2.0 at commit `f1cd852f4edce22b8df9548a4df889172ca8ff25`, its command registry (`src/compat/completion/assets/command-registry.json`), source, tests and documentation. The registry SHA-256 is `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`. The oracle is a development/QA input, never a runtime dependency.
- **No external oracle:** the native `audit report`/`archive recover`, the parity-ledger schema, the release manifest, the SBOM generator and the performance harness are Engine-owned formats. Targeted Rust and black-box tests are their evidence.
- **Regression oracle:** accepted I1–I8 suites and formats (`run.json` v1, `events.jsonl` v1, plan/events/receipts/TDD, closeout/delivery, setup/metrics).
- **Method:** separate disposable project and HOME/XDG trees for Engine and oracle on Linux/POSIX; compare exit status, stdout, stderr and file-tree bytes/modes; normalize only temporary roots, absolute temp paths, durations, parser-detail text and the declared platform/config differences. Never normalize keys, field presence, IDs, hashes, ordering, statuses or modes. macOS/Windows are certified by native behavioral journeys, not this harness.

Legend: **S** supported in I9; **D** deferred/refused with an explicit diagnostic and an approved decision; **O** out of I9 with another owner or explicitly outside 1.0 core. There is no `P`/pending disposition.

| Legend | Ledger disposition |
| --- | --- |
| S | `implemented-pass` or an approved `implemented-divergence` inside an implemented command |
| D | `approved-safety-divergence` |
| O | `not-required-1.0` |

## ENG mapping

| Requirement | I9 rows | Disposition |
| --- | --- | --- |
| ENG-025 cross-platform binaries and documented install/upgrade/remove/rollback; Linux, macOS and Windows individually evidenced | `I9-XPLAT-*`, `I9-DIST-*` | S for the three certified targets; other targets labelled |
| ENG-026 MIT attribution, complete pinned compatibility ledger and differential suite; 1.0 requires every parity row passed or an approved safety divergence | `I9-PAR-*`, `I9-LIC-*`, `I9-REL-*` | S; no required row without evidence at G-PARITY |
| ENG-006/008/009 residual OpenSpec command, delta/schema and workflow surfaces | `I9-READ-*`, `I9-DELTA-*`, `I9-ARCH-*`, `I9-FLOW-*`, `I9-SCHEMA-*` | S for offline/project-scoped rows; D for network/global/host rows |
| ENG-027/028 mutation safety and no implicit activation | `I9-BOUND-*`, `I9-ROOT-*`, `I9-ARCH-*` | S |
| ENG-011/012/016/017/018/019–024 and ENG-030–034 accepted behavior | `I9-REG-*`, `I9-ACCEPT-*` | regression only; unchanged |
| PP-15 process audit deferred by I8 | `I9-AUDIT-*` | S |

## OS family mapping

| Family | Surface | I9 rows | Disposition |
| --- | --- | --- | --- |
| OS-01 | `init`, `update` | `I9-INIT-*` | S project-scoped; D global scope |
| OS-02 | `list`, `show`, `view`, legacy spec/change | `I9-READ-*`, `I9-VIEW-*` | S |
| OS-03 | spec/change parser | `I9-READ-*`, `I9-DELTA-*` | S |
| OS-04 | `validate` | `I9-READ-*` | S |
| OS-05 | deltas and consolidation | `I9-DELTA-*`, `I9-ARCH-*` | S |
| OS-06 | `new change`, `archive` | `I9-NEW-*`, `I9-ARCH-*` | S |
| OS-07 | `status`, `instructions` | `I9-FLOW-*` | S |
| OS-08 | schemas, templates, schema commands | `I9-FLOW-*`, `I9-SCHEMA-*` | S |
| OS-09 | `config` | `I9-EXIST-*` | S except `config edit` (D) |
| OS-10 | `store` | `I9-ACCEPT-01`..`I9-ACCEPT-08` | S (accepted I4, inventoried) |
| OS-11 | `doctor`, `context` | `I9-ROOT-*` | S |
| OS-12 | `workset` | `I9-ACCEPT-10`..`I9-ACCEPT-16` | S (accepted I5, inventoried) |
| OS-13 | OPSX quick path/expanded | `I9-ACCEPT-20`..`I9-ACCEPT-23` | O: pinned instruction assets, host-executed; not Engine CLI |
| OS-14 | host integrations/profiles | `I9-INIT-*` | S for catalog/skills; live host execution O |
| OS-15 | CLI/JSON/exit contract | `I9-EXIST-*`, `I9-BOUND-*` | S |
| OS-16 | completion, feedback, version/install | `I9-EXIST-*` | S completion; D network/feedback |
| OS-17 | migration, maintenance, docs | `I9-INIT-*`, `I9-DIST-*` | S project migration/docs; global O |
| OS-18 | discovered/unknown surfaces | `I9-PAR-*` | S by inventory; no generic substitute |

## PP traceability

The target-spec PentaPRO requirements are broader than I9. This table makes every disposition explicit.

| PP | I9 engagement | Disposition |
| --- | --- | --- |
| PP-01 setup/doctor/upgrade | `I9-INIT-*`, `I9-ROOT-*`, `I9-DIST-*` | Partial: project setup and root diagnostics; upgrades are documented distribution, no self-update |
| PP-02 skill/agent registry | `I9-INIT-*`, `I9-EXIST-*` | Partial: project integration catalog and completion; no global registry or live attestation |
| PP-03 five-pillar bundle | accepted I1/I8 | Native behavior unchanged |
| PP-04 change lifecycle | accepted I1–I8 | Native behavior unchanged |
| PP-05 workflows/tasks/DAG | accepted I6 | Native behavior unchanged; OpenSpec schema workflow added |
| PP-06 Vibe/SDD modes | accepted I8 profile | Mandatory assurance policy unchanged |
| PP-07 policy/authority | `I9-ARCH-*`, `I9-SCHEMA-*`, `I9-BOUND-*` | Partial: path/authority boundaries for new mutations; full policy engine O |
| PP-08 orchestration | accepted I6–I8 | Host-driven only; engine-driven dispatch O |
| PP-09 model routing | `I9-AUDIT-*` | Partial: report requested/observed when recorded; no model selection/fallback |
| PP-10 quality gates | accepted I6–I8 | Native behavior unchanged |
| PP-11 evidence/traceability | `I9-PAR-*`, `I9-AUDIT-*` | S for parity/audit evidence; semantic truth not proven |
| PP-12 durable persistence | accepted I6 | Formats unchanged |
| PP-13 TDD/verification | accepted I6 | Native behavior unchanged |
| PP-14 Git delivery | accepted I7 | Native behavior unchanged; I9 adds no Git mutation |
| PP-15 process audit | `I9-AUDIT-*` | S: read-only run audit |
| PP-16 metrics/budget | accepted I8, `I9-PERF-*` | Partial: local metrics and measured performance; no provider pricing |
| PP-17 lessons learned | accepted I8 | Validation/deduplication only; adoption stays orchestrator-owned |
| PP-18 CI/headless | `I9-XPLAT-*`, `I9-EXIST-*` | S: noninteractive stable commands and CI evidence |
| PP-19 minimal context/cache | `I9-ROOT-*` | Partial: context composition; persistent cache O |
| PP-20 security/privacy | `I9-BOUND-*`, security review | S for new surfaces; no absolute security claim |
| PP-21 migration/interoperability | `I9-INIT-*`, `I9-ARCH-*` | Partial: project migrations and OpenSpec interop; full legacy migration O |
| PP-22 multi-project stores/worksets | accepted I4/I5 | Native behavior unchanged |
| PP-23 legacy prompt logging | accepted I8 | No new log created or rewritten |
| PP-24 skill evaluation | accepted collection | Out of Engine scope |
| PP-25 ops/continuous delivery | `I9-DIST-*` | Partial: release artifacts/docs; deploy and release publication separate |
| PP-26 extensibility | `I9-PAR-*`, `I9-DIST-*` | Partial: stable CLI/JSON and ledger contracts; plugin API O |

## I9 requirement to matrix rows

| Requirement | Matrix rows |
| --- | --- |
| I9-R1 complete ledger | `I9-PAR-01`..`I9-PAR-05`, `I9-PAR-09`, `I9-PAR-11`..`I9-PAR-13` |
| I9-R2 pinned baseline | `I9-PAR-02` |
| I9-R3 mechanical inventory check | `I9-PAR-06`, `I9-PAR-07`, `I9-PAR-09`, `I9-PAR-11` |
| I9-R4 allowed dispositions | `I9-PAR-04`, `I9-PAR-08` |
| I9-R5 no hidden parity claim | `I9-PAR-10` |
| I9-R6 `list` parity | `I9-READ-01`..`I9-READ-05` |
| I9-R7 `show` parity | `I9-READ-06`..`I9-READ-10` |
| I9-R8 deprecated read aliases | `I9-READ-16`, `I9-READ-18`, `I9-READ-20` |
| I9-R9 `validate` parity | `I9-READ-11`..`I9-READ-15`, `I9-READ-21` |
| I9-R10 delta model | `I9-DELTA-01`..`I9-DELTA-13` |
| I9-R11 deprecated validate aliases | `I9-READ-17`, `I9-READ-19` |
| I9-R12 `new change` parity | `I9-NEW-01`..`I9-NEW-06` |
| I9-R13 archive validation | `I9-ARCH-01`..`I9-ARCH-04` |
| I9-R14 loss-aware consolidation | `I9-ARCH-06`..`I9-ARCH-08`, `I9-ARCH-14`..`I9-ARCH-16`, `I9-ARCH-18` |
| I9-R15 archive output and exit parity | `I9-ARCH-05`, `I9-ARCH-09`..`I9-ARCH-13`, `I9-ARCH-19` |
| I9-R16 `status` parity | `I9-FLOW-01`..`I9-FLOW-04` |
| I9-R17 `instructions` parity | `I9-FLOW-05`..`I9-FLOW-07` |
| I9-R18 `templates` parity | `I9-FLOW-08`, `I9-FLOW-09` |
| I9-R19 `schemas` parity | `I9-FLOW-10`, `I9-FLOW-11` |
| I9-R20 schema commands | `I9-SCHEMA-01`..`I9-SCHEMA-08`, `I9-SCHEMA-11`, `I9-SCHEMA-12`, `I9-SCHEMA-14`, `I9-SCHEMA-15` |
| I9-R21 behaviour-preserving schema failures | `I9-SCHEMA-04`, `I9-SCHEMA-06`, `I9-SCHEMA-09`, `I9-SCHEMA-10` |
| I9-R22 `context` parity | `I9-ROOT-01`..`I9-ROOT-05`, `I9-ROOT-11` |
| I9-R23 `doctor` parity | `I9-ROOT-06`..`I9-ROOT-08` |
| I9-R24 root and store isolation | `I9-ROOT-09`, `I9-ROOT-10` |
| I9-R25 project-scoped init/update completion | `I9-INIT-01`..`I9-INIT-08`, `I9-ACCEPT-31` |
| I9-R26 interactive `view` | `I9-VIEW-01`..`I9-VIEW-11` |
| I9-R27 `config` completion | `I9-EXIST-03`, `I9-EXIST-04`, `I9-ACCEPT-32` |
| I9-R28 network version/install refusals | `I9-EXIST-05`, `I9-EXIST-06`, `I9-EXIST-11` |
| I9-R29 `feedback` refusal | `I9-EXIST-07`, `I9-EXIST-12` |
| I9-R30 completion coverage | `I9-EXIST-01`, `I9-EXIST-02`, `I9-ACCEPT-30` |
| I9-R31 `openspec` invocation compatibility | `I9-EXIST-08` |
| I9-R32 output and exit parity | `I9-EXIST-09`, `I9-EXIST-10`, `I9-SCHEMA-13` |
| I9-R33 native build/test matrix | `I9-XPLAT-01`..`I9-XPLAT-03`, `I9-XPLAT-14` |
| I9-R34 additional target tiers | `I9-XPLAT-04` |
| I9-R35 OS-specific behaviour | `I9-XPLAT-05`..`I9-XPLAT-13` |
| I9-R36 platform honesty | `I9-XPLAT-14`, `I9-XPLAT-15` |
| I9-R37 release artifacts | `I9-DIST-01`..`I9-DIST-03`, `I9-DIST-10` |
| I9-R38 install/upgrade/remove/rollback | `I9-DIST-04`..`I9-DIST-07` |
| I9-R39 reproducible provenance | `I9-DIST-03`, `I9-DIST-08` |
| I9-R40 release publication separate | `I9-DIST-09`, `I9-REL-04` |
| I9-R41 MIT and upstream notice | `I9-LIC-01`..`I9-LIC-03` |
| I9-R42 dependency licence inventory | `I9-LIC-04`, `I9-LIC-05`, `I9-LIC-08` |
| I9-R43 SBOM | `I9-LIC-06`, `I9-LIC-07` |
| I9-R44 reproducible harness | `I9-PERF-01`..`I9-PERF-09` |
| I9-R45 recorded budgets | `I9-PERF-02`..`I9-PERF-08`, `I9-PERF-10`, `I9-PERF-14`..`I9-PERF-16` |
| I9-R46 no performance theatre | `I9-PERF-11`..`I9-PERF-13` |
| I9-R47 version 1.0.0 gate | `I9-REL-01`, `I9-REL-02` |
| I9-R48 release documentation | `I9-REL-03`, `I9-DIST-08` |
| I9-R49 separate release decision | `I9-REL-04` |
| I9-R50 security and privacy review | `I9-BOUND-04`..`I9-BOUND-08`, `I9-BOUND-11`..`I9-BOUND-14`, `I9-ARCH-13`, `I9-SCHEMA-10`, `I9-LIC-08` |
| I9-R51 accepted behaviour stable | `I9-REG-01`..`I9-REG-04`, `I9-ACCEPT-*` |
| I9-R52 no new external/global effects | `I9-BOUND-01`..`I9-BOUND-03`, `I9-BOUND-07`, `I9-BOUND-09`, `I9-ACCEPT-*` |
| I9-R53 honest limits | `I9-BOUND-10` |
| I9-R54 read-only run audit | `I9-AUDIT-01`..`I9-AUDIT-07` |
| I9-R55 explicit archive recovery | `I9-ARCH-17` |
| I9-R56 accepted external effects | `I9-ACCEPT-01`..`I9-ACCEPT-08`, `I9-ACCEPT-10`..`I9-ACCEPT-16`, `I9-ACCEPT-20`..`I9-ACCEPT-23`, `I9-ACCEPT-30`..`I9-ACCEPT-33` |

## 1. Parity ledger and inventory

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-PAR-01 | The ledger is strict schema v1 with `upstream` and `rows`; every row has `id`, `surface_key`, `kind`, `matrix`, `disposition`, `requirement`, `source`, `evidence`, `owner` and either `probe` or `human_review`; unknown fields fail. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-schema` |
| I9-PAR-02 | The upstream records OpenSpec 2.2.0 commit `f1cd852f…` and registry SHA-256 `c58d3c5e…`. | [product.md](product.md#parity-ledger-and-the-10-claim) | `i9-par-pin` |
| I9-PAR-03 | Row IDs and `surface_key` values are unique and use the canonical grammar: command path, `--flag`, `#default.<name>`, `#env:<NAME>`, `#json`, `#exit`, `#effect:<name>`; ordering is command/subcommand, kind then key. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-order` |
| I9-PAR-04 | Disposition is exactly `implemented-pass`, `implemented-divergence`, `approved-safety-divergence` or `not-required-1.0`; no `pending`/`unknown`/`TBD` disposition exists. | [product.md](product.md#parity-ledger-and-the-10-claim) | `i9-par-enum` |
| I9-PAR-05 | Every row names a requirement, source anchor or registry entry, evidence locator, matrix row and one owner. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-fields` |
| I9-PAR-06 | The inventory check maps every registry command/subcommand/flag to exactly one row of the matching kind, fails on missing/duplicate/orphan keys, and fails when the registry file hash differs from `upstream.registry_sha256`. | [product.md](product.md#parity-ledger-and-the-10-claim) | `i9-par-registry` |
| I9-PAR-07 | Every matrix row ID appears in at least one ledger `matrix` value and every ledger `matrix` value exists in the matrix; the check verifies both directions. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-crossref` |
| I9-PAR-08 | A required row without a real evidence locator fails; no `pending` state can be committed. | [proof.md](proof.md#gates) | `i9-par-no-evidence` |
| I9-PAR-09 | Canonical path: active change `parity-ledger.json` before consolidation, `pentapro/proof/parity-ledger.json` after; the check fails if both or neither exist and tests the transition. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-path` |
| I9-PAR-10 | Release notes and docs claim parity only from the ledger; approved divergences and limits are named. | [product.md](product.md#parity-ledger-and-the-10-claim) | `i9-par-claim` |
| I9-PAR-11 | Defaults, environment variables, JSON shapes, exits and filesystem effects carry a probe at `pentapro/proof/parity-probes.json` or an explicit `human_review` with reviewer/reason; the test executes every probe and fails on missing/malformed/mismatch. | [project.md](project.md#parity-ledger-and-inventory-check) | `i9-par-probe` |
| I9-PAR-12 | Accepted I4/I5/I6 external surfaces are inventoried with their accepted evidence, not treated as gaps or violations. | [product.md](product.md#cross-cutting-contract) | `i9-par-accepted` |
| I9-PAR-13 | The ledger and matrix are the only surface inventory; no hand-maintained duplicate command list is authoritative. | [project.md](project.md#release-and-performance-records) | `i9-par-single` |

## 2. Reading, showing, validation and aliases

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-READ-01 | `list` defaults to active changes. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-list-default` |
| I9-READ-02 | `--specs` lists specs; `--changes` lists changes; `--archived`/`--all` follow the pinned sets. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-list-classes` |
| I9-READ-03 | `--sort recent|name` applies the pinned ordering and tie-break. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-list-sort` |
| I9-READ-04 | `--json` and `--store` match the pinned shape and selected root. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-list-json` |
| I9-READ-05 | Empty projects, dot directories, archives, control-character sanitisation and task/progress counts match the ledger. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-list-edge` |
| I9-READ-06 | `show` resolves a change or spec and supports `--type`. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-show-type` |
| I9-READ-07 | Noninteractive ambiguity fails with the pinned diagnostic; `--no-interactive` never prompts. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-show-ambiguous` |
| I9-READ-08 | `--deltas-only`, `--requirements-only`, `--diff`, `--requirements` and `--no-scenarios` match the pinned projections. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-show-projections` |
| I9-READ-09 | `--requirement`/`-r`, `--json` and `--store` match the pinned selection/output. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-show-requirement` |
| I9-READ-10 | Missing items, unknown types and unsafe roots fail with the pinned exit class. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-show-fail` |
| I9-READ-11 | `validate` validates one item and reports the pinned per-item result. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-item` |
| I9-READ-12 | `--all`, `--changes`, `--specs` and `--archived` select the pinned aggregate sets. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-sets` |
| I9-READ-13 | `--type change|spec`, `--report full|findings`, `--strict`, `--json`, `--concurrency` and `--no-interactive` match the ledger. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-flags` |
| I9-READ-14 | Aggregate ordering, per-item results, JSON shape and exit status match the pinned contract. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-aggregate` |
| I9-READ-15 | Validation never writes or repairs a file. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-readonly` |
| I9-READ-16 | `change list|show` preserves pinned deprecated behaviour, `--long` and projections. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-alias-change-read` |
| I9-READ-17 | `change validate` keeps per-item `--strict`/`--json`/`--no-interactive` semantics. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-alias-change-val` |
| I9-READ-18 | `spec list|show` preserves pinned deprecated behaviour and projections. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-alias-spec-read` |
| I9-READ-19 | `spec validate` keeps per-item semantics. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-alias-spec-val` |
| I9-READ-20 | Deprecation text does not change stdout parsing, JSON or exit status. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-alias-output` |
| I9-READ-21 | `validate --store` selects the pinned store and does not change the validation result contract. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-val-store` |

## 3. Delta model

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-DELTA-01 | The parser recognises `ADDED`, `MODIFIED`, `REMOVED` and `RENAMED` operations. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-delta-ops` |
| I9-DELTA-02 | Requirement and scenario identity, ordering and headings follow the pinned contract. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-identity` |
| I9-DELTA-03 | Unmentioned requirements/scenarios are preserved; a modification cannot silently drop one. | [product.md](product.md#reading-showing-validation-and-deltas) | `i9-delta-preserve` |
| I9-DELTA-04 | Malformed headings, missing scenarios and unknown content produce precise diagnostics. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-malformed` |
| I9-DELTA-05 | Duplicate operations, missing targets and conflicting modifications fail before any write. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-conflict` |
| I9-DELTA-06 | Rename collisions and ambiguous source/target identities fail closed. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-rename` |
| I9-DELTA-07 | Unknown or unsupported delta operations fail with a bounded diagnostic; they are not guessed. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-unknown` |
| I9-DELTA-08 | Invalid deltas leave the tree byte-identical. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-nowrite` |
| I9-DELTA-09 | The same delta model is used by validation and archive; no second interpretation exists. | [project.md](project.md#delta-and-archive-engine) | `i9-delta-shared` |
| I9-DELTA-10 | Capability creation/retirement and an empty main spec follow the pinned oracle behaviour captured before implementation. | [process.md](process.md#decisions-approved-before-implementation) | `i9-delta-capability` |
| I9-DELTA-11 | `RENAMED` updates references/identity exactly as the pinned oracle requires; no local invention. | [process.md](process.md#decisions-approved-before-implementation) | `i9-delta-rename-ref` |
| I9-DELTA-12 | `new change` default schema resolution and an incomplete-change definition for archive follow explicit captured rows. | [process.md](process.md#decisions-approved-before-implementation) | `i9-delta-defaults` |
| I9-DELTA-13 | `--no-validate` combined with `--skip-specs` has one captured, tested interaction; it is never guessed. | [process.md](process.md#decisions-approved-before-implementation) | `i9-delta-flags` |

## 4. Change creation and archive

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-NEW-01 | `new change <name>` creates the pinned OpenSpec change structure for the schema. | [product.md](product.md#change-creation-and-archive) | `i9-new-structure` |
| I9-NEW-02 | `--description`, `--goal`, `--schema`, `--json` and `--store` are applied per the ledger. | [product.md](product.md#change-creation-and-archive) | `i9-new-flags` |
| I9-NEW-03 | Invalid names, collisions, traversal, unsafe roots and existing destinations fail without partial writes. | [product.md](product.md#change-creation-and-archive) | `i9-new-safe` |
| I9-NEW-04 | A missing/invalid schema fails with the pinned diagnostic. | [product.md](product.md#change-creation-and-archive) | `i9-new-schema` |
| I9-NEW-05 | Native `pentapro new` and compat `new change` remain distinct. | [product.md](product.md#change-creation-and-archive) | `i9-new-native` |
| I9-NEW-06 | `new change --store` selects the pinned store without changing the created structure or safety rules. | [product.md](product.md#change-creation-and-archive) | `i9-new-store` |
| I9-ARCH-01 | Archive refuses unknown, incomplete or invalid changes unless the pinned flags allow otherwise. | [product.md](product.md#change-creation-and-archive) | `i9-arch-validate` |
| I9-ARCH-02 | `--no-validate` skips validation explicitly; it is never implicit. | [product.md](product.md#change-creation-and-archive) | `i9-arch-noval` |
| I9-ARCH-03 | `--skip-specs` archives without updating main specs. | [product.md](product.md#change-creation-and-archive) | `i9-arch-skip` |
| I9-ARCH-04 | `--yes`/`-y` follows the pinned prompt gate; noninteractive ambiguity fails. | [product.md](product.md#change-creation-and-archive) | `i9-arch-yes` |
| I9-ARCH-05 | The archive entry uses the pinned dated naming and layout. | [product.md](product.md#change-creation-and-archive) | `i9-arch-layout` |
| I9-ARCH-06 | Main-spec consolidation applies the validated deltas and preserves unaffected content. | [product.md](product.md#change-creation-and-archive) | `i9-arch-consolidate` |
| I9-ARCH-07 | Conflicting/ambiguous operations are refused; no requirement or scenario is silently lost. | [product.md](product.md#change-creation-and-archive) | `i9-arch-loss` |
| I9-ARCH-08 | A staged or interrupted write reports the exact partial/uncertain state and residual temp paths. | [production.md](production.md#support-and-recovery) | `i9-arch-partial` |
| I9-ARCH-09 | Refusal or failure leaves the pre-archive tree byte-identical unless a documented partial effect exists. | [product.md](product.md#change-creation-and-archive) | `i9-arch-refusal` |
| I9-ARCH-10 | Human/JSON output, warnings, progress handling and exit status match the ledger. | [product.md](product.md#change-creation-and-archive) | `i9-arch-output` |
| I9-ARCH-11 | Archive performs no Git mutation, network call, model call or global write. | [product.md](product.md#cross-cutting-contract) | `i9-arch-bound` |
| I9-ARCH-12 | Re-archiving an already archived change fails with the pinned diagnostic. | [product.md](product.md#change-creation-and-archive) | `i9-arch-idempotency` |
| I9-ARCH-13 | Unsafe/symlinked/hard-linked managed targets are refused. | [project.md](project.md#security-privacy-and-containment) | `i9-arch-unsafe` |
| I9-ARCH-14 | Archive holds `.pentapro-engine.lock` for the whole transaction; a concurrent writer fails with the accepted lock diagnostic and never interleaves. | [project.md](project.md#delta-and-archive-engine) | `i9-arch-lock` |
| I9-ARCH-15 | A durable `.pentapro/archive/<transaction>/journal.json` with per-target before/after hashes and backups is created for every archive, or archive refuses. | [product.md](product.md#change-creation-and-archive) | `i9-arch-journal` |
| I9-ARCH-16 | Mid-transaction failure injection leaves the journal and exact applied set; success removes the transaction directory. | [proof.md](proof.md#planned-verification) | `i9-arch-crash` |
| I9-ARCH-17 | `archive recover --transaction <id> --action rollback|complete` validates hashes and restores/completes only matching actions; no automatic recovery. | [product.md](product.md#change-creation-and-archive) | `i9-arch-recover` |
| I9-ARCH-18 | Capability creation/retirement, empty main spec and `RENAMED` reference updates follow captured rows. | [process.md](process.md#decisions-approved-before-implementation) | `i9-arch-capability` |
| I9-ARCH-19 | `archive --store` selects the pinned store and preserves the same lock/journal/safety rules. | [product.md](product.md#change-creation-and-archive) | `i9-arch-store` |

## 5. Workflow artifacts and schemas

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-FLOW-01 | `status --change <id>` reports the selected change's artifact states. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-status-one` |
| I9-FLOW-02 | `status --all` reports all changes in the pinned order. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-status-all` |
| I9-FLOW-03 | `--schema`, `--json` and `--store` select and format per the ledger. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-status-flags` |
| I9-FLOW-04 | States (`ready`, `blocked`, `done`, `skipped`), dependency order and exit status match the pinned contract. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-status-states` |
| I9-FLOW-05 | `instructions <artifact>`, `apply` and `archive` emit the pinned enriched instructions. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-instr-artifact` |
| I9-FLOW-06 | `--change`, `--schema`, `--json` and `--store` match the ledger; instructions are never executed. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-instr-flags` |
| I9-FLOW-07 | `instructions` performs no model, network or host call. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-instr-bound` |
| I9-FLOW-08 | `templates` resolves every artifact template path in pinned order. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-templates` |
| I9-FLOW-09 | `templates --json` and missing/unsafe path diagnostics match the ledger. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-templates-flags` |
| I9-FLOW-10 | `schemas` lists built-in, project and applicable user schemas with origin and descriptions. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schemas-list` |
| I9-FLOW-11 | `schemas --json`/`--store` and empty/unsafe cases match the ledger. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schemas-flags` |
| I9-SCHEMA-01 | `schema which` resolves with the pinned precedence and reports origin. | [project.md](project.md#schema-workflow-and-template-engine) | `i9-schema-which` |
| I9-SCHEMA-02 | `schema which --all` lists all applicable origins. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-which-all` |
| I9-SCHEMA-03 | `schema validate` checks structure and templates; `--verbose`/`--json` match the ledger. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-validate` |
| I9-SCHEMA-04 | Cycles, missing dependencies/templates and invalid artifact declarations fail closed. | [project.md](project.md#schema-workflow-and-template-engine) | `i9-schema-invalid` |
| I9-SCHEMA-05 | `schema fork` copies an existing schema to the project with pinned structure. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-fork` |
| I9-SCHEMA-06 | `schema fork --force` backs up or refuses safely; no partial schema is published. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-fork-force` |
| I9-SCHEMA-07 | `schema init` creates a project-local schema with description/artifacts/default options. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-init` |
| I9-SCHEMA-08 | `--default`/`--no-default` follows the pinned conflict and selection rules. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-default` |
| I9-SCHEMA-09 | Schema writes stay project-local; no global schema directory is touched. | [project.md](project.md#schema-workflow-and-template-engine) | `i9-schema-scope` |
| I9-SCHEMA-10 | Unsafe paths, collisions and interrupted writes fail without partial publication. | [project.md](project.md#security-privacy-and-containment) | `i9-schema-unsafe` |
| I9-SCHEMA-11 | `schema.yaml` accepts the pinned fields (`name`, `version`, `description`, `artifacts`, `apply`). | [project.md](project.md#schema-workflow-and-template-engine) | `i9-schema-format` |
| I9-SCHEMA-12 | Template resolution never executes a template and refuses missing/non-regular paths. | [project.md](project.md#schema-workflow-and-template-engine) | `i9-schema-template` |
| I9-SCHEMA-13 | All schema commands use the facade JSON/human/exit contract. | [product.md](product.md#output-and-exit-parity) | `i9-schema-output` |
| I9-SCHEMA-14 | `schema init --force` follows the pinned overwrite/backup rule and leaves no partial schema. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-init-force` |
| I9-SCHEMA-15 | `schema fork` accepts the pinned optional destination name and rejects collisions/traversal. | [product.md](product.md#workflow-artifacts-and-schemas) | `i9-schema-fork-dest` |

## 6. Root context and diagnostics

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-ROOT-01 | `context` prints the working context for the resolved root. | [product.md](product.md#root-context-and-diagnostics) | `i9-context-root` |
| I9-ROOT-02 | `--store` selects the pinned store and `--json` matches the ledger. | [product.md](product.md#root-context-and-diagnostics) | `i9-context-store` |
| I9-ROOT-03 | `--code-workspace` writes only the requested workspace file. | [product.md](product.md#root-context-and-diagnostics) | `i9-context-workspace` |
| I9-ROOT-04 | `--force` follows the pinned overwrite rule; unsafe/escaping destinations fail. | [product.md](product.md#root-context-and-diagnostics) | `i9-context-force` |
| I9-ROOT-05 | Without `--code-workspace`, `context` is read-only. | [product.md](product.md#root-context-and-diagnostics) | `i9-context-readonly` |
| I9-ROOT-06 | `doctor` reports relationship health, missing/invalid references and fixes. | [product.md](product.md#root-context-and-diagnostics) | `i9-doctor` |
| I9-ROOT-07 | `doctor --store`/`--json` match the ledger. | [product.md](product.md#root-context-and-diagnostics) | `i9-doctor-flags` |
| I9-ROOT-08 | `doctor` never repairs, writes or changes root selection. | [product.md](product.md#root-context-and-diagnostics) | `i9-doctor-readonly` |
| I9-ROOT-09 | New commands honour accepted root/store precedence and never select a different repository silently. | [project.md](project.md#root-context-and-diagnostics) | `i9-root-precedence` |
| I9-ROOT-10 | External store references remain read-only context unless the pinned command explicitly writes. | [project.md](project.md#security-privacy-and-containment) | `i9-root-external` |
| I9-ROOT-11 | Symlinked/escaping managed paths are refused. | [project.md](project.md#security-privacy-and-containment) | `i9-root-unsafe` |

## 7. Interactive view

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-VIEW-01 | `view` enters the interactive dashboard on a TTY and restores the terminal on normal exit. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-tty` |
| I9-VIEW-02 | Selection/navigation follows the pinned interaction and deterministic ordering. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-nav` |
| I9-VIEW-03 | Quit/cancel exits cleanly and does not mutate project files. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-cancel` |
| I9-VIEW-04 | Empty and single-item states render without panic or malformed output. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-empty` |
| I9-VIEW-05 | Terminal width/height and resize are handled or bounded; output is not corrupted. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-size` |
| I9-VIEW-06 | `--store` selects the resolved store. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-store` |
| I9-VIEW-07 | Non-TTY keeps the deterministic static view. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-static` |
| I9-VIEW-08 | `--no-color` suppresses ANSI while preserving content/order. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-nocolor` |
| I9-VIEW-09 | View performs no model, network or host call. | [product.md](product.md#cross-cutting-contract) | `i9-view-bound` |
| I9-VIEW-10 | Terminal restoration also happens on error/interrupt paths observed by the PTY test. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-view-restore` |
| I9-VIEW-11 | The `crossterm` dependency or the approved static-only divergence is recorded. | [process.md](process.md#decisions-approved-before-implementation) | `i9-view-dep` |

## 8. Existing surface completion

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-INIT-01 | Project `init` completes `--tools` selection and the 87-id integration catalog. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-tools` |
| I9-INIT-02 | `--language`, `--profile`, `--no-animation` follow the ledger. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-flags` |
| I9-INIT-03 | `--force` follows the pinned overwrite/preserve rule. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-force` |
| I9-INIT-04 | Copilot-cloud and its negation follow the pinned behaviour. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-copilot` |
| I9-INIT-05 | `update --dry-run` and `--json` match the pinned plan/output and never write on dry-run. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-update-plan` |
| I9-INIT-06 | Re-running init/update preserves custom instructions, files and accepted records. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-preserve` |
| I9-INIT-07 | Project scope only; global scope is refused with `unsupported_global_scope`. | [process.md](process.md#decisions-approved-before-implementation) | `i9-init-scope` |
| I9-INIT-08 | Legacy project migrations follow the pinned behaviour within the project. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-init-legacy` |
| I9-EXIST-01 | Completion scripts/`__complete` cover every new command, subcommand, alias and flag. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-completion-cover` |
| I9-EXIST-02 | Completion install/uninstall, markers, backups and shell detection remain unchanged. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-completion-install` |
| I9-EXIST-03 | `config path|list|get|set|unset|reset|profile` preserve accepted behaviour. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-config` |
| I9-EXIST-04 | `config edit` returns `unsupported_editor_launch`; `config path` gives the location. | [process.md](process.md#decisions-approved-before-implementation) | `i9-config-edit` |
| I9-EXIST-05 | `version --check` performs no network call and reports the documented status. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-version-check` |
| I9-EXIST-06 | `install [version]` refuses before download/subprocess/write and names alternatives. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-install-refuse` |
| I9-EXIST-07 | `feedback` performs no network/browser/process/write and returns the documented refusal. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-feedback` |
| I9-EXIST-08 | `openspec` instructions work through the documented alias; no second binary is installed. | [process.md](process.md#decisions-approved-before-implementation) | `i9-openspec-alias` |
| I9-EXIST-09 | All new/completed commands use the accepted JSON/human/exit contract. | [product.md](product.md#output-and-exit-parity) | `i9-output-contract` |
| I9-EXIST-10 | JSON contains no ANSI and diagnostics stay on stderr. | [product.md](product.md#output-and-exit-parity) | `i9-output-ansi` |
| I9-EXIST-11 | `version --json` preserves the pinned shape and does not perform a network call. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-version-json` |
| I9-EXIST-12 | `feedback --body` is covered by the offline refusal and never sends or stores the body. | [product.md](product.md#existing-surface-completion-and-safety-divergences) | `i9-feedback-body` |

## 8b. Accepted I4/I5/I6 surfaces

These rows inventory accepted behavior. They are not gaps and I9 does not reimplement them; they are reproduced as regression evidence so the ledger has no unaccounted external surface.

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-ACCEPT-01 | `store setup` including `--path`, `--init-git`, `--no-init-git`, `--remote` and `--json` keeps accepted I4 behavior. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-setup` |
| I9-ACCEPT-02 | `store register` keeps its accepted path/id/`--yes`/`--json` behavior. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-register` |
| I9-ACCEPT-03 | `store unregister` forgets a registration without deleting files. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-unregister` |
| I9-ACCEPT-04 | `store remove` with `--yes` deletes the local folder as accepted. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-remove` |
| I9-ACCEPT-05 | `store list`/`ls --json` keeps accepted output/order. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-list` |
| I9-ACCEPT-06 | `store doctor [id] --json` keeps accepted diagnostics. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-doctor` |
| I9-ACCEPT-07 | The accepted global store-registry write and scoped `git init`/initial commit from `store setup --init-git` remain unchanged. | [I4 production](../archive/2026-12-04_engine-stores-worksets/production.md) | `i9-accept-store-global` |
| I9-ACCEPT-08 | Store root/selection and legacy `project.md`/registry preservation remain unchanged. | [I4 matrix](../archive/2026-12-04_engine-stores-worksets/oracle-matrix.md) | `i9-accept-store-root` |
| I9-ACCEPT-10 | `workset create` with `--member`, `--tool` and `--json` keeps accepted behavior. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-create` |
| I9-ACCEPT-11 | `workset list`/`ls --json` keeps accepted output/order. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-list` |
| I9-ACCEPT-12 | `workset open` with `--tool` keeps its accepted opener-spawn effect. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-open` |
| I9-ACCEPT-13 | `workset remove` with `--yes` never touches member folders. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-remove` |
| I9-ACCEPT-14 | The accepted global `worksets.yaml` state remains unchanged. | [I5 production](../archive/2026-12-05_engine-extended-parity/production.md) | `i9-accept-workset-state` |
| I9-ACCEPT-15 | `workset open` `.code-workspace` output keeps accepted content/path behavior. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-workspace` |
| I9-ACCEPT-16 | Workset member resolution, invalid paths and noninteractive selection remain unchanged. | [I5 matrix](../archive/2026-12-05_engine-extended-parity/oracle-matrix.md) | `i9-accept-workset-resolution` |
| I9-ACCEPT-20 | Pinned OPSX instruction assets (`propose`, `explore`, `apply`, `update`, `sync`, `archive`) remain host-executed skill content, not Engine CLI commands. | [I5 project](../archive/2026-12-05_engine-extended-parity/project.md) | `i9-accept-opsx-core` |
| I9-ACCEPT-21 | Optional OPSX assets (`new`, `continue`, `ff`, `bulk-archive`, `verify`, `onboard`) remain skill content. | [I5 project](../archive/2026-12-05_engine-extended-parity/project.md) | `i9-accept-opsx-optional` |
| I9-ACCEPT-22 | Host execution of OPSX instructions is outside the Engine and remains `unverified` by it. | [I8 product](../archive/2026-12-09_engine-host-automation/product.md) | `i9-accept-opsx-host` |
| I9-ACCEPT-23 | Pinned instruction assets are not rewritten by I9. | [I5 project](../archive/2026-12-05_engine-extended-parity/project.md) | `i9-accept-opsx-assets` |
| I9-ACCEPT-30 | Completion install/uninstall keeps its accepted marked shell-profile edit, completion script/backup in the user completion directory and backup behavior. | [I5 production](../archive/2026-12-05_engine-extended-parity/production.md) | `i9-accept-completion` |
| I9-ACCEPT-31 | Project `init`/`update` keeps the accepted `projects.json` and profile-migration effects. | [I5 production](../archive/2026-12-05_engine-extended-parity/production.md) | `i9-accept-projects` |
| I9-ACCEPT-32 | Global `config`/profile keeps its accepted atomic 0600 write behavior. | [I5 production](../archive/2026-12-05_engine-extended-parity/production.md) | `i9-accept-config` |
| I9-ACCEPT-33 | `receipt exec` keeps its accepted explicit-argv subprocess behavior. | [I6 production](../archive/2026-12-07_engine-task-state/production.md) | `i9-accept-receipt-exec` |

## 9. Native process audit

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-AUDIT-01 | `audit report --run <id>` is read-only and requires one existing run. | [product.md](product.md#process-audit) | `i9-audit-scope` |
| I9-AUDIT-02 | The report composes state, gates, tasks, invocations, metrics and failures from existing records. | [product.md](product.md#process-audit) | `i9-audit-compose` |
| I9-AUDIT-03 | Requested/observed model, effort, timestamps and usage remain distinct; missing values are `unknown`. | [product.md](product.md#process-audit) | `i9-audit-unknown` |
| I9-AUDIT-04 | The report never fabricates events, usage, timestamps or terminal outcomes. | [product.md](product.md#process-audit) | `i9-audit-honest` |
| I9-AUDIT-05 | It scans only the requested run; no cross-run aggregation or history rewrite. | [product.md](product.md#process-audit) | `i9-audit-bounded` |
| I9-AUDIT-06 | JSON/human output and exit status follow the native envelope. | [product.md](product.md#cross-cutting-contract) | `i9-audit-output` |
| I9-AUDIT-07 | No network, model, host or write effect. | [product.md](product.md#process-audit) | `i9-audit-bound` |

## 10. Cross-platform certification

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-XPLAT-01 | Linux x86_64 (`x86_64-unknown-linux-gnu`, `ubuntu-24.04`) passes the native build, full suite and CLI journeys on its runner. | [production.md](production.md#platform-matrix) | `i9-xplat-linux` |
| I9-XPLAT-02 | macOS arm64 (`aarch64-apple-darwin`, `macos-14` with an `uname -m` arm64 assertion; a replacement arm64 image is recorded if needed) passes the native build, full suite and CLI journeys. | [production.md](production.md#platform-matrix) | `i9-xplat-macos` |
| I9-XPLAT-03 | Windows x86_64 (`x86_64-pc-windows-msvc`, `windows-2022`) passes the native build, full suite and CLI journeys on its runner. | [production.md](production.md#platform-matrix) | `i9-xplat-windows` |
| I9-XPLAT-04 | Build-only (Linux aarch64, macOS x86_64) and roadmap (Windows aarch64) targets are labelled and never certified; the §8.1 narrowing is an approved divergence. | [production.md](production.md#platform-matrix) | `i9-xplat-tiers` |
| I9-XPLAT-05 | Home/XDG/AppData and config/data paths match the platform table. | [production.md](production.md#platform-behaviour) | `i9-xplat-paths` |
| I9-XPLAT-06 | File modes/ACL behaviour is documented and tested; no false `0600` claim on Windows. | [production.md](production.md#platform-behaviour) | `i9-xplat-modes` |
| I9-XPLAT-07 | Symlink/hard-link/reparse checks are tested per platform. | [production.md](production.md#platform-behaviour) | `i9-xplat-links` |
| I9-XPLAT-08 | Atomic replace and interrupted-write reporting follow the platform rules. | [production.md](production.md#platform-behaviour) | `i9-xplat-rename` |
| I9-XPLAT-09 | The accepted exclusive lock file (I6 semantics) is used for archive; a concurrent writer fails with the accepted diagnostic, and platform lock limits are documented. | [production.md](production.md#platform-behaviour) | `i9-xplat-locks` |
| I9-XPLAT-10 | Process-group/process-tree behavior for `receipt exec` is documented and tested or explicitly limited. | [production.md](production.md#platform-behaviour) | `i9-xplat-process` |
| I9-XPLAT-11 | Completion install paths and unsupported shells are platform-aware. | [production.md](production.md#platform-behaviour) | `i9-xplat-completion` |
| I9-XPLAT-12 | Editor/opener invocation is safe and platform-aware; no shell injection. | [production.md](production.md#platform-behaviour) | `i9-xplat-editor` |
| I9-XPLAT-13 | CRLF input is accepted and output stability is documented. | [production.md](production.md#platform-behaviour) | `i9-xplat-crlf` |
| I9-XPLAT-14 | Every platform claim records OS, architecture, toolchain, commit and CI run. | [proof.md](proof.md#what-must-be-proven) | `i9-xplat-evidence` |
| I9-XPLAT-15 | Unavailable/skipped jobs stay unavailable and never become certified. | [production.md](production.md#ci-and-toolchain) | `i9-xplat-honesty` |

## 11. Distribution, licensing and SBOM

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-DIST-01 | Each certified target builds a `--release --locked` artifact. | [production.md](production.md#distribution) | `i9-dist-build` |
| I9-DIST-02 | `SHA256SUMS` covers every artifact and is verified before install. | [production.md](production.md#distribution) | `i9-dist-checksum` |
| I9-DIST-03 | Artifact names and the manifest record version, target, commit, toolchain and profile; determinism covers names/metadata/checksums/SBOM, not byte-identical binaries unless a double-build comparison passes. | [production.md](production.md#distribution) | `i9-dist-provenance` |
| I9-DIST-04 | Install from source and from a built binary is documented and smoke-tested. | [production.md](production.md#install-upgrade-remove-and-rollback) | `i9-dist-install` |
| I9-DIST-05 | Upgrade replaces/verifies the binary and leaves project data untouched. | [production.md](production.md#install-upgrade-remove-and-rollback) | `i9-dist-upgrade` |
| I9-DIST-06 | Remove deletes only the binary; project data is never deleted. | [production.md](production.md#install-upgrade-remove-and-rollback) | `i9-dist-remove` |
| I9-DIST-07 | Rollback reinstalls the previous verified artifact and reads accepted formats. | [production.md](production.md#install-upgrade-remove-and-rollback) | `i9-dist-rollback` |
| I9-DIST-08 | Release notes and the compatibility matrix are generated from the ledger. | [production.md](production.md#distribution) | `i9-dist-notes` |
| I9-DIST-09 | No registry/marketplace publication happens without G-RELEASE authority. | [production.md](production.md#channels-and-authority) | `i9-dist-authority` |
| I9-DIST-10 | The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved; signed binaries require G-DIST evidence. | [production.md](production.md#channels-and-authority) | `i9-dist-macos` |
| I9-LIC-01 | The Engine remains MIT in source and distributed artifacts. | [production.md](production.md#licensing-and-sbom) | `i9-lic-mit` |
| I9-LIC-02 | The OpenSpec notice is preserved. | [production.md](production.md#licensing-and-sbom) | `i9-lic-openspec` |
| I9-LIC-03 | Third-party notices are complete for distributed artifacts. | [production.md](production.md#licensing-and-sbom) | `i9-lic-notices` |
| I9-LIC-04 | The dependency licence inventory is generated from the lockfile/metadata. | [production.md](production.md#licensing-and-sbom) | `i9-lic-inventory` |
| I9-LIC-05 | An unknown/missing licence fails the gate until an explicit developer disposition exists; no automated legal allow/deny list is claimed. | [production.md](production.md#licensing-and-sbom) | `i9-lic-unknown` |
| I9-LIC-06 | The SBOM is deterministic CycloneDX 1.5 JSON with a fixed serial from version+commit, no wall-clock timestamp, stable ordering and Engine/dependency data. | [production.md](production.md#licensing-and-sbom) | `i9-lic-sbom` |
| I9-LIC-07 | The SBOM is verified against the lockfile; no network dependency. | [production.md](production.md#licensing-and-sbom) | `i9-lic-sbom-lock` |
| I9-LIC-08 | No legal-compatibility ruling or relicensing is made. | [production.md](production.md#licensing-and-sbom) | `i9-lic-legal` |

## 12. Performance

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-PERF-01 | A reproducible harness measures the recorded scenarios with warm-up and repetitions. | [production.md](production.md#performance) | `i9-perf-harness` |
| I9-PERF-02 | Fresh-process `--version` is measured against the proposed p95 budget. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-version` |
| I9-PERF-03 | `list` on 100 changes/1,000 artifacts is measured cold and with OS cache. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-list` |
| I9-PERF-04 | `show` on a medium item is measured. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-show` |
| I9-PERF-05 | `validate --all` on 10,000 requirements/100 changes is measured against p95 ≤2 s. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-validate` |
| I9-PERF-06 | `status`/`task next` on 100 changes/1,000 artifacts is measured cold and warm. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-status` |
| I9-PERF-07 | Archive planning on a medium change is measured. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-archive` |
| I9-PERF-08 | Release binary size is measured per target against ≤25 MiB. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-size` |
| I9-PERF-09 | Every result records OS, CPU, memory, Rust, profile, commit and iterations. | [production.md](production.md#reference-environment) | `i9-perf-env` |
| I9-PERF-10 | Results report p50/p95, not a single sample. | [production.md](production.md#method) | `i9-perf-percentiles` |
| I9-PERF-11 | No universal speed/cost claim is made. | [production.md](production.md#performance) | `i9-perf-claim` |
| I9-PERF-12 | No optimization weakens correctness, safety or accepted behaviour. | [production.md](production.md#method) | `i9-perf-safe` |
| I9-PERF-13 | A benchmark dependency requires its own approval. | [process.md](process.md#decisions-approved-before-implementation) | `i9-perf-dep` |
| I9-PERF-14 | Peak RSS on the 10,000-requirement corpus is measured against ≤150 MiB. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-rss` |
| I9-PERF-15 | Bounded-parallelism gain and the ≥2× aspiration are measured/reported, not treated as 1.0 gates; no Engine cache is claimed. | [production.md](production.md#scenarios-and-budgets) | `i9-perf-parallel` |
| I9-PERF-16 | The Engine has no persistent cache in 1.0; the §9.2 cache-hit goal is an explicit design divergence and "warm" means OS file cache only. | [process.md](process.md#decisions-approved-before-implementation) | `i9-perf-cache` |

## 13. Release, regression and boundaries

| ID | Contract | Source anchor | Evidence |
| --- | --- | --- | --- |
| I9-REL-01 | Native version may report `1.0.0` as a candidate only after G-PARITY, G-XPLAT, G-DIST, G-LICENSE, G-PERF, G-VERIFY and G-REVIEW; a released 1.0 claim also requires G-ACCEPT, G-CLOSE and G-RELEASE. | [product.md](product.md#10-readiness-and-release-authority) | `i9-rel-version` |
| I9-REL-02 | Compat `version` continues to report target `2.2.0`. | [product.md](product.md#10-readiness-and-release-authority) | `i9-rel-compat-version` |
| I9-REL-03 | Release notes/capability matrix/known limits are prepared from evidence. | [product.md](product.md#10-readiness-and-release-authority) | `i9-rel-docs` |
| I9-REL-04 | Tag/release/publish/deploy/merge require separate G-RELEASE authority. | [production.md](production.md#release-procedure) | `i9-rel-authority` |
| I9-REG-01 | Full I1–I8 Rust suites remain green. | [proof.md](proof.md#what-must-be-proven) | `i9-reg-suite` |
| I9-REG-02 | Accepted native formats and records are unchanged. | [product.md](product.md#cross-cutting-contract) | `i9-reg-formats` |
| I9-REG-03 | Collection `scripts/verify.sh` passes after documentation changes. | [proof.md](proof.md#planned-verification) | `i9-reg-collection` |
| I9-REG-04 | No new native reinterpretation of `openspec/` or compat reinterpretation of `pentapro/`. | [project.md](project.md#data-and-formats) | `i9-reg-boundary` |
| I9-BOUND-01 | No command performs a network request. | [product.md](product.md#cross-cutting-contract) | `i9-bound-network` |
| I9-BOUND-02 | I9 adds no telemetry, model call or host dispatch; the accepted `workset open` opener spawn remains unchanged. | [product.md](product.md#cross-cutting-contract) | `i9-bound-external` |
| I9-BOUND-03 | I9 adds no Git mutation, credential access or deployment; the accepted `store setup --init-git` scoped Git effect and `receipt exec` remain unchanged. | [product.md](product.md#cross-cutting-contract) | `i9-bound-git` |
| I9-BOUND-04 | New I9 paths stay inside the selected root; escaping parents are refused. | [project.md](project.md#security-privacy-and-containment) | `i9-bound-path` |
| I9-BOUND-05 | Symlinked/hard-linked/non-regular managed files are refused. | [project.md](project.md#security-privacy-and-containment) | `i9-bound-links` |
| I9-BOUND-06 | Secrets, instruction bodies and environment values are not printed. | [project.md](project.md#security-privacy-and-containment) | `i9-bound-secrets` |
| I9-BOUND-07 | Output is deterministic and JSON has no ANSI. | [product.md](product.md#output-and-exit-parity) | `i9-bound-output` |
| I9-BOUND-08 | No record/template/instruction string is executed. | [project.md](project.md#architecture) | `i9-bound-exec` |
| I9-BOUND-09 | No new global/user-wide write beyond the accepted I4/I5/I6 effects inventoried in I9-ACCEPT-07/14/15/30/31/32; I9's own new writes stay project-contained. | [process.md](process.md#decisions-approved-before-implementation) | `i9-bound-global` |
| I9-BOUND-10 | Limits (semantics, identity, remote truth, legal, platform) are reported. | [product.md](product.md#cross-cutting-contract) | `i9-bound-limits` |
| I9-BOUND-11 | YAML/Markdown/spec parsing enforces bounded size, nesting, alias expansion and time and rejects duplicate keys where required. | [project.md](project.md#schema-workflow-and-template-engine) | `i9-bound-parser` |
| I9-BOUND-12 | Dependency advisory/supply-chain status for the approved dependency set is reviewed before G-DECISIONS and G-RELEASE. | [product.md](product.md#security-and-privacy-review) | `i9-bound-supply` |
| I9-BOUND-13 | Cross-project store/workset references remain read-only unless the pinned command writes; no silent repository switch. | [project.md](project.md#root-context-and-diagnostics) | `i9-bound-crossproject` |
| I9-BOUND-14 | New I9 archive/context/schema mutations are listed in the threat model; accepted external effects are excluded from the violation set. | [product.md](product.md#security-and-privacy-review) | `i9-bound-threat` |

## Decisions and divergences

| ID | Class | Decision / divergence |
| --- | --- | --- |
| I9-D-01 | Contract | Pin parity to OpenSpec 2.2.0 commit `f1cd852f…` and registry SHA-256 `c58d3c5e…`; no floating baseline. |
| I9-D-02 | Scope | Implement remaining offline project-scoped surfaces; disposition every unsafe/accepted/out-of-core row. |
| I9-D-03 | S (refusal) | `version --check`, `install` and `feedback` remain offline refusals; no self-update. |
| I9-D-04 | S (accepted) | New I9 writes are project-scoped; accepted I4/I5/I6 external effects remain unchanged (global config, store registry, worksets, completion profile, `projects.json`, `store setup --init-git`, `workset open`, `receipt exec`). |
| I9-D-05 | D | `config edit` remains `unsupported_editor_launch`. |
| I9-D-06 | Dependency | Add pinned `crossterm` with maintenance/security/MSRV evidence; otherwise static-only is an approved divergence. |
| I9-D-07 | Contract | Delta/archive with root lock, durable journal/backups, per-target hashes, explicit `archive recover` and partial-effect reporting. |
| I9-D-08 | Contract | Project-local `schema which|validate|fork|init`. |
| I9-D-09 | Contract | Preserve facade JSON/human/exit contract. |
| I9-D-10 | Contract | Certify Linux x86_64 (`x86_64-unknown-linux-gnu`), macOS arm64 (`aarch64-apple-darwin`) and Windows x86_64 (`x86_64-pc-windows-msvc`) on pinned runners; build-only/roadmap rows labelled; §8.1 narrowing explicit. |
| I9-D-11 | Contract | Source/Cargo and CI artifacts; no registry publication by default. |
| I9-D-12 | D | No second `openspec` binary; documented alias. |
| I9-D-13 | Contract | Lockfile licence inventory and deterministic CycloneDX 1.5 SBOM; no legal ruling. |
| I9-D-14 | Contract | Adopt §9.2 budgets on a named reference environment; measure RSS/parallelism/2× without making the last three hard gates. |
| I9-D-15 | Contract | Bump `Cargo.toml`/native `--version` to `1.0.0` as a candidate only after G-PARITY/G-XPLAT/G-DIST/G-LICENSE/G-PERF/G-VERIFY/G-REVIEW; a released 1.0 claim also requires G-ACCEPT, G-CLOSE and G-RELEASE. |
| I9-D-16 | O (authority) | Tag/release/publish/deploy/merge require G-RELEASE. |
| I9-D-17 | Contract | No new runtime dependency beyond `crossterm` without approval. |
| I9-D-18 | Contract | Implement read-only `audit report` for PP-15; skill usage only when observed. |
| I9-D-19 | Contract | Delta edge semantics captured from the pinned oracle before implementation; no local invention. |
| I9-D-20 | Contract | Canonical ledger selector/path/probe manifest. |
| I9-D-21 | Contract | Differential parity Linux/POSIX-only; macOS/Windows native journeys. |
| I9-D-22 | Contract | Accepted store/workset/OPSX surfaces inventoried as baseline/instruction assets, not reimplemented. |
| I9-D-23 | Contract | Security evidence has its own `security-i9` gate; the target §9.1 test-layer mapping is recorded, and BOUND/REG/AUDIT/REL rows are included in the relevant gate rows. |
| I9-D-24 | Contract | The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved; signed binaries require G-DIST evidence. |
| I9-D-25 | Contract | No persistent Engine cache in 1.0; "warm" means OS file cache only, and the §9.2 cache-hit goal is an explicit design divergence. |
| I9-DEF-01 | O | GUI, MCP server, softheca integration, new LLM/inference provider, IDE, mandatory SaaS and Git replacement remain outside 1.0 core. |
| I9-DEF-02 | O | Full policy engine, engine-driven dispatch, global model routing, persistent context cache and plugin API remain beyond 1.0; their partial rows are recorded above. |

## Gate traceability

| Gate | Required rows and evidence |
| --- | --- |
| G-SPEC-REVIEW | Reviewed contract snapshot, independent spec-review report, blocking findings resolved |
| G-DECISIONS | Explicit developer approval of I9-D-01..25 |
| G-IMPL | S1–S13 implementation and targeted tests |
| G-PARITY | `I9-PAR-*`, `I9-ACCEPT-*`, `I9-READ-*`, `I9-DELTA-*`, `I9-NEW-*`, `I9-ARCH-*`, `I9-FLOW-*`, `I9-SCHEMA-*`, `I9-ROOT-*`, `I9-VIEW-*`, `I9-INIT-*`, `I9-EXIST-*`; inventory/probe/cross-reference checks; no required row lacking evidence |
| G-XPLAT | `I9-XPLAT-*` with per-OS CI evidence |
| G-DIST | `I9-DIST-*` artifacts, checksums, install/upgrade/remove/rollback |
| G-LICENSE | `I9-LIC-*` notices, inventory, SBOM |
| G-PERF | `I9-PERF-*` measurements and environment |
| G-VERIFY | Independent verifier report on the fixed snapshot; includes `I9-BOUND-*`, `I9-REG-*`, `I9-AUDIT-*` and `I9-REL-*` evidence |
| G-REVIEW | Fresh independent reviewer report, blocking findings resolved |
| G-SECURITY | Threat-model report, parser/resource limits, dependency advisories, cross-project references and critical regression evidence (`I9-BOUND-11`..`I9-BOUND-14`) |
| G-ACCEPT | Explicit developer result acceptance and scope |
| G-CLOSE | Consolidation/archive/publication receipts |
| G-RELEASE | Separate explicit release authority and published identity |
