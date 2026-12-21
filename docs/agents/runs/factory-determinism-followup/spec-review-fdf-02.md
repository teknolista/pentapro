# Specification delta review `fdf-spec-02`

- Invocation: `fdf-spec-02`; run: `factory-determinism-followup`; record `docs/agents/runs/factory-determinism-followup/run.json` v3; input fingerprint `1bf84c6426040567998f1791dda36ad1ae548373373a5eeb9f1bf15884fedb47`.
- Reviewed contract/source snapshot: HEAD `6343159e895b201deda7b6661181b56ab41f5156`; `pro5 run scope --project . --json`: all `1bf84c6426040567998f1791dda36ad1ae548373373a5eeb9f1bf15884fedb47`, source `a5c30763829b60d820ccf3c26a6cb21b5a2636e04496efc0e3ddd7c7df4d9f2d`, change `a897d08318603d742cd5bf2cf89ed8280928ef7bb45d9093b40e0288547f28ef`.
- Contract hashes: `change.md 145df86356623405fa926f981a44fa555e1aa652de0cab56855810e156d4814e`, `process.md 1a4fb37a37d24722d66a5991014c915b25dc416f60b910c7e582ffe2789244fb`, `production.md 277f321129f2cfde6be99d32b5a3e9f34bd3c67db8f4fe06c9db70098cf0066d`, `product.md 6eeb5ac72737bac8e20cf91d25f9cfe5f6506dca25f0e9fdc9b4dcba2764ec88`, `project.md 1e768039d6294675a19aa9d7f975b68b13dea03f01dfc031d8ec83fcceb670d7`, `proof.md f539ad2533d968dfc13ab4cbf107c0771d76ddeee2e34479c9b4e89f4f7741e9`; `review-response-dispositions.md 22dc6e6a6905db21039657df325572d912e512f0f4d09547d3c73743608437fb`.
- Verdict: **PASS WITH NOTES — no blocking specification findings.** No project files other than this report were edited by the role.

## Resolution of `fdf-spec-01`

- **B-01 resolved.** FDF-R3/S3, `project.md` and the dispositions now scope local/noninteractive wording to native specification commands and local deterministic automation, name native exceptions (`receipt exec` trusted caller-authorized argv/caller-owned effects; `quiz publish` uses `gh`/GitHub outside `--dry-run`), and state compatibility-facade interactive prompts, editor launch and network operations. Rule, docs and planned README/token assertions agree.
- **N-01 resolved.** `proof.md` maps invalid ID, traversal, symlinked/non-directory run and `docs/agents/runs` root components, symlinked/non-regular `run.json`/`events.jsonl`/`metrics.jsonl`, identity mismatch, subdirectory walk-up, existing valid JSON/human report, exit 1/empty stdout and no external-content leak. POSIX-only `test/compat.rs` coverage and Windows compile/clippy runtime limitation are explicitly recorded in `proof.md`/`project.md`.
- **N-02 resolved.** FDF-R4/S4, `project.md`, `production.md`, dispositions and `proof.md` now specify Git index membership with preserved working-tree bytes, untracked refusal before output creation, ignored exclusion, staged baseline fixture, meaningful source-symlink/required-resource controls and explicit untracked/ignored/staged tests.
- **N-03 resolved.** `project.md` defines PATH precedence (`path_prefix` → default-host stub directory → base PATH), `make_tool_bin(..., replace_path=True)` stub inclusion and a dedicated simulated Linux/x86_64/glibc control; `proof.md` checks explicit refusal overrides and the default-stub control.
- **N-04 resolved.** `project.md`/`proof.md` require a concise package-local `penta-pro` rule without escaping links; standard Pro5 operations are separated from optional Engine approval/plan closeout commands for native six-file projects, with token/ownership/eval checks planned.
- **N-05 documented.** Residual same-class in-process executable-write risk in other test binaries is explicitly accepted/documented in `project.md` and `proof.md`, not widened.

## Non-blocking delta note

- **NB-01 — Align abbreviated `change.md` test sentence with the expanded proof matrix.** `change.md:9` still says tests cover "traversal, external symlinked run dir, symlinked events file, non-regular file, mismatched identity and the existing valid report", while `proof.md:7` now covers the fuller FDF-S1 matrix (invalid ID, runs-root symlink/non-directory, all three record/events/metrics files, subdir walk-up, human report). The normative requirement already enumerates the full negative scenarios and proof owns the detailed check mapping, so this is editorial only; synchronize the sentence during implementation/consolidation if desired.

No new blocking or further non-blocking findings.

## Checks and gaps

- Read-only baseline checks: `pro5 run scope --project . --json`; `git rev-parse HEAD` / `git status --porcelain=v1`; `python3 scripts/package_plugin.py --check` (metadata checked); `python3 scripts/validate_collection.py` (0 issues across 1117 Markdown files); `python3 scripts/check_script_inventory.py` (55 in-scope files classified).
- Reviewed all six active contract files, updated dispositions and prior report; no implementation tests or new-behavior gates were run because dependent implementation remains held. No contract/source/test/run-record files were edited by this role.

## PDSA summary

- **Plan:** Verify B-01 and N-01..N-04 were corrected in the six-file contract and dispositions; check for new blocking ambiguity before releasing implementation.
- **Do/Study:** Confirmed all cited corrections are consistent across change/product/project/production/proof/dispositions and matches baseline source behavior; only the abbreviated test-list sentence remains as an editorial note.
- **Act:** Return **PASS WITH NOTES** to unblock tests-first implementation and independent verification/review. No new lesson identified (prior `fdf-spec-01` lesson candidate covers the docs-claim check; LL-063 covers contract snapshot/scope verification).
