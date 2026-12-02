# I3 focused specification rereview

- Run: `engine-openspec-validate`; invocation: `spec-i3-02`.
- Inspected record: version 4, CONTRACT.
- Input and recaptured fingerprint: `fc9cbafbbfc0eb5934f397d2d05d6d621ba2e31a3657777173fcedd26f6b1fc3`; HEAD `3ab2841c70a00f118a85ce4daefa3a21c9e42b6e`.
- Verdict: **PASS for bounded I3 implementation.** The two blocking findings from `spec-i3-01` are resolved. This is specification readiness, not product verification, complete OpenSpec parity, result acceptance or publication permission.

## Resolved findings

**SPEC-I3-01 — Discovery/error contract:** PRODUCT lines 56–73 now define the adapter syntax/preflight/root/config/discovery/ID/read order and a concrete decision table. Missing discovery paths return empty only on ENOENT; malformed per-change metadata does not affect immediate directory discovery; unrelated unsafe spec-file links fail the whole typed command; post-preflight enumeration EACCES has the command-level `validate_error` envelope and matching human diagnostic; missing/dangling/unreadable selected files become item-level errors only when no earlier failure intervenes. The I2 preflight's mode-000, non-directory and symlink root refusals remain explicit exit-2 divergences rather than false upstream parity. Concurrent `Promise.all` failures no longer claim a fixed change-before-spec ordering.

The source distinction remains correct: `getAvailableChanges` in `src/commands/workflow/shared.ts:155–171` catches only ENOENT, unlike broader `getActiveChangeIds`; `discoverSpecFiles` propagates non-ENOENT scan/containment errors; `src/cli/index.ts:42–66,660–664` renders propagated `validate_error` failures separately from item reports. The saved 27-call discovery report and outcomes provide actual Linux/Node26 examples for individual cases, syntax and preflight divergences. Mode-0111 and simultaneous-error controls remain mandatory implementation/acceptance evidence, not claimed executed evidence.

**SPEC-I3-02 — Final-read authority:** PROJECT line 9 now refers to validator-specific I3-005/I3-006, applies I2 only to preflight/discovery and preserves I2 show's separate final-file guard. It is consistent with PRODUCT's explicit outside-project read boundary and the recorded composed-link observation. No contradictory requirement to reuse I2 show's final-read containment remains.

## Readiness and remaining work

The scoped command, strict/non-strict validity, ordered schema/structure/placeholder/requirement/scenario rules, UTF-16/regex compatibility obligations, JSON/human report contract, unsupported grammar and read-only journey are sufficiently specified for an implementer to proceed. Exact pinned finite source helpers remain normative. All rules still require actual Engine-versus-oracle evidence; a partially ported validator must not return false success or hide missing semantics behind a generic unsupported-Markdown class.

PROOF now distinguishes before-code review of the populated decision table from the remaining implementation/acceptance fixture matrix. The declared grammar permits single-occurrence option permutations; generate those tests rather than treating every unexecuted permutation as a new discovery blocker. Platform, Node24, full permissions, transient effects, hostile path replacement and full OpenSpec parity remain unverified and outside this readiness verdict. Keep I2 native/reader regression checks, oracle SHA/clean-source/measured build identities, independent fixture roots/HOMEs/external targets and wrong-reference controls.

Two nonblocking historical wording issues should be cleaned up during ordinary reconciliation, without changing the accepted behavior:

- PRODUCT lines 35/37 retain generic “Pending oracle fixtures” / “before readiness” sentences after the new detailed table; clarify that unexecuted branches/permutations are acceptance checks, while the specified early behavior is recovered.
- `oracle-discovery-report.md` under “Root/config evidence from prior direct probes” says “I3's adopted explicit stricter refusal” for the composed link. This is a stale research recommendation, inconsistent with the authoritative PRODUCT I3-006 adoption of validator direct-read semantics. Label that sentence historical/superseded or point to I3-006. The observed show/validate outputs themselves remain accurately preserved, and the normative contract is unambiguous.

## Evidence and PDSA

Read corrected PRODUCT/PROJECT/PROOF/PROCESS, the prior review, saved discovery report and relevant source path/catch rules from the first review; recaptured the source fingerprint and confirmed it matches the supplied record. No product tests, oracle probes or collection validators were rerun in this focused rereview; prior observations are inherited evidence, not a new execution. No repository edits except mandatory prompt capture; only this requested /tmp report was created. Three unrelated numbered documents were excluded.

PDSA: planned focused rereview of two findings; checked the corrected paths across behavior, architecture and proof; found both corrected with bounded acceptance work retained; returned readiness and two nonblocking stale-wording notes. **No new lesson identified.** Configured role is factory_spec; independently observed runtime/effort/usage remain unknown.
