#!/usr/bin/env python3
"""Compare a restricted Engine reader with a built, pinned OpenSpec CLI.

Usage: python3 test/differential.py ENGINE_BIN OPENSPEC_BIN NODE_BIN
All fixtures and environment state are temporary; no network is intended.
"""
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PINNED_SHA = "288182470c89874d098609396b98ce129ff4d4ab"


def file_hash(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def tree_hash(root):
    """Measure every relative path and regular file; reject ambiguous links."""
    digest = hashlib.sha256()
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"symlink in oracle build: {path}")
        if path.is_file():
            digest.update(str(path.relative_to(root)).encode("utf-8"))
            digest.update(b"\0")
            digest.update(bytes.fromhex(file_hash(path)))
        elif not path.is_dir():
            raise ValueError(f"non-regular oracle build path: {path}")
    return digest.hexdigest()


def preflight(argv, identity_env):
    if len(argv) != 4:
        raise ValueError("usage: differential.py ENGINE_BIN OPENSPEC_BIN NODE_BIN")
    engine_path, upstream_path, node_path = (Path(x).resolve(strict=True) for x in argv[1:])
    for path in (engine_path, upstream_path, node_path):
        if not path.is_file():
            raise ValueError(f"expected regular executable/file: {path}")
    # Resolve from the CLI itself, not the caller's cwd. Never fetch or rebuild.
    checkout = Path(subprocess.run(["git", "-C", str(upstream_path.parent), "rev-parse", "--show-toplevel"], check=True, capture_output=True, text=True, timeout=10, env=identity_env).stdout.strip()).resolve(strict=True)
    if upstream_path != checkout / "bin" / "openspec.js":
        raise ValueError("oracle must be the pinned checkout's bin/openspec.js")
    sha = subprocess.run(["git", "-C", str(checkout), "rev-parse", "HEAD"], check=True, capture_output=True, text=True, timeout=10, env=identity_env).stdout.strip()
    if sha != PINNED_SHA:
        raise ValueError(f"upstream SHA mismatch: {sha}")
    dirty = subprocess.run(["git", "-C", str(checkout), "status", "--porcelain=v1", "--untracked-files=all"], check=True, capture_output=True, text=True, timeout=20, env=identity_env).stdout
    if dirty:
        raise ValueError("upstream tracked or untracked source changes present")
    build = checkout / "dist"
    if build.is_symlink() or not build.is_dir() or not (build / "cli" / "index.js").is_file():
        raise ValueError("built oracle dist/cli/index.js is missing or unsafe")
    node_version = subprocess.run([str(node_path), "--version"], check=True, capture_output=True, text=True, timeout=10, env=identity_env).stdout.strip()
    print(f"IDENTITY upstream_commit={sha} upstream_cli_sha256={file_hash(upstream_path)} dist_tree_sha256={tree_hash(build)} lock_sha256={file_hash(checkout / 'pnpm-lock.yaml')}", flush=True)
    print(f"IDENTITY node_path={node_path} node_version={node_version} node_sha256={file_hash(node_path)} engine_path={engine_path} engine_sha256={file_hash(engine_path)}", flush=True)
    print("NOTE: build hash measures bytes, not proof that dist was built from the checkout; runtime dependencies and environment are not authenticated.", flush=True)
    return str(engine_path), str(upstream_path), str(node_path)


try:
    with tempfile.TemporaryDirectory(prefix="pentapro-identity-") as identity_home:
        identity_env = dict(os.environ, HOME=identity_home,
                            XDG_CONFIG_HOME=str(Path(identity_home) / "config"),
                            XDG_DATA_HOME=str(Path(identity_home) / "data"),
                            GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
        for key in ("OPENSPEC_SKILLS_SCOPE", "SARVAM_HOME", "FLATPAK_XDG_CONFIG_HOME"):
            identity_env.pop(key, None)
        engine, upstream, node = preflight(sys.argv, identity_env)
except (ValueError, OSError, subprocess.SubprocessError) as exc:
    print(f"oracle identity preflight failed: {exc}", file=sys.stderr)
    sys.exit(2)
with tempfile.TemporaryDirectory(prefix="pentapro-diff-") as tmp:
    import shutil

    root = Path(tmp)
    sides = []
    for name in ("reference", "engine"):
        base = root / name
        project = base / "project"
        home = base / "home"
        project.mkdir(parents=True)
        home.mkdir()
        sides.append((base, project, home))

    def env_for(home):
        environment = dict(
            os.environ,
            HOME=str(home),
            USERPROFILE=str(home),
            XDG_CONFIG_HOME=str(home / "config"),
            XDG_DATA_HOME=str(home / "data"),
            XDG_CACHE_HOME=str(home / "cache"),
            XDG_STATE_HOME=str(home / "state"),
            CODEX_HOME=str(home / ".codex"),
            CLAUDE_CONFIG_DIR=str(home / ".claude"),
            AUTOHAND_HOME=str(home / ".autohand"),
            GROK_HOME=str(home / ".grok"),
            HERMES_HOME=str(home / ".hermes"),
            VIBE_HOME=str(home / ".vibe"),
            REASONIX_HOME=str(home / ".reasonix"),
            APPDATA=str(home / "AppData/Roaming"),
            LOCALAPPDATA=str(home / "AppData/Local"),
            DO_NOT_TRACK="1",
            OPENSPEC_TELEMETRY="0",
            OPENSPEC_NO_UPDATE_CHECK="1",
            OPENSPEC_NO_COMPLETIONS="1",
            NO_COLOR="1",
            CI="1",
            TERM="dumb",
        )
        for key in ("OPENSPEC_SKILLS_SCOPE", "SARVAM_HOME", "FLATPAK_XDG_CONFIG_HOME"):
            environment.pop(key, None)
        return environment

    def snapshot(base):
        # Include file bytes and link targets, but do not follow directory links.
        return {str(p.relative_to(base)): ("link:" + os.readlink(p) if p.is_symlink()
                else hashlib.sha256(p.read_bytes()).hexdigest())
                for p in base.rglob("*") if p.is_symlink() or p.is_file()}

    def compare(args, cwd="."):
        observations = []
        for idx, (base, project, home) in enumerate(sides):
            before = [snapshot(side[0]) for side in sides]
            prefix = [node, upstream] if idx == 0 else [engine, "compat", "openspec"]
            result = subprocess.run([*prefix, *args], cwd=project / cwd,
                                    env=env_for(home), capture_output=True, timeout=20,
                                    stdin=subprocess.DEVNULL)
            assert [snapshot(side[0]) for side in sides] == before, (args, "persistent file changes")
            # The two fixture trees are equivalent but have different parent paths.
            # Normalize only the containing temporary fixture root, retaining the
            # project/home/outside suffixes and all other exact bytes.
            observations.append((result.returncode,
                                 result.stdout.replace(os.fsencode(base), b"<ROOT>"),
                                 result.stderr.replace(os.fsencode(base), b"<ROOT>")))
        assert observations[0] == observations[1], (args, *observations)
        print("PASS", " ".join(args))
        return observations[1]

    def reset():
        for base, project, home in sides:
            shutil.rmtree(project)
            project.mkdir()
            shutil.rmtree(home)
            home.mkdir()
            for child in (base / "external-dir", base / "outside.md"):
                if child.is_dir():
                    shutil.rmtree(child)
                elif child.exists() or child.is_symlink():
                    child.unlink()

    def each(fn):
        for base, project, home in sides:
            fn(base, project, home)

    def put(project, name, data):
        folder = project / "openspec" / "specs" / name
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "spec.md").write_bytes(data if isinstance(data, bytes) else data.encode("utf-8"))

    compare(["list", "--specs", "--json"])
    compare(["show", "missing", "--type", "spec", "--json"])
    doc = b'\xef\xbb\xbf# X\r\n## Purpose\r\nInvalid \xff text\r\n## Requirements\r\n```\r\n### Fake\r\n```\r\n### Requirement: Real ###\r\n**ID**: A\r\nText\r\n#### Scenario: Here ###\r\nBody\r\n'
    each(lambda b, p, h: put(p, "alpha", doc))
    each(lambda b, p, h: (p / "nested").mkdir())
    for args in (["list", "--specs"], ["list", "--specs", "--json"], ["show", "alpha", "--type", "spec"], ["show", "alpha", "--type", "spec", "--json"], ["show", "missing", "--type", "spec", "--json"], ["show", "../alpha", "--type", "spec", "--json"]):
        compare(args)
    compare(["list", "--specs", "--json"], cwd="nested")
    for text in ("\ufeffHello\ufeff", "\u0085Hello\u0085"):
        each(lambda b, p, h: put(p, "alpha", "# X\n## Purpose\n" + text + "\n## Requirements\n### Requirement: A\nBody\n"))
        compare(["show", "alpha", "--type", "spec", "--json"])
    prefix = "# Alpha\n\n## Purpose\n\nPurpose text\n\n## Requirements\n\n"
    for sep in ("\u2028", "\u2029"):
        for suffix in ("### Requirement: A" + sep + "B\nBody\n", "### Requirement: A" + sep + "\nBody\n", "```foo" + sep + "`\n### Requirement: Hidden\nBody\n```\n"):
            each(lambda b, p, h: put(p, "alpha", prefix + suffix))
            compare(["show", "alpha", "--type", "spec", "--json"])
    each(lambda b, p, h: put(p, "alpha", prefix + "### Requirement: Normal\nBody\n"))
    compare(["show", "alpha", "--type", "spec", "--json"])
    each(lambda b, p, h: put(p, "alpha", b"# Missing purpose\n"))
    compare(["list", "--specs", "--json"])
    compare(["show", "alpha", "--type", "spec", "--json"])
    for malformed in ("# X\n## Purpose\n\n## Requirements\n", "# X\n## Purpose\nHere\n"):
        each(lambda b, p, h: put(p, "alpha", malformed))
        listed = compare(["list", "--specs", "--json"])
        shown = compare(["show", "alpha", "--type", "spec", "--json"])
        assert listed[0] == 0 and b'"requirementCount": 0' in listed[1] and shown[0] == 1

    reset()
    each(lambda b, p, h: put(p, "platform/session", prefix + "### Requirement: Nested\nBody\n"))
    listed = compare(["list", "--specs", "--json"])
    assert listed[0] == 0 and b'"id": "platform/session"' in listed[1]
    shown = compare(["show", "platform/session", "--type", "spec", "--json"])
    assert shown[0] == 0 and b"Nested" in shown[1]

    if hasattr(os, "symlink"):
        reset()
        def external_regular(base, project, home):
            specs = project / "openspec/specs"
            specs.mkdir(parents=True)
            external = base / "external-dir"
            external.mkdir()
            (external / "spec.md").write_text(prefix + "### Requirement: External\nBody\n", encoding="utf-8")
            (specs / "linked").symlink_to(external, target_is_directory=True)
        each(external_regular)
        listed = compare(["list", "--specs", "--json"])
        assert listed[0] == 0 and b'"id": "linked"' not in listed[1]
        for args in (["show", "linked", "--type", "spec"], ["show", "linked", "--type", "spec", "--json"]):
            result = compare(args)
            assert result[0] == 0 and b"External" in result[1]

        # External capability directory with final file link back to project docs:
        # upstream denies it because the file link's parent is outside specs.
        def external_backlink(base, project, home):
            external = base / "external-dir"
            (external / "spec.md").unlink()
            docs = project / "docs"
            docs.mkdir()
            (docs / "spec.md").write_text(prefix + "### Requirement: Docs\nBody\n", encoding="utf-8")
            (external / "spec.md").symlink_to(docs / "spec.md")
        each(external_backlink)
        for args in (["show", "linked", "--type", "spec"], ["show", "linked", "--type", "spec", "--json"]):
            result = compare(args)
            assert result[0] == 1 and b"Path is outside the allowed directory: <ROOT>/project/openspec/specs/linked" in result[1] + result[2]

        reset()
        def internal_links(base, project, home):
            put(project, "real", prefix + "### Requirement: Internal\nBody\n")
            specs = project / "openspec/specs"
            (specs / "alias").symlink_to("real", target_is_directory=True)
            (specs / "filelink").mkdir()
            (specs / "filelink/spec.md").symlink_to("../real/spec.md")
            docs = project / "docs"
            docs.mkdir()
            (docs / "spec.md").write_text(prefix + "### Requirement: Docs\nBody\n", encoding="utf-8")
            (specs / "doclink").mkdir()
            (specs / "doclink/spec.md").symlink_to("../../../docs/spec.md")
        each(internal_links)
        # Same-depth IDs are supported; linked directory is excluded from list.
        listed = compare(["list", "--specs", "--json"])
        assert listed[0] == 0 and b'"id": "alias"' not in listed[1]
        for ident in ("real", "alias", "filelink", "doclink"):
            for args in (["show", ident, "--type", "spec"], ["show", ident, "--type", "spec", "--json"]):
                result = compare(args)
                assert result[0] == 0 and (b"Internal" in result[1] or b"Docs" in result[1])

        reset()
        def dangling(base, project, home):
            put(project, "alpha", prefix + "### Requirement: Normal\nBody\n")
            broken = project / "openspec/specs/broken"
            broken.mkdir()
            (broken / "spec.md").symlink_to("missing.md")
        each(dangling)
        compare(["show", "broken", "--type", "spec", "--json"])
        def external_file(base, project, home):
            outside = base / "outside.md"
            outside.write_text("external")
            folder = project / "openspec/specs/outside"
            folder.mkdir()
            (folder / "spec.md").symlink_to(outside)
        each(external_file)
        compare(["list", "--specs", "--json"])
        compare(["show", "alpha", "--type", "spec", "--json"])

    # Mixed-depth IDs are a documented conservative Engine refusal, not parity.
    reset()
    def mixed_depth(base, project, home):
        put(project, "alpha", prefix + "### Requirement: A\nBody\n")
        put(project, "nested/session", prefix + "### Requirement: B\nBody\n")
    each(mixed_depth)
    base, project, home = sides[1]
    before = [snapshot(side[0]) for side in sides]
    result = subprocess.run([engine, "compat", "openspec", "list", "--specs", "--json"],
                            cwd=project, env=env_for(home), capture_output=True, timeout=20,
                            stdin=subprocess.DEVNULL)
    assert result.returncode == 2 and not result.stdout and b"unsupported spec identifier ordering" in result.stderr
    assert [snapshot(side[0]) for side in sides] == before
    print("PASS intentional mixed-depth refusal")

    # I3 validator: the issue array and report shape are compared as JSON;
    # duration is measured by each process and normalized only after type checks.
    import json
    corpus = json.loads((Path(__file__).parent / "fixtures" / "i3-validator-fixtures.json").read_text())
    assert corpus["source_sha"] == PINNED_SHA
    def compare_validation(args):
        observed = []
        for idx, (base, project, home) in enumerate(sides):
            before = [snapshot(side[0]) for side in sides]
            prefix = [node, upstream] if idx == 0 else [engine, "compat", "openspec"]
            result = subprocess.run([*prefix, *args], cwd=project, env=env_for(home),
                                    capture_output=True, timeout=20, stdin=subprocess.DEVNULL)
            assert [snapshot(side[0]) for side in sides] == before, (args, "persistent file changes")
            stdout = result.stdout.replace(os.fsencode(base), b"<ROOT>")
            stderr = result.stderr.replace(os.fsencode(base), b"<ROOT>")
            # Compare exact bytes too, not only parsed objects: JSON key order,
            # indentation and LF are observable. durationMs is the sole
            # nondeterministic value and is normalized after type validation.
            raw_stdout = stdout
            if "--json" in args:
                raw_stdout = re.sub(rb'"durationMs": ?[0-9]+', b'"durationMs":<N>', stdout)
                stdout = json.loads(stdout)
                if "items" in stdout:
                    assert len(stdout["items"]) == 1
                    duration = stdout["items"][0].pop("durationMs")
                    assert type(duration) is int and duration >= 0
            observed.append((result.returncode, stdout, stderr, raw_stdout))
        assert observed[0] == observed[1], (args, *observed)
    for case in corpus["cases"]:
        reset()
        def install_fixture(base, project, home):
            put(project, "alpha", case["fixture_utf8"])
            (project / "openspec/changes").mkdir()
            (project / "openspec/config.yaml").write_text("schema: spec-driven\n", encoding="utf-8")
        each(install_fixture)
        for machine in (False, True):
            for strict in (False, True):
                arguments = ["validate", "alpha", "--type", "spec"]
                if machine: arguments.append("--json")
                if strict: arguments.append("--strict")
                compare_validation(arguments)
    print(f"PASS I3 {len(corpus['cases']) * 4} validator differential cases")
    # Direct typed validation permits an implicit root and reports missing files
    # as item-level errors; syntax is checked before any project access.
    reset()
    for args in (["validate", "alpha", "--type", "spec"],
                 ["validate", "alpha", "--type", "spec", "--json"],
                 ["validate", "../alpha", "--type", "spec", "--json"]):
        compare_validation(args)
    if hasattr(os, "symlink"):
        reset()
        def composed_validation(base, project, home):
            specs = project / "openspec/specs"
            specs.mkdir(parents=True)
            external = base / "external-dir"
            external.mkdir()
            docs = project / "docs"
            docs.mkdir()
            (docs / "spec.md").write_text(corpus["cases"][0]["fixture_utf8"], encoding="utf-8")
            (external / "spec.md").symlink_to(docs / "spec.md")
            (specs / "alpha").symlink_to(external, target_is_directory=True)
        each(composed_validation)
        for args in (["validate", "alpha", "--type", "spec"],
                     ["validate", "alpha", "--type", "spec", "--json"]):
            compare_validation(args)
        # Discovery must fail even for alpha when an unrelated spec-file link
        # points outside the project, before direct selected-file validation.
        reset()
        def unrelated_external(base, project, home):
            put(project, "alpha", corpus["cases"][0]["fixture_utf8"])
            external = base / "outside.md"
            external.write_text("Synthetic external sentinel", encoding="utf-8")
            (project / "openspec/specs/beta").mkdir()
            (project / "openspec/specs/beta/spec.md").symlink_to(external)
        each(unrelated_external)
        for args in (["validate", "alpha", "--type", "spec"],
                     ["validate", "alpha", "--type", "spec", "--json"]):
            compare_validation(args)
    print("PASS I3 implicit-root, lexical-name and symlink controls")
    # Selected spec.md as a directory is an item-level EISDIR error, not a
    # command-level failure. Include malformed byte decoding and option order.
    reset()
    def directory_spec(base, project, home):
        (project / "openspec/specs/alpha/spec.md").mkdir(parents=True)
    each(directory_spec)
    for args in (["validate", "alpha", "--type", "spec"],
                 ["validate", "alpha", "--type", "spec", "--json"]):
        compare_validation(args)
    reset()
    invalid_bytes = corpus["cases"][0]["fixture_utf8"].encode("utf-8").replace(b"synthetic record", b"synthetic \xff record")
    each(lambda base, project, home: put(project, "alpha", invalid_bytes))
    for args in (["validate", "alpha", "--type", "spec", "--json"],
                 ["validate", "--strict", "--type", "spec", "--json", "alpha"],
                 ["validate", "--json", "alpha", "--strict", "--type", "spec"]):
        compare_validation(args)
    print("PASS I3 EISDIR, invalid UTF-8 and option ordering")
    # Permission matrix: selected-file and capability-directory EACCES must
    # match the pinned oracle exactly; uninspectable root/config metadata keeps
    # the documented conservative exit-2 refusal instead of claiming parity.
    reset()
    each(lambda base, project, home: put(project, "alpha", corpus["cases"][0]["fixture_utf8"]))
    each(lambda base, project, home: (project / "openspec/changes").mkdir())
    each(lambda base, project, home: (project / "openspec/config.yaml").write_text("schema: spec-driven\n", encoding="utf-8"))

    def compare_validation_with_mode(args, relative, mode):
        observed = []
        for idx, (base, project, home) in enumerate(sides):
            before = [snapshot(side[0]) for side in sides]
            target = project / relative
            target.chmod(mode)
            try:
                prefix = [node, upstream] if idx == 0 else [engine, "compat", "openspec"]
                result = subprocess.run([*prefix, *args], cwd=project, env=env_for(home),
                                        capture_output=True, timeout=20, stdin=subprocess.DEVNULL)
            finally:
                target.chmod(0o755 if target.is_dir() else 0o644)
            assert [snapshot(side[0]) for side in sides] == before, (args, "persistent file changes")
            stdout = result.stdout.replace(os.fsencode(base), b"<ROOT>")
            stderr = result.stderr.replace(os.fsencode(base), b"<ROOT>")
            raw_stdout = stdout
            if "--json" in args:
                raw_stdout = re.sub(rb'"durationMs": ?[0-9]+', b'"durationMs":<N>', stdout)
                stdout = json.loads(stdout)
                if "items" in stdout:
                    duration = stdout["items"][0].pop("durationMs")
                    assert type(duration) is int and duration >= 0
            observed.append((result.returncode, stdout, stderr, raw_stdout))
        assert observed[0] == observed[1], (args, *observed)
        print("PASS", " ".join(args), f"({relative} mode {mode:04o})")

    for relative in ("openspec/specs/alpha/spec.md", "openspec/specs/alpha"):
        for machine in (False, True):
            arguments = ["validate", "alpha", "--type", "spec"] + (["--json"] if machine else [])
            compare_validation_with_mode(arguments, relative, 0o000)
    print("PASS I3 permission EACCES selected-read and discovery parity")

    # I4 supersedes the retired conservative root preflight: an unreadable
    # path now yields the command-specific upstream outcome instead of one
    # blanket exit 2. Compare both channels and bytes for validate; unreadable
    # global config and malformed planning config are compared in the I4
    # families below.
    for relative in ("openspec/changes", "openspec/specs", "openspec/config.yaml", "openspec"):
        for machine in (False, True):
            arguments = ["validate", "alpha", "--type", "spec"] + (["--json"] if machine else [])
            compare_validation_with_mode(arguments, relative, 0o000)
    print("PASS I4 superseded mode-zero validate outcomes")

    # Read-only concurrency: parallel validations must agree and leave no
    # project, HOME or staging artifacts.
    reset()
    each(lambda base, project, home: put(project, "alpha", corpus["cases"][0]["fixture_utf8"]))
    base, project, home = sides[1]
    before = snapshot(base)
    processes = [subprocess.Popen([engine, "compat", "openspec", "validate", "alpha", "--type", "spec", "--json"],
                                  cwd=project, env=env_for(home), stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, stdin=subprocess.DEVNULL) for _ in range(6)]
    results = [process.communicate(timeout=30) for process in processes]
    assert all(process.returncode == 0 for process in processes)
    normalized = []
    for stdout, stderr in results:
        assert not stderr
        report = json.loads(stdout)
        duration = report["items"][0].pop("durationMs")
        assert type(duration) is int and duration >= 0
        normalized.append(report)
    assert all(report == normalized[0] for report in normalized)
    assert snapshot(base) == before, "concurrent validation changed persistent files"
    print("PASS I3 concurrent read determinism (6 parallel validations)")

    # ===================== I4: root, stores, worksets =====================
    # Separate project and HOME/XDG trees per side. Every mutating case
    # compares the complete resulting tree (bytes, modes, link targets) after
    # normalizing only the containing temporary root. Read-only cases assert
    # that the tree is unchanged. The oracle runs under LC_ALL=C so the
    # documented deterministic-ordering contract is exercised.
    GIT = shutil.which("git")
    print("NORMALIZE I4: two temporary roots, absolute temp paths, "
          "durationMs and declared parser/OS technical detail only")
    SPEC_DOC = (
        b"# Alpha Specification\n\n## Purpose\n\nPurpose text for alpha.\n\n"
        b"## Requirements\n\n### Requirement: A\n\nThe system SHALL store a record.\n\n"
        b"#### Scenario: A record is stored\n- **WHEN** a record is submitted\n"
        b"- **THEN** it is stored\n"
    )

    def i4_write(path, data=b""):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data if isinstance(data, bytes) else data.encode("utf-8"))

    def i4_env(idx, extra=None, unset=()):
        base, project, home = sides[idx]
        environment = dict(
            os.environ,
            HOME=str(home),
            USERPROFILE=str(home),
            XDG_CONFIG_HOME=str(home / "config"),
            XDG_DATA_HOME=str(home / "data"),
            XDG_CACHE_HOME=str(home / "cache"),
            XDG_STATE_HOME=str(home / "state"),
            CODEX_HOME=str(home / ".codex"),
            CLAUDE_CONFIG_DIR=str(home / ".claude"),
            AUTOHAND_HOME=str(home / ".autohand"),
            GROK_HOME=str(home / ".grok"),
            HERMES_HOME=str(home / ".hermes"),
            VIBE_HOME=str(home / ".vibe"),
            REASONIX_HOME=str(home / ".reasonix"),
            APPDATA=str(home / "AppData/Roaming"),
            LOCALAPPDATA=str(home / "AppData/Local"),
            DO_NOT_TRACK="1",
            OPENSPEC_TELEMETRY="0",
            OPENSPEC_NO_UPDATE_CHECK="1",
            OPENSPEC_NO_COMPLETIONS="1",
            NO_COLOR="1",
            CI="1",
            TERM="dumb",
            LC_ALL="C",
            LANG="C",
            GIT_CONFIG_NOSYSTEM="1",
            GIT_CONFIG_GLOBAL=os.devnull,
        )
        # Global scope and home overrides are isolated explicitly; no caller
        # OPENSPEC_SKILLS_SCOPE/SARVAM_HOME/FLATPAK_XDG_CONFIG_HOME leaks
        # between fixtures or into global flows.
        for key in ("OPENSPEC_SKILLS_SCOPE", "SARVAM_HOME", "FLATPAK_XDG_CONFIG_HOME"):
            environment.pop(key, None)
        for name in unset:
            environment.pop(name, None)
        if extra:
            environment.update(extra)
        return environment

    def i4_norm(idx, data):
        return data.replace(os.fsencode(sides[idx][0]), b"<ROOT>")

    def i4_tree(idx):
        base = sides[idx][0]
        prefix = os.fsencode(base)
        findings = {}

        def visit(current):
            try:
                entries = list(os.scandir(current))
            except PermissionError:
                relative = str(Path(current).relative_to(base))
                mode = Path(current).lstat().st_mode & 0o7777
                findings[relative] = ("unreadable-dir", mode, None)
                return
            for entry in sorted(entries, key=lambda item: item.name):
                    path = Path(entry.path)
                    relative = str(path.relative_to(base))
                    stat = entry.stat(follow_symlinks=False)
                    mode = stat.st_mode & 0o7777
                    if entry.is_symlink():
                        target = os.readlink(path)
                        findings[relative] = (
                            "link",
                            mode,
                            target.replace(str(base), "<ROOT>"),
                        )
                    elif entry.is_dir(follow_symlinks=False):
                        findings[relative] = ("dir", mode, None)
                        visit(path)
                    elif entry.is_file(follow_symlinks=False):
                        try:
                            payload = path.read_bytes().replace(prefix, b"<ROOT>")
                        except PermissionError:
                            findings[relative] = ("unreadable", mode, None)
                            continue
                        findings[relative] = (
                            "file",
                            mode,
                            hashlib.sha256(payload).hexdigest(),
                        )
                    else:
                        findings[relative] = ("other", mode, None)

        visit(base)
        return findings

    def i4_tree_diff(before, after):
        changed = [
            key
            for key in sorted(set(before) | set(after))
            if before.get(key) != after.get(key)
        ]
        return changed[:12]

    def i4_parser_normalize(data):
        """I4-D-03: keep the stable wrapper, drop only parser technical text."""
        labels = rb'(?:store registry state|store metadata state|store pointer|worksets file|openers config)'
        data = re.sub(
            rb'("message": "Invalid ' + labels + rb': ).*?(?=",?\n)',
            rb'\1<PARSER_DETAIL>', data, flags=re.S,
        )
        data = re.sub(
            rb'(Error: Invalid ' + labels + rb': ).*?(?=\nFix: |\Z)',
            rb'\1<PARSER_DETAIL>', data, flags=re.S,
        )
        data = re.sub(
            rb'(Could not parse [^()\n]*? \()(?:.|\n)*?(?=\)\.)',
            rb'\1<PARSER_DETAIL>', data, flags=re.S,
        )
        # Cross-runtime OS error text inside the deletion warning; the stable
        # code/target/fix/files shape is still compared exactly.
        data = re.sub(rb'(failed )\(.*?(?=",?\n)', rb'\1(<OS_ERROR>)',
                      data, flags=re.S)
        data = re.sub(rb'(failed )\(.*?(?=\n)', rb'\1(<OS_ERROR>)',
                      data, flags=re.S)
        return data

    def i4_reset():
        for base, project, home in sides:
            shutil.rmtree(base)
            base.mkdir()
            project.mkdir()
            home.mkdir()

    def i4_observe(idx, args, cwd=None, extra=None, unset=(), timeout=60):
        base, project, home = sides[idx]
        working = project if cwd is None else project / cwd
        prefix = [node, upstream] if idx == 0 else [engine, "compat", "openspec"]
        return subprocess.run(
            [*prefix, *args],
            cwd=working,
            env=i4_env(idx, extra, unset),
            capture_output=True,
            timeout=timeout,
            stdin=subprocess.DEVNULL,
        )

    def i4_compare(args, cwd=None, kind="read", extra=None, unset=(),
                   allow=(), expect=None, timeout=60, label=None, parser=False):
        resolved = [args(idx) if callable(args) else args for idx in range(2)]
        before = [i4_tree(idx) for idx in range(2)]
        results = [
            i4_observe(idx, resolved[idx], cwd=cwd, extra=extra, unset=unset,
                       timeout=timeout)
            for idx in range(2)
        ]
        observations = [
            (result.returncode,
             re.sub(rb'"durationMs": ?[0-9]+', b'"durationMs":<N>',
                    i4_norm(idx, result.stdout)),
             i4_norm(idx, result.stderr))
            for idx, result in enumerate(results)
        ]
        if parser:
            observations = [
                (code, i4_parser_normalize(stdout), i4_parser_normalize(stderr))
                for code, stdout, stderr in observations
            ]
        name = label or " ".join(resolved[0])
        if observations[0] != observations[1]:
            raise AssertionError((name, "output mismatch", observations))
        after = [i4_tree(idx) for idx in range(2)]
        if kind == "read":
            for idx in range(2):
                if after[idx] != before[idx]:
                    raise AssertionError(
                        (name, "read-only command changed files",
                         i4_tree_diff(before[idx], after[idx]))
                    )
        elif kind == "mutate":
            if after[0] != after[1]:
                raise AssertionError(
                    (name, "tree effects differ",
                     i4_tree_diff(after[0], after[1]))
                )
            prefixes = allow if not callable(allow) else allow(0)
            for idx in range(2):
                for relative in sorted(set(before[idx]) | set(after[idx])):
                    if before[idx].get(relative) == after[idx].get(relative):
                        continue
                    if not any(
                        relative == prefix
                        or relative.startswith(prefix.rstrip("/") + "/")
                        for prefix in prefixes
                    ):
                        raise AssertionError(
                            (name, "write outside allowed roots", relative)
                        )
        elif kind == "mutate-output":
            # Partial recursive deletion order is not part of the contract; the
            # stable envelope and the write boundary are still asserted.
            prefixes = allow if not callable(allow) else allow(0)
            for idx in range(2):
                for relative in sorted(set(before[idx]) | set(after[idx])):
                    if before[idx].get(relative) == after[idx].get(relative):
                        continue
                    if not any(
                        relative == prefix
                        or relative.startswith(prefix.rstrip("/") + "/")
                        for prefix in prefixes
                    ):
                        raise AssertionError(
                            (name, "write outside allowed roots", relative)
                        )
        if parser:
            print("NORMALIZE I4", name,
                  "parser/OS technical detail (I4-D-03 and cross-runtime detail)")
        if expect is not None:
            expect(observations[1], after)
        print("PASS I4", name)
        return observations[1]

    def i4_planning_root(idx, specs=("alpha",), pointer=None, config_name="config.yaml",
                         config_text=None, project_md=False, changes=True):
        base, project, home = sides[idx]
        root = project / "openspec"
        for name in specs:
            i4_write(root / "specs" / name / "spec.md", SPEC_DOC)
        if changes:
            (root / "changes").mkdir(parents=True, exist_ok=True)
        if config_text is not None:
            i4_write(root / config_name, config_text)
        elif pointer is not None:
            i4_write(root / config_name, f"store: {pointer}\n")
        else:
            i4_write(root / config_name, "schema: spec-driven\n")
        if project_md:
            i4_write(root / "project.md", "# Legacy project\n")
        return root

    def i4_open_root(store, config="schema: spec-driven\n", specs=("alpha",)):
        (store / "openspec/specs").mkdir(parents=True, exist_ok=True)
        (store / "openspec/changes").mkdir(parents=True, exist_ok=True)
        if config is not None:
            i4_write(store / "openspec/config.yaml", config)
        for name in specs:
            i4_write(store / "openspec/specs" / name / "spec.md", SPEC_DOC)

    def i4_metadata(store, id, remote=None):
        text = f"version: 1\nid: {id}\n"
        if remote:
            text += f"remote: {remote}\n"
        i4_write(store / ".openspec-store/store.yaml", text)

    def i4_registry_text(entries, legacy=None):
        lines = ["version: 1"]
        if legacy is not None:
            lines.append(f"repos: {legacy}")
        if not entries:
            lines.append("stores: {}")
        else:
            lines.append("stores:")
            for store_id, path in entries:
                lines.extend([
                    f"  {store_id}:",
                    "    backend:",
                    "      type: git",
                    f"      local_path: {path}",
                ])
        return "\n".join(lines) + "\n"

    def i4_registry(home, entries, legacy=None, raw=None):
        path = home / "data/openspec/stores/registry.yaml"
        i4_write(path, raw if raw is not None else i4_registry_text(entries, legacy))
        return path

    def i4_global_config(home, raw):
        i4_write(home / "config/openspec/config.json", raw)

    def i4_json(outcome):
        return json.loads(outcome[1])

    # ----- Root selection: nearest, declarations, defaults and hints -----
    i4_reset()
    i4_compare(["list", "--specs"], label="root/list no root human")
    i4_compare(["list", "--specs", "--json"], label="root/list no root json")
    i4_compare(["show", "alpha", "--type", "spec", "--json"],
               label="root/show implicit root missing spec")
    i4_compare(["validate", "alpha", "--type", "spec", "--json"],
               label="root/validate implicit root missing spec")
    i4_compare(["list", "--specs", "--store-path", "/tmp/elsewhere"],
               label="root/store-path removal error human")
    i4_compare(["list", "--specs", "--store-path", "/tmp/elsewhere", "--json"],
               label="root/store-path removal error json")
    i4_compare(["list", "--specs", "--store", "Bad"],
               label="root/invalid store id")
    i4_compare(["list", "--specs", "--store", "team"],
               label="root/store empty registry")

    for idx in range(2):
        i4_planning_root(idx)
    i4_compare(["list", "--specs"], label="root/nearest list human")
    i4_compare(["list", "--specs", "--json"], label="root/nearest list json")
    i4_compare(["show", "alpha", "--type", "spec", "--json"],
               label="root/nearest show json")
    i4_compare(["validate", "alpha", "--type", "spec", "--json"],
               label="root/nearest validate json")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        (sides[idx][1] / "nested").mkdir()
    i4_compare(["list", "--specs", "--json"], cwd="nested",
               label="root/nearest from nested cwd")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        (sides[idx][1] / "phantom/openspec").mkdir(parents=True)
        (sides[idx][1] / "phantom/child").mkdir()
    i4_compare(["list", "--specs", "--json"], cwd="phantom/child",
               label="root/phantom openspec directory skipped")

    i4_reset()
    for idx in range(2):
        root = i4_planning_root(idx)
        (root / "config.yaml").unlink()
        i4_write(root / "config.yml", "schema: spec-driven\n")
    i4_compare(["list", "--specs", "--json"], label="root/config.yml origin")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        i4_write(project / "real/openspec/specs/alpha/spec.md", SPEC_DOC)
        (project / "real/openspec/changes").mkdir(parents=True)
        i4_write(project / "real/openspec/config.yaml", "schema: spec-driven\n")
        (project / "real/nested").mkdir()
        (project / "link").symlink_to("real", target_is_directory=True)
    i4_compare(["list", "--specs", "--json"], cwd="link/nested",
               label="root/symlinked start path canonicalized")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "openspec/config.yaml", "")
    i4_compare(["list", "--specs", "--json"], label="root/empty config plain root")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "openspec/project.md", "# Legacy\n")
    i4_compare(["list", "--specs", "--json"], label="root/list project.md implicit")
    i4_compare(["list", "--specs"], label="root/list project.md implicit human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_write(project / "openspec/config.yaml", "store: team\n")
    i4_compare(["list", "--specs", "--json"],
               label="root/declared store json")
    i4_compare(["list", "--specs"], label="root/declared store human banner")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_write(project / "openspec/config.yaml", "store: ghost\n")
    i4_compare(["list", "--specs", "--json"],
               label="root/declared unknown store prefixed")
    i4_compare(["list", "--specs"],
               label="root/declared unknown store human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store, config="store: other\n")
        i4_metadata(store, "team")
        other = base / "stores/other"
        i4_open_root(other)
        i4_metadata(other, "other")
        i4_registry(home, [("other", str(other)), ("team", str(store))])
        i4_write(project / "openspec/config.yaml", "store: team\n")
    i4_compare(["list", "--specs", "--json"],
               label="root/declared pointer is one hop only")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_planning_root(idx, pointer="team")
    i4_compare(["list", "--specs", "--json"],
               label="root/real root ignores pointer json")
    i4_compare(["list", "--specs"],
               label="root/real root ignores pointer warning")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_global_config(home, '{"defaultStore":"team"}\n')
    i4_compare(["list", "--specs", "--json"],
               label="root/global default json")
    i4_compare(["list", "--specs"], label="root/global default human banner")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_global_config(home, '{"defaultStore":"team"}\n')
        i4_planning_root(idx)
    i4_compare(["list", "--specs", "--json"],
               label="root/nearest wins over global default")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        team = base / "stores/team"
        other = base / "stores/other"
        i4_open_root(team)
        i4_metadata(team, "team")
        i4_open_root(other)
        i4_metadata(other, "other")
        i4_registry(home, [("other", str(other)), ("team", str(team))])
        i4_global_config(home, '{"defaultStore":"other"}\n')
        i4_write(project / "openspec/config.yaml", "store: team\n")
    i4_compare(["list", "--specs", "--json"],
               label="root/declared wins over global default")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_global_config(home, '{"defaultStore":"ghost"}\n')
    i4_compare(["list", "--specs", "--json"],
               label="root/stale global default json")
    i4_compare(["list", "--specs"], label="root/stale global default human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["list", "--specs", "--json"],
               label="root/registered stores hint json")
    i4_compare(["list", "--specs"], label="root/registered stores hint human")

    if GIT is not None:
        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            store = base / "stores/team"
            i4_open_root(store)
            i4_metadata(store, "team")
            i4_registry(home, [("team", str(store))])
            subprocess.run([GIT, "init", "-q", str(project)], check=True,
                           env=i4_env(idx), capture_output=True)
            subprocess.run([GIT, "-C", str(project), "remote", "add", "origin",
                            "https://example.com/acme/team.git"], check=True,
                           env=i4_env(idx), capture_output=True)
        i4_compare(["list", "--specs", "--json"],
                   label="root/hint matched repository origin")
        i4_compare(["list", "--specs"],
                   label="root/hint origin human")

        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            store = base / "stores/team"
            i4_open_root(store)
            i4_metadata(store, "team")
            i4_registry(home, [("team", str(store))])
            subprocess.run([GIT, "init", "-q", str(project)], check=True,
                           env=i4_env(idx), capture_output=True)
            subprocess.run([GIT, "-C", str(project), "remote", "add", "origin",
                            "https://example.com/acme/Team_Store.git"], check=True,
                           env=i4_env(idx), capture_output=True)
        i4_compare(["list", "--specs", "--json"],
                   label="root/hint kebab-normalized origin")

        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            store = base / "stores/team"
            i4_open_root(store)
            i4_metadata(store, "team")
            i4_registry(home, [("team", str(store))])
            project.mkdir(parents=True, exist_ok=True)
            subprocess.run([GIT, "init", "-q", str(project)], check=True,
                           env=i4_env(idx), capture_output=True)
            subprocess.run([GIT, "-C", str(project), "remote", "add", "origin",
                            "https://example.com/acme/team.git"], check=True,
                           env=i4_env(idx), capture_output=True)
            decoy = base / "decoy"
            subprocess.run([GIT, "init", "-q", str(decoy)], check=True,
                           env=i4_env(idx), capture_output=True)
            subprocess.run([GIT, "-C", str(decoy), "remote", "add", "origin",
                            "https://example.com/acme/decoy.git"], check=True,
                           env=i4_env(idx), capture_output=True)
        i4_compare(["list", "--specs", "--json"],
                   extra={"GIT_DIR": str(sides[0][0] / "decoy")},
                   label="root/hint ignores GIT_DIR decoy")
    else:
        print("SKIP I4 git-origin hint cases: git not available")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["list", "--specs", "--store", "team", "--json"],
               label="root/explicit store json")
    i4_compare(["list", "--specs", "--store", "team"],
               label="root/explicit store human banner")
    i4_compare(["show", "alpha", "--type", "spec", "--store", "team", "--json"],
               label="root/explicit store show")
    i4_compare(["validate", "alpha", "--type", "spec", "--store", "team", "--json"],
               label="root/explicit store validate")
    i4_compare(["show", "alpha", "--type", "spec", "--json", "--store", "team"],
               label="root/explicit store flag position")
    i4_compare(["list", "--specs", "--store", "ghost", "--json"],
               label="root/explicit unknown store")
    # I4-BOUND-02 keeps the I3 adapter policy for duplicate options (exit 2
    # with no output) while upstream takes the last value. This is not parity;
    # assert the adapter contract and the absence of writes directly.
    before = i4_tree(1)
    duplicate = i4_observe(1, ["list", "--specs", "--store", "team",
                               "--store", "other"])
    assert duplicate.returncode == 2
    assert duplicate.stdout == b""
    assert duplicate.stderr == b"unsupported compatibility syntax\n"
    assert i4_tree(1) == before
    print("PASS I4 root/duplicate store flag (adapter exit 2, documented)")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store, config=None)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["list", "--specs", "--store", "team", "--json"],
               label="root/store unhealthy root")
    i4_compare(["list", "--specs", "--store", "team"],
               label="root/store unhealthy root human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_registry(home, [("team", str(store))])
    i4_compare(["list", "--specs", "--store", "team", "--json"],
               label="root/store missing metadata")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "other")
        i4_registry(home, [("team", str(store))])
    i4_compare(["list", "--specs", "--store", "team", "--json"],
               label="root/store metadata id mismatch")

    i4_reset()
    for idx in range(2):
        i4_registry(sides[idx][2], [], raw="version: 1\nstores: [\n")
    i4_compare(["list", "--specs", "--json"], parser=True,
               label="root/invalid registry json")
    i4_compare(["list", "--specs"], parser=True,
               label="root/invalid registry human")
    i4_compare(["list", "--specs", "--store", "team", "--json"], parser=True,
               label="root/invalid registry explicit store")

    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "root")
        path = i4_registry(sides[idx][2], [])
        path.chmod(0o000)
    try:
        # I/O read failures propagate the Node-style message to the command
        # fallback; only structural/parse failures are invalid_store_registry.
        i4_compare(["list", "--specs", "--json"],
                   label="root/unreadable registry list json")
        i4_compare(["list", "--specs"],
                   label="root/unreadable registry list human")
        i4_compare(["show", "alpha", "--type", "spec", "--json"],
                   label="root/unreadable registry show json")
        i4_compare(["validate", "alpha", "--type", "spec", "--json"],
                   label="root/unreadable registry validate json")
        i4_compare(["list", "--specs", "--store", "team", "--json"],
                   label="root/unreadable registry explicit store json")
        i4_compare(["store", "list", "--json"],
                   label="root/unreadable registry store list json")
        i4_compare(["store", "list"],
                   label="root/unreadable registry store list human")
        i4_compare(["store", "doctor", "--json"],
                   label="root/unreadable registry store doctor json")
        i4_compare(["store", "unregister", "team", "--json"],
                   label="root/unreadable registry unregister json")
        i4_compare(["store", "remove", "team", "--yes", "--json"],
                   label="root/unreadable registry remove json")
        i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                    "--no-init-git", "--json"],
                   label="root/unreadable registry setup json")
        i4_compare(["store", "register", "root", "--yes", "--json"],
                   label="root/unreadable registry register json")
        for idx in range(2):
            i4_write(sides[idx][1] / "openspec/config.yaml", "store: team\n")
        i4_compare(["list", "--specs", "--json"],
                   label="root/unreadable registry declared root json")
        for idx in range(2):
            (sides[idx][1] / "openspec/config.yaml").unlink()
            i4_global_config(sides[idx][2], '{"defaultStore":"team"}\n')
        i4_compare(["list", "--specs", "--json"],
                   label="root/unreadable registry global default json")
    finally:
        for idx in range(2):
            (sides[idx][2] / "data/openspec/stores/registry.yaml").chmod(0o644)

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        (store / ".openspec-store/store.yaml").chmod(0o000)
        root = project / "root"
        i4_open_root(root)
        i4_metadata(root, "acme")
        (root / ".openspec-store/store.yaml").chmod(0o000)
    try:
        i4_compare(["list", "--specs", "--store", "team", "--json"],
                   label="root/unreadable metadata explicit store json")
        i4_compare(["list", "--specs", "--store", "team"],
                   label="root/unreadable metadata explicit store human")
        i4_compare(["show", "alpha", "--type", "spec", "--store", "team", "--json"],
                   label="root/unreadable metadata show json")
        i4_compare(["validate", "alpha", "--type", "spec", "--store", "team", "--json"],
                   label="root/unreadable metadata validate json")
        i4_compare(["store", "doctor", "--json"],
                   label="root/unreadable metadata doctor json")
        i4_compare(["store", "doctor"],
                   label="root/unreadable metadata doctor human")
        i4_compare(["store", "setup", "team", "--path", "stores/team",
                    "--no-init-git", "--json"],
                   label="root/unreadable metadata setup json")
        i4_compare(["store", "remove", "team", "--yes", "--json"],
                   label="root/unreadable metadata remove json")
        i4_compare(["store", "register", "root", "--yes", "--json"],
                   label="root/unreadable metadata register json")
        for idx in range(2):
            i4_write(sides[idx][1] / "openspec/config.yaml", "store: team\n")
        i4_compare(["list", "--specs", "--json"],
                   label="root/unreadable metadata declared json")
        for idx in range(2):
            (sides[idx][1] / "openspec/config.yaml").unlink()
            i4_global_config(sides[idx][2], '{"defaultStore":"team"}\n')
        i4_compare(["list", "--specs", "--json"],
                   label="root/unreadable metadata global default json")
    finally:
        for idx in range(2):
            (sides[idx][0] / "stores/team/.openspec-store/store.yaml").chmod(0o644)
            (sides[idx][1] / "root/.openspec-store/store.yaml").chmod(0o644)

    i4_reset()
    for idx in range(2):
        root = sides[idx][1] / "openspec"
        i4_write(root / "config.yaml", "store: [\n")
        (root / "specs").mkdir(parents=True)
    i4_compare(["list", "--specs", "--json"], parser=True,
               label="root/unparseable pointer json")
    i4_compare(["list", "--specs"], parser=True,
               label="root/unparseable pointer human")

    i4_reset()
    for idx in range(2):
        root = sides[idx][1] / "openspec"
        i4_write(root / "config.yaml", "store: 5\n")
        (root / "specs").mkdir(parents=True)
    i4_compare(["list", "--specs", "--json"],
               label="root/non-string pointer json")
    i4_compare(["list", "--specs"], label="root/non-string pointer human")

    # ------------------------ Store read-only surface ---------------------
    i4_reset()
    i4_compare(["store", "list"], label="store/list empty human")
    i4_compare(["store", "list", "--json"], label="store/list empty json")
    i4_compare(["store", "ls", "--json"], label="store/ls alias json")
    i4_compare(["store", "doctor"], label="store/doctor empty human")
    i4_compare(["store", "doctor", "--json"], label="store/doctor empty json")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        entries = []
        for store_id in ("zulu", "alpha", "mike"):
            store = base / "stores" / store_id
            i4_open_root(store)
            i4_metadata(store, store_id)
            entries.append((store_id, str(store)))
        i4_registry(home, [entries[0], entries[1], entries[2]])
    i4_compare(["store", "list", "--json"], label="store/list many json")
    i4_compare(["store", "list"], label="store/list many human sorted")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme")
        i4_registry(home, [("acme", str(store))], legacy="{}")
    i4_compare(["store", "list", "--json"],
               label="store/list legacy repos read")
    # A registry write drops the tolerated legacy key.
    i4_compare(["store", "unregister", "acme", "--json"], kind="mutate",
               allow=("home/data",), label="store/unregister drops legacy repos",
               expect=lambda outcome, after: (
                   (sides[1][2] / "data/openspec/stores/registry.yaml")
                   .read_text().find("repos") == -1
               ) or (_ for _ in ()).throw(AssertionError("legacy repos kept")))

    i4_reset()
    for idx in range(2):
        i4_registry(sides[idx][2], [], raw="version: 1\nstores: [\n")
    i4_compare(["store", "list", "--json"], parser=True,
               label="store/list invalid registry json")
    i4_compare(["store", "list"], parser=True,
               label="store/list invalid registry human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["store", "doctor", "--json"], label="store/doctor healthy json")
    i4_compare(["store", "doctor"], label="store/doctor healthy human")
    i4_compare(["store", "doctor", "team", "--json"],
               label="store/doctor selected id json")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        (store / "openspec/specs").mkdir(parents=True)
        (store / "openspec/changes").mkdir(parents=True)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["store", "doctor", "--json"],
               label="store/doctor incomplete root json")
    i4_compare(["store", "doctor"], label="store/doctor incomplete root human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store)), ("missing", str(base / "stores/missing"))])
    i4_compare(["store", "doctor", "--json"],
               label="store/doctor missing root json")
    i4_compare(["store", "doctor"], label="store/doctor missing root human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        file_path = base / "stores/team-file"
        i4_write(file_path, "not a root\n")
        i4_registry(home, [("team-file", str(file_path))])
    i4_compare(["store", "doctor", "--json"],
               label="store/doctor not-directory root json")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_registry(home, [("team", str(store))])
    i4_compare(["store", "doctor", "--json"],
               label="store/doctor metadata missing json")
    i4_compare(["store", "doctor"], label="store/doctor metadata missing human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_write(store / ".openspec-store/store.yaml", "version: 1\nid: [\n")
        i4_registry(home, [("team", str(store))])
    i4_compare(["store", "doctor", "--json"], parser=True,
               label="store/doctor metadata invalid json")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
    i4_compare(["store", "doctor", "ghost", "--json"],
               label="store/doctor unknown id json")
    i4_compare(["store", "doctor", "ghost"],
               label="store/doctor unknown id human")

    if GIT is not None:
        i4_reset()
        git_env = {
            "GIT_AUTHOR_NAME": "I4 Fixture",
            "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
            "GIT_COMMITTER_NAME": "I4 Fixture",
            "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
            "GIT_AUTHOR_DATE": "2020-01-01T00:00:00Z",
            "GIT_COMMITTER_DATE": "2020-01-01T00:00:00Z",
        }
        for idx in range(2):
            base, project, home = sides[idx]
            store = base / "stores/team"
            i4_open_root(store)
            i4_metadata(store, "team")
            i4_registry(home, [("team", str(store))])
            environment = i4_env(idx, git_env)
            subprocess.run([GIT, "-C", str(store), "init", "-q"], check=True,
                           env=environment, capture_output=True)
            subprocess.run([GIT, "-C", str(store), "add", "-A"], check=True,
                           env=environment, capture_output=True)
            subprocess.run(
                [GIT, "-C", str(store), "-c", "user.name=I4 Fixture",
                 "-c", "user.email=fixture@example.invalid", "-c",
                 "commit.gpgsign=false", "commit", "-q", "-m", "fixture"],
                check=True, env=environment, capture_output=True)
        i4_compare(["store", "doctor", "--json"], kind="skip",
                   label="store/doctor git facts json")
    else:
        print("SKIP I4 store git-facts case: git not available")

    # --------------------------- Store setup ------------------------------
    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup new json")
    i4_compare(["store", "list", "--json"], label="store/list after setup")
    i4_compare(["store", "doctor", "--json"], label="store/doctor after setup")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup new human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "stores/acme").mkdir(parents=True)
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup empty directory")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "stores/acme").mkdir(parents=True)
    i4_compare(["store", "setup", "acme", "--path", ".",
                "--no-init-git", "--json"], cwd="stores/acme", kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup dot path")

    i4_reset()
    for idx in range(2):
        git_only = sides[idx][1] / "stores/acme/.git"
        git_only.mkdir(parents=True)
        i4_write(git_only / "HEAD", "ref: refs/heads/main\n")
        i4_write(sides[idx][1] / "stores/acme/README", "kept\n")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup git-like directory preserved")

    i4_reset()
    for idx in range(2):
        store = sides[idx][1] / "stores/acme"
        i4_open_root(store, config="schema: spec-driven\n# custom\n")
        i4_write(store / "AGENTS.md", "beta agent guidance\n")
        i4_write(store / "workspace.yaml", "version: 1\n")
        (store / "initiatives").mkdir()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup healthy root preserves beta files")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "stores/acme/notes.txt", "unrelated\n")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"],
               label="store/setup refuses non-empty directory")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "stores/acme", "file\n")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"],
               label="store/setup refuses file target")

    i4_reset()
    for idx in range(2):
        parent_git = sides[idx][1] / "parent/.git"
        parent_git.mkdir(parents=True)
        i4_write(parent_git / "HEAD", "ref: refs/heads/main\n")
    i4_compare(["store", "setup", "acme", "--path", "parent/store",
                "--json"], label="store/setup nested git refusal")
    i4_compare(["store", "setup", "acme", "--path", "parent/store",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/parent", "home/data"),
               label="store/setup nested git no-init opt-out")

    i4_reset()
    for idx in range(2):
        root = sides[idx][1] / "stores/pointer/openspec"
        i4_write(root / "config.yaml", "store: team\n")
    i4_compare(["store", "setup", "acme", "--path", "stores/pointer",
                "--no-init-git", "--json"],
               label="store/setup refuses store pointer")

    i4_reset()
    for idx in range(2):
        root = sides[idx][1] / "stores/pointer/openspec"
        i4_write(root / "config.yaml", "store: [\n")
    i4_compare(["store", "setup", "acme", "--path", "stores/pointer",
                "--no-init-git", "--json"], parser=True,
               label="store/setup refuses malformed pointer")

    i4_reset()
    for idx in range(2):
        store = sides[idx][1] / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "other")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"],
               label="store/setup metadata id mismatch")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--remote", "", "--json"],
               label="store/setup remote empty")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--remote", "https://example.invalid/acme.git",
                "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup remote metadata json")

    i4_reset()
    for idx in range(2):
        store = sides[idx][1] / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme", remote="https://example.invalid/old.git")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--remote", "https://example.invalid/new.git",
                "--json"],
               label="store/setup remote existing metadata refused")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup first run for rerun")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"],
               label="store/setup rerun idempotent")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup first run for artifact repair")
    for idx in range(2):
        (sides[idx][1] / "stores/acme/openspec/config.yaml").unlink()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup rerun recreates missing artifact")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               allow=("project/stores", "home/data"),
               label="store/setup first run for path conflict")
    i4_compare(["store", "setup", "other", "--path", "stores/acme",
                "--no-init-git", "--json"],
               label="store/setup path conflict")
    i4_compare(["store", "setup", "acme", "--path", "stores/second",
                "--no-init-git", "--json"],
               label="store/setup id conflict")

    # -------------------------- Store register ----------------------------
    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "root")
    i4_compare(["store", "register", "root", "--yes", "--json"],
               kind="mutate", allow=("project/root", "home/data"),
               label="store/register healthy root json")
    i4_compare(["store", "doctor", "--json"],
               label="store/doctor after register")

    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "root")
    i4_compare(["store", "register", "root", "--yes"],
               kind="mutate", allow=("project/root", "home/data"),
               label="store/register healthy root human")

    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "root")
    i4_compare(["store", "register", "root", "--json"],
               label="store/register requires yes noninteractive")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "root", "file\n")
    i4_compare(["store", "register", "root", "--yes", "--json"],
               label="store/register file path")

    i4_reset()
    i4_compare(["store", "register", "root", "--yes", "--json"],
               label="store/register missing path")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "root/openspec/specs").mkdir(parents=True)
    i4_compare(["store", "register", "root", "--yes", "--json"],
               label="store/register unhealthy root")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][1] / "root/openspec/config.yaml", "store: team\n")
    i4_compare(["store", "register", "root", "--yes", "--json"],
               label="store/register pointer root")

    i4_reset()
    for idx in range(2):
        store = sides[idx][1] / "root"
        i4_open_root(store)
        i4_metadata(store, "other")
    i4_compare(["store", "register", "root", "--id", "team", "--yes", "--json"],
               label="store/register metadata id mismatch")

    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "team-root")
    i4_compare(["store", "register", "team-root", "--yes", "--json"],
               kind="mutate", allow=("project/team-root", "home/data"),
               label="store/register infers folder id")

    i4_reset()
    for idx in range(2):
        i4_open_root(sides[idx][1] / "root")
    i4_compare(["store", "register", "root", "--yes", "--json"],
               kind="mutate", allow=("project/root", "home/data"),
               label="store/register first registration")
    i4_compare(["store", "register", "root", "--yes", "--json"],
               label="store/register already registered")

    # ------------------------ Store unregister/remove ---------------------
    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme")
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "unregister", "acme", "--json"], kind="mutate",
               allow=("home/data",), label="store/unregister json")
    i4_compare(["store", "list", "--json"],
               label="store/list after unregister keeps files")

    i4_reset()
    for idx in range(2):
        i4_registry(sides[idx][2], [])
    i4_compare(["store", "unregister", "ghost", "--json"],
               label="store/unregister unknown json")
    i4_compare(["store", "unregister", "ghost"],
               label="store/unregister unknown human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme")
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "remove", "acme", "--yes", "--json"],
               kind="mutate", allow=("home/data", "stores/acme"),
               label="store/remove json")
    i4_compare(["store", "list", "--json"], label="store/list after remove")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme")
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "remove", "acme", "--yes"],
               kind="mutate", allow=("home/data", "stores/acme"),
               label="store/remove human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "acme")
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "remove", "acme", "--json"],
               label="store/remove requires yes")

    i4_reset()
    for idx in range(2):
        i4_registry(sides[idx][2], [("acme", str(sides[idx][0] / "stores/acme"))])
    i4_compare(["store", "remove", "acme", "--yes", "--json"], kind="mutate",
               allow=("home/data",), label="store/remove missing root warning")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        file_path = base / "stores/acme"
        i4_write(file_path, "file\n")
        i4_registry(home, [("acme", str(file_path))])
    i4_compare(["store", "remove", "acme", "--yes", "--json"],
               label="store/remove non-directory")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "remove", "acme", "--yes", "--json"],
               label="store/remove metadata missing")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/acme"
        i4_open_root(store)
        i4_metadata(store, "other")
        i4_registry(home, [("acme", str(store))])
    i4_compare(["store", "remove", "acme", "--yes", "--json"],
               label="store/remove metadata id mismatch")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        outer = base / "stores/outer"
        inner = outer / "inner"
        i4_open_root(outer)
        i4_metadata(outer, "outer")
        i4_open_root(inner)
        i4_metadata(inner, "inner")
        i4_registry(home, [("inner", str(inner)), ("outer", str(outer))])
    i4_compare(["store", "remove", "outer", "--yes", "--json"],
               label="store/remove nested registered store")

    if hasattr(os, "chmod"):
        try:
            i4_reset()
            for idx in range(2):
                base, project, home = sides[idx]
                store = base / "stores/acme"
                i4_open_root(store)
                i4_metadata(store, "acme")
                locked = store / "locked-child"
                locked.mkdir()
                i4_write(locked / "file.txt", "content\n")
                locked.chmod(0o555)
                i4_registry(home, [("acme", str(store))])
            i4_compare(["store", "remove", "acme", "--yes", "--json"],
                       kind="mutate-output",
                       allow=("home/data", "stores/acme"), parser=True,
                       label="store/remove deletion failure warns")
        finally:
            for idx in range(2):
                locked = sides[idx][0] / "stores/acme/locked-child"
                if locked.is_dir():
                    locked.chmod(0o755)

    # ---------------------------- Store groups ----------------------------
    i4_reset()
    i4_compare(["store"], label="store/group missing human")
    i4_compare(["store", "--json"], label="store/group missing json")
    i4_compare(["store", "frobnicate"], label="store/group unknown human")
    i4_compare(["store", "frobnicate", "--json"],
               label="store/group unknown json")
    i4_compare(["store", "context-store", "--json"],
               label="store/group retired alias json")
    # I3 adapter contract: unknown options are an exit-2 syntax refusal, not
    # the upstream commander error. Assert the Engine policy directly.
    before = i4_tree(1)
    unknown_option = i4_observe(1, ["store", "list", "--bogus"])
    assert unknown_option.returncode == 2
    assert unknown_option.stdout == b""
    assert unknown_option.stderr == b"unsupported compatibility syntax\n"
    assert i4_tree(1) == before
    print("PASS I4 store/group unknown option (adapter exit 2, documented)")

    # ----------------------------- Worksets -------------------------------
    i4_reset()
    i4_compare(["workset", "list"], label="workset/list empty human")
    i4_compare(["workset", "list", "--json"], label="workset/list empty json")
    i4_compare(["workset", "ls", "--json"], label="workset/ls alias json")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "alpha", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create path member json")
    i4_compare(["workset", "list", "--json"],
               label="workset/list after create json")
    i4_compare(["workset", "list"], label="workset/list after create human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "human", "--member", "app"],
               kind="mutate", allow=("home/data",),
               label="workset/create human lines")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "api").mkdir()
        (sides[idx][1] / "web").mkdir()
    i4_compare(["workset", "create", "stack", "--member", "backend=api",
                "--member", "frontend=web", "--json"], kind="mutate",
               allow=("home/data",), label="workset/create labelled members")

    i4_reset()
    for idx in range(2):
        (sides[idx][2] / "member").mkdir(parents=True)
    i4_compare(["workset", "create", "tilde", "--member", "~/member", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create tilde member")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "relative").mkdir()
    i4_compare(["workset", "create", "relative", "--member", "relative", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create relative member")

    i4_reset()
    for idx in range(2):
        project = sides[idx][1]
        (project / "real").mkdir()
        (project / "linked").symlink_to("real", target_is_directory=True)
    i4_compare(["workset", "create", "linked", "--member", "linked", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create symlink member stays lexical")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "tools", "--member", "app",
                "--tool", "code", "--json"], kind="mutate",
               allow=("home/data",), label="workset/create known tool json")
    i4_compare(["workset", "list"], label="workset/list tool label human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "tools", "--member", "app",
                "--tool", "nope", "--json"],
               label="workset/create unknown tool")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "claude", "--member", "app",
                "--tool", "claude", "--json"],
               label="workset/create disabled cli opener")
    i4_compare(["workset", "create", "claude", "--member", "app",
                "--tool", "claude", "--json"],
               extra={"OPENSPEC_ENABLE_CLI_AGENT_OPENERS": "1"},
               kind="mutate", allow=("home/data",),
               label="workset/create enabled cli opener")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
        i4_global_config(sides[idx][2], '{"openers":"invalid"}\n')
    i4_compare(["workset", "create", "bad", "--member", "app",
                "--tool", "code", "--json"], parser=True,
               label="workset/create invalid opener config")

    i4_reset()
    i4_compare(["workset", "create", "missing", "--member", "nowhere",
                "--json"], label="workset/create missing member")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
        (sides[idx][1] / "other").mkdir()
    i4_compare(["workset", "create", "dupe", "--member", "same=app",
                "--member", "same=other", "--json"],
               label="workset/create duplicate member label")

    i4_reset()
    i4_compare(["workset", "create", "empty", "--json"],
               label="workset/create no members")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "Bad Name", "--member", "app", "--json"],
               label="workset/create invalid name")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "dup", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create first")
    i4_compare(["workset", "create", "dup", "--member", "app", "--json"],
               label="workset/create existing name")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "alpha").mkdir()
        (sides[idx][1] / "zulu").mkdir()
        (sides[idx][1] / "mike").mkdir()
    i4_compare(["workset", "create", "zulu", "--member", "zulu", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create sort seed zulu")
    i4_compare(["workset", "create", "alpha", "--member", "alpha", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create sort seed alpha")
    i4_compare(["workset", "create", "mike", "--member", "mike", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create sort seed mike")
    i4_compare(["workset", "list", "--json"],
               label="workset/list sorted json")
    i4_compare(["workset", "list"], label="workset/list sorted human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "remove-me", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create for remove")
    i4_compare(["workset", "remove", "remove-me", "--yes", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/remove json")
    i4_compare(["workset", "remove", "remove-me", "--yes"],
               label="workset/remove unknown after removal human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "human", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create for human remove")
    i4_compare(["workset", "remove", "human", "--yes"],
               kind="mutate", allow=("home/data",),
               label="workset/remove human")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "keep", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create for no-yes removal")
    i4_compare(["workset", "remove", "keep", "--json"],
               label="workset/remove requires yes")

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "derived", "--member", "app",
                "--tool", "code", "--json"], kind="mutate",
               allow=("home/data",), label="workset/create for derived removal")
    for idx in range(2):
        i4_write(sides[idx][2] / "data/openspec/worksets/derived.code-workspace",
                 '{"folders":[]}\n')
    i4_compare(["workset", "remove", "derived", "--yes", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/remove derived workspace file")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][2] / "data/openspec/worksets/worksets.yaml",
                 "version: 1\nworksets:\n  broken: [\n")
    for arguments, label in (
        (["workset", "list", "--json"], "workset/corrupt list json"),
        (["workset", "create", "new", "--member", "app", "--json"],
         "workset/corrupt create json"),
        (["workset", "remove", "broken", "--yes", "--json"],
         "workset/corrupt remove json"),
    ):
        for idx in range(2):
            (sides[idx][1] / "app").mkdir(exist_ok=True)
        i4_compare(arguments, parser=True, label=label)

    # I5 replaces the I4 `workset open` refusal. JSON is refused before any
    # read; a noninteractive run without a saved tool reports tool-required.
    # Spawn/argv/workspace behavior is covered by test/workset_open.rs.
    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
    i4_compare(["workset", "create", "open-me", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="workset/create for open")
    opened = i4_observe(1, ["workset", "open", "open-me", "--json"])
    assert opened.returncode == 1
    payload = json.loads(opened.stdout)
    assert payload["status"][0]["code"] == "workset_open_json_unsupported"
    opened = i4_observe(1, ["workset", "open", "open-me"])
    assert opened.returncode == 1
    assert b"workset_tool_required" in opened.stderr or b"tool" in opened.stderr.lower()
    print("PASS I5 workset/open json refusal and tool-required")

    i4_reset()
    i4_compare(["workset"], label="workset/group missing human")
    i4_compare(["workset", "--json"], label="workset/group missing json")
    i4_compare(["workset", "frobnicate"], label="workset/group unknown human")
    i4_compare(["workset", "frobnicate", "--json"],
               label="workset/group unknown json")

    # I4-D-10: help is a supported subset, not byte parity.
    help_before = i4_tree(1)
    helped = i4_observe(1, ["workset", "--help"])
    assert helped.returncode == 0 and b"workset" in helped.stdout.lower()
    assert i4_tree(1) == help_before
    print("PASS I4 workset/help supported subset (documented)")

    help_before = i4_tree(1)
    for arguments in (["store", "--help"], ["store", "list", "--help"],
                      ["store", "doctor", "--help"], ["store", "--json", "--help"]):
        helped = i4_observe(1, arguments)
        assert helped.returncode == 0, (arguments, helped.stderr)
        assert b"Usage: openspec store" in helped.stdout
        assert helped.stderr == b""
        assert i4_tree(1) == help_before
    print("PASS I4 store/help variants exit zero without JSON failure")

    # ---------------------------- Environment -----------------------------
    home_unset = ("XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME")
    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               unset=home_unset,
               allow=("project/stores", "home/.local"),
               label="env/HOME fallback setup data and config")
    i4_compare(["workset", "create", "home", "--member", "stores/acme",
                "--json"], kind="mutate", unset=home_unset,
               allow=("home/.local",),
               label="env/HOME fallback workset data dir")

    i4_reset()
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], kind="mutate",
               extra={"XDG_DATA_HOME": "relative-data"},
               allow=("project/stores", "project/relative-data"),
               label="env/relative XDG_DATA_HOME joins cwd")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        i4_global_config(sides[idx][2], "sentinel")
    i4_compare(["list", "--specs", "--json"],
               label="env/invalid global config ignored when nearest root wins")
    i4_compare(["list", "--specs"],
               label="env/invalid global config nearest human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_global_config(home, "{invalid json\n")
    i4_compare(["list", "--specs", "--json"],
               label="env/invalid global config warning before hint error")
    i4_compare(["list", "--specs"],
               label="env/invalid global config warning human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        store = base / "stores/team"
        i4_open_root(store)
        i4_metadata(store, "team")
        i4_registry(home, [("team", str(store))])
        i4_global_config(home, "null\n")
    i4_compare(["list", "--specs", "--json"],
               label="env/non-object global config has no warning")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        (project / "app").mkdir()
        i4_write(
            home / "data/openspec/worksets/worksets.yaml",
            "version: 1\nworksets:\n  alpha:\n    tool: code\n    members:\n"
            f"      - name: app\n        path: {project / 'app'}\n",
        )
        i4_global_config(home, '{"openers":"invalid"}\n')
    i4_compare(["workset", "list", "--json"],
               label="env/invalid openers saved tool list json")
    i4_compare(["workset", "list"], parser=True,
               label="env/invalid openers saved tool list human")

    i4_reset()
    for idx in range(2):
        base, project, home = sides[idx]
        (project / "app").mkdir()
        i4_write(
            home / "data/openspec/worksets/worksets.yaml",
            "version: 1\nworksets:\n  alpha:\n    tool: code\n    members:\n"
            f"      - name: app\n        path: {project / 'app'}\n",
        )
        i4_global_config(home, "{ not json\n")
    i4_compare(["workset", "create", "beta", "--member", "app",
                "--tool", "code", "--json"], kind="mutate",
               allow=("home/data",),
               label="env/invalid JSON warns when create loads openers")
    i4_compare(["workset", "create", "plain", "--member", "app", "--json"],
               kind="mutate", allow=("home/data",),
               label="env/invalid JSON tool-less create has no warning")
    i4_compare(["workset", "list", "--json"],
               label="env/invalid JSON JSON list has no warning")
    i4_compare(["workset", "list"],
               label="env/invalid JSON human list warns once")

    # ------------------- Security, permissions and guards -----------------
    if hasattr(os, "symlink"):
        # I4-D-09: managed-state symlinks are refused for writes. Upstream
        # follows links, so these are Engine-only assertions.
        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            store = base / "stores/acme"
            i4_open_root(store)
            i4_metadata(store, "acme")
            registry = home / "data/openspec/stores/registry.yaml"
            i4_write(registry, i4_registry_text([("acme", str(store))]))
            target = home / "data/openspec/stores/registry-real.yaml"
            registry.rename(target)
            registry.symlink_to(target)
        before = i4_tree(1)
        managed = i4_observe(1, ["store", "unregister", "acme", "--json"])
        assert managed.returncode == 1
        payload = json.loads(managed.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "store.registry"
        assert i4_tree(1) == before
        print("PASS I4 security/registry symlink write refused (D-09)")

        i4_reset()
        for idx in range(2):
            store = sides[idx][1] / "root"
            i4_open_root(store)
            metadata = store / ".openspec-store/store.yaml"
            metadata.parent.mkdir(parents=True, exist_ok=True)
            metadata.symlink_to("missing.yaml")
        before = i4_tree(1)
        managed = i4_observe(1, ["store", "setup", "acme", "--path", "root",
                                 "--no-init-git", "--json"])
        assert managed.returncode == 1
        payload = json.loads(managed.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "store.metadata"
        assert i4_tree(1) == before
        print("PASS I4 security/store metadata symlink write refused (D-09)")

        i4_reset()
        for idx in range(2):
            (sides[idx][1] / "app").mkdir()
            worksets = sides[idx][2] / "data/openspec/worksets/worksets.yaml"
            i4_write(worksets, "version: 1\nworksets: {}\n")
            target = worksets.with_name("worksets-real.yaml")
            worksets.rename(target)
            worksets.symlink_to(target)
        before = i4_tree(1)
        managed = i4_observe(1, ["workset", "create", "alpha",
                                 "--member", "app", "--json"])
        assert managed.returncode == 1
        payload = json.loads(managed.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "workset.file"
        assert i4_tree(1) == before
        print("PASS I4 security/worksets state symlink write refused (D-09)")

        # D-09 also covers the managed parent directories. The check is
        # Engine-only because upstream follows these links.
        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            real = base / "real-stores"
            real.mkdir()
            (home / "data/openspec").mkdir(parents=True)
            (home / "data/openspec/stores").symlink_to(real)
        before = i4_tree(1)
        parent_link = i4_observe(1, ["store", "setup", "acme", "--path",
                                     "stores/acme", "--no-init-git", "--json"])
        assert parent_link.returncode == 1
        payload = json.loads(parent_link.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "store.registry"
        assert i4_tree(1) == before
        assert not (sides[1][1] / "stores/acme").exists()

        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            store = project / "root"
            i4_open_root(store)
            real = store / "real-metadata"
            real.mkdir()
            (store / ".openspec-store").symlink_to(real)
        before = i4_tree(1)
        metadata_parent = i4_observe(1, ["store", "setup", "acme", "--path",
                                         "root", "--no-init-git", "--json"])
        assert metadata_parent.returncode == 1
        payload = json.loads(metadata_parent.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "store.metadata"
        assert i4_tree(1) == before

        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            (project / "app").mkdir()
            real = base / "real-worksets"
            real.mkdir()
            (home / "data/openspec").mkdir(parents=True)
            (home / "data/openspec/worksets").symlink_to(real)
        before = i4_tree(1)
        worksets_parent = i4_observe(1, ["workset", "create", "alpha",
                                         "--member", "app", "--json"])
        assert worksets_parent.returncode == 1
        payload = json.loads(worksets_parent.stdout)
        assert payload["status"][0]["code"] == "unsafe_managed_path"
        assert payload["status"][0]["target"] == "workset.file"
        assert i4_tree(1) == before

        i4_reset()
        for idx in range(2):
            home = sides[idx][2]
            (home / "data/openspec").mkdir(parents=True)
            (home / "data/openspec/stores").symlink_to(home / "missing-stores")
        before = i4_tree(1)
        broken_parent = i4_observe(1, ["store", "setup", "acme", "--path",
                                       "stores/acme", "--no-init-git", "--json"])
        assert broken_parent.returncode == 1
        assert json.loads(broken_parent.stdout)["status"][0]["code"] == "unsafe_managed_path"
        assert i4_tree(1) == before
        print("PASS I4 security/managed parent symlinks and broken links refused")

        # Store removal guards are deliberate Engine safety divergences.
        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            target = base / "stores/real"
            i4_open_root(target)
            i4_metadata(target, "real")
            link = base / "stores/link"
            link.symlink_to(target, target_is_directory=True)
            i4_registry(home, [("link", str(link))])
        for path_value, label in ((str(sides[1][0] / "stores/link"), "plain"),
                                  (str(sides[1][0] / "stores/link") + "/", "slash")):
            i4_registry(sides[1][2], [("link", path_value)])
            before = i4_tree(1)
            guarded = i4_observe(1, ["store", "remove", "link", "--yes", "--json"])
            assert guarded.returncode == 1
            payload = json.loads(guarded.stdout)
            assert payload["status"][0]["code"] == "store_remove_symlinked_root"
            assert i4_tree(1) == before
        broken = sides[1][0] / "stores/broken"
        broken.symlink_to(sides[1][0] / "stores/nowhere")
        i4_registry(sides[1][2], [("broken", str(broken))])
        before = i4_tree(1)
        guarded = i4_observe(1, ["store", "remove", "broken", "--yes", "--json"])
        assert guarded.returncode == 1
        assert json.loads(guarded.stdout)["status"][0]["code"] == "store_remove_symlinked_root"
        assert i4_tree(1) == before
        # unregister remains available and preserves the link.
        unregistered = i4_observe(1, ["store", "unregister", "broken", "--json"])
        assert unregistered.returncode == 0
        assert os.path.islink(broken)
        print("PASS I4 security/remove symlink, broken symlink and slash guards")

        i4_reset()
        base, project, home = sides[1]
        i4_metadata(home, "home")
        i4_registry(home, [("home", str(home))])
        before = i4_tree(1)
        guarded = i4_observe(1, ["store", "remove", "home", "--yes", "--json"])
        assert guarded.returncode == 1
        payload = json.loads(guarded.stdout)
        assert payload["status"][0]["code"] == "store_remove_unsafe_home"
        assert i4_tree(1) == before
        print("PASS I4 security/remove user-home guard")

        i4_reset()
        base, project, home = sides[1]
        store = base / "stores/up"
        i4_open_root(store)
        i4_metadata(store, "up")
        traversal = store / ".." / "up"
        i4_registry(home, [("up", str(traversal))])
        before = i4_tree(1)
        guarded = i4_observe(1, ["store", "remove", "up", "--yes", "--json"])
        assert guarded.returncode == 1
        payload = json.loads(guarded.stdout)
        assert payload["status"][0]["code"] == "store_remove_unsafe_path"
        assert i4_tree(1) == before
        print("PASS I4 security/remove '..' traversal guard")
        # The filesystem-root guard is only reachable with metadata at '/'
        # (unprivileged integration cannot create it); it is covered by the
        # pure unit test filesystem_root_guard_uses_the_canonical_parent.
        print("NOTE I4 security/filesystem-root guard covered by unit test only")

    # Lock contention: a fresh lock file makes both writers report busy.
    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "app").mkdir()
        i4_write(sides[idx][2] / "data/openspec/worksets/worksets.yaml.lock",
                 "held-by-fixture")
    i4_compare(["workset", "create", "busy", "--member", "app", "--json"],
               timeout=30, label="security/worksets lock contention")

    i4_reset()
    for idx in range(2):
        i4_write(sides[idx][2] / "data/openspec/stores/registry.yaml.lock",
                 "held-by-fixture")
    i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                "--no-init-git", "--json"], timeout=30, kind="mutate-output",
               allow=("project/stores", "home/data"),
               label="security/registry lock contention")

    # Permission-denied managed directories under the current nonroot UID.
    i4_reset()
    try:
        for idx in range(2):
            (sides[idx][2] / "data/openspec/stores").mkdir(parents=True)
            (sides[idx][2] / "data/openspec/stores").chmod(0o555)
        i4_compare(["store", "setup", "acme", "--path", "stores/acme",
                    "--no-init-git", "--json"], parser=True, kind="mutate-output",
                   allow=("project/stores", "home/data"),
                   label="security/unwritable registry directory")
    finally:
        for idx in range(2):
            target = sides[idx][2] / "data/openspec/stores"
            if target.exists():
                target.chmod(0o755)

    i4_reset()
    try:
        for idx in range(2):
            (sides[idx][2] / "data/openspec/worksets").mkdir(parents=True)
            (sides[idx][2] / "data/openspec/worksets").chmod(0o555)
            (sides[idx][1] / "app").mkdir()
        i4_compare(["workset", "create", "acme", "--member", "app", "--json"],
                   parser=True, kind="mutate-output", allow=("home/data",),
                   label="security/unwritable worksets directory")
    finally:
        for idx in range(2):
            target = sides[idx][2] / "data/openspec/worksets"
            if target.exists():
                target.chmod(0o755)

    if hasattr(os, "symlink"):
        i4_reset()
        for idx in range(2):
            base, project, home = sides[idx]
            real = base / "real-root"
            i4_open_root(real)
            (project / "linked-root").symlink_to(real, target_is_directory=True)
        i4_compare(["list", "--specs", "--json"], cwd="linked-root",
                   label="security/symlinked root discovery parity")

    # ------------------- Superseded I2/I3 behavior ------------------------
    i4_reset()
    for idx in range(2):
        root = i4_planning_root(idx)
        i4_write(root / "config.yaml", "schema: [broken\n")
    i4_compare(["list", "--specs", "--json"],
               label="superseded/malformed planning config list tolerated")
    i4_compare(["list", "--specs"],
               label="superseded/malformed planning config list human")
    i4_compare(["validate", "alpha", "--type", "spec", "--json"], parser=True,
               label="superseded/malformed planning config validate")
    i4_compare(["show", "alpha", "--type", "spec", "--json"],
               label="superseded/malformed planning config show")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        i4_global_config(sides[idx][2], "sentinel")
    i4_compare(["list", "--specs", "--json"],
               label="superseded/invalid global config sentinel untouched")
    i4_compare(["list", "--specs"],
               label="superseded/invalid global config sentinel human")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        (sides[idx][1] / "openspec/specs").chmod(0o000)
    try:
        i4_compare(["list", "--specs", "--json"],
                   label="superseded/mode-zero specs list error")
        i4_compare(["list", "--specs"],
                   label="superseded/mode-zero specs list error human")
    finally:
        for idx in range(2):
            (sides[idx][1] / "openspec/specs").chmod(0o755)

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        i4_write(sides[idx][1] / "openspec/specs/.openspec-store", "sentinel\n")
    i4_compare(["list", "--specs", "--json"],
               label="superseded/marker sentinel keeps planning shape")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        i4_write(sides[idx][1] / "openspec/config.yaml",
                 "schema: spec-driven\n---\nschema: spec-driven\n")
    i4_compare(["validate", "alpha", "--type", "spec", "--json"], parser=True,
               label="superseded/multi-document config validate json")
    i4_compare(["validate", "alpha", "--type", "spec"], parser=True,
               label="superseded/multi-document config validate human")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        i4_write(sides[idx][1] / "openspec/config.yaml", "schema: [broken\n")
    i4_compare(["validate", "alpha", "--type", "spec", "--json"], parser=True,
               label="superseded/unparseable config validate json")
    i4_compare(["validate", "alpha", "--type", "spec"], parser=True,
               label="superseded/unparseable config validate human")

    i4_reset()
    for idx in range(2):
        i4_planning_root(idx)
        (sides[idx][1] / "openspec/config.yaml").chmod(0o000)
    try:
        i4_compare(["validate", "alpha", "--type", "spec", "--json"], parser=True,
                   label="superseded/unreadable config validate json")
    finally:
        for idx in range(2):
            (sides[idx][1] / "openspec/config.yaml").chmod(0o644)


    # ------------------- I5 read/plan families ---------------------------
    def i5_norm_version(idx, data):
        data = re.sub(rb'"location": "[^"]*"', b'"location": "<BIN>"', data)
        data = data.replace(b'"scope": "source"', b'"scope": "standalone"')
        return data.replace(b'(source)', b'(standalone)')

    def i5_norm_plan(idx, data):
        normalized = i4_norm(idx, data)
        try:
            payload = json.loads(normalized)
        except ValueError:
            return normalized
        # I15 made router entries and `asks` exact; I17 makes the optional
        # `globalSkills` plan exact as well. No plan field is dropped here.
        # The only remaining normalization is the temporary-fixture root and
        # the plan formatter's deterministic spacing (identical in both).
        return json.dumps(payload, indent=2).encode() + b"\n"

    def i5_compare(label, args, norm=None):
        observations = []
        for idx in range(2):
            result = i4_observe(idx, args)
            normalize = norm or (lambda i, data: i4_norm(i, data))
            observations.append((result.returncode, normalize(idx, result.stdout),
                                 normalize(idx, result.stderr)))
        assert observations[0] == observations[1], (label, observations)
        print("PASS I5", label)

    def i5_view_fixture(idx):
        _, project, _ = sides[idx]
        i4_write(project / "openspec/specs/alpha/spec.md",
                 "# Alpha\n\n## Purpose\n\nA.\n\n## Requirements\n\n### Requirement: One\n\nA SHALL b.\n\n#### Scenario: s\n\n- **WHEN** x\n- **THEN** y\n")
        i4_write(project / "openspec/changes/active/tasks.md", "- [x] a\n- [ ] b\n")
        i4_write(project / "openspec/changes/done/tasks.md", "- [x] a\n")
        i4_write(project / "openspec/changes/draft/proposal.md", "# draft\n")
        i4_write(project / "openspec/changes/archive/old/tasks.md", "- [x] a\n")

    def i5_update_fixture(idx):
        _, project, _ = sides[idx]
        i4_write(project / "openspec/config.yaml", "schema: spec-driven\n")
        i4_write(project / ".agents/skills/.openspec-target", "agents\n")
        for skill in ["openspec-propose", "openspec-explore", "openspec-apply-change",
                      "openspec-update-change", "openspec-sync-specs", "openspec-archive-change"]:
            i4_write(project / f".agents/skills/{skill}/SKILL.md", f"# {skill}\n")

    i4_reset()
    for idx in range(2):
        i5_view_fixture(idx)
    i5_compare("view/mixed", ["view"])
    i5_compare("version/human", ["version"], i5_norm_version)
    i5_compare("version/json", ["version", "--json"], i5_norm_version)
    i5_compare("version/check", ["version", "--check"], i5_norm_version)
    i5_compare("config/path", ["config", "path"])
    i5_compare("config/list-json", ["config", "list", "--json"])

    i4_reset()
    for idx in range(2):
        i5_update_fixture(idx)
    print("NORMALIZE I17: update plan compares router entries, asks and globalSkills exactly; fixture roots are the only normalized bytes")
    i5_compare("update/dry-run-json", ["update", "--dry-run", "--json"], i5_norm_plan)
    # Human plan is covered by test/i15.rs and test/integrations.rs (router refresh and asks behavior).

    i4_reset()
    for idx in range(2):
        (sides[idx][1] / "openspec/changes/archive").mkdir(parents=True)
    i5_compare("view/empty", ["view"])

    print("PASS I4 families complete")
