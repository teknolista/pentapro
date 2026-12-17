# Specification review — `openspec-repo-presets` (I16), invocation `i16-spec-01`

**Verdict: FAIL** — 8 blocking findings, 13 non-blocking findings. The saved contract is not ready for implementation until the blocking oracle mismatches are corrected and the affected contract sections are re-reviewed.

**Scope reviewed (read-only, no edits):**
- `pentapro/changes/openspec-repo-presets/{change,product,project,production,proof,process,oracle-matrix}.md`
- Pinned oracle `/tmp/opencode/openspec-verify-20261216` (`HEAD 288182470c89874d098609396b98ce129ff4d4ab`, `git describe` = `v2.4.1`): `src/core/presets/*`, `src/commands/preset.ts`, `src/core/root-selection.ts`, `src/core/lifecycle.ts`, `src/core/store/git.ts`, CLI registration and preset tests.
- Engine: `src/compat/{presets,preset_cmd,preset_edit,root,git,env,compat}.rs`, `test/i14.rs`, `test/parity.rs`, `scripts/engine/{capability_matrix,merge_parity_overlay}.py`, script tests, `scripts/verify.sh`, current baseline docs/ledger.

## Blocking findings

### B1. `preset update` failure wrapping is stated too broadly and contradicts the oracle
- Upstream `update.ts` wraps only `checkPreset` failures (`cannotUpdate`). `getLatestCommit` and `download(to)` errors pass through as direct download errors; old-commit download/comparison failures are caught and become `changes.unknown`.
- **Correction:** Split I16-R3/matrix 07 into three observable categories: (1) latest lookup/download errors direct `preset_download_failed`/`preset_commit_missing` with known/unknown SHA fix variant; (2) `checkPreset` failures wrapped `Couldn't update <repo> from <sha> to <latest>: <message>` with underlying code/target/fix; (3) old commit download/diff failure `Can't show what changed in <names>. <reason>` while still updating SHA.

### B2. `preset extract` preparation behavior is unresolved and misstated
- Upstream extract uses default root preparation; existing linked repo presets are downloaded/validated before extraction and notice is printed in human mode. Target argument remains local folder only.
- **Correction:** Pin extract preparation behavior; remove TBD; add extract-with-existing-uncached-repo-link test and update matrix/proof.

### B3. Download notice is required unconditionally, but oracle suppresses it in JSON mode
- Upstream root-selection only emits console notice when `!output.json`; `preset add/update/extract` have no `--json` and print directly.
- **Correction:** Pin human-mode-only notice for root-preparing commands; no stderr notice under `--json` (including failure); `prepare_for_root` receives command's JSON flag; add JSON-silence/human-notice assertions.

### B4. Downloaded preset diagnostic paths are overgeneralized (`in <repo>` vs `in that repo`)
- `readPreset`/`findSchemaDir` use `shownPath(file, collection, 'that repo')` (fixes `in that repo`), while lifecycle uses `shownPath(preset.filePath, collection)` (`in <repo>`); both get update suffix when downloaded.
- **Correction:** Support repo label override in `shownPath`; pin both forms per error class and add tests.

### B5. “Leftover `.tmp-*` cleaned opportunistically by future downloads” is false and unsafe
- Upstream never scans/deletes pre-existing `.tmp-*`; only current temp is removed; test asserts `.tmp-killed` remains.
- **Correction:** State leftover temp dirs are ignored/never used and only current temp is removed; no opportunistic cleanup claim.

### B6. Concurrent config-change detection is broader than oracle
- Upstream compares resolved preset link state before edit; unrelated concurrent config edits succeed/preserve; malformed concurrent config may surface parse/edit error.
- **Correction:** Define detection as resolved `presets` link state change; unrelated edit preserved; add test.

### B7. Cache-reuse statement conflicts with `preset update` and new-repo `preset add`
- `preset update` always calls `ls-remote` even when cached/up to date; new-repo `preset add` calls latest lookup before linking.
- **Correction:** Scope no-network/Git reuse to implicit preparation and add-to-existing-same-repo link; state update/new-repo add always contacts remote; align R1/R3.

### B8. Baseline reconciliation omits canonical production/verification docs
- `pentapro/production/operations.md` and `pentapro/proof/verification.md` currently state repo presets remain unsupported/unchanged.
- **Correction:** Add both to acceptance scope/write scope/acceptance criteria; confirm other index text; do not rewrite archived accepted contracts.

## Non-blocking findings

- **N1:** Pin offline/no-such-commit regexes, gitReason line priority/300-char/trailing period, toGitError precedence, full error message/fix table including known-SHA vs unknown-SHA offline fix variant.
- **N2:** Pin extra `git config --get core.sshCommand` call for non-HTTPS when GIT_SSH_COMMAND unset; sshWithoutPrompts quoting/BatchMode/plink behavior; fallback fetch argv without depth; cat-file rethrows original no-such-commit; diffFolders env distinct from configuredGit.
- **N3:** Pin temp layout (`<data>/presets/<name-hash>/.tmp-*` downloads; `<data>/presets/.tmp-*` latest lookup), move retry semantics (only EPERM/EACCES/EBUSY retry max 10 with 50*attempt ms; any error succeeds if target exists; ENOSPC fails once), cleanup retries and POSIX temp mode 0700 or record inherited limit.
- **N4:** Pin diff fence minimum 3 = max(3, longest_run+1), trimEnd only, section separator `\n\n`, changed-empty header fallback to all names; add mode-only/content-equal coverage.
- **N5:** Pin add/edit nuances: flow use only forced for new entry; replacing local removes names/emptied entry transferring only commentBefore; insertion after first replaced/end; default reorder; absolute paths in replaced output; exact conflict fixes; broken unrelated shape-valid link vs malformed config; mixed added/already output; new-default condition `links.length === 0`.
- **N6:** Pin update early-return up-to-date without validating presets; multiple normalized links selected; output uses stored link repo/sha; exact `preset_not_linked` literals or reference archived I14 pinned content; add duplicate-normalized/up-to-date-invalid tests.
- **N7:** State preparation uses readPreset semantics (schema/settings/containment), not checkPreset lifecycle conflict checks (I14-R9 preserved); cover repo `preset_collection_missing` message/fix if reachable.
- **N8:** Qualify security claims to actual 2.4.1 controls/host trust: user Git config/SSH command execution, user filters/smudge drivers (only LFS skipped), GIT_CONFIG_* env not scrubbed; no stronger isolation claim; temp/cache permission limit explicit.
- **N9:** Clarify validation-before-write and link-state concurrency check; not crash/transactional config-write atomicity.
- **N10:** Update stale help/usage text to 2.4.1-facing descriptions (`Link presets from a repo or a local folder`, `Move linked presets to the latest commit of their repos`, `<preset...> <repo-or-path>`) and test help; record explicit divergence if Engine formatting differs.
- **N11:** Pin parity touchpoints: base 449 rows + active I16 overlay; owner/family I16; supersedes allowlist includes I16 targeting `I14-PAR-PRESET-02`; unique IDs/keys; I16 10 matrix/4 requirement coverage/count assertions; post-merge retains I15/I16 with zero open/unresolved; snapshots intact; column 3 I16.
- **N12:** Expand proof: preparing `templates` and schema subcommands; non-preparing store/completion; JSON notice suppression; extract preparation; unrelated concurrent edit; up-to-date/invalid early return; duplicate normalized links; diff fence/trim/mode fallback; config replacement order/comment transfer; dependency inventory diff + Windows-target `cargo check --tests`; help text; collection-missing branch.
- **N13:** Editorial: remove garbled phrase in project.md; clarify SHA parse is case-insensitive then lowercased; LF statement tied to configured Git settings (does not rewrite committed CRLF blobs); unchanged I14 strings referenced by archived contract.

## Outcome

FAIL — implementation should not start until blocking contract corrections are applied and affected sections re-reviewed. No edits or implementation/test commands were executed by the reviewer.

## PDSA and metadata

Plan: read-only review of contract/oracle/source/tests. Do: traced upstream preset/root/extract/update paths and Engine parity assumptions. Study: identified eight blocking oracle mismatches and notes. Act: reported findings for contract correction/re-review.

- invocation_id: `i16-spec-01`; task: `i16-t2-spec`; run: `engine-i16-repo-presets`.
- Provider/model supplied: `opencode-go` / `deepseek-v4.1-flash` (DeepSeek V4.1 Flash 1214); effort/usage unavailable.
- Lesson candidate (English, persistence pending orchestrator): For pinned-oracle specs, require per-call-site tracing of error wrapping/messages/fixes, output-channel/mode behavior, preparation side effects, and temp/cache semantics; trace is not runtime evidence.
