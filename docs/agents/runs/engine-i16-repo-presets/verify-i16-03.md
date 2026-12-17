# Final re-verification — I16 (i16-verify-03)

**Verdict: PASS WITH NOTES** — no blocking findings. NEW-B1 and prior B1/B2/REV-01..08/REV2-01..03 confirmed on corrected snapshot.

Snapshot: all `87bb5ad11602a28a27d7d4dd72ba8fc6bd4f4920e1eca5dcaf032ec5b4258f4a`, source `a957442119fb249edf7290da68eaff3c4a8a36a107dddc1b7bc74dfc8715b795`, head `48e7bfb13cd22698f22f94ff57fffdd084ee577a`. Environment Linux x86_64, Git 2.56.1, Python 3.12.6, Node v26.15.0, cargo/rustc 1.100.1 with Windows target.

## Checks executed (all exit 0)

fmt; `scripts/verify.sh` (245 Python tests, 2 skipped, Node/plugin, diff check); `cargo test --locked`; i16 20 passed; i14 73 passed; strict parity 7 passed; Linux and Windows-target clippy; Windows check-tests; git diff --check; dependency diff Cargo.lock unchanged/Cargo.toml only i16 target. Direct probes: update concurrent add/remove/remove-key link-state returns exact `preset_config_changed`/fix with concurrent config unchanged; cache names `PRESETS.GIT` and `café` exact; new correction tests including file-origin hint, astral cache, diff overflow/killed classification, cross-platform placement pass.

## Notes / limits

- NEW-B1 resolved via cross-platform ErrorKind fixtures with raw Unix/Win32 codes gated; native Windows runtime/CI not executed locally.
- Prior REV/REV2 fixes confirmed; non-blocking regex dialect note: shared `repo_name_from_git_url` Rust `\w` Unicode vs JS ASCII for exotic non-ASCII scp-like host; influence limited to origin-hint edge (preset URL validation rejects non-ASCII short SSH hosts). Could tighten with `(?-u:\w)`.
- Accepted race-path notes: add new-default line checks current links empty; new add `preset_config_changed` on related concurrent edits (intentional safety/concurrency divergence).
- Acceptance/records pending; coverage limits: live network/auth, native Windows/macOS runtime, differential harness, direct diffFolders profile assertion, 10-attempt placement exhaustion, GIT_SSH apostrophe integration, broader JSON error-shape assertions.

PDSA: all corrections/probes/gates pass; no blockers. Metadata: invocation `i16-verify-03`, task `i16-t7-verify-review`, attempt 3, session `ses_d7ee92dc8ffepNmfQRGmp09Vyr`, model `opencode-go/deepseek-v4.1-flash`, usage unavailable. Lesson candidate: mirror JS regex dialect flags explicitly when porting to Rust.
