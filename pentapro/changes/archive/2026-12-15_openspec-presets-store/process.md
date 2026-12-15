# PROCESS — tasks, decisions and authority

## Authority

The 2026-12-14 developer instruction authorized opening I14, authoring the five-pillar contract and behavior/oracle matrix, running independent specification review, correcting its blocking findings and re-reviewing. After `I14-SPEC` passed and the non-blocking notes were reconciled, the developer approved the specification set and authorized implementation (I14-T3..T12) on 2026-12-14. On 2026-12-15, after the developer-authorized consolidated correction batch and the round-13 PASS WITH NOTES independent reports, the developer accepted the result: "ok, resultado aceito. Autorizo a consolidação e demais passos para finalizarmos a I14." That explicit acceptance authorized consolidation, archive, commit and normal push for this change; no tag, release, deployment or merge is authorized or performed. The accepted I9/I12/I13 contracts remain authoritative.

The contract deliberately preserves the Engine's accepted offline/project-scoped safety model: repository-backed preset downloads are an explicit command-scoped offline refusal, not a hidden network/clone surface. Global skills, `init --scope global`, `init --scope project` persistence, global skill-edit prompts, reference-driven doctor health and `skip_specs` rendering remain outside I14 as recorded.

## Decisions

| ID | Decision |
| --- | --- |
| I14-D-01 | Oracle is OpenSpec **2.4.1** at commit `288182470c89874d098609396b98ce129ff4d4ab`; later 2.5.x/2.6.x behavior is not claimed. |
| I14-D-02 | Preserve offline safety with a command-scoped policy: root-resolving commands using default preset preparation refuse repo-backed links with `preset_download_disabled`; `doctor`, `preset add` and `preset update` opt out, and commands that never resolve an OpenSpec root (store registry, `config`, `workset`, `install`, `feedback`, `version`, help, completion) never prepare. `preset add` repo URL/linked `preset update` still refuse offline; `preset extract` repo URL is `preset_link_invalid`; no network/clone/fetch/Git process or new runtime dependency. Approved safety divergence until separately authorized. |
| I14-D-03 | `presets` links are strict at the resolved root; repo and local shapes share one parser; relative paths resolve from config.yaml's directory; repo links parse/refuse at use; pointer-only repo `presets` errors. |
| I14-D-04 | Preset collections are local folders with `presets/` and optional `schemas/`; schema resolution is collection-first then built-in, never project-local; preset settings/lifecycle are strict; escaping symlinks/junctions fail; no cache. |
| I14-D-05 | Preset add/update/extract are local-only/offline with no `--json`; config edits preserve unrelated bytes/comments/line endings; unsafe YAML fails without write; extract moves exactly rules/operations/lifecycle (context stays), copies/removes project schemas per source, updates active changes, rolls back on failure and preserves pre-existing files/dirs. |
| I14-D-06 | First linked preset is default; `--preset` selects; `--schema` suppresses selection (existing preset changes let `--schema` override only schema resolution while settings/lifecycle still load); both flags fail `preset_and_schema`; preset changes store only `preset`; existing schema changes stay valid; all change-reading consumers resolve presets. |
| I14-D-07 | Merge order preset then project for context (blank-line join after trim), rules, operation guidance and lifecycle; preset schema authoritative; duplicate lifecycle action IDs conflict; preset rules validate only against the preset schema, project rules against all schemas + linked presets. |
| I14-D-08 | `store: {id, checkout}` is strict/additive; string and `shared` are equivalent; dedicated uses only a project binding; exact pointer problems/fixes; all pointer consumers agree; existing root/`--store`/`--store-path` precedence preserved. |
| I14-D-09 | Binding writer emits `version:1`/canonical `store,path,project`; reader accepts non-empty strings and ignores version/unknown keys; `.local/.gitignore` is `*`; bind/unbind never create/delete/move checkouts or fall back to registered; symlinked target/project paths are canonicalized, while symlinked/special non-regular managed `.local`/binding paths fail `store_bind_unsafe_path` (Engine hardening, ledger divergence); a plain-file `.local` follows the upstream raw-write path (`store_error`, original preserved, no partial binding). |
| I14-D-10 | Root precedence, dedicated errors/recovery, enclosing-checkout `--store`, root JSON `binding`, stderr banner, doctor root/failure/binding shapes are pinned; doctor keeps the I13-D-13 reference-health divergence. |
| I14-D-11 | `asks` is a partial 2.4.1 truth table: only the `.windsurf`→`.devin` skill consent prompt (false with `--force`); command-move, edited/global legacy cleanup and global skill prompts are explicit divergences/not claimed; field order and `asks:false` error document pinned; dry-run has no side effects. |
| I14-D-12 | Assets/completion/version move to 2.4.1 from a recorded deterministic build (blocking prerequisite); registry adds 10 surfaces (197->207, 26 commands); 2.2.0/2.3.0 snapshots preserved; base+overlay strict parity; unique keys and explicit acyclic `supersedes`; `default|env|json|exit|effect` rows carry one probe or human_review; explicit divergence rows; probes/manifest updated; pre-acceptance verify allows no generated I14 matrix, post-acceptance requires it; acceptance merges/removes overlay/generates three-family matrix. |
| I14-D-13 | Lifecycle is per-command: `preset add` throws `preset_invalid`/`preset_lifecycle_conflict`; offline `preset update` never validates (repo refusal/no-op/not-linked); only `instructions create|apply|archive` return `lifecycleError` exit 0; status/artifact reads emit neither; `lifecycle actions` returns per-preset errors exit 0 and omits unconfigured/no-hook presets; `validate --all` fails with config item. |
| I14-D-14 | Do not reopen I9-D-04 (`init --scope`/global skills), I13-D-13 (doctor), I13-D-17 (reference escaping), I13-D-19 (`skip_specs` rendering), I9-D-03 refusals, I12 transactions, or publication authority; `init --scope project` adds no `skillsScope` persistence/global-edit prompt. |
| I14-D-15 | Platform/oracle claims only from executed evidence; Windows-target compile is not native runtime proof; unavailable build/capture/differential/harness evidence is recorded blocked/unavailable. |

## Tasks

- [x] I14-T1 — author the six fixed records and behavior/oracle matrix from the pinned 2.4.1 source. Owner: orchestrator. Evidence: `pentapro/changes/archive/2026-12-15_openspec-presets-store/`.
- [x] I14-T2 — independent specification review (`factory-spec`, read-only); rounds 1 FAIL (B1–B13) and 2 FAIL (NB1–NB9 partial) corrected; round 3 PASS WITH NOTES (`i14-spec-03`), no blocking finding; non-blocking notes applied. `I14-SPEC` passed. Owner: orchestrator. Evidence: `docs/agents/runs/engine-i14-presets-store/spec-review-i14.md`.
- [x] I14-T3 — implement strict preset links/collections/settings/lifecycle, containment, merge and change-preset loading (`presets.rs`; project config/root wiring). Owner: implementer. Evidence: `src/compat/presets.rs`, `test/i14.rs`.
- [x] I14-T4 — implement `preset add|update|extract` local/offline behavior, config editing, extract plan/rollback, active-change updates, output/errors (no `--json`). Owner: implementer. Evidence: `preset_cmd.rs`, `preset_edit.rs`, `test/i14.rs`.
- [x] I14-T5 — implement preset consumers: `new change` selection/scaffold/`skip_specs`/full resolver, metadata, instructions/status/validate/show/change/archive/list/view task progress/lifecycle output. Owner: implementer. Evidence: `new_cmd.rs`, `instructions_cmd.rs`, `status_cmd.rs`, `validate_cmd.rs`, `show_cmd.rs`, `archive_cmd.rs`, `list_cmd.rs`, `view.rs`, `lifecycle_cmd.rs`, `legacy_cmd.rs`, `test/i14.rs`.
- [x] I14-T6 — implement strict `store` map and pointer consumers, binding file, `store bind|unbind`, dedicated root resolution/`--store`/recovery/banner/root JSON/doctor. Owner: implementer. Evidence: `store/binding.rs`, `store/bind.rs`, `root.rs`, `context_cmd.rs`, `diagnostic.rs`, `integrations/pointer.rs`, `integrations/init.rs`, `store/*`, `test/i14.rs`.
- [x] I14-T7 — add `asks` to the update dry-run plan/error document with pinned field order and partial devin truth table. Owner: implementer. Evidence: `integrations/plan.rs`, `integrations/update.rs`, `test/integrations.rs`, `test/i14.rs`.
- [x] I14-T8 — produce/record the deterministic 2.4.1 build or block the gate; move assets/registry/version to 2.4.1; snapshot 2.3.0; update completion/help/integration tests. Owner: implementer. Evidence: capture/registry outputs, `registry-source.json`, `asset-source.json`, `test/completions.rs`, `test/integrations.rs`, `test/version.rs`, `test/i14.rs`.
- [x] I14-T9 — add I14 overlay ledger and generalize parity/merge/capability/probe tooling with historical snapshots, unique keys, supersedes chains, three families and negative controls; merge the 71-row overlay into the consolidated 2.4.1 ledger (434 rows), retain the 2.2.0/2.3.0 snapshots and remove the overlay at acceptance. Owner: implementer. Evidence: `pentapro/proof/parity-ledger.json`, `pentapro/proof/parity-registry-2.3.0.json`, `test/parity.rs`, `scripts/engine/*.py`, `scripts/tests/*`, `pentapro/proof/parity-probes.json`, fixtures/fuzz.
- [x] I14-T10 — run fmt, Linux/Windows-target clippy/check, full tests, strict parity, `scripts/verify.sh`, build/capture and acceptance simulation; record evidence. Owner: implementer. Evidence: `docs/agents/runs/engine-i14-presets-store/implementation-evidence.md`.
- [x] I14-T11 — independent verification and review on the fixed snapshot through round 13 (`i14-verify-13`, `i14-review-13` both PASS WITH NOTES, no blocking findings); all blocking findings and the consolidated correction batch recorded and corrected. Owners: `factory-verifier`, `factory-reviewer`. Evidence: `docs/agents/runs/engine-i14-presets-store/verify-i14-*.md`, `review-i14-*.md`, `implementation-evidence.md`.
- [x] I14-T12 — present the implemented result for explicit developer acceptance; the developer accepted on 2026-12-15 and authorized consolidation, archive, commit and normal push. Owner: orchestrator. Evidence: run record gate `i14-accept`; change/proof history.

## Spec-review history

### Round 1 — `i14-spec-01` (2026-12-14): FAIL

Independent `factory-spec` review returned FAIL with 13 blocking findings and 16 non-blocking notes. Blocking findings and dispositions:

| Finding | Disposition in corrected contract |
| --- | --- |
| B1 asks truth table incomplete | I14-R13/I14-D-11 now pin the partial truth table, devin skills-only condition, and explicit divergences for command moves, edited/global legacy cleanup, global skill prompts; tests cover each case. |
| B2 dedicated error-code conflation | copied/moved/foreign binding -> `store_checkout_binding_invalid`; nested Git -> `store_checkout_project_mismatch`; bind/unbind/resolution agree (R11/R12, project, production, matrix). |
| B3 root precedence/recovery/banner/doctor/root JSON | Exact `--store` order, enclosing lookup stop, `recovery` serialization, banner, doctor success/failure shape/lines, and all root-emitting consumers pinned (D-10, project, proof, matrix). |
| B4 binding reader/writer, symlink, bind/unbind edges | Writer/reader distinction, symlink canonicalization vs managed `store_bind_unsafe_path`, `.local` file -> `store_error`, unreadable unbind `path:null`, exact payloads/errors pinned (R11, project, proof). |
| B5 store map categories/pointer consumers | Three problem/fix variants, `invalid_store_id` distinction, updated forgiving warning, init/store register/lifecycle/pointer consumers added to scope/tests (R10, project). |
| B6 extract semantics | Moved settings are rules/operations/lifecycle (context stays); project schema removed at end; user/built-in handling; active changes without metadata; exact codes/output/rollback (R6, project, proof). |
| B7 lifecycle blanket failure wrong | Per-command matrix after round 2: `preset add` throws; offline update never validates; only instructions create/apply/archive `lifecycleError` exit 0; status/artifact reads emit neither; `lifecycle actions` errors exit 0 and omits unconfigured/no-hook presets; `validate --all` config item; prepare rules (R9, D-13, proof). |
| B8 missing preset consumers/metadata/creation | Added validate/show/archive/list/view/status--all/change commands, metadata both fields/preset wins/`preset_unreadable`, `skip_specs`, scaffolding, full schema resolver, `--schema` override nuance (R7, project, proof). |
| B9 preset CLI/path/output/error errors | No `--json`; absolute-input path rule; idempotent repeat skips validation; duplicate dedupe; exact error precedence/literals; deterministic update mapping; extract repo URL `preset_link_invalid` (R4/R5/R6, project). |
| B10 offline boundary contradictions | Command-scoped preparation policy, non-preparing commands keep working, exact `preset_download_disabled`, add/extract/update mapping, ledger divergence rows, init scope persistence/global prompts explicitly unchanged (R1/R15, D-02/D-14). |
| B11 parity supersedes/snapshots/tooling | Unique keys, allowed I14->I13/I9 and I13->I9 chains, no cycles/double supersession, probe-or-human_review targets, pinned 2.3.0 hash/197, both snapshots in both branches, script/test scope and probe manifest (R14, D-12, project, proof). |
| B12 asset diffs/missing build prerequisite | Enumerated new/changed registry surfaces/descriptions/count/assets; deterministic 2.4.1 build recorded as blocking prerequisite, never waived; tests updated (R14, project, production, proof). |
| B13 unresolved literals/tests | All `?`/verify-in-implementation language removed; pinned diagnostics/outputs table; I13 test assertion updates named; contradictions reconciled. |

Non-blocking notes 1–16 were addressed where applicable: cross-links remain valid, run gate mapping corrected, full schema resolver pinned, duplicate add args documented, extract output channels/literals pinned, store subcommand order/list tests named, planning-root warning distinction, doctor preset preparation exemption, init scope divergence, symlink/junction tests, `--schema` override, batch error entries, update field order, partial asks ledger note, scope hygiene, platform wording.

### Round 2 — `i14-spec-02` (2026-12-14): FAIL

B1/B2/B5/B6/B8/B10 declared resolved. Residual blocking findings and dispositions:

| Finding | Disposition in corrected contract |
| --- | --- |
| NB1 registry count: 8 vs actual 10 (`store bind --json`/`store unbind --json`) | R14/project/proof/matrix now pin 10 new surfaces, 197->207, 26 commands, and coverage of all 10. |
| NB2 `show` root/binding omitted | `show` (change/spec) added to root-emitting consumer list, banner and matrix; rootless list narrowed to `schemas` success and status error-without-change; status no-active-changes carries root. |
| NB3 wrong store metadata path | Doctor/store metadata path corrected to `<root>/.openspec-store/store.yaml`; `checkStoreCheckout` problems pinned. |
| NB4 status/artifact `lifecycleError` overclaim | Only `instructions create|apply|archive` emit `lifecycleError`; status/generic artifact reads emit neither; D-13/proof/matrix aligned. |
| NB5 `.local` plain-file contradiction | Plain-file `.local` -> `store_error` (upstream raw write, original preserved); symlinked/special non-regular managed paths -> `store_bind_unsafe_path`; D-09/project/production/proof/matrix aligned. |
| NB6 local `preset_collection_missing` literal | Now `The preset collection at <path> isn't on this machine.` with the 2.4.1 fix; repo variant recorded unreachable. |
| NB7 unreachable `preset update` lifecycle validation | Throw claim scoped to `preset add`; update offline outcomes pinned (repo refusal/no-op/not-linked), no `checkPreset`. |
| NB8 incomplete literals/stray `?` | Stray `config absent?` removed; added pinned literals for repoUrlProblem, add/update/extract, checkPreset/lifecycle/validate, store bind/checkStoreCheckout/unbound remote, doctor shapes; test plan requires exact assertions. |
| NB9 pre-acceptance capability-matrix contradiction | `test_capability_matrix.py` now exercises generation/negative controls in temp dirs; requires `checked > 0` only post-acceptance (overlay absent); overlay present allows zero matching artifacts, so `scripts/verify.sh` passes pre-acceptance without weakening post-acceptance. |

Non-blocking notes were applied: optional `(remote: <remote>)` suffix, same-target concurrent idempotence, doctor `root.status`/`root_pointer_invalid` boundary, non-preparing inventory, PRESET-02 update exception, I14->I9 supersedes, duplicate test reference, and explicit divergence rows.

### Round 3 — `i14-spec-03` (2026-12-14): PASS WITH NOTES

All NB1–NB9 resolved; no blocking findings. Non-blocking precision notes applied after the review (scope paths, `new change --preset` surface key, diagnostic targets, `preset_not_linked` template, validate prefix scope, doctor divergence labeling, symlink-hardening ledger row, bind managed-path ordering, bind target fields, extract error order). The reconciled contract was then confirmed under the `I14-SPEC` gate before implementation (recorded in `docs/agents/runs/engine-i14-presets-store/spec-review-i14.md`); stale status text in `change.md`, `oracle-matrix.md` and `proof.md` was reconciled in the same editorial pass. Developer approval of the specification set and authorization for implementation were given on 2026-12-14.

## Developer acceptance and closure (2026-12-15)

After the developer-authorized consolidated correction batch and the round-13 independent verification/review PASS WITH NOTES reports, the developer accepted the implemented result on 2026-12-15: "ok, resultado aceito. Autorizo a consolidação e demais passos para finalizarmos a I14." The accepted consolidation merged the 71-row I14 overlay into `pentapro/proof/parity-ledger.json` (upstream 2.4.1/`28818247…`, 434 rows = 290 I9 + 73 I13 + 71 I14), retained the 2.2.0 and 2.3.0 registry snapshots, removed the overlay, generated the I9+I13+I14 capability matrix and release-notes draft (344 matrix rows, 0 open, 0 unresolved), and archived this change to `pentapro/changes/archive/2026-12-15_openspec-presets-store/` with repaired relative and incoming links. The five baseline pillars, README/roadmap/index, collection metadata and installed project collection were reconciled to OpenSpec 2.4.1 and skill/plugin versions bumped; post-consolidation `cargo fmt --all --check`, Linux and Windows-target clippy/check, full `cargo test --locked`, strict parity and `scripts/verify.sh` were rerun. The [run record](../../../../docs/agents/runs/engine-i14-presets-store/run.json) owns the final gate stamps, primary publication and receipt closeout; tag, release, deployment and merge remain unauthorized.

## Stop conditions

Stop and report if:

- the contract needs a network/clone/global-skill surface or a new runtime dependency to satisfy a requirement;
- local preset config editing cannot preserve user content safely;
- a dedicated binding cannot be made unambiguous without changing accepted root precedence;
- preset schema/settings/lifecycle merge would silently override the project or lose data;
- `update --dry-run --json.asks` cannot be derived from the same prompt seam or would require prompting/writing/network;
- a deterministic 2.4.1 build cannot be produced for asset/registry capture (block `I14-ASSET`/`I14-PARITY`, do not hand-copy or waive);
- 2.4.1 assets/registry/ledger cannot be reproduced deterministically or a 2.5.x surface would be advertised;
- strict parity cannot cover I14 without weakening I9/I13 checks;
- a spec reviewer or independent reviewer raises a blocking finding;
- implementation would start before `I14-SPEC` passes.

## Run record and task mapping

Execution state is recorded in `docs/agents/runs/engine-i14-presets-store/run.json`. Task IDs map to `i14-t1-contract` through `i14-t12-accept`; invocation events are appended by the orchestrator only. Implementation (I14-T3..T12) was authorized by the developer approval of 2026-12-14; explicit result acceptance was received on 2026-12-15 and authorized consolidation, archive, commit and normal push. The run record owns final gate stamps, publication receipts and any CI observation; tag, release, deployment and merge were not authorized.

## Readiness

`I14-SPEC` passed with non-blocking notes (`i14-spec-03`, after three spec-review rounds and reconciled-contract confirmation); implementation was completed and verified locally; independent verification and review ran through round 13, both returning PASS WITH NOTES with no blocking findings on the final consolidated-batch code snapshot (774 tests / 72 I14, strict parity, `scripts/verify.sh`, Linux and Windows-target fmt/clippy/check, deterministic assets/registry, regression probes 155/155 and 88/88). The developer gave explicit result acceptance on 2026-12-15. The change was consolidated, archived and handed to the authorized normal commit/push route; final publication and CI observations remain in the run record. Explicit limits and divergences remain recorded in [product.md](product.md), [production.md](production.md) and [proof.md](proof.md).
