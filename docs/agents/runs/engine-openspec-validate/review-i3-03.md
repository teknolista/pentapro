# Review — I3 defect fix (I3-REVIEW-01 BOM)

- Run: `engine-openspec-validate`
- Invocation: `review-i3-04` (attempt 4); receipt path `review-i3-03.md` per dispatch instruction
- Role: `factory_reviewer`
- Record version: 10
- Input fingerprint: `5b235bcb572c56ef3d54cb8a356194ee5e566c5e52fded033b551ab1915fe556`
- HEAD: `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`
- Author: openrouter/particle-ai/particle-1:free (agent factory_reviewer, host opencode/linux)
- Date: 2026-11-29

## Verdict

**No blocking findings** for the bounded I3-REVIEW-01 scope.

The applied correction strips exactly one leading U+FEFF before the canonical
requirements-block scan only; structural findings keep their original
normalization and line numbers. Built Engine output is byte-identical to the
pinned oracle for both BOM corpus fixtures, both no-BOM controls, the
synthesized BOM-stripped twins, and additional BOM/CRLF/CR boundary variants.

## Findings

None blocking. Non-blocking observations:

1. **INFO — receipt filename mismatch.** Dispatch assigns invocation
   `review-i3-04` to path `review-i3-03.md`; the run directory has no
   `review-i3-04.md`. Recorded here for orchestrator bookkeeping only.
2. **INFO — implementation.md predates the correction.**
   `docs/agents/runs/engine-openspec-validate/implementation.md` records
   invocation `implement-i3-02` (43 fixtures, candidate fingerprint
   `60815fa2…`) and does not mention the BOM fix. The correction is documented
   in `process.md` §3.3 and line 14 and in `proof.md`; no doc claims developer
   acceptance. Coverage only: the run's per-invocation implementation record is
   stale relative to the 45-case corpus.

## Fix inspection (task 3)

- `src/validation_core.rs:58-65`: `input.strip_prefix('\u{feff}').unwrap_or(input)`
  removes **at most one** leading BOM, then performs `\r\n→\n`, `\r→\n`.
  Matches pin `src/core/parsers/requirement-blocks.ts:217-221`
  (`content.replace(/^﻿/,'').replace(/\r\n?/g,'\n')`, anchored, non-global).
- No double stripping: the two consumers (`spec_parser::parse` at
  `src/spec_parser.rs:143` and the canonical scan here) each strip one BOM from
  the same original `input`; they are not composed. Two-BOM input drops only one
  in both Engine and oracle (verified live, `bom2_lf`).
- `src/validation_schema.rs:97` structural normalization is unchanged (no BOM
  strip), so the structural finding still reports the original line 2; verified
  against the oracle.
- No CRLF interaction bug: BOM+CRLF and BOM+CR match exactly.

## Commands and results

Build (task 2):

```
CARGO_TARGET_DIR=/tmp/opencode/review-i3-04-target cargo build --locked --offline
→ Finished dev profile, exit 0
CARGO_TARGET_DIR=/tmp/opencode/review-i3-04-target cargo test --locked --offline matrix
→ test result: ok. 2 passed; 0 failed (oracle_issue_matrix, upstream_generated_matrix)
```

Oracle/Engine differential over corpus + synthesized controls
(`/tmp/opencode/review_i3_04_check.py`, `--json` × {strict, non-strict},
`--type spec`, fresh HOME/XDG, exact returncode/stdout/stderr with only
`durationMs` popped after int/>=0 check):

```
OK bom_first_requirements_with_body       exit=1 issues=2 (both JSON modes)
OK bom_first_requirements_no_body         exit=1 issues=2
OK requirement_no_body                    exit=1 issues=1
OK valid                                  exit=0 issues=0
OK bom_first_requirements_with_body_stripped (no BOM) exit=0/1 issues=1
OK bom_first_requirements_no_body_stripped (no BOM)   exit=1   issues=1
FIXTURE-MATCHES-ORACLE for all four corpus cases (default + strict)
FAILURES 0
```

Boundary matrix (`/tmp/opencode/boundary.py`), Engine vs oracle identical in
both modes: `bom1_lf`, `bom2_lf`, `bom1_crlf`, `bom1_cr`, `bom_mid`,
`bom_only`, `bom_purpose_first`. `FAILS 0`.

Fixture provenance (task 4, `/tmp/opencode/obscheck.py`): recorded
`observations` reproduce live oracle byte-for-byte (exit, stderr, JSON minus
`durationMs`, trailing newline) for `bom_first_requirements_*`, `bom`, `crlf`.
Identity hashes match the fixture metadata exactly:
`cli_sha256 ca136f0e…797c6`, `node_sha256 ab9c8eec…1da`,
`source_sha f1cd852f4edce22b8df9548a4df889172ca8ff25` (pin), Node v26.10.0.
Harness `test/differential.py:263-282` compares full `(returncode, stdout,
stderr)` tuples for equality, normalizing only the temp root prefix and the
single `durationMs` after type/range assertions — exact, not weakened.
`src/validation_core.rs:198-211` asserts `actual == expected` issue arrays.

Change docs (task 5): `change.md` status "Implemented candidate … independent
verification and review are pending, and developer result acceptance has not
been granted"; `process.md` line 14 and `proof.md` §"Current candidate
self-check evidence" label results as self-checks with the criterion matrix
Pending. No acceptance claim found.

## Gaps / limits

- Linux + Node 26 only; single-engine manual differential, not the full suite
  (verifier-owned). Observation provenance is byte-identity, not rebuild proof.
- No source, tracked docs (other than this receipt), index, `run.json` or
  `events.jsonl` were modified; `git diff --check` clean, index empty.

## PDSA

Planned the bounded checks from the dispatch, wrote the receipt skeleton first,
built once, compared four corpus cases plus controls and boundary variants
against the pinned oracle, then inspected the fix and docs. Observed no
divergence and no double-strip or line-shift regression. Only unexpected result:
`implementation.md` predates the correction (INFO). No correction needed. No new
lesson identified beyond existing LL-009–LL-011 patterns.
