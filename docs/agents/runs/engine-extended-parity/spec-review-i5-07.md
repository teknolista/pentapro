# Spec review — I5 `engine-extended-parity` (revision after `spec-i5-06`)

- Invocation: `spec-i5-07` (attempt 7)
- Run: `engine-extended-parity` (run record version 8)
- Input snapshot: `ee0126bac14e71512f477af9367122397ff0732a205dfb6dcc0af6df5deb1eab`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`. `change.md`, `oracle-matrix.md`, `process.md` and `project.md` were rewritten at 20:12:40; `proof.md` retains its 20:07:11 bytes, `product.md` its 20:02:13 bytes and `production.md` its 19:57:15 bytes. The `spec-i5-07` dispatch is 20:12:48, so the reviewed bytes are the dispatched snapshot. `run_state.py snapshot` independently returns the same fingerprint and HEAD.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `@fission-ai/openspec` 2.2.0, clean `git status`.
- Mode: read-only for project content. Only this report was written; the prompt-policy append to `AGENTS.log` occurred before review. No implementation, dependency, commit or archive action.
- Host/model: host `opencode`, agent `factory_spec`, observed model `opencode-go/deepseek-v4.1-flash`; requested model/effort were not supplied and usage/cost metadata is unavailable.
- Events: the `spec-i5-07` dispatch-requested and dispatched events are present in `events.jsonl`; this role does not append shared events.

## Verdict

**pass** — G1 and G2 are resolved. The revised UPD-16 rules reproduce the pinned byte order for every raw-key permutation I sampled, and INIT-19, UPD-15, ENV-04 and `project.md` now state one consistent read/write model. I found no new contradiction. Two precision gaps remain non-blocking and are listed below for implementation-time attention.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| G1 UPD-16 migration key order | **Resolved** | `oracle-matrix.md:190` now states the universal rule: defaults first, `delivery` before stored extras when set and removed when unset, `workflows` replaced in place when stored and appended last when absent. The revised example matches the reachable CLI sequence. |
| G2 INIT-19 / `project.md` canonicalization | **Resolved** | `oracle-matrix.md:157` and `project.md:109` now match `oracle-matrix.md:189` and `:210`: raw entries retained as written, only the new path canonicalized, `gone` dropped, `unknown` kept, deduped, code-unit sorted. |

## Evidence

### G1 — pinned migration order

- `oracle-matrix.md:190` claims: `getGlobalConfig()` preserves raw key order; migration replaces `workflows` in place and appends it only when absent; default order `featureFlags, profile, workflows`; `delivery` before stored extras when explicitly set; the example `featureFlags, profile, workflows, defaultStore, telemetry`; `delivery` removed when unset.
- Pinned source: `DEFAULT_CONFIG` is `featureFlags, profile, delivery` (`global-config.ts:50-54`); the merge spreads defaults, then parsed keys, then re-inserts `featureFlags` (`:168-178`) and fills `profile`/`delivery` when absent (`:180-184`), so raw non-default keys keep their relative order after the default block. `applyProfileMigration` assigns `profile` and `workflows` in place (`migration.ts:677-690`) and deletes `delivery` only when the raw file lacks it (`:683-689`); `saveGlobalConfig` serializes insertion order and drops an unset retired `delivery` (`global-config.ts:264-282`). The update path calls this migration through the `migrateIfNeeded` alias (`update.ts:58,382`).
- Pinned-`dist` probes with isolated `XDG_CONFIG_HOME` (same harness as the prior round, re-run on this snapshot):
  - `{featureFlags, profile, workflows:[explore], defaultStore, telemetry}` → `featureFlags, profile, workflows, defaultStore, telemetry` — matches the row's example.
  - `{featureFlags, extraKey}` → `featureFlags, profile, extraKey, workflows` — `workflows` appended last after the extra key.
  - `{featureFlags, delivery:"both", extraKey}` → `featureFlags, profile, delivery, extraKey, workflows` — `delivery` kept before extras.
  - `{featureFlags, delivery:"both", workflows:[explore], extraKey}` → `featureFlags, profile, delivery, workflows, extraKey` — the prior counterexample now matches.
  - `{featureFlags, workflows:[explore], delivery:"both"}` → `featureFlags, profile, delivery, workflows` — `delivery` is placed before a stored `workflows`, i.e. "stored position" means position among the remaining raw keys, not absolute raw position.
  - `{featureFlags, defaultStore, delivery:"both", workflows:[explore], telemetry}` → `featureFlags, profile, delivery, defaultStore, workflows, telemetry` — neither clause forces extras ahead of `delivery`.
- The example's history is reachable: `config unset profile` removes only `profile` (`commands/config.ts:460-473`) while `saveGlobalConfig` has already normalized the key block, and the next `update` re-runs the one-time migration. The prior round's CLI observation of `featureFlags, profile, workflows, defaultStore, telemetry` is consistent with the probes above; the oracle source is unchanged at the pinned commit.

### G2 — known-project read/write model

- `oracle-matrix.md:157` (`INIT-19`), `:189` (`UPD-15`), `:210` (`ENV-04`) and `project.md:109` now agree: reads are capped at 1 MiB and filter to absolute, control-character-free strings; the read API exposes only `project` states; writes keep only `{projects:[...]}`, retain raw entries, canonicalize only the new path, drop `gone`, keep `unknown`, dedupe and code-unit sort, write only when absent, and swallow failures.
- Pinned source: `recordedPaths()` opens one handle, caps at 1 MiB, requires an array of absolute control-free strings and dedupes (`known-projects.ts:63-81`); `readKnownProjects()` keeps only `projectState === 'project'` (`:84-87`); `rememberProject()` canonicalizes the incoming path, requires it to be a project, returns when already recorded, filters only `gone` from the recorded list, appends, sorts and atomically writes `{projects:[...]}` (`:93-113`). `init.ts:352` records after project setup; `update.ts:211` records before the project check when not a dry run.
- Pinned-`dist` probe: an existing non-canonical entry `/oldproj/../oldproj` was retained verbatim, the new path was canonicalized, a top-level `extra` key was dropped, and the result was two-space JSON with a newline and code-unit order. This matches all four rows.
- The earlier all-path canonicalization wording is gone from the matrix and `project.md`; the same rule appears in the two dedicated rows and the project design section.

## Contradiction and structure sweep

- Grepped the seven files for `key order`, `insertion order`, `stored order`, `in place`, `appended last`, `canonical`, `projects.json`, `known-project` and `as written`: no remaining row asserts a different migration order or all-path canonicalization.
- `I5-CFG-02`/`I5-CFG-10` (`oracle-matrix.md:125,133`) still state the `featureFlags, profile, delivery` default block followed by explicit optional keys, which is consistent with the revised UPD-16 defaults-first rule.
- `product.md:61,84,130`, `production.md:26,38,53,55` and `proof.md:76,89` contain no competing order or canonicalization claim; `change.md:3,12` and `process.md:38` record `spec-i5-06` completed and `spec-i5-07` in progress.
- No blank line interrupts a matrix table; UPD-14 remains adjacent to UPD-13; the source anchors cited by the revised rows resolve at the pinned commit.

## Remaining gaps and risk

- **Precision, non-blocking:** the phrase “`getGlobalConfig()` preserves raw key order” at `oracle-matrix.md:190` is true only for the relative order of non-default keys; the default block is emitted first. The following clauses and `I5-CFG-02`/`I5-CFG-10` disambiguate it, and the sample permutations all match, but an implementer should not read it as absolute file order.
- **Precision, non-blocking:** “if `workflows` was already stored, it keeps its stored position” means its position among the remaining raw keys after the default block, as the `delivery`-before-extras clause requires. A raw file with `workflows` before `delivery` is not reachable through the shipped config writers (they normalize the block), so the sampled reachable paths are consistent; a hand-edited fixture should use the default-block-first interpretation.
- `INIT-19` does not repeat the read filter that `ENV-04` owns; this is an ownership split, not a contradiction, because `INIT-19` no longer claims all entries are returned.
- No full differential capture, Windows/macOS run, or real-TTY check was executed in this round; those remain G-IMPL/G-VERIFY evidence. The key-order conclusions use source reading plus isolated pinned-`dist` probes.
- This report is the only project write. The contract files were not edited, and no implementation, dependency, publication or archive action was taken.

## PDSA summary

- **Plan**: re-review the seven-file contract specifically for G1/G2 closure, re-run the order and known-project probes that produced the prior counterexamples, and sweep every duplicate statement for the old wording.
- **Do**: read all seven files and `spec-review-i5-06.md`; sampled `global-config.ts`, `migration.ts`, `known-projects.ts`, `commands/config.ts`, `update.ts` and `init.ts`; ran isolated pinned-`dist` probes over default, no-`delivery`, `delivery`-plus-extra, stored-`workflows`, extra-before-default and workflows-before-delivery permutations; ran the known-project probe. No contract edits.
- **Study**: the revised UPD-16 rules compose to the pinned order for every sampled permutation, including the two prior counterexamples; INIT-19/`project.md` now match the dedicated rows. The only residual is wording precision about absolute versus relative stored position, which the surrounding clauses and REQ rows resolve.
- **Act**: report `pass` with the two non-blocking precision notes; leave implementation and the approval set to the orchestrator/developer.

## Lesson candidate (for the orchestrator)

- **Context**: repeated spec re-reviews of a normative JSON key-order row.
- **Observation**: the prior counterexamples were resolved; the remaining risk is wording that says “preserves raw key order” or “keeps its stored position” without stating that the default block is emitted first and that position means relative order among non-default keys. A small permutation probe (default key set, operation-written key, one extra key, and the operation key before/after the optional key) distinguishes the interpretations.
- **Evidence/cause confidence**: high for this snapshot — exact source anchors (`global-config.ts:50-54,168-184,264-282`; `migration.ts:677-690`) and six isolated probes, including the reachable `config unset profile` → `update` sequence.
- **Correction/result**: G1/G2 pass; no byte-order divergence observed.
- **Prevention**: for every pinned insertion-order rule, state explicitly whether order is absolute or relative to the default block, and keep a minimal permutation fixture rather than a single example.
- **Limits**: one pinned commit, Linux, `dist` probes; no full differential capture or cross-platform run; usage/cost metadata unavailable.

## Return

- Invocation ID: `spec-i5-07`
- Verdict: **pass**
- Findings: G1 resolved; G2 resolved; no new contradiction; two non-blocking precision notes
- Snapshot: `ee0126bac14e71512f477af9367122397ff0732a205dfb6dcc0af6df5deb1eab`; observed HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed: the seven files in `pentapro/changes/engine-extended-parity/`
- Written: this report only
