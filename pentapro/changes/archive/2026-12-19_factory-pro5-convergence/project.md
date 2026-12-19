# PROJECT — design and boundaries

## Current design

Pro5 keeps its existing CLI families and envelope (`{"schema_version":1,"command":"<family> <action>","data":...}` and typed `error` objects on stderr). New behavior reuses existing modules and adds focused modules where no existing owner covered the operation:

- `src/run_state.rs`: `run scope` reuses the strict source inventory/fingerprint scanner and exposes active contract hashes; save error ordering and snapshot checks retained.
- `src/delivery_receipts.rs`: strict JSONL/record validation, Git raw-diff classification, index/tree blob checks, append-only history/event checks and primary commit/push confirmation; read-only.
- `src/profile_check.rs` + `host check`: safe profile/template reads, Markdown/TOML metadata comparison with a strict bounded TOML parser (tables, headers with comments, segment-safe quoted/dotted/inline keys, arrays-of-tables, multiline strings/continuations, byte-safe Unicode escapes, comment control validation, numeric/date validation with canonical datetime/microsecond equality, nesting limit 128 and 64 key segments), project symlink refusal, status/exit mapping and JSON diagnostics.
- `src/setup.rs`: preflight-safe `.gitignore`/`.gitattributes` merge preserving BOM/CRLF, rule order, permissions and atomic replacement.
- `src/events.rs`: summary is read-only/lock-free and tolerates branch drift while `append` retains identity/locking; invocation order and usage merging preserved.
- `src/quiz.rs`, `src/prototype.rs`: bounded local validation/rendering, optional template resolution, stateful start-tag/attribute scanning (slash-separated attributes, unquoted quote content, quoted `>` and literal `<`/`<=`/`--!>` text, curated HTML5 ASCII/punctuation/whitespace named and numeric character references decoded for CSS/href checks with linear bounded lookahead; active/malformed markup rejected), relative output resolution without side effects before validation, protection of all consumed inputs and the installed `ui-design-web` package root, bounded fragment reads and exclusive randomized staging files; output replacement remains atomic and previous output is preserved on failure. Output symlink targets resolve like the baseline `Path.resolve()` while inputs/package remain protected; staging uses exclusive randomized files with 0600 permissions on Unix.
- CLI parsers across `run`, `events`, `task`, `tdd`, `receipt`, `delivery`, `host`, `setup`, `prototype`, `quiz` and `audit` reject missing values, unknown flags and invalid shapes without indexing panics.
- Skills/references/templates, project guides and local mirrors are documentation/configuration owners; no new orchestrator, sixth PentaPRO dimension or parallel state store is added.

## Decisions and trade-offs

- **One runtime tool vs Python helpers:** Pro5 1.1.0 owns the deterministic runtime operations; removal occurs only after equivalent native coverage and pre-cutover differential evidence, satisfying Section 8 T1–T6 sequencing.
- **Native envelope vs byte-identical helper output:** file formats and field semantics are preserved; Pro5 human/JSON envelopes and explicit exit codes replace Python helper defaults and are documented in skills/README. `pro5 init` keeps its native wording while generating the same managed tree.
- **Asset paths for installed skills:** bundled `.gitignore`, agent templates and prototype viewer assets live in the installed skill directory; commands accept explicit `--assets`/`--templates`/`--template` paths so they work from project roots and standalone installs.
- **Fallback honesty:** active instructions use Pro5 and do not invoke deleted helpers; missing `pro5` produces a reported gap/approved equivalent rather than a false automatic pass.
- **Narrowed release authority:** source version `1.1.0`, plugin bundle `3.8.0` and local source build/install are implemented; no new GitHub tag or release is created. README keeps the existing published `v1.0.0-test.1` reference and states that a new tag/release needs separate authorization.
- **Historical link-only reconciliation:** three dead link locations across two historical files referencing removed helper/test paths were retargeted to current Pro5/native-test owners with disclosure; historical claims and other files remain unchanged.
- **Justified CI cutover deviation:** T5 excluded workflow changes, but removing helpers makes the validate receipt classifier/tests and the engine version smoke stale. T6 therefore changes only those two workflow references (classifier command/test discovery and `1.1.0` literals), preserving permissions and all other behavior.
- **Justified exceptions:** `plugin/opencode.mjs` (OpenCode host adapter), `skills/pr-quiz/assets/pr-quiz.yml` + its `workflow.cjs` test (PR Quiz host workflow owner), `evals/` (evaluation maintainer), `scripts/` except `scripts/engine/` (collection maintenance/CI), `scripts/engine/` (Engine release/parity).

## Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Semantic drift from helper behavior | Pre-removal differential checks plus native positive/negative fixtures, strict JSON/schema checks and pinned expected hashes. |
| Existing user customizations overwritten | Local profile sync preserves customized metadata; canonical templates remain unchanged; `host check` reports `metadata_customized` separately. |
| Version/metadata inconsistency | Synchronize all manifests via `scripts/package_plugin.py --sync`; verify skill versions, README/inventory and capability matrix on final snapshot. |
| False-green profile validation or unsafe prototype overwrite | Strict TOML parser rejects malformed/unterminated documents while accepting valid tables/comments/arrays; prototype checks canonical output, inputs and package root before creating directories and stages through exclusive files. Regression tests cover malformed profiles, relative/`..` outputs, package/template overwrite attempts and HTML edge cases. |
| CI regression from removed helpers | Update validate/engine workflows only as required by cutover/version; verify inventory/package/clean-checkout controls and record hosted CI pending vs observed. |
| Release overreach | No new tag/release action; local source build/install only under recorded request. |

## Dependencies and constraints

No new crates or Python packages. Rust 1.100.0, existing Cargo.lock dependencies, Git, Python 3.12+ for maintenance tests and Node 24 for existing collection workflows. Windows-target compile/clippy uses the installed Windows target; native Windows runtime remains subject to existing CI coverage.
