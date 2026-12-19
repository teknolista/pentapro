"""Keep repository tests independent of untracked local skill installations."""
from pathlib import Path
import re
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[2]
SELF = Path(__file__).resolve().relative_to(ROOT).as_posix()

# Local installs such as .agents/skills are absent in a clean clone. Tests may
# create them inside disposable projects, but must not resolve repository
# helpers from them. These patterns cover the repository-root forms that broke
# the I6 CI run.
ROOT_AGENT_PATH = re.compile(
    r'(?P<prefix>CARGO_MANIFEST_DIR[\s\S]{0,160}?\.agents/'
    r'|(?<![\w.])ROOT[\s\S]{0,120}?[./]\.agents/'
    r'|Path\(__file__\)\.resolve\(\)\.parents\[[^\]]+\][\s\S]{0,80}?\.agents/)',
    re.MULTILINE,
)


def tracked_files():
    output = subprocess.check_output(['git', 'ls-files', '-z'], cwd=ROOT)
    return [path for path in output.decode().split('\0') if path]


def is_test_source(path):
    return path.endswith(('.py', '.rs', '.mjs', '.cjs', '.sh')) and (
        path.startswith('test/') or '/tests/' in path
    )


class CleanCheckoutPathTests(unittest.TestCase):
    def test_no_test_resolves_repository_helpers_from_untracked_agents_tree(self):
        findings = []
        for path in tracked_files():
            # This file defines the detection patterns; scanning them would
            # report its own literals instead of a real repository dependency.
            if path == SELF or not is_test_source(path):
                continue
            target = ROOT / path
            if not target.exists():
                continue  # Deleted tracked file pending the reviewed commit.
            text = target.read_text(encoding='utf-8', errors='replace')
            for match in ROOT_AGENT_PATH.finditer(text):
                line = text.count('\n', 0, match.start()) + 1
                findings.append(f'{path}:{line}: {match.group("prefix").strip()}')
        self.assertEqual(findings, [], 'Resolve tracked helpers from skills/ instead:\n' + '\n'.join(findings))

    def test_pattern_detects_historical_regression_and_ignores_temp_fixtures(self):
        historical = (
            'let helper = Path::new(env!("CARGO_MANIFEST_DIR"))\n'
            '    .join(".agents/skills/software-factory/scripts/example_helper.py");'
        )
        self.assertIsNotNone(ROOT_AGENT_PATH.search(historical))
        fixture = 'i4_write(project / ".agents/skills/openspec/SPEC.md", "fixture");'
        self.assertIsNone(ROOT_AGENT_PATH.search(fixture))


if __name__ == '__main__':
    unittest.main()
