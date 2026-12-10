# I11 behavior/oracle matrix

**Status: implemented, independently verified and CI-verified (2026-12-10).** Linux
and cross-target evidence was final before acceptance; CI run 48630821476 then
executed the Windows link/process journeys on `windows-2022` (3/3) and passed the
Linux x86_64 and macOS arm64 jobs, closing the deviation recorded at acceptance.
Each row's evidence locator is filled by
`docs/agents/runs/engine-runtime-hardening/implementation-evidence.md` and
[CI verification](../../../../docs/agents/runs/engine-runtime-hardening/ci-i11-01.md).

| ID | Requirement | Behavior / oracle | Source | Planned evidence |
| --- | --- | --- | --- | --- |
| I11-WIN-LINK-01 | I11-R1 | Windows: one-link file passes; a hard-linked file (`nNumberOfLinks > 1`) is refused. | [project.md](project.md#windows-hard-link-helper-contract) | Windows journey hard-link case |
| I11-WIN-LINK-02 | I11-R1 | A symlink/reparse point is refused and not followed; an open/query failure is an error (fail closed). | [project.md](project.md#windows-hard-link-helper-contract) | Windows journey symlink case + `cfg(all(test, windows))` invalid-handle unit seam |
| I11-WIN-LINK-03 | I11-R1 | All 22 guarded call sites use the path/file helper. Two-sided gate: `grep "single_link(" src` empty/Unix-only; `grep "single_link_path\|single_link_file" src` shows 22 sites/13 files; Windows build fails on a metadata-only guard. | [project.md](project.md#windows-hard-link-helper-contract) | Two-sided grep gate + Windows build + invalid-handle/query seam |
| I11-WIN-TREE-01 | I11-R2 | Grandchild writes a readiness marker and PID; test observes readiness before timeout; final marker absent after ≥2× delay; grandchild PID not alive; direct child exits. | [project.md](project.md#windows-process-tree-contract) | Windows delayed-grandchild journey |
| I11-WIN-TREE-02 | I11-R2 | Longer-timeout positive control observes the final marker, proving the grandchild can write. | [project.md](project.md#windows-process-tree-contract) | Windows positive control |
| I11-WIN-TREE-03 | I11-R2 | `taskkill` is resolved from System32, bounded to 5s; a copied `cmd.exe` named `taskkill.exe` in cwd is not used; after any helper result the direct child is killed before wait. | [production.md](production.md#windows) | Windows copied-executable control + source inspection + failed-helper return test |
| I11-WIN-TREE-04 | I11-R2 | Timeout only; Windows interruption remains unsupported and is stated as a limit. | [production.md](production.md#limits) | documentation/proof review |
| I11-JSON-01 | I11-R3 | Depth 128 is accepted; depth 129 returns a deterministic parser error; no abort. | [project.md](project.md#strict-json-and-exit-classes) | `strict_json` 127/128/129 unit tests |
| I11-JSON-02 | I11-R3 | Caller probes/codes: `run save --input` → `invalid_content`/1; `events append --input` → `invalid_content`/1 (existing history read → `events_invalid`); `task plan update --input` → `plan_invalid`/1; `tdd record --receipt` → `tdd_receipt_mismatch`/1 (existing history read → `tdd_invalid_phase`). | [project.md](project.md#strict-json-and-exit-classes) | CLI probes for each caller/input |
| I11-JSON-03 | I11-R3 | Representative committed records (measured max depth ≤5) parse under 128. | [project.md](project.md#strict-json-and-exit-classes) | fixture regression test |
| I11-CLI-01 | I11-R4 | `run init/check/save/status/reconcile` without `--run-id` exits 2 with a usage diagnostic; `run init` also supplies `--objective`. | [product.md](product.md#requirements-and-scenarios) | `test/run_state.rs` CLI exit tests |
| I11-CLI-02 | I11-R4 | Other required-option errors keep their existing classes. | [project.md](project.md#compatibility) | existing CLI tests |
| I11-RCP-01 | I11-R5 | Stale old-style and same-pid temp names do not block publication; a different temp name is used. | [project.md](project.md#receipt-temp-and---repo) | `src/receipts.rs` `#[cfg(test)]` publication tests |
| I11-RCP-02 | I11-R5 | Temp is removed after success, write/sync failure and hard-link failure; `create_new` retries are bounded. | [project.md](project.md#receipt-temp-and---repo) | `src/receipts.rs` injected-error unit tests; Linux-only evidence |
| I11-RCP-03 | I11-R6 | `--repo` is validated before receipt existence; existing directory required; missing/regular-file exits 2; both-missing test; path resolution stays cwd-based; absolute external receipts remain valid. | [product.md](product.md#requirements-and-scenarios) | receipt verify repo tests |
| I11-REG-01 | I11-R7 | No CLI flag/field, no `run.json`/`events.jsonl`/receipt schema change, no new dependency. | [product.md](product.md#acceptance-criteria) | schema fixtures + dependency diff |
| I11-REG-02 | I11-R7 | OpenSpec facade/parity unchanged; strict parity passes. | [project.md](project.md#compatibility) | `PENTAPRO_PARITY_STRICT=1 cargo test --test parity` |
| I11-REG-03 | I11-R8 | Linux/macOS/Windows jobs pass; Windows journey is executed; unavailable runner blocks acceptance. | [proof.md](proof.md#limits) | CI matrix + Windows log |
| I11-SPEC-01 | I11-SPEC | Five pillars and this matrix are reviewable; no implementation before PASS. | [process.md](process.md#spec-review-gate) | `factory-spec` report |

## Out of scope

Engine `events summary` branch tolerance is not in I11; it would supersede
accepted I6-EVENT-01/I6-EVENT-23 and requires a separate supersession change
with explicit developer authorization. I12 owns race/TOCTOU, `TX-09`,
multi-file/power-loss durability and concurrent-swap tests. Release/tag/deploy,
advisory feed, differential-oracle re-execution and host/model trials are
outside I11.
