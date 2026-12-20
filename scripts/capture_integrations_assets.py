#!/usr/bin/env python3
"""Capture the pinned OpenSpec 2.4.1 integration assets.

Reads the pinned, built checkout (``--oracle``) and writes the deterministic
asset tree used by the Rust integrations module, plus a SHA-256 manifest.
Run from the repository root; assets are generated, never hand-edited.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

PINNED_COMMIT = "288182470c89874d098609396b98ce129ff4d4ab"
NODE_CAPTURE = r"""
import os from 'node:os';
import { AI_TOOLS, SKILL_LINKED_TOOL_IDS, installerAgent, OPENSPEC_SKILL_NAMES, RETIRED_TOOLS, TOOL_ID_ALIASES } from 'ORACLE/dist/core/config.js';
import { CommandAdapterRegistry, generateCommands } from 'ORACLE/dist/core/command-generation/index.js';
import { getCommandContents, getSkillTemplates } from 'ORACLE/dist/core/shared/skill-generation.js';
import { generateCopilotAgentFile, generateCopilotSetupSteps } from 'ORACLE/dist/core/github-copilot/cloud-agent.js';
import { serializeConfig } from 'ORACLE/dist/core/config-prompts.js';
import { ALL_WORKFLOWS } from 'ORACLE/dist/core/profiles.js';

const home = os.homedir();
const tools = AI_TOOLS.map((tool) => {
  const agent = installerAgent(tool.value);
  return {
    value: tool.value,
    name: tool.name,
    successLabel: tool.successLabel,
    skillsDir: tool.skillsDir,
    legacySkillsDirs: tool.legacySkillsDirs ?? [],
    globalSkillsDir: tool.globalSkillsDir,
    detectionPaths: tool.detectionPaths ?? [],
    searchAliases: tool.searchAliases ?? [],
    setupNote: tool.setupNote,
    requiresIdeRestart: Boolean(tool.requiresIdeRestart),
    installerId: agent.id,
    installerGlobalSkillsDirRelative: agent.globalSkillsDir && agent.globalSkillsDir.startsWith(home + '/') ? agent.globalSkillsDir.slice(home.length + 1) : null,
    universal: Boolean(agent.universal),
    projectSkillsDir: agent.projectSkillsDir,
    linked: SKILL_LINKED_TOOL_IDS.has(tool.value),
  };
});

const adapters = CommandAdapterRegistry.getAll().map((adapter) => ({
  toolId: adapter.toolId,
  invocationPrefix: adapter.invocationPrefix ?? '/',
  commands: Object.fromEntries(
    [...new Set([...ALL_WORKFLOWS])].map((id) => [id, adapter.getFilePath(id)])
  ),
}));

const commandContents = getCommandContents();
const currentCommands = {};
for (const adapter of CommandAdapterRegistry.getAll()) {
  const generated = {};
  for (const command of generateCommands(commandContents, adapter)) {
    generated[command.path] = command.fileContent;
  }
  currentCommands[adapter.toolId] = generated;
}

const skillTemplates = getSkillTemplates().map(({ dirName, workflowId }) => ({ dirName, workflowId }));

console.log(JSON.stringify({
  commit: 'PINNED',
  skillNames: OPENSPEC_SKILL_NAMES,
  retired: RETIRED_TOOLS,
  aliases: TOOL_ID_ALIASES,
  tools,
  adapters,
  currentCommands,
  skillTemplates,
  configTemplate: serializeConfig({ schema: 'spec-driven' }),
  copilot: {
    setupSteps: generateCopilotSetupSteps(),
    agent: generateCopilotAgentFile(),
  },
}, null, 0));
"""


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def tree_hash(root: Path) -> str:
    """Measure every relative path and regular file; reject ambiguous links."""
    digest = hashlib.sha256()
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink in oracle build: {path}")
        if path.is_file():
            digest.update(str(path.relative_to(root)).encode("utf-8"))
            digest.update(b"\0")
            digest.update(bytes.fromhex(sha256(path)))
        elif not path.is_dir():
            raise ValueError(f"non-regular oracle build path: {path}")
    return digest.hexdigest()


def oracle_commit(oracle: Path) -> str | None:
    result = subprocess.run(
        ["git", "-C", str(oracle), "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        detail = result.stderr.strip() or "git rev-parse HEAD failed"
        print(f"cannot identify oracle commit under {oracle}: {detail}", file=sys.stderr)
        return None
    return result.stdout.strip()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--oracle", type=Path, default=Path("/tmp/opencode/openspec-oracle"))
    parser.add_argument("--out", type=Path, default=Path("src/compat/integrations/assets"))
    parser.add_argument(
        "--record",
        type=Path,
        default=None,
        help="write the recorded build identity (version, commit, dist tree hash)",
    )
    args = parser.parse_args()

    oracle = args.oracle.resolve()
    out = args.out.resolve()
    if not (oracle / "dist/core/config.js").exists():
        print(f"oracle build missing under {oracle}", file=sys.stderr)
        return 2

    commit = oracle_commit(oracle)
    if commit is None:
        return 2
    if commit != PINNED_COMMIT:
        print(f"oracle commit {commit} is not {PINNED_COMMIT}", file=sys.stderr)
        return 2

    script = NODE_CAPTURE.replace("PINNED", PINNED_COMMIT).replace("ORACLE", str(oracle))
    try:
        completed = subprocess.run(
            ["node", "--input-type=module", "-e", script],
            cwd=oracle,
            check=True,
            capture_output=True,
            text=True,
        )
    except subprocess.CalledProcessError as error:
        detail = (error.stderr or error.stdout or str(error)).strip()
        print(f"oracle capture failed: {detail}", file=sys.stderr)
        return 2
    try:
        captured = json.loads(completed.stdout)
    except json.JSONDecodeError as error:
        print(f"oracle capture returned invalid JSON: {error}", file=sys.stderr)
        return 2

    try:
        out.parent.mkdir(parents=True, exist_ok=True)
        staging = Path(tempfile.mkdtemp(prefix=f".{out.name}.capture-", dir=out.parent))
    except OSError as error:
        print(f"capture staging failed: {error}", file=sys.stderr)
        return 2
    try:
        try:
            staged = staging / "assets"
            staged.mkdir()

            def write_text(rel: str, text: str) -> None:
                target = staged / rel
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text, encoding="utf-8", newline="\n")

            catalog = {
                "commit": PINNED_COMMIT,
                "count": len(captured["tools"]),
                "aliases": captured["aliases"],
                "retired": captured["retired"],
                "skillNames": captured["skillNames"],
                "skillTemplates": captured["skillTemplates"],
                "tools": captured["tools"],
            }
            write_text("tool-catalog.json", json.dumps(catalog, indent=2) + "\n")
            write_text("adapters.json", json.dumps(captured["adapters"], indent=2) + "\n")
            write_text("current-commands.json", json.dumps(captured["currentCommands"], indent=2) + "\n")
            write_text("config-template.yaml", captured["configTemplate"])
            write_text("global-default.json", '{"featureFlags":{},"profile":"core"}\n')
            write_text("copilot/setup-steps.yml", captured["copilot"]["setupSteps"])
            write_text("copilot/openspec.agent.md", captured["copilot"]["agent"])

            # Skills: the published text in the checkout's skills/ directory (after
            # stripVolatileFrontmatter), not the TypeScript template source.
            for skill_dir in sorted((oracle / "skills").iterdir()):
                if not skill_dir.is_dir():
                    continue
                for root, _dirs, files in os.walk(skill_dir):
                    for name in sorted(files):
                        source = Path(root) / name
                        rel = source.relative_to(oracle / "skills")
                        target = staged / "skills" / rel
                        target.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copyfile(source, target)

            # Built-in spec-driven schema and templates.
            schema_dir = oracle / "schemas"
            for root, _dirs, files in os.walk(schema_dir):
                for name in sorted(files):
                    source = Path(root) / name
                    rel = source.relative_to(schema_dir)
                    target = staged / "schemas" / rel
                    target.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(source, target)

            # Released generated fingerprints and paths, extracted from the pinned TS.
            fp_source = (oracle / "src/core/shared/released-generated-fingerprints.ts").read_text(encoding="utf-8")
            for export_name, filename in (
                ("RELEASED_GENERATED_FINGERPRINTS", "released-fingerprints.txt"),
                ("RELEASED_GENERATED_PATHS", "released-paths.txt"),
            ):
                start = fp_source.index(f"export const {export_name}")
                body = fp_source[fp_source.index("[", start) + 1 : fp_source.index("];", start)]
                entries = [line.strip().strip(",").strip("'").strip('"') for line in body.splitlines() if line.strip()]
                entries = [entry for entry in entries if entry and not entry.startswith("//")]
                write_text(filename, "\n".join(entries) + "\n")

            manifest = {}
            for path in sorted(staged.rglob("*")):
                if path.is_file():
                    manifest[path.relative_to(staged).as_posix()] = sha256(path)
            write_text("manifest.json", json.dumps(manifest, indent=2, sort_keys=True) + "\n")
            record_value = None
            if args.record is not None:
                package = json.loads((oracle / "package.json").read_text(encoding="utf-8"))
                try:
                    node_version = subprocess.run(
                        ["node", "--version"], check=True, capture_output=True, text=True
                    ).stdout.strip()
                except subprocess.CalledProcessError as error:
                    print(f"node --version failed: {error}", file=sys.stderr)
                    return 2
                record_value = {
                    "schema_version": 1,
                    "package": package.get("name"),
                    "version": package.get("version"),
                    "commit": commit,
                    "dist_tree_sha256": tree_hash(oracle / "dist"),
                    "node_version": node_version,
                    "manifest_sha256": sha256(staged / "manifest.json"),
                }

        except Exception as error:
            print(f"capture staging failed: {error}", file=sys.stderr)
            return 2

        backup = None
        try:
            if out.exists():
                backup = staging / "previous"
                out.rename(backup)
            staged.rename(out)
            if args.record is not None:
                args.record.parent.mkdir(parents=True, exist_ok=True)
                args.record.write_text(
                    json.dumps(record_value, indent=2) + "\n", encoding="utf-8"
                )
        except OSError as error:
            if out.exists() and not staged.exists():
                shutil.rmtree(out, ignore_errors=True)
            if backup is not None and backup.exists():
                backup.rename(out)
            print(f"failed to publish capture output: {error}", file=sys.stderr)
            return 2

        if args.record is not None:
            print(f"recorded build identity in {args.record}")

        print(f"captured {len(manifest)} assets from {oracle} into {out}")
        return 0
    finally:
        shutil.rmtree(staging, ignore_errors=True)


if __name__ == "__main__":
    raise SystemExit(main())
