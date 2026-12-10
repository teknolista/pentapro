# PRODUCTION — operation of the reconciliation

## Advisory CLI

```sh
python3 scripts/engine/advisory_review.py --help
DB_DIR=/tmp/opencode/advisory-db
if [ ! -d "$DB_DIR/.git" ]; then git clone --depth 1 https://github.com/rustsec/advisory-db.git "$DB_DIR"; fi
git -C "$DB_DIR" checkout --detach b6bd079d7ce4e1ea314929f0f34728f9a4bef488
test "$(git -C "$DB_DIR" rev-parse HEAD)" = b6bd079d7ce4e1ea314929f0f34728f9a4bef488
python3 scripts/engine/advisory_review.py --lock Cargo.lock --db "$DB_DIR" \
  --db-commit b6bd079d7ce4e1ea314929f0f34728f9a4bef488 \
  --output docs/agents/runs/engine-i10-reconciliation/advisory-recheck.json
```

Exit 0 means no applicable finding, 1 means a finding must be fixed or dispositioned, 2 means the input failed closed. The command removes a stale output only after parsing. A review at a newer database revision is a separate observation.

## Independent recheck

Dispatch the verifier and reviewer after the code, skill and documentation are stable. Each report must name the actual `git rev-parse HEAD` and the `run_state.py scope` `source` hash, list reviewed paths and return findings in one batch. Any source or skill change after a report invalidates the affected gate; rerun checks and obtain a report naming the new snapshot, or record the finding as unresolved. Non-blocking observations are recorded, not escalated into a third editorial round.

## Collection refresh

After changing `skills/pentapro-engine`:

```sh
rm -rf .agents/skills/pentapro-engine
cp -R skills/pentapro-engine .agents/skills/pentapro-engine
diff -r --exclude='__pycache__' skills .agents/skills
python3 skills/setup-pentapro/scripts/check_agent_profiles.py --project .
python3 scripts/package_plugin.py --check
```

Refresh the other installed skill copies only if their source changed. The six factory role profiles are unchanged unless their templates changed.

## Record correction

Do not edit the frozen `docs/agents/runs/engine-release-readiness/run.json`. Add or update `docs/agents/runs/engine-release-readiness/ERRATA.md` with the stale pointer/next-action facts and link the reconciliation run. Archived I10 prose receives dated notes only.

## Acceptance, archival and final validation

Present the result for the developer's acceptance decision first. Then archive as `2026-12-10_engine-i10-reconciliation`, re-point the I10 archived-change/ERRATA links to the archived path (root/process docs already use the stable run record), and run `scripts/validate_collection.py` and `scripts/verify.sh` again. Do not claim "accepted/archived" until the move and reports exist.

## Publication

After acceptance, archival and post-archive validation, commit and push with the factory shipper and publish the receipt closeout under the same authority. The shipper records the shipped commit and proves the `source` hash is unchanged (or records the exact link/record-only delta). No tag, release, deployment or force push.

## Limits

The advisory review covers one pinned database revision. A malformed or missing lockfile may surface as a Python traceback rather than the database exit-2 path; treat that as a tool limitation, not a security pass. The summary helper still cannot authenticate events or prove a remote. Collection validation proves packaging and links, not host/model selection.
