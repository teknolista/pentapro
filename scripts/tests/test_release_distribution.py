import copy
import json
import pathlib
import re
import tempfile
import tomllib
import unittest

import yaml

ROOT = pathlib.Path(__file__).resolve().parents[2]
README = ROOT / "README.md"
WORKFLOW = ROOT / ".github" / "workflows" / "release.yml"
ENGINE_WORKFLOW = ROOT / ".github" / "workflows" / "engine.yml"
ENGINE_README = ROOT / "scripts" / "engine" / "README.md"
MANIFEST = ROOT / "scripts" / "script-inventory-manifest.json"
INVENTORY_DOC = ROOT / "docs" / "reference" / "factory-script-inventory.md"
INSTALLER = ROOT / "scripts" / "install" / "install.sh"

RAW_PREFIX = "https://raw.githubusercontent.com/teknolista/pentapro/main/"
CHECKOUT_ACTION = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
ENGINE_STEP_ORDER = [
    "Select Rust toolchain",
    "Check formatting",
    "Check lints",
    "Test CLI",
    "Strict parity gate",
    "Build previous artifact for upgrade smoke",
    "Build release artifact",
    "Install, upgrade, remove, rollback smoke",
]
SCOPE_STEP_ORDER = [
    "Select Rust toolchain",
    "Build Pro5 for receipt validation",
    "Classify change scope",
    "Validate receipt-only closeout",
]
EXPECTED_CLASSIFIER_ACTIVE_LINES = [
    'if [ "$EVENT_NAME" = "push" ] && [[ "$BASE_REVISION" =~ ^[0-9a-f]{40}$ ]] && git cat-file -e "$BASE_REVISION^{commit}" 2>/dev/null; then',
    'target/debug/pro5 delivery receipt --base "$BASE_REVISION" --head HEAD --github-output >> "$GITHUB_OUTPUT"',
    "else",
    'echo "receipts_only=false" >> "$GITHUB_OUTPUT"',
    "fi",
]


def active_workflow_lines(text):
    lines = []
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        lines.append(line)
    return lines


def assert_engine_workflow_contract(workflow):
    triggers = workflow.get("on", workflow.get(True))
    if set(triggers) != {"pull_request", "push", "workflow_dispatch"}:
        raise AssertionError(f"engine workflow triggers differ: {sorted(triggers)}")
    if triggers["push"] != {"branches": ["main"]}:
        raise AssertionError(f"engine push trigger differs: {triggers['push']!r}")
    if workflow.get("permissions") != {"contents": "read"}:
        raise AssertionError(f"engine workflow permissions differ: {workflow.get('permissions')!r}")
    expected_concurrency = {
        "group": "${{ github.workflow }}-${{ github.ref }}",
        "cancel-in-progress": False,
    }
    if workflow.get("concurrency") != expected_concurrency:
        raise AssertionError(f"engine workflow concurrency differs: {workflow.get('concurrency')!r}")
    jobs = workflow["jobs"]
    if list(jobs) != ["scope", "rust", "macos", "windows"]:
        raise AssertionError(f"engine jobs differ: {list(jobs)}")
    scope = jobs["scope"]
    if scope.get("runs-on") != "ubuntu-24.04":
        raise AssertionError(f"scope: unexpected runner {scope.get('runs-on')!r}")
    if scope.get("timeout-minutes") != 10:
        raise AssertionError(f"scope: unexpected timeout {scope.get('timeout-minutes')!r}")
    if "if" in scope:
        raise AssertionError("scope: must not declare a job-level event filter")
    if scope.get("outputs") != {"receipts_only": "${{ steps.scope.outputs.receipts_only }}"}:
        raise AssertionError(f"scope: outputs differ: {scope.get('outputs')!r}")
    scope_env = scope.get("env", {})
    if scope_env.get("BASE_REVISION") != "${{ github.event.pull_request.base.sha || github.event.before }}":
        raise AssertionError(f"scope: BASE_REVISION env differs: {scope_env.get('BASE_REVISION')!r}")
    if scope_env.get("EVENT_NAME") != "${{ github.event_name }}":
        raise AssertionError(f"scope: EVENT_NAME env differs: {scope_env.get('EVENT_NAME')!r}")
    scope_steps = scope["steps"]
    if not scope_steps or scope_steps[0].get("uses") != CHECKOUT_ACTION:
        raise AssertionError("scope: first step must be the pinned checkout action")
    if len(scope_steps) != len(SCOPE_STEP_ORDER) + 1:
        raise AssertionError(f"scope: unexpected step count {len(scope_steps)}")
    scope_checkout = scope_steps[0].get("with", {})
    if scope_checkout.get("fetch-depth") != 0:
        raise AssertionError(f"scope: checkout must set fetch-depth: 0")
    if scope_checkout.get("persist-credentials") is not False:
        raise AssertionError("scope: checkout must set persist-credentials: false")
    scope_uses = [step["uses"] for step in scope_steps if "uses" in step]
    if scope_uses != [CHECKOUT_ACTION]:
        raise AssertionError(f"scope: unexpected action pins {scope_uses}")
    scope_names = [step.get("name", "") for step in scope_steps[1:]]
    if scope_names != SCOPE_STEP_ORDER:
        raise AssertionError(f"scope: step names/order differ: {scope_names}")
    toolchain = next(step for step in scope_steps if step.get("name") == "Select Rust toolchain")
    toolchain_lines = active_workflow_lines(toolchain.get("run", ""))
    if "rustup toolchain install 1.100.0 --profile minimal" not in toolchain_lines:
        raise AssertionError("scope: missing minimal Rust 1.100.0 install")
    if "rustup default 1.100.0" not in toolchain_lines:
        raise AssertionError("scope: missing Rust 1.100.0 default selection")
    build = next(step for step in scope_steps if step.get("name") == "Build Pro5 for receipt validation")
    if "cargo build --locked --bin pro5" not in active_workflow_lines(build.get("run", "")):
        raise AssertionError("scope: missing Pro5 debug build for receipt validation")
    classify = next(step for step in scope_steps if step.get("name") == "Classify change scope")
    if classify.get("id") != "scope":
        raise AssertionError("scope: classifier step id must be 'scope'")
    classifier_active = active_workflow_lines(classify.get("run", ""))
    if classifier_active != EXPECTED_CLASSIFIER_ACTIVE_LINES:
        raise AssertionError(
            "scope: classifier active lines differ: "
            f"{classifier_active!r} != {EXPECTED_CLASSIFIER_ACTIVE_LINES!r}"
        )
    validate = next(step for step in scope_steps if step.get("name") == "Validate receipt-only closeout")
    if validate.get("if") != "steps.scope.outputs.receipts_only == 'true'":
        raise AssertionError(f"scope: unexpected validate condition {validate.get('if')!r}")
    if (
        'target/debug/pro5 delivery receipt --base "$BASE_REVISION" --head HEAD --validate'
        not in active_workflow_lines(validate.get("run", ""))
    ):
        raise AssertionError("scope: missing receipt validation command")
    expected_runners = {"rust": "ubuntu-24.04", "macos": "macos-latest", "windows": "windows-2022"}
    for name in ("rust", "macos", "windows"):
        job = jobs[name]
        if job.get("runs-on") != expected_runners[name]:
            raise AssertionError(f"{name}: unexpected runner {job.get('runs-on')!r}")
        if job.get("needs") != "scope":
            raise AssertionError(f"{name}: must depend on scope")
        if job.get("if") != "needs.scope.outputs.receipts_only != 'true'":
            raise AssertionError(f"{name}: must run only when not receipt-only")
        steps = job["steps"]
        names = [step.get("name", "") for step in steps]
        positions = []
        for required in ENGINE_STEP_ORDER:
            matches = [index for index, step_name in enumerate(names) if step_name == required]
            if len(matches) != 1:
                raise AssertionError(f"{name}: expected one {required!r} step, got {matches}")
            positions.append(matches[0])
        if positions != sorted(positions):
            raise AssertionError(f"{name}: required workflow steps out of order")
        uses = [step["uses"] for step in steps if "uses" in step]
        if uses != [CHECKOUT_ACTION]:
            raise AssertionError(f"{name}: unexpected action pins {uses}")
        checkout = next(step for step in steps if step.get("uses") == CHECKOUT_ACTION)
        if checkout.get("with", {}).get("persist-credentials") is not False:
            raise AssertionError(f"{name}: checkout must set persist-credentials: false")
        active = []
        for step in steps:
            active.extend(active_workflow_lines(step.get("run", "")))
        for command in (
            "cargo fmt --all --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "cargo build --release --locked",
        ):
            if command not in active:
                raise AssertionError(f"{name}: missing active command {command!r}")
        combined = "\n".join(active)
        if 'version = "1\\.1\\.2"' not in combined:
            raise AssertionError(f"{name}: missing 1.1.2 predecessor rewrite pattern")
        if 'pro5 1.1.2' not in combined:
            raise AssertionError(f"{name}: missing pro5 1.1.2 version assertion")
        if name != "windows" and "rm -f Cargo.toml.bak" not in active:
            raise AssertionError(f"{name}: missing Cargo.toml.bak cleanup after restore")
        if name == "windows":
            if "cargo test --locked --test parity" not in active:
                raise AssertionError("windows: missing active parity command")
            if '$env:PENTAPRO_PARITY_STRICT = "1"' not in active:
                raise AssertionError("windows: missing strict parity environment")
            if "PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity" in active:
                raise AssertionError("windows: unexpected POSIX strict parity command")
        elif "PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity" not in active:
            raise AssertionError(f"{name}: missing strict parity command")
        if name == "rust" and "test ! -e .agents/skills" not in active:
            raise AssertionError("rust: missing clean-checkout independence assertion")


class ReleaseDistributionTests(unittest.TestCase):
    def readme_section(self):
        text = README.read_text(encoding="utf-8")
        heading = "### Install Pro5 on Linux"
        self.assertIn(heading, text, "README must contain the Linux installer heading")
        start = text.index(heading)
        next_heading = re.search(r"\n###? ", text[start + len(heading):])
        end = start + len(heading) + next_heading.start() if next_heading else len(text)
        return text, text[start:end]

    def test_readme_documents_linux_installer_and_limits(self):
        text, section = self.readme_section()
        command = f"curl -fsSL {RAW_PREFIX}scripts/install/install.sh | sh"
        self.assertIn(command, section)
        warning = section.index("> [!WARNING]")
        command_index = section.index(command)
        self.assertLess(warning, command_index, "channel warning must precede the install command")
        warning_text = section[warning:command_index]
        self.assertIn("Pro5 **1.1.0**", warning_text)
        self.assertNotIn("Pro5 **1.0.0**", warning_text)
        self.assertTrue(INSTALLER.is_file(), "README raw URL must map to scripts/install/install.sh")
        self.assertIn("[Install Pro5 on Linux](#install-pro5-on-linux)", text)
        heading_index = text.index("### Install Pro5 on Linux")
        for source_command in (
            "cargo build --locked",
            "cargo test --locked",
            "cargo run --locked -- --help",
            "cargo install --path . --locked",
        ):
            self.assertIn(source_command, text[:heading_index], source_command)
        self.assertIn("source build commands above", section)
        for token in (
            "PRO5_VERSION",
            "PRO5_INSTALL_DIR",
            "PRO5_DOWNLOAD_URL",
            "PRO5_RELEASES_URL",
            "$HOME/.local/bin",
            "Linux x86_64",
            "glibc",
            "v1.1.0",
            "v1.0.0-test.1",
            "pre-release",
            "integrity",
            "mutable",
            "signature",
            "cargo install --path . --locked",
            "pro5 --version",
            "openspec --version",
        ):
            self.assertIn(token, section, token)
        self.assertRegex(section, r"(?:PRO5_[A-Z_]+=[^\s|]+\s+)+sh\b")
        self.assertIn("PRO5_VERSION=v1.1.0", section)
        self.assertNotRegex(section, r"PRO5_VERSION=\S+\s+curl\b")
        self.assertNotRegex(section, r"(?i)installers?\s+(?:for|on)\s+(?:macos|windows|linux arm64)")
        self.assertNotRegex(section, r"(?i)\b(?:generally available|GA release)\b")
        self.assertNotIn("installs Pro5 1.0.0", section)
        self.assertIn("2.4.1", section)

    def test_engine_readme_and_inventory_document_new_tooling(self):
        engine = ENGINE_README.read_text(encoding="utf-8")
        self.assertIn("package_release.py", engine)
        self.assertIn("--check-tag", engine)
        self.assertIn("verbatim", engine.lower())
        cargo_version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
        self.assertIn(f"package_release.py --check-tag v{cargo_version}", engine)
        self.assertIn("800 artifacts", engine)
        self.assertNotIn("1,000 artifacts", engine)
        self.assertIn("pro5-linux-x64.tar.gz", engine)
        manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
        for path in (
            "scripts/install/install.sh",
            "scripts/engine/package_release.py",
            "scripts/tests/test_install_sh.py",
            "scripts/tests/test_package_release.py",
            "scripts/tests/test_release_distribution.py",
        ):
            self.assertIn(path, manifest)
        doc = INVENTORY_DOC.read_text(encoding="utf-8")
        for path in (
            "scripts/install/install.sh",
            "scripts/engine/package_release.py",
            "scripts/tests/test_install_sh.py",
            "scripts/tests/test_package_release.py",
            "scripts/tests/test_release_distribution.py",
        ):
            self.assertIn(path, doc)
        self.assertIn("feed-probe/checksum/archive-member/version failure cases", doc)
        self.assertNotIn("upload failure", doc)
        self.assertNotIn("idempotent upgrades", doc)

    def test_workflow_static_structure_and_order(self):
        self.assertTrue(WORKFLOW.is_file(), "release workflow missing")
        workflow = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
        trigger = workflow.get("on", workflow.get(True))
        self.assertEqual(set(trigger.keys()), {"push"})
        self.assertEqual(set(trigger["push"].keys()), {"tags"})
        self.assertIn("v*", trigger["push"]["tags"])
        self.assertEqual(workflow.get("permissions"), {"contents": "read"})
        jobs = workflow["jobs"]
        self.assertEqual(list(jobs.keys()), ["linux-x64"])
        job = jobs["linux-x64"]
        self.assertEqual(job["runs-on"], "ubuntu-24.04")
        self.assertEqual(job.get("permissions"), {"contents": "write"})
        steps = job["steps"]
        combined = "\n".join(step.get("run", "") for step in steps)
        uses = [step["uses"] for step in steps if "uses" in step]
        self.assertTrue(uses)
        for use in uses:
            self.assertRegex(use, r"@[0-9a-f]{40}$")
        self.assertIn("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", uses)
        checkout = next(step for step in steps if step.get("uses", "").startswith("actions/checkout@"))
        self.assertEqual(checkout.get("with", {}).get("persist-credentials"), False)
        required = [
            "rustup toolchain install 1.100.0",
            "rustup target add x86_64-pc-windows-msvc",
            "package_release.py --check-tag",
            "cargo fmt --all --check",
            "cargo clippy --locked --all-targets -- -D warnings",
            "cargo test --locked",
            "PENTAPRO_PARITY_STRICT=1 cargo test --locked --test parity",
            "cargo check --locked --tests --target x86_64-pc-windows-msvc",
            "cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings",
            "cargo build --release --locked",
            "release_manifest.py",
            "package_release.py",
            "--asset pro5-linux-x64.tar.gz",
            "PRO5_DOWNLOAD_URL=http://127.0.0.1",
            "scripts/install/install.sh",
            "gh release view",
            "gh release create",
            "--draft",
            "--verify-tag",
            "gh release upload",
            "--clobber",
            "SHA256SUMS",
            "gh release edit",
            "--draft=false",
            "--prerelease",
        ]
        for token in required:
            self.assertIn(token, combined, token)
        self.assertNotIn("git tag", combined)
        self.assertNotIn("workflow_dispatch", WORKFLOW.read_text(encoding="utf-8"))
        names = [step.get("name", "") for step in steps]
        order_tokens = [
            "Select Rust toolchain",
            "Build release artifact",
            "Generate release metadata",
            "Package Linux x64 release assets",
            "Smoke-test installer",
            "Publish GitHub release",
        ]
        indices = []
        for token in order_tokens:
            matches = [i for i, name in enumerate(names) if token in name]
            self.assertTrue(matches, token)
            indices.append(matches[0])
        self.assertEqual(indices, sorted(indices))

        publish = next(step.get("run", "") for step in steps if "Publish GitHub release" in step.get("name", ""))
        self.assertIn("isDraft", publish)
        self.assertRegex(publish, r"already published")
        self.assertLess(publish.index("gh release create") if "gh release create" in publish else 0, publish.index("gh release upload"))
        first_upload = publish.index("gh release upload")
        sums_upload = publish.index("SHA256SUMS", first_upload + 1)
        self.assertLess(first_upload, sums_upload)
        self.assertIn("while IFS= read -r file", publish)
        self.assertIn("continue", publish)
        self.assertIn("gh release view", publish[publish.index("verify", 0) if "verify" in publish else 0:])
        self.assertIn('case "$tag"', publish)
        self.assertIn("--prerelease", publish)

    def test_readme_onboarding_and_distribution_notes(self):
        text = README.read_text(encoding="utf-8")
        quick = text[text.index("## Quick start"):text.index("## Choose a workflow")]
        self.assertIn("Rust 1.100.0", quick)
        self.assertIn("Node.js 22.20", quick)
        self.assertIn("cargo install --path . --locked", quick)
        self.assertIn("fresh host session", quick)
        locations = text[text.index("### Native skill locations"):text.index("### Required capabilities")]
        for row in ("| OpenCode |", "| Antigravity CLI |"):
            self.assertIn(row, locations)
        self.assertIn("Claude Code and Cursor have no native PentaPRO plugin export", text)
        self.assertIn("Copyright © 2026", text)
        self.assertNotIn("Copyleft © 2026", text)
        self.assertIn(".github/workflows/release.yml", text[text.index("## Repository structure"):])
        for token in (
            "Native specification commands (`init`, `new`, `list`, `show`, `validate`) and local deterministic runtime commands are local and noninteractive",
            "`pro5 receipt exec` (runs trusted caller-authorized argv with caller-owned effects)",
            "`pro5 quiz publish` (uses `gh`/GitHub when not in `--dry-run`)",
            "compatibility facade includes interactive prompts, editor launch (`config edit`) and network operations",
            "standard deterministic route",
            "rejects invalid IDs, symlinks/non-regular files, paths outside the runs root and stored/requested `run_id` mismatch",
            "present in the Git index (tracked/staged content, reading current working-tree bytes)",
            "refuses untracked non-ignored files under skill packages before creating output",
            "`cargo fetch --locked`",
        ):
            self.assertIn(token, text, token)
        plugin_doc = (ROOT / "docs" / "reference" / "plugin-distribution.md").read_text(encoding="utf-8")
        self.assertIn("Claude Code and Cursor have no native plugin export", plugin_doc)
        self.assertIn("refuses untracked non-ignored files under skill packages before creating output", plugin_doc)

    def test_engine_workflow_static_structure_and_order(self):
        self.assertTrue(ENGINE_WORKFLOW.is_file(), "engine workflow missing")
        original = yaml.safe_load(ENGINE_WORKFLOW.read_text(encoding="utf-8"))
        assert_engine_workflow_contract(original)

        def mutated():
            return copy.deepcopy(original)

        def scope_step(variant, name):
            return next(
                step for step in variant["jobs"]["scope"]["steps"]
                if step.get("name") == name
            )

        original_classify = next(
            step for step in original["jobs"]["scope"]["steps"]
            if step.get("name") == "Classify change scope"
        )
        self.assertEqual(
            active_workflow_lines(original_classify["run"]),
            EXPECTED_CLASSIFIER_ACTIVE_LINES,
        )
        comment_only = mutated()
        step = scope_step(comment_only, "Classify change scope")
        step["run"] = "# comments and blank lines are ignored\n\n" + step["run"]
        assert_engine_workflow_contract(comment_only)

        mutations = []
        for job_name in ("rust", "macos", "windows"):
            variant = mutated()
            variant["jobs"][job_name]["steps"] = [
                step for step in variant["jobs"][job_name]["steps"]
                if step.get("name") != "Test CLI"
            ]
            mutations.append((f"{job_name}: remove Test CLI", variant))

            variant = mutated()
            step = next(
                step for step in variant["jobs"][job_name]["steps"]
                if step.get("name") == "Check formatting"
            )
            step["run"] = "# cargo fmt --all --check"
            mutations.append((f"{job_name}: comment formatting command", variant))

        variant = mutated()
        variant.get("on", variant.get(True)).pop("workflow_dispatch", None)
        mutations.append(("remove workflow_dispatch trigger", variant))

        variant = mutated()
        step = next(
            step for step in variant["jobs"]["macos"]["steps"]
            if step.get("name") == "Strict parity gate"
        )
        step["run"] = "cargo test --locked --test parity"
        mutations.append(("remove macOS strict parity environment", variant))

        variant = mutated()
        checkout = next(
            step for step in variant["jobs"]["rust"]["steps"] if "uses" in step
        )
        checkout["with"]["persist-credentials"] = True
        mutations.append(("restore checkout credentials", variant))

        variant = mutated()
        checkout = next(
            step for step in variant["jobs"]["rust"]["steps"] if "uses" in step
        )
        checkout["uses"] = "actions/checkout@" + "a" * 40
        mutations.append(("change checkout action pin", variant))

        variant = mutated()
        variant["jobs"]["rust"]["steps"].reverse()
        mutations.append(("reverse Rust step order", variant))

        for job_name in ("rust", "macos", "windows"):
            variant = mutated()
            step = next(
                step for step in variant["jobs"][job_name]["steps"]
                if step.get("name") == "Build previous artifact for upgrade smoke"
            )
            step["run"] = step["run"].replace(r"1\.1\.2", r"1\.1\.0")
            mutations.append((f"{job_name}: rollback predecessor rewrite pattern", variant))

            variant = mutated()
            step = next(
                step for step in variant["jobs"][job_name]["steps"]
                if step.get("name") == "Install, upgrade, remove, rollback smoke"
            )
            step["run"] = step["run"].replace("pro5 1.1.2", "pro5 1.1.0")
            mutations.append((f"{job_name}: rollback expected version", variant))

        for job_name in ("rust", "macos"):
            variant = mutated()
            step = next(
                step for step in variant["jobs"][job_name]["steps"]
                if step.get("name") == "Build previous artifact for upgrade smoke"
            )
            step["run"] = step["run"].replace("rm -f Cargo.toml.bak", "true")
            mutations.append((f"{job_name}: leave Cargo.toml.bak", variant))

        variant = mutated()
        variant.pop("concurrency", None)
        mutations.append(("remove concurrency", variant))

        variant = mutated()
        variant["concurrency"]["cancel-in-progress"] = True
        mutations.append(("enable cancel-in-progress", variant))

        variant = mutated()
        variant["concurrency"]["group"] = "${{ github.workflow }}-${{ github.run_id }}"
        mutations.append(("change concurrency group", variant))

        variant = mutated()
        variant["jobs"].pop("scope", None)
        mutations.append(("remove scope job", variant))

        variant = mutated()
        variant["jobs"]["scope"].pop("outputs", None)
        mutations.append(("remove scope outputs", variant))

        variant = mutated()
        variant["jobs"]["scope"]["outputs"]["receipts_only"] = "false"
        mutations.append(("change scope output", variant))

        variant = mutated()
        variant["jobs"]["scope"]["env"].pop("EVENT_NAME", None)
        mutations.append(("remove scope EVENT_NAME", variant))

        variant = mutated()
        variant["jobs"]["scope"]["env"]["EVENT_NAME"] = "pull_request"
        mutations.append(("change scope EVENT_NAME", variant))

        variant = mutated()
        variant["jobs"]["scope"]["env"]["BASE_REVISION"] = "${{ github.event.before }}"
        mutations.append(("change scope BASE_REVISION", variant))

        variant = mutated()
        variant["jobs"]["scope"]["if"] = "github.event_name == 'push'"
        mutations.append(("add scope job-level event filter", variant))

        variant = mutated()
        variant["jobs"]["scope"]["timeout-minutes"] = 30
        mutations.append(("change scope timeout", variant))

        variant = mutated()
        variant["jobs"]["scope"].pop("timeout-minutes", None)
        mutations.append(("remove scope timeout", variant))

        variant = mutated()
        scope_checkout = variant["jobs"]["scope"]["steps"][0]
        scope_checkout["with"]["fetch-depth"] = 1
        mutations.append(("change scope fetch-depth", variant))

        variant = mutated()
        scope_checkout = variant["jobs"]["scope"]["steps"][0]
        scope_checkout["with"].pop("fetch-depth", None)
        mutations.append(("remove scope fetch-depth", variant))

        variant = mutated()
        scope_checkout = variant["jobs"]["scope"]["steps"][0]
        scope_checkout["with"]["persist-credentials"] = True
        mutations.append(("restore scope checkout credentials", variant))

        variant = mutated()
        scope_checkout = variant["jobs"]["scope"]["steps"][0]
        scope_checkout["uses"] = "actions/checkout@" + "b" * 40
        mutations.append(("change scope checkout pin", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace("--github-output", "")
        mutations.append(("remove classifier github-output", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(
            'echo "receipts_only=false" >> "$GITHUB_OUTPUT"', "true"
        )
        mutations.append(("remove classifier fallback", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(" ] && [[", " ] || [[")
        mutations.append(("invert classifier event/base conjunction", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(" ]] && git cat-file", " ]] || git cat-file")
        mutations.append(("invert classifier base/commit conjunction", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(" && ", " || ")
        mutations.append(("replace classifier conjunctions with disjunctions", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = (
            '# if [ "$EVENT_NAME" = "push" ] && [[ "$BASE_REVISION" =~ ^[0-9a-f]{40}$ ]] && git cat-file -e "$BASE_REVISION^{commit}" 2>/dev/null; then\n'
            'target/debug/pro5 delivery receipt --base "$BASE_REVISION" --head HEAD --github-output >> "$GITHUB_OUTPUT"\n'
            "# else\n"
            '#   echo "receipts_only=false" >> "$GITHUB_OUTPUT"\n'
            "# fi\n"
        )
        mutations.append(("comment out classifier guards and run unguarded", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] += (
            '\ntarget/debug/pro5 delivery receipt --base "$BASE_REVISION" --head HEAD --github-output >> "$GITHUB_OUTPUT"\n'
        )
        mutations.append(("add unguarded classifier invocation", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace('if [ "$EVENT_NAME" = "push" ] && ', "if ")
        mutations.append(("remove classifier event guard", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(
            '[ "$EVENT_NAME" = "push" ]', '[ "$EVENT_NAME" != "push" ]'
        )
        mutations.append(("invert classifier event guard", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(
            ' && [[ "$BASE_REVISION" =~ ^[0-9a-f]{40}$ ]]', ""
        )
        mutations.append(("remove classifier base-revision guard", variant))

        variant = mutated()
        step = scope_step(variant, "Classify change scope")
        step["run"] = step["run"].replace(
            ' && git cat-file -e "$BASE_REVISION^{commit}" 2>/dev/null', ""
        )
        mutations.append(("remove classifier commit guard", variant))

        variant = mutated()
        variant["jobs"]["scope"]["steps"] = [
            step for step in variant["jobs"]["scope"]["steps"]
            if step.get("name") != "Validate receipt-only closeout"
        ]
        mutations.append(("remove scope validate step", variant))

        variant = mutated()
        scope_step(variant, "Validate receipt-only closeout").pop("if", None)
        mutations.append(("remove scope validate condition", variant))

        variant = mutated()
        scope_step(variant, "Validate receipt-only closeout")["if"] = "always()"
        mutations.append(("change scope validate condition", variant))

        variant = mutated()
        step = scope_step(variant, "Validate receipt-only closeout")
        step["run"] = step["run"].replace(" --validate", "")
        mutations.append(("remove scope validate command flag", variant))

        variant = mutated()
        variant["jobs"]["scope"]["steps"].reverse()
        mutations.append(("reverse scope step order", variant))

        for job_name in ("rust", "macos", "windows"):
            variant = mutated()
            variant["jobs"][job_name].pop("needs", None)
            mutations.append((f"{job_name}: remove scope dependency", variant))

            variant = mutated()
            variant["jobs"][job_name]["needs"] = "rust"
            mutations.append((f"{job_name}: change scope dependency", variant))

            variant = mutated()
            variant["jobs"][job_name].pop("if", None)
            mutations.append((f"{job_name}: remove receipt-only skip condition", variant))

            variant = mutated()
            variant["jobs"][job_name]["if"] = "always()"
            mutations.append((f"{job_name}: change receipt-only skip condition", variant))

            variant = mutated()
            variant["jobs"][job_name]["if"] = "needs.scope.outputs.receipts_only == 'true'"
            mutations.append((f"{job_name}: invert receipt-only skip condition", variant))

        for label, variant in mutations:
            with self.assertRaises(AssertionError, msg=label):
                assert_engine_workflow_contract(variant)

    def test_workflow_smoke_uses_local_fixture_server(self):
        workflow = yaml.safe_load(WORKFLOW.read_text(encoding="utf-8"))
        steps = workflow["jobs"]["linux-x64"]["steps"]
        smoke = next(step["run"] for step in steps if "Smoke-test installer" in step.get("name", ""))
        self.assertIn("http.server", smoke)
        self.assertIn("PRO5_DOWNLOAD_URL=http://127.0.0.1", smoke)
        self.assertIn("sh scripts/install/install.sh", smoke)
        self.assertIn("--version", smoke)

    def test_every_rust_test_target_is_declared_and_present(self):
        cargo_text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        actual = sorted(path.relative_to(ROOT).as_posix() for path in (ROOT / "test").glob("*.rs"))
        data = tomllib.loads(cargo_text)
        declared = sorted(entry["path"] for entry in data.get("test", []))

        def mismatches(cargo, files):
            tests = tomllib.loads(cargo).get("test", [])
            declared_paths = sorted(entry["path"] for entry in tests)
            actual_paths = sorted(files)
            return (
                sorted(set(actual_paths) - set(declared_paths)),
                sorted(set(declared_paths) - set(actual_paths)),
            )

        self.assertEqual(mismatches(cargo_text, actual), ([], []))
        for path in declared:
            self.assertTrue((ROOT / path).is_file(), path)
        self.assertIn("[[test]]", cargo_text)
        with tempfile.TemporaryDirectory() as temp:
            root = pathlib.Path(temp)
            (root / "test").mkdir()
            (root / "test" / "declared.rs").write_text("")
            (root / "test" / "undeclared.rs").write_text("")
            cargo = '[[test]]\nname = "declared"\npath = "test/declared.rs"\n'
            self.assertEqual(
                mismatches(cargo, sorted(p.relative_to(root).as_posix() for p in (root / "test").glob("*.rs"))),
                (["test/undeclared.rs"], []),
            )
            missing = '[[test]]\nname = "declared"\npath = "test/declared.rs"\n[[test]]\nname = "gone"\npath = "test/gone.rs"\n'
            self.assertEqual(mismatches(missing, ["test/declared.rs"]), ([], ["test/gone.rs"]))


if __name__ == "__main__":
    unittest.main()
