# PROCESS — I4 execution

## Flow (required)

1. Open change (this directory) — done.
2. Recover ENG-010 behavior and complete the 5-pillar contract; run **spec review**; resolve findings before dependent implementation.
3. Implement in Rust (small verified slices, RED/GREEN).
4. Run **verification + independent review** on a fixed snapshot; fix and re-gate as needed.
5. Request explicit **developer acceptance**.
6. Consolidate, archive, commit, push (per approved authority), record receipts.

No implementation starts before G-SPEC. A spec review verdict is not developer acceptance, and passing tests are not acceptance. I5 does not start before I4 is accepted/consolidated/archived/published unless the developer explicitly changes the order.

## Tasks

| ID | Task | State | Evidence |
|---|---|---|---|
| I4-P1 | Recover ENG-010 upstream behavior matrix and pin oracle fixtures | Done (source-derived) | [oracle-matrix.md](oracle-matrix.md); pinned checkout `f1cd852f…` inspected 2026-12-04; behavioral capture is a G-IMPL prerequisite |
| I4-P2 | Finalize PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS contract | Done | [product](product.md), [project](project.md), [production](production.md), [proof](proof.md), this file |
| I4-P3 | Spec review and finding resolution | In progress | `factory_spec` report `spec-i4-01` (changes required); B1–B5 + N1–N14 reconciled in the artifacts; re-review pending |
| I4-P4 | Implement env/global-config/paths + YAML wrapper/schemas | Done | slice 1 (impl-i4-01) |
| I4-P5 | Implement root selection + `--store`/`--store-path` + banners/JSON | Done | slice 2 (impl-i4-02) |
| I4-P6 | Implement store read-only (`list`, `doctor`, parsing, legacy `repos`) | Done | slice 2 (impl-i4-02) |
| I4-P7 | Implement store mutations (setup/register/unregister/remove, Git, rollback, safety) | Done | slices 3a/3b (impl-i4-03a/03b) |
| I4-P8 | Implement worksets (create/list/remove, tools) + explicit `open` refusal | Done | slice 4 (impl-i4-04) |
| I4-P9 | Differential capture, negative/security/permission tests, human-output sweep, docs | Done | 314 PASS differential lines (253 I4, 61 I1–I3), 0 failures, 24 declared normalizations; verification/review fixes applied |
| I4-P10 | Verification gate | In progress | `verify-i4-01` findings fixed by `impl-i4-07`; re-verification pending |
| I4-P11 | Independent review gate | In progress | `review-i4-01` findings fixed by `impl-i4-07`; re-review pending |
| I4-P12 | Developer acceptance, consolidation, archive, publication | Pending | — |

## Gates (explicit)

| Gate | Required before | Evidence required | Status |
|---|---|---|---|
| G-SPEC | Dependent implementation | 5-pillar contract complete; ENG-010 term mapping and matrix recovered/reviewed; `factory_spec` review completed on the corrected snapshot; findings resolved; developer decisions recorded (YAML dependency, `store remove` guards, superseded I2/I3 fixtures, managed-state symlink policy); reviewed contract snapshot recorded. Matrix corrected after differential/oracle evidence | **Passed** (`spec-i4-04`, re-confirmed by `verify-i4-02`/`review-i4-02`) |
| G-IMPL | Verification/review | Rust slices implemented with RED/GREEN; differential evidence vs pinned OpenSpec baseline; docs/tests updated | **Passed** (221 tests; 314 differential PASS/0 FAIL; logs `/tmp/opencode/i4-orchestrator-diff2.log`) |
| G-VERIFY | Developer acceptance | Required checks run on fixed snapshot; `factory_verifier` evidence recorded; coverage/gaps explicit | **Passed with documented gaps** (`verify-i4-02`) |
| G-REVIEW | Developer acceptance | Fresh independent `factory_reviewer` on fixed snapshot; blocking findings resolved or explicitly accepted by developer | **Passed with non-blocking findings** (`review-i4-02`) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance recorded with scope/snapshot | **Passed** (developer accepted 2026-12-04; authorized consolidate/archive/commit/normal push) |
| G-CLOSE | I5 start | Consolidation/archive/publication receipts recorded per authority; roadmap/index updated | **Passed** (published `7f59e0ca4d62cc7ffc3dea614422a4df25d5d860`; CI observed in progress at handoff) |

## Spec review log

| Review | Snapshot | Findings | Disposition |
|---|---|---|---|
| `spec-i4-01` (`factory_spec`, 2026-12-04) | `4015c7a4…` | Verdict **changes required**: B1 proof/test contradiction on the superseded root preflight; B2 under-specified `store remove` safety guards; B3 unmapped ENG-010 terms; B4 incomplete error taxonomy; B5 missing `--remote` semantics. N1–N14 covering warning semantics, parser name, metadata/basename wording, rerun behavior, ordering, nearest-root wording, JSON shapes, dependency analysis, pointer cases, symlink policy, TTY predicate, G-SPEC criteria, lexical members and commit-pathspec wording. | All findings reconciled; decisions recorded; re-review dispatched as `spec-i4-02`. |
| `spec-i4-02` (`factory_spec`, 2026-12-04) | `072ef3f5…` | Verdict **changes required** with two residuals: BR-1 remove order missing/non-directory short-circuit; BR-2 BOUND-01 still asserted the old regression. B3/B4/B5 resolved; N2–N5/N7/N9/N11–N14 resolved; remaining N1/N6/N8/N10, approved-status cells, Git env-scrub wording, Git-index exception, env list and rerun remote nuance. | Residuals reconciled; confirmation dispatched as `spec-i4-03`. |
| `spec-i4-03` (`factory_spec`, 2026-12-04) | `a74900e2…` | Verdict **changes required**: BR-2 resolved; BR-1 still had symlink checked after non-directory (unreachable from `lstat`), stale PRODUCTION order, and trailing-separator bypass. Non-blocking: save saphyr raw cases, D-08 status, stale `git_location` comment and "until approval" sentence. | Fixed: matrix order is missing → symlink → real non-directory → metadata/id → root/home → nested; PRODUCTION mirrors it; path normalization strips trailing separators; trailing-slash case added; raw saphyr output saved; D-08 rephrased as determinism under `LC_ALL=C`; stale comments/sentence fixed. Confirmation pending. |

## Decisions before implementation

Recorded from the developer on 2026-12-04:

1. **YAML dependency — approved: `saphyr` 0.4.1.** The developer asked for an alternative evaluation; the bounded experiment in [project.md](project.md#dependency-decision-approved-2026-12-04) compared candidates against `yaml@2.8.3` and recommended **`saphyr` 0.4.1** (pure Rust, MIT OR Apache-2.0, no C/FFI, YAML 1.2, ordered owned tree, duplicate-key rejection and merge/core-scalar behavior matching the pinned package). Approved 2026-12-04 as the only new runtime dependency, with a custom canonical emitter and a lockfile security audit at G-IMPL.
2. **Safety divergences I4-D-04 and I4-D-09 — approved.** `store remove` guards (root, `$HOME`, symlinked/broken symlink final path) and managed-state symlink refusal are accepted, with the exact diagnostics in the matrix.
3. **Superseded I2/I3 fixtures (I4-D-11) — approved.** The conservative root preflight is replaced for `list --specs`/`show`/`validate`; the four affected protected test groups will be updated with I4 oracle fixtures, not weakened, and all other I2/I3 item behavior stays green.
4. **Deferred surfaces I4-D-01/02/06 — confirmed.** Interactive TTY flows, `workset open`, `context`/root `doctor`/references and `init`/`update` migrations remain out of I4 with explicit refusals and recorded owners (I5/later).

## Authority

- This file records planned flow; it does not itself grant acceptance or publication beyond what the developer explicitly authorizes.
- The developer authorized opening the I4 change on 2026-12-02 and the sequential Engine program. Implementation, shipping and any dependency addition require the applicable explicit approval.
- Only the orchestrator writes run records/events; roles return evidence and invocation IDs.
