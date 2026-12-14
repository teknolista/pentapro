# PROOF — evidence and gates

## Gates

| Gate | Scope | Meaning | State |
| --- | --- | --- | --- |
| I13-SPEC | Contract | Five pillars and the behavior/oracle matrix are reviewable and cover I13; no implementation before PASS | **Passed** — `i13-spec-08` PASS WITH NOTES, no blocking finding; 11 implementation/test clarifications recorded in `process.md` |
| I13-CONFIG | Implementation | Resolved-root config parsing and context/rules/operationGuidance injection match 2.3.0 in text and JSON | **Passed locally** — `test/i13.rs`; evidence `docs/agents/runs/engine-i13-parity-refresh/implementation-evidence.md` |
| I13-REFS | Implementation | Referenced-store index and `context` working set match 2.3.0, including normalization, diagnostics and 50 KiB truncation | **Passed locally** — `test/i13.rs`, including hostile IDs/roots/summaries; I13-D-17 divergence retained |
| I13-LIFE | Implementation | Lifecycle config validation, `lifecycle actions`, create/apply/archive lifecycle fields and `validate --all` match the oracle | **Passed locally** — `test/i13.rs`; duplicate-key YAML is rejected as a lifecycle parse error |
| I13-CREATE | Implementation | `instructions create` works without a change, reports a missing root, includes `lifecycleError`, and preserves the custom-schema `create` artifact path | **Passed locally** — `test/i13.rs` |
| I13-ASSETS | Integration | Capture script and 2.3.0 assets, references, manifest hashes, target version and completion registry are installed and byte-verified; no 2.4 surface | **Passed locally** — deterministic capture, manifest tests, registry `--check`, `test/integrations.rs`; build identity recorded |
| I13-PARITY | Parity | Base+overlay strict parity covers every I13 registry/matrix row; base stays 2.2.0 and overlay 2.3.0; acceptance merge produces a 2.3.0 base and a generated capability matrix | **Passed locally** — strict parity pre- and post-merge; capability matrix covers both families; post-merge `scripts/verify.sh` passed in a temporary copy |
| I13-REG | Regression | Existing 2.2.0/legacy surfaces, stores/worksets, I12 transactions and safety refusals remain; version-pinned assertions updated by I13 | **Passed locally** — full test suite and `scripts/verify.sh`; no new crate/network/process surface |
| I13-VERIFY | Acceptance | Independent verifier report on the implemented snapshot | **Round 17 final PASS WITH NOTES** — developer-authorized correction batch verified; only the exotic standalone-property spelling and regular-root test-breadth notes remain |
| I13-REVIEW | Acceptance | Independent reviewer report on the implemented snapshot | **Round 3 reported the two bounded notes; prior B1–B4 closed; developer accepted the bounded-stop result on 2026-12-14**. Both notes were then fixed in the post-acceptance reconciliation |
| I13-ACCEPT | Acceptance | Explicit developer result approval; no consolidation/archive before it | **Passed** — developer message 2026-12-14; consolidation, archive, normal commit/push and reconciliation authorized |
| I13-CI | Portability | Applicable CI on the certified targets; Windows-specific rows executed or explicitly unavailable | **Passed on primary delivery** — runs 49322402004 (Linux x86_64, macOS arm64, Windows Server 2022) and 49322402132 on `f30a4e5`; closeout `6cd1a60` passed collection and rust/windows, macOS not acquired due runner capacity; reconciliation CI is recorded in `engine-i13-reconciliation` |
| I13-RECON | Maintenance | Post-acceptance baseline reconciliation, standalone-property duplicate fix, regular-root duplicate assertions and receipt-checked closeout | **Passed** — `docs/agents/runs/engine-i13-reconciliation/run.json`; code fix and new assertions in `test/i13.rs`; baseline pillars/README/skill updated |

## Test plan

### Config and injection

1. **Resolution/precedence/malformed.** Fixtures: project root with `config.yaml`; `config.yml`; missing; empty/comments-only; malformed whole document; selected `--store`; pointer-only repo with `store:`; pointer-only repo with `store:` + `lifecycle:`. Assert the resolved root supplies the config, repo values never override a Store, pointer-only lifecycle names the file/fix, instruction reads continue without forgiving fields on a malformed whole document, and every `validate` form reports the parse error. Assert no network/clone by source inventory/dependency check and, where practical, a controlled sentinel.
2. **Context.** Artifact trimmed vs apply/create untrimmed; absent/empty; multi-line; Markdown/URL/special characters; 50 KiB boundary; over-limit/non-string ignored with warning (not truncated). Assert JSON `context`, text `<project_context>` with the literal comment, the I13 envelope order (task/context/references/rules/dependencies/output/instruction/template/success/unlocks), exact content/line breaks and no envelope escape injection. `context` missing-root JSON includes `members:[]` and `status:[...]`. Record in the scope/evidence (not as a behavioral test) that the upstream `skip_specs` warnings/skipped branch is outside I13 (I13-D-19); a source-inspection check confirms the artifact payload has no `warnings`/`skipped` keys and the text has no such branch.
3. **Rules.** Matching artifact, non-matching, multiple artifacts, empty list, empty strings, mixed list with a non-string (whole list dropped), non-list, unknown-in-active-but-known-elsewhere (no warning), unknown everywhere (warning with union), multiple unknown IDs. Assert only the matching artifact receives rules, order is context → referenced stores → rules → template, and schema guidance remains. **Hostile rule:** a rule containing `</rules><task>` must render as `escapeEnvelopeTags(sanitizeInline(rule, Infinity))` with exactly one rules block and no forged task; JSON keeps the raw rule (I13-RULE-03).
4. **Operation guidance.** Apply-only, archive-only, both, absent, empty, wrong shape, unknown field with valid guidance (guidance kept + warning), config change between calls. Assert only the matching operation receives `operationGuidance`, it is absent when empty, and rules never appear as guidance.
5. **References/working set.** String/map declarations; duplicate IDs (first position, later remote fill, no duplicate warning); invalid `remote` (ID kept, remote dropped, warning); empty ID (accepted as declared, invalid-id diagnostic); invalid ID (kept with `reference_invalid_id`); self-reference (omitted); unresolved store (member with `reference_unresolved`); resolved store with spec IDs/summaries/fetch recipe; diagnostics; 50 KiB rendered truncation (`reference_index_truncated`); registry-unreadable. Assert artifact `<referenced_stores>`, apply `### Referenced Stores`, and `context` member object shape; assert no top-level `references` array in `context`; assert the human no-members messages, the zero-spec resolved entry (`specs:[]`+fetch), the top-level `relationship_registry_unreadable` status and its human `Note:` line; assert no network. **Hostile input:** an invalid declared entry with a hostile `store_id`, plus a resolved store with a hostile `root` and hostile spec `id`/summary, and a control-character-split tag (`</referenced_stores\u0000><task>`) must render in artifact text, apply Markdown and `context` human output with exactly one literal opening/closing block (or corresponding human structure), no unescaped `<task>`/`</rules>`/`</referenced_stores>` breakout, and no forged instruction. Per I13-D-17, text/Markdown/human sanitize first then escape all fields; `fetch` matches the pinned recipe; JSON keeps raw `store_id`/`root`/diagnostics/spec-id and the upstream-sanitized summary. Assert both text/JSON and all three output paths; assert the I13 overlay rows `instructions#effect:references-escaping` and `context#effect:references-escaping` are `approved-safety-divergence` with I13-D-17.
6. **Fresh snapshots.** Change a config field between instruction/context calls in the same process; assert the next call observes it.
7. **Context workspace divergence.** A reference-rich `context --code-workspace` still refuses an outside-root target, refuses overwrite without `--force`, refuses a symlink target, and writes only available members; assert the failure payload/messages remain the I9 matrix.

### Lifecycle

1. **Valid.** Built-in hooks, custom kebab hooks, multiple triggers at one hook, `suggest`/`auto`, digit-leading action IDs, optional title/description, default title = action ID, trigger order, `lifecycle: null`, `actions: null`, `triggers: null`, a Store root. Assert `lifecycle actions --json`, the pinned human literals (`Lifecycle actions (<root>)`, numbered `N. <id> (<mode>): <title>`, footer/no-actions messages), `--at` shape, create/apply/archive lifecycle grouping, and the exact `lifecycle`/`lifecycleError` object shapes and `handling` text from I13-R7/I13-R9.
2. **Strict errors.** Unknown keys inside lifecycle at any level, wrong shapes (`lifecycle: []`, `actions: []`, `triggers: {}`), `policy`, duplicate action ID (including duplicate YAML key), duplicate keys inside action/trigger mappings (including title/description), repeated top-level `lifecycle:`, unloadable alias/alias bomb, duplicate keys inside a trigger mapping, duplicate `(on, action)`, missing action, missing/unsupported mode, empty instructions/title/description, non-kebab ID (trailing/repeated hyphen), malformed hook (`change.aply.before`, `custom.`, `custom..foo`, `custom.Foo`). Assert each is named with the config path/location and JSON/status shape with no `actions`; `lifecycle actions`/`validate --all` exit non-zero, while `instructions create|apply|archive` return `lifecycleError` with exit 0 (I13-R6).
3. **Hook list semantics.** Without `--at`, only hooks with at least one trigger are listed; an action with no trigger is not listed. A valid hook with no triggers via `--at` returns `actions: []`, exit 0; a project with no lifecycle gets the pinned no-actions message.
4. **Isolation.** An invalid lifecycle block does not fail `status`, `list`, `archive`, `validate --specs`, `validate --changes` or single-item validation; assert their existing results, not a context/rules read. Use `instructions proposal` to prove context/rules still work from the rest of the config **and that its JSON/text omit `lifecycle`, `lifecycleError` and `operationGuidance` even with a valid or invalid lifecycle block (I13-R15)**. Use `instructions apply` to assert the operation read does return `lifecycle`/`lifecycleError`; `lifecycle actions`/`validate --all` exit non-zero on invalid, operation reads exit 0 with `lifecycleError`.
5. **Store/pointer.** `--store` reads the Store config; a pointer-only repo lifecycle fails; a repo+Store config is not merged; a YAML parse failure in the block fails the same way.
6. **Read-only/no process.** Snapshot the filesystem and run with a PATH sentinel/fake agent that fails if invoked; assert no file/run/config/Store mutation and no process/agent launch. Record that the sentinel cannot prove an external launch by other means.

### Instructions create and apply/archive

1. `instructions create --json` on a configured project: root/context/create lifecycle; no change required; no file created.
2. Invalid lifecycle: `lifecycleError` present, exit 0, rest of payload unchanged, no `lifecycle`.
3. Missing root: `{root:null, status:[...]}`/pinned status, non-zero as pinned, no implicit `openspec/` creation.
4. `--change` (optionally `--schema`) with a custom schema artifact named `create`: artifact path, not the create branch. `--schema` alone routes to the artifact-read path and fails with the pinned `Missing required option --change…` (changes exist) or `No changes found. Create one with: …` (none) variant; assert non-zero and no create payload.
5. `--preset` is rejected as an unsupported I13 surface (not silently ignored; no 2.4 claim).
6. Text mode: literal `## Create Inputs`, `### Project Context (required instruction input)`, `### Lifecycle Actions`/`### Lifecycle Config Error`, `Fix:`, and the no-inputs fallback `No project context or operation guidance configured.`; compare with the JSON fields. Apply/archive assert context verbatim, guidance `sanitizeInline`d per line, lifecycle title/description `sanitizeInline`d, and instructions raw, including a control-character case. Apply/archive assert their pinned `## Apply: <change>` / `## Archive Inputs: <change>`, `### Referenced Stores` (apply), `### Operation Guidance (advisory)` and lifecycle headings.
7. Apply/archive: context, matching guidance, references (apply only), lifecycle/`lifecycleError`; absent fields omitted; archive leaves specs/change bytes unchanged; apply task fields unchanged.
8. Invalid lifecycle: the rest of the apply/archive payload remains intact and `lifecycleError` is present.

### Validate

1. Invalid lifecycle + valid change: `validate --all` adds `{id:"lifecycle", type:"config", valid:false, issues:[{level:"ERROR", path:"lifecycle", ...}]}`, includes `byType.config` in the summary and exits non-zero; the change result is separate.
2. Valid configured lifecycle: item `{id:"lifecycle", type:"config", valid:true, issues:[], ...}`, `byType.config` present, exit 0. Unconfigured lifecycle: no config item, exit 0. Config-only aggregate run has the pinned handling.
3. `validate --changes`/`--specs`/single-item do not read lifecycle and keep structural results.
4. Unparseable whole config: every validate form reports the parse error (not only `--all`).
5. Assert the exact JSON fields/summary/exit, not merely “an error exists.”

### Assets, version and parity

1. `scripts/capture_integrations_assets.py` with `PINNED_COMMIT=1cd87c4…` records/verifies the 2.3.0 version, `dist` tree hash (using the `test/differential.py` convention), lockfile hash and Node version; a second run is deterministic; every installed file matches the recorded build output; manifest hashes/includes are complete; `references/without-skills.md` is removed from includes/manifest; no 2.4 preset/store file exists.
2. `OPENSPEC_TARGET_VERSION`, `catalog.rs`, completion manifest, `test/version.rs` and `test/integrations.rs` report 2.3.0; behavior tests remain otherwise unchanged.
3. `scripts/engine/generate_completion_registry.mjs` regenerates the 2.3.0 JSON from the recorded built `dist` and byte-diffs it in a recorded build-time/manual step (not `scripts/verify.sh`; unavailable is recorded, not passed); it contains `lifecycle`, `lifecycle actions`, `--at`, `--json`, `--store`, no `preset`/`bind`/`unbind`/`--preset`; `compat openspec --help` and `lifecycle --help` show the command.
4. Snapshot first: copy the current 2.2.0 registry to `parity-registry-2.2.0.json` and assert hash `c58d3c5e…` before regenerating the 2.3.0 registry. Base+overlay: `pentapro/proof/parity-ledger.json` remains the unchanged I9 base; its `upstream.name/version/commit/registry_sha256` equals the 2.2.0 snapshot identity/hash (`c58d3c5e…`), the snapshot has 192 recursive surfaces, and base row coverage is a subset of those surfaces; `pentapro/changes/archive/2026-12-14_openspec-parity-refresh/parity-ledger-i13.json` has 2.3.0/commit/hash and only I13 rows; the merged view covers every I13 matrix row; recursive registry flattening includes the lifecycle flags; the five lifecycle surfaces are ledger-covered; every other missing nested surface matches `nested-registry-baseline.json` exactly (79 entries); wrong-family/missing-I13/missing-I9/extra-baseline/stale-overlay/missing-or-altered-2.2.0-snapshot controls fail; strict parity passes; facade reports 2.3.0. The overlay adds `doctor#effect:reference-health` (`implemented-divergence`, I13-D-13) and the reference-escaping effect rows (`approved-safety-divergence`, I13-D-17); it does not mutate I9 rows.
5. Acceptance simulation on a temporary copy: merge overlay rows into the base, update the base `upstream` to 2.3.0/`1cd87c4…`/new hash, keep the 2.2.0 snapshot, remove the overlay, generate `capability-matrix.md` plus its `release-notes-draft.md` sibling from both matrix families, and run `scripts/verify.sh` including `test_capability_matrix.py`. The test passes both matrices for the I13 artifact, I9-only for historical artifacts, asserts every ledger `matrix` reference resolves (reverse coverage), and fails when the I13 family is absent. A stale/unmerged overlay, wrong merged upstream, missing snapshot or missing/mismatched capability matrix/release-notes draft fails. Matrix/product discovery uses the active path before archive and explicit `oracle-matrix.md`/`product.md` matches after; exactly one of active/archived must exist, so both/neither and zero/multiple archive matches fail.

### Regression and platform

- Existing `test/compat.rs`, `test/integrations.rs`, store/workset/root/config/completion/view/status/archive/closeout/setup/run/events/receipts/plan/tdd suites.
- `cargo fmt --all --check`; Linux and Windows-target clippy/check; `cargo test --locked`; strict parity; `scripts/verify.sh`.
- Differential harness: update `PINNED_SHA`, `test/fixtures/i3-validator-fixtures.json` `source_sha`, the generated `i3-validator-fuzz.json` and `generate-i3-fuzz.mjs` guard to `1cd87c4…`; run the preflight and the harness against the recorded 2.3.0 build (or record the harness as manual evidence with the exact command/output). A mismatch or missing fixture fails.
- Context working-set/workspace regression; version-pinned assertions updated by I13; dependency diff no new crate; source inventory no new network/subprocess API.
- Windows-target compile/check for the new path formatting; a Windows runtime lifecycle row is recorded only if the runner executes it, otherwise unavailable.

## Evidence expected

- Exact test names, commands, exit codes and fixture paths.
- A config/working-set table: field × valid/invalid × text/JSON × resolved root/store, including trim, over-limit, duplicate/empty ID, truncation.
- A lifecycle table: valid/invalid case × command × expected status/exit/action order.
- Asset capture/manifest/hash comparison and registry hash; removed-file check.
- Base+overlay strict-parity output, version output and family/negative controls.
- Independent verifier/reviewer reports naming the tested HEAD and source fingerprint; I13 evidence uses current-source anchors, while `fb50024` links in the matrix remain baseline snapshots.
- A list of every unexecuted check (Windows runtime, model/host trial, semantic compliance, doctor reference health, 2.4 surfaces) and its remaining risk.

## Recorded local evidence

`docs/agents/runs/engine-i13-parity-refresh/implementation-evidence.md` records
the commands and results: full `cargo test --locked`, strict parity, Linux and
Windows-target clippy/check, `scripts/verify.sh`, deterministic asset capture,
completion-registry `--check`, the fuzz-corpus byte comparison, and both
acceptance simulations. The full differential harness and native Windows
execution remain unexecuted and are recorded as manual/unavailable limits.

## Limits

This is a plan. No result above is evidence until the command/test actually runs on the named snapshot. A Linux green suite does not prove Windows behavior; a config fixture does not prove that an agent follows context/rules; an asset byte comparison does not prove model effectiveness; lifecycle resolution does not prove that an agent executed an action; a process sentinel cannot prove an external launch by other means. Those distinctions remain visible in the final proof.
