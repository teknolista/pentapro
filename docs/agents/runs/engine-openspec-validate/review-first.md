# Independent I3 implementation review — review-i3-02

- Run: engine-openspec-validate; invocation: review-i3-02.
- Verdict: **Changes requested** for one reproduced P2 compatibility defect.
- Reviewed HEAD: 3ab2841c70a00f118a85ce4daefa3a21c9e42b6e; working-tree fingerprint independently rechecked at completion: `60815fa25248b3590dc42d85f479e7445cfc172efcb41a4f02a7f0b67b242530`.
- Scope: current uncommitted and untracked I3 Rust validator, CLI adapter and argument handling, modified parser visibility, dependencies, tests/fixtures/differential runner, README and governing PRODUCT/PROOF. Three unrelated numbered documents were excluded and preserved. No source/index/run edits; only mandatory local prompt capture and requested /tmp evidence.

## I3-REVIEW-01 — P2: recover BOM-prefixed Requirements blocks before body rules

Location: `src/validation_core.rs:58` (normalization before block extraction; related start lookup lines 61–65).

The pinned `extractRequirementsSection` removes a leading U+FEFF before finding `## Requirements` (`src/core/parsers/requirement-blocks.ts:217–220`). Rust normalizes CR/LF here but leaves the BOM. When the document opens with BOM + `## Requirements` and places `## Purpose` later, the shared Markdown parser finds the requirement and purpose correctly, but this second block scan finds no requirements section, so all canonical body-keyword/scenario-step findings are omitted.

Minimal real-CLI fixture (a literal U+FEFF precedes the first `#`):

```text
<U+FEFF>## Requirements
### Requirement: Save
No normative keyword.
#### Scenario: Save
- **WHEN** a record is submitted
- **THEN** it is saved

## Purpose
This capability provides a realistic and sufficiently detailed user-facing purpose.
```

`validate alpha --type spec --json --strict` against fresh Engine binary emits only the structural outside-Requirements error. Pinned OpenSpec emits that same error **plus** the body warning at `requirements[0]`: `Requirement "Save" should contain SHALL or MUST (RFC 2119 best practice for English specs)`.

A second fixture with no requirement body similarly loses the required `ERROR` at `requirements[0]`: `Requirement "Save" must contain SHALL or MUST`. Exit remains 1 because the structural error exists in both programs; the issue array and required remediation contract are still observably incorrect. PRODUCT I3-001 and behavior steps 8–9 require exact full helper semantics, including BOM and ordered findings, so this is not an allowed refusal/divergence.

Correction: strip only the leading BOM in this requirements-block recovery path as pinned `normalizeLineEndings` does. Do not blindly strip it from structural_issues, whose upstream function intentionally has different normalization and still produces the structural finding. Add paired real-binary differential regressions for missing keyword and absent body; preserve no-BOM controls and scenario-step recovery.

Evidence: `/tmp/i3-review-resume-probe.py`, `/tmp/i3-review-resume-results.json`. The fresh `/tmp/i3-review-resume-target/debug/pentapro` was built directly from the reviewed checkout with `CARGO_TARGET_DIR=/tmp/i3-review-resume-target cargo build --locked --offline`; it was compared against Node 26.10.0 and OpenSpec SHA `f1cd852f4edce22b8df9548a4df889172ca8ff25` in synthetic project/HOME. Twenty-seven focused cases ran; two mismatched, both described above. Comparison parsed JSON and removed only durationMs; stdout/stderr/status retained. The same project was intentionally read by both processes for this narrow repro, not represented as the contract's full isolated differential harness.

## Coverage and limits

Read and traced schema issue ordering, structure, purpose placeholder detection/location, canonical body extraction, scenario-step regexes, strict validity, CLI JSON/human rendering, direct file-read errors, discovery and conservative preflight. Compared actual pinned source helpers and schemas. The remaining 25 focused probes for normal control, whitespace/line separators in requirement/scenario/placeholder/fence positions matched; this does not prove complete parser equivalence. The verifier owns fresh full-suite and contract-matrix execution; I did not repeat its full differential corpus or claim all branches covered. Linux/Node26 only; no hosted CI, Windows/macOS, adversarial path replacement or universal read-only proof.

PDSA: planned source-to-contract tracing; built a fresh binary and challenged lexical/helper normalization boundaries; studied the two actual issue-array mismatches and checked the upstream helper that disproves equivalence; routed the fix without changing product source. Relevant LL-010 was applied directly and exposed a missed source-language normalization boundary. No new lesson identified beyond that existing lesson. Configured role/model information is not independently observed runtime attribution; tokens/cost/usage remain unknown.
