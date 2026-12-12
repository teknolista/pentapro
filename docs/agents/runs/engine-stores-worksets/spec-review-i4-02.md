# I4 specification re-review — factory_spec

- Invocation: `spec-i4-02` (attempt 2)
- Run: `engine-stores-worksets` (record version 4)
- Snapshot reviewed: `072ef3f544fca8099b4c56f802fd3b15cc2dcdcf89c0a71208e5a905cadac9b5`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Role: independent `factory_spec`; read-only review (this report is the only file written)
- Date: 2026-12-04
- Verdict: **changes required**
- Recommendation: resolve the two blocking residuals below, then re-review the corrected snapshot before G-SPEC. This is not implementation acceptance, developer acceptance, or publication authority.

## Scope and method

Re-read all corrected change artifacts, the roadmap, the accepted I1–I3 archive/conformance record, the current Rust source/tests (read-only), the run record, and the pinned OpenSpec 2.2.0 source at `/tmp/opencode/openspec-oracle` (HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean). Re-ran `run_state.snapshot('.')`.

Method: static source/document inspection plus a bounded read-only execution of the retained `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` evaluation programs. No Engine build, no `cargo test`, no oracle build, and no differential run were performed. The matrix correctly records that behavioral goldens are G-IMPL work (`oracle-matrix.md:9`).

Snapshot check: the helper returned exactly `072ef3f544fca8099b4c56f802fd3b15cc2dcdcf89c0a71208e5a905cadac9b5` and HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`. `git status --porcelain` showed only the expected contract edits and run records; `src/` and `test/` remain unchanged.

## Blocking findings

### BR-1 — I4-STORE-12's "exact order" still contradicts I4-STORE-11 for a missing or non-directory root

Severity: **blocking (contract contradiction on a destructive command).**

Evidence:

- `oracle-matrix.md:111` (I4-STORE-11) requires a missing store folder to become the warning `store_root_missing` and lists `i4-store-remove-missing-root`.
- `oracle-matrix.md:112` (I4-STORE-12) says the exact order is: registry lookup → `--yes` → inside the lock, `lstat` of the registered final path → **metadata presence/id** → root/home guard → nested-store guard → registry write → deletion. It does not include the pinned short-circuit that returns "missing" before metadata, or the non-directory refusal.
- Pinned source `src/core/store/operations.ts:906-950` does: `pathKind` → if `missing`, return `{exists:false}` (no metadata read); if not a directory, throw `store_remove_path_not_directory`; only then read metadata and compare ids.
- The taxonomy lists `store_remove_path_not_directory` (`oracle-matrix.md:167`), but the remove cases at `oracle-matrix.md:111` do not include a non-directory case, and the exact order in I4-STORE-12 omits the branch.

Why it blocks: following I4-STORE-12 literally would make a missing root fail in the metadata step (`store_remove_metadata_missing`) instead of the required warning, and a regular-file root fail as `invalid_store_metadata` instead of `store_remove_path_not_directory`. Both are in-scope, observable behaviors with existing/pre-existing cases (`i4-store-remove-missing-root`) and taxonomy entries.

Required change:

- Insert, between `lstat` and metadata, the pinned path-kind short-circuit: missing → `store_root_missing` warning and skip the remaining guards; non-directory → `store_remove_path_not_directory` and no deletion.
- Add an explicit `i4-store-remove-not-directory` case (and keep `i4-store-remove-missing-root`) to `oracle-matrix.md`/`proof.md`.
- State that the root/home/symlink guards apply only to an existing directory.

### BR-2 — I4-BOUND-01 still says the I2/I3 regression suite must stay green, contradicting the approved supersession

Severity: **blocking (test-integrity inconsistency).**

Evidence:

- `product.md:52-65` explicitly supersedes four protected `test/compat.rs` groups and says "This is not 'existing fixtures stay green'." `proof.md:9,75-84` repeats the superseded-fixture delta.
- `oracle-matrix.md:148` (I4-BOUND-01) still says "Regression suite I2/I3 must stay green" in the expected-observation column.
- The matrix is normative and "wins" over implementation convenience (`oracle-matrix.md:3`), so the row re-introduces the exact contradiction that B1 was meant to remove.

Why it blocks: an implementer or verifier can read the matrix and conclude that the four old assertions must remain green, which is impossible after the approved resolver substitution; attempting to satisfy both leads back to weakening or bypassing protected tests.

Required change:

- Rewrite the BOUND-01 expected observation to "all I2/I3 **item** assertions remain green; the four root-preflight groups listed in PRODUCT/PROOF are explicitly superseded and replaced by oracle-captured I4 fixtures."
- Optionally add the four test-group names to the BOUND-01 case column so the matrix is self-contained.

## Non-blocking findings

### NR-1 — N1 is fixed in the matrix but still contradicted in PROJECT and PRODUCTION

`oracle-matrix.md:61` correctly says a non-object global config reads defaults and warns nothing; only `SyntaxError` warns. But `project.md:86` still says "invalid JSON/non-object → defaults plus one warning per process", and `production.md:92` still says invalid global config "Reads as defaults with one warning". Correct both to distinguish syntax errors (one warning) from non-object JSON (silent defaults), or point to `I4-ENV-03`.

### NR-2 — Git probe environment scrubbing is described inconsistently

`oracle-matrix.md:63` correctly limits repository-location env-var removal to origin probing; pinned `src/core/store/git.ts:270-276` passes the cleaned env only to `gitOriginUrl`. But `project.md:158` says "Probe env removes `GIT_DIR`/`GIT_WORK_TREE`/related variables" (all probes), and `production.md:61` says all probes remove them. If the Engine scrubs all probes, `store doctor` facts under a `GIT_DIR` decoy will diverge from upstream; that would need a recorded divergence and doctor cases. Otherwise align the pillar text to origin-only.

### NR-3 — Divergence approval statuses are stale

`oracle-matrix.md:198` (I4-D-04) and `:203` (I4-D-09) say "developer approval pending"; `:205` (I4-D-11) says "developer approval required". `process.md:50-55` records all three as approved on 2026-12-04. Update the matrix owner/status cells so G-SPEC readers do not see a contradiction.

### NR-4 — Stale dependency/next-step wording remains

`change.md:11` says "Next: approve the evaluated YAML crate (`saphyr` recommended)", and `project.md:43`/`:68` still use "requires developer approval"/"If the developer declines", although `project.md:58` and `process.md:52` record the approval. Update the heading and next-step sentence to "approved/implemented pending G-SPEC".

### NR-5 — The ENG-010 term mapping references a non-existent row range

`oracle-matrix.md:42` says `I4-STORE-01..19`; the matrix has `I4-STORE-01..17`. Correct the range (or add the missing rows). This is a traceability defect, not a behavior gap.

### NR-6 — "Nearest ancestor repository root" remains in the precedence prose

`oracle-matrix.md:73` still calls the nearest ancestor a "repository root", while `I4-ROOT-04` (`:84`) correctly says no Git repository is required. Change the prose to "nearest ancestor directory" to prevent an implementer from requiring `.git`.

### NR-7 — Rerun `registry.registered` is still overgeneralized

`oracle-matrix.md:108` says "A rerun's `registry.registered` is false and `already_registered` true." Pinned `commitStoreRegistration` sets `registryUpdated` true when the observed remote changes even on a same-checkout rerun (`src/core/store/registry.ts:286-299`). The common no-change rerun is false/true; the remote-refresh rerun is true/true. Clarify or add a case.

### NR-8 — Environment-variable inventory omits the interactive predicate inputs

`I4-ENV-05` (`oracle-matrix.md:63`) lists the variables read in I4 but omits `OPEN_SPEC_INTERACTIVE` and `CI`, which the approved TTY predicate reads (`oracle-matrix.md:195`; `production.md:10`). Add them with "read only for the I4 refusal predicate".

### NR-9 — PRODUCTION's "Git index is not modified" is unqualified

`production.md:9` says no Git index is modified, but `store setup` intentionally runs `git add`/`commit` in the selected store (`I4-STORE-06`). Scope the statement to the PentaPRO repository / content outside the selected store, or explicitly except setup's store commit.

### NR-10 — Saphyr evaluation evidence is partly non-reproducible and contains an MSRV inaccuracy

`project.md:51` says "MSRV 1.65 with default features off"; the cached `saphyr 0.4.1` manifest declares `rust-version = "1.85.0"` (edition 2024). The project's own `rust-version = "1.100"` makes this non-blocking, but the claim should be corrected. The retained `/tmp/opencode/yaml-eval/src/main.rs` covers scalars, escapes, block, anchors, non-string keys, empty and comments; it does **not** exercise the claimed duplicate-key/merge/quoting/flow cases (the separate `/tmp/opencode/yaml-js/t.mjs` does). I re-ran both retained programs: the saphyr program produced the expected scalar/block/anchor/comment results, and the JS program produced the merge/quoted/flow baselines; the side-by-side duplicate/merge claims are supported by source inspection and saphyr's own tests (`tests/basic.rs:365-420`), not by a saved comparison. Save the evaluation outputs/cases or narrow the claim; the dependency is already approved and this does not block implementation.

### NR-11 — `store_metadata_invalid` taxonomy wording is ambiguous

`oracle-matrix.md:171` lists `invalid_store_metadata` and then says the literal `store_metadata_invalid` is the doctor's non-StoreError fallback. Both codes are reachable: `invalid_store_metadata` for YAML/parse `StoreError`s and `store_metadata_invalid` for non-StoreError fallbacks. Put both in the code list with their exact trigger, or state that the fallback is out of scope.

### NR-12 — Store group `--help` and retired-name claims need a small source check

`I4-STORE-15` (`oracle-matrix.md:115`) states "No retired `context-store` alias exists" and `I4-D-10` claims a supported-subset `--help`. I found no `context-store` alias in `src/`, and the group action tests support the claim; `--help` parity is explicitly deferred. No change required beyond keeping the proof case.

## Finding-by-finding disposition

| Prior finding | Disposition |
|---|---|
| **B1** superseded I2/I3 behavior | **Substantively resolved** in PRODUCT (`product.md:52-65`) and PROOF (`proof.md:9,75-84`); one normative matrix sentence remains — BR-2. |
| **B2** `store remove` safety contract | **Partially resolved**: exact codes/messages/channels, order, `unregister`, taxonomy and proof cases added; missing/non-directory short-circuit is still contradictory — BR-1. |
| **B3** ENG-010 parity mapping | **Resolved** (`oracle-matrix.md:36-51`; `product.md:7`); fix the `01..19` range typo (NR-5). |
| **B4** error taxonomy | **Resolved** for the in-scope surfaces; `store_metadata_invalid` wording remains minor (NR-11). |
| **B5** `store setup --remote` | **Resolved** (`oracle-matrix.md:116`; `product.md:33`; `production.md:31`). |
| **N1** global-config warning | Matrix fixed; PROJECT/PRODUCTION still stale — NR-1. |
| **N2** parser name | **Resolved** (`I4-D-03` names eemeli `yaml`). |
| **N3** register metadata/`--id` | **Resolved** (`oracle-matrix.md:109`). |
| **N4** rerun semantics | **Resolved** for the no-change case; remote-refresh nuance remains — NR-7. |
| **N5** ordering | **Resolved** (`I4-STORE-01`, `I4-D-08`, LC_ALL=C case). |
| **N6** nearest-root wording | Partially resolved; precedence prose still says "repository root" — NR-6. |
| **N7** JSON shapes/envelopes | **Resolved** (`I4-STORE-17`, `I4-WS-08`). |
| **N8** dependency analysis | **Resolved enough for approval**; MSRV/evidence corrections are non-blocking — NR-10. |
| **N9** setup pointer cases | **Resolved** (`I4-STORE-03`). |
| **N10** symlink policy | **Resolved** in principle (`I4-D-09`, PRODUCTION); approval status stale — NR-3; read/write scope should be stated consistently. |
| **N11** TTY predicate | **Resolved** (`I4-D-01`, `production.md:10`); env inventory gap — NR-8. |
| **N12** G-SPEC criteria | **Resolved** (`process.md:35`; `proof.md:12`). |
| **N13** lexical member paths | **Resolved** (`I4-WS-02`; `project.md` workset model). |
| **N14** `gitInitialized` pathspec | **Resolved** (`I4-STORE-06`). |

## Verified claims (spot checks)

- The corrected matrix's `I4-ENV-03` matches `src/core/global-config.ts:159-165,187-193`: non-object JSON is silent, syntax errors warn once.
- `I4-D-03` correctly names the pinned parser as the eemeli `yaml` package (`package.json:87`; `src/core/project-config.ts:3`; `store/foundation.ts:3`; `worksets.ts:3`).
- `I4-STORE-16` correctly separates metadata `--remote` from the registry's observed origin (`store/operations.ts:447-457,644-677`) and the existing-metadata refusal (`:430-439,508-512,639-643`).
- `I4-STORE-15`/`I4-WS-08` group surfaces match `src/cli/commands/store.ts:87-159` and `src/cli/commands/workset.ts:114-150`; the unknown/JSON/missing-subcommand behavior and group failure envelopes are accurate.
- `I4-MIG-05` matches the pinned old-data-dir tests (`test/commands/store.test.ts:1211-1232`) and the retired-name tests; the old `context-stores/` registry is ignored, not migrated.
- `I4-STORE-17` shapes match `src/commands/store.ts:121-203,391-635` and the command failure payloads at `:537,576,595,616`; `I4-WS-08` envelopes match `src/commands/workset.ts:255-257,329-331,484-502,549-551`.
- `I4-WS-02` lexical member resolution matches `src/commands/workset-input.ts:37-58` (path.resolve, no realpath).
- `I4-STORE-06` `gitInitialized` pathspec behavior matches `src/core/store/operations.ts:663-677` and `store/git.ts:80-99`.
- `I4-STORE-12` guard codes are present in the taxonomy (`oracle-matrix.md:183`) and in PROOF (`proof.md:67`); `unregister` remains available in the contract.
- `I4-D-01` TTY predicate matches `src/utils/interactive.ts`: stdin TTY, `OPEN_SPEC_INTERACTIVE=0` disables, presence of `CI` disables.
- `saphyr 0.4.1` metadata is accurate for license/edition/rust-version and dependencies; the cached crate has no `unsafe-libyaml`/C dependency path.
- The four superseded test groups named in PRODUCT/PROOF exist and currently assert the old exit-2 behavior (`test/compat.rs:121,224,234,259,319`); no test files were modified.

## Not run / unverified

- No Engine build (`cargo fmt`, `clippy`, `test`), no oracle build/execution, no `test/differential.py`, no permission/symlink/lock/Git experiments.
- No formal saphyr-vs-`yaml` diff for duplicate/merge/quote/flow; I only re-ran the retained evaluators and inspected saphyr's own tests.
- All S-row JSON/human/YAML/exit expectations remain source-derived until the G-IMPL oracle capture.
- Windows/macOS models, `GIT_DIR` doctor facts, leading-trailing-slash `lstat` behavior, and `$HOME` unset handling were not exercised.

## Deferrals, parity, dependency, and sequencing

- **Deferrals:** TTY prompts, `workset open`, `context`/root `doctor`/references, config writes, and `init`/`update` migrations are explicitly refused with owners. `workset open` and migrations are still part of the broadest inventory wording; the narrowed product claim (`product.md:7`) and term mapping make the limitation honest.
- **ENG-010:** the mapping is now honest: implemented rows, pinned-baseline absences (named bindings/scoped overrides/worktree), schema-only branch, and migration ownership. Fix the row-range typo.
- **Saphyr:** the approved dependency evaluation now covers license, dependencies, behavior, pre-1.0 risk, security, and cost, and the custom emitter is an explicit proof obligation. No blocking dependency gap remains; save the evaluation evidence and correct the MSRV line.
- **Sequencing/closure:** no implementation, acceptance, consolidation, archive, or publication is claimed. G-SPEC is correctly described as pending, with developer decisions and source-derived-matrix caveats. The run record is `CONTRACT`, G-SPEC pending. This review does not change that.

## Recommended disposition

1. Fix BR-1 in `oracle-matrix.md` and `proof.md` (missing/non-directory short-circuit plus the non-directory case).
2. Fix BR-2 in `oracle-matrix.md` so the BOUND-01 observation names the item suite and the four approved supersessions.
3. Apply the quick consistency corrections NR-1/NR-3/NR-4 (warning semantics, approval statuses, stale next-step) before or with the next snapshot; they do not need a third review unless the fixes change behavior.
4. Re-run `factory_spec` on the new fingerprint after BR-1/BR-2; only then consider G-SPEC. Implementation remains unauthorized until G-SPEC passes.

## PDSA

- **Plan:** independent re-review of the corrected contract against the prior B/N findings, pinned source, developer decisions, and proof/test integrity; no implementation.
- **Do:** read all corrected artifacts, re-ran the snapshot helper, checked the named source lines and tests, and re-ran the retained `/tmp` YAML evaluations.
- **Study:** B1/B3/B4/B5 are substantively fixed; B2 is close but its exact order still contradicts the missing/non-directory cases. The matrix also retains one sentence that reasserts the superseded regression suite. Several pillar/status residues remain non-blocking.
- **Act:** stopped before implementation, recorded the two blocking residuals and the non-blocking corrections here, and did not edit product files, source, tests, or shared run records. A corrected snapshot needs re-review.

## Lesson candidate (English, for the orchestrator)

- **Context/trigger:** a spec correction spread a behavior change across PRODUCT, PROOF and the matrix, but the normative matrix kept the old regression sentence and stale "approval pending" statuses in other pillars.
- **Observation/evidence:** `oracle-matrix.md:148` still says the I2/I3 regression suite must stay green while `product.md:52-65`/`proof.md:9,75-84` supersede four groups; `oracle-matrix.md:198,203,205` still say approval pending while `process.md:50-55` records approval.
- **Cause/confidence:** high confidence for this snapshot — multi-artifact corrections were applied to the primary sections but not to every normative restatement or status cell.
- **Correction/result:** require a final cross-artifact consistency pass that searches every restatement of the changed rule/status and updates it; include a checklist item for "old rule text" and "approval status" in the spec-review rerun.
- **Prevention/applicability:** applies to any increment whose correction changes a previously stated rule or decision; use it on the next corrected snapshot.
- **Limits/next check:** one case; verify on the next multi-pillar correction and retain independent re-review.

## Evidence inspected

- `pentapro/changes/engine-stores-worksets/{change,product,project,production,proof,process}.md`, `oracle-matrix.md`.
- `pentapro/process/engine-roadmap.md`; `docs/history/audits/engine-conformance-i1-i3.md`; accepted I1–I3 archive.
- `src/` and `test/` at the reviewed snapshot (not modified).
- `/tmp/opencode/openspec-oracle` at `f1cd852f…`: `src/core/{root-selection,planning-home,project-config,global-config,openspec-root,worksets,openers,file-state,id}.ts`; `src/core/store/{foundation,registry,operations,git,errors}.ts`; `src/commands/{store,workset,workset-input,validate,show,list}.ts`; `src/cli/{index.ts,commands/store.ts,commands/workset.ts}`; `test/commands/store.test.ts`; `package.json`.
- `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` (retained evaluation artifacts), and cached `saphyr-0.4.1` metadata.
- `docs/agents/runs/engine-stores-worksets/run.json` and `events.jsonl` (read-only).
- `run_state.snapshot('.')` matched the assigned fingerprint and HEAD.
