# PRODUCTION — OpenSpec repository-backed presets (I16)

## Installation and runtime

- Engine binary layout is unchanged (`pentapro` plus `openspec` shim). No new runtime crate/service/daemon.
- Repository presets require user's `git` on `PATH` when a commit is not cached or when `preset update`/new-repo `preset add` runs `ls-remote`. Missing Git maps to `preset_download_failed` fix `Install Git: https://git-scm.com/downloads`; local presets work without Git.
- Cache: `<global data dir>/presets/<repo-name>-<hash>/<sha>`. Completed commit dirs have no `.git`; leftover `.tmp-*` dirs are ignored/never used and **never deleted** by later commands; only the current command's temp is cleaned on exit. Removing cache forces next implicit preparation to re-download; no pruning/expiry added.
- Notice `Downloading the preset collection <repo>...` prints to stderr only in human/non-JSON root-preparing commands and in `preset add`/`update`/`extract` (no `--json`); `--json` root-preparing commands suppress it in success and failure. JSON stdout remains pure.
- Network failures never modify project config/tree; failed downloads clean current temp. `preset update` validates/plans all selected repos before any config write, edits only SHA scalars preserving unrelated concurrent config edits, and performs a link-state concurrency check (not transactional/crash-atomic write). Output is Markdown-oriented per 2.4.1; sections join `\n\n`.
- Existing local-folder workflows unaffected; configs created by OpenSpec 2.4.1 with `repo`/`sha`/`use` work directly. `preset_download_disabled` removed.
- Security/operational limits: Git uses user config/credentials; hooks are redirected to the configured never-created empty `core.hooksPath`, submodules/LFS smudge/prompt disabling/protocol allowlist are controlled, and user-configured SSH commands/Git config and non-LFS filters/smudge drivers can execute as upstream; ambient `GIT_CONFIG_*` env is not scrubbed; no stronger isolation claim. POSIX temp dirs aim for 0700 where platform supports; Windows/macOS runtime not locally claimed. Tests use fake/local Git fixtures; live host/network/auth behavior is environment-dependent and not claimed.

## Rollout, recovery and support

- No destructive migration; rollback is reverting the change (cached data is inert and may remain).
- Interrupted download leaves ignored `.tmp-*`; rerun retries. Earlier successful repos in a failing multi-repo update retain previous SHAs because no config write occurs until all validations pass. Config edit failure leaves editing to existing `preset_edit_failed` path; link-state mismatch fails `preset_config_changed`; malformed concurrent config may surface parse/edit error.
- Diagnostics name repo URL/preset relative path (`presets/<name>.yaml in that repo` or `in <repo>` for lifecycle); preset-built diagnostics do not intentionally append cache temp/commit paths or URL credentials, while unexpected raw non-Git OS errors are passed through as 2.4.1 and may name paths (inherited limit). Differential harness remains manual; network-dependent oracle cases are not claimed unless executed.
- Compatibility: Linux x86_64, macOS arm64, Windows Server 2022 via CI compile/runtime scope; native Windows/macOS runtime beyond compile/clippy not locally claimed. Downstream compat/shim consumers keep shapes except intended preset repo behavior/help/error removal. At acceptance update `README.md`, roadmap, `product/features.md`, `project/architecture.md`, `production/operations.md`, `proof/verification.md`, `skills/pentapro-engine/SKILL.md` and ledger/archive.
