# PentaPRO — AI software development collection

**PentaPRO** is a collection of reusable skills for developers building software with AI coding agents. Its `penta-pro` specification skill turns intent into an actionable specification; Peer Review checks implementation against requirements and concrete evidence; Cybersecurity assesses security risks and controls across software, DevOps, and IT systems. The three UI Design skills turn requirements into web, Android and terminal interaction contracts, with authorized implementation and verification. The collection covers specification, implementation, research, testing, review, security, Git publication, production operations and agent guidance. Optional native Android implementation/test helpers and a generic PR quiz complement them; see [skill ownership](docs/reference/SKILL-ROUTING.md). Each skill can be used independently.

The collection's skill instructions and reusable artifacts are written in English. Conversation uses the developer's preferred language. For a project README, Setup PentaPRO uses the language the developer selects.

> [!IMPORTANT]
> These skills are actively maintained and evolving. They are based on my personal experience developing my own applications and may need adjustments for other projects, teams, models, and workflows.
>
> All 27 skills are distributed under the [MIT License](LICENSE), with source attribution in the [third-party notices](THIRD-PARTY-NOTICES.md).
>
> Feedback from actual use, constructive criticism, and suggestions are very welcome through [GitHub Issues](https://github.com/teknolista/pentapro/issues).

## Pro5 (1.1.2)

Pro5 is the Rust utility providing local, noninteractive native specification commands and local deterministic automation, plus an OpenSpec 2.4.1 compatibility slice. Native specification commands (`init`, `new`, `list`, `show`, `validate`) and local deterministic runtime commands are local and noninteractive; documented native exceptions are `pro5 receipt exec` (runs trusted caller-authorized argv with caller-owned effects) and `pro5 quiz publish` (uses `gh`/GitHub when not in `--dry-run`), while the compatibility facade includes interactive prompts, editor launch (`config edit`) and network operations. Its results do not establish semantic readiness or approval. The current source version is **1.1.2**; the latest published release is **1.1.0** (`v1.1.0`, Linux x86_64), whose binary predates the direct-delivery classifier correction, `audit report` terminal-status/duration fixes, metrics source/value/coverage validation and explicit `host check --templates` error handling included in 1.1.2 source. New tags/releases remain separate authority.

Increments I1–I19 are accepted and archived; the [Engine roadmap](pentapro/process/engine-roadmap.md), parity ledger and archived change/run records own their history, increments, divergences and limits. The accepted 1.0 candidate baseline added full offline OpenSpec parity, native Linux/macOS/Windows certification, per-target release builds, licensing/SBOM tooling and measured performance; the accepted 1.1.0 runtime convergence added native factory runtime commands and removed the nine Python runtime helpers. The 2.4.1 facade includes local/repository presets, dedicated store checkout bindings, project/global skill scopes, network/telemetry administration and editor launch, each with declared divergences and limits. Read parity status from the consolidated [parity ledger](pentapro/proof/parity-ledger.json) and the archived records, not from this summary. The utility identity was renamed to Pro5 by the accepted [pro5-cli-rename change](pentapro/changes/archive/2026-12-18_pro5-cli-rename/change.md), preserving skill/project/plugin/spec-path names. The current bundle statement and host-validation evidence are kept below; generated capability/release-note headings retain “PentaPRO Engine” until a separately authorized renderer change.

From the repository root, with Rust 1.100.0 and Cargo installed:

```sh
cargo build --locked
cargo test --locked
cargo run --locked -- --help
cargo install --path . --locked
```

The package builds two executables: `pro5` and the OpenSpec compatibility shim `openspec` (for example `target/debug/pro5` and `target/debug/openspec`). `cargo install --path . --locked` installs both from the same directory; keep them together so `openspec <args>` can forward to its sibling `pro5 compat openspec <args>`. The shim preserves stdin/stdout/stderr and exit status, and prints `2.4.1` for `openspec --version` / `-V`.

For example, from a writable project directory run `pro5 init`, `pro5 new my-change`, `pro5 list`, `pro5 show my-change`, and `pro5 validate my-change`. Use `--root PATH` to select a project and `--json` for versioned machine output; both options work before or after the subcommand. For these core native commands, argument errors and help use the standard human-readable CLI output even with `--json`; runtime-family usage errors follow the JSON/help contract documented below. Initialization preserves existing managed files and does not require Git. The three certified targets — Linux x86_64, macOS arm64 and Windows Server 2022 x86_64 — run this path in the full Engine CI matrix for non-receipt pushes, pull requests and manual dispatch; validated receipt-only push closeouts skip the heavy jobs after Pro5 classification and `--validate`.

Mutating operations use `.pentapro-engine.lock` in the selected project root. After an interrupted operation, inspect any remaining `.pentapro-engine.lock`, `.pentapro-stage-*`, `.pentapro-tx-*.tmp` and `.pentapro/` journal state before recovery; Pro5 does not automatically remove stale state. Existing project specification and state paths (`pentapro/`, `.pentapro-engine.lock`, `.pentapro/`) intentionally keep their names. Do not run mutating operations against a root writable by an untrusted concurrent process. Removing the binary does not remove project specifications.



The offline compatibility adapter (`pro5 compat openspec …`) supports `list --specs [--json]`, `show ID --type spec [--json]`, `validate ID --type spec [--json] [--strict]`, the static `view` dashboard, `init`/`update` integrations, `store`/`workset` commands (including interactive prompts and `workset open` when a TTY is present), global `config`/profile operations, shell `completion` generation/install, `__complete`, local `version`, and (since I18) opt-out-aware telemetry disclosure/tracking, completion tips, standalone `version --check`/real `install`, `feedback` through `gh`/manual fallback, and (since I19) real `config edit` editor launch with post-edit validation.

The 2.4.1 facade adds local-folder preset collections with strict links, collection schema/settings/lifecycle merge and preset-aware creation/validation/archive/status/progress consumers; dedicated per-project store checkout bindings (`store: {id, checkout: dedicated}`, `store bind|unbind`, binding file, root resolution/recovery and doctor display); the ordered `update --dry-run --json.asks` field; the I15 local replacement layer: sibling `openspec` shim, router skill with 7-skill project sets, `skillsScope: project` persistence, project-scope update scope/legacy prompts and safe legacy cleanup, `doctor` relationship health, `skip_specs` rendering and explicit-null YAML handling; and the I16 repository-backed preset collections: Git download/cache with the 2.4.1 security profile, command-scoped preparation and `preset add`/`preset update` over pinned repo links. The I17 global skill scope installs/refreshes/removes machine-wide skills under `~/.agents/skills` and dedicated agent directories with edit protection/approval and skills-package lock tracking, resolves default-global `init` scope and project-to-global moves, adds global `update` refresh plus the optional `globalSkills` plan field with expanded `asks`, and implements global Codex prompt cleanup and legacy-tool upgrade.

I18 implements the network/telemetry layer: exact opt-out/CI/config precedence and legacy telemetry migration, first-run notice and bounded anonymous tracking, parser-boundary compat hooks and completion tip, standalone `version --check` release status/report, live `update` note without self-upgrade, symlink-aware fail-closed standalone install collision safety, and argv-only `gh` feedback with manual fallback. I19 implements the editor/`config edit` layer: `$EDITOR`/`$VISUAL` selection and exact POSIX/Windows command splitting including absolute-existing paths, argv-only direct editor launch with inherited stdio/env/cwd and terminal handoff, missing-config atomic 0600 default initialization, post-edit strict UTF-8/JSON and Zod-compatible schema validation shared with `config set` including JavaScript `featureFlags` ordering and `__proto__` handling, and parser/help/scope/hook boundaries; declared divergences/limits are editor split/launch/platform/error/signal/handoff adaptation (`I19-D-02`), initialization/read/validation/strict-parser residual adaptation (`I19-D-03`), parser/help/action-hook and omitted Commander suggestions/root flags/parent-level `--` adaptation (`I19-D-04`), and parity/tooling/docs notes (`I19-D-05`).

Command-move prompts, functional prompt rendering (`I5-D-05`/`I17-D-02`), lock JSON property order/parse-reason text (`I17-D-02`), mixed project-failure+global-success failure representation (`I17-D-03`), fail-closed `skillsScope` clearing (`I17-D-05`), flow-style config saves, doctor remote-sanitization boundary, explicit-null comment placement, user-edited linked copy preservation and hostile reference escaping remain recorded divergences/limits. I18's declared divergences/limits are system `curl` transport and hook-lifecycle adaptation (`I18-D-02`), standalone version/update mapping without npm self-upgrade (`I18-D-03`), fail-closed install target safety (`I18-D-04`), telemetry/config/URL-parser adaptations (`I18-D-05`), engine-native completion/shell-detection limits (`I18-D-06`), feedback environment/grapheme residual (`I18-D-07`) and parity/tooling/historical-boundary notes (`I18-D-08`); the 2.3.0 resolved-root context/rules/guidance, strict read-only `lifecycle actions`, `instructions create` without a change and lifecycle config findings remain available. The validator supports single-item and bulk validation (`--all`, `--changes`, `--specs`, `--archived`, `--type`, `--report`, `--strict`, `--json`, `--concurrency`, `--no-interactive`, `--store`); warnings fail only with `--strict`. Resolved-root `openspec/config.yaml`/`.yml` context, rules and guidance are read (I13); conservative spec-ID grammar restrictions remain on some read paths, and unsupported commands or options are rejected explicitly. Validation can read through a selected capability directory symlink, including content outside the project; use trusted projects or host filesystem isolation. See the [reader contract](pentapro/changes/archive/2026-11-27_openspec-reading/product.md), [validation change](pentapro/changes/archive/2026-12-02_openspec-validation/product.md), [extended-parity change](pentapro/changes/archive/2026-12-05_engine-extended-parity/change.md), [I13 change](pentapro/changes/archive/2026-12-14_openspec-parity-refresh/change.md), [I14 change](pentapro/changes/archive/2026-12-15_openspec-presets-store/change.md), [I15 change](pentapro/changes/archive/2026-12-16_openspec-replacement/change.md), [I16 change](pentapro/changes/archive/2026-12-17_openspec-repo-presets/change.md), [I17 change](pentapro/changes/archive/2026-12-17_openspec-global-skills/change.md), [I18 change](pentapro/changes/archive/2026-12-18_openspec-network-telemetry/change.md), [I19 change](pentapro/changes/archive/2026-12-18_openspec-config-editor/change.md) and [OpenSpec license notice](src/OPENSPEC-LICENSE).

### Install Pro5 on Linux

> [!WARNING]
> This channel serves Linux x86_64 glibc releases only. The current published release is Pro5 **1.1.0** (`v1.1.0`); the current source tree is **1.1.2**, not yet tagged or published, and includes the direct-delivery receipt-classification, `audit report` terminal-status/duration, metrics-validation and explicit host-check template error fixes. Checksums verify transfer integrity against the same release's `SHA256SUMS`, not publisher authenticity; there is no signature verification yet, and the bootstrap URL points at the mutable `main` branch. Pin `PRO5_VERSION` for immutable release assets.

Linux x86_64 (glibc) only:

```sh
curl -fsSL https://raw.githubusercontent.com/teknolista/pentapro/main/scripts/install/install.sh | sh
```

The installer selects a complete release (stable tier first, then complete pre-releases), verifies the archive's SHA-256 checksum against the same release's `SHA256SUMS`, checks the extracted `pro5` and sibling `openspec` shim, and installs both into `$HOME/.local/bin` (override with `PRO5_INSTALL_DIR`). It prints a PATH hint instead of editing shell profiles. Pin a release or override the source with environment variables on the `sh` side of the pipe:

```sh
curl -fsSL https://raw.githubusercontent.com/teknolista/pentapro/main/scripts/install/install.sh | PRO5_VERSION=v1.1.0 PRO5_INSTALL_DIR="$HOME/.local/bin" sh
curl -fsSL https://raw.githubusercontent.com/teknolista/pentapro/main/scripts/install/install.sh | PRO5_VERSION=v1.1.0 sh
```

- `PRO5_VERSION`: `latest` (default) or a tag such as `v1.1.0`; the installer prefers a complete stable release and falls back to a complete pre-release.
- `PRO5_INSTALL_DIR`: target directory (default `$HOME/.local/bin`).
- `PRO5_DOWNLOAD_URL`: one folder holding `pro5-linux-x64.tar.gz` and `SHA256SUMS` (mirror/tests); `PRO5_RELEASES_URL`: alternate releases base.

Verify with `pro5 --version` and `openspec --version` (`2.4.1`). The current published release is `v1.1.0` (a GitHub release for Linux x86_64 glibc only), so the installer delivers 1.1.0 until a 1.1.2 release is separately authorized; build from source for the 1.1.2 fixes. The earlier `v1.0.0-test.1` remains available as an immutable historical pre-release when pinned. macOS and Windows installers are not included; for those platforms or a source build use `cargo install --path . --locked` (see the source build commands above). Checksums verify transfer integrity, not publisher authenticity, and there is no signature verification yet. The bootstrap URL points at the mutable `main` branch; pin `PRO5_VERSION` for immutable release assets. The compatibility `install` and `version` commands are separate OpenSpec 2.4.1 facade commands and do not install Pro5; use this installer or the source build.

### Pro5 automation families (I8)

The I8 families are native, offline and project-scoped. Run them with `--json` for the versioned envelope and `--strict` where findings should fail the exit status.

| Family | Commands | Effect |
| --- | --- | --- |
| Host | `host inventory`, `host diagnose` | Read-only inventory of the six project-local host catalogs, bounded metadata, instruction hash/length, permission names, role diagnostics and Cursor precedence. Capability is always reported as `unverified`. |
| Setup | `setup plan`, `setup apply`, `setup recover` | Validate a strict canonical plan; apply only create/ensure-lines actions under an explicit authorization bound to the pre-apply source snapshot; journal every action and recover only with an explicit rollback or complete. |
| Bundle | `bundle inventory`, `bundle verify` | SHA-256 inventory of a skill bundle, directly usable as its own strict manifest; report missing/extra/changed files, duplicate paths, ID mismatches and license presence without replacing anything. |
| Lessons | `lessons check`, `lessons candidates` | Validate the lessons record structure/status and PDSA candidates; deduplicate canonical candidates. Adoption and English prose remain with the orchestrator. |
| Profile | `profile resolve` | Resolve one mandatory Vibe/SDD assurance policy; cost and attempt limits cannot remove or weaken the mandatory checks. |
| Metrics | `metrics record`, `metrics summarize` | Append validated run-local metric records and summarize them; unknown values stay `null`, never zero. |

```sh
pro5 host inventory --json
pro5 bundle inventory --bundle .agents/skills --json
pro5 lessons check --lessons docs/agents/lessons-learned.md --json --strict
pro5 profile resolve --input policy.json --json
pro5 setup plan --plan plan.json --json
pro5 metrics summarize --run <run-id> --json
```

`setup apply` requires an authorization file that binds the canonical plan hash and the pre-apply source snapshot; an identical completed retry is a no-op, while drift or a changed plan fails without a partial silent write. No family performs network, model, host dispatch, credential access or Git mutation, and writes stay inside the project (setup journal under `docs/agents/runs/<run>/setup/` and the explicit `metrics.jsonl` ledger). See the [accepted I8 contract](pentapro/changes/archive/2026-12-09_engine-host-automation/product.md) and [behavior/oracle matrix](pentapro/changes/archive/2026-12-09_engine-host-automation/oracle-matrix.md).

### Pro5 runtime commands (convergence Tasks 1–6)

Pro5 1.1.2 includes the 1.1.0 native runtime commands that replaced the former Python runtime helpers; the latest published 1.1.0 release has those commands but predates the direct-delivery classifier correction and the 1.1.2 correctness fixes. Run them against the actual target Git root; `--json` wraps successful data in the `schema_version` 1 envelope (with the documented exception below) and errors on stderr with stable codes. `pro5 <family> --help` documents usage; exit 2 reports usage/configuration errors and exit 1 reports operational or validation errors unless a command documents otherwise. For the custom runtime/automation families, stdout/stderr write failures (for example a full disk) are reported as `io_error` with exit 1 instead of a Rust panic; top-level Clap core `--help`/`--version`/top-level usage output retains Clap's behavior. Use these commands from installed skills or a source build: when an installed Pro5 provides the applicable command/family, it is the standard deterministic route; if `pro5` or that family is unavailable or incompatible, skills preserve their inputs, record the reason and report the missing automatic checks rather than using an unvalidated Python fallback or waiving gates. The optional Engine approval/closeout ledger remains optional for projects that use only the native six-file contract. `pro5 run check-records --run-id <id>` is a read-only gate cross-checking a run record's tasks/state against its linked active change's `process.md` task checkboxes (findings exit 1); a linked archived change is a frozen snapshot (`scope: archived`, exit 0), it never writes, and capability is probed by command availability rather than `--version` because pre-release source builds and some older builds reporting `1.1.0` may lack the subcommand.

| Area | Native commands | Replaced runtime helper |
| --- | --- | --- |
| Run records | `pro5 run snapshot`, `scope`, `init`, `check`, `check-records`, `save`, `status`, `reconcile` | `run_state.py` |
| Invocation events | `pro5 events append`, `events summary` | `run_events.py` |
| Command receipts | `pro5 receipt exec`, `receipt verify` | `command_evidence.py` |
| Delivery closeout | `pro5 delivery receipt --base ... [--head ...] [--staged] [--validate] [--github-output]` | `check_delivery_receipts.py` |
| Profile comparison | `pro5 host check --templates <dir> [--host <name>]` | `check_agent_profiles.py` |
| Git defaults | `pro5 setup git-templates --assets <dir>` | `merge_git_templates.py` |
| Specification scaffold | `pro5 --root <repo-root> init` | `init_pentapro.py` |
| PR quiz | `pro5 quiz publish <pr> <quiz.json> [--dry-run] [--repo ...] [--head ...]` | `publish_quiz.py` |
| Local prototype | `pro5 prototype check <tokens...>`, `pro5 prototype build <manifest> <output> --template <viewer.html>` | `prototype_tools.py` |

`run` preserves the format-v1 `run.json`, append-only `events.jsonl` and receipt files; `run save` preserves an identical passed pre-archive `change`-basis gate through archival while rejecting newly added or changed passed `change` gates when the active change scope is empty; `events summary` is read-only, lock-free and tolerant of branch drift, while `append` keeps the recorded run identity. `setup git-templates` preserves existing rules, BOM/CRLF bytes and project precedence while refusing unsafe targets; `host check` reports `metadata_customized` separately from workflow-body drift and compares against the selected skill's `assets/agents` templates. `delivery receipt --validate` exits 2 unless the comparison is a valid receipt-only closeout, preserving the specific history failure (for example a complete-SHA requirement) rather than masking it; `--github-output` prints only `receipts_only=true|false`. The classifier reads target `run.json`/`events.jsonl` from the index or compared commit (never the working tree): a valid record and valid complete history (or absent `events.jsonl`) without a finished primary `factory-shipper` invocation classifies `full`/`receipts_only=false` so direct orchestrator delivery uses an ordinary full-checked commit, while malformed or unfinished records stay in the receipt lane and fail `--validate` with the specific cause. `quiz publish` rejects duplicate JSON fields and malformed questions before any GitHub call; `prototype` enforces the bounded local-input policy and keeps prior output on failure. Compatibility note: `pro5 host check --json` preserves the former helper's raw result object (`status`, `hosts`, `profiles`, and optional `project`/`reason`) directly on stdout instead of the envelope, and its project/template/host configuration errors print that raw JSON object to stdout with exit 2. Runtime-family usage errors honor `--json` with a `schema_version` 1 error object on stderr and exit 2; `--help`/`-h` at family or action positions prints usage on stdout and exits 0, while child arguments after `receipt exec --` belong exclusively to the child. Leading `--project` is accepted only for families whose parsers support it and is rejected as a usage error for `quiz`/`receipt`/`audit`; non-runtime routes (`compat`, `archive recover`, top-level commands) retain their baseline behavior. See [Pro5 runtime helper parity](docs/reference/pro5-runtime-parity.md) for preserved contracts, test owners, declared residual limits and historical differential/timing evidence.

### Pro5 planning, closeout and audit families

Pro5 also exposes Engine-owned planning and transactional closeout commands, available for projects that adopt those records, plus read-only audit of existing run records; the native six-file change lifecycle does not require the Engine approval/plan ledger.

| Area | Commands | Effect |
| --- | --- | --- |
| Task plans | `pro5 task init|plan|validate|show|next|status|evidence|check|recover` | Run-local `plan.json` tasks, DAG eligibility, evidence locators and locking; optional for projects that keep tasks in that store. |
| TDD evidence | `pro5 tdd record|verify` | Append receipt-backed red/green/refactor phase evidence and verify missing or environment-class phases for an Engine run plan. |
| Change closeout | `pro5 change approve|consolidate|archive|cancel`, `pro5 closeout status|reconcile|recover` | Approval-bound, loss-aware transactional consolidation/archive and recovery for Engine-owned approval/staged-plan records. |
| Delivery ledger | `pro5 delivery plan|record|verify`, `pro5 delivery receipt` | Read-only delivery plan, append-only delivery ledger verification and receipt-only closeout classification/validation. |
| Audit | `pro5 audit report --run <run-id>` | Read-only composition of one selected run under `docs/agents/runs` (gates/tasks, invocation events, optional metrics); rejects invalid IDs, symlinks/non-regular files, paths outside the runs root and stored/requested `run_id` mismatch. |

Justified port exceptions remain outside the replacement: the OpenCode adapter `plugin/opencode.mjs`, the PR-quiz host workflow `skills/pr-quiz/assets/pr-quiz.yml` (its `workflow.cjs` test remains), evaluation infrastructure under `evals/`, collection maintenance/CI tooling under `scripts/`, and Engine release/parity tooling under `scripts/engine/`. See the [unified development plan](docs/pentapro-unified-development-plan.md#8-convergência-dos-scripts-de-runtime-ao-pro5-tarefas-16) for the recorded historical task scope and criteria, the [archived convergence proof](pentapro/changes/archive/2026-12-19_factory-pro5-convergence/proof.md) for accepted evidence, and the [Pro5 runtime helper parity matrix](docs/reference/pro5-runtime-parity.md) for current reference limits.

### Pro5 differential harness (manual)

`test/differential.py` compares the built Engine with a pinned OpenSpec checkout. It is a manual maintainer check: neither CI workflow builds the Node oracle or runs this harness.

Prerequisites:

- Build Pro5 with `cargo build --locked` (binary at `target/debug/pro5`).
- Use an OpenSpec 2.4.1 checkout at commit `288182470c89874d098609396b98ce129ff4d4ab`, clean (no tracked or untracked changes), with dependencies installed and `dist/cli/index.js` built. The harness resolves the checkout from `bin/openspec.js` and refuses a different SHA, a dirty tree or a missing build. Repository-backed preset downloads use the user's Git and are covered by deterministic fake-Git/local-Git tests rather than live network oracle runs. Network-admin/telemetry paths use deterministic fake `curl`/installer/`gh` fixtures and local HTTP stubs, not live network calls.
- Use Node.js from the CI family (24.x); the recorded I14 build used Node 26.15.0. Record the version with the results.

Run from the repository root:

```sh
cargo build --locked
python3 test/differential.py target/debug/pro5 /path/to/oracle/bin/openspec.js "$(command -v node)"
```

The harness uses separate temporary project and HOME/XDG trees for each side, compares exit status, stdout, stderr and file-tree bytes/modes, prints oracle and Engine identity hashes, and exits 2 before running when the paths or oracle identity are wrong. Normalizations are limited to temporary roots, absolute temp paths, `durationMs`, declared parser/OS technical detail, and the I5 version install classification (`source`/location to the engine standalone mapping); update plan comparisons keep router entries, `asks` and `globalSkills` exact (I17), with fixture roots the only normalized bytes. Review every `NORMALIZE` line. The I5 read/plan families (`view`, `version`, `config`, `update --dry-run --json`) are in the same harness; completion scripts and PTY flows use targeted engine-native tests. A run is evidence only for the recorded oracle SHA, Node version and Engine binary, not a general parity proof.

## Install PentaPRO

PentaPRO is the collection/package name; the repository is `teknolista/pentapro` and the specification skill remains `penta-pro`. Choose **one installation method per host/project**. Installing both the plugin and copied skills can advertise duplicates.

| Need | Recommended route |
| --- | --- |
| Project-scoped skills in a supported agent (including Codex/Claude Code/Cursor) | `npx skills@latest add` with project scope (no `-g`) below |
| Project-contained native plugin bundle or offline export | Local export recipes with `scripts/package_plugin.py --host … --output …` below |
| User-wide native plugin installation | Optional host plugin recipes below; use only when you deliberately want user scope |
| Manual or unsupported host | Copy only the needed skill directories from `skills/` preserving each `LICENSE` |

Do not combine routes for the same host/project; inspect the effective registered path and remove duplicates before relying on a skill. The bundle contains all 27 current skills and the six factory-agent templates; setup creates the actual selected-host agents in each project. The UI Design skills are three separate packages (`ui-design-web`, `ui-design-android`, `ui-design-terminal`), so project installations expose 27 skill entries. Installing the plugin does not run setup, enable prompt hooks, select a model, or publish Git changes.

### Installation and activation

Install and activate the collection through one selected route, then run the adoption checks below.

#### 1. Choose the installation scope

**Recommended: project-scoped skills.** Run one command from the target repository (choose your agent):

```sh
npx skills@latest add teknolista/pentapro --skill '*' -a codex
npx skills@latest add teknolista/pentapro --skill '*' -a github-copilot
npx skills@latest add teknolista/pentapro --skill '*' -a opencode
npx skills@latest add teknolista/pentapro --skill '*' -a antigravity-cli
```

These are alternatives. No `-g` means project scope. Omit `-a` to select interactively; omit `--skill '*'` to choose individual skills. For editable independent copies, select copy in the installer or add `--copy`. Use `npx skills@latest check` and `npx skills@latest update` for installer-managed skills; review changes before adoption. [Installer reference](https://github.com/vercel-labs/skills/blob/main/docs/commands.md)

`skills-lock.json` is installation provenance, not a hash of `SKILL.md` alone: its installer-defined `computedHash` covers the skill folder. This collection ignores its own local installation lock; that repository policy is not a rule for consuming projects. The upstream skills CLI supports versioning project locks for reproducibility. Use the installer corresponding to the existing route, preserve custom copies, and update provenance only after checking the installed content. A lock pointing to a newer commit does not prove that the bytes were updated. [Installer lock semantics](https://github.com/vercel-labs/skills/blob/main/src/local-lock.ts)

**Native plugin, project-scoped:** use the local bundle recipes below. They configure the project/session. Codex also requires installation through the host and an effective-scope check. Some hosts still cache package bytes in a user directory; project activation and cache storage are different. Use the skills CLI route when you require skill files to live entirely in the project and no plugin cache installation.

**Native plugin, user-wide:** these commands change the host's user installation/configuration and are optional:

```sh
# Codex
codex plugin marketplace add teknolista/pentapro
codex plugin add pentapro@teknolista

# GitHub Copilot CLI
copilot plugin marketplace add teknolista/pentapro
copilot plugin install pentapro@teknolista

# OpenCode V2
opencode plugin add github:teknolista/pentapro

# Antigravity CLI
agy plugin install https://github.com/teknolista/pentapro
```

OpenCode native discovery was not established in the recorded V2 probe; use the project-scoped skills CLI fallback when the plugin is absent from its registry. See [discovery evidence and limitations](docs/reference/plugin-distribution.md).

Claude Code and Cursor have no native PentaPRO plugin export in this repository: `.claude-plugin/marketplace.json` is a compatibility catalog used by the Codex marketplace recipe, not a functional Claude plugin. On those hosts use the skills CLI or manual skill installation and the Setup PentaPRO role templates.

Check the installed CLI's help before using these commands on older versions. These use a repository source, not a published npm package or an official marketplace listing. Remote installation requires the committed manifests to be available on GitHub. Updating local files in this checkout does not publish them. Host update/removal commands and policy vary; see [plugin operations](docs/reference/plugin-distribution.md).

To install only skills globally, add `-g` to the selected skills CLI command. Global availability affects multiple repositories; a shared update can change behavior in all of them. Project copies can diverge or shadow global skills. Keep one active copy per skill/host and inspect the effective registered path before removing duplicates. No global setup or background action is required.

#### Install with the skills CLI

Install [Node.js 22.20 or later](https://github.com/vercel-labs/skills#install-a-skill), with npm/npx available, and run the command from the project where you want to use the skills. The CLI installs from the published GitHub repository. Installing requires 22.20 or later; the collection's own validation and CI checks use Node.js 24 (see [Validation and improvement](#validation-and-improvement)).

To set up a new project for the collection, install `setup-pentapro` first:

```bash
npx skills@latest add teknolista/pentapro --skill setup-pentapro -a codex
```

Then install the working skills you need. To install PentaPRO for Codex or list the available skills, use the corresponding command:

```bash
npx skills@latest add teknolista/pentapro --skill penta-pro -a codex
npx skills@latest add teknolista/pentapro --list
```

The wildcard command installs all 27 skills, including `setup-pentapro`. Quoting `'*'` passes the wildcard to the installer.

```bash
npx skills@latest add teknolista/pentapro --skill '*' -a codex -y
```

Replace `codex` with another [supported agent identifier](https://github.com/vercel-labs/skills/blob/main/docs/agents.md), such as `claude-code` or `cursor`. Installation defaults to the current project. Add `-g` for user-level installation across projects.

To pilot edits from a local checkout, run `npx skills@latest add /path/to/pentapro --skill '*' -a codex --copy -y` from the pilot project. Use an absolute path to the checkout whose files you want to test.

The installer installs the selected skill packages and can link agent directories to a canonical copy. Use `--copy` when independent copies are needed; see the [installation methods](https://github.com/vercel-labs/skills/blob/main/docs/commands.md#installation-methods). The repository's root `evals/` and `scripts/` stay in the collection checkout, even when you install all 27 skills. For a manual installation, copy only the selected skill directories. See [what belongs to the collection and to each package](#repository-structure).

Use `npx skills@latest check` to check for updates and `npx skills@latest update` to update installed skills. See the [official CLI reference](https://github.com/vercel-labs/skills/blob/main/docs/commands.md) for installation options and update scopes.

#### Manual installation

Copy each desired skill directory into the location supported by your agent. Preserve its internal paths and included `LICENSE`. The complete Codex path inventory is below.

```text
your-project/.agents/skills/agent-instructions/SKILL.md
your-project/.agents/skills/android-background/SKILL.md
your-project/.agents/skills/android-data-layer/SKILL.md
your-project/.agents/skills/android-di-koin/SKILL.md
your-project/.agents/skills/android-error-handling/SKILL.md
your-project/.agents/skills/android-integration-testing/SKILL.md
your-project/.agents/skills/android-module-structure/SKILL.md
your-project/.agents/skills/android-ui-testing/SKILL.md
your-project/.agents/skills/android-unit-testing/SKILL.md
your-project/.agents/skills/behavior-testing/SKILL.md
your-project/.agents/skills/cybersec/SKILL.md
your-project/.agents/skills/diagnose-defect/SKILL.md
your-project/.agents/skills/git-ship/SKILL.md
your-project/.agents/skills/http-api/SKILL.md
your-project/.agents/skills/mcp-server/SKILL.md
your-project/.agents/skills/peer-review/SKILL.md
your-project/.agents/skills/setup-pentapro/SKILL.md
your-project/.agents/skills/penta-pro/SKILL.md
your-project/.agents/skills/pr-quiz/SKILL.md
your-project/.agents/skills/production-operations/SKILL.md
your-project/.agents/skills/software-delivery/SKILL.md
your-project/.agents/skills/software-factory/SKILL.md
your-project/.agents/skills/technical-research/SKILL.md
your-project/.agents/skills/pentapro-engine/SKILL.md
your-project/.agents/skills/ui-design-web/SKILL.md
your-project/.agents/skills/ui-design-android/SKILL.md
your-project/.agents/skills/ui-design-terminal/SKILL.md
```

A skill stored in this repository is not automatically installed into other projects. Codex discovers repository skills from `.agents/skills/`; if a copied skill does not appear, restart the session. Other hosts use their own discovery locations and invocation syntax. See [agent and model compatibility](#agent-and-model-compatibility) for documented locations, capabilities, and integration limits.

#### 2. Run setup once in each target project

Open your host in the actual target repository and invoke the installed `setup-pentapro` skill, selecting its plugin-qualified name if the host namespaces it:

```text
Use the installed setup-pentapro skill to configure this project for PentaPRO.
Use project-local settings only and preserve existing files and decisions.
The project purpose is: [describe your project].
```

Setup preserves existing instructions, asks for unresolved README/license choices, prepares relevant project guidance and available tools, installs the selected-host agent templates and initializes the PDSA protocol and empty lessons record. It never writes into the plugin cache or turns a user-wide installation into global project configuration. Repeat per repository even when the plugin is installed globally. Existing customized agents/records are preserved on rerun; plugin updates do not silently replace them. Use the [safe profile refresh and read-only checker](skills/setup-pentapro/references/factory-setup.md#review-existing-role-updates) to identify outdated workflow bodies without discarding project choices. See [Setup PentaPRO](#setup-pentapro).

#### Project-local native plugin recipes

From a separate source checkout of `teknolista/pentapro`, use Python 3.12+ with [maintenance dependencies](scripts/requirements-validation.txt) in an existing suitable environment. Export to a **new** directory in the target project. Replace the absolute example paths; never overwrite an existing plugin or host config. The exporter packages distribution-eligible skill files present in the Git index (tracked/staged content, reading current working-tree bytes), refuses untracked non-ignored files under skill packages before creating output and rejects intent-to-add index entries, ignores gitignored files and writes the selected-host manifest; it does not install anything or edit host settings.

| Host | Export command | Activate only in the target project |
| --- | --- | --- |
| Codex | `python3 /path/to/pentapro/scripts/package_plugin.py --host codex --output /path/to/project/plugins/pentapro` | Merge the repository marketplace and trusted-project config below; install from the local Plugins Directory, then verify effective scope. |
| Copilot CLI | `python3 /path/to/pentapro/scripts/package_plugin.py --host copilot --output /path/to/project/plugins/pentapro` | From that project run `copilot --plugin-dir ./plugins/pentapro`; this mounts for that session without a user-wide install. |
| OpenCode V2 | `python3 /path/to/pentapro/scripts/package_plugin.py --host opencode --output /path/to/project/plugins/pentapro` | Merge `"plugins": ["./plugins/pentapro"]` into project `opencode.json(c)` and restart; preserve other entries. Requires V2 `skill.transform`. |
| Antigravity CLI | `python3 /path/to/pentapro/scripts/package_plugin.py --host antigravity-cli --output /path/to/project/.agents/plugins/pentapro` | Start `agy` in the project; inspect `/plugin` and `/skills`. Optionally validate first with `agy plugin validate --strict /path/to/project/.agents/plugins/pentapro`. |

For Codex, merge this catalog into `.agents/plugins/marketplace.json` in the target project (retain other plugins):

```json
{
  "name": "pentapro-project",
  "plugins": [{
    "name": "pentapro",
    "source": {"source": "local", "path": "./plugins/pentapro"},
    "policy": {"installation": "AVAILABLE", "authentication": "ON_INSTALL"},
    "category": "Productivity"
  }]
}
```

Merge into the target project's `.codex/config.toml`, using its actual absolute path and keeping existing settings:

```toml
[marketplaces.pentapro-project]
source_type = "local"
source = "/absolute/path/to/project"

[plugins."pentapro@pentapro-project"]
enabled = true
```

The Codex catalog advertises a plugin; availability alone does not establish installation. Restart the app and install PentaPRO from the local Plugins Directory. The host uses its user cache and can save user-level enable choices; inspect those choices before claiming project-only activation. For installation wholly contained in the project, use the recommended skills CLI route. Codex loads project configuration only in trusted projects, subject to managed policy. Inspect availability with `codex plugin list --marketplace pentapro-project --available --json`. This establishes discovery, not agent/model execution. [Codex packaging](https://developers.openai.com/plugins/build/plugins) · [Copilot CLI reference](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference) · [OpenCode plugins](https://opencode.ai/docs/plugins/) · [Antigravity plugins](https://antigravity.google/docs/plugins)

**Validation status (current bundle 3.12.1):** the current bundle contains **27 skills** (see [Available skills](#available-skills)). On 2026-12-24, before the guidance-only 3.12.x bundles (inventory unchanged at 27 skills), GitHub Copilot CLI 1.0.129 listed all 27 project skills via `copilot skill list`; OpenCode v2.6.7 listed the six factory roles via `opencode debug agents`; and Antigravity CLI 1.6.4 listed the six factory roles via `agy agent`. Prior 2026-12-20 and 2026-12-11 observations remain preserved in the dated revalidation sections of the [host readiness checklist](docs/reference/host-readiness-checklist.md). Codex, Claude Code and Cursor were not installed for a native probe, so their 27-skill revalidation remains pending. Before claiming host readiness, use the [host readiness checklist](docs/reference/host-readiness-checklist.md) and record evidence.

**Historical snapshot (2026-11-21, 24-skill bundle):** exported Antigravity bundles passed native strict validation with 24 skills; Codex discovered the root marketplace and exported local bundle; Copilot CLI was unavailable in the maintenance environment; installed OpenCode 2.0.31 returned an empty plugin/skill registry even for a minimal control plugin. These are historical observations, not current 27-skill certification. Use the skills CLI fallback until your target client's plugin discovery is confirmed. Offline adapter/export tests do not certify all host versions. See [distribution design and checks](docs/reference/plugin-distribution.md).

#### Activation

The skills support automatic selection for matching tasks. In Codex, mention a skill name such as `$penta-pro`, `$http-api`, or `$android-data-layer` to select it explicitly. PentaPRO, Peer Review, Cybersecurity, UI Design packages, and Production Operations ship optional `agents/openai.yaml` display metadata and default prompts. Those presentation entrypoints were selected for their existing display/prompt integration; metadata is not a capability or quality tier, and other packages do not require it for Agent Skills discovery. Select the model through the host controls. Use `$pr-quiz` for a requested comprehension quiz or quiz setup.

The core instructions use Markdown and package-local references and templates. Skills refer to optional companions by name. The runtime automation uses the Pro5 binary as the standard deterministic route when available; publishing a requested PR quiz requires Pro5, `gh` and actual GitHub access, and its optional grader uses GitHub Actions. Use the tools, access and writable destinations required by the task. Installing a skill supplies instructions and package assets.

#### First task and adoption checks

1. Install the packages needed for your work and confirm that your agent can discover and read them, including their supporting files. Use a small task in a disposable project to check activation and tool access before relying on a new host/model combination.
2. Run `$setup-pentapro` to configure the project for the collection, including project instruction files, README and license choices, tracker and domain guidance. Re-running preserves unrelated instructions and existing decisions. See [Setup PentaPRO](#setup-pentapro).
3. Open the software project's root and provide the intended outcome, relevant constraints and expected result. Reuse existing project instructions and preserve their project policy.
4. Choose the [workflow depth](#choose-a-workflow). For a new specification, ask `Use $penta-pro to specify an offline notes application. Save the specification and identify unresolved decisions before implementation.` For an existing accepted plan, ask `Use $software-delivery to implement the next ready increment and run the required checks.` For a clear copy edit, identify the exact text and intended replacement directly.
5. For a hosted backend, try a plan or staging configuration with `$production-operations`. Use the [deployment brief](skills/production-operations/assets/deployment-brief.md) to identify the exact target, access and permitted effects. Verify the running revision and a critical path if deployment is in scope.
6. Inspect the actual artifacts and verification evidence. Confirm that the result meets the requested behavior, preserves existing constraints and names untested boundaries. Review and release follow the project's own gates. Resume material work from its saved contracts and evidence.

The collection supplies reusable methods and selected platform procedures. Generic workflows apply across stacks, with implementation procedures for native Android, web UI, HTTP APIs and MCP, and deployment guides for AWS, Azure, Google Cloud, Cloudflare and VPS. Other stacks require their own tooling and applicable documentation. Installation, a generated specification and passing collection tests do not certify the software produced with these skills. Consult the [maintenance review](docs/history/reviews/FINAL-SKILL-REVIEW.md) and [evaluation results](evals/RESULTS.md) for the scope actually checked.

#### Upgrading and Removing PentaPRO

- **Skills CLI:** update installer-managed skills with `npx skills@latest update`; to remove, delete only the installed skill directories for that host/project (see [native skill locations](#native-skill-locations)) or use the host's removal command. Preserve project `pentapro/` records, `docs/agents/` records and custom files.
- **Native plugin / manual copies:** use the host's plugin remove command when available, or remove only the project-local export directory/plugin registration you created. Do not delete unrelated plugins or user files; review host configuration before editing.
- **Pro5 binary:** remove the two installed binaries without touching project data: `rm -f "${PRO5_INSTALL_DIR:-$HOME/.local/bin}/pro5" "${PRO5_INSTALL_DIR:-$HOME/.local/bin}/openspec"`. Project `pentapro/` specifications, `.pentapro-engine.lock`/transaction state and records are untouched. Inspect `.pentapro-engine.lock`, `.pentapro-stage-*`, `.pentapro-tx-*.tmp` and `.pentapro/` journal state before manual recovery; do not run mutating Pro5 operations against a root writable by an untrusted concurrent process.
- **Rollback:** reinstall a pinned earlier release with `PRO5_VERSION` (for example `v1.1.0`) or reinstall from a reviewed source checkout. Rollback of skills returns the previous package version; preserve customized agents/profiles and records.

## Contents

- [Pro5 (1.1.2)](#pro5-112)
  - [Install Pro5 on Linux](#install-pro5-on-linux)
  - [Pro5 automation families (I8)](#pro5-automation-families-i8)
  - [Pro5 runtime commands (convergence Tasks 1–6)](#pro5-runtime-commands-convergence-tasks-16)
  - [Pro5 planning, closeout and audit families](#pro5-planning-closeout-and-audit-families)
  - [Pro5 differential harness (manual)](#pro5-differential-harness-manual)
- [Install PentaPRO](#install-pentapro)
  - [Installation and activation](#installation-and-activation)
    - [1. Choose the installation scope](#1-choose-the-installation-scope)
    - [Install with the skills CLI](#install-with-the-skills-cli)
    - [Manual installation](#manual-installation)
    - [2. Run setup once in each target project](#2-run-setup-once-in-each-target-project)
    - [Project-local native plugin recipes](#project-local-native-plugin-recipes)
    - [Activation](#activation)
    - [First task and adoption checks](#first-task-and-adoption-checks)
    - [Upgrading and Removing PentaPRO](#upgrading-and-removing-pentapro)
- [Available skills](#available-skills)
- [Quick start](#quick-start)
- [Choose a workflow](#choose-a-workflow)
- [Start a pilot](#start-a-pilot)
- [Agent and model compatibility](#agent-and-model-compatibility)
  - [Native skill locations](#native-skill-locations)
  - [Required capabilities](#required-capabilities)
  - [Model selection and validation](#model-selection-and-validation)
- [Setup PentaPRO](#setup-pentapro)
  - [Example requests](#example-requests)
  - [Output and working boundaries](#output-and-working-boundaries)
  - [Next step](#next-step)
  - [Provenance](#provenance)
  - [Resources](#resources)
- [PentaPRO](#pentapro)
  - [The five pillars](#the-five-pillars)
  - [Example requests](#example-requests-1)
  - [Output and working boundaries](#output-and-working-boundaries-1)
  - [Resources](#resources-1)
- [Peer Review](#peer-review)
  - [Example requests](#example-requests-2)
  - [Findings, verdicts, and boundaries](#findings-verdicts-and-boundaries)
  - [Test effectiveness](#test-effectiveness)
  - [Independent review and models](#independent-review-and-models)
  - [Hosted review environments](#hosted-review-environments)
  - [Resources](#resources-2)
- [Cybersecurity](#cybersecurity)
  - [Modes and limits](#modes-and-limits)
  - [Example requests](#example-requests-3)
  - [Coverage and findings](#coverage-and-findings)
  - [Resources](#resources-3)
- [UI Design Web](#ui-design-web)
- [UI Design Android](#ui-design-android)
- [UI Design Terminal](#ui-design-terminal)
- [Diagnose Defect](#diagnose-defect)
- [Behavior Testing](#behavior-testing)
- [HTTP API](#http-api)
- [MCP Server](#mcp-server)
- [Software Factory](#software-factory)
  - [Durable execution records](#durable-execution-records)
  - [Invocation history and efficiency](#invocation-history-and-efficiency)
  - [Continuous improvement with PDSA](#continuous-improvement-with-pdsa)
- [Software Delivery](#software-delivery)
- [Production Operations](#production-operations)
- [Technical Research](#technical-research)
- [PentaPRO Engine](#pentapro-engine)
- [Git Ship](#git-ship)
- [Agent Instructions](#agent-instructions)
- [Native Android implementation and testing](#native-android-implementation-and-testing)
- [PR Quiz](#pr-quiz)
- [Project agent instructions template](#project-agent-instructions-template)
- [Guides and case studies](#guides-and-case-studies)
- [Repository structure](#repository-structure)
- [Troubleshooting](#troubleshooting)
- [Maintenance and new skills](#maintenance-and-new-skills)
  - [Validation and improvement](#validation-and-improvement)
  - [Adding a new skill](#adding-a-new-skill)
- [AI development workflow](#ai-development-workflow)
  - [Command receipts](#command-receipts)
  - [Finite shipping closeout](#finite-shipping-closeout)
- [License and attribution](#license-and-attribution)
- [Data privacy](#data-privacy)

## Available skills

| Skill | Version | Purpose |
| --- | --- | --- |
| [Setup PentaPRO](#setup-pentapro) | 2.15.0 | Set up project instruction files, README and license choices, tracker and domain guidance, project-local factory agents, native change records and a PentaPRO handoff. |
| [PentaPRO](#pentapro) | 4.4.0 | Explore, create, resume, update, or review software specifications across PRODUCT, PROJECT, PRODUCTION, PROOF, and PROCESS, including multi-change decomposition. |
| [Peer Review](#peer-review) | 1.11.0 | Review backend, frontend, Android, and test code for substantiated defects and meaningful regression protection. |
| [Cybersecurity](#cybersecurity) | 1.6.1 | Model threats, assess security controls, and verify authorized hardening across web/API, desktop/mobile, DevOps, cloud, and IT projects. |
| [UI Design Web](#ui-design-web) | 1.1.0 | Design, review and implement browser screens and flows. |
| [UI Design Android](#ui-design-android) | 1.0.1 | Design, review and implement native Android screens and flows. |
| [UI Design Terminal](#ui-design-terminal) | 1.0.0 | Design, review and implement CLI/TUI interaction and readable output. |
| [Diagnose Defect](#diagnose-defect) | 1.1.1 | Reproduce unclear failures, distinguish causes, and verify authorized fixes. |
| [Behavior Testing](#behavior-testing) | 1.3.2 | Author behavior and regression tests or use a requested test-first workflow outside native Android. |
| [HTTP API](#http-api) | 1.2.0 | Implement HTTP API changes and verify compatibility, authorization, and write effects. |
| [MCP Server](#mcp-server) | 1.2.1 | Implement and verify Model Context Protocol server capabilities and transport boundaries. |
| [Software Delivery](#software-delivery) | 2.2.1 | Coordinate dependent implementation tasks and verify their integrated result against the agreed change. |
| [Software Factory](skills/software-factory/SKILL.md) | 1.10.1 | Coordinate one or a planned sequence of developer-invoked PentaPRO sprints from discovery and specification through implementation, independent review, authorized delivery and retrospective. |
| [Production Operations](#production-operations) | 1.0.2 | Plan and configure hosted backends, deploy verified artifacts, and operate or recover the service. |
| [Technical Research](#technical-research) | 1.2.1 | Resolve technical uncertainty with traceable evidence. |
| [PentaPRO Engine](skills/pentapro-engine/SKILL.md) | 1.6.4 | Implement, test, measure and release Pro5 with its parity, platform and evidence rules. |
| [Git Ship](#git-ship) | 2.2.3 | Review, commit, publish or prepare the PR for the authorized Git snapshot. |
| [Agent Instructions](#agent-instructions) | 1.2.3 | Maintain portable software-development agent guidance. |
| [Android modules](skills/android-module-structure/SKILL.md) | 1.4.1 | Implement native Gradle/module configuration; specification belongs to PentaPRO. |
| [Android data](skills/android-data-layer/SKILL.md) | 1.3.1 | Implement repositories, Ktor/OkHttp, Room, DataStore and sync. |
| [Android errors](skills/android-error-handling/SKILL.md) | 1.2.6 | Implement typed domain/HTTP/storage error handling. |
| [Android Koin](skills/android-di-koin/SKILL.md) | 1.2.6 | Implement dependency bindings and Android lifetimes. |
| [Android background](skills/android-background/SKILL.md) | 1.2.5 | Implement durable WorkManager jobs and retries. |
| [Android unit testing](skills/android-unit-testing/SKILL.md) | 1.2.6 | Author/run/debug isolated logic tests. |
| [Android integration testing](skills/android-integration-testing/SKILL.md) | 1.3.1 | Author/run/debug non-UI integration tests. |
| [Android UI testing](skills/android-ui-testing/SKILL.md) | 1.3.2 | Author/run/debug native device/emulator Compose tests. |
| [PR Quiz](skills/pr-quiz/SKILL.md) | 2.1.0 | Explicitly requested PR decision-comprehension aid, separate from review approval. |

The [routing and consolidation map](docs/reference/SKILL-ROUTING.md) records the historical inventory of 14 Android/quiz source skills dated 2026-11-06 (not the current 27-skill collection). The [closure review](docs/history/reviews/COLLECTION-REVIEW.md) maps all 54 entrypoints in the two requested upstream repositories. Four Android UI skills are internal UI Design Android procedures; Android security is a Cybersecurity reference. Those five overlapping names are deliberately not separate installable skills.

The current collection contains **27 skills**. It is a curated adaptation, not a mirror of upstream packages. Matt Pocock or Superpowers are not required as separate installations.

## Quick start

Prerequisites for this quick start: Git; Node.js 22.20 or later with npm/npx for the skills CLI (the collection's own checks use Node.js 24); Python 3.12+ only when you run the collection maintenance checks; and Rust 1.100.0 with Cargo when you want the current Pro5 1.1.2 source runtime commands. Install and select the pinned Rust toolchain with `rustup toolchain install 1.100.0 --profile minimal` and `rustup default 1.100.0`. The current published Linux installer installs Pro5 1.1.0; build from source for the 1.1.2 fixes.

In a new project, install `setup-pentapro` first, then the working skills you need. This example installs the setup skill and PentaPRO for Codex from the published collection.

```sh
npx skills@latest add teknolista/pentapro --skill setup-pentapro -a codex
npx skills@latest add teknolista/pentapro --skill penta-pro -a codex
```

Open a Codex session in that project, select `$setup-pentapro`, and ask:

> Configure this repository for the PentaPRO collection. Its purpose is to provide a local task tracker.

Setup configures project instruction files and the relevant tracker and domain guidance. It uses the supplied purpose or discovers it from the repository. Choose whether to replace, complement or skip an existing README, select the language for the generated README and choose a license when the project lacks one.

Full setup also prepares native change/archive directories and six factory roles for the selected host (Codex, Claude Code, Cursor, GitHub Copilot, Antigravity or OpenCode) in the project when the installed tools support a safe project-scoped setup. Roles use the current session model with its available reasoning effort; no specific model is required and templates carry no model selection. Developers may change their project-local settings for their host. Role-level selection and actual support depend on the host. A direct request to invoke a factory role without further detail requests its defined workflow in the current project and session; for the shipper, that includes git-ship review, commit and normal push, subject to scope, checks and host permissions. The setup reports unavailable prerequisites and preserves existing role files. See [factory setup](skills/setup-pentapro/references/factory-setup.md). **Start a fresh host session after setup** so newly created project skills and agent roles are discovered before you invoke them.

For the Pro5 runtime automation (`run`, `events`, `receipt`, `host check` and the other families below), build and install the current 1.1.2 source from a checkout of this repository:

```sh
git clone https://github.com/teknolista/pentapro.git
cd pentapro
cargo install --path . --locked
```

If you only need specification and skill workflows, Pro5 is optional to install; when `pro5` is absent, skills preserve their work and report missing automatic checks. When an installed Pro5 provides the applicable command/family, it is the standard deterministic route.

For specification work, introduce the software, its users, the problem and the first useful outcome.

> Use $penta-pro to start the specification for this project. Here is what we are building: an offline-first notes app for a single user, where notes stay usable without a connection and sync when one returns. The first usable version should let me create, edit and search notes locally. Create a uniquely named active change under `pentapro/changes/<name>/` with `change.md`, `product.md`, `project.md`, `production.md`, `proof.md` and `process.md`. Record agreed domain terms and scenarios in that change’s `product.md`, capture open decisions in the owning dimension, and keep the root baseline unchanged until explicit result approval permits consolidation. This request is specification-only; stop before implementation.

Read the saved specification and confirm the first increment's behavior. For an agreed multi-step implementation, install and select [Software Delivery](#software-delivery). For a known local fix, give the agent the expected behavior and a focused check. Native SDD changes use the standard PentaPRO workflow. Use the [workflow guide](#choose-a-workflow) to decide when a versioned change record helps.

## Choose a workflow

Use a short request for a clear, reversible, low-risk edit. Work from the existing behavior and run the checks that cover the change. For an isolated exploratory experiment, capture the question it answers; for production-ready Vibe Coding, a developer-invoked `$software-factory` sprint handles discovery then autonomous delivery. Before carrying experimental code into a maintained product, establish the intended behavior and apply the product's implementation and verification gates.

For consequential work or when the project requires spec-driven development (SDD), use the governing specification or change record before implementation. The agent can draft it from the developer's intent, repository evidence and examples, then ask only unresolved consequential decisions before starting; routine implementation choices stay delegated. Use [PentaPRO](#pentapro) for a broader specification and [Software Delivery](#software-delivery) for dependent implementation tasks. Preserve the project's authoritative tickets, schemas and acceptance checks, and link them from the specification where useful.

Follow the native change contract at `pentapro/changes/<name>/`. Review the six fixed artifacts before dependent implementation, preserve the maintained baseline while building, and map the accepted scenarios to real entry-point checks. The change remains active until result acceptance, consolidation and archival. [Delivery example](skills/software-delivery/references/change-contracts.md#worked-example-with-project-native-sdd) · [Specification ownership](skills/penta-pro/references/document-maintenance.md#change-ownership)

If you require the entire selected scope specified before coding, say so in the request or project policy. Otherwise settle each increment's behavior, constraints and checks before implementing that increment. Give the agent autonomy over routine implementation choices within the agreed scope. Keep verification and any release authority explicit. For a hosted backend, use [Production Operations](#production-operations) when planning environments, configuring the release pipeline or carrying out an authorized deployment and verifying the running service. The [routing guide](docs/reference/SKILL-ROUTING.md#choose-the-depth-of-the-workflow) shows how to apply this to common tasks.

## Start a pilot

1. Choose one maintained repository or a new project's first useful slice. Record the intended user outcome, relevant boundary, and one check that exercises it. Run `$setup-pentapro` to configure project instruction files and the applicable tracker and domain guidance.
2. Install the primary skill and any specialist the work needs. For direct work, start with the agreed behavior and focused check. For vibe coding, define what the isolated experiment should demonstrate. Use the [prototype promotion example](skills/software-delivery/references/change-contracts.md#worked-example-of-adopting-a-prototype) if it will become maintained code.
3. Open or resume a native change with the factory. Link its five-dimensional specification and acceptance scenarios to checks through the actual product entry point; retain revision-bound evidence and pending gates. Use the [delivery example](skills/software-delivery/references/change-contracts.md#worked-example-with-project-native-sdd).
4. Run a working control and a meaningful failure check where the risk warrants it. Record the command, revision, result and any required check still pending in the project's existing PR or verification record. For consequential changes, follow the project's review, security and release gates. Record what a new session would need to resume.
5. Use the [pilot measurement procedure](docs/reference/SKILL-EVALUATION.md#score-the-outputs) to compare outcomes and record friction or failures. See the [consolidated development plan](docs/pentapro-unified-development-plan.md) for the remaining evaluation sequence.

A pilot can begin with a local test and synthetic inputs. Hosted deployment, native device coverage, third-party integration, and comparative model runs need the corresponding target tools and access.

## Agent and model compatibility

Official host documentation checked on 2026-10-25. These packages use the Agent Skills format: Markdown instructions, relative references/assets, and optional OpenAI UI metadata. Native format support, execution access, and measured task quality are separate claims.

### Native skill locations

Copy the complete skill directory, retaining its internal paths. Use the location supported by the actual host and execution environment; installing locally does not install into every cloud agent.

| Host | Documented project locations | Documented user locations | Official guidance |
| --- | --- | --- | --- |
| Codex | `.agents/skills/<name>/` | `~/.agents/skills/<name>/` | [Build skills](https://learn.chatgpt.com/docs/build-skills) |
| Claude Code | `.claude/skills/<name>/` | `~/.claude/skills/<name>/` | [Extend Claude with skills](https://code.claude.com/docs/en/skills) |
| Gemini CLI | `.gemini/skills/<name>/` or `.agents/skills/<name>/` | `~/.gemini/skills/<name>/` or `~/.agents/skills/<name>/` | [Agent skills](https://geminicli.com/docs/cli/skills/) |
| GitHub Copilot | `.github/skills/<name>/`, `.claude/skills/<name>/`, or `.agents/skills/<name>/` | `~/.copilot/skills/<name>/` or `~/.agents/skills/<name>/` | [Create agent skills](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills) |
| Cursor | `.agents/skills/<name>/` or `.cursor/skills/<name>/` | `~/.agents/skills/<name>/` or `~/.cursor/skills/<name>/` | [Agent Skills](https://cursor.com/docs/skills) |
| OpenCode | `.agents/skills/<name>/` or `.opencode/skills/<name>/` | `~/.config/opencode/skills/<name>/` | [OpenCode plugins and skills](https://opencode.ai/docs/plugins/) |
| Antigravity CLI | `.agents/skills/<name>/` | `~/.gemini/config/skills/<name>/` | [Antigravity plugins and skills](https://antigravity.google/docs/plugins) |

Invocation and consent differ by host. For example, Codex documents `$name`, Claude Code and Cursor support `/name`, and Gemini CLI exposes skill discovery/activation controls. Confirm discovery using the host's skill list or explicit invocation. Avoid installing duplicate copies with the same name just to cover several paths.

### Required capabilities

| Task | Necessary access | If unavailable |
| --- | --- | --- |
| Setup and factory | Writable project, applicable package assets and selected host tools | Resolve setup choices, keep unavailable capabilities pending and use a separate review context where required. See [factory setup](skills/setup-pentapro/references/factory-setup.md) and [role packets](skills/software-factory/references/roles.md). |
| PentaPRO creation/update | User intent, relevant existing context, package assets, and a writable requested destination | Ask only consequential missing questions; retain proposals and blockers. If writing is unavailable, return the draft and disclose that it was not saved. |
| PentaPRO review | The actual specification and relevant authoritative context | Report missing material rather than treating an absent document as ready. |
| UI Design specification and implementation | Relevant requirements/design context and a writable target project; source/toolchain for implementation, browser or Android environment for runtime checks | Save a partial specification and mark pending decisions/checks; never claim rendered, device, accessibility or user validation without evidence. |
| Code inspection | Actual selected source/snapshot, relevant requirements/contracts, and applicable references | Report material missing coverage; do not infer a clean review from a description alone. |
| Cybersecurity assessment | Authorized target/snapshot, relevant security requirements, applicable domain references, and evidence of the controls being claimed | Separate source/configuration from deployed/runtime evidence; mark inaccessible areas and avoid security or compliance guarantees. |
| Executed verification | The project's actual tools and isolated data/environment | Label unexecuted checks and distinguish static conclusions from runtime evidence. |
| Hosted backend deployment or recovery | Project pipeline or provider tooling, target and scoped identity, action authority, and applicable traffic, data and recovery checks | Complete accessible plan or configuration work and mark live effects or checks pending when the target is unavailable. |
| Independent review | A separate reviewer/session with actual source access | Disclose self-review or prepare a factual handoff; do not claim independence from a model label. |

Git, shell execution, browsers, Android SDKs, credentials, connectors, and additional agents are not supplied by installing a skill. Git is useful for comparisons, but an explicitly selected source snapshot can be reviewed without it. The skills can be used independently. Cybersecurity live testing and remediation require actual target/action authorization; capability does not imply permission.

Managed review services may load only instruction text. See [Hosted review environments](#hosted-review-environments) for supporting-file and execution limits.

### Model selection and validation

The skills include concrete behavior traces, failure examples, and evidence checks to reduce reliance on unstated engineering knowledge. For larger tasks, retain the target snapshot, reviewed and pending areas, evidence, unresolved questions, and next action. Reopen relevant source after context loss or a changed snapshot. Validate representative tasks on each intended model and host before relying on its results.

Portable workflows let the project and host choose models. The optional project-local Codex factory TOMLs and other host role definitions inherit the session model and available reasoning effort; the shipped templates carry no model selection, and developers may edit project-local metadata. The package files named `agents/openai.yaml` provide display metadata and a default prompt.

Choose a currently available model with sufficient reasoning, domain competence, context capacity, and reliable tool use for the task. Escalate difficult requirements or review risks when evidence warrants it. The documented [OpenAI model options](https://learn.chatgpt.com/docs/models) include the repository's example implementation/review pairing; availability and suitability depend on the host/account and observed results. A model name is not a quality gate.

After changing host, model, or significant instructions, run the relevant [PentaPRO cases](skills/penta-pro/evals/scenarios.md), [Peer Review cases](skills/peer-review/evals/scenarios.md), [Cybersecurity cases](skills/cybersec/evals/scenarios.md), and [web cases](skills/ui-design-web/evals/scenarios.md), [Android UI cases](skills/ui-design-android/evals/scenarios.md) and [terminal UI cases](skills/ui-design-terminal/evals/scenarios.md). Check correct activation, preserved user decisions, meaningful defects versus false positives, honest evidence/coverage, and unintended edits. Compare matched tasks before claiming better accuracy, cost, or latency. Official format support does not establish a cross-vendor performance benchmark.

## Setup PentaPRO

**Entrypoint:** [skills/setup-pentapro/SKILL.md](skills/setup-pentapro/SKILL.md)

Set up the current repository for the collection: a template-based README in the chosen language, a missing project license selected by the developer, project instruction files (`AGENTS.md`, plus a `CLAUDE.md` import for Claude Code), merged Git defaults, appropriate issue-tracker and domain guidance, optional triage mappings, project facts and a PentaPRO handoff. The instruction template leaves `## Project Overview` and `## Coding Styles` empty for `$penta-pro` to fill after the consolidated specification.

### Example requests

```text
Use $setup-pentapro to configure this repository. Its purpose is to provide a CLI for tracking local tasks.
```

Supply a complementary description of the repository purpose; when omitted, setup inspects the repository to discover it. For an existing README, choose replace, complement, or skip; select the README language. When no project license exists, choose from GitHub license options before setup creates `LICENSE`. The bundled template comes from the developer-supplied README. See [README and license setup](skills/setup-pentapro/references/readme-and-license.md).

Full setup writes the bundled `assets/gitignore` and `assets/gitattributes` to root `.gitignore` and `.gitattributes`. Existing files receive only absent lines before their current content, preserving project-specific rule precedence. A repeat setup adds no duplicate lines and does not renormalize tracked files. `pro5 setup git-templates --project <root> --assets <installed-skill>/assets` performs this merge with an installed Pro5 binary and Git; if Pro5 is unavailable, manual setup follows the same contract and reports the missing automatic check.

Root `AGENTS.md` comes from the adaptable instruction template and preserves existing instructions. Setup does not add prompt logging or a motivational manifesto. `$penta-pro` later fills `## Project Overview` with the confirmed purpose and lifecycle status and `## Coding Styles` with the conventions the project actually follows. On Claude Code, setup creates `CLAUDE.md` containing only `@AGENTS.md`; other hosts keep `AGENTS.md` as the single source of truth. Plugin installation or an update alone does not modify project files; run full setup per project.

For a narrower instruction-only, README-only or license-only setup, request that scope explicitly.

### Output and working boundaries

A full setup may create or, after the selected treatment, update `README.md`, create a missing `LICENSE` after license selection, and update `AGENTS.md`, `.gitignore`, `.gitattributes`, relevant `docs/agents/` guidance, native change/archive directories and the selected host's agent directory; use the PentaPRO skill for an authorized specification. Preserve existing instructions, canonical domain records and tracker decisions. Remote labels, remotes and migrations require authority for those operations. Unavailable tools and unverified facts remain explicit.

### Next step

For specification work, invoke [PentaPRO](#pentapro) and describe the software, users, problem and first usable outcome.

### Provenance

Adapted from Matt Pocock's setup workflow (MIT). See [source notes](skills/setup-pentapro/references/sources.md) and [third-party notices](THIRD-PARTY-NOTICES.md#setup-pentapro).

### Resources

| Resource | Purpose |
| --- | --- |
| [Entrypoint](skills/setup-pentapro/SKILL.md) | Setup workflow and project instruction templates. |
| [Repository setup](skills/setup-pentapro/references/repository-setup.md) | Tracker, triage, domain, project facts and handoff procedure. |
| [README and license](skills/setup-pentapro/references/readme-and-license.md) | Project purpose, template, language and licensing choices. |
| [Factory setup](skills/setup-pentapro/references/factory-setup.md) | Native changes, cross-host agents, PDSA records, models and verification. |
| [PDSA protocol template](skills/setup-pentapro/assets/continuous-improvement.md) | Contextual execution, bounded recovery and orchestrator-owned learning. |
| [Run directory guide](skills/setup-pentapro/assets/runs-readme.md) | Durable state location, ownership and recovery boundaries; no active run at setup. |
| [Lessons template](skills/setup-pentapro/assets/lessons-learned.md) | Empty project record with evidence and confidence fields. |
| [Evaluation scenarios](skills/setup-pentapro/evals/scenarios.md) | Authored cases for full and scoped setup. |
| [Root instruction template](skills/setup-pentapro/assets/AGENTS.md) | Adaptable project guidance with empty Project Overview and Coding Styles sections, preserving existing instructions. |
| [Claude Code import template](skills/setup-pentapro/assets/CLAUDE.md) | `@AGENTS.md` import so Claude Code and other hosts share one source of truth. |
| [Git ignore template](skills/setup-pentapro/assets/gitignore) / [attributes template](skills/setup-pentapro/assets/gitattributes) | Defaults merged into dotted root Git files without duplicate additions. |


## PentaPRO

**Entrypoint:** [skills/penta-pro/SKILL.md](skills/penta-pro/SKILL.md)

For everyday software, PentaPRO is the canonical product record and the default starting point for specification work in a new project. [Setup PentaPRO](#setup-pentapro) can prepare the repository first but is not required. When setup has produced temporary root instruction fields, the first consolidated specification pass reconciles them with confirmed project facts and preserves unresolved fields.

Use PentaPRO when defining a product, specifying a substantial feature, maintaining an existing PentaPRO document, or checking whether the next increment is ready for development. It uses existing project information and asks about consequential gaps. Ordinary coding tasks and small, clear specification updates do not restart a full interview.

An exploration-only request stays in the conversation until the user asks to capture the findings. For a material change, PentaPRO compares the proposal with the current requirements and behavior, identifies compatibility commitments, and traces their effects across the pillars. Applicable project rules and amendments are linked from PROCESS.

### The five pillars

| Pillar | Focus |
| --- | --- |
| PRODUCT | Users, value, journeys, business rules, permissions, scope, and observable acceptance criteria. |
| PROJECT | Delivery constraints, resources, dependencies, risks, architecture, data, and contracts. |
| PRODUCTION | Installation, environments, updates, migration, support, monitoring, and recovery. |
| PROOF | Verification methods, concrete examples, failure cases, and acceptance evidence. |
| PROCESS | Tasks, responsibilities, execution authority, review, integration, and escalation. |

The preferred order for initial detail and document presentation is PRODUCT → PROJECT → PRODUCTION → PROOF → PROCESS. Establish behavior, acceptance criteria, and consequential conditions of real use in PRODUCT. Choose a feasible solution in PROJECT, detail its operation in PRODUCTION, then define complete checks and evidence in PROOF. Maintain PROCESS authority and resume state throughout. Reconcile affected pillars as decisions change; the order does not impose sequential development phases.

The template connects product strategy and stopping criteria to discovery evidence, outcomes, requirements, contracts, verification, and post-release learning. It includes a consolidated identifier and status model, increment readiness, decision and uncertainty records, privacy and accessibility considerations, delivery dependencies, documentation, launch and support readiness, and operational recovery evidence. Conditional profiles cover services, installed/offline apps, CLI tools, infrastructure, libraries, data/scientific workloads, AI features, embedded systems, interactive media, and commercial launch. For Android/KMP projects, an [additional overlay](skills/penta-pro/references/android-kmp.md) details cross-platform contracts, test boundaries, state retention, dependency lifetimes and release evidence within the five pillar directories. Combine profiles for hybrid products; they are not an exhaustive taxonomy.

Discovery resolves ambiguous domain terms with examples and counterexamples, compares material alternatives, and records the authority behind decisions. Binding principles become verifiable requirements. The selected increment includes a useful outcome and a check that can demonstrate it before later features exist. Detailed patterns address uncertain completion, retries, concurrent actions, access changes during queued work, and migration coexistence.

### Example requests

```text
Use $penta-pro to explore options for offline editing before we write the specification.
Use $penta-pro to interview me and create a specification for this project.
Use $penta-pro to resume the interview from pentapro/process/index.md.
Use $penta-pro to update the specification with these new requirements: ...
Use $penta-pro to review whether the first increment is ready for development.
```

### Output and working boundaries

A first specification is authored in `pentapro/changes/<name>/` using `change.md`, `product.md`, `project.md`, `production.md`, `proof.md` and `process.md`. Root topic files under the five pillars represent the consolidated baseline; initial scaffolds remain Pending until the implemented change is accepted and consolidated. `pro5 --root <repository-root> init` prepares those directories without overwriting records. If Pro5 is unavailable, use ordinary file tools to create the same documented scaffold and report the missing automatic checks. See [change specification](skills/penta-pro/references/change-specification.md).

Existing PentaPRO specifications require an inventory and reconciliation before the new topic files become authoritative. Preserve legacy paths as redirects when callers need them.

PentaPRO owns both the maintained five-pillar baseline and the specification inside active changes. The factory coordinates their lifecycle; Software Delivery plans and implements tasks. A completed or cancelled change moves to `pentapro/changes/archive/YYYY-MM-DD_<name>/`, with disposition and publication recorded separately. [Ownership and reconciliation](skills/penta-pro/references/document-maintenance.md#change-ownership).

Creation saves the first draft in the selected format and location before pausing for answers. The initializer creates linked topic drafts across all five pillars. Later rounds update the affected records, with stable IDs or locators and links to authoritative definitions. PROCESS records `In progress` for material updates across files and `Consistent` after reconciliation. Resumption inspects actual contents and completes any interrupted update. Proposed changes retain their baseline, compatibility commitments, and separate status until settled.

For consequential ideas, PentaPRO records a working hypothesis and challenges it from the perspectives that could change the decision. Before handoff or authorized implementation, it reviews the consolidated specification by reconstructing a representative journey from the artifacts, comparing that reading with confirmed intent, and tracing material dependencies through the pillars. PROCESS holds the scoped review result, open items and next action. The author can run this review directly. Fresh independent review is available when authorized and supported by the host. [Specification review](skills/penta-pro/references/specification-review.md)

The skill distinguishes confirmed information, proposals, and pending decisions. Routine decisions made within explicit delegation are attributed to the agent and can be settled for readiness without being presented as user requirements or document acceptance. When the user is unavailable, retain consequential blockers and complete independent specification work. If saving is unavailable, return an explicitly unsaved draft.

PentaPRO drafts from accessible evidence and delegated choices with provenance. It identifies unresolved research, baselines, legal applicability, approvals, and test evidence. The interview targets consequential missing decisions. All five pillars remain, with coverage recorded as included, linked, pending, deferred, or not applicable. Larger specifications can link feature details, increment plans, and contracts from their owning pillar. The skill loads specialized forms and examples as needed.

Critical product rules should have concrete input/output examples independent of the implementation. PROOF identifies realistic regressions that planned assertions must detect and checks that reported execution actually exercises them. Planned checks remain `Unverified` until executed. Specification readiness, document acceptance, implementation verification, and release acceptance are separate states. Creating or updating a specification does not itself authorize implementation or release; existing authorization remains valid.

A sufficiently specified increment can be ready for implementation while its future software tests remain unverified. An unresolved product decision blocks the work that depends on it. When the request requires the entire selected scope specified first, readiness must cover that scope before coding. Acceptance records the responsible person's actual decision, scope, revision, and conditions. The handoff carries enough linked context for an implementer who did not attend the interview. Exploration and review preserve their next action in the conversation unless specification writing is authorized.

The workflow is model-neutral. Use a host that can load the complete skill folder and relevant project context. Disclose missing capabilities rather than inventing answers or verification results. Package compatibility does not establish identical quality across models.

### Resources

| Resource | Purpose |
| --- | --- |
| [Entrypoint](skills/penta-pro/SKILL.md) | Scope, interview workflow, document maintenance, readiness, and handoff. |
| [Template index](skills/penta-pro/assets/penta-pro-template.md) | Authoring guidance and links to the five pillar templates. |
| [Scaffold guidance](skills/penta-pro/SKILL.md) | `pro5 --root <repository-root> init` creates the five-pillar specification in a repository root, preserving existing files; native tests cover the scaffold and safety refusals. |
| [Document maintenance](skills/penta-pro/references/document-maintenance.md) | Canonical ownership, coordinated updates, resumption, and migration. |
| [Focused discovery](skills/penta-pro/references/discovery.md) | Conditional techniques for unclear intent, dependent questions, alternatives, and consequential missing information. |
| [Specification review](skills/penta-pro/references/specification-review.md) | Artifact-based comprehension, cross-pillar checks, finding resolution and readiness handoff. |
| [Software profiles](skills/penta-pro/references/software-profiles.md) | Coverage prompts for software types and cross-cutting concerns, including accessibility, privacy, and impacts on people and the environment. |
| [Specification patterns](skills/penta-pro/references/specification-patterns.md) | Conditional forms for data, interfaces, decisions, threats, evidence, and runbooks. |
| [Worked example](skills/penta-pro/references/worked-example.md) | Fictional example of linked requirements and planned evidence, with explicit uncertainty. |
| [Analyst review assessment](skills/penta-pro/references/analyst-review-assessment.md) | Assessment of the supplied reviews, adopted improvements, and recommendations adapted or not adopted. |
| [Source notes](skills/penta-pro/references/sources.md) | Discovery, proposal, project-rule, and operational research, with inspected revisions and adaptation decisions. |
| [Evaluation scenarios](skills/penta-pro/evals/scenarios.md) | Discovery, interview, update, delegation, and scope cases, with validation records. |
| [OpenAI metadata](skills/penta-pro/agents/openai.yaml) | Optional Codex display metadata and example invocation. |

For creation, read the template index and five pillar templates. For updates and reviews, consult relevant sections for structural gaps or readiness. Screen profiles for new specifications or material scope changes and read detailed patterns as needed. Source notes, the analyst assessment, and evaluation cases are maintainer resources.

## Peer Review

**Entrypoint:** [skills/peer-review/SKILL.md](skills/peer-review/SKILL.md)

Use Peer Review for backend services, frontend applications, Android software, and the effectiveness of their tests. It supports local edits, selected files or snippets, pull requests, commit comparisons, independent second opinions, and re-review after fixes. Reports separate substantiated defects, verification gaps, optional improvements, and remaining release requirements.

### Example requests

```text
Use $peer-review to review all my uncommitted changes, including new files.
Use $peer-review to review this branch against origin/main, including the local edits.
Use $peer-review to review the selected PR against the requirements and checks in pentapro/product/overview.md and pentapro/proof/traceability.md.
Use $peer-review to review the changed tests for assertions that would miss the regressions they claim to detect.
Use $peer-review to review the Android release changes, focusing on lifecycle and data migration.
Use $peer-review to re-review the fixes for CR-001 and CR-002 on the current revision.
Use $peer-review to prepare a handoff for an independent reviewer in another session.
```

`origin/main` is an example; use the actual intended base. A committed comparison and the current worktree are different scopes. With no named target, the skill starts with uncommitted work, including staged, unstaged, and relevant untracked files, and identifies comparisons that need clarification.

An explicitly selected file or source snippet can be reviewed without Git or an earlier version. The reviewer assesses current behavior and reports origin as `Unknown` when history is unavailable; it does not invent a regression claim or source location.

### Findings, verdicts, and boundaries

Findings include a real location or precise snippet label, reachable trigger, expected/actual behavior, impact, evidence, confidence, correction direction, and regression check. Severity uses P0–P3 with an explicit blocking disposition. Expected results come from authoritative product rules and examples, independently of the implementation and its tests. Zero findings is valid; there is no finding quota.

The report gives coverage, evidence, limitations, and one verdict:

- `Changes requested`: validated blocking findings remain.
- `No blocking findings`: the agreed review is complete without validated blockers.
- `Incomplete`: material context or coverage is missing.

The review preserves the selected source and Git state. Fixes, remote comments or approvals, merging, and releasing follow actual user authorization and project gates. Reports and filled handoffs belong to the reviewed project or requested output location, not the reusable skill folder. Existing `REVIEW.md` guidance is optional; the skill does not create or change project policy automatically.

The reviewer follows consequential behavior from its contract through entry points, guards, effects, and consumers. Concrete inputs and event order help investigate authorization, races, retries, and stale asynchronous results. Existing protections and unknown premises are checked before retaining a finding. Cross-file change maps and guided summaries are reconciled with the full in-scope diff. For related PRs, the skill checks shared behavior and distinguishes branch evidence from the actual integration state. [Conditional coordination guidance](skills/peer-review/references/independent-review.md#coordinate-related-changes) covers owners, dependencies, review capacity and workflow evaluation without imposing queue limits or authorizing Git integration.

The [automated-check layer](skills/peer-review/references/verification.md#establish-automated-check-evidence) separates formatting/static/build checks, security/secret scans and behavioral tests from semantic review. Evidence must match the snapshot; required gates retain their consequences. Migrations, authentication/configuration, dependencies and weakened test/CI protection trigger deeper tracing. Test retirement or replacement is assessed against the affected contract and remaining protection. For known escaped defects, the [learning loop](skills/peer-review/references/verification.md#learn-from-escaped-defects) connects the root cause to a meaningful regression check and proportionate process improvement under the existing authorization.

Follow-up reviews compare the current snapshot with the last reviewed one, check outstanding findings and trace affected paths. For consequential releases, the reviewer checks what the proposed recovery would actually restore. [Focused re-review](skills/peer-review/references/independent-review.md#focus-the-next-pass) · [Risk and recovery](skills/peer-review/references/review-method.md#choose-proportionate-depth)

### Test effectiveness

Peer Review examines the tests relied on for changed behavior, including their discovery, fixtures, real subject, assertions, and completion. It asks which realistic wrong behavior would still pass.

- Inspect tautologies, unused matchers, swallowed failures, unawaited assertions, and conditional or empty-case verification.
- Check whether mocks replace the behavior under review and whether shared fixtures, mock history, or automatic retries hide a failure.
- Derive expected results from the contract. Review skips, focus filters, weakened assertions, and regenerated snapshots against any authorized requirement change.
- Inspect helpers and framework semantics before judging a smoke test, snapshot, interaction check, or type assertion.

The verification guidance incorporates lessons from Hollowtest. Its CLI is optional and must support the actual language and runner. Static diagnostics and scores are review evidence to investigate. Mutation probes use a disposable copy and a passing baseline, then distinguish meaningful assertion failures from equivalent mutations, compilation errors, timeouts, and incorrect test selection. The [verification guide](skills/peer-review/references/verification.md) contains the detailed checks and execution boundaries.

### Independent review and models

A practical workflow is:

```text
Implementer -> project checks -> fresh reviewer -> validated findings
           <- focused fixes  <-                  |
           -> relevant checks -> re-review ------+
```

The reviewer receives requirements, actual source/snapshot access, contracts, and check evidence. It does not need the implementer's full conversation. A fresh session of the same capable model can provide independence; a different model may add diversity.

For example, use the current session model for implementation and a fresh session of the same capable model for review when available in the host. Select the reviewer through model/session controls or authorized orchestration; installing this package does not select or change a model. Evaluate the arrangement on validated defects, material misses, false positives, time, and cost. No model-pair benchmark is claimed.

### Hosted review environments

Confirm how a managed reviewer receives instructions. Including only the body of `SKILL.md` does not transfer supporting references or execution capabilities. Claude's [managed Code Review customization](https://code.claude.com/docs/en/code-review-customize) can include skill text through its review policy but does not load supporting files. This differs from a local Claude Code session loading the complete directory. Supply needed guidance through that service's supported configuration and qualify coverage when references or execution are unavailable.

### Resources

| Resource | Purpose |
| --- | --- |
| [Entrypoint](skills/peer-review/SKILL.md) | Scope, routing, evidence requirements, independence, and follow-up. |
| [Review method](skills/peer-review/references/review-method.md) | Target selection, trusted policy, confidence, severity, coverage, and verdicts. |
| [Backend](skills/peer-review/references/backend.md) | APIs, authorization, data, concurrency, failure recovery, and operations. |
| [Frontend](skills/peer-review/references/frontend.md) | UI state, contracts, accessibility, browser boundaries, and performance. |
| [Android](skills/peer-review/references/android.md) | Lifecycle, coroutines, Flow, Compose/Views, platform security, and release variants. |
| [Android/KMP test effectiveness](skills/peer-review/references/android-testing.md) | Coroutine schedulers, Flow, Compose synchronization, restoration and target coverage. |
| [Verification](skills/peer-review/references/verification.md) | Test effectiveness, assertion execution, false-positive checks, isolated mutation probes, model correspondence, performance claims, and evidence reporting. |
| [Independent review](skills/peer-review/references/independent-review.md) | Fresh context, model selection, review lenses, and feedback loops. |
| [Report template](skills/peer-review/assets/review-report-template.md) | Optional structure for substantial or saved reviews. |
| [Handoff template](skills/peer-review/assets/review-handoff-template.md) | Factual packet for another reviewer or model. |
| [Source research](skills/peer-review/references/sources.md) | Original sources, official guidance, and synthesis decisions. |
| [Evaluation scenarios](skills/peer-review/evals/scenarios.md) | Calibration, scope, policy, host behavior, and validation records. |
| [OpenAI metadata](skills/peer-review/agents/openai.yaml) | Optional Codex display metadata and example invocation. |

Android/KMP guidance also examines typed-result fallback/decoding semantics, dependency lifetimes and shared-platform boundaries. Test review distinguishes scheduler/clock ownership, conflated Flow states, device execution and actual OS restoration.

Load the review method and applicable references. Source research and evaluation cases are maintainer resources, not required context for every review. The package is an original synthesis, not an installer or runtime wrapper around upstream skills.

## Cybersecurity

**Entrypoint:** [skills/cybersec/SKILL.md](skills/cybersec/SKILL.md)

Use Cybersecurity for explicit security assessments, threat modeling, secure implementation, hardening, and security readiness checks. It covers web/frontends, backend/APIs, desktop/native applications, Android/iOS, CI/CD, supply chains, cloud/IaC/containers, enterprise IT, and AI/agentic systems when present. It selects the relevant surfaces instead of running every checklist for every project.

### Modes and limits

Threat modeling produces assets, trust boundaries, credible abuse cases, controls, and planned verification. Repository audits inspect the current snapshot unless a narrower target is specified; they preserve reviewed files. Secure-build/hardening mode implements only security work already authorized and verifies affected controls. Readiness mode evaluates the requested gate, including detection, containment, recovery, and risk ownership.

No model or skill can predict every attack or establish invulnerability. Cybersecurity identifies supported vulnerabilities, credible threats, control gaps, and residual/unassessed risk. Source configuration, deployed controls, and runtime evidence are separate. Framework alignment or passing scans does not establish certification, compliance, or full release approval.

Live scans, exploitation, fuzzing, credential tests, shared-system testing, production changes, and external data transfers require authorization covering the specific actions, targets, methods, environment, and limits. Existing valid authorization is reused. An audit does not itself authorize fixes, installations, deployment, or secret/IAM changes.

### Example requests

```text
Use $cybersec to assess this repository's security controls and report findings and unreviewed areas. Keep the source unchanged.
Use $cybersec to threat-model the architecture in pentapro/project/architecture.md, including abuse cases and verification plans.
Use $cybersec to map this project's relevant threats to controls, tests, and gaps, including cross-component attack chains. Save the assessment to docs/security-assessment.md.
Use $cybersec to review this desktop app's IPC, local-file access, installer, and update boundaries.
Use $cybersec to review the Android and iOS release configuration and API trust boundaries.
Use $cybersec to assess CI/CD, dependencies, IaC, cloud IAM, and container isolation without live scans.
Use $cybersec to review IT identity, endpoint, network, and recovery policies; distinguish policy from operational evidence.
Use $cybersec to implement the approved fixes for SEC-001 and SEC-002 in this local test environment, then verify them.
Use $cybersec to re-assess the requested release-security gate and write docs/security-assessment.md.
```

### Coverage and findings

Substantial reports include the selected target/snapshot, relevant baseline/versions, credible threats, evidence-backed findings, and control coverage. Each relevant area is marked Assessed, Partially assessed, Not assessed, or Not applicable with a reason. Findings distinguish impact-based priority from confidence, test results, and treatment state; a changed but unverified fix is not a resolved vulnerability. Hypotheses remain investigation items rather than confirmed defects.

The coverage map connects material threats to controls, verification evidence, residual gaps, and responsible next actions. It considers attacks that combine weaknesses across components and tests whether fixes block unauthorized effects while preserving legitimate behavior. Reassess affected coverage after meaningful system or threat changes. Narrow reviews stay concise; the skill does not impose a full matrix on every change, assign an invented security score, or start continuous monitoring.

Mobile guidance also covers packaged configuration versus privileged secrets, credential storage/backups, HTTP logging, trusted destinations and refresh/logout races across actual platform implementations.

Concrete traces connect attacker-controlled input, the protected resource and rule, actual enforcement, effects, and counterevidence. Mechanism checks include queued work and caches after permission changes, concurrent one-use actions, resource limits before allocation, native length arithmetic, password hashing, token lifecycle, and cryptographic library use. Authorization checks pair an existing protected resource and an allowed actor with the prohibited case, then inspect data and side effects after denial.

The assessment can conclude `Action required`, `No blocking findings` within completed agreed coverage, or `Incomplete` when material evidence is missing. Zero findings is valid. Reports and filled templates belong in the target project or requested location; report files are written only when requested or required by the calling workflow. Without project artifacts, the output is a plan or scoped threat model rather than a fabricated audit.

The skill was informed by Silva97's [Bem-vindo ao ciberapocalipse](https://www.tabnews.com.br/Silva97/bem-vindo-ao-ciberapocalipse) and accessible related material, with technical guidance checked against primary NIST, OWASP, and platform sources. Opinionated article claims are not treated as standards. See [source notes](skills/cybersec/references/sources.md) for access limits and [third-party notices](THIRD-PARTY-NOTICES.md) for attribution.

### Resources

| Resource | Purpose |
| --- | --- |
| [Entrypoint](skills/cybersec/SKILL.md) | Modes, authority, target scope, routing, and working loop. |
| [Assessment method](skills/cybersec/references/assessment-method.md) | Threat reasoning, repository baseline, evidence, severity/status, coverage, and conclusions. |
| [Threat coverage and verification](skills/cybersec/references/threat-coverage.md) | Traceable coverage, combined attack paths, negative/positive checks, structural guarantees, security-model limits, and reassessment triggers. |
| [Web and API](skills/cybersec/references/web-api.md) | Browser/service trust, authorization, business logic, inputs, and data. |
| [Credential and cryptographic controls](skills/cybersec/references/web-api.md#credentials-and-cryptographic-controls) | Passwords, security tokens, encryption, and key handling across relevant platforms. |
| [Desktop and native](skills/cybersec/references/desktop-native.md) | IPC/bridges, file access, privileged helpers, distribution, updates, and native boundaries. |
| [Mobile](skills/cybersec/references/mobile.md) | Android/iOS release, platform, storage, network, and inter-app boundaries. |
| [DevOps and supply chain](skills/cybersec/references/devops-supply-chain.md) | Dependencies, CI/build/artifact trust, cloud, IaC, containers, and Kubernetes. |
| [IT operations](skills/cybersec/references/it-operations.md) | Assets, enterprise identities, endpoints, networks, incident readiness, and recovery. |
| [AI and agentic systems](skills/cybersec/references/ai-agentic.md) | Prompt/tool boundaries, retrieval/memory isolation, unsafe output, and action scope. |
| [Assessment template](skills/cybersec/assets/security-assessment-template.md) | Adaptable threat/control/finding/evidence report. |
| [Source notes](skills/cybersec/references/sources.md) | Article attribution, primary sources, adaptation decisions, and unavailable readings. |
| [Evaluation scenarios](skills/cybersec/evals/scenarios.md) | Discovery, platform/CI/IT risks, guard controls, authorization, evidence, and validation records. |
| [OpenAI metadata](skills/cybersec/agents/openai.yaml) | Optional host display metadata and invocation prompt; no model selection. |

## UI Design Web

Use [UI Design Web](skills/ui-design-web/SKILL.md) for browser screens, responsive layout, navigation, semantics and authorized implementation. Keep the existing design system and canonical screen contract. Its `pro5 prototype check` and `pro5 prototype build --template <skill>/assets/prototype/viewer.html` commands are the standard route when available to validate declared token pairs and build local HTML galleries; if Pro5 or the prototype family is unavailable or incompatible, preserve inputs and report the missing automatic checks. These checks do not establish full accessibility or production usability.

```text
Use $ui-design-web to specify the checkout's loading, failure and keyboard states in the active change, then implement the reviewed flow with existing components.
```

## UI Design Android

Use [UI Design Android](skills/ui-design-android/SKILL.md) for native Compose/Views interaction, lifecycle, navigation, accessibility and authorized implementation. It owns the screen contract; Android test-authoring packages implement checks, Peer Review assesses source defects and Cybersecurity owns security assessment. Browser concepts cannot establish native behavior.

```text
Use $ui-design-android to define and implement the offline-editing journey, preserving current app decisions; verify relevant native states and report unavailable device evidence.
```

## UI Design Terminal

Use [UI Design Terminal](skills/ui-design-terminal/SKILL.md) for CLI output and interactive TUIs: hierarchy, labels/units, real viewport and selection visibility, resize, keyboard/help, progress/cancellation and recovery. Choose CLI versus TUI for the task; redirected structured output needs a separate contract. Text presence, captured rendering, task execution and developer acceptance are separate claims.

```text
Use $ui-design-terminal to compare the reference's dense statistics journey with the proposed TUI at normal and constrained sizes before expanding the implementation.
```

All three packages are standalone. The owning task agent selects the relevant platform skill; mixed-platform work can select several for distinct outcomes. Proposed UI detail belongs in the active change, or the established project screen contract; update baseline PRODUCT only after result acceptance. [UI migration and preservation](docs/history/migrations/ui-skill-migration.md) explains the retired name, custom installations, resource destinations and safe repeat behavior.

## Diagnose Defect

Use for an ambiguous failure, intermittent regression, or slowdown that needs a discriminating reproduction. For example, “Diagnose why retries sometimes lose a queued job.” The result records the cause evidence and remaining uncertainty. A fix and its verification follow the requested scope. [Skill](skills/diagnose-defect/SKILL.md) · [Bisection and input reduction](skills/diagnose-defect/references/localization.md)

## Behavior Testing

Use when behavior tests are the primary deliverable or test-first implementation is requested. For example, “Add a regression test for submitting twice after a lost response.” Ordinary implementation includes its own regression checks. For native Android test authoring, select the applicable native helper. [Skill](skills/behavior-testing/SKILL.md) · [Test design and intermittent failures](skills/behavior-testing/references/test-design.md)

## HTTP API

Use for concrete server changes under an existing or authorized contract. For example, “Implement this endpoint with retry-safe writes and preserve current client errors.” The output includes contract and implementation changes, caller impact, and executed checks. [Skill](skills/http-api/SKILL.md) · [Limits, caching, and endpoint evolution](skills/http-api/references/lifecycle.md)

## MCP Server

Use to implement an MCP server or an exposed capability. For example, “Expose the existing document lookup through our supported MCP client.” Keep protocol revision, transport, permission enforcement, and downstream test effects explicit. The protocol reference covers modern and legacy clients, including shared endpoints. [Skill](skills/mcp-server/SKILL.md) · [Revision checks](skills/mcp-server/references/protocol-revisions.md) · [Remote authorization](skills/mcp-server/references/authorization.md) · [Tool contracts and task evaluation](skills/mcp-server/references/tool-contracts-and-evaluation.md)

## Software Factory

Describe the desired software outcome to the host main agent with `$software-factory`. A developer-invoked request runs one sprint, or its announced multi-change sequence when discovery finds multiple separable changes: discovery resolves consequential questions before starting; afterward the orchestrator continues autonomously through specification review, implementation, verification and independent review to delivery ready for human evaluation, without requiring per-task prompts or per-slice approval. When focused discovery finds two or more separable features, modifications or fixes, the orchestrator announces the unique two/three-word identities, each outcome/scope and dependency order before opening the first change; one cohesive feature or increment remains one change, single-change and narrower routes stay unchanged, and only one active change exists at a time. The announced plan lives in the existing active `process.md`/`change.md` and run record—no backlog or parallel state store. After each closure the next planned change starts immediately in the same request/session; normal consequential questions and blockers still interrupt only dependent work, and default per-change result acceptance remains unless exact recorded developer wording authorizes the whole planned sequence through closure/delivery. Route proportionately: clear localized bugs or improvements use direct affected checks, unclear-cause defects use Diagnose Defect, and material behavior follows the reviewed change contract. Preflight verbatim acceptance commands and lifecycle/timing claims before specification review; parallel read-only roles sharing a checkout serialize or isolate full timing-sensitive build/test suites, recording reruns without claiming unproven causes. Routine technical choices remain delegated; non-trivial decisions are recorded in the owning change record. Only an explicit stop, mandatory gate or named critical blocker interrupts execution. Read-only roles return all findings once, labeled blocking or non-blocking; the orchestrator batches accepted corrections and stops after two editorial-only rounds. When the result is ready, one explicit approval authorizes consolidation, archival, commit and normal push by default; separate/local-only instructions prevail. Acceptance asks for one decision, not one reply per editorial note. Feedback before delivery readiness returns to the affected specification/tasks and checks; a correction request after human evaluation starts a new linked sprint without silently reopening the prior one. No SDD CLI or configurable schema is required. See the [native lifecycle](skills/software-factory/references/execution.md), [fixed records](skills/software-factory/references/change-records.md) and [closure/recovery](skills/software-factory/references/closure.md).

The [first pilot](https://github.com/teknolista/pentapro/blob/29af871895e36ebce7fbda40138c47fc0d2fc5b1/docs/retrospectiva-piloto-fabrica-2026-11-19.md) exercised local implementation, separate review, repeated setup verification and archival. Custom-role selection and configured models remain unverified in the tested host. Confirm those capabilities in your client before requiring them as delivery gates. Use the [change checklist](docs/guides/guia-fabrica-changes.md) for adoption. For host/tool readiness and known capability gaps, see the [host readiness checklist](docs/reference/host-readiness-checklist.md) and [factory capability matrix](docs/reference/factory-capability-matrix.md).

### Durable execution records

Factory runs and substantial dependent multi-agent changes use one `docs/agents/runs/<run-id>/run.json`, or an approved existing equivalent. The orchestrator alone checkpoints it before delegation, after checked results, before/after external effects and during recovery. It stores English summaries, canonical contract links, owners, pending work, required gates and snapshot-bound evidence. Small bounded single-agent edits can remain lightweight. Setup prepares the [directory guide](skills/setup-pentapro/assets/runs-readme.md) without creating a fictional active run or replacing existing records.

The Pro5 bookkeeping commands `pro5 run snapshot|scope|init|check|save` (with `status`/`reconcile` diagnostics) use an installed Pro5 binary and Git; `pro5 events append|summary` and `pro5 receipt exec|verify` cover invocation history and command receipts. `run` detects outdated record writers, stale hashes on passed gates, incomplete required gates and unfinished work at completion; saves use a per-run lock and atomic replacement. `scope` reports `all`, `source` and `change` hashes plus active contract file hashes. `source` excludes change records and `docs/agents/` process records. A gate may declare a `basis`: `change` for specification review, `source` for code, tests and review, or `all` for repository-wide checks. A contract-only edit then invalidates only specification evidence; a normative contract change still requires an explicit source-gate reset. Gate IDs stay stable across retries, so attempts update one gate instead of creating history rows. Follow the [record format and recovery procedure](skills/software-factory/references/run-records.md) for commands, prerequisites and limits. When the installed Pro5 binary provides the family, these commands are the standard deterministic route; if Pro5 or that family is unavailable or incompatible, record the reason, report the missing automatic checks and use an approved equivalent without waiving gates. Check actual files and remote effects before replaying interrupted operations. A local record cannot certify a review or remote publication by itself.

The hashes exclude run metadata and any historical local prompt log; ignored untracked outputs and external inputs need separate evidence. Preserve historical evidence when invalidating a gate. Choose project policy for versioning sanitized checkpoints; Pro5 commands never stage, commit or publish them. Post-push records can remain local for the next authorized commit. Existing customized projects adopt this contract through reviewed reconciliation. See the [local directory guide](docs/agents/runs/README.md) and [executed recovery controls](docs/reference/factory-run-persistence.md).

### Invocation history and efficiency

Factory-role calls use append-only `docs/agents/runs/<run-id>/events.jsonl` beside the existing state record. Reuse the execution across prompts, sessions and retries; a prompt or agent does not create a directory. Standalone factory roles use one minimal real assignment run; ordinary skill calls remain outside this history. Only the orchestrator records sanitized reasons, expected/actual outcomes, evidence and observed timing/usage. Unknown metrics remain unavailable. Requested models/effort are separate from observed values.

The [event contract and `pro5 events` commands](skills/software-factory/references/invocation-events.md) support explicit appends and per-run summaries without scanning other runs. Failed capture before managed dispatch holds dispatch; after observed effects reconcile state and retry recording only. Events are not proof of complete host capture. Retrospectives can examine rework, repeated assignments, handoff waits and cost per verified outcome without treating fewer reviews as better. A lightweight metrics pilot uses the existing run-local `pro5 metrics record` ledger for a bounded set of observed values on representative changes (orchestrator writer, read-only retrospective, unknown values kept null/unknown; no new dashboard or mandatory gate); see the [retrospective guidance](skills/software-factory/references/retrospective.md). Lessons reference this evidence and remain separate long-lived knowledge. Choose retention/versioning explicitly; no automatic history deletion, hooks, global configuration or telemetry service is installed. Existing projects adopt the guidance through reviewed setup reconciliation.

### Continuous improvement with PDSA

All six factory roles (logical IDs `factory-spec`, `factory-implementer`, `factory-verifier`, `factory-reviewer`, `factory-retrospective`, `factory-shipper`) use a short Plan-Do-Study-Act cycle, including isolated invocations. Plan against the current project, skills, relevant lessons and checks; execute the task; study results and unexpected conditions; then make authorized corrections and rerun affected checks. Read-only roles report source corrections to their authorized owner. Repeated correction is bounded to two attempts per failure, stopping sooner without progress.

Agents return the outcome, evidence/gaps, a concise PDSA summary and any useful lesson candidate; they do not write the shared lessons record. The orchestrator checks evidence, separates cause hypotheses from confirmed causes, consolidates duplicates and alone records lessons in `docs/agents/lessons-learned.md` or the project's established equivalent. For standalone agent calls, the invoking main session serves as orchestrator. Logical names must map to the discovered host IDs; for example OpenCode uses `factory-shipper` from its filename rather than an assumed `factory_shipper` alias. If a custom agent runs as the main session directly, it finishes its role before visibly taking the recording responsibility. If recording is unavailable, the candidate is returned with persistence pending. No new lesson is a valid outcome.

Full `setup-pentapro` installs the [PDSA protocol](skills/setup-pentapro/assets/continuous-improvement.md), an [empty lessons record](skills/setup-pentapro/assets/lessons-learned.md), and project instruction pointers while preserving existing customizations and lesson history. A narrower instruction-only setup leaves these artifacts untouched. Agents consult relevant lessons on the next task and revalidate their applicability. Lessons record context, evidence, confidence, correction, prevention hypothesis, status and next verification; every entry is written in English even when the developer keeps PentaPRO specifications in Portuguese, so the collection can reuse lessons for future skill improvements. Lessons never override project policy or grant permission.

Lessons persisted after commit or push may remain local until the next authorized commit. The orchestrator reports persistence and publication separately. This process does not automatically rewrite skills or retrain models. Structural validation and authored scenarios do not establish improved quality or lower cost; evaluate actual runs before making those claims.

## Software Delivery

Coordinate dependent tasks and verify the integrated result. For example, “Implement the accepted retry change across the API, worker and existing clients.” Use the governing baseline and applicable active change, or establish the intended behavior from the request and existing project contracts. Reconcile material changes with the owning records and keep verification tied to the resulting revision. A clear localized change can use its domain procedure directly. See [Software Delivery](skills/software-delivery/SKILL.md) and its [change contract guide](skills/software-delivery/references/change-contracts.md).

## Production Operations

Use [Production Operations](skills/production-operations/SKILL.md) to choose a deployment model, configure infrastructure and CI/CD, release an exact backend revision, or operate and recover a hosted service. It covers APIs, functions, containers, workers, scheduled and batch jobs, Kubernetes, VMs and stateful dependencies. Load the relevant [AWS](skills/production-operations/references/providers/aws.md), [Azure](skills/production-operations/references/providers/azure.md), [Google Cloud](skills/production-operations/references/providers/gcp.md), [Cloudflare](skills/production-operations/references/providers/cloudflare.md) or [VPS](skills/production-operations/references/providers/vps.md) guide.

Give the agent the repository and release ref, exact target environment and resource identifiers, approved login or runner, allowed changes and cost scope, and links to the relevant deployment and recovery procedures. Complete human login, MFA or consent directly with the provider. Supply references to secrets in the approved vault or CI store. The [access guide](skills/production-operations/references/access-and-mcp.md) separates bootstrap, pipeline, runtime and observation identities and explains when to use an official MCP server, CLI or the existing pipeline.

```text
Use $production-operations to compare AWS, Cloudflare, and a VPS for this API. Identify compatibility, cost assumptions, and what access staging needs.
Use $production-operations to prepare the Cloud Run staging pipeline with federated CI access. Validate the repository changes and provide the bootstrap handoff.
Use $production-operations to deploy this image digest to the authorized staging ECS service and verify the running revision and critical API flow.
```

The [deployment brief](skills/production-operations/assets/deployment-brief.md) captures inputs and authority. The [operations record](skills/production-operations/assets/operations-record.md) captures what ran, which revision served, observed checks and recovery evidence. See the [worked examples](skills/production-operations/references/worked-examples.md), [evaluation scenarios](skills/production-operations/evals/scenarios.md) and [source notes](skills/production-operations/references/sources.md). Cloud credentials and MCP tools are configured separately for the actual target.

## Technical Research

Resolve technical uncertainty with traceable evidence. Read [skills/technical-research/SKILL.md](skills/technical-research/SKILL.md) for scope and conditional resources. Invoke `$technical-research` for this outcome. Existing project tools, contracts and authorization remain authoritative.


## PentaPRO Engine

Use `$pentapro-engine` when working on Pro5 itself: `src/`, `test/`, `scripts/engine/`, the parity ledger or the Engine CI and release tooling. The skill orients the agent in the module map, enforces one ledger row per pinned surface and a pinned registry hash, requires every integration test target to be declared in `Cargo.toml`, reminds that a `#![cfg(windows)]` file is invisible to Linux clippy, and names the evidence commands for performance, advisories, release artifacts and the capability matrix. Lifecycle stays with [Software Factory](#software-factory), independent assessment with [Peer Review](#peer-review) and security review with [Cybersecurity](#cybersecurity). See [the skill](skills/pentapro-engine/SKILL.md) and the [parity ledger reference](skills/pentapro-engine/references/parity-ledger.md).

## Git Ship

Review, commit and publish an authorized Git snapshot, and prepare a pull request when asked. Read [skills/git-ship/SKILL.md](skills/git-ship/SKILL.md) for scope and conditional resources. Existing project tools, contracts and authorization remain authoritative.

```text
Use $git-ship to review this branch, commit the intended fix and push it.
Use $git-ship to commit only docs/ and src/api/ and push the current branch.
Use $git-ship to draft the PR body for these commits against main.
```

A ship request covers review, the requested commit and a normal push of the reviewed branch; a PR request produces a draft body. Stated paths or a scope bound what is reviewed and committed, and unrelated staged or unstaged work is preserved rather than absorbed. Reviewing does not license opportunistic fixes: a blocker is reported and stopped, and correcting it is separate work.

The workflow keeps the safety boundaries visible: mutable Git state is established before anything changes, the candidate commit is inspected exactly, secrets are checked across the whole outgoing range including values added and later deleted, and the remote ref is confirmed at the effective push repository against the recorded reviewed commit ID. Environment failures are treated explicitly — an index lock, a network or credential failure, or a failing required hook stops or leaves publication `Unverified` instead of being bypassed. Merging, auto-merge, deployment, force-push, amend and history rewrite remain outside this authorization. Invoke `$git-ship` for this outcome.

## Agent Instructions

Maintain portable software-development agent guidance. Read [skills/agent-instructions/SKILL.md](skills/agent-instructions/SKILL.md) for scope and conditional resources. Invoke `$agent-instructions` for this outcome. Existing project tools, contracts and authorization remain authoritative.

## Native Android implementation and testing

These helpers implement concrete native Kotlin/JVM/Android changes. They do not create another specification or assessment workflow. Design and implement Android screens through UI Design Android's conditional Compose/presentation/navigation references; assess Android security through Cybersecurity's Android controls. Review source and test effectiveness through Peer Review. [Ownership and every source destination](docs/reference/SKILL-ROUTING.md) explain the boundaries.

| Helper | Example request | Main supporting resources |
| --- | --- | --- |
| [android-module-structure](skills/android-module-structure/SKILL.md) | Add the approved notes data module using the existing Gradle conventions. | [Build logic](skills/android-module-structure/references/build-logic.md), [execution](skills/android-module-structure/references/execution.md), [maintenance cases](skills/android-module-structure/evals/scenarios.md) |
| [android-data-layer](skills/android-data-layer/SKILL.md) | Implement atomic refresh while retaining cached notes after failure. | Repository/storage/transport procedures and typed-domain examples in the entrypoint |
| [android-error-handling](skills/android-error-handling/SKILL.md) | Implement cancellation-preserving HTTP error mapping with TLS failures distinguished. | Typed Result and Ktor boundary examples in the entrypoint |
| [android-di-koin](skills/android-di-koin/SKILL.md) | Wire the existing repository and destination ViewModel with the correct owner. | Binding, startup and lifetime procedures in the entrypoint |
| [android-background](skills/android-background/SKILL.md) | Implement an account-scoped idempotent synchronization worker. | WorkManager retry/initialization and Koin procedures in the entrypoint |
| [android-unit-testing](skills/android-unit-testing/SKILL.md) | Write a deterministic test for a delayed refresh cancelled during logout. | [Case catalogue](skills/android-unit-testing/references/test-cases.md), [Notes fake](skills/android-unit-testing/references/notes-fake.md) |
| [android-integration-testing](skills/android-integration-testing/SKILL.md) | Write the Room migration/data-preservation test for this schema update. | Native boundary, storage and transport test procedures in the entrypoint |
| [android-ui-testing](skills/android-ui-testing/SKILL.md) | Write a device test for the retry button and retained content. | Native host, selectors, scheduling and cleanup procedures in the entrypoint |

Implementation results are source/configuration changes and proportionate executed checks, with missing SDK/device/service evidence disclosed. Existing stacks, versions, supported behavior and user authorization govern the work. Each package retains essential instructions for standalone use and names optional companions for distinct tasks. Use the project's existing commands and contracts when a companion is absent.

## PR Quiz

[pr-quiz](skills/pr-quiz/SKILL.md) creates an explicitly requested decision-comprehension quiz for a specific GitHub PR. It is generic across platforms and separate from Peer Review: passing questions does not establish defect freedom, security or independent approval. Creating a PR alone never activates it.

Example: `Use $pr-quiz to draft a quiz about the caching and retry decisions in PR 123.` Drafting stays local; publishing requires the requested PR-edit scope. `pro5 quiz publish <pr> <quiz.json> --dry-run` previews locally without GitHub access, then the same command with `--repo` and reviewed `--head` preserves surrounding PR text while publishing through `gh` when authorized. Publishing requires an installed Pro5 binary, `gh`, write access to the target PR, the intended repository in `--repo` and the reviewed commit in `--head`. The command rejects duplicate JSON fields and malformed questions before any GitHub call, checks the current head and body before the edit and confirms the result afterward. If Pro5 is unavailable, keep the local draft and report that validated preview/publication is unavailable.

The [optional workflow asset](skills/pr-quiz/assets/pr-quiz.yml) grades through trusted GitHub metadata events, without running PR-head code. It is not installed as an active workflow here. Authors are ineligible by default; passes bind to the quiz content, ID and head SHA. Comment answers use the current revision token shown in the pending status. Review team policy, the pinned action, and token permissions before enabling the template. Keep its commit status informational because PRs can share the same commit SHA. Use repository review requirements for merge authorization.

Offline maintainer checks: Rust tests `test/helper_parity.rs`/`test/factory_primitives.rs` exercise the Pro5 publisher and runtime commands, and `node skills/pr-quiz/scripts/tests/workflow.cjs` exercises the actual embedded grader with API doubles; they do not validate a live GitHub deployment or branch rule.

## Project agent instructions template

[skills/setup-pentapro/assets/AGENTS.md](skills/setup-pentapro/assets/AGENTS.md) is an adaptable project instruction template. Setup preserves existing instructions and leaves `## Project Overview` and `## Coding Styles` empty for `$penta-pro` to fill after the consolidated specification. [CLAUDE.md](skills/setup-pentapro/assets/CLAUDE.md) contains only `@AGENTS.md`, giving Claude Code one source of truth.

When `docs/agents/setup-notes.md` exists, PentaPRO reads its deferred facts on the next pass, preserves their status and provenance, and links them to the owning pillars.

The template supplies rules for native changes, scoped work, implementation, validation, review, security, collaboration, token efficiency, and handoff. It routes work by outcome and lets the project set when direct edits, exploration, or prior specification apply. It identifies the five pillar documents and the cumulative UI specification, and explains ownership, resumption, and evidence states. Its `## Agent skills` block points to the project's issue-tracker, domain-guidance and conditional triage records and is preserved during reconciliation. Factory detail is a short pointer to the installed `software-factory` contracts; the orchestrator-write authority stays inline. Setup does not install hooks or plugins. Fill in the project's skill locations and commands; unknown fields stay `[FILL IN]` under a temporary marker until `$penta-pro` reconciles the file after the specification exists. The project chooses its stack, source layout, model, and test framework. Artifacts use English by default, with exceptions for required identifiers, literal data, and localization. Keep detailed specifications and runbooks in their authoritative documents and link them from the project guide.

## Guides and case studies

The [documentation index](docs/README.md) lists every guide, current owner document and dated review in `docs/`.

For current checks, see the [script/test inventory](docs/reference/factory-script-inventory.md) and [host readiness checklist](docs/reference/host-readiness-checklist.md). For historical proposal dispositions, see the [factory quality maintenance assessment](docs/history/reviews/factory-quality-maintenance.md). For Engine traceability, see the [Engine roadmap](pentapro/process/engine-roadmap.md) and the archived I7/I8 changes linked from it; the [I1–I3 conformance](docs/history/audits/engine-conformance-i1-i3.md) and [2026-11-25 harness review](docs/history/reviews/harness-review-2026-11-25.md) preserve earlier audited snapshots.

The PDFs are Portuguese teaching editions dated November 2026. The development guide shows 22 skills and the Castas retrospective shows 21; their five-file PentaPRO examples predate the repository-root topic layout. Follow the current [catalog](#available-skills), [routing map](docs/reference/SKILL-ROUTING.md) and [PentaPRO skill](skills/penta-pro/SKILL.md) for new projects and specification updates. The installed `SKILL.md`, this catalog, and the target tool's documentation govern current commands and versions. These PDFs are historical teaching material; use the native lifecycle and migration guide for current adoption.

- [Development with agents](docs/history/pdf/guia-consolidado-desenvolvimento-com-agentes.pdf) covers direct changes, vibe coding and prototype promotion, project-native SDD and OpenSpec, Android, web, desktop, HTTP APIs, MCP servers, workers, and deployment. The revised edition explains OpenSpec 2.0 discovery and distinguishes delta validation from verification of the consolidated capability.
- [Castas Android retrospective](docs/history/pdf/relatorio-retrospectiva-castas-android.pdf) shows how environment checks, cross-platform parity, device tests and release evidence changed during one project.
- [SDD walkthrough notes](docs/history/source/SDD_step-by-step.md) collect separate working drafts for product discovery and project constitutions using Spec Kit. Use the workflow above for current collection guidance.
- [Software factory v1 comparison](docs/history/design/software-factory-v1-comparison.md) is a historical design comparison; the [original factory proposal](docs/history/design/software-factory-workflow.md) is a dated design record.
- [Greenfield and brownfield scenarios](docs/guides/pentapro-cenarios-sdd.md) explain the native lifecycle in Portuguese, including authority, bounded correction and resumption.
- [Guia da fábrica para changes](docs/guides/guia-fabrica-changes.md) is a Portuguese checklist for setting up a project, requesting a change, reviewing delivery and conducting the retrospective.
- [Consolidated development plan](docs/pentapro-unified-development-plan.md), [evaluation procedure](docs/reference/SKILL-EVALUATION.md) and [maintenance review](docs/history/reviews/FINAL-SKILL-REVIEW.md) describe the remaining plan and how to adopt or evaluate changes to the collection.

## Repository structure

Each skill lives in its own directory under `skills/` at the repository root and follows the [Agent Skills specification](https://agentskills.io/specification). Shared usage documentation and notices live at the root. Every skill carries the MIT notice inside its directory for standalone installation.

```text
pentapro/
├── README.md
├── AGENTS.md                  Repository instructions and project policy
├── CONTRIBUTING.md            Contribution and local verification guidance
├── SECURITY.md                Private vulnerability reporting policy
├── src/                       Rust Engine source (CLI, compat, validation)
├── test/                      Rust integration/differential tests and fixtures
├── Cargo.toml                 Rust Engine package manifest
├── Cargo.lock                 Locked Rust dependency graph
├── pentapro/                  Baseline, active changes and process status
│   └── process/engine-roadmap.md  Living Engine increment roadmap
├── .opencode/agents/          Optional ignored local OpenCode role definitions
├── .codex/agents/             Optional ignored local Codex role definitions
├── .agents/                   Optional ignored local installed skills, agents and plugin
├── .github/agents/            Tracked Copilot role definitions
├── .github/plugin/            Generated Copilot marketplace catalog
├── LICENSE
├── THIRD-PARTY-NOTICES.md
├── plugin.json                 PentaPRO package identity and source skill list
├── package.json                Generated OpenCode Git/local package metadata
├── plugin/                     OpenCode adapter and generated skill catalog
├── .codex-plugin/              Codex compatibility manifest
├── .antigravity-plugin/        Antigravity overlay
├── .claude-plugin/             Compatibility marketplace catalog
├── docs/                       Current reference/guides, historical records and docs/agents/ evidence
├── .github/workflows/validate.yml
├── .github/workflows/engine.yml
├── .github/workflows/release.yml
├── evals/
├── scripts/                   Collection validation, evaluation and local helpers
│   └── engine/                Engine release, advisory, parity and performance tooling
└── skills/                   Canonical skill packages
    ├── software-delivery/
    ├── software-factory/
    ├── production-operations/
    │   ├── SKILL.md
    │   ├── agents/
    │   ├── assets/
    │   ├── evals/
    │   └── references/
    ├── technical-research/
    ├── pentapro-engine/
    │   ├── SKILL.md
    │   ├── references/
    │   └── evals/
    ├── setup-pentapro/
    │   ├── SKILL.md
    │   ├── assets/
    │   ├── evals/
    │   └── references/
    ├── git-ship/
    ├── agent-instructions/
    ├── diagnose-defect/
    ├── behavior-testing/
    ├── http-api/
    ├── mcp-server/
    ├── android-module-structure/
    ├── android-data-layer/
    ├── android-error-handling/
    ├── android-di-koin/
    ├── android-background/
    ├── android-unit-testing/
    ├── android-integration-testing/
    ├── android-ui-testing/
    ├── pr-quiz/
    ├── penta-pro/
    │   ├── SKILL.md
    │   ├── agents/
    │   ├── assets/
    │   │   ├── penta-pro-template.md
    │   │   ├── product.md
    │   │   ├── project.md
    │   │   ├── production.md
    │   │   ├── proof.md
    │   │   └── process.md
    │   ├── evals/
    │   └── references/
    ├── peer-review/
    │   ├── SKILL.md
    │   ├── agents/
    │   ├── assets/
    │   ├── evals/
    │   └── references/
    ├── cybersec/
    │   ├── SKILL.md
    │   ├── agents/
    │   ├── assets/
    │   ├── evals/
    │   └── references/
    ├── ui-design-android/
    ├── ui-design-terminal/
    └── ui-design-web/
        ├── SKILL.md
        ├── agents/
        ├── assets/
        ├── evals/
        └── references/
```

The tree is a navigation overview, not a complete inventory. `plugin/catalog.json` is generated by `scripts/package_plugin.py`; canonical agent templates live in `skills/setup-pentapro/assets/agents/`, not the installed host copies. Local `.agents/` and `.opencode/` directories in a checkout/project may be gitignored host-installed copies; treat them as local state, not canonical sources, and reconcile changes back into `skills/` templates/docs when appropriate.

The documentation and maintenance directories serve different readers:

- `docs/` holds the [guides and case studies](#guides-and-case-studies) for developers and maintainers.
- `evals/` holds [evaluation cases](evals/cases.json), synthetic project fixtures, project-policy overlays, independent checks, and [trial results](evals/RESULTS.md). These let maintainers compare agent behavior on the same tasks and inspect the resulting artifacts.
- `scripts/` holds the [collection validator](scripts/validate_collection.py), its dependency list, the [evaluation runner](scripts/run_skill_evals.py), offline validator/runner tests, and the [single verification entrypoint](scripts/verify.sh). Engine release, advisory, parity and performance helpers live under [`scripts/engine/`](scripts/engine/README.md). Use the [validation instructions](#validation-and-improvement) and [evaluation procedure](docs/reference/SKILL-EVALUATION.md) from a checkout of the collection. A full repository clone includes these directories.

Inside a skill package, `SKILL.md` contains metadata and runtime instructions. Optional `agents/` files adapt host presentation, `assets/` holds output templates, and `references/` holds conditional detail. Packages also carry their own `evals/scenarios.md` maintenance cases; the PR Quiz package keeps its `scripts/tests/workflow.cjs` test for the bundled host workflow. Runtime automation lives in the Pro5 binary rather than package-local Python helpers. Create only the directories a skill needs.

## Troubleshooting

- **Rust version or lint mismatch.** CI uses Rust 1.100.0. Reproduce it with `rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy`, then run `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`. Populate the dependency cache once with `cargo fetch --locked` (network required) before adding `--offline` in a fresh checkout.
- **Stale Pro5 state.** Inspect `.pentapro-engine.lock`, `.pentapro-stage-*`, `.pentapro-tx-*.tmp` and `.pentapro/` journal state first and remove them only when no writer is active; the Engine does not remove stale state automatically. Do not run mutating operations against a root writable by an untrusted concurrent process.
- **`skills-lock.json` diff.** This repository ignores its own installer lock; it is local provenance, not a tracked deliverable. Do not commit it. In consuming projects, follow the installer's lock semantics.
- **Duplicate skills or agents.** Install one route per host/project (skills CLI or plugin, not both) and inspect the effective registered path before removing duplicates. Project copies can shadow global skills.
- **OpenCode plugin not discovered.** Treat native discovery as unverified for the V2 probe; use the project-scoped skills CLI installation described above.
- **Evaluator isolation skipped.** The isolation cases need Linux with Bubblewrap and libseccomp; probe with `command -v bwrap`. Skips on other platforms are expected, not failures.
- **Differential harness refuses to start.** It exits 2 when the oracle SHA is not `2881824…`, the checkout is dirty, `dist/cli/index.js` is missing, or a path is not a regular file. See [Pro5 differential harness (manual)](#pro5-differential-harness-manual).

## Maintenance and new skills

Authoring was checked against [OpenAI's skill guide](https://learn.chatgpt.com/docs/build-skills) and [Anthropic's best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) on 2026-10-25. These are maintainer references, not runtime dependencies. Recheck relevant guidance when changing packaging, discovery, or model support; evaluate upstream changes deliberately rather than importing them automatically.

### Validation and improvement

The Linux/POSIX [synthetic terminal journey](evals/check_factory_journey.py) checks a small input/report/PTY/error-recovery path, with seeded failure controls in its tests. It is separate from live product, host-discovery and cost-effectiveness trials.

The [factory quality maintenance assessment](docs/history/reviews/factory-quality-maintenance.md) maps all 111 retained proposals, and the [script inventory](docs/reference/factory-script-inventory.md) identifies tests and optional integration gaps. See the [UI migration](docs/history/migrations/ui-skill-migration.md) before replacing an older installation.

Install the maintainer dependency with `python3 -m pip install -r scripts/requirements-validation.txt` in a development environment. Run `python3 scripts/validate_collection.py` from this repository root. It checks frontmatter, local inline links and ATX-heading anchors outside fenced examples, catalog versions, licenses, installation coverage, and supported optional `agents/openai.yaml` fields. Relative links in shipped packages must resolve inside the package, including after a standalone install. Refer to optional companions by name and give maintainers upstream links for provenance. The [validation workflow](.github/workflows/validate.yml) runs the collection gate and offline Python and Node helper tests. Model trials and runtime compatibility checks use the [evaluation procedure](docs/reference/SKILL-EVALUATION.md).

To reproduce the local collection checks, use a POSIX development environment with Git, Python 3.12+ and Node.js 24, matching the CI runtime family. After installing the dependency above, run these commands from the collection root. The validator tests use disposable Git inventories. Native Rust recovery-control suites (including `test/run_state.rs`, `test/events.rs`, `test/receipts.rs`, `test/factory_primitives.rs`, `test/closeout.rs`, `test/delivery.rs` and `test/plan.rs`, among the other CLI, parity, store, compatibility and journey suites under `test/`) run isolated execution-state recovery controls (source-change, failed-write and uncertain-effect cases) under `cargo test --locked` in `Validate Pro5` CI; `scripts/verify.sh` does not run Cargo. See [persistence evidence](docs/reference/factory-run-persistence.md). The evaluator isolation cases need Linux with Bubblewrap and libseccomp, and native SDD fixtures need only the documented local test prerequisites. Check the test summary for skips. The quiz tests use API doubles. [Evaluation prerequisites](docs/reference/SKILL-EVALUATION.md)

```bash
bash scripts/verify.sh
```

The script runs the package metadata check, collection validator, script inventory, evaluation cases, factory journey, a read-only Pro5 host-profile check when a built or installed Pro5 supports it (reporting unavailable/incompatible as skipped), Python suites, Node checks and whitespace checks for tracked and untracked non-ignored files. When present in a developer checkout, it also compares ignored `.agents/skills` and `.agents/plugin` mirrors with canonical `skills/` and `plugin/` via visible `diff -rq -x __pycache__` and fails on drift; clean CI checkouts have no `.agents` directory and skip that guard. It uses only existing checks; it does not add coverage or replace host/model trials. CI additionally asserts that a clean checkout has no untracked `.agents/skills` installation before running the offline suites; that check is environment-specific and is not part of the local script.

For changes under `src/`, `test/`, `scripts/engine/`, `Cargo.toml` or workflows, also run the Pro5 gates documented in the [Engine skill](skills/pentapro-engine/SKILL.md): `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity`, and after `rustup target add x86_64-pc-windows-msvc` the Windows-target checks `cargo check --locked --tests --target x86_64-pc-windows-msvc` and `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`. `scripts/verify.sh` does not run Cargo; the Engine workflow runs the full Linux, macOS and Windows matrix natively for non-receipt pushes, pull requests and manual dispatch. Shared contribution expectations and private vulnerability reporting are documented in [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

These are collection-maintenance prerequisites, not requirements for reading or installing each skill manually. Model trials and the optional MCP SDK smoke test have separate setup and evidence limits in the [evaluation procedure](docs/reference/SKILL-EVALUATION.md).

See the [2026-11-26 maintenance review](docs/history/reviews/maintenance-review-2026-11-26.md), [factory-quality implementation assessment](docs/history/reviews/factory-quality-maintenance.md), [script inventory](docs/reference/factory-script-inventory.md) and [review history index](docs/history/reviews/README.md) for dated maintenance evidence and historical report scope. The latest maintenance reviews are indexed in the [review history](docs/history/reviews/README.md), including the 2026-12-19 collection/harness reviews, sprint follow-up, Pro5 installer/convergence and review reconciliation, the 2026-12-20 final harness review and the 2026-12-20 factory readiness follow-up, plus the 2026-12-21 factory determinism, hygiene, lessons and review follow-ups, the 2026-12-22 factory sync release (check-records gate and Pro5 1.1.0 installer alignment), the 2026-12-23 delivery closeout classifier correction, the 2026-12-23 factory metrics pilot, the 2026-12-24 factory review consolidation, the 2026-12-24 comprehensive collection/factory/Pro5 review, the 2026-12-24 factory follow-up review and the 2026-12-24 factory final audit, plus the 2026-12-25 multi-change sprint loop change and the 2026-12-25 factory review residuals change. Engine evidence is owned by the archived change records and their run directories under `docs/agents/runs/`; the latest accepted increment is [I19](pentapro/changes/archive/2026-12-18_openspec-config-editor/change.md) with its [run record](docs/agents/runs/engine-i19-config-editor/run.json), [verification](docs/agents/runs/engine-i19-config-editor/verify-i19-02.md) and [review](docs/agents/runs/engine-i19-config-editor/review-i19-02.md); the archived [Pro5 identity rename](pentapro/changes/archive/2026-12-18_pro5-cli-rename/change.md) has its own [run record](docs/agents/runs/pro5-cli-rename/run.json), [verification](docs/agents/runs/pro5-cli-rename/verify-pro5-01.md) and [review](docs/agents/runs/pro5-cli-rename/review-pro5-01.md), and `.github/workflows/engine.yml` classifies changes with Pro5 `delivery receipt` so a validated receipt-only push closeout runs only the lightweight `scope` lane while other pushes, pull requests and manual dispatch run the full three-target Rust matrix.

Use the [evaluation procedure and synthetic Codex trials](docs/reference/SKILL-EVALUATION.md) to decide whether to add, revise, or retire a skill. The [review-report follow-up](docs/history/reviews/review-followup-2026-11-22.md) records earlier bounded corrections, fresh checks and limits. The [native SDD maintenance review](docs/history/reviews/native-sdd-review.md) preserves its migration checks and limits. The [earlier maintenance follow-up](docs/history/reviews/maintenance-final-follow-up-2026-11-21.md) preserves its evaluated snapshot. The [earlier closing maintenance audit](docs/history/reviews/maintenance-review-2026-11-21.md) records its evaluated snapshot; historical reports and exported PDFs retain their original snapshot and do not establish current behavior. The [software factory assessment](docs/history/reviews/SKILL-ASSESSMENT.md) and [collection review](docs/history/reviews/COLLECTION-REVIEW.md) retain earlier source decisions and validation limits. The [final maintenance review](docs/history/reviews/FINAL-SKILL-REVIEW.md) records the later per-package assessment and distribution review.

Git Ship was renamed from `git-delivery` in version 2.0.0. The package directory, frontmatter `name` and invocation are `git-ship`. The earlier name is not retained as a forwarding alias, because a second entrypoint would create duplicate discovery. Remove an older `git-delivery` copy when upgrading a project and update references that invoke it.

The Git Ship 2.1.0 maintenance pass strengthened the delivery contract: a stated path list bounds the reviewed set, delivery never silently fixes or refactors product code, documentation moves revalidate links and anchors, publication is confirmed by comparing `git ls-remote` with `git rev-parse HEAD`, and index, network and hook failures have explicit stop or `Unverified` outcomes. A disposable trial confirmed that a plain commit absorbs unrelated staged entries and that a path-limited commit substitutes working-tree content, while an isolated index preserves both the unrelated staged selection and a partially staged intended blob. These are single-repository structural and executed checks, not a model benchmark or a hosted-forge trial.

The pstack-informed update adds caller-facing contract sketches and verification recipes to PentaPRO, safety-premise and measurement checks to Peer Review, model/enforcement distinctions to Cybersecurity, and instance-aware journey evidence to UI Design. These additions are conditional; the skills keep their existing output contracts and introduce no pstack dependency. [Research attribution and limits](THIRD-PARTY-NOTICES.md#cursor-pstack-research) identify the pinned source and adaptations.

The Elephant & Goldfish Model informed PentaPRO's hypothesis challenge and review of the five pillar artifacts, Peer Review's checks of current documentation claims affected by a change, and UI Design's walkthrough from the documented entry to the result and recovery. [Research attribution and limits](THIRD-PARTY-NOTICES.md#elephant--goldfish-model-research)

Use each skill's evaluation cases before expanding its instructions. Compare matched tasks with and without the skill on the models and hosts actually used. Check activation, preserved decisions, invented facts, unnecessary questions, substantiated defects, false positives, material misses, coverage honesty, and unintended actions. Record actual time and usage when available, and retest after relevant model or instruction changes.

The collection review on 2026-11-06 strengthened handoffs across all 13 skills, retained project-owned contracts and made sample stacks conditional. Android corrections clarify Koin worker parameters, periodic-work termination, account-scoped commit races, pure StateFlow updates and version-sensitive build/test configuration. The optional PR quiz now separates reflected text from bot control markers, rejects ambiguous blocks/keys, renders question text literally and pins its action dependency to an official release commit with narrower permissions. Its grading remains an educational aid. Existing guidance covers safe test execution, staged versus working-file review, type/model limits, design fidelity and companion-document ownership. See the [validation scope and maintenance record](docs/reference/SKILL-ROUTING.md#validation-scope) for actual results and remaining limits; these checks do not establish reliability on every model.

The closing audit additionally corrected external specification/task ownership, effective built-in Kotlin mode, literal-query and update/cascade semantics, final-write account isolation, conditional Android UI examples and strict JSON input handling in both helpers. Regression checks and a bounded PentaPRO forward trial are recorded in [the closure audit](docs/reference/SKILL-ROUTING.md#closing-audit-after-sdd-and-layered-review-integration--2026-11-06). These changes clarify concrete decisions and failure modes without adding mandatory stages or another framework dependency.

Keep active versions in `SKILL.md`, this README, and any versioned output template aligned. When behavior changes, reconcile descriptions, UI metadata, templates, references, and evaluation cases. Validate local links and anchors from each file's location. Retain historical research dates and trial versions with their original scope; a package update does not rerun or broaden earlier evidence.

Where present, evaluation files and executable tests record the package's actual cases, audits/trials and limitations. A package without a recorded trial has no implied behavioral evaluation. Shorter documents and structural checks do not prove better task performance. No cross-model accuracy, cost, or efficiency benchmark is claimed. Prefer focused corrections supported by observed failures over universal rules for isolated cases.

### Adding a new skill

1. Create `skills/<name>/`, with a lowercase hyphenated directory name matching the skill's frontmatter `name`. The plugin manifest and collection validators discover packages under `skills/`.
2. Add `SKILL.md` with a clear description, focused instructions, and only the supporting resources the workflow needs.
3. Add an entry to [Available skills](#available-skills) and a dedicated section in this README covering purpose, example requests, output/boundaries, and resource links. Keep shared installation and maintenance guidance in their common sections.
4. Keep the shared README and canonical MIT notice at the repository root. Include a matching `LICENSE` inside each skill for standalone installation. Establish redistribution terms for any new import and preserve its applicable notices. Validate metadata and internal links, and run meaningful evaluation cases before claiming improvements.

## AI development workflow

This repository uses project-local PentaPRO skills, factory profiles and the native five-dimensional change process. See [agent instructions](AGENTS.md), the [continuous improvement protocol](docs/agents/continuous-improvement.md), [lessons](docs/agents/lessons-learned.md) and [execution-record guide](docs/agents/runs/README.md). Lessons are recorded in English.

### Command receipts

Pro5's `receipt exec` is the standard POSIX command-evidence route for explicitly trusted commands when the receipt family is available; if `pro5` or that family is unavailable or incompatible, preserve the command/result/revision in evidence, record the reason and report the missing automatic check. It records actual failure/timeout/interruption and input snapshot without raw arguments/output; read the [receipt contract](skills/software-factory/references/run-records.md#optional-command-receipts) for authority, privacy, process-group and receipt limits.

### Finite shipping closeout

A direct `factory-shipper` request includes primary source delivery plus one optional administrative commit/push by the orchestrator for that run's final existing run.json/events.jsonl. It requires no second approval or agent invocation. The receipt-only lane requires a completed primary shipper invocation; a direct orchestrator delivery must use an ordinary full-checked commit for its records. The follow-up message identifies the primary SHA, reason and contained files. The orchestrator validates staged receipts, then freezes tracked records after final push and reports the closing SHA externally; this ends the delivery without residual delivery-owned edits or a recursive third commit. Read the [bounded closeout contract](skills/software-factory/references/delivery-closeout.md) for scope, safe staging and interrupted-operation recovery.

This repository retains the validate job and selects lightweight receipt/schema/append-only checks only when the actual Git diff modifies those two regular record files in one existing run, the target state (read from the index or compared commit, never the working tree) has a structurally valid run.json and valid complete event history (absent events.jsonl counts as empty history), and the target history contains a finished primary factory-shipper invocation. Valid records-only direct orchestrator delivery without a finished shipper invocation classifies as full so ordinary full checks run; malformed, unreadable or unfinished record/event data stays in the lightweight lane and fails validation. Source/mixed/new/renamed/mode-changing paths or uncertain history run full CI. Invalid receipts fail the lightweight lane. Commit messages never select the lane. Consumer projects retain their required checks until reviewed CI integration; no workflow or global installation is changed automatically.

## License and attribution

All 27 packages use the [MIT License](LICENSE) and include a copy of its notice. This covers the imported Android and PR Quiz material, including references embedded in UI Design and Cybersecurity, and the adapted Setup PentaPRO package, under the MIT redistribution permission confirmed by the repository maintainer. Retain the license and applicable attribution when redistributing a package. See [third-party notices](THIRD-PARTY-NOTICES.md) for the source mapping.

The source research for [PentaPRO](skills/penta-pro/references/sources.md), [Peer Review](skills/peer-review/references/sources.md), [Cybersecurity](skills/cybersec/references/sources.md), and [UI Design Web](skills/ui-design-web/references/sources.md) records their inputs and adaptation decisions. [Third-party notices](THIRD-PARTY-NOTICES.md) preserve upstream attribution; the repository license does not relicense external articles. Attribution does not imply affiliation, endorsement, or a runtime dependency.

## Data privacy

- The Pro5 prototype commands read local inputs and write an HTML file. The bundled viewer runs locally and keeps the selected route, theme, and width in the URL fragment.
- PR Quiz preview runs locally. Publishing writes quiz questions and an encoded answer key to the GitHub PR body. If the optional grader is installed, answers and results can appear in PR checkboxes, comments, and commit statuses. Access and retention follow the repository and GitHub settings.
- The evaluation runner saves prompts, agent events, and outputs to a local temporary directory. Model trials send the supplied prompt and any context selected by the agent to the configured model service. Use synthetic fixtures for collection trials.
- The Engine's OpenSpec compatibility facade performs no network access for local project operations, but its accepted admin and telemetry surfaces can use the network: anonymous telemetry (enabled unless opted out with `OPENSPEC_TELEMETRY=0`, `DO_NOT_TRACK`, `CI`, or `telemetry.enabled: false` in the global config) sends an anonymous UUID and a `command_executed` event containing the command name, version, surface and timestamp — without arguments, paths or project content — to `https://edge.openspec.dev/batch/` with a 1000 ms timeout and no retry; `version --check` and live `update` checks query the pinned standalone release feed; standalone `install` runs the pinned installer; `feedback` invokes `gh` or prints a manual URL; and repository-backed presets use the user's Git. The global config and telemetry notice may store the telemetry settings and anonymous ID under the Engine config directory.
- The agent host, installer, and external tools have their own data policies. The optional Vercel installer documents telemetry settings. [Installer telemetry](https://github.com/vercel-labs/skills#telemetry)

---

<p align="center"><small>
Copyright © 2026 <a href="https://x.com/teknolista">Raul Bras</a> 🇧🇷 Published under the MIT license. <br>
Made in Brazil, in the Land of Oz (SP) , with 🌭 🍕 and AI 🤖.
</small></p>
