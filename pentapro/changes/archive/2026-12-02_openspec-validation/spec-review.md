# Preliminary I3 specification review

- Run: `engine-openspec-validate`; invocation: `spec-i3-01`.
- Input/current fingerprint: `4199bebb9433f34c6234103f5d4d2cac0d1058c472474079b8998edd2fa2aced`; HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`; inspected run record v3, CONTRACT.
- Verdict: **BLOCK for implementation readiness; coherent preliminary specification with two bounded corrections.** No I3 implementation acceptance or publication authority is inferred.
- Scope: six change dimensions, saved research/oracle evidence and relevant pinned upstream source. Three unrelated numbered documents were excluded and left untouched. Only mandatory prompt capture and this requested temporary report were written.

## SPEC-I3-01 — Close the declared early-discovery error contract

Severity: blocking readiness gap. PRODUCT `product.md:15,23,35,54` and PROOF `proof.md:24,30` explicitly leave changes/spec discovery failures and their channels Pending before implementation; PROCESS `process.md:3.1/3.2` also keeps recovery incomplete. Yet supported typed validation always performs both discovery operations before validating the ID or reading its target. An implementer cannot choose whether an inaccessible changes directory, malformed directory or unrelated unsafe spec-file link yields a `validate_error` command status, a file issue, a conservative preflight refusal, or an empty discovery result.

Pinned source establishes a useful bounded recovery path:

- `src/commands/validate.ts:197–200,241–245`: `getAvailableChanges(root.path, root.changesDir)` and `getSpecIds(root.path)` run through `Promise.all` before `validateByType` checks each name segment.
- `src/commands/workflow/shared.ts:155–170`: change discovery swallows **only ENOENT**, returning `[]`; other errors propagate. This differs from `getActiveChangeIds` in item-discovery, whose broader catch must not be ported accidentally.
- `src/utils/spec-discovery.ts:29–68`: spec discovery swallows only ENOENT, skips dangling final links, and propagates other I/O/containment failures.
- `src/cli/index.ts:42–66,660–664`: propagated ordinary error in JSON becomes one stdout `{ "status": [{ "severity":"error", "code":"validate_error", "message":MESSAGE }] }` document, exit 1; human mode goes through `ora().fail("Error: ...")` on stderr, with a fix only if the diagnostic supplies one. It is not an `items` report. Diagnostic-bearing errors use their own code through `asStatus`.

Correction owner: main/spec author. Add a small explicit decision table covering missing changes, inaccessible/malformed changes, unrelated external spec-file link, and selected missing/dangling/unreadable file; state which conditions are intentionally intercepted by the inherited I2 preflight and which reach discovery. Complete exact Linux JSON/human envelope/channel/exit/message fixtures for reachable discovery failures. A mode-0111 directory is a useful candidate for successful metadata preflight followed by denied enumeration; do not pretend a mode-000 refusal tests that branch. Record errors separately from unsupported-config/syntax divergences. Then remove or clearly close those readiness-Pending clauses and rereview the affected path. No new user decision or broad root/store implementation is required.

## SPEC-I3-02 — Correct the architecture's final-read authority reference

Severity: blocking contradiction, small documentation fix. `project.md:5` correctly requires I3's direct selected-file semantics and warns not to reuse I2 show's rejection, and PRODUCT I3-006 documents a composed link that I3 validate accepts while I2 show rejects. However `project.md:9` ends its failure-path contract with “external files may be read only under I2's explicit trust-boundary semantics.” An implementer following that sentence would retain the I2 guard and reject the very I3-006 compatibility case.

Correction: replace that clause with the validator-specific I3-005/I3-006 boundary and discovery-before-final-read precedence. Keep the explicit outside-read risk and no-write guarantee; do not weaken I2's existing show behavior. The pinned direct path (`validateByType → Validator.validateSpec → readFileSync`) and saved composed-link oracle already establish the distinction, so no broad additional research is needed.

## Nonblocking proof/implementation follow-ups

1. The main-spec source pipeline is substantially and correctly recovered: schema errors first; structure then placeholder/brief-purpose; requirement length/scenario warnings; canonical requirement body keyword and scenario-step guidance; strict warning invalidation. Source inspection matched `SpecSchema`, `RequirementSchema`, `ScenarioSchema`, `applySpecRules`, `convertZodErrors`, `createReport`, `enrichTopLevelError`, shared requirement readers and placeholder logic. The 45+20 probes remain examples, not exhaustive coverage.
2. Before delegation, a compact rule/branch→fixture table would make the existing PROOF acceptance target executable: pair each placeholder case, structural source line, UTF-16/regex boundary and scenario/helper branch to an upstream test/source locator and a planned differential fixture ID. Tests need not already be passing Engine comparisons before code exists; all mandatory branches still need actual acceptance evidence before a valid result can ship. Do not create a generic “unsupported Markdown” escape hatch.
3. The “any ordering” command grammar is explicit and duplicate flags are an intentional exit-2 divergence. Generate permutations in the eventual parser tests rather than requiring hand-authored prose for every permutation. Missing required/type/unknown forms already have a declared refusal policy.
4. JSON/human report structure, issue array order, warning-only stdout+stderr, strict behavior and the measured-duration normalization are coherent. Ensure later comparisons assert missing optional `line`/`column` fields rather than filling nulls, and preserve JavaScript UTF-16 and regex semantics from LL-010.
5. The oracle identity limitations are accurately stated. Final differential acceptance must retain I2's exact SHA/clean-source/measured Node+dist identity, two equivalent independent fixtures/HOMEs/external targets and mutation controls, as required by LL-011. Hashes do not authenticate build provenance. Linux-only evidence does not cover Node24/other OSes or adversarial path replacement.

## Checks and limits

Performed source/document inspection and recaptured project snapshot with `run_state.py snapshot`; it matched the assigned fingerprint. No OpenSpec/Engine command probes or product tests were executed in this review; saved oracle results were read as inherited evidence. No source, index, shared run/events or lessons were edited. Structural validation reported by the author is not presented as my execution.

PDSA: planned a read-only handoff/readiness review, followed supported single-spec behavior across command/schema/helper/report boundaries, studied the explicit Pending early-error path and a contradictory architecture sentence, and returned bounded corrections to their owner. Required independent implementation verification remains future work. **No new lesson identified.** Requested role profile was factory_spec; independently observed runtime/effort/usage are unknown.
