# Parity ledger reference

The consolidated ledger is `pentapro/proof/parity-ledger.json`. During an active change the same file lives at `pentapro/changes/<change>/parity-ledger.json`; both existing at once is a failure.

## Schema

```json
{
  "schema_version": 1,
  "upstream": {"name": "openspec", "version": "2.2.0", "commit": "<sha>", "registry_sha256": "<sha256>"},
  "rows": [{"id": "...", "surface_key": "...", "kind": "...", "matrix": "...", "disposition": "...", "requirement": "...", "source": "...", "evidence": "...", "probe": null, "human_review": {"reviewer": "...", "reason": "..."}, "owner": "...", "decision": null}]
}
```

`kind` is one of `command`, `subcommand`, `flag`, `alias`, `default`, `env`, `json`, `exit`, `effect`. `disposition` is one of `implemented-pass`, `implemented-divergence`, `approved-safety-divergence`, `not-required-1.0`. There is no pending state in a committed ledger.

## Surface key grammar

- `schema fork` — command path
- `schema fork --force` — flag
- `list#default.sort` — default
- `list#env:NO_COLOR` — environment variable
- `show#json` — JSON shape
- `archive#exit` — exit status
- `archive#effect:journal` — filesystem effect

## Adding a row

1. Find the matrix row the surface implements and the requirement it belongs to.
2. Add exactly one row with a unique `id` and `surface_key`.
3. Provide a real `evidence` locator (test, report or CI run) or an explicit `human_review` with reviewer and reason.
4. Never invent a row to make strict mode pass.

## Gates

```sh
cargo test --test parity                                   # structural
PENTAPRO_PARITY_STRICT=1 cargo test --test parity          # G-PARITY
python3 scripts/engine/capability_matrix.py --ledger pentapro/proof/parity-ledger.json \
  --matrix pentapro/changes/archive/<change>/oracle-matrix.md \
  --output-dir docs/agents/runs/<run> --commit <sha> --check
```

The capability matrix and release notes are generated; never edit them by hand. The generator reads the Engine version from `Cargo.toml`, so a version bump requires regeneration.
