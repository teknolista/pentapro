# I3 verification — verify-i3-05

- Run: `engine-openspec-validate`, invocation `verify-i3-05`, task `verify-i3-01`, attempt 5, record version 13. Tested HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e` on `main`; supplied input fingerprint `b242d821c40e2629ab879a7520a096427a70954ccd9ce822b2342ce47edbe2bf` (matches `run.json`). Before-run snapshot and post-run re-snapshot both `b242d821…2bf`; the helper excludes `docs/agents/runs`, so this receipt does not alter it. `git status --porcelain=v1 | sort | sha256sum` was `ec564086643283bbf5a1904c91a639d7eedaecb3560046fe30bb3663347afd9a` before and after the checks, identical to receipt `verification-i3-03`; `git diff --cached` was empty (no staged entries). Verdict: **PASS with limits**. `I3-REVIEW-01` independently reproduced as corrected; no new defect found. This is not developer acceptance and does not itself update run gates.
- Environment: Linux `6.8.0-151-generic` x86_64, UID 1000, Python 3.12.6; `rustc`/`cargo` 1.100.1. Pinned oracle `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, tracked/untracked clean; Node `v26.10.0`. Harness identity: `upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, `dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`, `lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`, `node_sha256=ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da`, `engine_sha256=7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995` (same binary bytes as `verify-i3-03`, consistent with the only intervening change being `HANDOFF.md`). Hashes bind bytes, not source-to-build provenance.

## Commands executed (repo root, `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-05-target`, target removed first)

| Command | Result |
|---|---|
| `cargo fmt --all --check` | pass, exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass, exit 0, no warnings |
| `cargo test --locked --offline` | pass: 7 unit + 12 native CLI + 16 compatibility = 35 passed, 0 failed |
| `cargo build --locked --offline` | pass; `debug/pentapro` sha256 `7c562304…e995` |
| `python3 test/differential.py <binary> /tmp/opencode/openspec-oracle/bin/openspec.js <node>` | pass, exit 0; 47 `PASS` lines, including `PASS I3 180 validator differential cases` (45 corpus cases × normal/strict × human/JSON), implicit-root/lexical-name/symlink, EISDIR, invalid UTF-8, option ordering and the intentional mixed-depth refusal control |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | pass: 410 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues (file count rose from 406 because of the untracked docs added since the prior receipt) |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | pass: 20 evaluation cases |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | pass: plugin metadata checked |
| `git diff --check` | pass, exit 0 |

The differential harness asserted persistent project/HOME/external-target snapshot equality around every comparison and normalized only the two temporary fixture roots and nondeterministic `durationMs` (after asserting `type is int and >= 0`). Project source, tracked docs and the Git index were not modified.

## I3-REVIEW-01 BOM correction — independently reproduced

Independently authored probe `/tmp/opencode/verify-i3-05-bom.py` (does not import `test/differential.py`), with isolated reference/Engine project + HOME roots and `schema: spec-driven` config. Seven fixtures, each run in JSON and human mode: full JSON compared (minus measured `durationMs` after int/≥0 assertion), exit status, stdout and stderr compared after replacing only the differing side root. **14/14 comparisons matched the pinned oracle exactly; FAILURES=0.**

- BOM immediately before the first `## Requirements` (`\ufeff## Requirements` as line 1), non-keyword body, `## Purpose` after: `ERROR file` line 2 outside-Requirements **plus** `WARNING requirements[0]` `Requirement "Save" should contain SHALL or MUST (RFC 2119 best practice for English specs)`; exit 1. Human output matched byte-for-byte (`✗`/`⚠` ordering and pinned next steps on stderr).
- Same shape with no body: `ERROR file` line 2 **plus** `ERROR requirements[0]` `Requirement "Save" must contain SHALL or MUST`; exit 1.
- No-BOM controls for both shapes: only the body issue — warning-only gives `valid:true`/exit 0, empty body gives `ERROR requirements[0]`/exit 1 — confirming the structural path is not over-stripped.
- BOM + CRLF reproduced the line-2 structural error and body warning identically; BOM with keyword body and a scenario missing `THEN` produced the structural error plus scenario warning and **no** body issue; BOM with keyword body and a valid scenario produced the structural error only. All matched the oracle, whose pinned structural scan likewise does not strip the BOM.

Behavioural outcome: the pre-fix symptom (canonical requirements block not found after BOM → body/scenario rules skipped) is absent; body and scenario issues are now emitted exactly as the pinned oracle does. Source inspection confirms exactly one leading U+FEFF strip in `src/validation_core.rs` (canonical block scan), none in `src/validation_schema.rs` (structural scan), and `structural_issues(input)` is evaluated on the unmodified input, so the strip cannot leak into the structural finding.

## Criterion-to-evidence coverage

- **I3-001 complete validation — PASS with limits.** 180 differential comparisons on the real binary (45 corpus cases, including three BOM cases, × normal/strict × human/JSON) plus the independent 14-comparison BOM matrix and the 430-case generated fuzz matrix in the unit suite. Exercise schema, structure, placeholder, body and scenario branches match. Limit: finite corpus; complete source-branch equivalence is not established.
- **I3-002 strict — PASS.** Differential compares both modes for every case; independent warning-only fixture returns `valid:true`/exit 0 normally with the warning preserved and `valid:false`/exit 1 in `--strict` with byte-identical findings after side-root normalization (ad-hoc dual-root probe, stderr identical).
- **I3-003 unsupported — PASS for tested forms.** Nine independent probes in an isolated root (duplicate `--json`, duplicate `--strict`, duplicate `--type`, missing `ID`, missing `--type`, `--type change`, `--all`, smuggled `--root`, `--report findings`) each returned exit 2, empty stdout and the 44-byte `unsupported compatibility command or syntax` stderr message. Limit: exhaustive permutations and upstream-divergence byte comparisons are unproven.
- **I3-004 no effects/coexistence — PASS with limits.** Every differential and BOM comparison verified persistent equality of project/HOME/external-target trees (file bytes and link targets); `git status` hash and empty index unchanged. Source inspection of `compat.rs`, `validation_core.rs`, `validation_schema.rs` and `spec_parser.rs` finds no subprocess spawn, network or write (write paths exist only in `src/native.rs`, outside the validate path); I1/I2 tests and collection/plugin checks pass. Limit: no proof against transient writes or hostile races.
- **I3-005 root/config/path — PASS for exercised cases.** Implicit root, lexical `..` name, mixed-depth refusal, EISDIR, invalid UTF-8, conservative config preflight (native tests) and discovery controls matched. Limits: Linux/Node 26 only; exhaustive permission variants and simultaneous-discovery-failure timing are unverified.
- **I3-006 validator final-read boundary — PASS for exercised cases.** Composed external-directory + back-link `spec.md` validates successfully while I2 `show` rejects it in the same differential run; unrelated external spec-file link aborts discovery first. Limit: other outside-target and permission variants unexercised.

## Limits

Linux/Node 26 only; a finite corpus and authored fixtures are not an equivalence proof; no Windows/macOS/Node 24, exhaustive permission, concurrent-discovery, transient-write or hostile-race evidence; full OpenSpec/Engine parity beyond I3 stays pending. Source/binary hashes do not authenticate build provenance. This receipt is not developer acceptance, and only the orchestrator updates `run.json`/`events.jsonl`.

## PDSA

Planned against the accepted criteria, the recorded `I3-REVIEW-01`, `spec-confirm-i3-05` and lessons LL-009–011, using a fresh isolated target dir and a self-authored oracle probe rather than reusing the project harness. Executed the full command set and the BOM/no-BOM/CRLF/scenario matrix; studied the actual issues, human output and the upstream/Rust normalization call-sites. No unexpected failure, so no correction attempt was needed (the strict dual-root probe's initial JSON mismatch was my own missing root normalization, re-checked as identical). No new lesson identified; LL-010 already covers per-call-site source-language normalization parity. Configured model/effort and token usage were not independently observed and remain unknown.
