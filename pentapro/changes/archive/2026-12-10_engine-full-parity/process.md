# PROCESS — I9 execution, decisions and authority

## Flow (required)

1. Open the change and complete the five pillars and behavior/oracle matrix — done 2026-12-09.
2. Run independent **spec review** on the saved contract — done: `spec-i9-01` FAIL, `spec-i9-02` PASS WITH NOTES.
3. Resolve blocking spec-review findings and record editorial notes; update the reviewed contract snapshot — done.
4. Present **I9-D-01..25** for explicit developer approval — approved 2026-12-09 (recorded in `decisions-i9-approval.md`).
5. Implement in Rust in bounded, verified slices — in progress (S1).
6. Run independent verification and review on a fixed snapshot; fix and re-gate — pending.
7. Request explicit developer acceptance of the reviewed result — pending.
8. Consolidate, archive, commit and push only under the accepted authority; record receipts — pending.
9. Release publication, tagging, merge and deployment — separate G-RELEASE authority; not requested.

No implementation starts before G-SPEC-REVIEW passes and G-DECISIONS is approved. A spec-review verdict is not developer acceptance. Passing tests are not acceptance. I9 does not start a release or 1.0 publication decision.

## Authority

- The 2026-12-09 developer request authorized opening I9, authoring this contract and dispatching independent spec review, and explicitly prohibited implementation before that review.
- It does **not** authorize implementation, result acceptance, consolidation, archive, commit, push, merge, release, tagging or deployment.
- No publication authority is inferred from review, tests, role returns, elapsed time or this contract.
- The developer's recorded programme rules apply: sequential I8 → I9, one change per increment, explicit result acceptance, and no inferred publication authority.

## Decisions approved before implementation

These decisions were proposed, passed independent spec review and were **explicitly approved by the developer on 2026-12-09** before implementation. Approval of the specification is not result acceptance.

| ID | Proposed decision |
| --- | --- |
| I9-D-01 | Parity is pinned to OpenSpec 2.2.0 commit `f1cd852f4edce22b8df9548a4df889172ca8ff25` and registry SHA-256 `c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810`. No floating baseline or future version defines 1.0. |
| I9-D-02 | I9 implements every remaining offline, project-scoped OpenSpec surface named in the matrix and records every unsafe, accepted-baseline or out-of-1.0 surface as one of the allowed dispositions. No required row lacks evidence at G-PARITY. |
| I9-D-03 | Networked `version --check`, `install` and `feedback` remain explicit offline refusals with actionable messages and no download, browser, subprocess or write. No self-update. |
| I9-D-04 | New I9 writes stay project-scoped. Global skill scope, user-wide setup and other new global writes remain refused. The accepted I4/I5/I6 effects remain unchanged: global `config`/profile, store registry, `worksets.yaml` and global `.code-workspace`, completion install/uninstall shell-profile edits plus completion script/backup in the user completion directory, init/update `projects.json`/profile migration, `store setup --init-git` scoped Git init/commit, `workset open` opener spawn and `receipt exec`. |
| I9-D-05 | `config edit` remains `unsupported_editor_launch`; `config path` gives the edit location. No editor spawn is added. |
| I9-D-06 | Add `crossterm` for the interactive `view` dashboard; the exact version is pinned in the decision record at G-DECISIONS after maintenance, advisory/security and MSRV review. If the dependency is refused, or if PTY parity fails safely on a certified platform, static/non-TTY view remains and interactive parity becomes an approved divergence. |
| I9-D-07 | Implement delta parsing/validation and loss-aware archive with a project/root exclusive lock, durable `.pentapro/archive/` journal and backups for every archive, per-target pre-state/before-after hashes, stale-lock/crash preflight, cross-cwd `archive recover`, collision refusal and partial/uncertain reporting. No silent loss and no automatic retry. |
| I9-D-08 | Implement `schema which|validate|fork|init` for project-local schemas with the accepted path safety, bounded parsing and force/backup semantics. No global schema write. |
| I9-D-09 | Every new command preserves the accepted facade JSON/human/exit contract: one JSON document, stderr diagnostics, pinned status/null shapes, no ANSI in JSON, deterministic ordering. |
| I9-D-10 | Certify Linux x86_64 (`x86_64-unknown-linux-gnu`, `ubuntu-24.04`), macOS arm64 (`aarch64-apple-darwin`, `macos-14` with an arm64 assertion; a replacement arm64 image is recorded if needed) and Windows x86_64 (`x86_64-pc-windows-msvc`, `windows-2022`) natively. Linux aarch64 and macOS x86_64 are build-only; Windows aarch64 is roadmap. The target-spec §8.1 narrowing is an explicit approved divergence. |
| I9-D-11 | Distribution uses source/Cargo and CI-built artifacts. Publishing to a registry or marketplace requires separate authority. |
| I9-D-12 | Do not install a second binary named `openspec`; document the alias `openspec='pentapro compat openspec'`. A missing alias is a shell `command not found`; the Engine never fakes success. |
| I9-D-13 | Generate a lockfile-derived dependency licence inventory and a deterministic CycloneDX 1.5 JSON SBOM (fixed serial from version+commit, no wall-clock timestamp) with a stdlib script. Unknown/missing licences fail until an explicit developer disposition; no legal-compatibility ruling. |
| I9-D-14 | Adopt the target-spec §9.2 budgets as guardrails on a named reference environment: startup, `status`/`next`, `validate --all` (10k requirements/100 changes), peak RSS ≤150 MiB and binary ≤25 MiB. `list`/`show`/archive-planning budgets are non-gating observations. Measure bounded-parallelism gain and the 2× aspiration without making them 1.0 gates. The Engine owns no persistent cache and makes no cache-hit claim. A miss is recorded, not silently relaxed. |
| I9-D-15 | Set `Cargo.toml`/native `--version` to `1.0.0` as a candidate only after G-PARITY, G-XPLAT, G-DIST, G-LICENSE, G-PERF, G-VERIFY and G-REVIEW pass; a released 1.0 claim also requires G-ACCEPT, G-CLOSE and separate G-RELEASE authority. The compat target remains `2.2.0`. |
| I9-D-16 | Release tags, publication, deployment and merge remain separate explicit authority (G-RELEASE). I9 prepares and verifies artifacts only. |
| I9-D-17 | No new runtime dependency beyond the proposed `crossterm` without explicit approval. Benchmark/framework crates require their own decision. |
| I9-D-18 | Implement the `PP-15` read-only native `audit report` over one requested run, using existing run records/events/metrics and preserving unknown values; skill usage is reported only when observed. No scan of unrelated runs. |
| I9-D-19 | Delta edge semantics (default schema for `new change`, `RENAMED` reference updates, capability creation/retirement, empty main spec, incomplete-change definition and `--no-validate` + `--skip-specs` interaction) are captured as explicit matrix rows from the pinned oracle before implementation; no local invention. |
| I9-D-20 | The parity ledger uses the canonical `surface_key` grammar, `kind`/`matrix`/`decision`/`probe`/`human_review` fields, a single canonical path with an explicit active-change→consolidated transition, registry-hash enforcement and a strict probe manifest at `pentapro/proof/parity-probes.json`. |
| I9-D-21 | Differential parity is certified on Linux/POSIX; macOS and Windows certification uses native behavioral journeys, not the Node oracle harness. |
| I9-D-22 | Accepted store/workset/OPSX surfaces are inventoried as accepted baseline (I4/I5) or instruction assets, not reimplemented; a missing inventory row blocks G-PARITY. |
| I9-D-23 | Security evidence has its own `security-i9` gate; the target §9.1 test-layer mapping is recorded, and BOUND/REG/AUDIT/REL rows are included in the relevant gate rows. |
| I9-D-24 | The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved; signed/notarized binaries require explicit evidence under G-DIST. |
| I9-D-25 | The Engine has no persistent cache in 1.0; "warm" means OS file cache only. The target-spec cache-hit goal is an explicit design divergence, revisitable only with a new change and invalidation evidence. |

## Scope size and slices

| Slice | Scope | Depends | Matrix families |
| --- | --- | --- | --- |
| S1 | Parity ledger, inventory check, probe manifest, matrix cross-reference, accepted I4/I5 surfaces | — | `I9-PAR-*`, `I9-ACCEPT-*`, `I9-BOUND-*` |
| S2 | Read/validate completion: `list`, `show`, `validate`, deprecated `change`/`spec` aliases | S1 | `I9-READ-*` |
| S3 | Delta model, `new change`, validation and refusal cases | S1 | `I9-DELTA-*`, `I9-NEW-*` |
| S4 | Loss-aware `archive`, root lock/journal, `archive recover` and main-spec consolidation | S3 | `I9-ARCH-*` |
| S5 | Schema/workflow: `status`, `instructions`, `templates`, `schemas`, `schema which|validate|fork|init` | S1 | `I9-FLOW-*`, `I9-SCHEMA-*` |
| S6 | Root context/diagnostics: `context`, `doctor` | S1 | `I9-ROOT-*` |
| S7 | Interactive `view` plus static/non-TTY preservation | S1 | `I9-VIEW-*` |
| S8 | Existing surface completion: `init`/`update`, `completion`, `config`, `version`, `install`, `feedback` | S1 | `I9-INIT-*`, `I9-EXIST-*` |
| S9 | Native read-only `audit report` (`PP-15`) with help/completion | S1 | `I9-AUDIT-*` |
| S10 | Cross-platform code paths, CI matrix and platform journeys | S2–S9 | `I9-XPLAT-*` |
| S11 | Distribution, licence inventory, SBOM, install/upgrade/remove/rollback | S10 | `I9-DIST-*`, `I9-LIC-*` |
| S12 | Performance harness and measurements | S10 | `I9-PERF-*` |
| S13 | 1.0 version/docs, full regression, gate closure | S1–S12 | `I9-REL-*`, `I9-REG-*` |

Slices are planning units; the developer-approved increment covers all of them, but implementation still requires G-SPEC-REVIEW and G-DECISIONS. A slice is never a separate approval. Parallel writes are allowed only on disjoint files.

## Tasks and gates

- [x] I9-T1 — complete the five-pillar contract and behavior/oracle matrix; dispatch independent spec review (`factory_spec`) and record the reviewed snapshot.
- [x] I9-T2 — resolve blocking spec findings; present I9-D-01..25 for explicit developer approval.
- [x] I9-T3 — developer decision approval of I9-D-01..25 (2026-12-09); recorded in `decisions-i9-approval.md`.
- [ ] I9-T4 — implement S1–S9 with targeted tests and real RED/GREEN evidence where behaviour changes. **In progress: S1.**
- [ ] I9-T5 — implement S10–S12: platform matrix, distribution/licensing/SBOM and performance.
- [ ] I9-T6 — run `fmt`, `clippy`, build, the full Rust suite, the differential harness where available and `scripts/verify.sh`; record exact outputs.
- [ ] I9-T7 — independent verification on the fixed snapshot.
- [ ] I9-T8 — independent review on the same snapshot; correct accepted blocking findings and re-gate.
- [ ] I9-T9 — present the reviewed result for explicit developer acceptance.
- [ ] I9-T10 — consolidate the accepted behaviour into the pillars, archive the change and publish only under the accepted authority; record receipts. G-RELEASE only if separately authorized.

Gates follow [proof.md](proof.md#gates). A gate is updated in place on retry; no attempt-history gate is created.

## Risks and dependencies

- Depends on accepted I1–I8 contracts, especially the I6 transaction/lock/JSON helpers, I7 closeout transaction and I5 schema/view subset. Reuse them without changing accepted formats.
- The remaining OpenSpec surface is large; the ledger and slices prevent hidden scope. A surface that cannot reach `implemented-pass` needs an explicit developer-approved divergence.
- Delta/archive is the highest-risk mutation. Validation before write, staging, collision refusal and honest partial-effect reporting are mandatory.
- `crossterm` adds a runtime dependency and binary cost; its licence, purpose and fallback are recorded in I9-D-06.
- Native macOS/Windows runners may expose platform defects late. CI is the certification authority; local Linux success is not a platform claim.
- Performance measurements are environment-sensitive; CI timing is a smoke guardrail, not the certification measurement.
- Release preparation can be mistaken for release authority; G-RELEASE remains separate.

## Resumption and reconciliation

- On resume, reread this contract, the latest run record, the actual source tree, the parity ledger and any staged archive/journal state before replaying an action.
- If an archive succeeded but its record write failed, inspect the archive and main specs, then reconcile the record; do not re-run the archive blindly.
- If spec review or decisions change the contract, mark affected gates stale and re-run the affected review; do not carry a stale PASS forward.
- An interrupted archive/schema write is reported exactly; recovery is explicit and bounded. No automatic cleanup or lock deletion.
- A platform job that did not run remains `unavailable`; a skipped check never becomes certified.
- No I9 command creates a run directory, edits `run.json`/`events.jsonl`, publishes a commit or changes host/global configuration.

## Next action

Implement S1: author the parity ledger, probe manifest and inventory/matrix checks with targeted tests; then proceed through S2–S9, S10–S12 and S13. Implementation must keep the accepted I1–I8 behavior. Result acceptance, consolidation, archive and publication are separate later gates; release and tagging are not authorized.
