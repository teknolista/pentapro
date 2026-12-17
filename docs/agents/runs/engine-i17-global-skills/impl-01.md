# I17 implementation report i17-impl-01

- Run: `engine-i17-global-skills`, invocation `i17-impl-01`, tasks I17-T3..T6. Agent: factory-implementer (`ses_d7bebc289ffe5iRudzQA1t8yjr`). Orquestrador registra o retorno do implementador; nenhuma edição adicional foi feita pelo implementador a este relatório.
- Contract: active I17 `change.md`, five pillars, `oracle-matrix.md` (spec gate `i17-spec-05` PASS WITH NOTES; notes applied).

## Changed behavior and files

- New `src/compat/integrations/global_skills.rs`: pinned 79-agent table, universal/global dirs & env overrides, global scan/locks, fresh vs strict lock readers/writers, machine lock, change classification, pure-Rust SHA-1 Git-tree hash, install/link/copy/remove/approval literals, removal remaining-use and final left check, cloud helper support.
- Wired `mod.rs`, `plan.rs` (`GlobalSkillsPlan`, runtime JSON order `write/changes/toolSelectionPending?`, insertion-order notes/failures recorder, human formatter), `prompt.rs` functional scope select/confirms/multi-select/tool picker, `scope_config.rs` byte-preserving fail-closed `forget_project_skills`, `cli.rs` help.
- `init.rs`: scope resolution/default global, global setup/move, prechecks, global install before project mutation, cloud rollback/required `cloudAgent:false`, `forget_project_skills`, deferred global prompt cleanup, outputs/count/setup notes.
- `update.rs`: global/project/home/outside/missing-target orchestration, offers/prompts, global refresh/stale hint, `globalSkills` JSON/human plan, `asks`, combined failure model preserving project-only and mixed-failure lines/exit; legacy-tool upgrade/inferred codex workflows/onboarding, deferred/global prompt cleanup and reporting.
- `legacy.rs`: global Codex prompt model/env-resolved dir, released/edited detection, deferred summary/cleanup labels, pick/omit, tools/workflows inference, pinned `readSkillToolList`/`isToolListed` fallback for deferred codex scan, edited report triggers/once state.
- Tests/tooling: new `test/i17.rs` (87 tests) + fixtures under `test/fixtures/i17/`; updated `test/{integrations,i14,i15,differential,parity}.py/.rs` (superseded integration refusal tests rewritten; project env pinned where needed; differential env unsets scope and compares globalSkills/asks exactly); active overlay `pentapro/changes/openspec-global-skills/parity-ledger-i17.json` (11 rows mapped to 7 requirements with contract slugs/dispositions/supersedes); `scripts/engine/{capability_matrix,merge_parity_overlay}.py` + script tests; `Cargo.toml` only `[[test]] i17`; `Cargo.lock` unchanged.

## Checks actually executed by implementer

- `cargo fmt --all --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo clippy --locked --target x86_64-pc-windows-msvc --all-targets -- -D warnings` — passed.
- `cargo check --locked --target x86_64-pc-windows-msvc --tests` — passed.
- `cargo test --locked` — all test binaries passed; `i17` 87, `integrations` 124, `i14` 73, `i15` 24, `parity` 8.
- `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` — 8 passed.
- `python3 -m unittest discover -s scripts/tests` — 250 tests OK (4 skipped).
- `bash scripts/verify.sh` — exit 0.
- `git diff --check` — clean.
- `python3 -m py_compile test/differential.py` — passed.

## Limitations / not executed

- Full `test/differential.py` run not executed: pinned oracle lacks built `/tmp/opencode/openspec-verify-20261216/dist/cli/index.js`, so identity preflight cannot succeed without building the oracle.
- No native Windows/macOS runtime execution; Windows target verified by clippy/check only.
- No commit, push, archive, baseline docs/ledger reconciliation, or run-record edits by implementer.
