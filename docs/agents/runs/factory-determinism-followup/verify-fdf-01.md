# Independent verification `fdf-verify-01`

- Invocation: `fdf-verify-01`; run: `factory-determinism-followup`; record `docs/agents/runs/factory-determinism-followup/run.json` v5; input snapshot source `68430f507cc4eb8c64357d3aa78ae4f882bfe2bc5828b8c50450a7b822f54455`.
- Reviewed snapshot: HEAD `6343159e895b201deda7b6661181b56ab41f5156`; `pro5 run scope --project . --json`: all `1aac28b103f1a9833089061134c52b7988cfe3234c1757d0d050d13ad2f62b7c`, source `68430f507cc4eb8c64357d3aa78ae4f882bfe2bc5828b8c50450a7b822f54455`, change `ef6a69e4125b695c99fd38f30951349a54e375588b071bf4300a602cee3a7aa2`.
- Contract hashes at review: `change.md ca4bff6d…`, `process.md 8c616d4e…`, `production.md 277f3211…`, `product.md 6eeb5ac7…`, `project.md 1e768039…`, `proof.md e132a003…`; dispositions `22dc6e6a…`.
- Environment: Linux x86_64 (Ubuntu, kernel 6.8.0), Rust/Cargo `1.100.1`, Python `3.12.6`, Node `v26.15.1`, installed `pro5 1.1.0`, `openspec 2.4.1`. Local toolchain is newer than the repository CI family (Rust 1.100.0/Node 24); Windows evidence is cross-compile/clippy only.
- Scope: all six active change files, dispositions, both spec reviews, full tracked diff, untracked change/run files, relevant source/tests/scripts/skill docs, ignored mirrors and local binaries. No source, test, contract, run-record/event, lesson or mirror file was edited; only this report was created. Git status/index before and after verification are unchanged.

## Executed checks

| Command | Result |
| --- | --- |
| `pro5 run scope --project . --json` | Matches supplied `all`/`source` snapshots. |
| `cargo fmt --all --check` | Exit 0. |
| `cargo clippy --locked --all-targets -- -D warnings` | Exit 0. |
| `cargo test --locked` | 33 test groups, 1166 passed, 0 failed, 0 ignored; includes compat 49 and i15 24/24. |
| `cargo test --locked --test compat audit` | 2 passed (`audit_report_composes_one_run_read_only`, `audit_report_rejects_unsafe_paths_and_identity_mismatch`). |
| `cargo test --locked --test cli_robustness` | 12 passed, including `root_help_lists_every_routed_family`. |
| `for i in 1..10: cargo test --locked --test i15` | 10/10 runs, each 24 passed, 0 failed (including the shim test). |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 10 passed, 0 failed. |
| `cargo check --locked --tests --target x86_64-pc-windows-msvc` | Exit 0. |
| `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` | Exit 0. |
| `bash scripts/verify.sh` | Exit 0: 1118 Markdown / 2999 links/anchors / 27 versions / 0 issues; 55 inventory; 20 eval cases; 239 Python OK (14 skipped); Node 27 + 4 passed; `git diff HEAD --check` clean. |
| `python3 -m unittest` focused (`test_check_script_inventory`, `test_install_sh`, `test_package_plugin`, `test_release_distribution`) | 50 tests OK, 1 optional Codex skip. |
| `python3 -m unittest` (`test_instruction_ownership`, `test_factory_agents`) | 13 tests OK. |
| `python3 scripts/package_plugin.py --check` | `PentaPRO plugin metadata checked`. |
| `python3 scripts/validate_collection.py` | 0 issues. |
| `python3 scripts/check_script_inventory.py` | `OK: 55 in-scope files classified`. |
| `pro5 host check --project . --templates skills/setup-pentapro/assets/agents --json` | Status `current`; 18/18 profiles current, exactly three OpenCode profiles `metadata_customized`. |
| `pro5 lessons check --lessons docs/agents/lessons-learned.md --json` | Exit 0; 67 entries; `LL-065`..`LL-067` have no missing/invalid fields; 99 findings remain on older historical entries (pre-existing, not introduced here). |
| `pro5 run check --project . --run-id factory-determinism-followup --json` | Exit 0. |
| `pro5 audit report --run factory-determinism-followup --json` | Exit 0 (`runId factory-determinism-followup`, state VERIFY). |
| `pro5 audit report --run '../outside' --json` | Exit 1, empty stdout, `audit_error` invalid run ID. |
| Fresh `CARGO_TARGET_DIR=/tmp/opencode/fresh-pro5-target cargo build --release --locked --bins` | Exit 0; fresh `pro5` SHA-256 `38eab88bca2130513d1d2dc720461f2ded77c17faf8f7f7802341312470e058c`, `openspec` `f3ab226f9bcbf313501ac10ee2d582dc05493aaaf490886f057fd98bd53058fe`; exact equality with `~/.local/bin/{pro5,openspec}`; versions `pro5 1.1.0`/`openspec 2.4.1`. |
| Local metadata/mirrors | `.crates.toml`/`.crates2.json` hashes match recorded prior `8a711d81…`/`ca72f7db…`; `.agents/skills` == `skills`, `.agents/plugin` == `plugin`; `.opencode/agents` equals templates plus only the three preserved `model: opencode-go/deepseek-v4.1-flash#high` lines; tracked `.github/agents` profiles equal canonical templates. |

## Criterion-to-evidence

| Criterion | Verdict | Evidence |
| --- | --- | --- |
| FDF-R1 / FDF-S1 audit containment | **Pass** | `src/audit.rs` validates ID via `run_state::is_identifier`, canonicalizes base/runs, rejects symlinked/non-directory roots and run dirs, containment-checks canonical candidate, rejects symlinked/non-regular record/events/metrics via metadata + `open_read_nofollow`, verifies stored/requested `run_id`, preserves report shape. Adversarial/valid tests and manual audit both pass. POSIX runtime only; Windows compile/clippy only. |
| FDF-R2 / FDF-S2 i15 reliability | **Pass** | Unix helpers create copied shim with child `cp` and script with child `sh`/stdin/chmod so parent holds no target write descriptor; no retry/assertion weakening; Windows keeps `fs::copy`. 10/10 repeated i15 runs 24/24 and full suite pass. Residual same-class risk in other binaries remains documented. |
| FDF-R3 / FDF-S3 help/README | **Pass** | Root help from actual binary lists five native commands and all 17 runtime families; test asserts them. README scopes local/noninteractive claims, names `receipt exec` caller effects, non-dry-run `quiz publish` `gh`/GitHub, compatibility facade interactive/editor/network surfaces, `cargo fetch --locked`, audit containment and tracked/staged index export; README/plugin-doc token test passes. |
| FDF-R4 / FDF-S4 packaging/inventory/installer | **Pass** | Inventory includes `.tsx`/`.bash` in suffix and referenced-path regex with negative scope/path tests (9 inventory tests). Installer tests use deterministic Linux x86_64/glibc stubs with `path_prefix` precedence and dedicated default-stub control; refusal overrides win; full installer suite passes. `package_plugin.py` refuses untracked non-ignored skill files before output, packages `git ls-files --cached` membership using working-tree bytes, retains ignored/symlink/required-resource controls; focused tests and docs pass. |
| FDF-R5 / FDF-S5 standard deterministic route | **Pass** | `software-factory` 1.7.0 SKILL/run-records/invocation-events/closure/evals and `penta-pro` 4.3.1 SKILL/reference/template/process/evals document standard Pro5 route, recorded unavailable/incompatible fallback preserving inputs/evidence, no gate waiver, optional Engine approval ledger for native six-file projects and remaining semantic/human authority. No escaping package links; versions, plugin 3.8.3 metadata, README catalog, plugin-distribution history and capability/readiness/parity references synchronized. |
| FDF-R6 / FDF-S6 evidence/closure/refresh/delivery | **Pass for local/evidence scope; downstream pending** | Dispositions self-contained; LL-065..067 valid and English; all local Cargo/collection/parity/Windows-target gates pass; fresh build equals installed binaries; host check 18/18; mirrors match source with OpenCode lines preserved; historical run records/events/archived changes untouched and change remains active/unarchived. Consolidation, archival, shipper commit/push, remote verification and receipt-only closeout remain expected pending steps after acceptance. |

## Findings

### Blocking

None. No criterion gap was found in the tested implementation snapshot.

### Non-blocking observations

1. **Audit proof test-matrix overstates two negative fixtures.** `proof.md` says `audit_report_rejects_unsafe_paths_and_identity_mismatch` covers a symlinked/non-directory `docs/agents/runs` root and symlinked/non-regular `run.json`/`events.jsonl`/`metrics.jsonl`. The test directly covers a symlinked runs root, symlinked/linked run and record, directory `run.json` and directory `metrics.jsonl`, and symlinked events/metrics; it does not directly construct a non-directory runs root or a non-regular `events.jsonl`. Source uses the same metadata/helper paths for both, so behavior is present, but the proof wording should be narrowed or two cases added later.
2. **`fdf-spec` gate snapshot is newer than the reviewed delta report.** `spec-review-fdf-02.md` reports reviewed change snapshot `a897d083…`, while `run.json`'s passed `fdf-spec` gate stores current change snapshot `ef6a69e4…`; the gate reason explicitly discloses post-spec proof/process/lifecycle edits and relies on verification/review of the final snapshot. Current contract text matches the reviewed requirements, but a strict change-basis gate normally invalidates on contract edits; the orchestrator should keep that disclosure or record a delta re-review at closeout.
3. **Editorial contract stat synchronization.** `change.md` still carries the abbreviated FDF-S1 test sentence (NB-01 from `fdf-spec-02`) and its `Next action` line still says dispatch `factory-spec`, stale relative to the Verifying phase; `pentapro/production/operations.md` already updates the current bundle line to 3.8.3 while the change remains active/unconsolidated, which matches `project.md` metadata-sync scope but sits against the generic Status wording.
4. **Minor policy wording consistency.** `skills/software-factory/references/retrospective.md` still says audit is useful "when Pro5 is available" without restating the recorded-fallback rule used by the central `run-records.md` matrix. It does not contradict the normative route but could be harmonized later.
5. **Residual filesystem race boundary.** Audit rejects static symlink/non-regular components before reading and uses no-follow for leaf files; a concurrent local actor swapping the run directory between metadata/canonicalization and open is not race-hardened with directory descriptors. This is outside the stated static containment acceptance but remains a theoretical local TOCTOU limit.

## Coverage gaps and limits

- Windows-target checks are compile/clippy only; Windows audit runtime and native macOS/Windows runtime are unverified locally. Hosted CI on the future commit is not yet observed.
- No live host/model behavioral trial, token/request benchmark, pinned-oracle differential replay or release/tag evidence is produced or claimed.
- Publication, consolidation, archival and receipt-only closeout are intentionally not executed at this gate; FDF-T9 and `fdf-ship-01` remain pending.
- `pro5 lessons check` returns exit 0 with 99 pre-existing findings on legacy lesson entries; the three new entries are schema-valid.

## PDSA summary

- **Plan:** Independently verify every FDF-R/S criterion on the supplied source snapshot using source inspection, actual entry points, full local gates and local-refresh evidence, without changing project state except this report.
- **Do/Study:** All implementation and local evidence checks passed (33 Cargo groups/1166 tests, parity 10, 10× i15, Windows target, verify.sh, focused Python 50+13, fresh-build hash equality, host check 18/18, mirrors and lessons). Found only documentation/evidence-precision and gate-provenance observations; no implementation failure. Confirmed snapshot did not drift before writing this report.
- **Act:** Return PASS with non-blocking notes; no source correction needed. Orchestrator/reviewer should decide whether to tighten proof wording/gate evidence and proceed with acceptance/archival/publication as separately authorized.

No new lesson identified; existing LL-063/LL-066/LL-067 cover snapshot/evidence binding, audit containment and documentation side-effect checks.
