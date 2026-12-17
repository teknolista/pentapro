# Specification re-review — `openspec-repo-presets` (I16), invocation `i16-spec-03` (attempt 3)

**Verdict: PASS WITH NOTES** — No blocking findings. B9 and N14–N17 are resolved. Four non-blocking notes remain (NB1–NB4); implementation may proceed after aligning wording/tests.

- B9 resolved: both `withUpdateStep` suffix and distinct lifecycle-conflict suffix/paths are pinned in product/project/matrix/proof; oracle `preset.ts`/`lifecycle.ts` match.
- N14–N17 resolved: two-label path rule, showChanges workspace/equality semantics, target fields/fallback/edge scope/new-repo missing preset/pointer guard/precedence/newly-added validation, editorial and security wording.

## Non-blocking notes

- **NB1:** “Never expose cache temp/commit paths” is stronger than oracle for raw non-Git OS errors: `download.ts` passes `error.message` through for non-GitError non-EPERM/EACCES/EROFS; unexpected OS errors (rename/mkdtemp ENOSPC/ENOENT) may name paths. Contract must qualify as inherited raw-OS pass-through limit.
- **NB2:** `showChanges` collects a union file set from each side’s successful `readPreset`, then copies existing union paths from both trees (old-invalid/new-valid shared schema included in old copy); proof should cover old-invalid/new-valid shared-schema case.
- **NB3:** Repeat `<elsewhere>` definitions in pinned-literal section for self-containment; `<ids>` renders comma-separated single-quoted action IDs (`'a', 'b'`).
- **NB4:** Add target-shape assertion to proof R1/matrix row 03; clarify `change.md` extract summary with default preparation for existing repo links.

No blocking issues; no edits/implementation/tests by reviewer. Metadata: invocation `i16-spec-03`, task `i16-t2-spec`, attempt 3, input snapshot `b5a459f2427f9bd7f4d63c11523821968d5e989ae9e2f38337dc761f5dd06936`, model `opencode-go`/`deepseek-v4.1-flash`; effort/usage unavailable. Lesson candidate: tag error construction sites as sanitized vs raw pass-through before claiming no-path-leak parity; source trace is not runtime proof.
