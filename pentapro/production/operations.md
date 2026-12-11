# PRODUCTION — adoption and recovery

Status: accepted scoped baseline, 2026-11-22.

At the 2026-11-22 baseline, bundle 2.0.0 contained Setup PentaPRO 2.0.0, PentaPRO 4.0.0, Software Delivery 2.0.0, Software Factory 1.0.0 and UI Design 2.0.0. The current bundle is 3.6.x with 27 skills; the [collection catalog](../../README.md#available-skills) owns current versions and supported installation routes.

Adopt updates deliberately at project scope. Preserve customized guidance/profiles, logs, historical records, active contracts and staged selections. Map prior work into native records with provenance rather than fabricating a baseline. No global tool uninstall, hooks, permission weakening or application deployment is part of this migration. See the [adoption guide](../../docs/native-sdd-migration.md).

Archive uses the developer's local date and refuses collisions. Reconcile actual source/target/effect state before resuming interrupted consolidation, archive or publication. Cancelled changes preserve partial effects/recovery decisions, never silently promote abandoned intent or roll back source. Publication failure preserves successful local work. Merge, deployment, release, force push and rewriting history retain their own authority.

Collection-local installed copies/profiles have been reconciled with source; former empty planning scaffolds remain dated history and former local workflow copies were moved outside discovery. Other consuming projects are outside this accepted change's scope. Runtime discovery and application-specific checks remain adoption requirements where applicable.


## Engine I1 operation

Build and run the local Engine using the Rust commands in the [repository README](../../README.md#pentapro-engine-10-candidate). The first increment targets observed Linux behavior; other platforms and hosted CI remain unverified. Managed files are preserved, and interrupted lock/staging state requires inspection. Installation/removal does not migrate or delete project records. [Operating contract](../changes/archive/2026-11-26_engine-foundation/production.md).


## OpenSpec read compatibility I2

The [accepted operating contract](../changes/archive/2026-11-27_openspec-reading/production.md) covers the local offline read-only slice. Evidence is limited to Linux and exercised cases; other platforms and complete compatibility are not certified. The CLI may read content outside the project via an explicitly selected capability directory symlink, matching the observed OpenSpec behavior; evaluate project trust before use.


## OpenSpec validation I3 operation

`pentapro compat openspec validate` is synchronous, offline and read-only; it performs no install, global config, self-update, analytics, model call or process spawn. An explicitly selected capability-directory link may read content outside the project, so use trusted projects or host filesystem isolation. Failures identify a remediable issue; the user edits files and retries. Linux and the exercised Node/version matrix are the only evidence; other platforms remain unverified. See the [accepted operating contract](../changes/archive/2026-12-02_openspec-validation/production.md).


## Stores and worksets I4 operation

The slice stays offline, local and deterministic. Git is optional for read-only roots and `--no-init-git`; default `store setup` requires Git identity and creates only its own scoped initial commit. No global config, shell profile, skill bundle, agent file or unrelated repository content is modified. Shared-state writes use advisory locks and atomic replacement; a refusal leaves the tree unchanged, and interrupted lock or staging state requires inspection. Linux is the exercised platform; Windows/macOS rules are modeled only. See the [accepted operating contract](../changes/archive/2026-12-04_engine-stores-worksets/production.md).


## Extended parity I5 operation

Completion install/uninstall writes a marked script and edits the user's shell profile; global `config` writes to the XDG config path with mode 0600; skills-only `init`/`update` write project skills and the bounded global side effects (`projects.json`, profile migration); `workset open` launches an external editor/agent and writes a `.code-workspace` when required. Only Linux has been exercised. Residual limits: prompt rendering is not byte-identical to the pinned oracle (I5-D-05), metadata-to-open TOCTOU remains, and `cargo audit` was unavailable. See the [accepted operating contract](../changes/archive/2026-12-05_engine-extended-parity/production.md).


## Task state, events, receipts and TDD I6 operation

I6 stays local, offline and deterministic. `run snapshot/init/check/save/status/reconcile` manage the v1 run record; `task` manages `plan.json`; `events` appends and summarizes `events.jsonl`; `receipt exec/verify` runs one explicit argv and publishes a v1 receipt; `tdd` appends `tdd.jsonl`. All cooperating writers share `.run.lock`; stale locks, truncated JSONL and receipt mismatches are reported, never automatically repaired. Receipts are published by hard link and never overwritten; the child's effects are caller-owned and not sandboxed. Only Linux was exercised; macOS/Windows process-group and path behavior is modeled only. Accepted inherited limits remain: `receipt verify --repo` is accepted without being used, the receipt temporary name is deterministic, `strict_json` recursion is unbounded, a missing `--run-id` reports exit 1 in `run check/status` instead of the usage class 2, and human error paths lack dedicated tests. See the [accepted operating contract](../changes/archive/2026-12-07_engine-task-state/production.md).

## Approved closeout I7 operation

I7 stays local, offline and deterministic. `change approve|cancel` writes immutable approval records; `change consolidate|archive` validates a strict plan, hashes, declared IDs and links, applies through a journal with backups and reports `uncertain` on interruption; `closeout recover --transaction ID --action rollback|complete` acts only on that transaction under the same approval; `closeout status` exits 0 with findings while `closeout reconcile` exits 1; `delivery plan|record|verify` derives the authorized plan, appends canonical observations and fails closed on missing authority, stale snapshots, unverified remotes or non-success CI. Backups, journals and ledgers are retained as evidence and never auto-cleaned. Paths stay inside the project; symlinked, hard-linked and non-regular managed files are refused. Only Linux was exercised; remote truth, CI truth and deployment remain external. See the [accepted operating contract](../changes/archive/2026-12-08_engine-approved-delivery/production.md).

## Host/setup/bundle/lessons/profile/metrics I8 operation

I8 stays project-scoped, offline and deterministic. `host inventory|diagnose`, `bundle inventory|verify`, `lessons check|candidates`, `profile resolve` and `metrics summarize` are read-only; `setup plan` validates without writing; `setup apply` and `setup recover` write only the run-local journal/authorization/backups and the declared targets; `metrics record` appends to the run-local ledger. Every path is resolved from the Git root, contained in the project, and refuses symlinked, hard-linked or non-regular managed files. Exit classes are 0/1/2 with native JSON envelopes and no ANSI. Limits: no host discovery, model call, network, telemetry, license interpretation or Git mutation; no multi-file power-loss durability; Linux only. See the [accepted operating contract](../changes/archive/2026-12-09_engine-host-automation/production.md).

## Full parity, cross-platform and 1.0 readiness I9 operation

I9 stays offline and deterministic. Archive mutations share the I6 exclusive lock and journal every transaction under `.pentapro/archive/`; `archive recover --transaction <id> --action rollback|complete` is the only recovery path and no automatic repair exists. Release evidence is produced locally: `scripts/engine/release_manifest.py` writes the binary, `manifest.json`, `dependency-licenses.json`, CycloneDX 1.5 `sbom.cdx.json`, `THIRD-PARTY-NOTICES.md` and `SHA256SUMS`; `scripts/engine/perf.py` measures the recorded budgets on a generated corpus. Native certification covers Linux x86_64 (`ubuntu-24.04`), macOS arm64 (`macos-latest` with an `arm64` assertion after the hosted runner rejected the `macos-14` label) and Windows x86_64 (`windows-2022`); POSIX differential suites run on Linux/macOS only and Windows uses native journeys. Residual limits: archive planning is not separately measured (`I9-PERF-07`), no dependency advisory database review was completed (`I9-BOUND-12`), the version gate stays blocked (`I9-REL-01`), Windows hard-link counting is a no-op and process-tree cleanup is `child.kill()` only, and the macOS channel is source/Cargo plus unsigned CI artifacts unless signing is separately approved. Installing a release, publishing to a registry, merging, tagging and deploying remain separate authority. See the [accepted operating contract](../changes/archive/2026-12-10_engine-full-parity/production.md).


## 1.0 readiness operation I10

Advisory review: clone a pinned `rustsec/advisory-db`, pass `--db-commit` and keep the JSON as evidence; a missing, empty or malformed database exits 2 and never leaves a stale pass. The CLI is covered by a `main()` regression test, including help/parse and stale-output removal. Performance: run `perf.py` against the release binary; planning needs `strace`, and a missing or denied tracer records `not_measured`. Distribution: the CI smoke installs a distinct previous artifact, upgrades to the candidate, rolls back with a hash check, removes the binary and asserts project data survives. Version `1.0.0` is a candidate; tagging, releasing and deploying remain separate authority. Limits are unchanged: Linux/POSIX timing, no exploitability or legal ruling, and no signed-package verification.

## Post-I10 reconciliation operation

Run the advisory command with `--help` before relying on it, then rerun the pinned database and compare `status`, `findings` and `database_commit`. The summary helper (`run_events.py summary`) is read-only and may read an archived run after its branch is merged or deleted; `append` still refuses a branch change. Collection maintenance updates `skills/pentapro-engine`, bumps the skill and plugin patch versions, refreshes `.agents/skills/pentapro-engine` and verifies with `package_plugin.py --check` and `scripts/verify.sh`. See the [reconciliation run](../../docs/agents/runs/engine-i10-reconciliation/run.json).

## Transaction assurance operation I12

Recovery stays explicit: inspect the journal and any stale `.run.lock`, then run exactly one `closeout recover` or `setup recover` action. Setup recovery requires the original `--authorization` file whose hashes match the journal. A crash can leave `.pentapro-tx-<hash>.tmp` in a target directory; explicit recovery removes it only when its bytes equal the planned `after` hash and, for the two-link state, the target is the same inode with the same bytes. A mismatched temp is refused and left for inspection; do not delete it blindly. A journaled `skipped` setup target is never removed or rewritten by rollback. A `create`/`move` on a filesystem without hard-link support fails closed with `io_error`; move the project to a supported filesystem or use a new plan. `setup recover complete` re-verifies the journal and fails on a declared-target drift instead of overwriting it. Limits: per-file atomicity, no multi-file or power-loss claim, no Windows directory-entry durability claim, and no stale-lock aging. See the [accepted operating contract](../changes/archive/2026-12-11_engine-transaction-assurance/production.md).
