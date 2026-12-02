# I3 verification — verify-i3-03

- Run: `engine-openspec-validate`, invocation `verify-i3-03`, record version 10. Tested HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`; supplied input fingerprint `5b235bcb572c56ef3d54cb8a356194ee5e566c5e52fded033b551ab1915fe556`. Before and after source snapshot both `5b235bcb572c56ef3d54cb8a356194ee5e566c5e52fded033b551ab1915fe556` (the helper excludes `docs/agents/runs`, so adding this receipt does not alter it); `git status --porcelain=v1 | sort | sha256sum` was `ec564086643283bbf5a1904c91a639d7eedaecb3560046fe30bb3663347afd9a` across the check run, with no staged entries. The receipt file is the only subsequent addition, under the excluded factory-records path. Verdict: **PASS with limits**. `I3-REVIEW-01` is corrected and independently reproduced; no new defect found. This is not developer acceptance and does not mark the run gates.
- Environment: Linux `6.8.0-151-generic` x86_64, UID 1000; `rustc`/`cargo` `1.100.1` (prior receipts recorded `1.100.0`; observed drift only, not a defect). Pinned OpenSpec checkout `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean; Node `v26.10.0`. Harness identity: `upstream_cli_sha256=ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6`, `dist_tree_sha256=a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d`, `lock_sha256=4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28`, `node_sha256=ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da`, `engine_sha256=7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995`. Hashes bind bytes; they do not authenticate source-to-build provenance.

## Commands executed (from repo root, `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-03-target`, target removed first)

| Command | Result |
|---|---|
| `cargo fmt --all --check` | pass, exit 0 |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | pass, exit 0 |
| `cargo test --locked --offline` | pass: 7 unit + 12 native CLI + 16 compatibility = 35 passed, 0 failed |
| `cargo build --locked --offline` | pass; binary `debug/pentapro` sha256 `7c562304…e995` |
| `python3 test/differential.py <binary> <oracle>/bin/openspec.js <node>` | pass, exit 0; 47 `PASS` lines including `PASS I3 180 validator differential cases`, implicit-root/lexical-name/symlink, EISDIR, invalid UTF-8, option-order and intentional mixed-depth refusal controls |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | pass: 406 Markdown files, 1513 local links/anchors, 26 version checks, 0 issues |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | pass: 20 evaluation cases |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | pass: plugin metadata checked |
| `git diff --check` | pass, exit 0 |

The differential harness asserted persistent project/HOME/external-target snapshot equality around every comparison and normalized only the two temporary roots and nondeterministic `durationMs` (after asserting `type is int and >= 0`). Source/index/tracked docs were not edited; no shared run state was written.

## I3-REVIEW-01 BOM correction — independently reproduced

Freshly built binary `7c562304…e995`, independent fixtures (`/tmp/opencode/verify-i3-03-bom.py`, `/tmp/opencode/verify-i3-03-bom-human.py`) in isolated reference/Engine roots with `schema: spec-driven` config. Compared full JSON (minus `durationMs`/temp root), exit and human stdout/stderr. 8 JSON cases and 3 human cases matched the pinned oracle exactly, including:

- BOM immediately before the first `## Requirements`, non-keyword body, `## Purpose` after: structural `ERROR file` line 2 outside-Requirements **plus** `WARNING requirements[0]` `Requirement "Save" should contain SHALL or MUST (RFC 2119 best practice for English specs)`; exit 1.
- BOM immediately before the first `## Requirements`, no body: structural `ERROR file` line 2 **plus** `ERROR requirements[0]` `Requirement "Save" must contain SHALL or MUST`; exit 1.
- No-BOM controls for both shapes: only the body issue, no structural error (confirms the structural path is not over-stripped).
- Scenario-step recovery with BOM: keyword present, missing `THEN` yields `WARNING requirements[0].scenarios` `… is missing a THEN step …`; valid body yields no body issue.
- BOM before a title (Requirements later) and BOM+CRLF also matched.

Human form matched byte-for-byte, including `✗`/`⚠` ordering and the pinned next steps.

Pre-fix failure mechanism confirmed by source inspection only (source not reverted): `src/validation_core.rs:61-65` strips one leading U+FEFF before the canonical requirements-block scan, mirroring upstream `normalizeLineEndings` (`requirement-blocks.ts:217`). Without that strip the anchored canonical `reqsec` (`^##…`) cannot match `\uFEFF## Requirements` (verified independently: BOM line does not match, plain line does), so canonical blocks stay empty and body/scenario rules are skipped. `src/validation_schema.rs:97` deliberately does not strip, matching upstream `findMainSpecStructureIssues` (`spec-structure.ts` uses only `content.replace(/\r\n?/g,'\n')`), which keeps the outside-Requirements finding at line 2. `structural_issues(input)` is called at `validation_core.rs:27` before `norm` is computed, so the strip cannot leak into structure; the shared `spec_parser` strips BOM like upstream `MarkdownParser.normalizeContent`, which is why the parsed requirement still exists. Exactly one BOM strip exists in `validation_core.rs`; the structural path has none.

## Criterion-to-evidence coverage

- **I3-001 complete validation — PASS with limits.** 180 differential comparisons (45 corpus cases × normal/strict × human/JSON) on a real binary, plus the 430-case generated fuzz matrix in the unit suite and the independent BOM/scenario probes. Exercised schema, structure, placeholder, body and scenario branches match. Limit: finite corpus; complete source-branch equivalence remains unestablished, so this does not prove full parity.
- **I3-002 strict — PASS.** Differential compares both modes for every case; independent warning-only fixture gave `valid:true`/exit 0 normal with warnings preserved and `valid:false`/exit 1 strict with identical findings, matching the oracle.
- **I3-003 unsupported — PASS for tested forms.** Nine independent probes (duplicate `--json`/`--strict`/`--type`, missing `ID`, missing `--type`, `--type change`, `--report findings`, `--all`, smuggled `--root`) all returned exit 2, empty stdout, `unsupported compatibility command or syntax` on stderr. Limit: exhaustive unsupported permutations and upstream-divergence byte comparisons are not proven.
- **I3-004 no effects/coexistence — PASS with limits.** Harness asserted no persistent fixture/HOME/external-target changes per comparison; source inspection shows no subprocess, network or write in the validate path (`std::process` only `id()`; no network crates). I1/I2 tests and collection/plugin checks pass. Limit: no proof against transient writes or hostile races.
- **I3-005 root/config/path — PASS for exercised cases.** Implicit root, lexical `..` name, mixed-depth refusal, EISDIR, invalid UTF-8 and discovery controls matched; `test/compat.rs` covers conservative config/store refusal and mode-000 preflight. Limits: Linux/Node 26 only; exhaustive permission variants and both-discovery-failure timing remain unverified.
- **I3-006 validator final-read boundary — PASS for exercised cases.** Composed external-directory + back-link `spec.md` validates successfully while I2 `show` rejects it; unrelated external spec-file link aborts discovery. Limit: other outside-target and permission variants unexercised.

## Limits

Linux/Node 26 only; finite corpus not equivalence proof; no Windows/macOS/Node 24, exhaustive permission, concurrent-discovery, transient-write or hostile-race evidence; full OpenSpec/Engine parity remains pending beyond I3. Source/binary hashes do not authenticate build provenance. This receipt is not developer acceptance.

## PDSA

Planned checks from the accepted criteria, the recorded `I3-REVIEW-01`, and lessons LL-009–011; executed the full command set with a fresh isolated target and an independently authored BOM/no-BOM/scenario matrix against the pinned oracle; studied actual outputs and the upstream/Rust normalization call-sites. No unexpected failure, so no correction attempt was needed. No new lesson identified; LL-010 (per-call-site source-language normalization parity) already covers the BOM boundary. Configured model/effort and token usage were not independently observed and remain unknown.
