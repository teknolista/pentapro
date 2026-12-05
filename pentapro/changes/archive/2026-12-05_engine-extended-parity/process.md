# PROCESS — I5 execution

## Flow (required)

1. Open change (this directory) — done.
2. Recover the pinned 2.2.0 behavior and complete the five-pillar contract plus behavior/oracle matrix; run **spec review**; resolve findings before dependent implementation.
3. Implement in Rust in small verified slices (RED/GREEN), each with its matrix rows and evidence.
4. Run **verification + independent review** on a fixed snapshot; fix and re-gate as needed.
5. Request explicit **developer acceptance**.
6. Consolidate, archive, commit, push only per approved authority; record receipts.

No implementation starts before G-SPEC. A spec review verdict is not developer acceptance, and passing tests are not acceptance. I6 does not start before I5 is accepted/consolidated/archived/published unless the developer explicitly changes the order.

## Scope size and slices

I5 is a large increment because it closes four surfaces at once: static view, completions, config/profile/version, skills-only init/update integrations, and the interactive surfaces I4 deferred. It is delivered as independently verifiable slices under one change and one acceptance gate.

| Slice | Scope | Depends | Matrix families |
|---|---|---|---|
| S1 | View renderer, discovery/counts/formatting, minimal schema/artifact status, ordering comparator | I4 root resolver | `i5-view-*` |
| S2 | Native completion registry/scripts, shell detection, `__complete` | — | `i5-comp-native-*`, `i5-comp-resolve-*` |
| S3 | Completion install/uninstall, markers/backups/round-trips | S2 | `i5-comp-inst-*` |
| S4 | Local version/install refusal, no telemetry/tip | — | `i5-ver-*`, `i5-inst-*` |
| S5 | Global config CRUD + profile derivation/drift | I4 env/config | `i5-cfg-*` |
| S6 | Tool catalog, pinned assets, detection, init structure/config/Copilot/legacy/global side effects | S5 | `i5-tool-*`, `i5-init-*`, `i5-env-*` |
| S7 | Update reconciliation, plan recorder, dry-run/JSON, migrations/retired/drift | S6 | `i5-upd-*`, `i5-plan-*`, `i5-mig-*`, `i5-drift-*`, `i5-ret-*` |
| S8 | Interactive store/workset prompts (I4-D-01) and workset open/`.code-workspace` (I4-D-02) | I4 state/openers | `i5-tty-*`, `i5-open-*` |
| S9 | Human/JSON sweep, security/permission cases, differential capture, docs | S1–S8 | `i5-human-*`, `i5-bound-*`, `i5-err-*` |

Each slice is not done because unit tests pass; its matrix rows need differential/targeted evidence or an approved divergence. A slice that changes shared formats updates the affected earlier fixtures.

## Tasks

| ID | Task | State | Evidence |
|---|---|---|---|
| I5-P1 | Recover pinned 2.2.0 behavior for view/completions/version/config/init-update/tools/interactive | Done (source-derived) | This package and [oracle-matrix.md](oracle-matrix.md); oracle `f1cd852f…`; runtime spot checks |
| I5-P2 | Finalize PRODUCT/PROJECT/PRODUCTION/PROOF/PROCESS | Done | Five pillar files |
| I5-P3 | Spec review and finding resolution | Done | `spec-i5-07` pass; two non-blocking wording notes; report recorded |
| I5-P4 | Resolve proposed decisions (I5-D-01..15, globset, asset capture, bounded global side effects, I4-D-01/02 scope confirmation) | Done | Developer approved 2026-12-05 (see run record) |
| I5-P5 | Capture pinned assets + hashes | Done | `src/compat/completion/assets/manifest.json` and `src/compat/integrations/assets/manifest.json`; hash tests pass |
| I5-P6 | Implement S1–S9 | Done | S1–S8 landed with tests; 477 cargo tests pass; clippy/fmt clean; assets captured with SHA-256 manifests (`test/view.rs`, `test/completions.rs`, `test/version.rs`, `test/config_profile.rs`, `test/integrations.rs`, `test/workset_open.rs`) |
| I5-P7 | Differential/targeted capture and negative/security sweep | Done | I5 families in `test/differential.py` pass; PTY/workset-open targeted tests; security cases in the Rust suites |
| I5-P8 | Verification gate | Done | `verification-i5-09.md` pass on frozen `204d86d9…`; 477 tests, 322 differential, probes and gate; F1 view guard confirmed |
| I5-P9 | Independent review gate | Done | `review-i5-09.md` pass; no blocking findings; F1/F2/F3 closures confirmed |
| I5-P10 | Developer acceptance, consolidation, archive, publication | Done | Developer instruction 2026-12-05; archived; published `6e074b61…`; corrective docs `94aec28…`; CI green; run record `DONE` |

## Gates

| Gate | Required before | Evidence required | Status |
|---|---|---|---|
| G-SPEC | Dependent implementation | Five-pillar contract complete; ENG-011/007/006/012 and I4-deferral mapping; matrix reviewed; decisions recorded; reviewed contract snapshot | **Passed** (`spec-i5-07`, snapshot `ee0126ba…`; two non-blocking wording notes) |
| G-IMPL | Verification/review | S1–S9 implemented with RED/GREEN; differential/targeted evidence; assets captured; docs/tests updated | **Passed**: 477 cargo tests; differential 322/322; manifests verify |
| G-VERIFY | Developer acceptance | Required checks on fixed snapshot; independent verifier report; gaps explicit | **Passed** (`verification-i5-09.md`; snapshot `204d86d9…`; residuals non-blocking) |
| G-REVIEW | Developer acceptance | Fresh independent reviewer on the same snapshot; blocking findings resolved or accepted | **Passed** (`review-i5-09.md`; no blocking findings) |
| G-ACCEPT | Consolidation/archive/publish | Explicit developer acceptance with scope/snapshot | **Passed** (developer instructed finalization on 2026-12-05 after scope presentation) |
| G-CLOSE | I6 start | Archive/publication receipts per authority; roadmap/index updated | **Passed** (archived `2026-12-05_engine-extended-parity`; published `6e074b61…`; corrective docs `94aec28…`; CI Rust 47537275792/47537564415 and collection 47537275797/47537564461 green) |

## Decisions before implementation

Approved by the developer on 2026-12-05 (I5-D-01..15, `globset`, pinned asset capture, bounded global side effects, I4-D-01/02 scope confirmation); see the run record.

1. **I5-D-01** No networked `version --check`/self-upgrade; return `disabled`, exit 0. Owner I9.
2. **I5-D-02** `install [version]` validates then refuses with `install_requires_network` before side effects. Owner I9.
3. **I5-D-03** Project skill scope only: any resolved global scope (explicit, env, saved, or pinned default) is refused with `unsupported_global_scope`; omitted scope defaults to project; update ignores machine-global skills and requires a project; router skill is not installed for project sets. Owner I9.
4. **I5-D-04** No telemetry, anonymous id, completion tip or `completionTipSeen` write. Owner I9.
5. **I5-D-05** Prompt rendering functional but not byte-identical; PTY evidence targeted, not differential text. Owner I5.
6. **I5-D-06** `config edit` refuses with `unsupported_editor_launch`. Owner I9 (restoration/review).
7. **I5-D-07** Windows/macOS unit-modeled, not executed. Owner I9.
8. **I5-D-08** `feedback`, hidden `experimental`, OPSX, `context`, root `doctor`, references, archive/apply and full schema CRUD/status/instructions/templates remain outside I5; full schema commands are owned by I6, remaining surfaces by I6–I9. Owner I6–I9.
9. **I5-D-09** Deterministic case-insensitive-primary comparator; plan JSON array order normalized, view order not normalized; non-C locale not claimed. Owner I5.
10. **I5-D-10** Reproduce the interactive `workset create --tool` known-only check while the noninteractive path keeps the enabled check. Owner I5.
11. **I5-D-11** Engine-native completion scripts for `pentapro` (native + `compat openspec`), engine file names/targets, no byte-equality with the single-command oracle. Owner I5.
12. **I5-D-12** Compat `version` maps the engine binary to standalone while reporting target `2.2.0`; native `--version` stays `0.1.0`; differential normalizes the install classification. Owner I5.
13. **I5-D-13** Global config writes atomic and 0600 when created, content/key order pinned; differential normalizes config mode/atomic temp. Owner I5.
14. **I5-D-14** No `openspec` shim; pinned skill instructions that invoke `openspec` are not executable through the engine until the user aliases it; the view footer keeps the literal name as text; I9 may add a shim. Owner I9.
15. **I5-D-15** Omit the Node first-install debug line; normalize it in differential evidence. Owner I5.
16. **Dependency** `globset` 0.4.x (MIT OR Apache-2.0, pure Rust) configured for the pinned glob semantics; no other new runtime dependency. If rejected, a bounded matcher with recorded glob-parity loss.
17. **Assets** Capture skills/references, completion registry, tool catalog, built-in schemas, released fingerprints, adapter/command content, Copilot cloud templates and config template under `src/compat/integrations/assets/` with SHA-256 manifests; no runtime download.
18. **Scope confirmation** I5 keeps the I4-deferred interactive surfaces (I4-D-01/02) in scope. If the developer prefers a smaller increment, splitting them into a separate change requires an explicit decision; they are not silently dropped.
19. **Global side effects** Implement `<globalDataDir>/projects.json` as a silent best-effort known-project record and profile-migration global-config updates only on extend-mode init/update when pinned conditions apply; fresh init writes no global config; no global skill tree is read or written. If the developer prefers no home writes, record a divergence and prove the user-visible loss.

## Authority

- The developer authorized opening I5 and the sequential Engine program on 2026-12-04. Opening the change does not authorize implementation, dependency addition, publication, merge, release or deployment.
- Spec review, implementation, verification, acceptance, consolidation, archive, commit and push remain separate steps; a reviewed contract is not result acceptance.
- Only the orchestrator writes run records/events; roles return evidence and invocation IDs.
