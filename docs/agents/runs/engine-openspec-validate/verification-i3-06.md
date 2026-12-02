# Verification receipt · verify-i3-06

- Invocation: `verify-i3-06` (task `verify-i3-01`, attempt 6, role `factory_verifier`)
- Run: `engine-openspec-validate`, record version 16, state `VERIFY`
- Input snapshot: `df3980e7b5f23b01295d408ae4e508471d096cfe95be73d46b1a31f0dcc7d59c`
- HEAD: `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e` (branch `main`, uncommitted working tree)
- Host: Linux `black` 6.8.0-151-generic x86_64, uid 1000 (nonroot)
- Verdict: **PASS** for the candidate checks in scope. No candidate mismatch or failure was found. Two deliberately mutated controls failed as expected and are reported separately below.

## Identity and artifacts

| Artifact | Identity |
|---|---|
| Engine binary | `/tmp/opencode/verify-i3-06-engine`, SHA-256 `7c562304fa6be13b702e55f273a3e72f86a8a2876e6c3423bf3edd648986e995` |
| Engine build | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-06-target cargo build --locked --offline`, exit 0 |
| Oracle CLI | `/tmp/opencode/openspec-oracle/bin/openspec.js`, SHA-256 `ca136f0e9fd4951dcf93d8ed729ebc97b2d97d3980cd9dc9d42fc80e32e797c6` |
| Oracle commit | `f1cd852f4edce22b8df9548a4df889172ca8ff25` (clean tree at preflight) |
| Oracle dist tree | SHA-256 `a2d0f7501f177a13dde6a819e68f66184ca59dc7581647429977aca19f79909d` |
| Oracle lockfile | SHA-256 `4fa8373507cef62b20fd70006a124152f23886d1084961194f6f30216f3f2c28` |
| Node 26 | `/home/dever/.nvm/versions/node/v26.10.0/bin/node`, `v26.10.0`, SHA-256 `ab9c8eecf9f82d6693cdc3accced17034065c8d96213b0aa76a7e803d20ae1da` |
| Node 24 | `/home/dever/.nvm/versions/node/v24.22.3/bin/node`, `v24.22.3`, SHA-256 `a7ec1b37e6ff9d187e4198c5b6df9a4eb1c74dd31804fb3bac55cc4ceca1ac01` |

The harness prints that its hashes bind tested bytes but do not authenticate the oracle build provenance. The Engine hash binds the binary built from the current working tree in this invocation; it is not a source-provenance proof.

## Commands and results

| Check | Command | Result |
|---|---|---|
| Build | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-06-target cargo build --locked --offline` | exit 0 |
| Format | `cargo fmt --all --check` | exit 0 |
| Clippy | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-06-target cargo clippy --locked --offline --all-targets -- -D warnings` | exit 0, no warnings |
| Tests | `CARGO_TARGET_DIR=/tmp/opencode/verify-i3-06-target cargo test --locked --offline` | exit 0: 7 unit + 12 CLI + 17 compatibility = **36 passed**, 0 failed |
| Differential Node 26 | `python3 test/differential.py /tmp/opencode/verify-i3-06-engine /tmp/opencode/openspec-oracle/bin/openspec.js /home/dever/.nvm/versions/node/v26.10.0/bin/node` | exit 0; 58 `PASS` records; log `/tmp/opencode/verify-i3-06-diff26.log` |
| Differential Node 24 | same with `.../v24.22.3/bin/node` | exit 0; 58 `PASS` records; log `/tmp/opencode/verify-i3-06-diff24.log` |
| Collection | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | exit 0: 412 Markdown files, 1513 local links/anchors, 26 version checks, **0 issues** |
| Eval cases | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | exit 0: **20** evaluation cases validated |
| Plugin metadata | `PYTHONDONTWRITEBYTECODE=1 python3 scripts/package_plugin.py --check` | exit 0: PentaPRO plugin metadata checked |
| Whitespace | `git diff --check` | exit 0 |

Both differential runs produced identical `PASS` lists after their identity lines (`diff` of the 58-line lists: no differences). The harness preflight re-checked the oracle SHA, clean status, `dist/cli/index.js`, and printed both Node versions.

## Differential counts and reproduced behavior

Per Node version, the harness exercised:

- **180** I3 corpus comparisons: 45 cases × {human, JSON} × {normal, strict}.
- **12** targeted I3 comparisons: 3 implicit-root/lexical-name, 2 composed external-directory/final-file symlink, 2 unrelated external discovered link, 2 EISDIR selected `spec.md`, 3 invalid-UTF-8/option-order cases.
- **4** permission parity pairs: `openspec/specs/alpha/spec.md` mode `0000` and `openspec/specs/alpha` mode `0000`, each in human and JSON.
- **4** documented conservative preflight refusals: `openspec/changes`, `openspec/specs`, `openspec/config.yaml`, `openspec`, each mode `0000`.
- **6** concurrent Engine validations (determinism check).
- Plus the inherited I2 reader controls (43 comparison pairs and the intentional mixed-depth refusal) and persistent-file/link snapshot checks after every comparison.

The candidate Engine matched the pinned oracle on all of the above under both Node versions, including exact stdout/stderr channels, exit status, issue arrays/order/fields, and JSON report shape after removing only `durationMs` following type/range validation.

## Independent probes (not only the provided harness)

### BOM boundary (`## Requirements`)

A separate probe wrote eight fixtures into isolated equivalent project/HOME roots and compared the Engine against the oracle in human and JSON modes: **16 comparisons, 0 mismatches**. Observed Engine results (oracle identical):

| Fixture | Exit | Issues |
|---|---|---|
| BOM + `## Requirements` first line, body with `SHALL` | 1 | `[ERROR file line 2]` only (structural scan does not strip the BOM) |
| BOM + `## Requirements` first line, body without keyword | 1 | `[ERROR file line 2, WARNING requirements[0]]` (block scan recovered the body) |
| No-BOM control, `## Requirements` first line, body with `SHALL` | 0 | `[]` |
| Two leading BOMs + `## Requirements` first line | 1 | `[ERROR file]` “Spec must have a Requirements section…” (only one BOM stripped) |
| BOM + ordinary title, normal sections | 0 | `[]` |
| Two BOMs + ordinary title, normal sections | 0 | `[]` |
| BOM in the middle before `## Requirements` | 1 | `[ERROR file]` missing Requirements (middle BOM not stripped) |
| BOM + CRLF `## Requirements` first line | 1 | `[ERROR file line 2]` |

This directly exercises the corrected single-leading-BOM recovery in `src/validation_core.rs` while confirming `src/validation_schema.rs` structural normalization remains BOM-free (matching `spec-structure.ts`), and that the parser and block scan each strip exactly one leading BOM (matching `markdown-parser.ts` and `requirement-blocks.ts`).

### Corpus and 450-entry matrix

- Structural check: 45 corpus cases; 450 matrix entries; 450 unique IDs; every entry ID is `<case-id>--<transform>` in corpus order; every `input` equals the corresponding transform of the corpus `fixture_utf8` (JavaScript first-occurrence `String.replace` semantics for `meta`, `double_req`, `add_fence`, `sep`; replace-all for the others); each `--unmodified` entry equals its corpus fixture and its corpus default issue array; default and strict corpus issues are identical for all 45 cases. **PASS**.
- Oracle re-derivation: imported the pinned `dist/core/validation/validator.js` and recomputed `validateSpecContent('alpha', input)` for all 45 corpus fixtures and all 450 matrix inputs. **45/45 and 450/450 issue arrays matched the stored expectations; 0 mismatches.**
- Full corpus replay: ran the pinned oracle CLI on all 45 fixtures in default and strict JSON modes and compared exit, stderr, full JSON report (root path normalized to `<PROJECT>`, `durationMs` removed after type/range check) and final-newline flag. **90/90 observations matched; 0 mismatches.**

### Permission matrix

Independent probe with uid 1000 and mode `0000`:

- `openspec/specs/alpha/spec.md` unreadable: oracle and Engine both exit 1 with item `ERROR file` `EACCES: permission denied, open '<ROOT>/project/openspec/specs/alpha/spec.md'`.
- `openspec/specs/alpha` capability directory unreadable: both exit 1 with status `validate_error` `EACCES: permission denied, scandir '<ROOT>/project/openspec/specs/alpha'`.
- `openspec/changes`, `openspec/specs`, `openspec/config.yaml`, `openspec` mode `0000`: oracle exits 1 with `validate_error`/`unreadable_config` status; Engine exits 2 with empty stdout and exactly `unsupported root selection\n` on stderr. This matches the documented conservative refusal, not claimed parity.

### Concurrent read determinism

Six simultaneous Engine `validate alpha --type spec --json` processes on one project: all exit 0, stderr empty, all normalized reports identical to each other and to a sequential oracle report, and the persistent file/link snapshot (2 files) was unchanged.

### Negative controls (intentional, not candidate failures)

- A temporary copy of the source with the BOM strip removed from the block scan was built at `/tmp/opencode/verify-i3-06-prefix-target` (binary SHA-256 `cffd8cb2c0aa97da7b2eacc480cc259e68ece75a3e69b55a968d3c91cb4d71c6`). The BOM probe then produced **2 mismatches out of 16** on `bom_first_req_no_keyword` (missing `WARNING requirements[0]` in both human and JSON).
- The same mutant Engine run through `test/differential.py` failed at the first affected corpus case (`bom_first_requirements_with_body`) with `AssertionError` showing the reference `WARNING requirements[0]` absent from the mutant. This demonstrates the harness and the independent probe detect the defect rather than silently skipping or weakening the check. The repository source was not modified; the mutant lives only under `/tmp/opencode`.

## Run-record state observed

- `run_state.py snapshot` independently returned `df3980e7b5f23b01295d408ae4e508471d096cfe95be73d46b1a31f0dcc7d59c` at `3ab2841c…`, matching the supplied input snapshot.
- `run.json` is record version 16, state `VERIFY`; all three gates are `pending`. The gate `snapshot` fields still name `b242d821c40e2629ab879a7520a096427a70954ccd9ce822b2342ce47edbe2bf`, not the current run snapshot. The orchestrator owns gate binding and must reconcile that when recording this receipt; this receipt is bound to `df3980e7…`.
- `events.jsonl` contains the `verify-i3-06` dispatch for this session (`ses_dd0e9fcc6ffeNiBzC3OiFojKEM`); result recording is the orchestrator’s action.

## Limits

- The corpus is finite: 45 authored cases plus 10 deterministic transforms (450 entries). It is not exhaustive source-branch, helper, option-permutation or locale coverage, and passing it is not a semantic-completeness proof.
- Linux x86_64 only, nonroot uid 1000 only. Windows/macOS, other kernels/filesystems, non-owner/group permission variants and mode-`0111` execute-only `openspec/specs` discovery EACCES were not exercised; only mode-`0000` refusals/parity were.
- Both-discovery-failure timing, transient writes, hostile concurrent replacement, races and post-snapshot filesystem changes are not proven. Snapshots cover persistent files and symlink targets, not directory modes, empty directories or all possible transient effects.
- `durationMs` is intentionally nondeterministic and was normalized after type/range checking; the harness does not compare its value.
- Oracle `dist` provenance and runtime dependency authenticity are not proven by hashes; the harness verifies the pinned commit, clean tracked/untracked tree and expected built file, but a hash binds bytes only. The Engine binary hash likewise does not prove it was built from the tested source.
- `git diff --check` covers tracked diffs only; the new untracked source/fixture files are not covered by that command (they are covered by `cargo fmt`, compilation, Clippy and the tests).
- No developer acceptance, consolidation, archive, commit, push, merge or release is implied by this receipt.

## PDSA

- **Plan:** Build the current source in an isolated target, rerun the pinned differential harness under both supplied Node versions, run the repository gates, and independently probe the BOM boundary, corpus/matrix relationship, permission matrix and concurrency rather than trusting prior receipts.
- **Do:** Executed all commands above; wrote temporary probes under `/tmp/opencode`; left the repository source, tests, fixtures, pillar documents, `run.json`, `events.jsonl`, `HANDOFF.md` and Git index untouched.
- **Study:** Every candidate check passed under both Node versions. Independent oracle re-derivation reproduced all 495 stored issue arrays and all 90 corpus observations. The only failures were the two deliberately mutated negative controls, which failed exactly at the BOM behavior under test.
- **Act:** Report PASS with the record-state and coverage limits above. No source correction was needed or made. Candidate lesson: for BOM-sensitive parser work, pair a structural scan that intentionally does not strip a BOM with a separate normalization test that proves only one leading BOM is stripped; a single “BOM fixture” is insufficient. The negative-control build is the evidence that the check is sensitive.
