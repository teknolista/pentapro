# I4 specification review — factory_spec

- Invocation: `spec-i4-01`
- Run: `engine-stores-worksets` (record version 2)
- Snapshot reviewed: `4015c7a405f0d052e408953b05284d8a00a9ed1b7904498f9d222519f78a6040`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Role: independent `factory_spec`; read-only review (this report is the only file written)
- Date: 2026-12-04
- Verdict: **changes required**
- Recommendation: **do not pass G-SPEC and do not start implementation** until the blocking findings below are resolved. This is a specification/readiness verdict, not acceptance.

## Scope and method

Reviewed the complete change (`change.md`, `product.md`, `project.md`, `production.md`, `proof.md`, `process.md`, `oracle-matrix.md`), the roadmap, the accepted I1–I3 archive and conformance table, the current Rust source/tests (read-only), the run record, and the pinned OpenSpec 2.2.0 source at `/tmp/opencode/openspec-oracle` (HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean).

Method: static source/document inspection with line-level spot checks; no Engine build, test, differential run, or upstream execution. The matrix itself states the same limitation at `oracle-matrix.md:9`, and proof correctly makes behavioral capture a G-IMPL prerequisite. All "verified" statements below mean source/document inspection, not executed behavior.

Snapshot check: `run_state.snapshot('.')` returned exactly the assigned fingerprint and HEAD. `git status --porcelain` showed only the expected contract edits and untracked change/run records; `src/` and `test/` are unchanged from HEAD.

## Blocking findings

### B1 — The proof claims I2/I3 fixtures stay green while I4 deliberately replaces their root preflight

Severity: **blocking (contradictory acceptance evidence / protected-test integrity).**

Evidence:

- `oracle-matrix.md:125` (I4-BOUND-01) requires the I4 resolver "instead of the I2 conservative preflight" for `list --specs`, `show ... --type spec`, and `validate ... --type spec`. `product.md:47` repeats the resolver substitution; `product.md:27` adds the new banner/JSON behavior.
- `proof.md:9` requires "I1–I3 behavior is unchanged ... existing fixtures stay green", and `proof.md:74` requires "Full existing suites ... I2/I3 fixtures ...".
- The existing accepted tests assert the behavior that I4 replaces:
  - `test/compat.rs:119-122`: malformed project config → exit 2, stderr `unsupported root selection`.
  - `test/compat.rs:216-235`: global config and `openspec/specs/.openspec-store` sentinel → exit 2, `unsupported root selection`, no mutation.
  - `test/compat.rs:257-259`: mode-zero `openspec/specs` → exit 2, `unsupported root selection`.
  - `test/compat.rs:318-319`: permission matrix for list/validate → exit 2, `unsupported root selection`.
- I3's accepted contract also declares these conservative refusals as deliberate (`archive/2026-12-02_openspec-validation/product.md`, I3-005 and the "Captured command precedence" section), so I4 is changing an accepted surface, not merely adding a flag.

Why it blocks: an implementer cannot satisfy both "use the I4 resolver" and "existing I2/I3 fixtures stay green". Passing G-IMPL would require either leaving the new root behavior unimplemented or changing protected tests without an explicit, recorded authorization and new expected outcomes. That is a test-integrity problem, not a cosmetic wording issue.

Required change (artifacts):

- Add an explicit "superseded I2/I3 behavior" subsection to `product.md` (near I4-R16) and `proof.md` (regression section), listing the affected tests/fixtures and their new expected results for the three bound commands. State that the I2/I3 conservative root preflight is intentionally replaced only for `list --specs`, `show ... --type spec`, and `validate ... --type spec`.
- State that the existing tests are updated under this change's authority with new oracle/behavioral fixtures, and that this change is a developer-visible compatibility change requiring acceptance. Do not rely on "existing fixtures stay green".
- Reconcile the I3 conformance/archive statements (or explicitly scope the change as superseding the I3 root-preflight divergence) so the conformance table does not claim unchanged behavior.
- Add differential cases for the superseded cases (malformed project config, invalid global config, store marker, symlinked/mode-zero roots) with I4 expected outcomes and channels.

### B2 — I4-STORE-12 / I4-D-04 safety guards are not implementable as specified

Severity: **blocking (safety-critical behavior lacks an observable contract).**

Evidence:

- `oracle-matrix.md:94` and `production.md:35` require `store remove` to refuse the filesystem root, `$HOME`, and a store root whose final component is a symlink, but specify no diagnostic code, target, message, fix, channel, exit status, or JSON/human shape.
- `project.md:132` only says the guards run before registry removal; `oracle-matrix.md:130-136` (the declared "codes in I4 scope") contains no code for these refusals.
- The only artifacts named are case IDs (`i4-store-remove-safety-root/home/symlink`), so implementation and verification must invent the observable result. Because this is an intentional divergence from upstream (`I4-D-04`), there is no oracle output to inherit.

Why it blocks: a destructive path cannot be specified by an adjective plus a test fixture name. Exact behavior also depends on unresolved definitions: canonical vs lexical filesystem root, canonical vs string home comparison, `lstat` of the final component vs following it, broken symlinks, and precedence relative to `--yes`, missing metadata, metadata-id mismatch, and nested-store refusal. Different choices produce different safety and different tests.

Required change (artifacts):

- Expand `I4-STORE-12` (and `I4-D-04`) with exact diagnostics: code(s), `target`, message intent, fix, exit 1, JSON null-shape (`{store:null,registry:null,files:null,status:[...]}`) and human `Error:`/`Fix:` rendering.
- Define the three guards precisely: canonicalized root equality; canonicalized home equality; final-component symlink detection; broken/relative paths; and ordering before the registry write. State whether `store unregister` remains available (it should).
- Add the new codes to the taxonomy in `oracle-matrix.md` §8 and to the proof negative/security cases. Record that these are Engine safety divergences, with owner and developer approval status.

### B3 — "Full ENG-010 parity" is claimed without mapping several ENG-010 terms, including branch/worktree and migration round trips

Severity: **blocking (parity claim cannot be supported by the matrix).**

Evidence:

- `product.md:7` states "Full ENG-010 parity at the pinned OpenSpec 2.2.0 baseline ... is the product goal."
- The original requirement inventory defines ENG-010 as "Stores/worksets, root resolution, bindings, scoped overrides, branch/worktree behavior and migration round trips" (`archive/2026-11-26_engine-foundation/product.md:20`; roadmap `engine-roadmap.md:26`).
- The matrix covers stores, worksets, root, environment, and preserved legacy layout, but has no row or explicit statement for "bindings", "scoped overrides", branch/worktree behavior, or migration round trips. `I4-STORE-01` only includes `branch?` in the registry schema; no CLI surface sets it (`grep branch` finds no `--branch` in the store commands), and pinned 2.2.0 has no worktree behavior in the reviewed source. `I4-MIG-04` (`oracle-matrix.md:119`) defers all `init`/`update` migrations to I5/other increments.

Why it blocks: an implementation could pass every matrix row and still not satisfy the product's stated ENG-010 claim. Conversely, if the pinned baseline has no such surface, the parity claim is substantially overstated. A spec reviewer cannot tell from the contract which interpretation is intended.

Required change (artifacts):

- Add a short "ENG-010 term mapping" section to `product.md`/`oracle-matrix.md` that maps each term (stores, worksets, root resolution, bindings, scoped overrides, branch, worktree, migration round trips) to a matrix row, a baseline finding ("not present in pinned 2.2.0"), or an explicit deferral with an owner.
- If branch/worktree/binding/scoped-override behavior exists in the pinned baseline, add rows and cases. If it does not, say so explicitly and narrow the claim to "ENG-010 noninteractive store/workset/root/env surface at the pinned baseline" rather than "full ENG-010 parity".
- Reconcile `I4-MIG-04` with "migration round trips": either state that only preservation is in I4 and migrations are owned by I5 with an explicit parity ledger entry, or move the required migration behavior into I4.

### B4 — The declared error taxonomy omits observable in-scope codes

Severity: **blocking (normative error contract is incomplete and internally inconsistent).**

Evidence:

- `oracle-matrix.md:130-136` is explicitly titled "Error taxonomy (codes in I4 scope)". It omits at least:
  - `invalid_store_registry` — the pinned parse/structure wrapper for a corrupt registry (`store/foundation.ts:165-183`), and `project.md:53` itself names it as one of the wrapper codes.
  - `store_metadata_missing` — emitted by `store doctor` (`store/operations.ts:1132-1140`).
  - `store_root_not_directory` — emitted by `store doctor` (`store/operations.ts:1114-1123`).
  - `store_metadata_invalid` — doctor fallback (`store/operations.ts:1160-1167`).
  - `unknown_store_subcommand`, `unknown_workset_subcommand`, and generic `store_error`/`workset_error` failure fallbacks (`src/cli/commands/store.ts:110-140`; `src/cli/commands/workset.ts:124-146`; `src/commands/store.ts:652-658`; `src/commands/workset.ts:256,330,550`).
  - New divergence code(s) for `unsupported_interactive_mode` and the B2 removal guards.
- `I4-STORE-01` and the proof cases include corrupt registry/state parsing, so missing `invalid_store_registry` is not an unreachable footnote.

Why it blocks: the matrix says it wins over implementation convenience, and the product promises pinned codes/targets/fixes. An implementer following §8 would either miss these codes or invent values, and the proof's "every D/O/X disposition explicit" cannot be checked against an incomplete list.

Required change (artifact): regenerate the taxonomy from the pinned source for the I4 surface, separate interactive-only/deferred codes from implemented codes, and include every code reachable from the matrix rows (including new divergence codes). Align `project.md:53` with the taxonomy.

### B5 — `store setup --remote` semantics and refusal are missing from the store rows

Severity: **blocking (material store behavior and a named error code are unowned).**

Evidence:

- `oracle-matrix.md:134` includes `store_remote_requires_hand_edit`, but no row says when it is emitted.
- Pinned behavior: `--remote` is written only into `.openspec-store/store.yaml`; the registry backend remote is the observed origin (or absent), not `--remote` (`store/operations.ts:447-457,644-651,663-677`). Supplying `--remote` when metadata already exists is refused with `store_remote_requires_hand_edit` (`store/operations.ts:430-439,508-512,639-643`).
- `I4-STORE-03` only mentions `--remote ""` → `store_remote_empty`; `I4-STORE-05`/`08` do not state where `--remote` lands or what the JSON `remotes` behavior is.

Why it blocks: this is user-visible, byte-sensitive parity (metadata vs registry) and a refusal path. An implementer could put the remote in the registry or silently overwrite metadata, and the matrix would not catch it.

Required change (artifact): add a store-setup remote row or expand `I4-STORE-03`/`05` with: `--remote` target (metadata only), registry behavior (observed origin only), existing-metadata refusal (`store_remote_requires_hand_edit`), `--remote ""` (`store_remote_empty`), and the human/JSON manifestation. Add `i4-store-setup-remote` and `i4-store-setup-remote-existing-metadata` cases to the backlog.

## Non-blocking findings

### N1 — Global-config divergence text contradicts its own parenthetical

`oracle-matrix.md:44` says invalid JSON **or a non-object** "warns once per process", then says the warning happens "only for a `SyntaxError`". Pinned `src/core/global-config.ts:159-165,187-193` returns defaults silently for a non-object and warns only for `SyntaxError`. Correct the text so `i4-env-config-nonobject` asserts no warning; keep `i4-env-config-invalid-json` for the syntax warning.

### N2 — I4-D-03 names the wrong upstream YAML parser

`oracle-matrix.md:148` says "js-yaml". Pinned source imports `yaml` (eemeli/yaml) in `src/core/project-config.ts:3`, `src/core/store/foundation.ts:3`, and `src/core/worksets.ts:3`; `package.json:87` declares `yaml ^2.8.3`. The divergence (parser technical detail) is reasonable, but the named library and therefore the likely error text/duplicate-key/YAML-version differences are wrong. Update D-03 and add parser-semantics fixtures (YAML 1.1 scalars, duplicate keys, merge keys, anchors) to the unit corpus.

### N3 — `store register` wording overstates metadata precedence and normalizes the inferred id

`oracle-matrix.md:91` says "Metadata id wins over `--id`" and "the kebab-cased folder basename". Pinned `src/core/store/operations.ts:794-812` raises `store_metadata_id_mismatch` when metadata and `--id` differ; it does not silently prefer metadata. `src/core/store/operations.ts:371-373` validates the basename as-is (`validateStoreId(path.basename(...))`); it is not kebab-cased/normalized. Reword to "when both are present they must match" and "the folder basename validated as a kebab id (not normalized)".

### N4 — "Rerun is a no-op (no new artifacts)" is too strong

`oracle-matrix.md:89` says an already-registered rerun has "no new artifacts". Pinned `setupPreparedStore` still calls `ensureOpenSpecRoot` on a rerun (`src/core/store/operations.ts:609-632`), so a missing config/dir is recreated; the `store_already_registered` info diagnostic is emitted only when `createdFiles.length === 0` (`:686-688`). Specify this edge or narrow the claim to "no anchor retrofit, no Git action by default".

### N5 — Registry persistence ordering depends on the writer, not the serializer

`oracle-matrix.md:83` says stores are "serialized sorted by id". Pinned `serializeStoreRegistryState` preserves the caller's object order (`src/core/store/foundation.ts:252-268`); sorting is done by `withRegisteredStore`/`withoutRegisteredStore` (`src/core/store/registry.ts:135-147,212-223`). Also `listStoreRegistryEntries` uses `localeCompare` (`foundation.ts:289-295`), which is locale-sensitive. The contract should require ASCII/codepoint ordering at every write and listing path, not just "sorted".

### N6 — "Repository root" is inaccurate for the nearest-root walk

`oracle-matrix.md:56` calls the nearest ancestor a "repository root". Pinned `findRepoPlanningRootSync` walks for any ancestor containing an `openspec/` directory (no `.git` requirement) (`src/core/planning-home.ts:59-63`). Use "nearest ancestor directory" to avoid an implementer requiring Git.

### N7 — Several JSON shapes and failure payloads are not specified

The matrix specifies exact shapes for `store list`, `store setup`, and `workset create/list/remove`, but not for:

- `store unregister`/`remove`: `{store, registry:{path,removed}, files:{deleted,deleted_path,left_on_disk}, status}` (`src/commands/store.ts:147-161`).
- `store doctor`: `{stores:[{id,root,metadata_path?,openspec_root,metadata,git,status}], status}` (`src/commands/store.ts:99-115,182-203`).
- Failure null-shapes for store/workset commands (`src/commands/store.ts:537,576,595,616`; `src/commands/workset.ts:256,330,550`).

Because JSON key order and one-document behavior are part of the contract, enumerate these or point to the exact source functions with a requirement to reproduce them. Add `i4-store-remove-json`, `i4-store-unregister-json`, `i4-store-doctor-json`, and failure-envelope cases.

### N8 — Dependency analysis is thinner than AGENTS.md requires

`project.md:43-57` proposes `serde_yaml_ng` 0.10 (MIT, rust-version 1.64) and correctly requires developer approval. It does not state maintenance status, transitive dependencies (`unsafe-libyaml` 0.2.11), security implications, or build/runtime cost; "no unsafe requirement from the engine" is misleading because the crate depends on an unsafe YAML port. Add those facts before approval. The approval itself is correctly recorded as a blocking implementation decision (`process.md:50-52`).

### N9 — Setup pointer-root refusal is missing from the setup cases

`I4-STORE-03` does not list the config-only pointer-root refusal that `product.md` I4-R10 promises. Pinned `prepareSetupPlan` calls `assertNotConfigOnlyPointerRoot` (`src/core/store/operations.ts:228-253,494`), producing `store_root_pointer_declared` or `invalid_store_pointer`. Add `i4-store-setup-pointer` / `i4-store-setup-pointer-invalid` to the row and backlog.

### N10 — Symlinked state and root-component policy is not fully recorded as a divergence

`production.md:67` says symlinked registry/metadata/workset paths are "rejected as unsafe", and `production.md:65` follows canonical paths. Those are additional safety behaviors beyond upstream (which mostly follows/replaces links) and are not in the I4-D table. Either add an X row or scope the statement to ENG-027-managed paths with exact diagnostics. Also state the expected outcome for a symlinked `openspec/specs` directory and symlinked start paths (the matrix names `i4-root-symlinked-start` but gives no expected observation). This overlaps accepted lesson LL-009.

### N11 — TTY detection for I4-D-01 is unspecified

`oracle-matrix.md:146` defines `unsupported_interactive_mode` for "a TTY" but not whether TTY means stdin, stdout, or both, or how `--json` and non-TTY combinations are classified. Upstream uses `isInteractive()`; the Engine should state the exact predicate so the exit-2 refusal is testable.

### N12 — G-SPEC should name the open decisions and behavioral-capture prerequisite

`process.md:35` and `proof.md:17` define G-SPEC as contract + matrix + review + findings, but do not require the dependency approval (`process.md:50-52`) or the D-04 safety decision (`process.md:53`). Add them as G-SPEC exit criteria (or explicit G-IMPL preconditions), and state that the matrix is source-derived until the oracle capture required by `proof.md` exists.

### N13 — Workset member paths are resolved lexically, not canonicalized

`oracle-matrix.md:105` says each member "resolves absolute"; pinned `resolveMemberFlag` uses `path.resolve(expandUserPath(rawPath))` and stores that lexical absolute path without `realpath` (`src/commands/workset-input.ts:37-58`). If the Engine canonicalizes symlinked member paths, `workset list`/state bytes will diverge. State "absolute lexical path (no realpath)" and add a member-symlink fixture.

### N14 — "For an initialized repo" in I4-STORE-06 is ambiguous

`oracle-matrix.md:88` says "for an initialized repo the pathspecs are `openspec` and `.openspec-store`, otherwise only files created by this run." Pinned conditional is `gitInitialized` (this run performed `git init`), not "any repository has a `.git`" (`src/core/store/operations.ts:663-677`; `src/core/store/git.ts:80-99`). Reword to "when this run initialized the repository" so a pre-existing repository keeps the created-files-only pathspec.

## Verified claims (source spot checks)

These source claims were checked and found materially accurate:

- `--store-path` is a hidden registered option and fails before registry access with `store_path_not_supported` (`src/cli/index.ts:31-40,479`; `src/core/root-selection.ts:427-439`).
- Root precedence and the qualifying walk: `--store`, nearest qualifying `openspec/` walk, real-root pointer warning, config-only pointer (`declared`), one-hop only, global `defaultStore`, registered-store hint, implicit policy (`src/core/root-selection.ts:286-358,368-416,442-500`; `src/core/planning-home.ts`; `src/core/project-config.ts:628-701`).
- Store root resolution order and codes (`invalid_store_id`, `no_registered_stores`, `unknown_store`, metadata/identity, `unhealthy_store_root`) (`src/core/root-selection.ts:147-270`).
- Global data/config directory precedence, including relative `XDG_*` and Windows fallbacks (`src/core/global-config.ts:63-137`).
- Registry/metadata schemas, strictness, legacy `repos` tolerance/drop, and store id kebab grammar (`src/core/store/foundation.ts:28-31,77-94,140-163,213-295`; `src/core/id.ts:5-33`).
- Store setup ordering: plan/classification, identity preflight, artifact creation (`openspec/`, `specs/`, `changes/`, `changes/archive/`, config template, `.gitkeep`, metadata), optional Git init/commit, registry last, rollback ledger (`src/core/store/operations.ts:459-728`; `src/core/openspec-root.ts:228-332`).
- Commit argv and index-preserving pathspec behavior (`src/core/store/git.ts:133-171`); probe bounds and `GIT_*` scrub (`:18-37,243-276`).
- Register conversion, `--yes`, no commit, metadata-id mismatch (`src/core/store/operations.ts:738-856`).
- Unregister/remove ordering, nested-store refusal, missing-root and failed-deletion warnings (`src/core/store/operations.ts:882-1048`).
- Doctor read-only facts and warning codes (`src/core/store/operations.ts:1082-1263`).
- Workset state path/schema, member validation, sorted emission, lock constants (25 ms/5 s/0600/token/no steal), atomic writes, remove behavior (`src/core/worksets.ts:35-97,104-221,236-357`; `src/core/file-state.ts:63-204`).
- Opener table (`code`, `cursor`, `claude`, `codex`), `OPENSPEC_ENABLE_CLI_AGENT_OPENERS=1`, `invalid_opener_config`, and tool enablement (`src/core/openers.ts:43-180`; `src/commands/workset-input.ts:75-129`).
- `list` implicit-root rule uses `cwd/openspec/project.md` (`src/cli/index.ts:485-494`); show/single `validate` allow implicit by default (`src/commands/show.ts:31`; `src/commands/validate.ts:113-117`).
- `validate` config read/parse pre-check codes and ordering (`src/commands/validate.ts:121-145`).
- `workset open --json` upstream rejection code `workset_open_json_unsupported` (`src/commands/workset.ts:338-346`).
- Existing tests do assert the I2/I3 conservative refusals (see B1) and the Rust `src/` has no I4 implementation yet.

## Unverified claims and checks not run

- All S-row behavior, JSON bytes, human text, exit codes, YAML bytes, file-tree effects, and banner channels remain source-derived. No OpenSpec oracle was built or executed; no Engine build was run.
- `cargo fmt`, `cargo clippy`, `cargo test`, `test/differential.py`, collection validators, and helper suites were not run in this review.
- Concurrency/lock behavior, permission-denied behavior, symlink edge cases, Git hooks/signing, and Windows/macOS models were not exercised.
- I did not verify that `serde_yaml_ng` can reproduce the `yaml` package's accepted-document behavior or byte serialization; that is an implementation/proof task, not established by the spec.
- I did not re-run the I1–I3 conformance checks; I only read the conformance table and accepted archives.

## Deferral assessment

- **Correctly out of I4 and explicitly refused:** TTY prompts (`I4-D-01`), `workset open` (`I4-D-02`), `context`/root `doctor`/references (`I4-D-06`), `config` writes, `init`/`update` migrations, completions/version/install/update, archive/apply, bulk validation, and telemetry/network (`I4-D-07`). These are visible in the surface ledger and non-goals, not silent omissions.
- **Needs reconciliation:** `workset open` and all TTY flows are inherently part of "worksets"/"interactive" parity; deferring them is honest only if the I4 claim is narrowed to the noninteractive surface. Likewise `init`/`update` migrations conflict with the ENG-010 phrase "migration round trips" unless the contract explicitly assigns them elsewhere.
- **Not required for I4 core:** `context`, root `doctor`, references/known-projects, and config writes are not needed to read `defaultStore`/`openers` or to resolve roots; hand-editing `config.json` is a reasonable documented limitation, but it should be stated as the user route for setting `defaultStore`.

## Dependency and authority checkpoints

- `serde_yaml_ng` 0.10 is present in the local Cargo cache; its manifest declares MIT and `rust-version = 1.64` (compatible with the repository's Rust requirement).
- Developer approval is still required and is correctly listed as an implementation blocker (`process.md:50-52`). The analysis is not yet sufficient for AGENTS.md's dependency rule (maintenance, transitive `unsafe-libyaml`, security, build/runtime cost). This is a documentation gap for the approval decision, not a reason to implement.
- `I4-D-04` (safety divergence) also needs explicit developer acceptance; it is listed at `process.md:53`, but the contract lacks the details in B2.

## Sequencing and closure

- The change does not start I5, does not modify source, and does not claim acceptance, consolidation, archive, or publication. `change.md:3`, `process.md:12`, and the run record (`state: CONTRACT`, G-SPEC pending) are consistent.
- G-SPEC is directionally correct but should be strengthened with the open decisions and the source-derived status of the matrix (N12). No separate I5 work is present in the change directory.
- The `process.md` review log is still empty; after this report the orchestrator should record `spec-i4-01` and the disposition.

## Recommended disposition

1. Resolve B1–B5 in the contract artifacts and add the corresponding cases to `proof.md`/`oracle-matrix.md`.
2. Have the developer explicitly decide the dependency approval and `I4-D-04`; record both in the change/run record.
3. Re-run `factory_spec` on the corrected snapshot (new fingerprint) before G-SPEC.
4. Only after G-SPEC, implement with RED/GREEN and behavioral oracle capture; do not treat this review or passing tests as acceptance.

## PDSA

- **Plan:** independently verify the I4 contract against the roadmap/ENG-010, the accepted I1–I3 baseline, the pinned upstream source, and the proof/authority gates; report only actionable readiness findings and do not implement.
- **Do:** inspected all change artifacts, source anchors, existing tests, run record, and pinned OpenSpec files; checked the snapshot; traced root/store/workset/config/cleanup paths.
- **Study:** source anchors are generally accurate and the security/mutation model is thoughtful, but the contract has a direct proof/test contradiction (B1), an under-specified destructive safety path (B2), an overbroad parity claim (B3), and an incomplete error/remote contract (B4/B5). These are contract defects, not implementation defects.
- **Act:** stopped before implementation, recorded the findings and required artifact changes here, and did not edit product files, source, tests, or run records. Re-review is required after correction.

## Lesson candidate (English, for the orchestrator)

- **Context/trigger:** I4 ENGINE spec review; the change claims full inventory parity and "existing fixtures stay green" while intentionally replacing an earlier accepted root-preflight surface.
- **Observation/evidence:** `product.md:7` and `proof.md:9,74` conflict with `oracle-matrix.md:125` and `test/compat.rs:119-122,216-235,257-259,318-319`; inventory terms (bindings/scoped overrides/branch/worktree/migration round trips) were not mapped to rows.
- **Cause/confidence:** high confidence for this snapshot — the spec was recovered from upstream source without a cross-check against the requirement inventory and the accepted test baseline.
- **Correction/result:** require a "superseded behavior + fixture delta" section for every increment that changes an earlier accepted surface, and map each inventory term to a row, a baseline absence, or an owned deferral before G-SPEC.
- **Prevention/applicability:** add this to the factory spec/review checklist for later increments; it applies whenever an increment changes a previously gated command or test expectation.
- **Limits/next check:** one case; verify on I5/I6 and retain the existing independent review gate.

## Evidence inspected

- `AGENTS.md`; `pentapro/process/engine-roadmap.md`; `docs/history/audits/engine-conformance-i1-i3.md`.
- `pentapro/changes/engine-stores-worksets/{change,product,project,production,proof,process}.md`, `oracle-matrix.md`.
- `pentapro/changes/archive/2026-11-26_engine-foundation/product.md` (ENG-010), `archive/2026-12-02_openspec-validation/{product,proof,spec-review}.md`.
- `src/` and `test/` at the reviewed snapshot (not modified).
- `/tmp/opencode/openspec-oracle` at `f1cd852f…`: `src/core/{root-selection,planning-home,project-config,global-config,openspec-root,worksets,openers,file-state,id}.ts`; `src/core/store/{foundation,registry,operations,git,errors}.ts`; `src/commands/{store,workset,workset-input,validate,show}.ts`; `src/cli/{index.ts,commands/store.ts,commands/workset.ts}`; `package.json`.
- `docs/agents/runs/engine-stores-worksets/run.json` and `events.jsonl` (read-only).
- `run_state.snapshot('.')` matched the assigned fingerprint and HEAD.
