# I13 post-acceptance reconciliation — evidence

Run after the accepted I13 delivery. Scope: reconcile the five-pillar baseline and collection with the published 2.3.0 state, close the two bounded-stop notes (standalone node-property duplicate detection and regular-root duplicate test breadth), synchronize the installed collection and publish through `factory-shipper` with a receipt-checked closeout.

## Changes

- `src/compat/project_config.rs`: `block_base_indent` now ignores standalone YAML node-property lines (`!local`, `&anchor`, combinations) so duplicate top-level `lifecycle:` detection covers the `---\n!local\n  ...` spelling. Valid single-block documents still resolve.
- `test/i13.rs`: added pointer and regular-root cases for marker-line, tagged/anchored-flow and standalone-property duplicate spellings; added valid standalone-property single-block cases. No existing assertion was weakened.
- Baseline reconciliation: `pentapro/product/features.md`, `pentapro/project/architecture.md`, `pentapro/production/operations.md`, `pentapro/proof/verification.md`, `pentapro/process/index.md`, `pentapro/process/engine-roadmap.md`, `docs/README.md`, `docs/pentapro-unified-development-plan.md` and `README.md` now describe the accepted 2.3.0 facade, its limits and I13.
- `skills/pentapro-engine`: version 1.1.0, module map and parity-ledger reference updated for the 2.3.0 base+overlay model and accepted divergences. `plugin.json` 3.6.7; generated host metadata synchronized.
- Archived I13 contract: final acceptance/publication authority, completed tasks and proof gates; the two bounded notes are recorded as resolved by this reconciliation.
- Installed project collection refreshed from the source (`skills/` → `.agents/skills/`, `plugin/` → `.agents/plugin/`); no role profile changed.

## Commands and results

| Command | Result |
| --- | --- |
| `cargo fmt --all --check` | pass |
| `cargo clippy --all-targets --locked -- -D warnings` | pass |
| `cargo clippy --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings` | pass |
| `cargo check --tests --locked --target x86_64-pc-windows-msvc` | pass |
| `cargo test --locked` | 698 tests, 0 failed (16 `test/i13.rs`, 5 `test/parity.rs`) |
| `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` | 5/5 pass |
| `bash scripts/verify.sh` | pass — 812 Markdown files, 2527 links/anchors, 27 version checks, 0 issues; Python 234 tests OK (2 skipped), Node 27 + 4 |
| `python3 scripts/package_plugin.py --check` | pass |
| `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project . --host opencode --host antigravity` | `current`, 12/12 |
| `diff -rq skills .agents/skills` / `diff -rq plugin .agents/plugin` | no differences (excluding `__pycache__`) |
| Manual binary probes (`lifecycle actions`, `instructions create/apply/archive`, `validate --all`) | behave as specified; exotic duplicate now fails closed with `Duplicate top-level 'lifecycle'` |

## Limits

No new runtime dependency, network, clone, process or global write. No native Windows/macOS runtime was executed locally in this reconciliation; coverage is the prior CI evidence plus the Windows-target check/clippy. The oracle checkout was not available, so asset re-capture, completion-registry `--check` and the full differential harness were not re-run. `doctor` reference health (I13-D-13), sanitized/escaped reference rendering (I13-D-17) and excluded `skip_specs` rendering (I13-D-19) remain recorded limits; `!!null` remains the inherited non-blocking note. The untracked `docs/pentapro-software-factory-improvements.md` from another session was preserved and not staged.
