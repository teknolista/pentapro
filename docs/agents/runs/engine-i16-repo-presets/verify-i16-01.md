# Verification — I16 implementation (i16-verify-01)

**Verdict: FAIL** — all executed gates passed, but two blocking criterion gaps were found by adversarial probes. No source/contract edits.

- Snapshot: all `c97c49cdb4ffb9e9b36f65db709766d303a18136d2ce7fb8b81897645a995d1f`, source `2ec1ac9793b12d70892e5d4f95af7eb6d26bd251fab1212d5f0345996370c272`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`.
- Environment: Linux x86_64, Git 2.56.1, Python 3.12.6, Node v26.15.0, cargo/rustc 1.100.1 with Windows target.

## Checks executed (all exit 0)

`cargo fmt --all --check`; `cargo test --locked`; `cargo test --locked --test i16` (16 passed); `cargo test --locked --test i14` (72 passed); `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` (7 passed); Linux clippy all-targets -D warnings; Windows-target clippy all-targets -D warnings; Windows-target `cargo check --locked --tests`; `bash scripts/verify.sh`; dependency diff (`Cargo.lock` unchanged, `Cargo.toml` only i16 target).

## Blocking findings

- **B1 (I16-R3):** `preset update` with a concurrent valid edit adding/removing a link returns `preset_edit_failed` instead of `preset_config_changed`. `src/compat/preset_edit.rs:1844-1860` rejects `ranges.len() != links_count` before `verify_current(source)`. Oracle compares link state before structural rejection. Probe: fake Git added a valid local link during `ls-remote`; got `Couldn't edit ...` / `Edit it by hand.` instead of `<config> changed while OpenSpec was updating its presets.` / `Run the command again.` Fix order for parseable concurrent config; preserve malformed-config errors separately; add add/remove-entry concurrency test.
- **B2 (I16-R1/I16-PRESET-01):** Cache directory name differs from upstream `repoNameFromGitUrl`: `preset_download.rs:679-697` uses Unicode `is_alphanumeric()` instead of ASCII `[^\w.-]` replacement, and underlying git name helper strips `.git` case-sensitively instead of upstream `/\.git\/?$/i`. Probe `https://github.com/acme/PRESETS.GIT` produced `PRESETS.GIT-a47d9b6cf8ce` instead of `PRESETS-a47d9b6cf8ce`; Unicode letters also retained. Mirror exact ASCII/regex/case semantics; add uppercase-suffix/Unicode cache tests.

## Non-blocking / limits

- `preset add` reads config before slow downloads and may overwrite unrelated concurrent edits; oracle re-reads at edit time. Recommended alignment/test.
- Stale source comment in `presets.rs:1789-1792` still mentions `preset_download_disabled`/local-only preparation.
- Acceptance docs/ledger/archive/records still pending before acceptance.
- Coverage gaps: direct diffFolders argv/env/timeout profile, 10-attempt placement exhaustion, GIT_SSH apostrophe escaping, uppercase `.GIT`/Unicode cache, concurrent add/remove entry; JSON error shapes concentrated in list/new; Windows/macOS live runtime and network/auth unverified; test/i16.rs POSIX-gated using fake SSH/local Git.

PDSA: standard gates passed but adversarial oracle probes exposed two introduced mismatches. No edits in verifier role. Metadata: invocation `i16-verify-01`, task `i16-t7-verify-review`, attempt 1, session `ses_d7ee92dc8ffepNmfQRGmp09Vyr`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: semantic concurrency comparison before structural checks; mirror exact ASCII/regex/case semantics with adversarial fixtures.
