# PROOF — Harness review follow-up

## Criteria-to-check mapping

| Criterion | Checks |
| --- | --- |
| HRF-R1 pin labels | `grep -n 'actions/checkout@' .github/workflows/*.yml` shows one consistent tag for the shared SHA; tag verified through the GitHub refs API (`v7.0.1` → `3d3c42e5…`; `v7.1.0` does not exist). Other `uses:` pins are audited for the same class. |
| HRF-R2 lessons schema | `cargo run --locked -- lessons check --lessons docs/agents/lessons-learned.md --json` is parsed; each `findings[].line` is joined to `entries[].id`, and the assertion is that no joined ID is after `LL-030` (filtered check, not exit code, because legacy entries keep the command informational). `git diff` for `LL-001`–`LL-030` is empty. |
| HRF-R3 inventory | `python3 scripts/check_script_inventory.py`; the two inventory rows name the direct suites and the check_receipts row no longer says "Indirectly covered" or "No dedicated standalone unit test file"; `grep -F 'direct: scripts/tests/test_receipt_oracle.py' docs/script-inventory-manifest.json` and the matching eval-isolation string succeed. |
| HRF-R4 review index | `python3 scripts/validate_collection.py`; every new link in `docs/reviews.md` resolves; `git diff --check`. |
| HRF-R5 installed/delivery | `diff -rq -x __pycache__ skills .agents/skills` and the same for `plugin`/`.agents/plugin` are empty; `python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .` reports 18 current; `bash scripts/verify.sh`; Cargo fmt/clippy/test/strict parity; independent verifier/reviewer; archive; `factory-shipper` pushes one reviewed primary commit to `origin/main` plus the bounded receipt-only closeout commit; hosted CI observed afterward. |

## Executed evidence before implementation (baseline `ebd1685`)

- Collection: `bash scripts/verify.sh` exit 0. Exact counts are re-derived from the final run before acceptance; the earlier snapshot's recorded counts are not reused.
- Engine: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` (10 passed) all green.
- Full differential: `python3 test/differential.py target/debug/pro5 /tmp/opencode/openspec-2.4.1/bin/openspec.js "$(command -v node)"` → exit 0, 322 PASS, 25 NORMALIZE, 0 FAIL (log `/tmp/opencode/hrf-differential.log`); oracle identity pinned 2.4.1 `2881824…`.
- Installed collection: `diff -rq -x __pycache__` empty for skills and plugin; `check_agent_profiles.py --project .` reports 18 current profiles.
- Pinned-oracle replays (manual, non-destructive):
  - `python3 scripts/capture_integrations_assets.py --oracle /tmp/opencode/openspec-2.4.1 --out /tmp/opencode/captured-integrations-assets` then `diff -rq` against `src/compat/integrations/assets` → identical (30 assets).
  - `node scripts/engine/generate_completion_registry.mjs --oracle /tmp/opencode/openspec-2.4.1 --check` → matches.
  - `node test/fixtures/generate-i3-fuzz.mjs /tmp/opencode/openspec-2.4.1 /tmp/opencode/i3-fuzz-replay.json` then `cmp` with `test/fixtures/i3-validator-fuzz.json` → byte-identical (`7d6aa9ac…`).
- Review evidence: `cargo run --locked -- lessons check … --json` reports six findings in the post-boundary zone (`LL-036`–`LL-038`); the GitHub refs API resolves `3d3c42e5…` to `v7.0.1`; `python3 skills/software-factory/scripts/run_events.py summary --project . --run-id engine-i18-network-telemetry` fails on a preserved attempt-sequence regression; `docs/reviews.md` lacks the recent runs.
- Hosted CI observed with `gh run list`: both workflows completed successfully on `c1fcb49` and on the receipt commit `ebd1685`.

## Final verification (corrected snapshot)

- `bash scripts/verify.sh` → exit 0: `1014 Markdown files, 2785 local links/anchors, 27 version checks, 0 issues`; `67 in-scope files`; `20 evaluation cases`; root Python `277 tests OK (14 skipped)`, penta-pro `14 OK`, ui-design-web `26 OK`, pr-quiz `15 OK` (332 total); quiz workflow `27 pass`, OpenCode plugin `4 pass`.
- Cargo: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity` (10 passed) → exit 0.
- Lessons: `cargo run --locked -- lessons check … --json` → 52 entries, 99 findings all on frozen `LL-001`–`LL-027`, zero post-boundary findings; `git diff` removes no existing lesson line.
- Inventory: `check_script_inventory.py` → 67 classified; both manifest strings grepped; the inventory no longer contains "Indirectly covered".
- Pins: `grep 'actions/checkout@'` → `v7.0.1` in all four occurrences.
- Installed collection: `diff -rq -x __pycache__` empty for `skills`/`.agents/skills` and `plugin`/`.agents/plugin`; `check_agent_profiles.py --project .` → 18 current profiles.

## Limits

- The I18 event history cannot be repaired without fabricating an unobserved event; it remains a documented historical artifact gap.
- Manual oracle replays depend on a locally built pinned checkout and are not part of CI.
- No native Windows/macOS runtime or host/model behavior is claimed.
