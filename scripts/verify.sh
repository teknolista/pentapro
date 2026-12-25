#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

export PYTHONDONTWRITEBYTECODE=1

# CI additionally asserts a clean checkout has no untracked .agents/skills install
# (`test ! -e .agents/skills`), which does not hold in a developer checkout.
# Present ignored mirrors must match canonical source; CI checkouts have no .agents.
python3 scripts/package_plugin.py --check
python3 scripts/validate_collection.py
python3 scripts/check_script_inventory.py
python3 scripts/run_skill_evals.py --check-cases
python3 evals/check_factory_journey.py
PRO5_BIN=; for candidate in target/debug/pro5 "$(command -v pro5 || true)"; do if [ -n "$candidate" ] && [ -x "$candidate" ] && "$candidate" host check --help >/dev/null 2>&1; then PRO5_BIN="$candidate"; break; fi; done; if [ -n "$PRO5_BIN" ]; then "$PRO5_BIN" host check --project . --templates skills/setup-pentapro/assets/agents --json >/dev/null; else echo "Pro5 host check unavailable or incompatible (skipped)" >&2; fi
if [ -e .agents/skills ]; then diff -rq -x __pycache__ skills .agents/skills; fi
if [ -e .agents/plugin ]; then diff -rq -x __pycache__ plugin .agents/plugin; fi

python3 -m unittest discover -s scripts/tests

node skills/pr-quiz/scripts/tests/workflow.cjs
node --test scripts/tests/test_opencode_plugin.mjs

git diff HEAD --check
git ls-files --others --exclude-standard -z | xargs -0 -r sh -c 'for f do out=$(git diff --no-index --check -- /dev/null "$f" 2>&1); rc=$?; if [ "$rc" -gt 1 ]; then printf "%s\n" "$out" >&2; exit 1; fi; done' sh
