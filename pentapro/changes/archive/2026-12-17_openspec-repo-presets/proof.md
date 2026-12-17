# PROOF — OpenSpec repository-backed presets (I16)

## Executed evidence (fixed reviewed snapshot)

Reviewed snapshot: all `87bb5ad11602a28a27d7d4dd72ba8fc6bd4f4920e1eca5dcaf032ec5b4258f4a`, source `a957442119fb249edf7290da68eaff3c4a8a36a107dddc1b7bc74dfc8715b795`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a` (working tree includes I16 source/tests/tooling/overlay; no commit yet). Environment: Linux 6.8.0-155-generic x86_64, Git 2.56.1, Python 3.12.6, Node v26.15.0, rustc/cargo 1.100.1, Windows target installed.

| Criterion / requirement | Evidence | Status |
| --- | --- | --- |
| I16-R1 download/cache/Git/errors | `test/i16.rs` and unit tests in `src/compat/preset_download.rs`/`git.rs`: 20 i16 tests passed; direct probes cache names `PRESETS.GIT` -> `PRESETS-a47d9b6cf8ce`, `café` -> `caf--ef563da37e31`, astral `😀-repo` -> `---repo-<hash>`, HOME/XDG-unset fail-closed/no project writes; fake Git argv/env/profile/fallback/error matrix and local real Git/fake-SSH LF/hooks/long-path coverage; docs/test/verify reports `verify-i16-03.md`/`review-i16-03.md` PASS WITH NOTES. | Passed |
| I16-R2 add repo links | `test/i16.rs` + updated `test/i14.rs` (73 passed): latest/cached same-repo/mixed/conflict/replacement/default/path labels/suffixes/help and concurrent-edit preservation (`preset add` re-reads/current-state fails closed on related change). | Passed |
| I16-R3 update repo links | `test/i16.rs`: selection/no-op/up-to-date early return/errors/wrapping/lifecycle-conflict exact suffix/Markdown diff/fence/trim/control/union/symlink/mode fallback; direct probes concurrent add/remove/remove-key return exact `preset_config_changed` with config unchanged; all-or-nothing validation before write. | Passed |
| I16-R4 preparation/extract/parity/boundaries | `test/i16.rs` + i14/full suite: preparing commands, human notice vs JSON suppression success/failure, readPreset-only/pointer guard, cached offline/no-Git, extract default preparation/local-only target, non-preparing commands; active `parity-ledger-i16.json` 10 rows/10 matrix/4 requirements with strict row mapping + negative controls; `test/parity.rs` strict 7 passed; script tests 22 passed/1 skip; `scripts/verify.sh` 245 passed/2 skip; dependency diff Cargo.lock unchanged/Cargo.toml only `[[test]] i16`; Linux + Windows-target clippy/check-tests passed. | Passed |

## Commands actually executed on reviewed snapshot (verifier/reviewer/implementer final runs)

```sh
cargo fmt --all --check                                      # exit 0
cargo clippy --locked --all-targets -- -D warnings           # exit 0
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings # exit 0
cargo check --locked --tests --target x86_64-pc-windows-msvc # exit 0
cargo test --locked                                          # exit 0 (242 unit tests plus all targets)
cargo test --locked --test i16                               # exit 0 (20 passed)
cargo test --locked --test i14                               # exit 0 (73 passed)
PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity   # exit 0 (7 passed)
python3 -m unittest scripts/tests/test_capability_matrix.py scripts/tests/test_parity_merge.py # exit 0 (22 passed, 1 skipped)
bash scripts/verify.sh                                       # exit 0 (245 Python tests, 2 skipped; Node/plugin; diff check)
git diff --check                                             # exit 0
```

Independent reports: `docs/agents/runs/engine-i16-repo-presets/verify-i16-03.md` (PASS WITH NOTES, 0 blocking), `review-i16-03.md` (PASS WITH NOTES, 0 blocking). Earlier rounds corrected verifier B1/B2 and reviewer REV-01..08/REV2-01..03 findings.

## Developer acceptance and final correction (2026-12-17)

The developer reviewed five external audit responses and authorized a consolidated correction batch before accepting the whole implemented set, archiving the change and invoking `factory-shipper` to publish. The P3 note `I16-REV3-01` was fixed by replacing Unicode-aware `\w` in the scp-like origin regex with explicit ASCII classes plus a `git@café.com:user/repo.git` → `None` regression case; the stale `oracle-matrix.md` header was reconciled. Final post-correction gates ran with explicit exit codes and passed: `cargo fmt --all --check`, `git diff --check`, `cargo test --locked --test i16` (20), `--test i14` (73), strict parity (7), full `cargo test --locked` (242 unit tests plus all suites), Linux and Windows-target clippy/check-tests, and `scripts/verify.sh` (245 passed/2 skipped); `Cargo.lock` unchanged and `Cargo.toml` only `[[test]] i16`. Merged ledger: 459 rows (290 I9 + 73 I13 + 71 I14 + 15 I15 + 10 I16), 365 matrix rows, 0 open/unresolved.

## Notes and limits (recorded, non-blocking)

- **I16-REV3-01 (fixed 2026-12-17):** shared `git::repo_name_from_git_url` scp-like regex now uses ASCII classes matching upstream JS; fixture `git@café.com:user/repo.git` returns `None`. No remaining regex-dialect blocker/note.
- Race-path safety divergence: `preset add` new-default line checks current links empty, and related concurrent add edits fail closed with `preset_config_changed` (both intentional safer race behavior vs non-race oracle path).
- Limits: live network/Git-host authentication not exercised (local real Git + fake SSH/fake Git fixtures); native Windows/macOS runtime not run (Windows-target compile/clippy/check only); manual differential oracle harness not run; no direct diffFolders argv/profile assertion, 10-attempt placement exhaustion, GIT_SSH apostrophe integration, or broad per-command JSON error-shape matrix; `test/i16.rs` is POSIX-gated. Structural/compatibility evidence does not prove semantic compliance or universal security.
