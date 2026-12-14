# I13 implementation evidence

Snapshot: source `d28b4ed48f9e5023b3787248b1f5ff9710fbe0a44b7fea663fe4e7a13c7a4a2b`,
change `fe57302b3f8eff3e60816dddbb29027bdd9fd8334974145a0465ac324eaa1b34`,
all `ca8c189a8075c97eda47f7d818b988da74bfc333dca56df954460a7ea86546e4`,
HEAD `fb50024a1e50b4175b1cce97041696f766cf276c`. Linux host, Rust 1.100.1.

## Local gates actually run

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --locked` | pass |
| `cargo check --locked --target x86_64-pc-windows-msvc` | pass |
| `cargo clippy --locked --target x86_64-pc-windows-msvc` | pass |
| `cargo test --locked` | pass: 23 binaries, 698 tests, 0 failed (including 16 `test/i13.rs` tests and 5 parity tests) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | pass (5 tests) |
| `bash scripts/verify.sh` | pass |
| `python3 -m unittest scripts.tests.test_capability_matrix` | pass (7 tests) |
| `python3 -m unittest scripts.tests.test_parity_merge` | pass (4 tests) |
| `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-upstream --out /tmp/opencode/assets-230b` | deterministic: `diff -rq` against committed assets is empty |
| `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-upstream --check` | pass (byte-identical) |
| `node test/fixtures/generate-i3-fuzz.mjs /tmp/opencode/openspec-upstream /tmp/opencode/fuzz-230.json` | byte-identical to `test/fixtures/i3-validator-fuzz.json` |

## Recorded build identity

- OpenSpec 2.3.0, commit `1cd87c4e811dbfe6f3bd380fe111aafa2fee017e`.
- Dist tree SHA-256 `2fd91988436f5db278dbb01ce264df3971de1b65c36a1b11971e225b0b99c890`.
- Node `v26.15.0`, node binary SHA-256
  `8d6c23efd53826dd23137d83c44b504c0909357067947bfc3245513ad42027c6`.
- `registry-source.json` and `asset-source.json` record the same build.

## Acceptance simulation

Two forms were executed:

1. Reversible in-place simulation: merged 290 base rows + 73 overlay rows into 363
   rows, updated the base upstream to 2.3.0/commit/registry hash, removed the
   overlay, ran strict parity and `scripts/verify.sh`, regenerated both
   capability artifacts, then restored the base and overlay byte-for-byte
   (before/after SHA-256 equal).
2. Temporary copy (`/tmp/opencode/i13-accept-copy`, no `target`/`.git`), with a
   fresh local commit: same merge/removal, capability regeneration, and
   `scripts/verify.sh` exit 0. The merged ledger reports 2.3.0 and 363 rows.

## Verifier round 1 corrections

`i13-verify-01` returned FAIL with two evidence/inventory blockers while every
executable gate passed. Corrections applied:

- B1: added `scripts/engine/generate_completion_registry.mjs` to
  `docs/script-inventory-manifest.json`, extended
  `scripts/check_script_inventory.py` to scan `scripts/engine/*.mjs`, and added a
  negative-control test. `verify.sh` now reports 66 in-scope files.
- B2: added committed tests for the named matrix cases: context 50 KiB
  boundary/over-limit/non-string and trimmed-vs-untrimmed text; rules matching,
  empty/non-matching, cross-schema union and mixed/wrong shape; reference
  invalid remote/empty ID, zero-spec entry, truncation and no-reference/self
  messages; lifecycle null collections, digit-leading IDs, aliases, alias bomb,
  extra invalid cases and a process-PATH sentinel; create missing-root/text;
  apply/archive absent-field and no-write shapes; resolved-root/store config
  precedence.
- N1: the parity baseline is discovered through the active/archived contract
  directory instead of a hardcoded active path.
- N2/N5: roadmap and matrix traceability were updated.

`i13-verify-02` then returned FAIL on one remaining test-only evidence blocker:
the lifecycle human text, artifact `<project_context>` envelope/order and
special characters, apply/create text literals, default titles, two-action
order, bare/empty custom hooks and duplicate-action YAML were correct but not
asserted in committed tests. Added
`i13_text_envelopes_and_operation_literals` and extended the lifecycle tests
for those cases.

`i13-verify-03` returned FAIL on two remaining test-only evidence findings:
lifecycle human footer/no-lifecycle/empty-hook messages and untriggered-action
omission; and apply/archive/create text content (verbatim context, sanitized
guidance including a control character, archive fields). Added those assertions.

`i13-verify-04` returned FAIL on one remaining operation-specific evidence gap:
archive lifecycle had context/guidance assertions but no `change.archive.*`
trigger, positive `### Lifecycle Actions` assertion or archive
`lifecycleError` case. Added `i13_archive_lifecycle_and_error` (sanitized
title/description, raw instructions, JSON/text lifecycle, invalid-config error)
and the compat help/apply third-context-line assertions.

`i13-verify-05` returned **PASS WITH NOTES**, no blocking findings. A final
focused round follows the `lifecycle --help` parent-help fix and the added
archive JSON `mode`/`description`/`handling` plus invalid-lifecycle
context/guidance-preservation assertions.

`i13-verify-06` returned **PASS WITH NOTES**, no blocking findings. Its one
non-blocking note (the invalid-lifecycle archive fixture did not yet assert
preserved `context`/`operationGuidance`) was corrected by adding those JSON and
text assertions. The full local gate set was rerun after that test-only change.

## Review round 1 corrections

`i13-review-01` returned FAIL with five blocking findings. Corrections applied:

- Reference truncation evidence: `context` now has an explicit locked test that a
  truncated resolved entry keeps `path` but has no `fetch` and is excluded from
  `--code-workspace` (upstream `isAvailableMember`); `project.md` states this.
- Reference-safety evidence now names the real tests and asserts apply Markdown
  and context human hostile rendering, including an invalid declared hostile ID.
- Parity family validation derives the family from matrix/requirement and
  requires owner agreement; a wrong-family row unit control fails.
- The 79-surface baseline is frozen by count and canonical SHA-256, with the
  strict equality check; adding a new surface + baseline row fails.
- Flow-style root lifecycle mappings are read from the parsed mapping; tests
  cover `lifecycle actions` and `validate --all`.
- Non-string lifecycle/action/trigger keys are rejected with issues.
- `validate --changes/--specs` ignores duplicate-lifecycle parse errors because
  the config pre-check parses the forgiving text; `validate --all` reports them.
- `context --code-workspace ../outside` is lexically normalized and refused;
  symlinked-parent escape is also checked.

`i13-verify-07` closed the five headline review blockers but found one residual:
the five lifecycle surfaces were only asserted covered, not `implemented-pass`.
Added an exact disposition assertion plus a negative control, frozen the 43
matrix-row/15-requirement counts, rejected non-string lifecycle keys with a
committed assertion, strengthened `--code-workspace` against an existing
symlinked ancestor for a not-yet-created child, and added exact-one
apply/context section assertions.

`i13-verify-08` returned **PASS WITH NOTES**, no blocking findings; the
round-7 lifecycle-disposition residual is closed with a committed negative
control. Final counts are 698 tests total, 16 `test/i13.rs` and 5 parity tests.

`i13-review-02` found one remaining B5 residual: pointer-only and forgiving
config paths were still line-oriented, so flow-style/broken-alias lifecycle
entries and flow-style duplicate top-level keys were misclassified. Replaced
the line-only detection with a top-level scanner that handles block and flow
roots, quoted keys, indentation and duplicate counts; `read_config`,
`read_store_pointer`, `read_config_parse_error` and the pointer-only check now
use the same forgiving text. Added flow/broken-alias/pointer/duplicate tests.
Also fixed a dangling-symlink `--code-workspace` target check.

`i13-verify-09` found two residuals in that fix: escaped YAML keys
(`"\x6cifecycle"`) and `---`-prefixed flow roots bypassed the scanner, and the
evidence claimed pointer/flow tests that had not actually landed. The scanner
now YAML-decodes quoted keys and skips document markers; committed tests cover
pointer-only flow, document-start, escaped-key, broken-alias and block forms,
plus flow duplicate isolation on a regular root. Evidence wording now matches
the actual test bodies.

`i13-verify-10` found one residual: BOM-prefixed, `%YAML`-directive and
explicit-key lifecycle spellings bypassed the scanner. The scanner now
normalizes BOM/directives and recognizes explicit keys; committed tests cover
pointer-only and regular-root BOM, `%YAML`+`---`, block/flow escaped keys and
explicit keys.

`i13-verify-11` found anchored/tagged/explicit keys and flow comments still
bypassed the hand scanner. Replaced detection with a parsed-AST-first model:
valid documents use the parser's mapping keys (all YAML spellings), and only
unparseable/duplicate documents fall back to the normalized scanner for
lifecycle/duplicate reporting. Added anchored/tagged/explicit/flow-comment
pointer and regular-root tests.

`i13-verify-12` found tagged lifecycle key nodes (`!<tag:yaml.org,2002:str>
lifecycle`) were invisible to `yaml::get`. Added tag-aware scalar key lookup,
semantic duplicate counting across tagged/plain keys, and pointer/regular-root
tests for verbatim/local tags and mixed duplicates.

`i13-verify-13` found tagged mapping roots/values (`!<tag:yaml.org,2002:map>`,
local tags) were invisible because `as_mapping()` ignored `Tagged` wrappers.
Added tag-unwrapping `mapping_node`/`sequence_node`, semantic key comparison
throughout config/lifecycle parsing, and tagged-root/value plus mixed-duplicate
pointer/regular-root tests.

`i13-verify-14` found the duplicate-count helper still called `as_mapping()`
directly on a tagged root. Switched the count and forgiving pointer fallback to
`yaml::mapping_node`, added tagged-root mixed-duplicate pointer/regular tests,
and aligned the schema-root accessor.

`i13-verify-15` returned **PASS WITH NOTES**, no blocking findings. The
tagged-root duplicate count is fixed; all prior YAML spelling classes and the
temporary-copy acceptance transition pass. Non-blocking notes remain for
native Windows execution, oracle re-derivation, and one shared-helper test
breadth assertion (the helper itself is probed on both entry points).

`i13-review-03` found two residual blockers: the scanner fallback did not skip
node properties before a tagged/anchored flow root, and tag-aware key equality
had no recursive duplicate scan for nested lifecycle keys. The fallback now
skips tags/anchors before flow roots, and recursive semantic duplicate
collection rejects tagged/plain duplicate actions, fields and trigger keys.
Tests cover tagged/anchored flow duplicates and nested tagged duplicates.

`i13-verify-16` and `i13-review-03` isolated two bounded limitation candidates.
The developer authorized one final correction batch: `block_base_indent` now
ignores document markers/properties and `forgiving_config_text` dedents
marker-line block roots; committed tests cover tagged/anchored marker-line
block roots, flow duplicates and nested tagged duplicate messages. Verifier round 17 then returned **PASS WITH NOTES**, no blocking
functional/security defect. The only remaining notes are the exotic
`---\n!local` standalone-property spelling and regular-root test breadth; both
are recorded under the developer's bounded-stop decision. An unrelated
untracked `docs/pentapro-software-factory-improvements.md` appeared during the
final verification; it was preserved untouched and is not part of I13.

The I13 result was accepted on 2026-12-14, consolidated, archived and shipped in
`f30a4e525628b25af2739d3f45e8dd25e95f0c3e` (`origin/main`). Hosted CI is running
on that revision; native Windows runtime and the full differential harness
remain unavailable.

Final local gate set: `cargo test --locked` (including 16 I13 tests and 5 parity
tests), strict parity, the capability/merge/inventory tests, Linux and
Windows-target clippy/check, and `scripts/verify.sh` all pass.

## Not run / limits

- `test/differential.py` full comparison was not run: it is a manual harness and
  requires a clean recorded oracle checkout. The preflight unit tests and the
  fixture/fuzz provenance checks ran; the harness remains recorded as manual.
- Windows-target checks are compile/clippy checks, not native Windows execution.
- No network, tag, release, deployment, merge or publication was performed by
  the Engine. The Oracle clone and Node build were build-time evidence tooling.
