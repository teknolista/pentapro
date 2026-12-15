# I14 specification review record

Run: `engine-i14-presets-store`. Oracle: OpenSpec 2.4.1 `288182470c89874d098609396b98ce129ff4d4ab`. Read-only reviews by `factory-spec`; no implementation was started.

## Round 1 — `i14-spec-01` (session `ses_d8a275631ffemw8bt7kuF75JD6`)

**Verdict: FAIL.** 13 blocking findings and 16 non-blocking notes.

| ID | Finding | Disposition |
| --- | --- | --- |
| B1 | `asks` truth table incomplete (legacy cleanup/global prompts, command-only `.windsurf`) | Partial truth table and explicit divergences pinned (I14-R13/I14-D-11). |
| B2 | Dedicated error-code conflation | Copied/moved -> `store_checkout_binding_invalid`; nested Git -> `store_checkout_project_mismatch`. |
| B3 | Root precedence/recovery/banner/doctor/root JSON incomplete | Exact precedence, `recovery`, banner, doctor shape and consumers pinned (round 2 found residual `show`/metadata-path issues). |
| B4 | Binding reader/writer/symlink/bind-unbind edges | Writer/reader split, symlink rules, `.local`/unbind payloads pinned (round 2 found `.local` contradiction). |
| B5 | Store-map categories/pointer consumers | Three problem/fix variants, `invalid_store_id`, all pointer consumers added. |
| B6 | Extract semantics inaccurate | Moved settings, context retention, schema removal/copy, active-change updates and rollback pinned. |
| B7 | Lifecycle blanket failure wrong | Per-command semantics added (round 2 narrowed status/artifact and update claims). |
| B8 | Missing preset consumers/metadata/creation | validate/show/archive/list/view/status batch, metadata both fields, `skip_specs`, scaffolding added. |
| B9 | Preset CLI/path/output/error precedence | No `--json`, path/idempotence/error precedence pinned (round 2 fixed local collection literal). |
| B10 | Offline boundary contradictions | Command-scoped policy and divergences pinned. |
| B11 | Parity supersedes/snapshots/tooling | Unique keys, chains, snapshots, tooling scope, probes added (round 2 fixed 10-surface count and pre-acceptance matrix). |
| B12 | Asset diffs/missing build prerequisite | Registry/asset diffs and blocking 2.4.1 build prerequisite recorded (round 2 added 2 more surfaces/templates). |
| B13 | Unresolved literals/tests | Literal table/tests added (round 2 completed remaining literals). |

## Round 2 — `i14-spec-02` (session `ses_d8a0bb72affelJBi5Y207iCoIU`)

**Verdict: FAIL.** B1/B2/B5/B6/B8/B10 resolved; B3/B4/B7/B9/B11/B12/B13 partial; new blocking NB1–NB9.

| ID | Finding | Correction |
| --- | --- | --- |
| NB1 | Registry count 8 vs actual 10 (adds `store bind --json`, `store unbind --json`; 197 -> 207, 26 commands) | 10 surfaces pinned and coverage required in product/project/proof/matrix. |
| NB2 | `show` root/binding omitted | `show` added to root-emitting consumers/banner/matrix; rootless list narrowed. |
| NB3 | Wrong store metadata path (`openspec/.store`) | Corrected to `<root>/.openspec-store/store.yaml`; checkStoreCheckout problems pinned. |
| NB4 | status/artifact `lifecycleError` overclaim | Only `instructions create|apply|archive` emit it; status/artifact emit neither. |
| NB5 | `.local` plain-file contradiction | Plain-file `.local` -> `store_error`; symlinked/special -> `store_bind_unsafe_path`; all records aligned. |
| NB6 | Local `preset_collection_missing` literal mismatch | Now `The preset collection at <path> isn't on this machine.` + 2.4.1 fix; repo variant unreachable. |
| NB7 | `preset update` lifecycle validation unreachable | Throw claim scoped to `preset add`; update offline outcomes pinned. |
| NB8 | Incomplete literals/stray `?` | Stray `config absent?` removed; additional literal table + exact assertions added. |
| NB9 | Pre-acceptance capability-matrix test/verify contradiction | Test updated to allow zero matching artifacts while the overlay exists; `checked>0` required post-acceptance. |

Non-blocking notes applied: optional `(remote: ...)`, same-target concurrent idempotence, doctor `root.status` boundary, non-preparing inventory, PRESET-02 update exception, I14->I9 supersedes, duplicate test reference, explicit divergence rows.

## Round 3 — `i14-spec-03` (session `ses_d89ed9997ffezuBB4no10h8g6x`)

**Verdict: PASS WITH NOTES.** All NB1–NB9 resolved; no new blocking finding. Non-blocking notes recorded for precision and applied post-review (no additional round required by the review contract):

1. Corrected Engine scope paths: `legacy_cmd.rs` (not `compat.rs`); completion JSON under `src/compat/completion/assets/`; existing tests instead of nonexistent per-command test files.
2. Registry surface key pinned as `new change --preset`.
3. Preset diagnostic `target` rules pinned (config.presets/config.presets[i]/preset/omitted cases).
4. `preset_not_linked` fix template pinned exactly.
5. `validate --all` prefix scoped to preset read/lifecycle issues; combined conflict issues unprefixed.
6. Doctor `root_pointer_invalid` placement/empty store/references explicitly labeled within the I13-D-13 `doctor#effect:reference-health` divergence.
7. `store#effect:symlink-hardening` (`implemented-divergence`, D-09) added to explicit ledger divergence rows.
8. Bind managed-path check ordered before judging an existing binding.
9. Bind/unbind error `target: "store.checkout"` pinned.
10. Extract error precedence/order aligned (settings -> schema -> schema-dir collision -> lifecycle).

**Gate outcome:** `I14-SPEC` passes with these non-blocking notes. Developer approval of the specification set and implementation authorization were recorded on 2026-12-14; no implemented result has been accepted and no consolidation/archive/commit/push/tag/release/deploy/merge authority is granted.

## Round 4 — `i14-spec-04` (session `ses_d89c5ed55ffewn4II7ay42RiT4`)

**Verdict: FAIL (one authority/status reconciliation defect).** All ten round-3 precision notes RESOLVED. Blocking B1: stale text in `proof.md:7` and `process.md:107` still said implementation awaited/required developer authorization while the reconciled contract recorded the 2026-12-14 developer approval and implementation authorization. Non-blocking: `proof.md:51` omitted the D-09 symlink-hardening divergence row; `project.md:302` did not restate the combined-conflict prefix exception; run record and review record needed updating.

Disposition: corrected `proof.md:7`, `proof.md:51`, `process.md:107`, and clarified `project.md:302`; no behavioral requirement changed. Confirmation round 5 requested before stamping the gate.

## Round 5 — `i14-spec-05` (session `ses_d89c1df2dffeTkst782f5nxPB9`)

**Verdict: PASS WITH NOTES.** B1 resolved; `proof.md:51` and `project.md:302` non-blocking observations addressed; no behavioral requirement changed; relative links/anchors and `validate_collection.py` clean. Sole note N1: orchestrator run record still had the pre-approval `next_action`/snapshot/gate hash; reconciled while stamping the gate. Reviewed final contract snapshot: `change` `f85798cc185de9b515ccfc61e3f712a4e05d6f3bcb6e26da1dd75c9796c2e3c2`, `all` `21bb71131db131d661f7b5617d6681640bd4d7d362ac7bd9d5fab451c5ea3ae4`.

**Gate outcome:** `I14-SPEC` passes (basis `change`, snapshot `f85798cc…`) after three FAIL rounds and two reconciliation confirmations. Developer approved the specification set and authorized implementation on 2026-12-14; result acceptance, consolidation, archive, commit, push, tag, release, deployment and merge remain unauthorized.
