# PRODUCTION — I8 operation, recovery and security

## Runtime and build

- Linux is the exercised runtime. macOS/Windows path, link and filesystem behavior is unit-modeled; no native certification is claimed. Cross-platform certification remains I9.
- Rust 1.100.x with Cargo, edition 2024, offline locked builds. No Node.js or Python is required to use I8; Node is needed only for the existing collection/plugin tests, and Python only for the optional factory helpers.
- Build and check:

```bash
cargo build --locked --offline
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
bash scripts/verify.sh
git diff --check
```

- Installation remains `cargo install --path . --locked`. I8 performs no registry, network, model, telemetry or host call at runtime.

## Command surface and exit classes

| Command | Reads | Writes | Notes |
| --- | --- | --- | --- |
| `host inventory` | project-local host dirs | nothing | read-only; findings do not fail by default |
| `host diagnose` | project-local host dirs | nothing | `--strict` exits 1 on findings |
| `setup plan` | plan input, project files | nothing | validates/canonicalizes; `--strict` exits 1 on findings |
| `setup apply` | plan, authorization, project files | setup journal + declared targets | requires authorization; journaled |
| `setup recover` | journal, authorization | backups/targets | explicit rollback or complete only |
| `bundle inventory` | bundle directory | nothing | canonical manifest on stdout |
| `bundle verify` | bundle, manifest | nothing | `--strict` exits 1 on drift |
| `lessons check` | lessons Markdown | nothing | read-only |
| `lessons candidates` | candidate JSON/JSONL | nothing | read-only; adoption is external |
| `profile resolve` | policy JSON | nothing | `--strict` exits 1 on invalid policy |
| `metrics record` | metric input | run-local `metrics.jsonl` | append-only; no authorization record needed |
| `metrics summarize` | run-local ledger | nothing | read-only |

Exit statuses: `0` success (including read-only findings by default), `1` operational/validation findings or `--strict` failure, `2` usage/configuration error. JSON success uses `{ "schema_version": 1, "command": "...", "data": ... }`; failures use the native error envelope on stderr with empty stdout. JSON contains no ANSI. Human output is plain and noninteractive.

## Files, ownership and modes

- New commands accept `--project <git-root>`; the root is resolved to the actual Git top-level and must match. `--root` continues to belong to I1 native commands and is not reinterpreted.
- Run-local state:

```text
docs/agents/runs/<run-id>/metrics.jsonl
docs/agents/runs/<run-id>/setup/<plan-id>/journal.json
docs/agents/runs/<run-id>/setup/<plan-id>/authorization.json
docs/agents/runs/<run-id>/setup/<plan-id>/backups/
docs/agents/runs/<run-id>/setup/<plan-id>/staged/
```

- New files are created with mode 0600. Existing modes are preserved. Directory creation refuses symlinked or non-directory ancestors.
- `metrics.jsonl` is append-only and fsynced. The setup journal is replaced atomically. Backups and staged copies are evidence, not canonical source.
- No file outside the project root is read or written. No global/user configuration, credentials, environment secrets or prompt logs are read or written.

## Setup apply operation

1. Resolve the project root, run directory and current snapshot.
2. Validate the plan and authorization; recompute the canonical plan hash and every declared source hash.
3. Preflight every action, decision, preserve path, manual item and parent directory before any mutation.
4. Acquire the shared run lock. Refuse a held/stale lock without removing it.
5. Create `setup/<plan-id>/`, copy the authorization, stage source bytes, write the journal with status `applying`.
6. Apply actions in stable plan order. `create` uses a same-directory temporary file, flush, fsync and rename. `ensure_lines` backs up the original and writes the existing bytes plus the missing lines with the same atomic pattern.
7. Re-read every target. Verify hashes, preserved prefixes, decisions and that preserve/manual paths are untouched. Record `complete` with the result snapshot.
8. On failure, record `failed` with the exact applied set and leave the journal/backups for explicit recovery. Never retry automatically.

An identical retry against a completed journal is a no-op success. A changed plan, source, target or snapshot fails without a partial silent write.

## Recovery

`setup recover --run <run-id> --transaction <plan-id> --action rollback|complete --authorization <file>`:

- I8 uses one setup transaction per plan, so `transaction_id == plan_id`; `--transaction` selects that ID.
- Requires the same authorization identity and plan hash, plus the journal's recorded action state. It does not re-require the current tree to equal the original pre-apply snapshot.
- `rollback` restores `ensure_lines` backups and removes created targets that this transaction applied; it does not revert unrelated work or Git history.
- `complete` applies only remaining actions whose source hash, target precondition and plan hash still match; otherwise it fails without force.
- Missing, mismatched or unsafe transactions fail `not_found` or `conflict`. No automatic cleanup, lock deletion or repair is performed.

## Security and privacy

- Root containment, regular-file/single-link checks and symlink-parent refusal apply to every managed path.
- Host inventory never prints instruction text or permission values; it reports lengths, hashes and key names.
- Authorization files are evidence, not authentication. The Engine cannot verify a human decision, a message or a signature.
- Metrics are local and explicit. No automatic collection, network export, telemetry, provider pricing inference or savings claim is made.
- The Engine never dispatches a host or agent, runs a model, reads credentials, mutates Git or executes strings from plans, manifests, candidates or records.

## Compatibility and rollout

- I1–I7 commands, formats and records are unchanged. `run.json` v1, `events.jsonl` v1, plan/events/receipts/TDD and closeout/delivery behavior remain authoritative.
- I8 adds native command families only; the compatibility facade is untouched.
- Adoption is incremental: use `host inventory`/`bundle verify` first, then `setup plan`, review the findings/manual items, and only then `setup apply` under explicit authorization. A failed apply leaves a recoverable journal rather than a hidden partial state.
- No migration of existing projects is required. Existing host profiles, skill bundles, lessons records and metrics are read-only inputs.

## Operational limits

- Linux x86_64 only in this increment; no cross-platform certification.
- No multi-file power-loss durability, distributed locking or remote attestation.
- Bundle hash equality proves byte identity, not publisher identity or legal compatibility.
- Host inventory cannot prove live discovery, model availability, permissions or role execution.
- Metrics depend on host-exposed values; unknown values remain unknown.
