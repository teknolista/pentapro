# I9 independent spec review — `spec-i9-01`

- Invocation: `spec-i9-01` (`factory-spec`, read-only)
- Run: `engine-full-parity`
- Reviewed snapshot: source `e944188151f9e6b5398d7fbaa07cca3f7a67701f46544ee99ab14cb1c473f48e`; change `2a102964f7b35cea6cd1a29d38dfa10bb9d65915ebbed3e0a3858dec589601ec`; HEAD `43f833fc8a73b323d7d1ecff79870ee0e5dd7224`
- Verdict: **FAIL** — correctable without redesign; several statements are contradicted by accepted I1–I8 behavior and two verification mechanisms cannot work as written.
- Registry SHA-256 verified at HEAD: `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`

The reviewer did not edit project files, run the oracle, run tests or publish. The orchestrator accepted the findings as valid and applied the blocking corrections as one batch.

## Blocking findings

### B1 — The global-write boundary is factually false

**Severity:** High.

`product.md` I9-R52 says writes stay inside the selected root/project “except ... the pinned global config command that already exists”; `process.md` I9-D-04 says global `config` is the only existing exception; `oracle-matrix.md` I9-BOUND-09 repeats it. Accepted behavior contradicts this:

- `src/compat/workset/mod.rs:3` — workset state lives under `<global data dir>/worksets/worksets.yaml`.
- `src/compat/store/operations.rs:305` — store setup commits a registration to the global store registry.
- `src/compat/integrations/mod.rs:55` — init/update write `projects.json`; the baseline records profile migration as a bounded global side effect.
- `pentapro/production/operations.md:36` — completion install/uninstall edits the user's shell profile; global `config` writes to the XDG config path; init/update write `projects.json`/profile migration.

Correction: replace “only existing exception” with an explicit accepted-write inventory (global `config`/profile, store registry, `worksets.yaml`/`.code-workspace`, completion install/uninstall shell-profile edits, init/update `projects.json`/profile migration); scope the prohibition to “no new global write in I9”; add ledger rows.

### B2 — “No Git mutation / no host dispatch” conflicts with accepted store setup, workset open and receipt exec

**Severity:** High.

I9-R52 and I9-BOUND-02/03 claim no Git mutation, host dispatch or subprocess; `project.md` says `receipt exec` is the only subprocess surface. Accepted behavior contradicts the absolute reading:

- `src/compat/store/setup.rs:221` implements `--init-git`; the accepted I4 matrix records `git init` and the initial commit.
- `src/compat/workset/cli.rs:745` (`launch_opener`) spawns an editor/agent; accepted I5 records `workset open`.
- `src/receipts.rs:82` (`exec`) runs an explicit subprocess.

Correction: scope to “no new Git mutation, host dispatch or subprocess surface beyond accepted I4 `store setup --init-git`/initial commit, I5 `workset open` opener spawn and I6 `receipt exec`”; add boundary rows/exclusions so verification tests accepted behavior rather than treating it as an I9 violation.

### B3 — Archive recovery and concurrency are insufficient for the claimed “no silent loss”

**Severity:** High.

I9-R14 promises a journal/backup for partial failure; `project.md` records a journal only when a PentaPro run exists and otherwise relies on in-memory/staged state. The matrix has no lock, no durable no-run journal, no per-target before/after hashes and no crash-recovery test. A crash after some main-spec writes leaves an uncertain tree; concurrent archives can interleave.

Correction: require a project/root advisory lock for the full archive transaction; a durable project-contained journal/backup for every archive (or refuse archive when it cannot be created); per-target before/after hashes; an explicit recovery procedure; failure-injection and concurrent-writer tests; capability creation/retirement and empty-main-spec behavior.

### B4 — The 1.0 version gate omits `G-LICENSE`

**Severity:** Medium-high.

I9-R47 and I9-D-15 omit `G-LICENSE` even though `proof.md` defines it as a 1.0-readiness gate and I9-R41–R43 require licensing/SBOM evidence. Correction: add `G-LICENSE` to the version gate in I9-R47, I9-D-15 and I9-REL-01.

### B5 — Ledger path sequencing makes the S1 inventory check fail during implementation

**Severity:** Medium-high.

`project.md` says the ledger lives in the change directory during implementation and moves to `pentapro/proof/parity-ledger.json` at consolidation, while `test/parity.rs` reads the consolidated path. S1–S13 cannot pass before consolidation; the check breaks after it. Correction: define one canonical path with an explicit transition, or author the ledger at the consolidated path from S1; fail if both/neither path exists; test the transition.

### B6 — The mechanical inventory check is not implementable or complete as specified

**Severity:** Medium-high.

I9-R1 requires rows for commands, subcommands, options, aliases, defaults, environment variables, JSON shapes, exit statuses and filesystem effects, but I9-R3/project design compare only registry command/subcommand/alias/flag, and rows have a free-text `surface` with no machine-readable selector. The registry contains no JSON/exit/default/env/fs metadata.

Correction: add a machine-readable `surface_key` (plus `kind`, `matrix`, `decision`) to every row; define matching and uniqueness; add a checked probe manifest for JSON/exit/filesystem effects; state which surfaces are human-reviewed and why; test matrix↔ledger cross-reference.

### B7 — OS family mapping claims coverage the matrix rows do not provide

**Severity:** Medium.

OS-10 `store`, OS-12 `workset` and OS-13 OPSX are mapped to rows that do not cover their subcommands or assets. The registry contains store/workset subcommands, aliases and flags with no explicit rows; OPSX workflows (`propose`, `explore`, `continue`, `ff`, `sync`, `bulk-archive`, `onboard`) have no rows.

Correction: add explicit accepted-I4/I5 store/workset rows; add OPSX instruction-asset rows or state they are outside the pinned CLI registry and owned by the skill collection with a source anchor; correct the OS mapping.

## Non-blocking findings

1. **N1** — I9-R31 promises a diagnostic the Engine cannot emit when a shell alias is missing. Reword to documentation plus `pentapro compat openspec` not faking success.
2. **N2** — `crossterm` decision lacks version, maintenance/security evidence and a post-approval fallback if PTY parity fails.
3. **N3** — SBOM determinism (serial/timestamp) and the “disallowed licence” policy are undefined.
4. **N4** — Performance reference environment is unnamed; archive execution is unbudgeted; §9.2 memory/cache/parallelism/2× goals are not dispositioned.
5. **N5** — Platform tiers mix build-only/roadmap; target triples and runner images are not pinned; §8.1 Linux aarch64/macOS x86_64 priorities are silently narrowed.
6. **N6** — Differential parity is Linux/POSIX-only but the target spec asks for Windows and POSIX coverage.
7. **N7** — Security review omits `new change`, YAML/Markdown resource limits, duplicate-key rejection, supply-chain and cross-project risks.
8. **N8** — Baseline range is stale: accepted I1 also contains ENG-030–034.
9. **N9** — I9-ARCH-08 link label says `product.md` but targets `production.md`.
10. **N10** — I9-R54 is placed before I9-R51–R53; note the append or reorder.
11. **N11** — “pending” contradicts the closed disposition enum; make empty evidence fail without a `pending` disposition.
12. **N12** — Matrix legend `S/D/O/P` has no explicit mapping to ledger disposition names.
13. **N13** — Several registry flags have no explicit matrix row (`validate --store`, `version --json`, `feedback --body`, `schema init --force`, `schema fork` optional destination, `archive --store`, `new change --store`).
14. **N14** — Hidden semantic decisions in delta/new/archive: default schema, RENAMED reference updates, capability creation/retirement, empty main spec, “incomplete” change, `--no-validate` + `--skip-specs`.
15. **N15** — `context --code-workspace` containment exception is ambiguous.
16. **N16** — Gate traceability to target §9.4 (G0–G7) and the run-record gate IDs is missing.
17. **N17** — Native `audit report` completion/help and the PP-15 skill-usage gap are unaddressed.
18. **N18** — Release script location and artifact-provenance (“no local paths/credentials”) claim need precision.
19. **N19** — “No installer edits shell profiles” conflicts with accepted completion install.
20. **N20** — “Starting implementation authorizes the full approved increment” is overbroad without restating G-SPEC-REVIEW/G-DECISIONS.

## Unresolved decisions or missing authority

1. Corrected global-write exception list (I9-D-04).
2. `crossterm` version/maintenance/security and post-approval fallback (I9-D-06).
3. Archive lock/journal/no-run recovery design (I9-D-07).
4. Platform scope reduction versus §8.1 (I9-D-10).
5. “Disallowed licence” policy and deterministic SBOM fields (I9-D-13).
6. Named reference environment and §9.2 memory/cache/parallelism/2× disposition (I9-D-14).
7. `G-LICENSE` in the 1.0 gate (I9-D-15).
8. Registry SHA-256 recorded before G-DECISIONS.
9. Store/workset scope: explicit rows or accepted-baseline reference.
10. OPSX scope: CLI surface, instruction asset or out of 1.0.
11. Differential platform scope.

No implementation, acceptance, consolidation, archive, commit, push, merge, release, tag or deployment authority is inferred by the review.

## Coverage and gaps

Inspected: the six contract records and matrix; accepted I8 change; accepted I1 product (ENG-001–034); baseline pillars; roadmap; target spec §3–§9; pinned registry; current compat routing; `src/compat/store`, `workset`, `git`, `openers`, `receipts`; run record and events; penta-pro and software-factory references.

Verified: HEAD and run-record snapshots; dispatch event; contract files untracked; registry SHA-256.

Could not verify: oracle behavior, CI runner availability, performance, SBOM generation, `crossterm`, Windows/macOS runtime. No tests run, no files mutated.

## PDSA summary

- **Plan:** reconstruct the intended I9 journey and compare it with the accepted baseline, target spec, pinned registry and current implementation.
- **Do:** inspected the six records, matrix, archives, target spec, registry, compat routing and relevant source; computed the registry hash.
- **Study:** structure strong, but absolute safety boundaries are factually wrong; archive recovery/concurrency under-specified; `G-LICENSE` missing from the 1.0 gate; ledger check not implementable without a machine-readable selector and a single canonical path; accepted store/workset/OPSX surfaces lack rows.
- **Act:** returned the complete blocking/non-blocking set; no correction because the role is read-only. Orchestrator should apply blocking corrections as one batch, re-run the change-basis spec gate and request one recheck.

## Lesson candidates

1. **Negative boundaries in incremental contracts must enumerate accepted exceptions.** Evidence: I9-R52/I9-D-04/I9-BOUND rows versus accepted I4/I5 effects. Cause confidence: high. Prevention: diff every absolute negative boundary against the accepted baseline and list exceptions.
2. **Mechanical ledgers need a machine-readable selector and a consolidation-independent path.** Evidence: free-text `surface`, path transition. Cause confidence: high. Prevention: prototype the inventory check against the real registry before approving a parity contract.
3. **High-risk mutation contracts must specify locking and durable recovery for the no-run case.** Evidence: run-scoped journal, no lock. Cause confidence: high. Prevention: mutation-surface checklist (lock, journal, backup, partial-effect report, crash test) at the spec-review gate.
