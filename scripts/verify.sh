#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

export PYTHONDONTWRITEBYTECODE=1

python3 scripts/package_plugin.py --check
python3 scripts/validate_collection.py
python3 scripts/check_script_inventory.py
python3 scripts/run_skill_evals.py --check-cases
python3 evals/check_factory_journey.py

python3 -m unittest discover -s scripts/tests
python3 -m unittest discover -s skills/penta-pro/scripts/tests
python3 -m unittest discover -s skills/ui-design-web/scripts/tests
python3 -m unittest discover -s skills/pr-quiz/scripts/tests

node skills/pr-quiz/scripts/tests/workflow.cjs
node --test scripts/tests/test_opencode_plugin.mjs

git diff HEAD --check
