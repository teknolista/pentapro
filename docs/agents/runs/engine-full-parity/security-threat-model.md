# I9 threat-model delta (2026-12-09)

This record covers the I9 additions only. It does not replace the `security-i9`
review, the dependency advisory review or legal review.

## Assets and trust boundaries

- Project specifications and accepted records under `openspec/`, `pentapro/`,
  `docs/agents/` and `.pentapro/`.
- The selected project root and its Git identity.
- User configuration, completion profiles and the global store/workset registry
  (accepted I4/I5 effects, not new I9 writes).
- Release artifacts, checksums, licence inventory and SBOM.

The Engine is a local noninteractive CLI. It does not trust file names, links,
environment values, YAML/Markdown structure or repository remotes. It does not
establish remote truth or semantic correctness.

## New I9 mutations and controls

| Mutation | Threat | Control | Evidence |
| --- | --- | --- | --- |
| `archive` consolidation | Interleaved writers, partial multi-file writes, crash mid-transaction | Root-exclusive `.pentapro-engine.lock`; durable `.pentapro/archive/<txn>/` journal with pre-state, before/after hashes, staged bytes and backups; explicit `archive recover --transaction --action rollback\|complete`; no auto-repair | `test/compat.rs`; `s3-archive-oracle.md`; `s4-archive-edges.md` |
| `context --code-workspace` | Write outside the selected root through a symlink or `..` | Canonical root containment; outside-root refusal; symlink/unsafe-destination refusal; inside-root write only under the documented option | `test/compat.rs`; `s6-context-doctor-oracle.md` |
| `schema fork`/`schema init` | Overwrite or publish a partial schema | Project-local writes; collision/traversal refusal; force/backup rule; staged publication; no global schema directory | `test/compat.rs`; `s5-schema-oracle.md`; `s5-schema-fork-init-oracle.md` |
| Release tooling | Leaking local paths, secrets or non-deterministic output into artifacts | Stdlib-only generator; fixed artifact ordering; no network; deterministic SBOM serial from version+commit; checksums cover every artifact; licence inventory fails on unknown entries | `scripts/engine/release_manifest.py`; `s11-dist-licence-sbom.md` |

## Accepted external effects (excluded from new-violation claims)

- I4 `store setup --init-git` scoped `git init`/initial commit and global
  store-registry writes.
- I5 `workset open` opener spawn, completion profile/shell edits, `init`/`update`
  `projects.json`/profile migration and atomic 0600 global config writes.
- I6 `receipt exec` explicit-argv subprocess execution.
- These are inventoried under `I9-ACCEPT-*` and remain unchanged by I9.

## Residual risks and limits

- Windows has no stable link-count check in std; the hard-link check is a
  documented no-op there. Windows process cleanup is `child.kill()` rather than
  a job object.
- No power-loss durability or multi-file atomicity is claimed; journals make
  effects inspectable, not magically atomic.
- Parsers are bounded, but no proof of semantic correctness is offered.
- No network, telemetry, model call or persistent Engine cache is added.
- No dependency advisory database or legal-compatibility ruling is established
  by this record; `I9-BOUND-12` remains open until that review exists.

## Verification

- Linux: `cargo test` (645 tests), `cargo clippy --all-targets -- -D warnings`,
  `scripts/verify.sh` and the differential harness pass on the certified
  snapshot.
- Native macOS arm64 and Windows x86_64 execution is claimed only through the
  recorded CI runs 48424795215 and 48427361067; see
  `s10-platform-evidence.md`. Windows hard-link counting and process-tree
  guarantees remain explicit limits.
