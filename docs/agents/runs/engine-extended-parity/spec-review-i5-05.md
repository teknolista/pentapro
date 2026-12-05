# Spec review — I5 `engine-extended-parity` (revision after `spec-i5-04`)

- Invocation: `spec-i5-05` (attempt 5)
- Run: `engine-extended-parity` (run record version 6)
- Input snapshot: `5b11075cdfe1cc8c90df254afdb6ddd8191e4ff7fecc1b8f1edc7415a0205ca6`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`. Five were rewritten at 20:02:13; `change.md` and `production.md` retain their 19:57:15 bytes. The `spec-i5-05` dispatch is 20:02:27, so the reviewed bytes are the dispatched snapshot.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `@fission-ai/openspec` 2.2.0, clean `git status`.
- Mode: read-only for the repository. Only this report was written. No implementation, dependency, commit or archive action performed.
- Prompt logging: this invocation's prompt was appended once to `AGENTS.log` before review; prior entries were not inspected. The orchestrator dispatch event for `spec-i5-05` is present in `events.jsonl`.

## Verdict

**changes required** — narrow, but one of them is a source-parity error in a normative byte row.

R1, R2, R3 and R7 are resolved. R4 is resolved for the write path but still does not state the pinned read filter. R5 pins the caps and fixed error text in proof, but not the truncation suffix or the `project.md` quote. **R6 is not resolved:** `I5-UPD-16` still says the migration key order is `featureFlags, profile, workflows`; the pinned implementation emits `featureFlags, profile, delivery` when the user set it, then existing extra keys, then `workflows`. R8 is partially resolved: the cross-reference is present and UPD-14 moved before UPD-15–17, but the proof wording and the `change.md`/`process.md` status are still stale.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| R1 D-14 called executable skill text "documentation" | **Resolved** | `process.md:75` now says the pinned instructions "are not executable through the engine until the user aliases it"; `product.md:105`, `oracle-matrix.md:283`, `proof.md:149` and acceptance `product.md:132` agree. No "documentation" claim remains in the skill-text context. |
| R2 proof negative used a home-folder project | **Resolved** | `proof.md:89` now uses `home without openspec/` and explicitly says a home folder with `openspec/` is valid under UPD-02. Matches `update.ts:215-219` once global skills are ignored. |
| R3 adapted no-project path invented global detection | **Resolved** | No `update_project_required` occurrence remains in the seven files. `product.md:94`, `project.md:108`, `oracle-matrix.md:167,191` pin the missing-project message; `oracle-matrix.md:191` says "regardless of any global skills". Source `update.ts:203-210,352-355` confirms the oracle reads global skills and throws the pinned message; the engine's refusal to detect global skills is a recorded divergence, not a second code path. |
| R4 `projects.json` gone/unknown and sort | **Partially resolved** | `oracle-matrix.md:210` now separates `gone` (dropped) from `unknown` (kept) and pins the 1 MiB cap, control filter, canonical/dedupe/code-unit sort. But those distinctions are written as **write** semantics only; the read path is not pinned. See F2. |
| R5 glob cap names and error strings | **Partially resolved** | `proof.md:69` now says 16 nesting levels / 1024 expanded patterns and quotes the fixed error text. `project.md:95` still refers to "their pinned error text" without the strings, and the proof placeholder is `…` while source emits an ASCII `...` after an 80-character cut. See F3. |
| R6 migration byte order with `delivery` kept | **Not resolved** | `oracle-matrix.md:190` still pins `featureFlags, profile, workflows`. Source and a runtime probe show `delivery` and existing extras sit before `workflows`. See F1. |
| R7 approval summaries omitted I4-D-01/02 scope | **Resolved** | `proof.md:19` G-SPEC evidence and `process.md:39` now include the I4-D-01/02 scope confirmation, matching `change.md:11` and `process.md:79`. |
| R8 ordering/bookkeeping | **Partially resolved** | `oracle-matrix.md:168` now cross-references UPD-17, and UPD-14 is no longer after UPD-17. It is still after `PLAN-01..09`, not next to UPD-13. `proof.md:89` retains "assert empty stdout/stderr change", and the status text is stale. See F4. |

## Remaining findings

### F1 (R6, blocking) `I5-UPD-16` still pins the wrong key order when `delivery` or extras exist

- `oracle-matrix.md:190` — "key order is `featureFlags`, `profile`, `workflows`; `delivery` is kept only if the user explicitly set it".
- Pinned source: `getGlobalConfig()` builds `{...DEFAULT_CONFIG, ...parsed, featureFlags: ...}` (`global-config.ts:168-184`), where `DEFAULT_CONFIG` is `featureFlags, profile, delivery` (`:50-54`). `applyProfileMigration` assigns `profile` and `workflows`, then deletes `delivery` only when the raw file lacked it (`migration.ts:677-690`). `saveGlobalConfig` serializes with `JSON.stringify` (`global-config.ts:264`), so insertion order is the file order.
- Runtime probe against the pinned `dist` with an isolated `XDG_CONFIG_HOME`, input `{featureFlags, profile, delivery:"skills", defaultStore, extraKey}` produced:
  `{"featureFlags":...,"profile":"custom","delivery":"skills","defaultStore":"s1","extraKey":42,"workflows":["a","b"]}`.
  Without `delivery` but with `defaultStore`, it produced `featureFlags, profile, defaultStore, workflows`. Only the no-delivery/no-extras case is `featureFlags, profile, workflows`.
- The row itself says unrelated keys are preserved, so the stated order is internally inconsistent when any extra key exists.
- Required: pin the conditional order, for example `featureFlags, profile, delivery (only when the raw file had it), <existing extra keys in merge order>, workflows`, and state separately that the fresh/no-delivery/no-extras default is `{featureFlags, profile, workflows}`. Keep "writes `profile`, then appends/replaces `workflows`".

### F2 (R4 residual) ENV-04 pins write semantics but not the read filter

- `oracle-matrix.md:210` scopes "gone entries ... dropped, unknown entries are kept" to **Writes**; `oracle-matrix.md:157` and `:189` also describe the write path.
- Pinned `known-projects.ts:84-85`: `readKnownProjects()` returns only entries whose `openspec/` is a directory (`project`); both `gone` and `unknown` are dropped on read. The write path (`:97-106`) keeps `unknown`, drops `gone`, and sorts with default code-unit `sort()`.
- A related overstatement: `oracle-matrix.md:210` says writes have "paths canonically resolved", but `rememberProject` canonicalizes only the newly added path (`known-projects.ts:96`); pre-existing entries are retained as read (`:99-106`), not re-canonicalized. The pinned file could therefore keep a hand-edited non-canonical absolute entry.
- Required: split the row into read and write operations: read = only existing `project` states (drop `gone`/`unknown`); write = drop `gone`, keep `unknown`, newly added path canonicalized, dedupe, code-unit sort, write only when absent. If canonicalizing all entries is intended, record it as an engine divergence with byte evidence.

### F3 (R5 residual) Glob error text is fixed in proof but not fully byte-pinned

- `proof.md:69` quotes `Artifact output pattern nests braces more than 16 levels deep: …` and `... expands to more than 1024 patterns: …`.
- Pinned `outputs.ts:47-51,141-145`: the suffix is the full pattern when it is 80 characters or shorter, otherwise the first 80 characters followed by the ASCII string `...`. The spec's `…` is a different character and does not state the 80-character truncation, so a byte fixture cannot reproduce a long-pattern message.
- `project.md:95` still says "their pinned error text" without the strings; a reader of the dependency row alone cannot configure or test them.
- Required: state the 80-character/`...` truncation in `proof.md:69` and either quote the strings or link to the proof/test row from `project.md:95`. This is precision, not an architectural gap.

### F4 (R8 residual, low) Ordering and status bookkeeping are still incomplete

- `oracle-matrix.md:188` places UPD-14 after `PLAN-01..09`; the prior request was to move it next to UPD-13 or renumber. It is no longer after UPD-17, but the UPD sequence is still interrupted.
- `proof.md:89` still says "assert empty stdout/stderr change"; the intended assertion is "no change to stdout/stderr and the same exit code". This is ambiguous enough to mislead a fixture author.
- `change.md:3` still says "`spec-i5-04` re-review pending"; `change.md:12` still says the next step is to dispatch `spec-i5-04`; `process.md:38` still records `spec-i5-04` as pending. `spec-i5-04` completed with changes required and `spec-i5-05` is dispatched, so the approval-set status is stale.
- Required before the contract is presented for G-SPEC: reword the proof assertion and update the status/next-step lines to reflect `spec-i5-04` and `spec-i5-05`. These are bookkeeping, not behavioral blockers.

## What was verified as sound in this revision

- **R1**: the pinned skill text is executable material (`skills/openspec-propose/SKILL.md:4,28-30,82-87`); the contract now consistently says installed but not executable until an alias, and the view footer is explicitly text. No "documentation" claim remains.
- **R2**: `oracle-matrix.md:167` matches `update.ts:215-219`; `proof.md:89` no longer treats a home folder containing `openspec/` as a negative. The only home negative left is a home without `openspec/`, which is simply a missing project.
- **R3**: no invented `update_project_required` remains. The pinned missing-project message is exact (`update.ts:354`), and the global-skill divergence is stated once (`oracle-matrix.md:191`, `project.md:108`, `product.md:94`). `oracle-matrix.md:168` now points at UPD-17.
- **R4 core**: `known-projects.ts:28,40-66,84-85,97-106` confirms the 1 MiB size check on one handle, absolute/control-character filter, `{projects:[...]}` only, two-space JSON plus newline, gone-dropped/unknown-kept write, canonical new path, code-unit `sort()`, atomic temp plus `renameSync`, and swallowed failures.
- **R5 core**: `outputs.ts:13,18,47-51,141-145` confirms the 16-level/1024-expanded-pattern caps and the fixed error prefixes. The units are now correct.
- **R6 partial**: `oracle-matrix.md:190` correctly says `delivery` is kept only when the user explicitly set it (otherwise removed), and `migration.ts:689` matches.
- **R7**: `proof.md:19`, `process.md:39`, `change.md:11` and `process.md:79` all carry the I4-D-01/02 scope confirmation.
- **Table integrity**: no blank lines inside the matrix tables; the source map is intact; no `openspec/projects.json` or `<globalDataDir>/openspec/...` wrong path remains.

## Remaining gaps and risk

- F1 is the only remaining normative behavior/byte defect that should block G-SPEC: an implementer following UPD-16 literally would write the wrong JSON for users with an explicit `delivery` or any extra global-config key.
- F2 and F3 are precision gaps in rows that fixtures will assert; they are smaller than F1 but should be corrected in the same pass.
- No behavioral capture was executed for the full contract. The key-order conclusion was verified by source reading plus a controlled `dist` probe with isolated `XDG_CONFIG_HOME`; the oracle's full fixture capture remains a G-IMPL prerequisite.
- Windows/macOS and real TTY behavior were not exercised; those remain G-VERIFY evidence. No implementation, dependency, publication or archive action was taken.

## PDSA summary

- **Plan**: re-review the seven-file contract against R1–R8 and the prior unresolved mediums; verify each claimed fix against the pinned 2.2.0 source; check for new contradictions; report only actionable residuals.
- **Do**: read all seven files and `spec-review-i5-04.md`; sampled `known-projects.ts`, `update.ts`, `migration.ts`, `global-config.ts`, `outputs.ts`, and the pinned skill text; ran an isolated probe of the migration serialization; checked for stale terms, paths, labels and table integrity. No contract edits.
- **Study**: R1, R2, R3 and R7 are clean. The remaining defects are the expected kind of partial sweep: the UPD-16 row fixed the `delivery` rule but not the order it implies; the projects.json row fixed write semantics but not read semantics; proof fixed the fixed error prefix but not the variable truncation; the status lines were not swept.
- **Act**: report `changes required` with F1 as the blocking source-parity error and F2–F4 as precision/bookkeeping. No implementation, dependency, commit or archive action.

## Lesson candidate (for the orchestrator)

- **Context**: repeated source-derived spec re-reviews where each round fixes the previous residual list.
- **Observation**: a normative byte row was "fixed" by adding the conditional `delivery` rule while leaving the unconditional key-order sentence; a runtime probe on a config with `delivery` and an extra key shows the promised order only holds in the minimal case. The same round pinned write semantics for `projects.json` but left the read filter unstated.
- **Evidence/cause confidence**: high — exact source anchors (`global-config.ts:50-54,168-184,264`; `migration.ts:677-690`; `known-projects.ts:84-106`) and the probe output.
- **Correction/result**: F1 blocks G-SPEC; F2–F4 are queued for the same correction pass.
- **Prevention**: for every conditional byte-shape rule, execute the pinned function with the branch present (delivery/extras), not only the default; for every shared file row, list read and write behavior separately.
- **Limits**: one pinned commit on Linux; no full differential capture; usage/cost metadata for this invocation is unavailable.

## Return

- Invocation ID: `spec-i5-05`
- Verdict: **changes required**
- Findings: F1 (R6, blocking), F2 (R4, precision), F3 (R5, precision), F4 (R8/bookkeeping, low)
- Snapshot: `5b11075cdfe1cc8c90df254afdb6ddd8191e4ff7fecc1b8f1edc7415a0205ca6`; observed HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed: the seven files in `pentapro/changes/engine-extended-parity/`
- Written: this report only
