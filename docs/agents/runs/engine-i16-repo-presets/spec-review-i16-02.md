# Specification re-review — `openspec-repo-presets` (I16), invocation `i16-spec-02` (attempt 2)

**Verdict: FAIL** — 1 blocking finding introduced/left by the correction batch (B9), plus non-blocking precision/consistency notes. Round-1 blocking items B1–B8 and non-blocking items N1–N13 are substantively resolved.

## Blocking finding

### B9. Lifecycle-conflict fixes use a different update suffix than `withUpdateStep`
- `src/core/presets/preset.ts:51-55` (`withUpdateStep`): ` If you've already linked the preset, then run: openspec preset update` — used for preset read/invalid/settings/schema and invalid-lifecycle-read fixes.
- `src/core/lifecycle.ts:240-250` (`combineLifecycleConfigs`): for a downloaded preset with duplicate project/preset action IDs, fix is `Rename or remove '<ids>' in one of these files: <read.filePath>, <project.filePath>. If you change the preset and it's already linked, then run: openspec preset update` (distinct suffix “If you change the preset and it's already linked”).
- `lifecycle.ts:212-215` sets downloaded `read.filePath` via `shownPath(preset.filePath, collection)` (`presets/strict.yaml in <repo>`).
- **Correction:** Pin both variants explicitly and add exact assertion tests for repository `preset add` conflict and `preset update` conflict fix; update product/project/matrix rows 05/07.

## Confirmation of round-1 findings

- B1–B8 all substantively resolved (direct download vs checkPreset wrapper vs old-commit diff unknown; extract default preparation; JSON notice suppression; path labels; leftover temp behavior; link-state concurrency; cache reuse scope; production/verification doc reconciliation).
- N1–N13 substantively resolved.

## Non-blocking findings

- **N14:** `change.md:13` still summarizes `presets/<name>.yaml in <repo>` blanket; update to two-label rule (`in that repo` for preset/schema/read/settings; `in <repo>` for lifecycle).
- **N15:** `project.md` dropped `showChanges` workspace/equality design detail (copied linked preset YAML + referenced schema dirs in temp workspace, ignore modes, symlink target equality, old-invalid schema behavior). Restore in project and add symlink-target/old-invalid test note in proof.
- **N16:** Add target fields in pinned literals (`preset_download_failed`/`preset_commit_missing` target `preset`; `preset_collection_missing` target `config.presets`); pin `toGitError` empty-reason fallback first line of error message and scope/cover latest no-such-commit undefined-sha edge; pin new-repo missing preset error/fix; preserve pointer-only `assertPointerLinksNoPresets` guard in project/proof; reword R1 precedence to pinned order; clarify `preset add` validates only newly added names.
- **N17:** Remove meta phrase “no garbled wording” in project; rephrase production hooks wording (hooks redirected to empty configured path; user SSH/config filters can execute); fix proof typos; define `<elsewhere>` known/unknown SHA substitutions explicitly.

## Outcome/PDSA

FAIL — B9 requires contract correction and focused re-review before implementation. No edits/implementation/test commands executed.

Metadata: invocation `i16-spec-02`, task `i16-t2-spec`, attempt 2, input snapshot `6ae9e3ecf3d4d66da43b5661748d12bfb3667b8609b3e3f27352c8d85c3cc02f`, model `opencode-go`/`deepseek-v4.1-flash` (effort/usage unavailable). Lesson candidate: enumerate all source branches emitting an error class before generalizing a suffix/literal; source trace is not runtime proof.
