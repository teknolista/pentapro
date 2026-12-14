# I13 specification review — round 01

- Invocation: `i13-spec-01`
- Run: `engine-i13-parity-refresh`
- Reviewed HEAD: `fb50024a1e50b4175b1cce97041696f766cf276c`
- Reviewed `all`: `6fbcedb9b4c5499b78b8cb7edae744905cabc848215b97581000d298224585d7`
- Reviewed `change`: `024ee33501055ca7fc1ef4416d6f2a69e0c87d5e076752a089f6c4da84aa76f6`
- Verdict: **FAIL** — 12 blocking and 17 non-blocking findings.

The reviewer made no repository edits and ran no Rust tests; this is a contract review, not implementation verification.

## Scope assessment

The six required records exist, all 14 product requirements map to at least one matrix row, IDs are unique, and no 2.4-only requirement is present. Authority, `I13-SPEC`, developer acceptance and the no-publication rule are explicit. The 2.3.0 registry adds `lifecycle`/`lifecycle actions`/`--at` and changes the `instructions` description.

The main problem is that the contract was derived from a gap list rather than the exact 2.3.0 output/resolution shapes. OpenSpec 2.2.0 already injected `context`, `rules`, `operations.guidance` and referenced-store indexes into artifact/apply instructions, and `context` already used working-set members. The contract adds only a subset and would encode PentaPRO-specific behavior.

## Blocking findings

### B1. Artifact and apply instruction output omits the referenced-store index

The contract adds `context`, `rules` and lifecycle/guidance but not `references`, which 2.3.0 returns for artifact instructions and apply, and renders as a referenced-stores block. The index includes store/spec summaries, fetch recipes, diagnostics, self-reference omission and a 50 KiB rendered-index cap with `reference_index_truncated`. This is also a real 2.2.0 gap. Add the exact entry shape/rendering and tests, or mark it divergent and do not claim closure.

### B2. Artifact text/envelope contract conflicts with the oracle

2.3.0 prints project context as `<project_context>` with a fixed comment, in the order `<task>` → `<project_context>` → `<referenced_stores>` → `<rules>` → `<dependencies>` → output/instruction/template. Artifact reads do not call `loadOperationLifecycle`; `lifecycle`/`lifecycleError` are only on create/apply/archive. Artifact context is trimmed; apply/create context is not. Replace `<context>`, remove lifecycle from generic artifact reads, state the trim difference, and add envelope tests.

### B3. `context` command JSON/root behavior is not the 2.3.0 working set

2.3.0 `context` uses `allowImplicitRoot: false`, failure `{root:null, members:[]}`, and returns `{root:{path,source,store_id?,role}, members:[{role,id,path?,remote?,fetch?,status}], status}`. Referenced stores are members; there is no separate top-level `references` field. Implement the working-set shape or explicitly record a divergence and update the ledger/matrix.

### B4. Unknown `rules` IDs are validated against the wrong schema set

2.3.0 validates rules keys against the union of artifacts in **all available schemas**, not the active schema. A key unknown in the active schema but present in another schema must not warn. Update the contract, warning text and a negative test.

### B5. Reference declaration normalization differs from 2.3.0

2.3.0 accepts any string as an ID, including empty; duplicate IDs are deduplicated silently, keep the first position and fill a missing `remote` from a later duplicate (no duplicate warning). Invalid shapes drop with one warning; an invalid store ID remains in the index with `reference_invalid_id`. The contract's non-empty/duplicate-warning language is not the oracle. Align or declare a divergence.

### B6. Lifecycle action-ID grammar is incorrect

2.3.0 uses `/^[a-z0-9]+(?:-[a-z0-9]+)*$/`; an ID may start with a digit, while trailing/repeated hyphens are invalid. The same grammar applies to custom hook segments. Correct the grammar and tests.

### B7. The isolation requirement falsely says unrelated commands read context/rules

`status`, `list`, `archive`, `validate --specs`, `validate --changes` and single-item validation do not inject/expose context or rules. Invalid lifecycle is tolerated because those commands do not read it. Reword to their existing behavior/results and prove context/rules with an instruction read.

### B8. `instructions create` is missing the invalid-lifecycle payload

2.3.0 spreads `loadOperationLifecycle(root, 'create')`, so an invalid lifecycle yields `lifecycleError` alongside root/context, exit 0, with no `lifecycle`. Add it to the create contract/tests/matrix.

### B9. Asset/version scope and provenance are incomplete

The canonical asset source is `scripts/capture_integrations_assets.py` (`PINNED_COMMIT = f1cd852…`, generated assets), not hand-copying. Scope must include the capture script, `src/compat/integrations/assets.rs`, `src/compat/integrations/mod.rs` (`OPENSPEC_TARGET_VERSION`), completion manifest/`assets.rs`, `test/version.rs`, `test/integrations.rs`, and the affected version assertions. Update `PINNED_COMMIT` to `1cd87c4…`, regenerate from a recorded 2.3.0 build, update the target version/manifest/includes, and verify byte/manifest determinism and absence of 2.4 assets. `without-skills.md` was removed in 2.3.0 and must be removed from includes/manifest.

### B10. The parity-ledger path conflicts with I9-PAR-09

I9-PAR-09 requires the ledger at the active-change path during implementation and at `pentapro/proof/parity-ledger.json` only after accepted consolidation; exactly one is present. Use an active I13 ledger during implementation, generalize `test/parity.rs` to accept the I9 consolidated ledger + I13 active ledger, and consolidate only after acceptance. Mutating the consolidated ledger pre-acceptance needs an explicit decision amending I9-PAR-09.

### B11. Matrix row `I13-SPEC-01` cannot satisfy the parity cross-reference

`I13-SPEC-01` is a process gate, not a product behavior; `I13-SPEC` is not a product requirement. Remove it from the behavior/oracle matrix (keep it in process/proof) or add a valid product gate requirement and ledger row, and define how gate/process rows are excluded.

### B12. The parity-test generalization is underspecified

The current test hardcodes I9 paths/ID regexes/`owner == "I9"`/upstream 2.2.0; the I13 product uses a table, not `### I13-R` headings. `registry_keys` only enumerates top-level commands/flags, so nested `lifecycle actions --at` could be absent and strict parity would still pass. New effect rows need a probe or human_review; the probe runner only supports `empty`. Specify recursive registry flattening, both product formats, both matrix/product sources, active/consolidated ledger handling, family validation, and the probe/human_review strategy. Add negative controls for a missing `lifecycle actions` surface, a missing I13 matrix row, a wrong-family reference and a missing I9 check. Do not relax `missing_registry`/`missing_matrix`.

## Non-blocking findings

- N1. Lifecycle strictness coverage: empty/whitespace title/description rejection and trimming; duplicate keys inside trigger mappings; alias bombs; `lifecycle: null` is a valid empty block. “Every configured hook” should be “every hook with at least one trigger”. The location wording is stronger than 2.3.0.
- N2. Malformed-config behavior: `readProjectConfig` warns/returns null for unparseable YAML; `readConfigParseError` makes every `validate` form fail. Distinguish invalid lifecycle from malformed whole document.
- N3. `validate --all` shape: config item `{id:"lifecycle",type:"config",valid:false,issues:[{level:"ERROR",path:"lifecycle",...}]}`, summary `byType.config`, exit non-zero; config-only run.
- N4. Read-only test does not prove no process/agent launch; add a sentinel/fake agent or source assertion, with the limit stated.
- N5. “No network/clone” assertions lack a method; add a source inventory/no-network dependency/controlled sentinel.
- N6. `instructions create --schema` alone is ambiguous; `--schema` alone does not select the artifact without a change. Use `--change`/state the fallback.
- N7. Add create text output (`## Create Inputs`, context, lifecycle) or remove the text claim.
- N8. Preserve the I9 `context --code-workspace` outside-root refusal/overwrite/symlink divergence and add a regression test.
- N9. Baseline “Engine source unchanged” is imprecise: `test/windows_journeys.rs` changed after `e8babd2`; say `src/` or name it.
- N10. `change.md` must state the fixed-record `Type` and affected ID families.
- N11. Matrix source column should cite exact 2.3.0 source/tests, not only PentaPRO design.
- N12. Clarify context over-limit is ignored not truncated; unknown operations fields warn but keep valid guidance; distinguish unknown top-level config keys from unknown lifecycle keys; “every hook with at least one trigger”.
- N13. “All existing tests pass unchanged” is impossible; version-pinned assertions must change. Include `test/version.rs`, `test/integrations.rs`, `test/parity.rs`.
- N14. Reference-driven `doctor` remains an unstated limitation; include it or record it explicitly and update the ledger/limits.
- N15. CLI usage/help must mention `lifecycle`; add it to scope and tests.
- N16. Matrix row `I13-LIFE-04` has two requirements; split it or use one ledger requirement.
- N17. Windows lifecycle path behavior is compile-only unless a runner executes it; record unavailable, not inferred.

## PDSA summary

- Plan: review the six records/matrix against 2.3.0 source; trace IDs; check authority, assets, parity and tests.
- Do: read records/run/ledger/matrix/probes; checked out v2.3.0 only in `/tmp`; inspected project-config/lifecycle/references/working-set/instruction/context/lifecycle/validate/registry/tests; no project edits or product tests.
- Study: structure and authority are sound; exact output shapes, rules validation, lifecycle edges and asset/parity plan are not yet correct.
- Act: stop at FAIL; correct blocking items and request focused re-review. No implementation.

## Lesson candidate

Require a source-to-matrix trace with exact upstream file/test anchors and include asset generators, pinned constants, manifests and version-pinned tests in parity-increment scope; format-check the parity parser against the product/matrix formats actually used.

---

# Round 02 (i13-spec-02)

- Reviewed `all`: `098411141bcdb824a8d856e2ab0639e574f6bbc2e856c6a4db26b2f3daf55350`
- Reviewed `change`: `65945e6556c74a437b12319c2cb68064e8e0f96ec7ae4bde53b83bb260af4c55`
- Verdict: **FAIL — 2 blocking, 23 non-blocking.**

## Blocking

1. **B2 residual — generic artifact reads still over-broad for lifecycle.** `production.md`/`project.md`/`product.md` said malformed lifecycle was reported by “instructions reads,” contradicting the artifact section; no matrix/proof asserted that `instructions proposal` omits lifecycle/guidance. Corrective: scope reporting to lifecycle/operation reads; add R15/INS-03 and a negative test.
2. **B1 residual — reference rendering had no escaping/injection decision.** The referenced-store text/human renderer could accept hostile IDs/summaries; no hostile test. Corrective: specify escaping/sanitization or record exact-upstream unescaped rendering as a divergence; add a hostile test.

## Non-blocking (23)

Context missing-root `status`; rules non-string drops whole list; invalid `remote`; null actions/triggers; exact literal comments/order including opening/warnings/skipped; validate valid/unconfigured cases; create `--schema` route and text; `catalog.rs`/`compat.rs` scope; capture build hash/catalog; completion generator/flags/byte-diff/help; active/consolidated ledger labels and separate regexes; family checks; doctor row disposition; lifecycle `--at`/`--json`/`--store`; process ownership/status; scoped exit; runtime vs build-time subprocess; recorded build identity; matrix source anchors/traceability; production `init --dry-run` wording; context always emits members/status; version static gate; doctor divergence; R14 context shape; spec evidence not including round 02.

---

# Round 03 (i13-spec-03)

- Reviewed `all`: `9c665baa7f002cfd8bc15a5f6e33542acafb3dbaf8861b4d2753384c641afb02`
- Reviewed `change`: `c73c832772ffea237230ee27b0c08ff5fdf4e2827cd2e8190d5c4789fde73644`
- Verdict: **FAIL — 3 blocking.**

## Blocking

1. **Reference safety divergence cannot pass its hostile-summary test as specified.** `sanitizeInline` does not escape `<`/`>`; the upstream envelope vocabulary omits `referenced_stores`; JSON summary is upstream-sanitized, not raw; the ledger effect row was unnamed. Corrective: per-field text/JSON sanitizer table; include `referenced_stores` in the vocabulary; define the exact hostile assertion; state JSON summary sanitization; name `instructions#effect:references-escaping`/`context#effect:references-escaping` as approved-safety-divergence with I13-D-17.
2. **Rules escaping untested.** Rules text needs `escapeEnvelopeTags(sanitizeInline(...))` and a hostile `</rules><task>` test; JSON raw. Corrective: add I13-RULE-03 and the test.
3. **Recursive parity exposes 79 existing nested surfaces.** The current ledger covers 113/192 recursive 2.2.0 surfaces; strict recursion would require 84 rows (79 pre-existing + 5 lifecycle). Corrective: explicit 79-surface pre-I13 baseline, lifecycle must be covered, unknown/extra baseline entries fail; specify archived I13 discovery.

## Non-blocking

Validate valid/config-only exact payload; build/dist identity (tree hash/lockfile/Node); completion generator provenance; archived I13 discovery; context human no-members messages/zero-spec shape; process T10 verifier/reviewer split and round-02/03 evidence; R14 third consumer-visible change; create `--change` lifecycle absence; lifecycle wrong-shape/duplicate action-field keys; matrix LIFE-01 null collections/test anchors/status line; pointer-only YAML overbreadth; truncation algorithm/empty guidance; R12 nested flags wording; roadmap review status.

---

# Round 04 (i13-spec-04)

- Reviewed `all`: `ed1109d3156e429ff0baefd88de70811cab42c12c9432b563f28b28c673c96c2`
- Reviewed `change`: `985fe7b790cfb1d101829143f958a6c3f8ddf376d7d94818e15368147270ada4`
- Verdict: **FAIL — 2 blocking, 11 non-blocking.**

## Blocking

1. Reference per-field safety table omitted `root`/`fetch`, conflicted on sanitize/escape order, and did not test apply Markdown/context human/control-character-split paths; divergence description understated inline sanitization.
2. Artifact `warnings`/`skipped` behavior was asserted in the text order/proof but absent from requirements/matrix/current Engine. Corrective: add scope/requirement or explicitly exclude.

## Non-blocking

Validate config-only exact payload; build/dist identity; completion generator provenance; archived I13 discovery; context human messages/zero-spec; process verifier/reviewer split and evidence; R14 third change; create `--change` lifecycle absence; lifecycle wrong-shape/duplicate action-field keys; matrix LIFE-01 null collections/test anchors/status; pointer-only YAML overbreadth; truncation algorithm/empty guidance; nested-flag wording; roadmap status.

---

# Round 05 (i13-spec-05)

- Reviewed `all`: `1df1ba56653d92c0de6f3dcf5ae77699251a041bca6a90261e82af4345a63f86`
- Reviewed `change`: `02352156c47e840b870319a7fdd49aaed18921f3ef8963ae6c643319bac6bf9f`
- Verdict: **FAIL — 3 blocking, 18 non-blocking.**

## Blocking

1. Moving the consolidated ledger to the active-change path breaks six checked links and `scripts/tests/test_capability_matrix.py`; `scripts/verify.sh` cannot pass pre-acceptance.
2. `test_capability_matrix.py` hardcodes the consolidated ledger and a generated matrix; the active-ledger move and new rows fail it.
3. Process `I13-D-17` reversed the sanitize/escape order (escape then sanitize) versus the contract’s sanitize-then-escape.

## Resolution

The ledger transition was replaced by a **delta overlay** (`parity-ledger-i13.json`) preserving the I9 base and all links/history/capability-matrix tests (I13-D-20); `I13-D-17` and all summaries now state sanitize-first, then envelope-escape. The non-blocking notes were applied.

---

# Round 06 (i13-spec-06)

- Reviewed `all`: `305da584b0cd66e2c2d73480bebf95a23cd248125cc9bc6493ddf662d10c0a33`
- Reviewed `change`: `1efe35136e658165255c6ac60a659a8505abb9ede6765b08bd5c32ed250d1e06`
- Verdict: **FAIL — 3 blocking, 14 non-blocking.**

## Blocking

1. Acceptance ledger metadata/2.2.0 snapshot undefined: no preserved 2.2.0 registry artifact, no defined merge of the base `upstream` object, no base validation rule after merge.
2. Post-consolidation capability-matrix consumer breaks: `test_capability_matrix.py` expects a generated matrix whose row count matches the merged ledger; current artifacts record 290/287; `capability_matrix.py` parses only I9 rows.
3. Acceptance matrix still describes the removed ledger move (`I13-PARITY-03`, proof gate, risks, rollback).

## Resolution

Added the `parity-registry-2.2.0.json` snapshot, defined the acceptance merge/update of the base `upstream` and overlay removal, added `scripts/engine/capability_matrix.py` + `test_capability_matrix.py` to scope with a post-merge simulation and I13 capability matrix, and replaced all active-ledger/move wording with base+overlay terminology. Applied the 14 notes (terminology, version anchor, apply/create context verbatim, create handling, build-time entry points, skip_specs scope, differential pin, R12 wording, I14 scope, doctor row, context human assertion, no-trigger messages, generator identity, baseline/current anchors).

---

# Round 07 (i13-spec-07)

- Reviewed `all`: `e2c409c693aaa23685482280af819e3d0e5ea081265a06bf3ca3bdb1315c2f5b`
- Reviewed `change`: `c7ce4bd026de762668cf0bdc2fb98d0721d48ec95abff9318d66abb4d3101467`
- Verdict: **FAIL — 3 blocking, 14 non-blocking.**

## Blocking

1. Differential re-pin omitted `test/fixtures/i3-validator-fixtures.json` `source_sha`, `i3-validator-fuzz.json` and `generate-i3-fuzz.mjs`; changing only `PINNED_SHA` aborts the harness.
2. `capability_matrix.py` still parses only I9 rows; `test_capability_matrix.py` hardcodes the I9 matrix/base ledger, so an I13 artifact can pass with I9-only content; no reverse-coverage check.
3. Three current instructions retained “active-ledger” wording (`project.md`, `proof.md`, `process.md`).

## Resolution

Added the fixture/fuzz/generator files to scope with a 2.3.0 regeneration plan and preflight evidence; specified a repeatable `--matrix` interface parsing I9/I13 families, reverse coverage, active/archive discovery, historical selection, release-notes draft and a negative control; replaced the three active-ledger terms. Applied the 14 non-blocking notes.

---

# Round 08 (i13-spec-08)

- Reviewed `all`: `6abf94aef1f8675b28eb9d99ea4ddade143ea67036707d0249971b797659d666`
- Reviewed `change`: `e5a8a566eaeaa7d8c6b3fe355bf64ec37f03ee6db282642fa6ed00d1539e2e97`
- Verdict: **PASS WITH NOTES — no blocking findings; 11 non-blocking notes.**

## Notes for implementation

1. Differential replay: update `PINNED_SHA`, fixture `source_sha`, generator guard; regenerate `i3-validator-fuzz.json` and all fixture provenance (`node_version`, hashes, platform, observations); byte-diff/store hash; stale-provenance negative control.
2. Capability matrix: per-family statement extraction (I13 behavior is column 3, not the requirement ID); assert a behavior statement appears; define pre-acceptance merged-ledger source and archived discovery.
3. `human_review` locator rule: scope to I13 overlay rows only; frozen I9 prose rows remain valid; define grammar and report availability order.
4. Lifecycle issue locations: action/trigger validation issues are logical/location-free; read/parse/repeated-top-level/pointer issues include the file path. Align proof.
5. Apply text: remove the leftover “warnings” word or explicitly exclude apply warning/blocked sections and assert absence.
6. R14: name `compat openspec version` output as the third consumer-visible change; test updates are internal.
7. `context` root shape: pin `store_id?`, `role:openspec_root`, and human root literals, or narrow the claim.
8. Add hidden `--store-path` to lifecycle tests/completions, or explicitly exclude hidden flags.
9. Gate wording: add “except recorded divergences I13-D-13/I13-D-17”; record hostile-root platform scope (Windows path characters).
10. Replace “active-change overlay” with “change-scoped overlay” in current prose; keep history clearly historical.
11. Say “one fresh snapshot per call,” not “read once”; define the strict fallback parse/re-parse behavior.

The spec gate is passed on the reviewed contract snapshot; these notes are implementation/test clarifications, not new normative requirements. No implementation had started at review time.
