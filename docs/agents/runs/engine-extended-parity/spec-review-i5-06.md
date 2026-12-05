# Spec review — I5 `engine-extended-parity` (revision after `spec-i5-05`)

- Invocation: `spec-i5-06` (attempt 6)
- Run: `engine-extended-parity` (run record version 7)
- Input snapshot: `e9a9db4a051cbac35919c569ba2749fe7255c87753f3ead599549457ad20e9dd`
- Observed HEAD: `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed content: the seven files in `pentapro/changes/engine-extended-parity/`. `change.md`, `oracle-matrix.md`, `process.md`, `project.md` and `proof.md` were rewritten at 20:07:11; `product.md` retains its 20:02:13 bytes and `production.md` its 19:57:15 bytes. The `spec-i5-06` dispatch is 20:07:23, so the reviewed bytes are the dispatched snapshot. The snapshot helper independently returns the same fingerprint and HEAD.
- Pinned oracle: `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, `@fission-ai/openspec` 2.2.0, clean `git status`.
- Mode: read-only for the repository. Only this report was written. No implementation, dependency, commit or archive action performed.
- Host/model: host `opencode`, agent `factory-spec`, observed model `opencode-go/deepseek-v4.1-flash`; requested model/effort were not supplied and usage/cost metadata is unavailable.
- Prompt logging: this invocation's prompt was appended once to `AGENTS.log` before review; prior entries were not inspected. The orchestrator dispatch event for `spec-i5-06` is present in `events.jsonl`.

## Verdict

**changes required** — F3 and F4 are resolved; F1 and F2 are only partially resolved because their corrections were not carried into every branch and every duplicate row. G1 is a remaining normative byte-order error; G2 is a remaining row-to-row contradiction. Neither is an architectural gap.

## Prior findings: disposition

| Prior finding | Status | Note |
|---|---|---|
| F1 UPD-16 migration key order | **Partially resolved** | The fresh/default order and the `delivery`-plus-extra-key order now match probes. The row is still wrong when the raw config already contains `workflows` before the extra keys, which is reachable through the shipped `config unset profile` path. See G1. |
| F2 ENV-04 read/write split | **Partially resolved** | `oracle-matrix.md:210` and `:189` now match `known-projects.ts` exactly, including read filtering and new-path-only canonicalization. `oracle-matrix.md:157` (`I5-INIT-19`) and `project.md:109` still state the old all-path canonicalization and omit the read/unknown distinctions. See G2. |
| F3 glob error strings and truncation | **Resolved** | `proof.md:69` and `project.md:95` both quote the exact prefixes, the 16/1024 caps, the 80-character cut and the ASCII `...`, matching `outputs.ts:47-51,141-145`. |
| F4 UPD-14 ordering, proof wording, statuses | **Resolved** | `oracle-matrix.md:179` places UPD-14 directly after UPD-13; `proof.md:89` says "assert no stdout/stderr output and no exit change"; `change.md:3` and `process.md:38` record `spec-i5-05` completed and `spec-i5-06` pending. |

## Remaining findings

### G1 (F1 residual, normative byte order) UPD-16 still over-pins `workflows` to last position

- `oracle-matrix.md:190` says that when `delivery` is set or extra keys exist the order is `featureFlags`, `profile`, `delivery`, `<existing extras in stored order>`, `workflows`, and separately that it "appends/replaces `workflows`".
- Pinned source: `getGlobalConfig()` builds `{...DEFAULT_CONFIG, ...parsed, featureFlags: ...}` (`global-config.ts:168-184`). `DEFAULT_CONFIG` is `featureFlags, profile, delivery` (`:50-54`), so any raw keys other than those three keep their stored file order after `delivery`. `applyProfileMigration` assigns `profile` and `workflows` in place (`migration.ts:680-681`) and deletes `delivery` only when the raw file lacked it (`:683-689`); `saveGlobalConfig` serializes insertion order (`global-config.ts:264,284-285`).
- Controlled probe with the pinned `dist` (`/tmp/opencode/probe-i506/migrate.cjs`) and an isolated `XDG_CONFIG_HOME`:
  - Raw `{featureFlags, delivery:"both", extraKey}` -> `{"featureFlags":{},"profile":"custom","delivery":"both","extraKey":42,"workflows":["a","b"]}`. This matches UPD-16.
  - Raw `{featureFlags, delivery:"both", workflows:["explore"], extraKey}` -> `{"featureFlags":{},"profile":"custom","delivery":"both","workflows":["a","b"],"extraKey":42}`. This contradicts UPD-16's `extras, workflows` order.
- The branch is reachable through the implemented CLI, not only hand editing. `openspec config unset profile` leaves `workflows` and any other keys in the file; the next `update` re-runs the one-time migration. In an isolated `XDG_CONFIG_HOME` the pinned CLI produced `featureFlags, profile, workflows, defaultStore, telemetry`, while UPD-16 currently implies `featureFlags, profile, defaultStore, telemetry, workflows`.
- Required: state the universal rule, for example `featureFlags`, `profile`, `delivery` when kept, then the remaining raw keys in stored order (including `workflows` when present), with `workflows` appended only when absent and replaced in place when present. Alternatively, scope the current sentence explicitly to configs without an existing `workflows` key. Keep the fresh default and `delivery` removal rules.

### G2 (F2 residual, precision) Two duplicate rows still describe all-path canonicalization

- `oracle-matrix.md:157` (`I5-INIT-19`) says writes "drop gone entries, dedupe, canonically resolve, code-unit sort" without the read filter, the `unknown`-kept rule or the new-path-only qualifier. `project.md:109` says the format uses "absolute canonical paths". Both conflict with `oracle-matrix.md:210` (read returns only `project`; writes drop `gone`, keep `unknown`, canonicalize only the newly added path, existing entries stay as written) and `:189`.
- Pinned source: `readKnownProjects()` returns only entries whose `openspec/` is a directory (`known-projects.ts:84-85`). `rememberProject()` canonicalizes only the incoming `projectPath` (`:96`), keeps the raw `recordedPaths()` entries after filtering only `gone` (`:99-106`) and sorts the resulting strings (`:106`). A probe with a deliberately non-canonical existing entry (`/oldproj/../oldproj`) retained that exact string while canonicalizing the new project path; the stored `projects` array also keeps unknown top-level keys out and keeps unknown project states in.
- Required: align `I5-INIT-19` and `project.md:109` with `I5-ENV-04`/`I5-UPD-15`: read = only existing `project` states; write = raw entries deduped, `gone` dropped, `unknown` kept, only the new path canonicalized, existing entries as written, code-unit sorted, write only when absent. This is precision, but all three rows are normative and the separate evidence IDs (`i5-init-known-project`, `i5-env-known-projects`, `i5-upd-known-project`) can otherwise assert different bytes.

## What was verified as sound in this revision

- **F1 default and delivery branches**: the fresh/no-`delivery`/no-extra case and the explicit-`delivery`-plus-extra case match `migrateIfNeeded`, not just `applyProfileMigration`. The `delivery` removal condition matches `migration.ts:683-689` and `global-config.ts:271-281`.
- **F2 dedicated rows**: `oracle-matrix.md:210` matches `known-projects.ts:30-31,40-66,84-106,93-131` for the 1 MiB cap, single-handle read, absolute/control filter, `{projects:[...]}` shape, two-space JSON plus newline, dedupe, `gone`/`unknown` split, new-path-only canonicalization, code-unit sort, write-if-absent and swallowed failures. `oracle-matrix.md:189` agrees.
- **F3**: `proof.md:69` and `project.md:95` both carry the exact `Artifact output pattern nests braces more than 16 levels deep:` and `Artifact output pattern expands to more than 1024 patterns:` prefixes, the 80-character cut and the ASCII `...`. `outputs.ts:13,18,47-51,141-145` confirms the caps and truncation.
- **F4**: UPD-14 is adjacent to UPD-13 (`oracle-matrix.md:178-179`); the proof assertion is no longer the ambiguous "assert empty stdout/stderr change"; the approval-set status lines reflect `spec-i5-05` completion and `spec-i5-06` dispatch.
- **Snapshot and structure**: the snapshot helper returns `e9a9db4a...` at `ea118a7a...`; no blank lines inside the matrix tables were found; the source map and evidence labels remain intact. No `update_project_required` or wrong `openspec/projects.json` path remains.

## Remaining gaps and risk

- G1 is the material remaining risk: an implementer following UPD-16 literally can write the wrong byte order for a config that already stores `workflows` plus any extra key, including the reachable `config unset profile` sequence. The fixture family `i5-upd-profile-config` would then fail against the oracle.
- G2 is a documentation contradiction in three normative places. It does not change the implementation if the implementer follows ENV-04, but it can create a false fixture for `i5-init-known-project`.
- No full differential capture was executed. The key-order conclusions use source reading plus controlled `dist` probes with isolated `XDG_CONFIG_HOME`/`XDG_DATA_HOME`; the oracle's full fixture capture remains a G-IMPL prerequisite.
- Windows/macOS and real TTY behavior were not exercised; those remain G-VERIFY evidence. No implementation, dependency, publication or archive action was taken.
- This report is the only repository write; the contract files were not edited.

## PDSA summary

- **Plan**: re-review the seven-file contract against F1-F4, verify each claimed correction against the pinned 2.2.0 source, look for contradictions the corrections introduced, and report only actionable residuals.
- **Do**: read all seven files and `spec-review-i5-05.md`; sampled `global-config.ts`, `migration.ts`, `known-projects.ts`, `outputs.ts`, `config.ts` and the pinned CLI path; ran isolated probes for migration byte order (default, extra key, delivery, pre-existing workflows) and for existing-entry canonicalization. No contract edits.
- **Study**: F3 and F4 are clean. F1's new conditional order is correct only when the raw config has no `workflows` key; the shipped `config unset profile` path makes the counterexample reachable. F2's dedicated rows are exact, but two duplicate rows still carry the old all-path wording. The remaining defects are the same class of partial sweep seen in earlier rounds.
- **Act**: report `changes required` with G1 as the normative byte-order residual and G2 as the row-consistency residual; no implementation or publication action.

## Lesson candidate (for the orchestrator)

- **Context**: repeated source-derived spec re-reviews where each round fixes the previous residual list.
- **Observation**: a conditional JSON key-order row was pinned from the default and `delivery`-plus-extra branches, but the operation itself writes `workflows`; when that key already exists, the claimed "extras then workflows" order is wrong. A dedicated read/write row was fixed while two duplicate summary rows retained the old all-path canonicalization.
- **Evidence/cause confidence**: high — exact source anchors (`global-config.ts:50-54,168-184,264,271-285`; `migration.ts:680-690`; `known-projects.ts:84-106`) and isolated pinned-`dist`/CLI probes, including `config unset profile` followed by `update`.
- **Correction/result**: G1 blocks the byte row's completeness; G2 is queued for the same correction pass.
- **Prevention**: for every JSON key-order rule, execute the real CLI path that creates the raw order, including keys the operation writes, not only a fresh file plus one optional key. When changing a shared helper's semantics, grep every matrix and project row for the old verbs and reconcile all evidence IDs in the same pass.
- **Limits**: one pinned commit on Linux; no full differential capture; usage/cost metadata for this invocation is unavailable.

## Return

- Invocation ID: `spec-i5-06`
- Verdict: **changes required**
- Findings: G1 (F1 residual, normative byte order), G2 (F2 residual, precision/duplicate rows)
- Snapshot: `e9a9db4a051cbac35919c569ba2749fe7255c87753f3ead599549457ad20e9dd`; observed HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Reviewed: the seven files in `pentapro/changes/engine-extended-parity/`
- Written: this report only
