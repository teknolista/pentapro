# I4 specification confirmation review — factory_spec

- Invocation: `spec-i4-04` (attempt 4)
- Run: `engine-stores-worksets` (record version 6)
- Snapshot reviewed: `661f28eaab4a6a29f13bc061c4ce50e44426ca3a1e2c73179a01c563cf9bb971`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Role: independent `factory_spec`; read-only review (this report is the only file written)
- Date: 2026-12-04
- Verdict: **pass with non-blocking findings**
- Recommendation: G-SPEC may proceed on this snapshot; the non-blocking hardening notes below can be recorded or addressed during implementation without changing the contract's core behavior.

## Scope and method

Re-read the corrected change artifacts, `yaml-evaluation.md`, the accepted I1–I3 archive/conformance record, the current Rust source/tests (read-only), the run record, and the pinned OpenSpec 2.2.0 source at `/tmp/opencode/openspec-oracle` (HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean). Re-ran `run_state.snapshot('.')`, re-ran the retained `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` evaluators, and re-checked the `lstat` trailing-separator behavior. No Engine build, `cargo test`, oracle build, or differential run was performed.

Snapshot check: the helper returned exactly `661f28eaab4a6a29f13bc061c4ce50e44426ca3a1e2c73179a01c563cf9bb971` and HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`. `git status --porcelain` showed only the expected contract edits and run records; `src/` and `test/` remain unchanged.

## BR-1 — resolved

The corrected `I4-STORE-12` (`oracle-matrix.md:112`) now traces a coherent path:

1. Registry lookup (`store_not_found`) and `--yes` requirement.
2. Normalize the registered path by stripping trailing separators (root preserved; empty-after-strip is root).
3. `lstat` the normalized final component.
4. Missing → return "missing", later warning `store_root_missing`, skip all remaining guards.
5. Symlink (including dangling) → `store_remove_symlinked_root`, no follow.
6. Real non-directory → `store_remove_path_not_directory`.
7. Real directory → metadata presence/id → canonical root/home guard → nested-store guard → registry write → deletion.

This resolves the previous unreachable-symlink and missing/non-directory ordering defects. The trailing-separator requirement explicitly prevents `lstat("/path/link/")` from following the link, and the `i4-store-remove-safety-trailing-slash` case is present. `production.md:38` mirrors the same order and includes the missing/non-directory short-circuits. `proof.md:67` asserts the branch order and the trailing-separator case. The guard codes (`store_remove_symlinked_root`, `store_remove_unsafe_root`, `store_remove_unsafe_home`, `unsafe_managed_path`) remain in the taxonomy (`oracle-matrix.md:183`), and `store unregister` remains available.

## BR-2 — resolved

`oracle-matrix.md:148` now requires all I2/I3 **item** assertions to stay green and replaces only the four root-preflight groups named in PRODUCT with oracle-captured I4 fixtures under developer approval. `product.md:52-65`, `proof.md:9,75-84`, and `process.md:54` are consistent. No old "regression suite I2/I3 must stay green" or "all tests unchanged" claim remains.

## Residual items

- **N1:** fixed in the matrix (`oracle-matrix.md:61`), PROJECT (`project.md:86`) and PRODUCTION (`production.md:92`): syntax errors warn once; valid non-objects read silently as defaults.
- **N6:** fixed: "Nearest ancestor directory" (`oracle-matrix.md:73`), with ROOT-04 explicitly not requiring Git.
- **N8:** fixed: `saphyr` MSRV is 1.85 (`project.md:51`), and `yaml-evaluation.md` now records the exact retained saphyr output for duplicate/merge/quoted/flow/canonical cases (`yaml-evaluation.md:64-115`). The retained evaluator was rerun and matches the saved output.
- **N10:** fixed: `I4-D-09` is recorded as approved (`oracle-matrix.md:203`); PRODUCTION and PROJECT describe the managed-state symlink policy and read-only discovery scope.
- **Statuses:** fixed: `I4-D-04`/`D-09`/`D-11` record developer approval on 2026-12-04 (`oracle-matrix.md:198,203,205`).
- **Git wording:** fixed: origin-only env scrubbing (`project.md:158`; `production.md:61`) and the Git-index exception for setup's own commit (`production.md:9`).
- **ENV list:** fixed: `OPEN_SPEC_INTERACTIVE` and `CI` are included (`oracle-matrix.md:63`).
- **Rerun nuance:** fixed: same-backend and remote-refresh reruns are distinguished (`oracle-matrix.md:108`).
- **ENG-010 range:** fixed: `I4-STORE-01..17` (`oracle-matrix.md:42`).
- **Stale approval text:** fixed: `change.md:6,11`, `project.md:43`, and `product.md:65` now reflect the recorded 2026-12-04 approval.
- **D-08:** rephrased as a determinism guarantee under `LC_ALL=C`, not a claimed divergence/approval (`oracle-matrix.md:202`); this is coherent.
- **`git_location` comment:** fixed to "origin-probe scrub only" (`project.md:79`).

## Non-blocking findings

### NBR-1 — Path normalization stops at trailing separators; `.` components remain a hardening edge

`I4-STORE-12` strips trailing separators before `lstat`, which fixes the observed `/path/link/` bypass. A registry path such as `/path/link/.` (user-edited registry; `local_path` is a free string) still resolves through the symlink under `lstat`, because the final component is `.` rather than a link. The trust model states the registry is user-controlled and `remove --yes` is explicit authority (`production.md:100`), so this is not a blocking sandbox gap, but it is the same class of path-normalization edge. Consider rejecting `.`/`..` components for `store remove` or normalizing them lexically (without following the final symlink) and adding a case; do not weaken the trailing-separator control.

### NBR-2 — Windows volume-root normalization is modeled but not specified

The normalization rule says "strip trailing separators unless the path is a filesystem root; empty-after-strip is the root." For a Windows volume root (`C:\`), stripping would produce `C:` (drive-relative), so the "filesystem root" exception must be explicit in the platform model. I4 exercises Linux only (`I4-D-05`), so this is not a runtime gap, but the pure model should state how volume roots and UNC roots are recognized.

### NBR-3 — The YAML evaluator is retained outside the repository

`yaml-evaluation.md` embeds the exact saphyr output and describes the evaluator, but `/tmp/opencode/yaml-eval` is not versioned. The document is sufficient supporting evidence for the approved decision, and G-IMPL has the fixture/fuzz/emitter obligations; if the project wants the comparison reproducible later, copy the evaluator/commands into the evidence area or add the exact command and revision to the document. Not blocking.

### NBR-4 — `i4-store-remove-safety-missing` is a warning case, not a safety refusal

The case name in `I4-STORE-12` sits beside the root/home/symlink refusal cases, although a missing root is the warning path. It is harmless; rename or rely on `i4-store-remove-missing-root` for clarity. Not blocking.

## Verified claims (spot checks)

- `I4-STORE-12` branch order matches the required missing → symlink → real non-directory → real directory sequence; `production.md:38` mirrors it.
- `lstat` trailing-separator behavior was rechecked locally: `lstat("/path/link/")` follows a symlink-to-directory, while the contract normalizes before `lstat`.
- `I4-STORE-11`/`I4-STORE-12`/taxonomy/proof agree on `store_root_missing`, `store_remove_path_not_directory`, `store_remove_symlinked_root`, `store_remove_unsafe_root`, `store_remove_unsafe_home`, and `unregister` availability.
- BR-2 is consistent across matrix/product/proof/process; the four superseded test groups still exist in `test/compat.rs:121,224,234,259,319`, and no test/source file was modified.
- `yaml-evaluation.md` raw output matches the rerun retained saphyr evaluator (duplicate rejection, literal `<<`, quoted/flow/canonical mappings, emitter `---`); Node `yaml@2.8.3` output matches the document's baseline.
- `saphyr 0.4.1` metadata (MIT OR Apache-2.0, rust 1.85, no C/FFI) matches the cached manifest; `OPEN_SPEC_INTERACTIVE`/`CI` predicate matches `src/utils/interactive.ts`.
- `production.md:9` now scopes the Git-index exception to setup's own commit; `project.md:158`/`production.md:61` correctly limit env scrubbing to the origin probe.

## Not run / unverified

- No Engine `cargo fmt`/`clippy`/`test`, no oracle build/execution, no `test/differential.py`, no permission/lock/Git experiments.
- No formal saphyr-vs-`yaml` automated differential; the comparison remains manual/source-assisted as stated.
- The `.`/`..` and Windows volume-root normalization edges were not exercised by the Engine (no implementation exists); the trailing-separator `lstat` behavior was verified with a local filesystem probe.
- All S-row JSON/human/YAML/exit expectations remain source-derived until G-IMPL oracle capture.

## Deferrals, parity, dependency, sequencing

- **Deferrals:** TTY prompts, `workset open`, `context`/root `doctor`/references, config writes, and `init`/`update` migrations remain explicit refusals with owners; the narrowed product claim and ENG-010 term mapping are honest.
- **ENG-010:** implemented rows, pinned-baseline absences (named bindings/scoped overrides/worktree), schema-only branch, and migration ownership are explicit; the range is corrected.
- **Saphyr:** the approved dependency has license/dependency/security/cost/pre-1.0 analysis and retained evidence; the custom emitter remains a G-IMPL proof obligation.
- **Sequencing:** no implementation, acceptance, consolidation, archive, or publication is claimed. G-SPEC is pending; the run record is `CONTRACT` at v6. This review does not itself mark G-SPEC passed.

## PDSA

- **Plan:** independently confirm BR-1/BR-2 and the residual corrections, trace the destructive path from registry lookup to deletion, and check the YAML evidence.
- **Do:** read all corrected artifacts, re-ran the snapshot helper, re-ran the retained YAML evaluators, checked the pinned `assertSafeToDeleteStoreRoot`/`removeStore`, and probed `lstat` trailing separators.
- **Study:** BR-1 now has the correct branch precedence and trailing-separator normalization; PRODUCTION mirrors it; BR-2 and all residuals are fixed. Only non-blocking path-normalization/evidence portability notes remain.
- **Act:** stopped before implementation, recorded the non-blocking notes, and did not edit product files, source, tests, or shared run records.

## Lesson candidate (English, for the orchestrator)

- **Context/trigger:** a safety guard was corrected for a trailing-separator bypass; independent review checked the fix and looked for the same normalization class.
- **Observation/evidence:** `I4-STORE-12` now strips trailing separators before `lstat`, but `.` components (for example `/path/link/.`) still resolve through a symlink; Windows volume-root handling is only modeled.
- **Cause/confidence:** high confidence for the path-normalization class; the trust model makes the `.` case non-blocking here, but the pattern is reusable.
- **Correction/result:** specify normalization in terms of the guard's threat model, not only the observed bypass; add branch-order and path-shape cases (trailing separators, `.`/`..`, volume roots).
- **Prevention/applicability:** applies to destructive path guards and other canonicalization-sensitive validation chains; one case, reuse on future safety fixes.
- **Limits/next check:** user-controlled registry plus `--yes` is an explicit authority boundary; do not overstate this as a sandbox requirement.

## Evidence inspected

- `pentapro/changes/engine-stores-worksets/{change,product,project,production,proof,process}.md`, `oracle-matrix.md`, `yaml-evaluation.md`.
- `pentapro/process/engine-roadmap.md`; `docs/history/audits/engine-conformance-i1-i3.md`; accepted I1–I3 archive.
- `src/` and `test/` at the reviewed snapshot (not modified).
- `/tmp/opencode/openspec-oracle` at `f1cd852f…`: `src/core/store/operations.ts` (`assertSafeToDeleteStoreRoot`/`removeStore`), `src/core/root-selection.ts`, `src/core/store/{foundation,registry,git}.ts`, `src/core/{global-config,project-config,worksets,openers,file-state,id}.ts`, `src/commands/{store,workset,workset-input,validate,show,list}.ts`, `src/cli/{index.ts,commands/store.ts,commands/workset.ts}`, `src/utils/interactive.ts`, and relevant tests.
- `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` retained evaluators; cached `saphyr-0.4.1` metadata.
- `docs/agents/runs/engine-stores-worksets/run.json` and `events.jsonl` (read-only).
- `run_state.snapshot('.')` matched the assigned fingerprint and HEAD.
