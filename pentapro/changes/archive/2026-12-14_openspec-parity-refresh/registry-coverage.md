# Pre-I13 nested registry coverage baseline

This is an explicit **pre-existing coverage gap**, not a 2.3.0 claim. The I13 stricter recursive parity check treats these 79 nested surfaces as a frozen baseline: any other missing nested surface fails, and the five new 2.3.0 `lifecycle` surfaces must be represented in the I13 overlay ledger. Remove an entry only when a later change adds a ledger row and evidence for it.

| Surface | Kind |
| --- | --- |
| `new change --description` | flag |
| `new change --goal` | flag |
| `new change --schema` | flag |
| `new change --json` | flag |
| `new change --store` | flag |
| `store setup --path` | flag |
| `store setup --init-git` | flag |
| `store setup --no-init-git` | flag |
| `store setup --remote` | flag |
| `store setup --json` | flag |
| `store register --id` | flag |
| `store register --yes` | flag |
| `store register --json` | flag |
| `store unregister --json` | flag |
| `store remove --yes` | flag |
| `store remove --json` | flag |
| `store list --json` | flag |
| `store ls` | subcommand |
| `store ls --json` | flag |
| `store doctor --json` | flag |
| `workset create --member` | flag |
| `workset create --tool` | flag |
| `workset create --json` | flag |
| `workset list --json` | flag |
| `workset ls` | subcommand |
| `workset ls --json` | flag |
| `workset open --tool` | flag |
| `workset remove --yes` | flag |
| `workset remove --json` | flag |
| `change show --json` | flag |
| `change show --deltas-only` | flag |
| `change show --requirements-only` | flag |
| `change show --diff` | flag |
| `change show --no-interactive` | flag |
| `change list --json` | flag |
| `change list --long` | flag |
| `change validate --strict` | flag |
| `change validate --json` | flag |
| `change validate --no-interactive` | flag |
| `spec show --json` | flag |
| `spec show --requirements` | flag |
| `spec show --no-scenarios` | flag |
| `spec show --requirement` | flag |
| `spec show --no-interactive` | flag |
| `spec list --json` | flag |
| `spec list --long` | flag |
| `spec validate --strict` | flag |
| `spec validate --json` | flag |
| `spec validate --no-interactive` | flag |
| `completion generate` | subcommand |
| `completion install` | subcommand |
| `completion install --verbose` | flag |
| `completion uninstall` | subcommand |
| `completion uninstall --yes` | flag |
| `config path` | subcommand |
| `config list` | subcommand |
| `config list --json` | flag |
| `config get` | subcommand |
| `config set` | subcommand |
| `config set --string` | flag |
| `config set --allow-unknown` | flag |
| `config unset` | subcommand |
| `config reset` | subcommand |
| `config reset --all` | flag |
| `config reset --yes` | flag |
| `config edit` | subcommand |
| `config profile` | subcommand |
| `schema which --json` | flag |
| `schema which --all` | flag |
| `schema validate --json` | flag |
| `schema validate --verbose` | flag |
| `schema fork --json` | flag |
| `schema fork --force` | flag |
| `schema init --json` | flag |
| `schema init --description` | flag |
| `schema init --artifacts` | flag |
| `schema init --default` | flag |
| `schema init --no-default` | flag |
| `schema init --force` | flag |

Source: the pinned 2.2.0 completion registry compared with the I9 ledger command/flag/subcommand rows. The machine-readable list is `nested-registry-baseline.json`.
