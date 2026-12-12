# I4 specification confirmation review — factory_spec

- Invocation: `spec-i4-03` (attempt 3)
- Run: `engine-stores-worksets` (record version 5)
- Snapshot reviewed: `a74900e25d8f750fc91f207961d7493d9410b509e34bf69ba761a973716dd693`, HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`
- Role: independent `factory_spec`; read-only review (this report is the only file written)
- Date: 2026-12-04
- Verdict: **changes required**
- Summary: BR-2 is resolved; BR-1 is **not** fully resolved. The missing/non-directory branches were added to the matrix and proof, but the remove-guard order is still internally wrong in the matrix and stale in PRODUCTION, and a trailing-separator path can bypass the approved symlink guard. The remaining residuals (N1/N6/N8/N10, statuses, Git wording, env list, rerun nuance) are fixed.

## Scope and method

Re-read the corrected change artifacts, `yaml-evaluation.md`, the accepted I1–I3 archive/conformance record, the current Rust source/tests (read-only), the run record, and the pinned OpenSpec 2.2.0 source at `/tmp/opencode/openspec-oracle` (HEAD `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean). Re-ran `run_state.snapshot('.')`. Performed a local `lstat` filesystem probe for the trailing-separator case. No Engine build, no `cargo test`, no oracle build, and no differential run.

Snapshot check: the helper returned exactly `a74900e25d8f750fc91f207961d7493d9410b509e34bf69ba761a973716dd693` and HEAD `5003a266d2f5f87b50e851510ef3f2f229ccfb42`. `git status --porcelain` showed only the expected contract edits and run records; `src/` and `test/` remain unchanged.

## Blocking findings

### BR-1 — The remove-guard order is still wrong or stale, and a trailing separator bypasses the symlink guard

Severity: **blocking (safety contract contradiction / unreachable guard).**

BR-1 has three concrete defects:

1. **The matrix checks "not a directory" before "symlink".** `oracle-matrix.md:112` orders: `lstat` → if missing → if **not a directory** → `store_remove_path_not_directory` → if **a symlink** → `store_remove_symlinked_root`. `lstat` reports a symlink as a non-directory, so the non-directory branch fires first and the approved symlink guard is unreachable for its own cases. Reorder to: missing → symlink (`lstat`) → non-directory (for a real non-symlink entry) → metadata/id → root/home → nested → registry write → deletion. Define the non-directory check so it does not consume symlinks.

2. **PRODUCTION still contains the old order.** `production.md:38` says: "registry lookup → `--yes` → `lstat` final path → metadata presence/id → canonical root/home guard → nested-store guard → registry write → deletion." It omits the missing/non-directory short-circuits and puts metadata before them, directly contradicting `I4-STORE-11` (`oracle-matrix.md:111`) and the matrix row. An implementer following PRODUCTION would produce `store_remove_metadata_missing`/`invalid_store_metadata` for missing/non-directory roots instead of the required warning/`store_remove_path_not_directory`. Update PRODUCTION to mirror the corrected matrix order exactly.

3. **Trailing separators bypass the `lstat` symlink guard.** The contract says `lstat` the registered final path. On Linux, `lstat("/path/link/")` follows a symlink-to-directory and reports a directory; I verified this with a local `lstat` probe. A hand-edited registry entry (the registry is user-controlled) with `local_path: /path/link/` therefore bypasses `store_remove_symlinked_root`, reaches metadata/root/home checks, and may delete through the link. The contract must normalize or reject trailing separators before the guard, and add a case such as `i4-store-remove-safety-trailing-slash`. If `remove` uses a path API that follows trailing separators, this is a destructive edge, not only a diagnostic mismatch.

The missing/non-directory additions themselves are correct: `I4-STORE-11` now covers the warning and `store_remove_path_not_directory`; the taxonomy (`oracle-matrix.md:167`) and proof (`proof.md:67`) include them; the cleanup cases are present. The guard codes are in the taxonomy (`oracle-matrix.md:183`) and `unregister` remains available.

Required change (artifacts):

- `oracle-matrix.md:112`: reorder the branches as above; state that missing/non-directory do not reach metadata; state symlink precedence.
- `production.md:38`: replace the old order with the matrix order including missing/non-directory and symlink precedence.
- `project.md:143`: the high-level "root/home/symlink" sentence is consistent but should point to the exact order; optional.
- Add the trailing-separator case and a normalization/rejection requirement to `I4-STORE-12`, PROOF D, and the capture backlog.

### BR-2 — Disposition: resolved

`oracle-matrix.md:148` now says all I2/I3 **item** assertions stay green and only the four root-preflight groups named in PRODUCT are replaced by oracle-captured I4 fixtures under developer approval. `product.md:52-65`, `proof.md:9,75-84`, and `process.md:54` are consistent. No remaining "regression suite I2/I3 must stay green" or "all tests unchanged" claim was found.

## Non-blocking findings

### NR-1 — `yaml-evaluation.md` is mostly accurate but not fully reproducible for the duplicate/merge/quoted/flow rows

The saved document is honest about being a "bounded feasibility experiment" and "manual and source-assisted" (`yaml-evaluation.md:3,64-66`). The retained `/tmp/opencode/yaml-eval/src/main.rs` covers scalars, escapes, block, anchors, non-string keys, empty/comments, but **not** duplicate keys, merge, quoted scalars or flow mappings; the duplicate/merge/quoted/flow claims in `yaml-evaluation.md:25-29` are supported by the separate JS evaluator and by saphyr's own tests/source, not by the retained Rust evaluator. Save those exact saphyr cases/outputs (or mark the rows source-assisted) and keep the limits section. The core claims I re-ran (YAML 1.2 `yes`/`on`, `0o17`/`0x1f`, anchors, block, comments) and the saphyr metadata/license/C-FFI/lockfile-audit analysis are sufficient for the approved dependency; no blocking gap.

### NR-2 — `I4-D-08` is recorded but absent from the developer-decision list

`oracle-matrix.md:202` records a deterministic codepoint/byte ordering divergence and says fixtures run under `LC_ALL=C` where behavior matches. `process.md:50-55` records the YAML/safety/supersession/deferral decisions but not D-08. Either record D-08 as accepted or state that it is not a divergence under the exercised locale (and retain the `i4-store-order-locale` evidence). This is a determinism/parity bookkeeping item, not a safety block.

### NR-3 — A stale `git_location` comment remains in the Env model

`project.md:79` comments `git_location: bool` as "scrub GIT_* location vars for probes" (all probes), while `project.md:158` and `production.md:61` now correctly limit scrubbing to the origin probe. Rename or re-comment the field (or remove it if only origin uses a local env). Documentation consistency only.

### NR-4 — The superseded-fixture paragraph still says "until the developer approves"

`product.md:65` says "Until the developer approves this supersession, G-SPEC cannot pass..." The approval is recorded in `process.md:54`; change to "The developer approved this supersession on 2026-12-04" or equivalent. The current sentence is no longer false (approval happened) but is stale and can confuse a G-SPEC reader.

### NR-5 — `I4-STORE-12` adds a "safety-missing" case that is not a safety refusal

`oracle-matrix.md:112` includes `i4-store-remove-safety-missing` alongside the root/home/symlink guards. A missing root is the warning path, not an unsafe-deletion refusal. It is harmless but could confuse the proof ledger; rename to `i4-store-remove-missing-root-guard` or rely on the existing `i4-store-remove-missing-root`.

## Finding-by-finding disposition

| Prior finding | Disposition |
|---|---|
| **BR-1** remove order | **Not fully resolved**: matrix symlink/non-directory precedence is wrong; PRODUCTION retains the old order; trailing separators bypass the symlink guard. |
| **BR-2** BOUND-01 regression | **Resolved** (`oracle-matrix.md:148`; PRODUCT/PROOF consistent). |
| **N1** global-config warning | **Fixed** in matrix (`:61`), PROJECT (`:86`) and PRODUCTION (`:92`). |
| **N2** parser name | **Resolved** (`I4-D-03` names eemeli `yaml`). |
| **N3** register metadata/`--id` | **Resolved** (`oracle-matrix.md:109`). |
| **N4** rerun semantics | **Resolved**, including the remote-refresh nuance (`oracle-matrix.md:108`). |
| **N5** ordering | **Resolved** (`I4-STORE-01`, `I4-D-08`, `LC_ALL=C` case); D-08 approval bookkeeping remains NR-2. |
| **N6** nearest-root wording | **Fixed**: "Nearest ancestor directory" (`oracle-matrix.md:73`). |
| **N7** JSON shapes/envelopes | **Resolved** (`I4-STORE-17`, `I4-WS-08`). |
| **N8** dependency analysis/evidence | **Sufficient for the approved dependency**; yaml-evaluation reproducibility gap is NR-1. |
| **N9** setup pointer cases | **Resolved** (`I4-STORE-03`). |
| **N10** symlink policy | **Resolved** in contract (`I4-D-09`, PRODUCTION); BR-1 trailing-separator guard remains. |
| **N11** TTY predicate | **Resolved** (`I4-D-01`, `production.md:10`); ENV-05 now lists `OPEN_SPEC_INTERACTIVE`/`CI`. |
| **N12** G-SPEC criteria | **Resolved** (`process.md:35`; `proof.md:12`). |
| **N13** lexical member paths | **Resolved** (`I4-WS-02`). |
| **N14** `gitInitialized` pathspec | **Resolved** (`I4-STORE-06`). |

## Verified claims (spot checks)

- BR-2 correction is present and consistent across `oracle-matrix.md:148`, `product.md:52-65`, `proof.md:9,75-84`, and `process.md:54`.
- `I4-STORE-11` now includes missing-root warning and `store_remove_path_not_directory`; the taxonomy and proof cases include both. `oracle-matrix.md:167,183` and `proof.md:67`.
- `I4-STORE-12` now includes the missing and non-directory short-circuits, but its branch order makes the symlink guard unreachable under `lstat` (BR-1).
- `production.md:38` is stale and still gives the old order (BR-1).
- `I4-ENV-03`/PROJECT/PRODUCTION now distinguish syntax errors (warning) from non-object JSON (silent).
- `I4-ENV-05` now includes `OPEN_SPEC_INTERACTIVE` and `CI`; the source predicate in `src/utils/interactive.ts` matches.
- `I4-D-04`, `I4-D-09`, `I4-D-11` statuses now record developer approval (`oracle-matrix.md:198,203,205`).
- `production.md:9` now scopes the Git-index exception to setup's own commit; `production.md:61`/`project.md:158` correctly limit env scrubbing to the origin probe.
- `I4-STORE-08` now distinguishes same-backend rerun (`registered:false`) from remote-refresh rerun (`registered:true`) (`oracle-matrix.md:108`).
- `yaml-evaluation.md` metadata matches the cached `saphyr 0.4.1` manifest (MIT OR Apache-2.0, rust 1.85, no C/FFI); the retained saphyr evaluator produced the expected scalar/block/anchor results, and the Node evaluator produced the duplicate/merge/quoted/flow baselines.
- `test/compat.rs` still contains the four old assertions (`:121,224,234,259,319`); no test/source files were modified by this review.

## Not run / unverified

- No Engine `cargo fmt`/`clippy`/`test`, no oracle build/execution, no `test/differential.py`, no permission/symlink/lock/Git experiments.
- No formal saphyr-vs-`yaml` automated differential; the retained saphyr evaluator does not include duplicate/merge/quoted/flow cases.
- The trailing-separator `lstat` behavior was verified with a local filesystem probe, but the eventual Engine deletion API's behavior with trailing separators was not executed.
- All S-row JSON/human/YAML/exit expectations remain source-derived until G-IMPL oracle capture.

## Deferrals, parity, dependency, sequencing

- **Deferrals:** TTY prompts, `workset open`, `context`/root `doctor`/references, config writes, and `init`/`update` migrations remain explicit refusals with owners; the narrowed product claim and ENG-010 term mapping are honest.
- **ENG-010:** implemented rows, pinned-baseline absences (named bindings/scoped overrides/worktree), schema-only branch, and migration ownership are explicit; range is corrected to `I4-STORE-01..17`.
- **Saphyr:** the approved dependency has license/dependency/security/cost/pre-1.0 analysis; the custom emitter is an explicit G-IMPL proof obligation. yaml-evaluation is supporting evidence; its reproducibility gap is non-blocking.
- **Sequencing:** no implementation, acceptance, consolidation, archive, or publication is claimed. G-SPEC is pending; the run record is `CONTRACT` at v5. BR-1 must be corrected before G-SPEC.

## Recommended disposition

1. Fix BR-1 in `oracle-matrix.md:112` (branch order), `production.md:38` (mirror the corrected order), and `I4-STORE-12` (reject/normalize trailing separators before `lstat`; add the proof case).
2. Apply NR-3/NR-4/NR-5 and record D-08 (NR-2) as part of the same correction.
3. Re-run `factory_spec` on the new fingerprint; only then consider G-SPEC. No implementation is authorized by this review.

## PDSA

- **Plan:** confirm the corrected BR-1/BR-2 and residuals independently against the pinned source, proof, and safety contract.
- **Do:** read all corrected artifacts, re-ran the snapshot helper, checked the remove paths and pinned `assertSafeToDeleteStoreRoot`, and probed `lstat` with a trailing separator.
- **Study:** BR-2, N1/N6/N8/N10, statuses, Git/env/rerun wording and most residuals are fixed. BR-1 still fails: the matrix makes the symlink guard unreachable by ordering, PRODUCTION retains the old order, and a trailing separator bypasses the guard.
- **Act:** stopped before implementation, recorded the exact corrections, and did not edit product files, source, tests, or shared run records.

## Lesson candidate (English, for the orchestrator)

- **Context/trigger:** a safety guard was added to a destructive command, but the branch order placed a broader "not a directory" check before the symlink check, and a stale pillar retained the old order.
- **Observation/evidence:** `oracle-matrix.md:112` checks non-directory before symlink while starting from `lstat`; `production.md:38` still says metadata comes before the short-circuits; `lstat("/path/link/")` reports a directory and bypasses the symlink guard.
- **Cause/confidence:** high confidence for this snapshot — guard presence was checked, but guard precedence and path normalization were not exercised.
- **Correction/result:** require safety tests that assert each branch in order, including trailing-separator and every path-kind combination; have the reviewer trace the guard from `lstat` to deletion, not just confirm the code exists.
- **Prevention/applicability:** applies to destructive path guards and other ordered validation chains; verify on the next safety-sensitive correction.
- **Limits/next check:** one case; not a universal rule, but reuse the branch-order/trailing-separator controls.

## Evidence inspected

- `pentapro/changes/engine-stores-worksets/{change,product,project,production,proof,process}.md`, `oracle-matrix.md`, `yaml-evaluation.md`.
- `pentapro/process/engine-roadmap.md`; `docs/history/audits/engine-conformance-i1-i3.md`; accepted I1–I3 archive.
- `src/` and `test/` at the reviewed snapshot (not modified).
- `/tmp/opencode/openspec-oracle` at `f1cd852f…`: `src/core/store/operations.ts` (especially `assertSafeToDeleteStoreRoot`/`removeStore`), `src/core/root-selection.ts`, `src/core/store/{foundation,registry,git}.ts`, `src/core/{global-config,project-config,worksets,openers,file-state,id}.ts`, `src/commands/{store,workset,workset-input,validate,show,list}.ts`, `src/cli/{index.ts,commands/store.ts,commands/workset.ts}`, `src/utils/interactive.ts`, and relevant tests.
- `/tmp/opencode/yaml-eval` and `/tmp/opencode/yaml-js` retained evaluators; cached `saphyr-0.4.1` metadata.
- `docs/agents/runs/engine-stores-worksets/run.json` and `events.jsonl` (read-only).
- `run_state.snapshot('.')` matched the assigned fingerprint and HEAD.
