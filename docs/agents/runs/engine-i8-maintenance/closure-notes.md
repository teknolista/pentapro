# I8 maintenance closure — 2026-12-09

## Scope

- Exposed the six native families in `pentapro --help` and in each family's `--help`/`-h`, with two regression tests in `test/i8.rs`.
- `README.md`: I1–I8 status and a documented table/examples for host, setup, bundle, lessons, profile and metrics; refreshed traceability and maintenance pointers.
- `docs/agents/lessons-learned.md`: explicit legacy-format note explaining the `lessons check` findings without rewriting accepted history.
- Historical pointers: the discovery roadmap table, the archive README matrix note and the review index now distinguish historical proposals from the living records.
- `pentapro/proof/verification.md`: clarifies the acceptance test count versus the current maintenance snapshot.
- Local installed collection refreshed and verified: 26 skills, six factory roles for OpenCode and Antigravity, and the generated plugin catalog; `check_agent_profiles.py` reports all 12 profiles `current`.

## Publication

- Commit `10bc7633626dcf3c053d835cda9b6405e2f70638`, parent `1594537e1e192e66f5a5af26e17c15dedb175015`, fast-forward to `origin/main` and remote-verified by the authorized `factory_shipper` (`ship-i8-maintenance-01`).
- CI observed for that head: “Validate Rust engine” run `48316245295` and “Validate skill collection” run `48316245316`, both completed successfully via `gh run list`.
- No merge, release, deployment, tag, force-push or history rewrite was performed.

## Verification

- `cargo fmt --all --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`: clean.
- `cargo test --locked --offline`: 20 suites, 623 tests, 0 failed (29 I8 tests).
- `bash scripts/verify.sh`: rc 0 — 654 Markdown, 1991 links/anchors, 26 version checks, 0 issues; 20 evaluation cases; Python and Node suites pass.
- `git diff --check`: clean. Manual `--help` probes passed for the global listing and all six families.

## Record freeze

The run record is frozen at the delivered snapshot (`10bc763`); the receipt commit advances Git HEAD by one commit, so `run_state.py check` reports the documented snapshot drift rather than a new effect. This follows the same closeout convention as the archived I7 and I8 runs.
