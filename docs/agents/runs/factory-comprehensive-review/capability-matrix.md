# PentaPRO Engine capability matrix

Generated from the parity ledger by `scripts/engine/capability_matrix.py`.
Do not edit by hand; regenerate after a ledger change.

- Engine version: `1.1.2`
- Source commit: `994f8193f99c7cd895928e54e83690b639acbc10`
- Upstream: openspec 2.4.1 (`288182470c89874d098609396b98ce129ff4d4ab`)
- Ledger rows: 489
- Matrix rows: 395
- Open matrix rows: 0
- Unresolved ledger references: 0

## Dispositions

| Disposition | Rows |
| --- | ---: |
| `approved-safety-divergence` | 10 |
| `implemented-divergence` | 34 |
| `implemented-pass` | 445 |

## Matrix coverage

| Matrix | Statement | Surfaces | Dispositions |
| --- | --- | ---: | --- |
| `I9-PAR-01` | The ledger is strict schema v1 with upstream and rows; every row has id, surface_key, kind, matrix, disposition, requirement, source, evidence, owner… | 1 | implemented-pass |
| `I9-PAR-02` | The upstream records OpenSpec 2.2.0 commit f1cd852f… and registry SHA-256 c58d3c5e…. | 1 | implemented-pass |
| `I9-PAR-03` | Row IDs and surface_key values are unique and use the canonical grammar: command path, --flag, #default.<name>, #env:<NAME>, #json, #exit, #effect:<n… | 1 | implemented-pass |
| `I9-PAR-04` | Disposition is exactly implemented-pass, implemented-divergence, approved-safety-divergence or not-required-1.0; no pending/unknown/TBD disposition e… | 1 | implemented-pass |
| `I9-PAR-05` | Every row names a requirement, source anchor or registry entry, evidence locator, matrix row and one owner. | 1 | implemented-pass |
| `I9-PAR-06` | The inventory check maps every registry command/subcommand/flag to exactly one row of the matching kind, fails on missing/duplicate/orphan keys, and … | 1 | implemented-pass |
| `I9-PAR-07` | Every matrix row ID appears in at least one ledger matrix value and every ledger matrix value exists in the matrix; the check verifies both direction… | 1 | implemented-pass |
| `I9-PAR-08` | A required row without a real evidence locator fails; no pending state can be committed. | 1 | implemented-pass |
| `I9-PAR-09` | Canonical path: active change parity-ledger.json before consolidation, pentapro/proof/parity-ledger.json after; the check fails if both or neither ex… | 1 | implemented-pass |
| `I9-PAR-10` | Release notes and docs claim parity only from the ledger; approved divergences and limits are named. | 1 | implemented-pass |
| `I9-PAR-11` | Defaults, environment variables, JSON shapes, exits and filesystem effects carry a probe at pentapro/proof/parity-probes.json or an explicit human_re… | 1 | implemented-pass |
| `I9-PAR-12` | Accepted I4/I5/I6 external surfaces are inventoried with their accepted evidence, not treated as gaps or violations. | 1 | implemented-pass |
| `I9-PAR-13` | The ledger and matrix are the only surface inventory; no hand-maintained duplicate command list is authoritative. | 1 | implemented-pass |
| `I9-READ-01` | list defaults to active changes. | 1 | implemented-pass |
| `I9-READ-02` | --specs lists specs; --changes lists changes; --archived/--all follow the pinned sets. | 4 | implemented-pass |
| `I9-READ-03` | --sort recent | 1 | implemented-pass |
| `I9-READ-04` | --json and --store match the pinned shape and selected root. | 2 | implemented-pass |
| `I9-READ-05` | Empty projects, dot directories, archives, control-character sanitisation and task/progress counts match the ledger. | 1 | implemented-pass |
| `I9-READ-06` | show resolves a change or spec and supports --type. | 2 | implemented-pass |
| `I9-READ-07` | Noninteractive ambiguity fails with the pinned diagnostic; --no-interactive never prompts. | 1 | implemented-pass |
| `I9-READ-08` | --deltas-only, --requirements-only, --diff, --requirements and --no-scenarios match the pinned projections. | 5 | implemented-pass |
| `I9-READ-09` | --requirement/-r, --json and --store match the pinned selection/output. | 3 | implemented-pass |
| `I9-READ-10` | Missing items, unknown types and unsafe roots fail with the pinned exit class. | 1 | implemented-pass |
| `I9-READ-11` | validate validates one item and reports the pinned per-item result. | 1 | implemented-pass |
| `I9-READ-12` | --all, --changes, --specs and --archived select the pinned aggregate sets. | 4 | implemented-pass |
| `I9-READ-13` | --type change | 6 | implemented-pass |
| `I9-READ-14` | Aggregate ordering, per-item results, JSON shape and exit status match the pinned contract. | 1 | implemented-pass |
| `I9-READ-15` | Validation never writes or repairs a file. | 1 | implemented-pass |
| `I9-READ-16` | change list | 3 | implemented-pass |
| `I9-READ-17` | change validate keeps per-item --strict/--json/--no-interactive semantics. | 1 | implemented-pass |
| `I9-READ-18` | spec list | 3 | implemented-pass |
| `I9-READ-19` | spec validate keeps per-item semantics. | 1 | implemented-pass |
| `I9-READ-20` | Deprecation text does not change stdout parsing, JSON or exit status. | 1 | implemented-pass |
| `I9-READ-21` | validate --store selects the pinned store and does not change the validation result contract. | 1 | implemented-pass |
| `I9-DELTA-01` | The parser recognises ADDED, MODIFIED, REMOVED and RENAMED operations. | 1 | implemented-pass |
| `I9-DELTA-02` | Requirement and scenario identity, ordering and headings follow the pinned contract. | 1 | implemented-pass |
| `I9-DELTA-03` | Unmentioned requirements/scenarios are preserved; a modification cannot silently drop one. | 1 | implemented-pass |
| `I9-DELTA-04` | Malformed headings, missing scenarios and unknown content produce precise diagnostics. | 1 | implemented-pass |
| `I9-DELTA-05` | Duplicate operations, missing targets and conflicting modifications fail before any write. | 1 | implemented-pass |
| `I9-DELTA-06` | Rename collisions and ambiguous source/target identities fail closed. | 1 | implemented-pass |
| `I9-DELTA-07` | Unknown or unsupported delta operations fail with a bounded diagnostic; they are not guessed. | 1 | implemented-pass |
| `I9-DELTA-08` | Invalid deltas leave the tree byte-identical. | 1 | implemented-pass |
| `I9-DELTA-09` | The same delta model is used by validation and archive; no second interpretation exists. | 1 | implemented-pass |
| `I9-DELTA-10` | Capability creation/retirement and an empty main spec follow the pinned oracle behaviour captured before implementation. | 1 | implemented-pass |
| `I9-DELTA-11` | RENAMED updates references/identity exactly as the pinned oracle requires; no local invention. | 1 | implemented-pass |
| `I9-DELTA-12` | new change default schema resolution and an incomplete-change definition for archive follow explicit captured rows. | 1 | implemented-pass |
| `I9-DELTA-13` | --no-validate combined with --skip-specs has one captured, tested interaction; it is never guessed. | 1 | implemented-pass |
| `I9-NEW-01` | new change <name> creates the pinned OpenSpec change structure for the schema. | 2 | implemented-pass |
| `I9-NEW-02` | --description, --goal, --schema, --json and --store are applied per the ledger. | 1 | implemented-pass |
| `I9-NEW-03` | Invalid names, collisions, traversal, unsafe roots and existing destinations fail without partial writes. | 1 | implemented-pass |
| `I9-NEW-04` | A missing/invalid schema fails with the pinned diagnostic. | 1 | implemented-pass |
| `I9-NEW-05` | Native pentapro new and compat new change remain distinct. | 1 | implemented-pass |
| `I9-NEW-06` | new change --store selects the pinned store without changing the created structure or safety rules. | 1 | implemented-pass |
| `I9-ARCH-01` | Archive refuses unknown, incomplete or invalid changes unless the pinned flags allow otherwise. | 1 | implemented-pass |
| `I9-ARCH-02` | --no-validate skips validation explicitly; it is never implicit. | 1 | implemented-pass |
| `I9-ARCH-03` | --skip-specs archives without updating main specs. | 1 | implemented-pass |
| `I9-ARCH-04` | --yes/-y follows the pinned prompt gate; noninteractive ambiguity fails. | 1 | implemented-pass |
| `I9-ARCH-05` | The archive entry uses the pinned dated naming and layout. | 1 | implemented-pass |
| `I9-ARCH-06` | Main-spec consolidation applies the validated deltas and preserves unaffected content. | 1 | implemented-pass |
| `I9-ARCH-07` | Conflicting/ambiguous operations are refused; no requirement or scenario is silently lost. | 1 | implemented-pass |
| `I9-ARCH-08` | A staged or interrupted write reports the exact partial/uncertain state and residual temp paths. | 1 | implemented-pass |
| `I9-ARCH-09` | Refusal or failure leaves the pre-archive tree byte-identical unless a documented partial effect exists. | 1 | implemented-pass |
| `I9-ARCH-10` | Human/JSON output, warnings, progress handling and exit status match the ledger. | 1 | implemented-pass |
| `I9-ARCH-11` | Archive performs no Git mutation, network call, model call or global write. | 1 | implemented-pass |
| `I9-ARCH-12` | Re-archiving an already archived change fails with the pinned diagnostic. | 1 | implemented-pass |
| `I9-ARCH-13` | Unsafe/symlinked/hard-linked managed targets are refused. | 1 | implemented-pass |
| `I9-ARCH-14` | Archive holds .pentapro-engine.lock for the whole transaction; a concurrent writer fails with the accepted lock diagnostic and never interleaves. | 1 | implemented-pass |
| `I9-ARCH-15` | A durable .pentapro/archive/<transaction>/journal.json with per-target before/after hashes and backups is created for every archive, or archive refus… | 1 | implemented-pass |
| `I9-ARCH-16` | Mid-transaction failure injection leaves the journal and exact applied set; success removes the transaction directory. | 1 | implemented-pass |
| `I9-ARCH-17` | archive recover --transaction <id> --action rollback | 1 | implemented-pass |
| `I9-ARCH-18` | Capability creation/retirement, empty main spec and RENAMED reference updates follow captured rows. | 1 | implemented-pass |
| `I9-ARCH-19` | archive --store selects the pinned store and preserves the same lock/journal/safety rules. | 1 | implemented-pass |
| `I9-FLOW-01` | status --change <id> reports the selected change's artifact states. | 2 | implemented-pass |
| `I9-FLOW-02` | status --all reports all changes in the pinned order. | 1 | implemented-pass |
| `I9-FLOW-03` | --schema, --json and --store select and format per the ledger. | 3 | implemented-pass |
| `I9-FLOW-04` | States (ready, blocked, done, skipped), dependency order and exit status match the pinned contract. | 1 | implemented-pass |
| `I9-FLOW-05` | instructions <artifact>, apply and archive emit the pinned enriched instructions. | 1 | implemented-pass |
| `I9-FLOW-06` | --change, --schema, --json and --store match the ledger; instructions are never executed. | 4 | implemented-pass |
| `I9-FLOW-07` | instructions performs no model, network or host call. | 1 | implemented-pass |
| `I9-FLOW-08` | templates resolves every artifact template path in pinned order. | 1 | implemented-pass |
| `I9-FLOW-09` | templates --json and missing/unsafe path diagnostics match the ledger. | 2 | implemented-pass |
| `I9-FLOW-10` | schemas lists built-in, project and applicable user schemas with origin and descriptions. | 1 | implemented-pass |
| `I9-FLOW-11` | schemas --json/--store and empty/unsafe cases match the ledger. | 2 | implemented-pass |
| `I9-SCHEMA-01` | schema which resolves with the pinned precedence and reports origin. | 2 | implemented-pass |
| `I9-SCHEMA-02` | schema which --all lists all applicable origins. | 1 | implemented-pass |
| `I9-SCHEMA-03` | schema validate checks structure and templates; --verbose/--json match the ledger. | 1 | implemented-pass |
| `I9-SCHEMA-04` | Cycles, missing dependencies/templates and invalid artifact declarations fail closed. | 1 | implemented-pass |
| `I9-SCHEMA-05` | schema fork copies an existing schema to the project with pinned structure. | 1 | implemented-pass |
| `I9-SCHEMA-06` | schema fork --force backs up or refuses safely; no partial schema is published. | 1 | implemented-pass |
| `I9-SCHEMA-07` | schema init creates a project-local schema with description/artifacts/default options. | 1 | implemented-pass |
| `I9-SCHEMA-08` | --default/--no-default follows the pinned conflict and selection rules. | 1 | implemented-pass |
| `I9-SCHEMA-09` | Schema writes stay project-local; no global schema directory is touched. | 1 | implemented-pass |
| `I9-SCHEMA-10` | Unsafe paths, collisions and interrupted writes fail without partial publication. | 1 | implemented-pass |
| `I9-SCHEMA-11` | schema.yaml accepts the pinned fields (name, version, description, artifacts, apply). | 1 | implemented-pass |
| `I9-SCHEMA-12` | Template resolution never executes a template and refuses missing/non-regular paths. | 1 | implemented-pass |
| `I9-SCHEMA-13` | All schema commands use the facade JSON/human/exit contract. | 1 | implemented-pass |
| `I9-SCHEMA-14` | schema init --force follows the pinned overwrite/backup rule and leaves no partial schema. | 1 | implemented-pass |
| `I9-SCHEMA-15` | schema fork accepts the pinned optional destination name and rejects collisions/traversal. | 1 | implemented-pass |
| `I9-ROOT-01` | context prints the working context for the resolved root. | 1 | implemented-pass |
| `I9-ROOT-02` | --store selects the pinned store and --json matches the ledger. | 2 | implemented-pass |
| `I9-ROOT-03` | --code-workspace writes only the requested workspace file. | 1 | implemented-pass |
| `I9-ROOT-04` | --force follows the pinned overwrite rule; unsafe/escaping destinations fail. | 1 | implemented-pass |
| `I9-ROOT-05` | Without --code-workspace, context is read-only. | 1 | implemented-pass |
| `I9-ROOT-06` | doctor reports relationship health, missing/invalid references and fixes. | 1 | implemented-pass |
| `I9-ROOT-07` | doctor --store/--json match the ledger. | 2 | implemented-pass |
| `I9-ROOT-08` | doctor never repairs, writes or changes root selection. | 1 | implemented-pass |
| `I9-ROOT-09` | New commands honour accepted root/store precedence and never select a different repository silently. | 1 | implemented-pass |
| `I9-ROOT-10` | External store references remain read-only context unless the pinned command explicitly writes. | 1 | implemented-pass |
| `I9-ROOT-11` | Symlinked/escaping managed paths are refused. | 1 | implemented-pass |
| `I9-VIEW-01` | view enters the interactive dashboard on a TTY and restores the terminal on normal exit. | 1 | implemented-pass |
| `I9-VIEW-02` | Selection/navigation follows the pinned interaction and deterministic ordering. | 1 | implemented-pass |
| `I9-VIEW-03` | Quit/cancel exits cleanly and does not mutate project files. | 1 | implemented-pass |
| `I9-VIEW-04` | Empty and single-item states render without panic or malformed output. | 1 | implemented-pass |
| `I9-VIEW-05` | Terminal width/height and resize are handled or bounded; output is not corrupted. | 1 | implemented-pass |
| `I9-VIEW-06` | --store selects the resolved store. | 1 | implemented-pass |
| `I9-VIEW-07` | Non-TTY keeps the deterministic static view. | 1 | implemented-pass |
| `I9-VIEW-08` | --no-color suppresses ANSI while preserving content/order. | 1 | implemented-pass |
| `I9-VIEW-09` | View performs no model, network or host call. | 1 | implemented-pass |
| `I9-VIEW-10` | Terminal restoration also happens on error/interrupt paths observed by the PTY test. | 1 | implemented-pass |
| `I9-VIEW-11` | The crossterm dependency or the approved static-only divergence is recorded. | 1 | implemented-pass |
| `I9-INIT-01` | Project init completes --tools selection and the 87-id integration catalog. | 2 | implemented-pass |
| `I9-INIT-02` | --language, --profile, --no-animation follow the ledger. | 3 | implemented-pass |
| `I9-INIT-03` | --force follows the pinned overwrite/preserve rule. | 2 | implemented-pass |
| `I9-INIT-04` | Copilot-cloud and its negation follow the pinned behaviour. | 2 | implemented-pass |
| `I9-INIT-05` | update --dry-run and --json match the pinned plan/output and never write on dry-run. | 3 | implemented-pass |
| `I9-INIT-06` | Re-running init/update preserves custom instructions, files and accepted records. | 1 | implemented-pass |
| `I9-INIT-07` | Project scope only; global scope is refused with unsupported_global_scope. | 1 | approved-safety-divergence |
| `I9-INIT-08` | Legacy project migrations follow the pinned behaviour within the project. | 1 | implemented-pass |
| `I9-EXIST-01` | Completion scripts/__complete cover every new command, subcommand, alias and flag. | 1 | implemented-pass |
| `I9-EXIST-02` | Completion install/uninstall, markers, backups and shell detection remain unchanged. | 1 | implemented-pass |
| `I9-EXIST-03` | config path | 2 | implemented-divergence,implemented-pass |
| `I9-EXIST-04` | config edit returns unsupported_editor_launch; config path gives the location. | 1 | implemented-pass |
| `I9-EXIST-05` | version --check performs no network call and reports the documented status. | 3 | approved-safety-divergence,implemented-pass |
| `I9-EXIST-06` | install [version] refuses before download/subprocess/write and names alternatives. | 2 | approved-safety-divergence |
| `I9-EXIST-07` | feedback performs no network/browser/process/write and returns the documented refusal. | 1 | approved-safety-divergence |
| `I9-EXIST-08` | openspec instructions work through the documented alias; no second binary is installed. | 1 | implemented-pass |
| `I9-EXIST-09` | All new/completed commands use the accepted JSON/human/exit contract. | 1 | implemented-pass |
| `I9-EXIST-10` | JSON contains no ANSI and diagnostics stay on stderr. | 1 | implemented-pass |
| `I9-EXIST-11` | version --json preserves the pinned shape and does not perform a network call. | 2 | implemented-pass |
| `I9-EXIST-12` | feedback --body is covered by the offline refusal and never sends or stores the body. | 1 | approved-safety-divergence |
| `I9-ACCEPT-01` | store setup including --path, --init-git, --no-init-git, --remote and --json keeps accepted I4 behavior. | 1 | implemented-pass |
| `I9-ACCEPT-02` | store register keeps its accepted path/id/--yes/--json behavior. | 1 | implemented-pass |
| `I9-ACCEPT-03` | store unregister forgets a registration without deleting files. | 1 | implemented-pass |
| `I9-ACCEPT-04` | store remove with --yes deletes the local folder as accepted. | 1 | implemented-pass |
| `I9-ACCEPT-05` | store list/ls --json keeps accepted output/order. | 2 | implemented-pass |
| `I9-ACCEPT-06` | store doctor [id] --json keeps accepted diagnostics. | 1 | implemented-pass |
| `I9-ACCEPT-07` | The accepted global store-registry write and scoped git init/initial commit from store setup --init-git remain unchanged. | 1 | implemented-pass |
| `I9-ACCEPT-08` | Store root/selection and legacy project.md/registry preservation remain unchanged. | 1 | implemented-pass |
| `I9-ACCEPT-10` | workset create with --member, --tool and --json keeps accepted behavior. | 2 | implemented-pass |
| `I9-ACCEPT-11` | workset list/ls --json keeps accepted output/order. | 1 | implemented-pass |
| `I9-ACCEPT-12` | workset open with --tool keeps its accepted opener-spawn effect. | 1 | implemented-pass |
| `I9-ACCEPT-13` | workset remove with --yes never touches member folders. | 1 | implemented-pass |
| `I9-ACCEPT-14` | The accepted global worksets.yaml state remains unchanged. | 1 | implemented-pass |
| `I9-ACCEPT-15` | workset open .code-workspace output keeps accepted content/path behavior. | 1 | implemented-pass |
| `I9-ACCEPT-16` | Workset member resolution, invalid paths and noninteractive selection remain unchanged. | 1 | implemented-pass |
| `I9-ACCEPT-20` | Pinned OPSX instruction assets (propose, explore, apply, update, sync, archive) remain host-executed skill content, not Engine CLI commands. | 1 | implemented-pass |
| `I9-ACCEPT-21` | Optional OPSX assets (new, continue, ff, bulk-archive, verify, onboard) remain skill content. | 1 | implemented-pass |
| `I9-ACCEPT-22` | Host execution of OPSX instructions is outside the Engine and remains unverified by it. | 1 | implemented-pass |
| `I9-ACCEPT-23` | Pinned instruction assets are not rewritten by I9. | 1 | implemented-pass |
| `I9-ACCEPT-30` | Completion install/uninstall keeps its accepted marked shell-profile edit, completion script/backup in the user completion directory and backup behav… | 1 | implemented-pass |
| `I9-ACCEPT-31` | Project init/update keeps the accepted projects.json and profile-migration effects. | 1 | implemented-pass |
| `I9-ACCEPT-32` | Global config/profile keeps its accepted atomic 0600 write behavior. | 1 | implemented-pass |
| `I9-ACCEPT-33` | receipt exec keeps its accepted explicit-argv subprocess behavior. | 1 | implemented-pass |
| `I9-AUDIT-01` | audit report --run <id> is read-only and requires one existing run. | 1 | implemented-pass |
| `I9-AUDIT-02` | The report composes state, gates, tasks, invocations, metrics and failures from existing records. | 1 | implemented-pass |
| `I9-AUDIT-03` | Requested/observed model, effort, timestamps and usage remain distinct; missing values are unknown. | 1 | implemented-pass |
| `I9-AUDIT-04` | The report never fabricates events, usage, timestamps or terminal outcomes. | 1 | implemented-pass |
| `I9-AUDIT-05` | It scans only the requested run; no cross-run aggregation or history rewrite. | 1 | implemented-pass |
| `I9-AUDIT-06` | JSON/human output and exit status follow the native envelope. | 1 | implemented-pass |
| `I9-AUDIT-07` | No network, model, host or write effect. | 1 | implemented-pass |
| `I9-XPLAT-01` | Linux x86_64 (x86_64-unknown-linux-gnu, ubuntu-24.04) passes the native build, full suite and CLI journeys on its runner. | 1 | implemented-pass |
| `I9-XPLAT-02` | macOS arm64 (aarch64-apple-darwin, macos-14 with an uname -m arm64 assertion; a replacement arm64 image is recorded if needed) passes the native buil… | 1 | implemented-pass |
| `I9-XPLAT-03` | Windows x86_64 (x86_64-pc-windows-msvc, windows-2022) passes the native build, full suite and CLI journeys on its runner. | 1 | implemented-pass |
| `I9-XPLAT-04` | Build-only (Linux aarch64, macOS x86_64) and roadmap (Windows aarch64) targets are labelled and never certified; the §8.1 narrowing is an approved di… | 1 | implemented-pass |
| `I9-XPLAT-05` | Home/XDG/AppData and config/data paths match the platform table. | 1 | implemented-pass |
| `I9-XPLAT-06` | File modes/ACL behaviour is documented and tested; no false 0600 claim on Windows. | 1 | implemented-pass |
| `I9-XPLAT-07` | Symlink/hard-link/reparse checks are tested per platform. | 1 | implemented-divergence |
| `I9-XPLAT-08` | Atomic replace and interrupted-write reporting follow the platform rules. | 1 | implemented-pass |
| `I9-XPLAT-09` | The accepted exclusive lock file (I6 semantics) is used for archive; a concurrent writer fails with the accepted diagnostic, and platform lock limits… | 1 | implemented-pass |
| `I9-XPLAT-10` | Process-group/process-tree behavior for receipt exec is documented and tested or explicitly limited. | 1 | implemented-pass |
| `I9-XPLAT-11` | Completion install paths and unsupported shells are platform-aware. | 1 | implemented-pass |
| `I9-XPLAT-12` | Editor/opener invocation is safe and platform-aware; no shell injection. | 1 | implemented-pass |
| `I9-XPLAT-13` | CRLF input is accepted and output stability is documented. | 1 | implemented-pass |
| `I9-XPLAT-14` | Every platform claim records OS, architecture, toolchain, commit and CI run. | 1 | implemented-pass |
| `I9-XPLAT-15` | Unavailable/skipped jobs stay unavailable and never become certified. | 1 | implemented-pass |
| `I9-DIST-01` | Each certified target builds a --release --locked artifact. | 1 | implemented-pass |
| `I9-DIST-02` | SHA256SUMS covers every artifact and is verified before install. | 1 | implemented-pass |
| `I9-DIST-03` | Artifact names and the manifest record version, target, commit, toolchain and profile; determinism covers names/metadata/checksums/SBOM, not byte-ide… | 1 | implemented-pass |
| `I9-DIST-04` | Install from source and from a built binary is documented and smoke-tested. | 1 | implemented-pass |
| `I9-DIST-05` | Upgrade replaces/verifies the binary and leaves project data untouched. | 1 | implemented-pass |
| `I9-DIST-06` | Remove deletes only the binary; project data is never deleted. | 1 | implemented-pass |
| `I9-DIST-07` | Rollback reinstalls the previous verified artifact and reads accepted formats. | 1 | implemented-pass |
| `I9-DIST-08` | Release notes and the compatibility matrix are generated from the ledger. | 1 | implemented-pass |
| `I9-DIST-09` | No registry/marketplace publication happens without G-RELEASE authority. | 1 | implemented-pass |
| `I9-DIST-10` | The macOS 1.0 channel is source/Cargo plus unsigned CI artifacts unless a separate signing/notarization decision is approved; signed binaries require… | 1 | implemented-pass |
| `I9-LIC-01` | The Engine remains MIT in source and distributed artifacts. | 1 | implemented-pass |
| `I9-LIC-02` | The OpenSpec notice is preserved. | 1 | implemented-pass |
| `I9-LIC-03` | Third-party notices are complete for distributed artifacts. | 1 | implemented-pass |
| `I9-LIC-04` | The dependency licence inventory is generated from the lockfile/metadata. | 1 | implemented-pass |
| `I9-LIC-05` | An unknown/missing licence fails the gate until an explicit developer disposition exists; no automated legal allow/deny list is claimed. | 1 | implemented-pass |
| `I9-LIC-06` | The SBOM is deterministic CycloneDX 1.5 JSON with a fixed serial from version+commit, no wall-clock timestamp, stable ordering and Engine/dependency … | 1 | implemented-pass |
| `I9-LIC-07` | The SBOM is verified against the lockfile; no network dependency. | 1 | implemented-pass |
| `I9-LIC-08` | No legal-compatibility ruling or relicensing is made. | 1 | implemented-pass |
| `I9-PERF-01` | A reproducible harness measures the recorded scenarios with warm-up and repetitions. | 1 | implemented-pass |
| `I9-PERF-02` | Fresh-process --version is measured against the proposed p95 budget. | 1 | implemented-pass |
| `I9-PERF-03` | list on 100 changes/1,000 artifacts is measured cold and with OS cache. | 1 | implemented-pass |
| `I9-PERF-04` | show on a medium item is measured. | 1 | implemented-pass |
| `I9-PERF-05` | validate --all on 10,000 requirements/100 changes is measured against p95 ≤2 s. | 1 | implemented-pass |
| `I9-PERF-06` | status/task next on 100 changes/1,000 artifacts is measured cold and warm. | 1 | implemented-pass |
| `I9-PERF-07` | Archive planning on a medium change is measured. | 1 | implemented-pass |
| `I9-PERF-08` | Release binary size is measured per target against ≤25 MiB. | 1 | implemented-pass |
| `I9-PERF-09` | Every result records OS, CPU, memory, Rust, profile, commit and iterations. | 1 | implemented-pass |
| `I9-PERF-10` | Results report p50/p95, not a single sample. | 1 | implemented-pass |
| `I9-PERF-11` | No universal speed/cost claim is made. | 1 | implemented-pass |
| `I9-PERF-12` | No optimization weakens correctness, safety or accepted behaviour. | 1 | implemented-pass |
| `I9-PERF-13` | A benchmark dependency requires its own approval. | 1 | implemented-pass |
| `I9-PERF-14` | Peak RSS on the 10,000-requirement corpus is measured against ≤150 MiB. | 1 | implemented-pass |
| `I9-PERF-15` | Bounded-parallelism gain and the ≥2× aspiration are measured/reported, not treated as 1.0 gates; no Engine cache is claimed. | 1 | implemented-pass |
| `I9-PERF-16` | The Engine has no persistent cache in 1.0; the §9.2 cache-hit goal is an explicit design divergence and "warm" means OS file cache only. | 1 | implemented-pass |
| `I9-REL-01` | Native version may report 1.0.0 as a candidate only after G-PARITY, G-XPLAT, G-DIST, G-LICENSE, G-PERF, G-VERIFY and G-REVIEW; a released 1.0 claim a… | 1 | implemented-pass |
| `I9-REL-02` | Compat version continues to report target 2.2.0. | 1 | implemented-pass |
| `I9-REL-03` | Release notes/capability matrix/known limits are prepared from evidence. | 1 | implemented-pass |
| `I9-REL-04` | Tag/release/publish/deploy/merge require separate G-RELEASE authority. | 1 | implemented-pass |
| `I9-REG-01` | Full I1–I8 Rust suites remain green. | 1 | implemented-pass |
| `I9-REG-02` | Accepted native formats and records are unchanged. | 1 | implemented-pass |
| `I9-REG-03` | Collection scripts/verify.sh passes after documentation changes. | 1 | implemented-pass |
| `I9-REG-04` | No new native reinterpretation of openspec/ or compat reinterpretation of pentapro/. | 1 | implemented-pass |
| `I9-BOUND-01` | No command performs a network request. | 1 | implemented-pass |
| `I9-BOUND-02` | I9 adds no telemetry, model call or host dispatch; the accepted workset open opener spawn remains unchanged. | 1 | implemented-pass |
| `I9-BOUND-03` | I9 adds no Git mutation, credential access or deployment; the accepted store setup --init-git scoped Git effect and receipt exec remain unchanged. | 1 | implemented-pass |
| `I9-BOUND-04` | New I9 paths stay inside the selected root; escaping parents are refused. | 1 | implemented-pass |
| `I9-BOUND-05` | Symlinked/hard-linked/non-regular managed files are refused. | 1 | implemented-pass |
| `I9-BOUND-06` | Secrets, instruction bodies and environment values are not printed. | 1 | implemented-pass |
| `I9-BOUND-07` | Output is deterministic and JSON has no ANSI. | 1 | implemented-pass |
| `I9-BOUND-08` | No record/template/instruction string is executed. | 1 | implemented-pass |
| `I9-BOUND-09` | No new global/user-wide write beyond the accepted I4/I5/I6 effects inventoried in I9-ACCEPT-07/14/15/30/31/32; I9's own new writes stay project-conta… | 1 | implemented-pass |
| `I9-BOUND-10` | Limits (semantics, identity, remote truth, legal, platform) are reported. | 1 | implemented-pass |
| `I9-BOUND-11` | YAML/Markdown/spec parsing enforces bounded size, nesting, alias expansion and time and rejects duplicate keys where required. | 1 | implemented-pass |
| `I9-BOUND-12` | Dependency advisory/supply-chain status for the approved dependency set is reviewed before G-DECISIONS and G-RELEASE. | 1 | implemented-pass |
| `I9-BOUND-13` | Cross-project store/workset references remain read-only unless the pinned command writes; no silent repository switch. | 1 | implemented-pass |
| `I9-BOUND-14` | New I9 archive/context/schema mutations are listed in the threat model; accepted external effects are excluded from the violation set. | 1 | implemented-pass |
| `I13-CFG-01` | Settings come from the resolved root; a selected Store uses its config and a repository config never overrides it. | 1 | implemented-pass |
| `I13-CFG-02` | A pointer-only repo store: + lifecycle: fails with the pinned file/fix; a pointer-only repo without lifecycle keeps accepted behavior. | 1 | implemented-pass |
| `I13-CFG-03` | Missing/empty config is unconfigured; malformed whole document warns/no config for instruction reads but fails every validate form; fresh snapshot pe… | 1 | implemented-pass |
| `I13-CTX-01` | Artifact JSON uses trimmed context; text uses <project_context> with the fixed comment in the pinned order; absent/empty omits it. | 1 | implemented-pass |
| `I13-CTX-02` | Apply/create use untrimmed context and print it verbatim (operation-input section, no artifact envelope); multi-line/Markdown/URL/special characters … | 2 | implemented-pass |
| `I13-CTX-03` | 50 KiB boundary is accepted; over-limit/non-string is ignored with the pinned warning, never truncated. | 1 | implemented-pass |
| `I13-RULE-01` | Only the matching artifact receives rules in JSON/text; order is context → referenced stores → rules → template; empty lists/entries omitted; schema … | 1 | implemented-pass |
| `I13-RULE-02` | Rule keys are validated against the union of artifacts in all available schemas; unknown-everywhere warns, known-elsewhere does not; wrong shapes war… | 2 | implemented-pass |
| `I13-RULE-03` | Rule text is escapeEnvelopeTags(sanitizeInline(rule, Infinity)) in text (JSON raw); a hostile </rules><task> cannot forge a block. | 1 | implemented-pass |
| `I13-OPS-01` | Apply guidance appears only in apply; archive guidance only in archive; absent/empty omits operationGuidance. | 2 | implemented-pass |
| `I13-OPS-02` | Unknown operations field warns but keeps valid guidance; rules never become guidance; fresh snapshot per call. | 1 | implemented-pass |
| `I13-REF-01` | Artifact JSON/text and apply JSON/text include the referenced-store index with store/spec summaries, fetch recipe and diagnostics. | 1 | implemented-pass |
| `I13-REF-02` | context returns working-set member objects (role,id,path?,fetch?,status), not a top-level references array; missing root returns {root:null,members:[… | 3 | implemented-pass |
| `I13-REF-03` | Self-references omitted; invalid IDs kept with reference_invalid_id; duplicates silently dedup with first position/later remote fill; invalid remote … | 1 | implemented-pass |
| `I13-REF-04` | Referenced-store rendering is capped at 50 KiB with reference_index_truncated; specs keep the longest prefix; no network/clone. | 1 | implemented-pass |
| `I13-REF-05` | Hostile declared IDs/root/spec IDs/summaries/diagnostics are sanitized-then-escaped in artifact text, apply Markdown and context human output (exactl… | 3 | approved-safety-divergence |
| `I13-LIFE-01` | Valid actions/triggers resolve in trigger order for built-in/custom hooks; modes/title/default title/optional description match; lifecycle: null, act… | 2 | implemented-pass |
| `I13-LIFE-02` | Strict errors: unknown lifecycle keys, wrong shapes, policy, duplicate action/key/action-field, repeated top-level, alias/alias bomb, duplicate trigg… | 2 | implemented-pass |
| `I13-LIFE-03` | Action IDs/custom segments use /^[a-z0-9]+(?:-[a-z0-9]+)*$/; digit-leading accepted; trailing/repeated hyphens rejected. | 1 | implemented-pass |
| `I13-LIFE-04` | Invalid lifecycle does not block status/list/archive/validate-specs/validate-changes/single-item; assert their existing results, not a context/rules … | 1 | implemented-pass |
| `I13-LIFE-05` | Store root lifecycle is authoritative; pointer-only repo lifecycle fails; no repo+Store merge; YAML parse failure in the block fails the same way. | 1 | implemented-pass |
| `I13-LIFE-06` | lifecycle actions without --at lists hooks with at least one trigger/actions in order; --json/--store are accepted; valid empty hook via --at returns… | 4 | implemented-pass |
| `I13-LIFE-07` | --at validates hook/config, returns {hook,root,actions} or {hook,status} no actions; read-only, no process/agent launch. | 5 | implemented-pass |
| `I13-CREATE-01` | instructions create --json needs no change and returns root/context/create lifecycle or lifecycleError; creates no file/root. | 2 | implemented-pass |
| `I13-CREATE-02` | Missing root returns {root:null}/pinned status and creates nothing; --change/--schema custom create artifact uses the artifact path; --schema alone k… | 1 | implemented-pass |
| `I13-CREATE-03` | --preset is rejected as unsupported; no 2.4 preset surface is accepted or advertised. | 2 | implemented-pass |
| `I13-INS-01` | Apply JSON includes context/guidance/references/lifecycle or lifecycleError; archive includes context/guidance/lifecycle or lifecycleError but no ref… | 2 | implemented-pass |
| `I13-INS-02` | Archive remains read-only (no spec inspect/merge/move/write); it does not read references; text sections/order are pinned; invalid lifecycle keeps th… | 2 | implemented-pass |
| `I13-INS-03` | Generic artifact reads (instructions <artifact> --change) never read lifecycle and omit lifecycle/lifecycleError/operationGuidance with valid or inva… | 1 | implemented-pass |
| `I13-VAL-01` | validate --all adds lifecycle config finding {id,type,valid,issues}, byType.config, non-zero exit; changes/specs/single-item ignore lifecycle. | 2 | implemented-pass |
| `I13-VAL-02` | Config-only aggregate emits the lifecycle item/summary and exits 0 only when valid and no other invalid item exists; unparseable whole config fails e… | 3 | implemented-pass |
| `I13-ASSET-01` | Capture script PINNED_COMMIT=1cd87c4… regenerates 2.3.0 assets deterministically; byte/manifest match; removed without-skills.md gone. | 1 | implemented-pass |
| `I13-ASSET-02` | OPENSPEC_TARGET_VERSION, catalog.rs, completion manifest/assets.rs, test/version.rs/test/integrations.rs report 2.3.0; a fresh init plan and update -… | 3 | implemented-pass |
| `I13-ASSET-03` | Completion registry is regenerated from 2.3.0 with a recorded generator and byte-diff; lifecycle/lifecycle actions/--at/--json/--store present; no pr… | 2 | implemented-pass |
| `I13-PARITY-01` | I9 base is 2.2.0 and matches parity-registry-2.2.0.json; I13 overlay is 2.3.0/commit/hash; every I13 matrix row referenced; recursive registry covers… | 2 | implemented-pass |
| `I13-PARITY-02` | Family/source checks reject wrong-family I13/I9 references; negative controls fail for missing lifecycle subcommand, missing I13 row, wrong family, m… | 1 | implemented-pass |
| `I13-PARITY-03` | compat openspec version reports the static 2.3.0 target; native Engine remains 1.0.0 candidate; 2.4 surface unsupported; acceptance merges the overla… | 2 | implemented-pass |
| `I13-PARITY-04` | Recursive registry coverage freezes the 79 pre-I13 nested surfaces in nested-registry-baseline.json; the five lifecycle surfaces are ledger-covered; … | 1 | implemented-pass |
| `I13-PARITY-05` | Acceptance simulation on a temporary copy merges base+overlay, updates upstream to 2.3.0, keeps the 2.2.0 snapshot, removes the overlay, generates th… | 1 | implemented-pass |
| `I13-REG-01` | No new crate/network/subprocess/model/global write; I9 refusals/exit classes and I12 transaction guarantees remain; no-network/no-process evidence na… | 1 | implemented-pass |
| `I13-REG-02` | Existing behavior tests pass; version-pinned assertions updated by I13; context.members intentionally changes to member objects; stores/worksets/root… | 2 | implemented-pass |
| `I13-REG-03` | String store: pointer unchanged; 2.4 {id, checkout} map not silently accepted; legacy aliases work; context --code-workspace outside-root/overwrite/s… | 1 | implemented-pass |
| `I13-REG-04` | Reference-driven doctor health remains a documented divergence (doctor#effect:reference-health, implemented-divergence, I13-D-13); context gets the w… | 2 | implemented-divergence |
| `I14-PRESET-01` | Facade target is 2.4.1 at 28818247…; no 2.5.x surface; no new runtime crate/network/process; dependency inventory unchanged. | 1 | implemented-pass |
| `I14-PRESET-02` | Command-scoped preset preparation: root-resolving commands with default preparation refuse repo-backed links with preset_download_disabled before wri… | 1 | approved-safety-divergence |
| `I14-PRESET-03` | preset add repo URL and linked preset update refuse offline; preset extract repo URL is preset_link_invalid; exact preset_download_disabled literal/f… | 1 | implemented-pass |
| `I14-PRESET-04` | Local link {path, use}; non-empty unique kebab names; relative path from config.yaml, backslash normalization, absolute paths stay absolute; missing/… | 1 | implemented-pass |
| `I14-PRESET-05` | Repo link {repo, sha, use}; 40/64 hex lowercased; HTTPS/SSH URL rules (no credentials/whitespace/backslash/control/leading -); repo/path exclusive; s… | 1 | implemented-pass |
| `I14-PRESET-06` | Unknown keys, non-object entries, invalid use, duplicate names, malformed YAML with presets, pointer-only repo presets fail pinned preset_link_invali… | 1 | implemented-pass |
| `I14-PRESET-07` | Collection layout presets/<name>.yaml + optional schemas/<schema>/schema.yaml/templates; only schema/context/rules/operations/lifecycle; schema colle… | 1 | implemented-pass |
| `I14-PRESET-08` | Strict fields/settings/context size/lifecycle; escaping symlink/junction -> preset_invalid outside collection; inside link allowed; fresh read; case-… | 1 | implemented-pass |
| `I14-PRESET-09` | Missing local collection uses The preset collection at <path> isn't on this machine. plus the 2.4.1 repo-link fix; missing preset/invalid schema use … | 1 | implemented-pass |
| `I14-PRESET-10` | preset add argument/name/source precedence: missing args, invalid kebab, folder wins over URL, invalid URL, repo offline refusal before writes; dupli… | 3 | implemented-pass |
| `I14-PRESET-11` | Same-folder repeat idempotent and not revalidated; another-source conflict preset_name_conflict; new names validate schema/settings/lifecycle; projec… | 1 | implemented-pass |
| `I14-PRESET-12` | Add edits only presets, preserves bytes/comments/CRLF, creates config, writes absolute input absolute/relative config-relative, first-default line, e… | 1 | implemented-pass |
| `I14-PRESET-13` | Local-only update prints the exact no-update sentence; named unlinked repo preset_not_linked with fix variants/no secret leak; linked repo preset_dow… | 2 | implemented-pass |
| `I14-PRESET-14` | Extract moves exactly rules/operations/lifecycle (context stays), writes preset/schema copy/link, removes project-local schema at end, keeps user sch… | 2 | implemented-pass |
| `I14-PRESET-15` | Active changes: no metadata -> {preset}; same schema -> schema replaced with preset preserving fields; others untouched; warning stderr only when mov… | 1 | implemented-pass |
| `I14-PRESET-16` | Extract collisions (linked name/preset file/schema dir including built-in name), invalid name/folder/repo URL/project settings/lifecycle/schema fail … | 1 | implemented-pass |
| `I14-PRESET-17` | Extract plans all writes, rolls back on any failure, preserves pre-existing files/folders, keeps new copies and reports preset_extract_incomplete whe… | 1 | implemented-pass |
| `I14-PRESET-18` | Selection: first linked default; --preset; --schema suppresses; both preset_and_schema; unlinked error variants; instructions create --preset and rej… | 3 | implemented-pass |
| `I14-PRESET-19` | Metadata accepts schema/preset (both allowed, preset wins, schema validation skipped); preset-only writes; existing schema valid; empty/non-string/in… | 1 | implemented-pass |
| `I14-PRESET-20` | new change writes created, skip_specs from resolved schema generates, scaffolds specs/archive/config, uses full built-in/project/user resolver; confi… | 1 | implemented-pass |
| `I14-PRESET-21` | Preset:/preset positions in status/create/artifact/apply/archive; JSON root fields; --preset rejection message/fallback code. | 1 | implemented-pass |
| `I14-PRESET-22` | On an existing preset change, --schema overrides schema dir only; preset settings/lifecycle still load; no metadata rewrite. | 1 | implemented-pass |
| `I14-PRESET-23` | validate/show/change validate/change show/archive resolve presets; unlinked/unreadable/missing failures use pinned status shapes before partial outpu… | 1 | implemented-pass |
| `I14-PRESET-24` | status --all per-change error entry; validate --changes item issue; archive failure {archive:null,root,status} and change intact; archived metadata r… | 1 | implemented-pass |
| `I14-PRESET-25` | view/list/status task progress uses the change's preset schema directory; same schema name in two collections tracks different files. | 1 | implemented-pass |
| `I14-PRESET-26` | Context trimmed/blank-line join; rules preset+project order; apply/archive guidance order; preset schema effective; create has no guidance. | 1 | implemented-pass |
| `I14-PRESET-27` | Preset rule warning against its schema; project rules against all schemas+presets; invalid preset settings/schema/missing file fail preparing command… | 1 | implemented-pass |
| `I14-PRESET-28` | Combined lifecycle preset then project; duplicate action IDs invalid naming both files; preset invalid/unconfigured handled per command. | 1 | implemented-pass |
| `I14-PRESET-29` | lifecycle actions link-order presets, {name,hooks}/{name,error}, --at {name,actions}/error, omit unconfigured and no-hook presets, keep error entries… | 1 | implemented-pass |
| `I14-PRESET-30` | Only instructions create | 1 | implemented-pass |
| `I14-STORE-01` | store string or strict map {id, checkout: shared | 1 | implemented-pass |
| `I14-STORE-02` | Malformed categories (unparseable/non_string/invalid_map) with exact problems/fixes; valid-but-bad id invalid_store_id; wrapper Invalid store declara… | 1 | implemented-pass |
| `I14-STORE-03` | Forgiving config preserves map/warns invalid with 2.4.1 text; planning root ignores valid pointer with warning/malformed pointer; pointer-only preset… | 1 | implemented-pass |
| `I14-STORE-04` | Pointer consumers: init valid map integrations-only/no binding; malformed store_pointer_invalid; subdirectory/language refusals; store register/setup… | 1 | implemented-pass |
| `I14-STORE-05` | Writer version:1+canonical store/path/project; reader accepts non-empty strings, ignores version/unknown keys, no canonical requirement; .local/.giti… | 1 | implemented-pass |
| `I14-STORE-06` | Bind project/target validation order: no project, planning root, not dedicated/malformed, nested Git, not a checkout, registered checkout; exact code… | 3 | implemented-pass |
| `I14-STORE-07` | Bind relative target from cwd, canonical symlinked target/project, same binding idempotent, different/unreadable/non-regular store_bind_already_bound… | 1 | implemented-pass |
| `I14-STORE-08` | .local as a plain file -> store_error, no partial binding original preserved; symlinked/special non-regular managed path -> store_bind_unsafe_path; s… | 1 | implemented-divergence |
| `I14-STORE-09` | Unbind nearest project/nested Git/no binding/readable/unreadable/config changed; removed/path:null; never deletes checkout; exact human/JSON. | 3 | implemented-pass |
| `I14-STORE-10` | --store order: enclosing healthy checkout -> malformed pointer -> same-store dedicated -> registered; enclosing stops at nearest metadata ancestor; n… | 1 | implemented-pass |
| `I14-STORE-11` | No binding -> store_checkout_unbound exact message/fix/recovery agent; registered hint only in fix; no fallback. | 1 | implemented-pass |
| `I14-STORE-12` | Unreadable/wrong store/copied/moved/foreign/unhealthy binding -> store_checkout_binding_invalid recovery user; no replacement checkout. | 1 | implemented-pass |
| `I14-STORE-13` | Nested Git checkout -> store_checkout_project_mismatch recovery user for resolve/bind/unbind; shared/string behavior unchanged. | 1 | implemented-pass |
| `I14-STORE-14` | Root JSON binding only dedicated; store_id; every root-emitting consumer including show; schemas success and status error-without-change rootless, st… | 1 | implemented-pass |
| `I14-STORE-15` | Stderr banner Using OpenSpec root:/Bound in: for every store command incl. show; doctor success/failure JSON, human Store:/binding/Fix, metadata from… | 1 | implemented-pass |
| `I14-UPD-01` | Plan field order changes,notes,failures,asks; error document ...asks:false,status; asks false ordinary/up-to-date and always with --force. | 1 | implemented-pass |
| `I14-UPD-02` | .windsurf/skills/<skill> without force -> asks:true; dry-run writes/prompts nothing; non-dry-run prompt unchanged. | 1 | implemented-pass |
| `I14-UPD-03` | Command/workflow-only .windsurf, edited legacy files/home prompts, global skill prompts -> explicitly false/not claimed (recorded divergence). | 2 | implemented-divergence |
| `I14-UPD-04` | Missing project/error -> exit 1 single JSON with asks:false; --json without dry-run usage error empty stdout; human rendering unchanged. | 1 | implemented-pass |
| `I14-ASSET-01` | Deterministic 2.4.1 build exists/recorded; capture script pinned/verifies existing identity fields (version/commit/dist tree/node/manifest; no lockfi… | 1 | implemented-pass |
| `I14-ASSET-02` | Registry 2.4.1: **10 new surfaces** (preset, preset add | 1 | implemented-pass |
| `I14-ASSET-03` | OPENSPEC_TARGET_VERSION, catalog.rs, completion manifest/assets/version tests report 2.4.1; native Engine remains 1.0.0 candidate. | 1 | implemented-pass |
| `I14-PARITY-01` | 2.3.0 registry copied/verified ae3d32b8…/197 before regeneration; 2.2.0 c58d3c5e…/192 retained; base ledger 2.3.0/363 during implementation. | 1 | implemented-pass |
| `I14-PARITY-02` | Overlay 2.4.1/commit/new hash with only I14 rows; unique keys; supersedes I14->I13/I9 or I13->I9, target with probe/human_review, chain allowed, cycl… | 1 | implemented-pass |
| `I14-PARITY-03` | Pre-acceptance base+overlay and post-acceptance merged base strict parity; both snapshots validated in both branches; all 10 new surfaces/every I14 r… | 1 | implemented-pass |
| `I14-PARITY-04` | Merge script OLD 2.3.0/NEW 2.4.1; capability matrix I9/I13/I14 (column 3)/active+archived discovery/negative controls; pre-acceptance temp-dir genera… | 1 | implemented-pass |
| `I14-REG-01` | Existing I13/I9/I12 behavior/tests/lifecycle/config/references/stores/worksets/root/archive/status/view/validate/show/new/list/completion remain exce… | 1 | implemented-pass |
| `I14-REG-02` | No new runtime crate/network/clone/process/model/global skill; init --scope project accepted with no skillsScope persistence/global prompt; --scope g… | 1 | implemented-divergence |
| `I14-REG-03` | context --code-workspace refusals, I12 transactions, offline refusals, skip_specs/reference escaping behavior and store/root compatibility unchanged. | 1 | implemented-pass |
| `I14-REG-04` | Platform claims only for executed runners; Windows-target check/clippy not native runtime; 2.4.1 build/capture/differential/harness unavailable recor… | 1 | implemented-pass |
| `I15-SHIM-01` | Sibling openspec bin forwards argv to pentapro compat openspec, preserving stdin/stdout/stderr and success/failing exit, no shell/side effects/no fil… | 1 | implemented-pass |
| `I15-SHIM-02` | Compat --version/-V prints raw 2.4.1\n; version/version --json retain standalone/2.4.1 mapping/order; unknown option exit 1; README documents both bi… | 1 | implemented-pass |
| `I15-INIT-01` | Project profile ≥1 workflow installs/updates/links router openspec + 3 references (7 core); zero-workflow removes all; router stays ≥1; managed skill… | 2 | implemented-divergence,implemented-pass |
| `I15-INIT-02` | Explicit init --scope project + ≥1 tool/no failure/no pointer saves skillsScope: project (yaml then yml then create yaml; fresh no-language oracle by… | 2 | implemented-divergence,implemented-pass |
| `I15-UPD-01` | Update JSON order unchanged; predicate update-target root && configured-tool(global_skills_dir absent) && update-target project's config lacks skills… | 1 | implemented-pass |
| `I15-UPD-02` | Update legacy cleanup all-or-nothing: removable artifacts = managed command dirs/files, marker config blocks, AGENTS.md; openspec/project.md hint-onl… | 1 | implemented-pass |
| `I15-DOC-01` | Doctor JSON key order root/store/references/status; root shape/path/source/store_id/binding/healthy/status; store shape (id,metadata{present,valid,re… | 1 | implemented-pass |
| `I15-DOC-02` | Doctor local Git facts: probe only when root is git repo at root (nested non-repo no enclosing probe); origin URL; drift via bounded rev-list --left-… | 2 | implemented-divergence,implemented-pass |
| `I15-INST-01` | Artifact JSON skipped:true+exact warning after references before template; dependencies {id,done:true,path,description,skipped:true} for skipped; tex… | 1 | implemented-pass |
| `I15-YAML-01` | Explicit-null read/edit accepted: same-line/next-line lowercase !!null, lowercase URI null tag, null/Null/~/empty/[], BOM/CRLF; replace with block li… | 2 | implemented-divergence,implemented-pass |
| `I15-REG-01` | No new runtime crate/network/Option B/new process beyond shim+existing bounded git; offline refusals/safety divergences preserved; I15 overlay/toolin… | 1 | implemented-pass |
| `I16-PRESET-01` | Cache path/name/hash; completed cache reuse by implicit preparation and existing-same-repo add without Git; update/new-repo add always ls-remote; tem… | 1 | implemented-pass |
| `I16-PRESET-02` | Exact Git configuredGit profile: repo-location env cleanup, prompt/protocol/LFS/locale env, SSH command resolution (GIT_SSH_COMMAND/raw core.sshComma… | 1 | implemented-pass |
| `I16-PRESET-03` | Error classification precedence/regexes/reason-line/300-char; download/latest mapping exact codes/messages/fixes/targets (preset, config.presets) inc… | 1 | implemented-pass |
| `I16-PRESET-04` | Add repo success: latest HEAD lookup/parse/empty-head error; link names at commit; only-new-entry flow use; output Linked/Already (at sha) and mixed … | 1 | implemented-pass |
| `I16-PRESET-05` | Add validation/conflicts/replacement/edit safety: invalid folder/URL no secret; conflict message/source-dependent fix; new-repo missing preset exact … | 1 | implemented-pass |
| `I16-PRESET-06` | Update selection/no-op: one/all, normalized matching all duplicates, unlinked/none errors exact, stored repo/sha in output, up-to-date early return (… | 1 | implemented-pass |
| `I16-PRESET-07` | Update error categories/concurrency: latest/new-download direct download errors (target preset, known-SHA fix); checkPreset failures wrapped exact pr… | 1 | implemented-pass |
| `I16-PRESET-08` | Update diff/output: copied linked-only workspace (preset YAML + referenced schema dirs; old-invalid contributes preset file; symlink targets preserve… | 1 | implemented-pass |
| `I16-PRESET-09` | Preparation/consumers/extract: root-preparing commands incl. templates/schema subcommands download missing commits; human notice only, --json no stde… | 1 | implemented-pass |
| `I16-PRESET-10` | Boundaries/parity bookkeeping: no new runtime crate; only preset Git subprocess; active overlay owner/family I16 over base 449 rows, 10 matrix/4 req … | 1 | implemented-pass |
| `I17-SKILLS-01` | Full pinned 79-agent table/order from skills 1.9.1 (24 universal = skillsDir .agents/skills; antigravity/antigravity-cli universal but globalReadsCan… | 1 | implemented-divergence |
| `I17-SKILLS-02` | Machine lock dir/pid/EEXIST/stat-stale/retry/timeout/no-lock/always-release; pinned template-order selected skills (zero workflows empty, movesProjec… | 1 | implemented-divergence |
| `I17-SKILLS-03` | Removal after successful install (removeManagedSkills targets filtered by global support; per-target paths = getInstallPath plus raw globalSkillsDir/… | 1 | implemented-divergence |
| `I17-INIT-01` | Init scope validation/resolution exact order (--tools none first incl. valid global flag, explicit scope, own skills/project config, trimmed env vali… | 1 | implemented-pass |
| `I17-INIT-02` | Global setup/move prechecks then mutation ordering (uncovered configured tools using local configured variable, hosted Copilot optIn ?? managedFiles … | 1 | implemented-divergence |
| `I17-UPD-01` | Update global read error fallback, remember real only, target/missing/non-dir with/without global, home/outside no-project global refresh, hasProject… | 1 | implemented-divergence |
| `I17-UPD-02` | Interactive non-force offers: switch select exact title/options/default keep/alias inputs/EOF prompt_eof; keep saves scope with I15 report/guidance; … | 1 | implemented-divergence |
| `I17-UPD-03` | Plan.globalSkills optional after asks with runtime JSON property order write, changes, optional toolSelectionPending last (setup), change fields path… | 1 | implemented-pass |
| `I17-PROMPT-01` | Global Codex prompt allowlist/workflows/CODEX_HOME-trim path absolute resolution; released exact regular-no-link detection, edited scan in unsorted r… | 1 | implemented-pass |
| `I17-PROMPT-02` | Update legacy tool discovery dirs/files/global prompts excluding retired/configured; force/noninteractive auto-select all + Setting up skills for:; i… | 1 | implemented-divergence |
| `I17-DOC-01` | Boundaries/parity/docs: no new runtime crate/network/telemetry/editor; Cargo test target only; Plan backward compatible; active I17 overlay same-vers… | 1 | implemented-pass |
| `I18-TELEMETRY-01` | Telemetry config/runtime fields and schema/opt-out/migration/tracking semantics: user-settable telemetry.enabled boolean; runtime passthrough telemet… | 1 | implemented-divergence |
| `I18-TELEMETRY-02` | Compat action hooks: only pentapro compat openspec/sibling shim action commands; native pentapro untracked; hook eligibility bound to actual command … | 1 | implemented-divergence |
| `I18-TIP-01` | Completion tip and standalone suppression: exact COMPLETION_TIP_MESSAGE leading newline stderr; CI truthy or OPENSPEC_NO_COMPLETIONS=1 suppress witho… | 1 | implemented-divergence |
| `I18-CONFIG-01` | Config command compatibility with telemetry/runtime fields: existing get/list/set/unset/reset/profile behavior; telemetry.enabled only settable neste… | 1 | implemented-divergence |
| `I18-VERSION-01` | Standalone version --check gates/feed/probes: disabled when OPENSPEC_NO_UPDATE_CHECK defined (incl empty) or NODE_ENV=test; explicit requested ignore… | 1 | implemented-divergence |
| `I18-VERSION-02` | Version report under Engine standalone mapping: JSON key order schemaVersion, version, install, update; install {location, packageManager:null, scope… | 1 | implemented-divergence |
| `I18-UPDATE-01` | Update live note: dry-run/--dry-run --json skip update-check request/note/standalone tip (existing plan/asks/JSON/human/hooks preserved); update --js… | 1 | implemented-divergence |
| `I18-INSTALL-01` | Install validation/source/target/runner: parser/help/usage; latest or v?X.Y.Z[-prerelease] 1-10 digit core/1-64 prerelease no build; invalid ✖ Error:… | 1 | implemented-divergence |
| `I18-INSTALL-02` | Install outcome/PATH/error/safety: runner spawn error/nonzero ✖ Error: The standalone install did not finish (installer: <scriptUrl>). exit1 no succe… | 1 | implemented-divergence |
| `I18-FEEDBACK-01` | Feedback parser/title/body/manual URL/manual fallback: existing parser/help/usage errors; message/body whitespace preserved; title whitespace normali… | 1 | implemented-divergence |
| `I18-FEEDBACK-02` | Feedback gh flow: availability argv-only which gh Unix/where gh Windows and gh auth status no shell; logged-in gh issue create --repo Fission-AI/Open… | 1 | implemented-pass |
| `I18-BOUND-01` | Boundaries/parity/docs: no new runtime crate/network lib, Cargo.lock unchanged, Cargo.toml only [[test]] i18; bounded curl transport hardening (--dis… | 1 | implemented-pass |
| `I19-CMD-01` | Parser/help/scope/hooks/env selection: config edit accepts parent --scope before/after (--scope <v>/--scope=<v>; last wins; empty falsy/allowed; --sc… | 1 | implemented-divergence |
| `I19-SPLIT-01` | Editor command splitting/selection: exact splitEditorCommand POSIX/win32 grammar (double quotes, POSIX single quotes, POSIX outside-double backslash … | 1 | implemented-divergence |
| `I19-LAUNCH-01` | Launch/outcome/failures: argv [split args..., configPath] own final arg (config path with spaces remains one arg); direct argv spawn inherited stdin/… | 1 | implemented-divergence |
| `I19-INIT-01` | Config initialization/read: with hooks suppressed (hooks may pre-create/update hook-owned config otherwise), after parser/scope/hooks/editor-env/path… | 1 | implemented-divergence |
| `I19-VALIDATE-01` | Schema validation: exact Zod 4.6.7 GlobalConfigSchema/validateConfig: root non-object : Invalid input: expected object, received <type>; type names n… | 1 | implemented-divergence |
| `I19-BOUND-01` | Boundaries/regression/platform: no new crate (Cargo.lock unchanged; Cargo.toml only [[test]] i19); only new process is direct argv user editor with i… | 1 | implemented-pass |
| `I19-DOC-01` | Parity/tooling/docs: active I19 overlay 7 rows/5 requirements over 482-row/388-matrix-row base (owner/family I19, effect, no probe, archive-stable co… | 1 | implemented-pass |

## Open matrix rows

None.

## Unresolved ledger references

None.
