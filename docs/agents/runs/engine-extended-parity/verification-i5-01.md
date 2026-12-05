# Verification — I5 `engine-extended-parity` (integrated snapshot)

- Invocation: `verify-i5-01` (attempt 1)
- Run: `engine-extended-parity`; packet says record version 16; `run.json` on disk was observed at `"record_version": 15` while I verified (the orchestrator owns the bump). Gate `G-VERIFY` was `pending`, task `verification` `running`.
- Input snapshot (packet): `09913d4f651919dcb9a9bcb9da3b906bf57489ee4b0fac53487c29cbf54ef68b`
- Observed snapshot: **`09913d4f651919dcb9a9bcb9da3b906bf57489ee4b0fac53487c29cbf54ef68b`** recomputed with `.agents/skills/software-factory/scripts/run_state.py snapshot` before and after my reads/runs (identical); `git status` was byte-identical before and after.
- Observed HEAD: **`ea118a7a9e9f7dcad876516be60bf35c634f5558`** (matches packet and `run.json`).
- Observed engine binary: `target/debug/pentapro`, SHA-256 `32123127036514a14d2fea74a386f0db03df9ce091a9677c360c0d652290bcaa`.
- Mode: read-only for project source, tests, contract and Git index. This report is the only project write; the `AGENTS.log` prompt append happened before verification. No commit, stage, archive or network action.
- Events: `verify-i5-01` `dispatch_requested` + `dispatched` are present in `docs/agents/runs/engine-extended-parity/events.jsonl` with input snapshot `09913d4f…` and my session id `ses_db9cb8e5fffeUcw1cF7aTozsNi`; this role does not append shared events.

## Verdict

**fail** — G-VERIFY should not pass on this snapshot. The required commands all pass and most of the matrix behaves as contracted, but `init` (and the `update` writer that shares the same operations seam) **follows symlinks and writes through them**, including writing outside the selected project root while reporting success. The pinned oracle refuses a symlinked managed directory and replaces a symlinked managed file instead of following it, and the reviewed contract explicitly requires managed-path refusal and no writes outside the project (see B1). Everything else found is non-blocking.

## Blocking finding

### B1 — `init` follows symlinked managed paths and writes outside the project

Contract breached:

- `pentapro/changes/engine-extended-parity/proof.md:10` — "Init/update mutations are safe: preserved bytes, plan/apply equality, **managed-path refusal**, bounded global side effects, no network/prompt in dry run."
- `proof.md:89` (section D) — security cases must cover "**Symlinked/non-regular managed paths, escaping links**, traversal/control characters…".
- `project.md:111` — "All writes go through managed-path guards (**symlink/non-regular refusal**), atomic rename…".
- `project.md:127` — "Init/update preserve unrelated files and **refuse paths outside the project; symlinked managed paths are refused**."
- `production.md:83` — "Symlinked or non-regular managed paths are refused; **links that escape the project are not followed for writes**."
- `product.md:84` (I5-R27) — "Project mutations stay within the selected root… Symlinked managed paths are refused as accepted in I4."
- Matrix `I5-INIT-12` / `I5-TOOL-03` expect the pinned shared-skill install behavior.

Implementation cause: `src/compat/integrations/plan.rs:101-106` (`RealOps::write_file`) calls `fs::create_dir_all(parent)` then `fs::write(path, …)` with no symlink/non-regular preflight; `src/compat/integrations/skills.rs:277,341` and `src/compat/integrations/init.rs:784,880,1030` use it. `fs::write` follows both symlinked file targets and symlinked parent directories. The `Ops` abstraction has no guard hook, and no new test covers it (`test/integrations.rs` has no symlink case).

Reproductions (isolated `/tmp/opencode` trees, `CI=1`, isolated `HOME`/`XDG`):

1. Directory escape — `/tmp/opencode/verify-i5-01-symlink`:
   - fixture: `proj/openspec/{specs,changes}` present, `proj/.agents -> /tmp/.../outside`.
   - oracle `init --tools agents --scope project`: **rc=1**, wrote nothing into `outside/`, message `Path is outside the allowed directory: …/proj/.agents/skills`.
   - engine `init --tools agents`: **rc=0**, printed `OpenSpec Setup Complete`, and created `outside/skills/{openspec-propose,…,openspec-explore}` plus `outside/skills/.openspec-target`.
2. File escape — `/tmp/opencode/verify-i5-01-symlink2` / `-symlink3`:
   - fixture: `proj/.agents/skills/openspec-propose/SKILL.md -> /tmp/.../outside-skill.md` (9 bytes `ORIGINAL`).
   - oracle: rc=0, **replaced the symlink with a regular 16 637-byte file**, external target still `ORIGINAL`.
   - engine: rc=0, **left the symlink and overwrote the external target** with 16 637 bytes of skill text.
3. The engine also writes through a project-internal symlinked managed path (no refusal), contrary to "symlinked managed paths are refused".

Impact: an untrusted or accidental symlink inside a project can redirect `init`/`update` writes to arbitrary writable paths while the command reports success; the differential harness cannot catch this because real `init`/`update` mutations are not compared — only `update --dry-run --json` is.

Recommended correction (implementer, separately scoped): preflight every managed write path (final component and parents) with `symlink_metadata`, refusing symlinked/non-regular components or replacing managed file symlinks with an atomic rename, matching the pinned containment behavior; add negative tests for both directory and file symlinks and rerun the suites and differential.

## Required commands — actual results

Environment: Linux (host `black`), `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Python `3.12.6`, Node `v26.14.0`; pinned oracle `/tmp/opencode/openspec-oracle` at `f1cd852f4edce22b8df9548a4df889172ca8ff25`, clean `git status`. Raw logs: `/tmp/opencode/verify-i5-01-cargo.log`, `/tmp/opencode/verify-i5-01-diff.log`, `/tmp/opencode/neg{1,2,3}.log`, probe fixtures under `/tmp/opencode/verify-i5-01-*`.

| Command | Result |
|---|---|
| `cargo fmt --all --check` | **pass** (rc 0; 1 s) |
| `cargo build --locked --offline` (extra, for the binary) | **pass** (rc 0) |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | **pass** (rc 0; warm cache, zero diagnostics, `-D warnings`) |
| `cargo test --locked --offline` | **pass** — **453 passed, 0 failed** across 12 targets: main 196, cli 12, compat 28, completions 10, config_profile 6, integrations 102, store_mutate 32, store_setup 23, version 7, view 10, workset_open 10, worksets 17 |
| `python3 test/differential.py target/debug/pentapro /tmp/opencode/openspec-oracle/bin/openspec.js "$(command -v node)"` | **pass** — rc 0, **322 PASS / 0 FAIL**, 232 s. Identity printed: oracle commit `f1cd852f…`, CLI `ca136f0e…`, dist `a2d0f750…`, lock `4fa83735…`, Node `v26.14.0`, engine `32123127…` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/validate_collection.py` | **pass** — `485 Markdown files, 1591 local links/anchors, 26 version checks, 0 issues` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/run_skill_evals.py --check-cases` | **pass** — `Validated 20 evaluation cases.` |
| `PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_script_inventory.py` | **pass** — `OK: 56 in-scope files classified in docs/script-inventory-manifest.json` |
| `git diff --check` | **pass** (rc 0). Note: the new I5 files are untracked, so `git diff --check` does not inspect their whitespace; `cargo fmt` covers the Rust files |

Harness negative controls (unmodified oracle): wrong oracle (`/bin/true`) → exit 2; missing engine path → exit 2; directory passed as engine → exit 2 (`expected regular executable/file`). `cargo audit` is not installed, so no advisory claim is made (as `proof.md:153` requires).

## Matrix families — evidenced vs gaps

Evidence classes: **D** = differential case this run; **T** = Rust test this run; **P** = my independent oracle probe this run; **G** = gap.

| Family | Evidence | Gaps |
|---|---|---|
| View (`I5-VIEW-01..24`) | T `test/view.rs` (10): empty, mixed summary/sections/bars/workflow, dot-dir inclusion + archive exclusion, ratio/name ordering, recursive spec discovery with dir-symlink skip, workflow states/skip/warnings/sanitization, `--store` banner, failure channels (`--json`, extra arg, unknown flag, missing `--store` value, `--store-path`), `--no-color` piped. D `view/mixed`, `view/empty`. P: dot-directory fixture (`Draft Changes … ○ .hidden-dot`) and `view --json` / `view --store-path` are **byte-identical to the oracle** (stdout, stderr, exit 1). | No TTY color test (`I5-VIEW-20`; only piped/no-color), no late-failure partial-stdout test (`I5-VIEW-21`), no explicit no-write assertion (`I5-VIEW-22`), declared-pointer/global-`defaultStore` precedence (`I5-VIEW-04`) only via I4 `root.rs` tests |
| Completion generate (`I5-COMP-01..10`) | T `test/completions.rs`: four shells generate engine trees, case-insensitive shell, unsupported messages; hidden commands absent by construction from the pinned registry asset. P: `generate` not byte-compared by design (I5-D-11). | Shell-detection precedence (`I5-COMP-03`) not directly tested (code exists, no test); no automated bytes/content assertion against the registry beyond marker presence |
| Completion install/uninstall (`I5-COMP-11..24`) | T: zsh OMZ target + rc skip, bash `OPENSPEC_NO_AUTO_CONFIG` + uninstall, fish backup/uninstall, uninstall requires confirmation outside TTY. P (isolated HOME): bash install block is **byte-identical to the oracle except the declared target name** (`pentapro` vs `openspec`) and the omitted Node debug line; reinstall is a no-op; `uninstall --yes` restores `.bashrc` exactly (`# user rc`); file modes follow umask like the oracle; PowerShell install creates `~/.config/powershell/PentaproCompletion.ps1` + profile block and succeeds. | **PowerShell install/uninstall has no automated test** (`I5-COMP-14`, PS half of `-19`, `-24`; verified only by my manual probe); `--verbose` untested; half-marker behavior differs — see N3 |
| `__complete` (`I5-COMP-25..30`) | T types/changes/specs/schemas/archive + invalid/outside project. P: `CHANGES`, `Specs`, `archived-changes`, `bogus` **byte-identical** to oracle (case-insensitivity, rc 0/0/0/1). | Dot-dir exclusion for archived changes (`I5-COMP-26`) not separately asserted |
| Version / install (`I5-VER-01..06`, `I5-INST-01..04`) | T 7 tests (JSON mapping, disabled check, install validation + refusal, native version, Commander exit). D `version/human`, `version/json`, `version/check`. P: `version --json --check` matches the oracle after the declared I5-D-12 normalization; oracle `source`→engine `standalone`, location normalized; `install latest` and `install v9.9.9-rc.1` → rc 1, no stdout, refusal message, and a fresh `HOME` stayed empty (no partial write). | Oracle `install` was intentionally not run (would attempt download); no `strace`/DNS-level assertion, so "no network" rests on code inspection plus no-side-effect checks |
| Config / profiles (`I5-CFG-01..10`) | T 6 tests (path/defaults, get/set coercion/order/mode, invalid/unknown/unreadable, unset/reset/profile, edit refusal/scope, list JSON order). D `config/path`, `config/list-json`. P: `set telemetry.enabled false`, `get telemetry`, `list --json`, `profile core` **byte-identical** to oracle; `reset --all --yes` bytes identical (`{"featureFlags":{},"profile":"core"}`), mode 600 vs oracle 664 as declared; `config edit` refuses rc 1. | `config set` type error text differs — see N5; `config reset` cancel exit 130 is covered only by unit test, not differential |
| Init (`I5-INIT-01..22`) | T ~20 (flags, structure/anchors, skills/links/target, global-scope refusal before mutation, env scope, none, unknown/retired, file target, config preserve, language, Copilot opt-in/out, legacy markers/`AGENTS.md`, pointer repos, known-project write, output variants, migrations). P: `init --tools claude --scope project --profile core` output and tree are **byte-identical to the oracle except the declared router-skill omission** (6 vs 7 skills; config bytes, `.openspec-target` `claude own-files\n`, relative links all equal). | **B1 symlink containment**; `I5-MIG-01` Kimi/Codex/Antigravity roots implemented (`legacy.rs:32-35`) but only Devin/Windsurf is tested; `I5-INIT-20` pins "7 skills" although the approved I5-D-03 omission makes 6 — see N2 |
| Update / plan (`I5-UPD-01..17`, `I5-PLAN-01..09`) | T ~25 (requires project, `--json` requires dry-run, restore/no-op/drift, dry-run no write, no tools, plan shape/key order/comparator, notes, failures exit 1, tilde path, profile migration ×4, retired/commands/drift, PTY moves). D `update/dry-run-json` (router entries normalized per I5-D-03). | Real `update` on an oracle-initialized tree differs because the engine deletes the upstream router skill — see N4; no real-update differential |
| Tool catalog / assets (`I5-TOOL-01..05`) | T `catalog_has_87_pinned_tools`, universal `agents` target, no instruction files, adapter cleanup. Independent hash check: integrations manifest lists 30 files, **30/30 SHA-256 match**, no extra files; completion manifest registry hash matches `c58d3c5e…`. | Capture command/Node version are not persisted in the run record or manifest — see N6 |
| Migrations / drift / retired (`I5-MIG-01..02`, `I5-DRIFT-01..02`, `I5-RET-01`) | T: edited shared skill overwritten/reported, user-owned copy preserved, generated command deletion only when unchanged, legacy marker/`AGENTS.md` cleanup, retired `amazon-q` error + edited-file preservation. | `I5-MIG-01` Kimi/Codex/Antigravity untested; escaping-link migration case untested |
| Env / known projects (`I5-ENV-01..06`) | T: global paths, platform model (Linux/macOS/Windows unit tests in `env.rs`), `projects.json` raw-entry retention/`gone` drop/oversize/control filter, global-scope refusal. Codes match `known-projects.ts` in the contract review. | Sort uses UTF-8 byte order vs JS UTF-16 code units for non-BMP entries — see N7; real-TTY predicate variants only unit/PTY-tested |
| TTY store/workset (`I5-TTY-01..12`) | T (PTY via `script`): store setup summary/decline/accept-defaults/Ctrl-C 130, register conversion decline + no writes, remove registry-first + unknown-id pre-prompt, workset wizard save-before-open-now decline, known-but-disabled CLI tool accepted, remove confirmation, Ctrl-C 130 without mutation | Rendering/redraw not byte-equal by design (I5-D-05); store `--yes` bypass and nested-store safety partially via non-PTY tests |
| `workset open` (`I5-OPEN-01..11`) | T 10: JSON refusal before reads, `--tool` precedence/unknown/disabled, skip members + primary reassignment, missing/all-missing without fallback, workspace bytes/mode/path, open-now selection, child exit codes without banner, parent survives Ctrl-C and child receives the signal (`HandoffGuard` uses caught handlers, reset on exec — `interactive.rs:103-124`) | CLI-agent opener gate (`OPENSPEC_ENABLE_CLI_AGENT_OPENERS`) not directly tested; member-folder non-write asserted by snapshots only in specific tests |
| Human/JSON sweep (`I5-HUMAN-01..06`, `I5-BOUND-01..04`, `I5-ERR-01..02`) | T exact init/update/plan/config lines; D version/config/view; P bash install lines, version JSON, view channels, `feedback` → exit 2 | Spinner byte behavior not compared (normalized); `I5-ERR-02` alias `unsupported_workset_open` removal covered by tests/absence |

## Declared divergences I5-D-01..15 — checked

| ID | Observed | Evidence |
|---|---|---|
| 01 | `version --check` returns `disabled`, no self-upgrade | code `version.rs:51-72`; D `version/check`; P JSON+check |
| 02 | `install` refuses after shape validation, no download/write | T `install_validates_then_refuses…`; P fresh HOME empty, rc 1 |
| 03 | Global scope refused; project default; router omitted from project sets | T env/flag/saved scope; P `init --scope global` rc 1 before mutation; P 6-vs-7 tree diff |
| 04 | No telemetry/tip (`completionTipSeen` write) | P oracle telemetry note absent from engine; `resolver.rs` comment; no implicit global write in `__complete` outside project |
| 05 | Prompt content-equivalent, not byte-identical | PTY tests normalize; `interactive.rs` documentation |
| 06 | `config edit` → `unsupported_editor_launch` behavior (human text) | P rc 1 `Error: Launching an editor is not supported…`; T |
| 07 | Windows/macOS modeled only | `env.rs` unit tests for three platforms; no runtime |
| 08 | `feedback`/experimental/OPSX/schema CRUD outside I5 | P `feedback` → rc 2 facade refusal; T unknown commands |
| 09 | Deterministic comparator | T `plan.rs:701`; plan order normalized in D, view text not normalized |
| 10 | Interactive `workset create --tool` known-only | T `interactive_create_accepts_a_known_but_disabled_cli_agent_tool` |
| 11 | Engine-native completion scripts (no byte-equality) | T generation; P install/targets; diff shows only target-name/comment identity, as intended |
| 12 | Version maps to `standalone`/null manager, native `0.1.0` | D; P JSON diff after declared normalization; T |
| 13 | Global config atomic 0600, content pinned | P mode 600 vs 664, identical bytes; T mode/key order |
| 14 | No `openspec` shim; footer text literal | No shim installed by any code path; completion scripts target `pentapro`; footer literal in `view.rs:19` |
| 15 | Node first-install debug line omitted | P oracle prints `Unable to read existing completion file… ENOENT`, engine does not; D normalization comment |

## Non-blocking findings and gaps

- **N1 — Stale/inconsistent contract status metadata.** `oracle-matrix.md:3` says "spec review and behavioral capture pending"; `project.md:7` says capture "remains a G-IMPL prerequisite"; `process.md:39` says `I5-P4 … Awaiting developer approval` although `run.json` records developer approval on 2026-12-05; `process.md:43` repeats `I5-P7` as `Pending` next to the `Done` row; `process.md:53` leaves G-IMPL `Pending` while `proof.md:20` marks it **Passed**. `run.json` on disk was `record_version: 15` while the packet said 16. These do not change behavior but make the ledger unreliable; the owning orchestrator should reconcile them.
- **N2 — `I5-INIT-20` contradicts I5-D-03.** The row pins `7 skills in .agents/skills/`; the approved router omission yields 6 (oracle prints 7, engine 6). Everything else in the human output matches byte-for-byte. Update the row or the decision text.
- **N3 — Half-marker completion install loses the manual instructions.** With `# OPENSPEC:START` and no end marker, the oracle prints `Unable to configure .bashrc … Found start: true, Found end: false` plus a "To enable completions, add the following…" block while still installing the script (rc 0). The engine installs the script and prints only `✓ Completion script installed successfully for Bash` (`configure(...).unwrap_or_default()` at `install.rs:414`, `print_outcome` at `:498-535`). `I5-COMP-18` says "print manual instructions". Repro: `/tmp/opencode/verify-i5-01-probe/half-*`.
- **N4 — Switching a project from upstream to the engine deletes the router skill.** On an oracle-initialized project, oracle `update` prints `✓ All 1 tool(s) up to date (v2.2.0)` / `Use --force…`; engine `update` prints `Updating 1 tool(s)… Removed: 2 skill directories (deselected workflows)`. This follows from I5-D-03 but is a migration hazard not called out in the divergence text, and real `update` output is not differential-covered. Repro: `/tmp/opencode/verify-i5-01-updcmp`.
- **N5 — Config type-error text diverges.** `config set featureFlags.foo --string bar`: oracle `Error: Invalid configuration - featureFlags.foo: Invalid input: expected boolean, received string`; engine `…: Expected boolean`. This falls under the allowed "parser/library-detail" normalization but is not declared as a divergence and no differential case covers it.
- **N6 — Capture provenance is incomplete.** Both manifests record package/version/commit, but the capture command and Node version required by `proof.md:112` are not stored in the manifest or the run record (Node `v26.14.0` appears only in spec-review reports). Hashes verify now, so the pin is checkable; provenance is not.
- **N7 — Known-project sort is byte order, not UTF-16 code units.** `src/compat/integrations/mod.rs:407` `kept.sort()` orders UTF-8 bytes; the matrix says "code-unit sorted". Identical for BMP paths, different for non-BMP. Non-ASCII collation is disclaimed generally, but this row names code units.
- **N8 — Design/implementation drift.** `project.md:43-44` lists `schema_status.rs` and `ordering.rs`, which do not exist; the behavior lives in `view.rs`/`integrations/mod.rs`. `production.md:6` says Rust `1.100.0`; observed `1.100.1`.
- **N9 — Differential breadth.** `test/differential.py` contains **9 I5 comparisons** (`view/mixed`, `view/empty`, `version` human/json/check, `config/path`, `config/list-json`, `update/dry-run-json`, plus the workset/open JSON-refusal assertion), not the approximate family counts in `proof.md:41-58`. `README.md:52` is honest about this ("I5 read/plan families"), and targeted Rust tests carry much of the matrix, but rows such as view color/late failure, PowerShell install, shell detection and three migration roots have no executed evidence.
- **N10 — Untested environment surface** (documented limits, restated): Windows/macOS runtime, real-TTY color/rendering bytes, `cargo audit`/RustSec, capture-time Node identity. `git diff --check` does not see untracked files; `cargo fmt` is the effective whitespace check for the new Rust code.

## Security / permission / no-network evidence

- No HTTP/TCP client or registry code in `src/`; subprocesses are only local `git` (`rev-parse`, `config`, `init`), `ps` for shell detection, and the declared workset opener (`grep` over `src/`; no reqwest/hyper/ureq/curl/wget).
- `install` refusal leaves a fresh `HOME` empty; `version --check` makes no request by construction; `__complete` outside a project writes nothing.
- Global config writes are atomic same-directory temp + rename at mode 0600; observed 600 vs oracle 664 with identical bytes.
- Completion targets are static per-shell paths; `OPENSPEC_NO_AUTO_CONFIG=1` suppresses bash/zsh rc edits only (PowerShell path confirmed manually).
- `workset open` spawns only the allowlisted opener table (`openers.rs`), inherits stdio, and uses caught signal handlers so `exec` resets child dispositions (verified by test).
- **Negative:** B1 shows the project-write boundary is not enforced for symlinked managed paths, despite the contract claim.

## Claims that cannot be supported (as stated)

- "All writes go through managed-path guards (symlink/non-regular refusal)" (`project.md:111`) — **false** for the `integrations::Ops` writer (B1).
- "Init/update … refuse paths outside the project" (`project.md:127`) — **false** for symlinked destinations (B1).
- "Every **S** row … has a differential or targeted case" (`proof.md:7`) — not demonstrated: see N9 (e.g. `I5-VIEW-20/21`, `I5-COMP-14`, `I5-COMP-03`, `I5-MIG-01` roots).
- "Asset capture … record the capture command, checkout SHA and Node version in the run evidence" (`proof.md:112`) — only package/version/commit are durable (N6).
- `I5-INIT-20`'s "7 skills" — contradicted by the approved omission and the implementation (N2).
- Record version 16 in the packet — on-disk `run.json` was 15 at verification time.

## Confirmed observations (for the orchestrator)

- Snapshot `09913d4f…` and HEAD `ea118a7…` were stable before/after; `git status` unchanged; no source/test/contract edits by me.
- 453 cargo tests pass, clippy `-D warnings` clean, fmt clean, I5+regression differential 322/322, collection/evals/inventory clean, `git diff --check` clean.
- Oracle-identical behavior verified live for: view mixed/dot-dir/flags, `__complete` four types, version human/json/check (modulo I5-D-12), config path/list/set/get/profile/reset bytes, init human+tree (modulo I5-D-03 router), bash completion install/changed-block/uninstall round-trip.
- Declared divergences 01–15 are implemented as described except where N2/N3/N4/N5 note message or documentation mismatches.

## PDSA summary

- **Plan**: re-read the frozen contract and ledger, recompute the snapshot, run the eight required commands plus harness negative controls, then probe the oracle directly for matrix rows the harness does not cover, focusing on security boundaries, refusal channels and generated-asset integrity.
- **Do**: ran the commands; read `view`, `version`, `config`, `integrations`, `completion`, `workset` and `interactive` code; verified both manifests by hashing; diffed oracle and engine on view/`__complete`/version/config/init/update/completion install; constructed symlink fixtures for init/update writes.
- **Study**: all required gates pass and most behavior is exact; one blocking containment defect (B1) contradicts explicit proof/production claims and the oracle, and several evidence/documentation gaps remain (N1–N10).
- **Act**: report **fail** for G-VERIFY with B1 as the blocking finding; hand N1–N10 and B1 to the implementer/orchestrator for a bounded fix, then rerun the affected suites and this verification on the new snapshot. No contract/test/source changes made here.

## Lesson candidate (for the orchestrator, English)

- **Context**: I5 init/update adopted a filesystem seam (`Ops`) for parity work and added large integration tests, but no symlink containment case.
- **Observation**: `fs::write`/`create_dir_all` silently follow symlinks, so `init` wrote outside the project and overwrote an external file while reporting success; the oracle refused the directory case and replaced the file link. The dry-run-only differential could not see it.
- **Evidence/cause confidence**: high — two reproducible fixtures, oracle side-by-side, contract lines requiring managed-path refusal.
- **Correction/result**: none applied (verifier role); reported as B1 with a suggested guard at the `Ops` seam and negative tests.
- **Prevention**: for every new write seam, require a negative test that pre-creates a symlinked parent and a symlinked file; compare real mutations (not only dry-run plans) against the oracle for at least one fixture per mutation family; keep proof/production claims tied to an executed check.
- **Limits**: Linux only, one pinned commit; the oracle `install` path was not executed (network).

## Return

- Invocation ID: `verify-i5-01`
- Verdict: **fail**
- Blocking: B1 (symlinked managed-path writes escape the project; oracle refuses/replaces)
- Snapshot: `09913d4f651919dcb9a9bcb9da3b906bf57489ee4b0fac53487c29cbf54ef68b`; HEAD `ea118a7a9e9f7dcad876516be60bf35c634f5558`
- Written: this report only
