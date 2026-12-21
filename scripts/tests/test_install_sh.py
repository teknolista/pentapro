import http.server
import importlib.util
import io
import os
import pathlib
import shutil
import socket
import subprocess
import tarfile
import tempfile
import threading
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "install" / "install.sh"
ASSET = "pro5-linux-x64.tar.gz"

GOOD_PRO5 = b"#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo 'pro5 1.0.0'; exit 0; fi\necho pro5\n"
GOOD_SHIM = b"#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then echo '2.4.1'; exit 0; fi\necho openspec\n"


class FixtureServer:
    def __init__(self, ipv6=False):
        self.routes = {}
        self.requests = []
        self.lock = threading.Lock()
        self.ipv6 = ipv6
        outer = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                with outer.lock:
                    outer.requests.append(self.path)
                    value = outer.routes.get(self.path)
                if value is None:
                    self.send_response(404)
                    self.end_headers()
                    return
                status, body = value
                if status == 0:
                    self.close_connection = True
                    try:
                        self.connection.close()
                    except OSError:
                        pass
                    return
                if 300 <= status < 400:
                    location = body.decode("utf-8") if isinstance(body, bytes) else body
                    self.send_response(status)
                    self.send_header("Location", location)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                self.send_response(status)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        class V6Server(http.server.ThreadingHTTPServer):
            address_family = socket.AF_INET6

        server_class = V6Server if ipv6 else http.server.ThreadingHTTPServer
        host = "::1" if ipv6 else "127.0.0.1"
        self.server = server_class((host, 0), Handler)
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    @property
    def base(self):
        host = "[::1]" if self.ipv6 else "127.0.0.1"
        return f"http://{host}:{self.port}"

    def close(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=5)

    def route(self, path, body, status=200):
        self.routes[path] = (status, body if isinstance(body, bytes) else body.encode())


def make_archive(pro5=GOOD_PRO5, openspec=GOOD_SHIM, extra=None, symlink=None):
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as tar:
        for name, data in (("pro5", pro5), ("openspec", openspec)):
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mode = 0o755
            tar.addfile(info, io.BytesIO(data))
        if extra:
            for name, data in extra.items():
                info = tarfile.TarInfo(name)
                info.size = len(data)
                info.mode = 0o755
                tar.addfile(info, io.BytesIO(data))
        if symlink:
            info = tarfile.TarInfo(symlink)
            info.type = tarfile.SYMTYPE
            info.linkname = "/bin/sh"
            tar.addfile(info)
    return buffer.getvalue()


def sha256(data):
    import hashlib

    return hashlib.sha256(data).hexdigest()


def sums_line(data, name=ASSET):
    return f"{sha256(data)}  {name}\n"


class InstallShTests(unittest.TestCase):
    def setUp(self):
        if not SCRIPT.is_file():
            self.fail(f"installer missing: {SCRIPT}")
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = pathlib.Path(self.tmp.name)
        self.install_dir = self.root / "bin"
        self.host_bin = self.root / "host-stubs"
        self.host_bin.mkdir()
        (self.host_bin / "uname").write_text(
            "#!/bin/sh\ncase \"$1\" in -s) echo Linux;; -m) echo x86_64;; *) echo Linux;; esac\n"
        )
        (self.host_bin / "uname").chmod(0o755)
        (self.host_bin / "getconf").write_text("#!/bin/sh\nexit 0\n")
        (self.host_bin / "getconf").chmod(0o755)
        self.fixture = FixtureServer()
        self.addCleanup(self.fixture.close)
        self.archive = make_archive()

    def serve_release(self, prefix="", archive=None, sums=None):
        archive = self.archive if archive is None else archive
        sums = sums_line(archive, ASSET) if sums is None else sums
        base = f"{prefix}"
        self.fixture.route(f"{base}/{ASSET}", archive)
        self.fixture.route(f"{base}/SHA256SUMS", sums)

    def run_installer(self, env=None, path_prefix=None, cwd=None, replace_path=False):
        merged = dict(os.environ)
        for key in list(merged):
            if key.startswith("PRO5_"):
                del merged[key]
        merged["NO_PROXY"] = "127.0.0.1,localhost,::1"
        merged["no_proxy"] = merged["NO_PROXY"]
        if env:
            merged.update(env)
        base_path = merged.get("PATH", "")
        if path_prefix is not None:
            if replace_path:
                merged["PATH"] = f"{path_prefix}:{self.host_bin}"
            else:
                merged["PATH"] = f"{path_prefix}:{self.host_bin}:{base_path}"
        else:
            merged["PATH"] = f"{self.host_bin}:{base_path}"
        return subprocess.run(
            ["/bin/sh", str(SCRIPT)],
            cwd=str(cwd or self.root),
            env=merged,
            capture_output=True,
            text=True,
            timeout=30,
        )

    def install_from_download_url(
        self, directory=None, extra_env=None, path_prefix=None, release_prefix="/release", replace_path=False
    ):
        env = {
            "PRO5_DOWNLOAD_URL": f"{self.fixture.base}{release_prefix}",
            "PRO5_INSTALL_DIR": str(directory or self.install_dir),
        }
        if extra_env:
            env.update(extra_env)
        return self.run_installer(env=env, path_prefix=path_prefix, replace_path=replace_path)

    def make_tool_bin(self, exclude=(), overrides=None):
        overrides = overrides or {}
        bindir = self.root / ("tools-" + str(len(list(self.root.iterdir()))))
        bindir.mkdir()
        utilities = [
            "uname", "getconf", "ldd", "mkdir", "mktemp", "chmod", "mv", "rm",
            "tar", "grep", "sed", "awk", "tr", "cut", "head", "cat", "ls", "pwd",
            "dirname", "basename", "cp", "gzip", "sha256sum", "shasum", "curl", "wget", "sleep", "wc",
        ]
        defaults = {
            "uname": "#!/bin/sh\ncase \"$1\" in -s) echo Linux;; -m) echo x86_64;; *) echo Linux;; esac\n",
            "getconf": "#!/bin/sh\nexit 0\n",
        }
        for name in utilities:
            if name in exclude:
                continue
            if name in overrides:
                target = bindir / name
                target.write_text(overrides[name])
                target.chmod(0o755)
                continue
            if name in defaults:
                target = bindir / name
                target.write_text(defaults[name])
                target.chmod(0o755)
                continue
            found = shutil.which(name)
            if found:
                (bindir / name).symlink_to(found)
        return bindir

    def test_default_host_stubs_simulate_linux_x86_64_glibc(self):
        for bindir in (self.host_bin, self.make_tool_bin(exclude=("curl", "wget"))):
            env = dict(os.environ, PATH=str(bindir))
            self.assertEqual(
                subprocess.check_output(["uname", "-s"], env=env, text=True).strip(),
                "Linux",
            )
            self.assertEqual(
                subprocess.check_output(["uname", "-m"], env=env, text=True).strip(),
                "x86_64",
            )
            subprocess.run(
                ["getconf", "GNU_LIBC_VERSION"],
                env=env,
                check=True,
                stdout=subprocess.DEVNULL,
            )

    def test_default_host_stubs_override_conflicting_base_path(self):
        self.serve_release("/release")
        conflicting = self.root / "conflicting-host"
        conflicting.mkdir()
        (conflicting / "uname").write_text(
            "#!/bin/sh\ncase \"$1\" in -s) echo Darwin;; -m) echo aarch64;; *) echo Darwin;; esac\n"
        )
        (conflicting / "uname").chmod(0o755)
        (conflicting / "getconf").write_text("#!/bin/sh\nexit 1\n")
        (conflicting / "getconf").chmod(0o755)
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/release",
                "PRO5_INSTALL_DIR": str(self.install_dir),
                "PATH": f"{conflicting}:{os.environ['PATH']}",
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.install_dir / "pro5").is_file())

    def test_fresh_install_and_path_hint(self):
        self.serve_release("/release")
        result = self.install_from_download_url()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn(str(self.install_dir), result.stdout)
        self.assertIn("PATH", result.stdout)
        pro5 = self.install_dir / "pro5"
        shim = self.install_dir / "openspec"
        self.assertTrue(pro5.is_file() and not pro5.is_symlink())
        self.assertTrue(shim.is_file() and not shim.is_symlink())
        self.assertEqual(pro5.read_bytes(), GOOD_PRO5)
        self.assertEqual(shim.read_bytes(), GOOD_SHIM)
        self.assertEqual(pro5.stat().st_mode & 0o111, 0o111)
        self.assertEqual(subprocess.check_output([str(pro5), "--version"], text=True).strip(), "pro5 1.0.0")
        self.assertEqual(subprocess.check_output([str(shim), "--version"], text=True).strip(), "2.4.1")
        leftovers = [p.name for p in self.install_dir.iterdir() if p.name.startswith(".pro5-install.")]
        self.assertEqual(leftovers, [])

    def test_no_path_hint_when_directory_already_on_path(self):
        self.serve_release("/release")
        env = {
            "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/release",
            "PRO5_INSTALL_DIR": str(self.install_dir),
        }
        result = self.run_installer(env=env, path_prefix=self.install_dir)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("Add ", result.stdout)

    def test_upgrade_replaces_pair_and_cleans_staging(self):
        self.serve_release("/old", archive=self.archive)
        first = self.install_from_download_url(release_prefix="/old")
        self.assertEqual(first.returncode, 0, first.stderr)
        old_pro5 = (self.install_dir / "pro5").read_bytes()
        old_shim = (self.install_dir / "openspec").read_bytes()
        new_pro5 = GOOD_PRO5 + b"# new version\n"
        new_shim = GOOD_SHIM + b"# new shim\n"
        new_archive = make_archive(pro5=new_pro5, openspec=new_shim)
        self.serve_release("/new", archive=new_archive)
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/new",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotEqual(old_pro5, new_pro5)
        self.assertEqual((self.install_dir / "pro5").read_bytes(), new_pro5)
        self.assertEqual((self.install_dir / "openspec").read_bytes(), new_shim)
        leftovers = [p.name for p in self.install_dir.iterdir() if p.name.startswith(".pro5-install.")]
        self.assertEqual(leftovers, [])

    def test_pinned_version_and_download_url_variants(self):
        self.serve_release("/release")
        result = self.install_from_download_url(extra_env={"PRO5_VERSION": "1.0.0-test.1"})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.install_dir / "pro5").is_file())

        shutil.rmtree(self.install_dir, ignore_errors=True)
        self.fixture.requests.clear()
        self.serve_release("/releases/download/v1.0.0-test.1", archive=self.archive)
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_VERSION": "v1.0.0-test.1",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/releases/download/v1.0.0-test.1/SHA256SUMS", self.fixture.requests)
        self.assertIn("/releases/download/v1.0.0-test.1/" + ASSET, self.fixture.requests)
        self.assertTrue((self.install_dir / "pro5").is_file())

    def test_latest_prerelease_only_feed_installs_test_release(self):
        archive = self.archive
        self.serve_release("/releases/download/v1.0.0-test.1", archive=archive)
        feed = f'''<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <entry><link rel="alternate" type="text/html" href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0-test.1"/></entry>
</feed>'''
        self.fixture.route("/releases.atom", feed)
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/releases/download/v1.0.0-test.1/SHA256SUMS", self.fixture.requests)
        self.assertIn("/releases/download/v1.0.0-test.1/" + ASSET, self.fixture.requests)
        self.assertTrue((self.install_dir / "pro5").is_file())

    def test_latest_prefers_complete_stable_over_newer_prerelease(self):
        self.serve_release("/releases/download/v1.0.0", archive=self.archive)
        self.serve_release("/releases/download/v1.1.0-rc.1", archive=self.archive)
        feed = f'''<feed><entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.1.0-rc.1"/></entry>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0"/></entry></feed>'''
        self.fixture.route("/releases.atom", feed)
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/releases/download/v1.0.0/" + ASSET, self.fixture.requests)
        self.assertNotIn("/releases/download/v1.1.0-rc.1/" + ASSET, self.fixture.requests)

    def test_latest_within_tier_uses_feed_order_and_skips_404(self):
        self.serve_release("/releases/download/v1.1.0", archive=self.archive)
        self.serve_release("/releases/download/v1.0.0", archive=self.archive)
        self.fixture.route("/releases/download/v1.1.0/SHA256SUMS", b"", status=404)
        feed = '''<feed>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.1.0"/></entry>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0"/></entry>
</feed>'''
        self.fixture.route("/releases.atom", feed)
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/releases/download/v1.1.0/SHA256SUMS", self.fixture.requests)
        self.assertIn("/releases/download/v1.0.0/SHA256SUMS", self.fixture.requests)
        self.assertIn("/releases/download/v1.0.0/" + ASSET, self.fixture.requests)

    def test_latest_probe_and_feed_failures_fail_closed(self):
        feed = '''<feed><entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.1.0"/></entry>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0"/></entry></feed>'''
        for label, status in (("http500", 500), ("network", 0)):
            with self.subTest(probe=label):
                shutil.rmtree(self.install_dir, ignore_errors=True)
                self.fixture.routes.clear()
                self.fixture.requests.clear()
                self.serve_release("/releases/download/v1.0.0", archive=self.archive)
                self.fixture.route(
                    "/releases/download/v1.1.0/SHA256SUMS", b"oops" if status else b"", status=status
                )
                self.fixture.route("/releases.atom", feed)
                result = self.run_installer(
                    env={
                        "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                        "PRO5_INSTALL_DIR": str(self.install_dir),
                    }
                )
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("could not probe", result.stderr)
                self.assertNotIn("/releases/download/v1.0.0/" + ASSET, self.fixture.requests)
                self.assertFalse((self.install_dir / "pro5").exists())

        for label, status in (("http500", 500), ("network", 0)):
            with self.subTest(feed=label):
                shutil.rmtree(self.install_dir, ignore_errors=True)
                self.fixture.routes.clear()
                self.fixture.requests.clear()
                self.fixture.route("/releases.atom", b"error" if status else b"", status=status)
                result = self.run_installer(
                    env={
                        "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                        "PRO5_INSTALL_DIR": str(self.install_dir),
                    }
                )
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("could not read release feed", result.stderr)
                self.assertEqual([p for p in self.fixture.requests if "/download/" in p], [])
                self.assertFalse((self.install_dir / "pro5").exists())

    def test_latest_feed_with_no_valid_tags_fails(self):
        self.fixture.route("/releases.atom", "<feed><entry><link href='/releases/tag/not-a-tag'/></entry></feed>")
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("no valid release tags", result.stderr)
        self.assertEqual([p for p in self.fixture.requests if "/download/" in p], [])

    def test_latest_all_incomplete_has_distinct_error(self):
        self.fixture.route("/releases.atom", '''<feed>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.1.0"/></entry>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0"/></entry>
</feed>''')
        self.fixture.route("/releases/download/v1.1.0/SHA256SUMS", b"", status=404)
        self.fixture.route("/releases/download/v1.0.0/SHA256SUMS", b"", status=404)
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("found no complete release", result.stderr)
        self.assertNotIn("no valid release tags", result.stderr)

    def test_latest_within_tier_first_complete_in_feed_order(self):
        first_archive = make_archive(pro5=GOOD_PRO5 + b"# first\n", openspec=GOOD_SHIM)
        second_archive = make_archive(pro5=GOOD_PRO5 + b"# second\n", openspec=GOOD_SHIM)
        self.serve_release("/releases/download/v1.0.0", archive=first_archive)
        self.serve_release("/releases/download/v0.9.0", archive=second_archive)
        self.fixture.route("/releases.atom", '''<feed>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0"/></entry>
<entry><link href="https://github.com/teknolista/pentapro/releases/tag/v0.9.0"/></entry>
</feed>''')
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.install_dir / "pro5").read_bytes(), GOOD_PRO5 + b"# first\n")
        self.assertNotIn("/releases/download/v0.9.0/" + ASSET, self.fixture.requests)

    def test_latest_follows_redirects_with_curl_and_wget(self):
        sums = sums_line(self.archive)
        self.fixture.route("/releases/download/v1.0.0-test.1/SHA256SUMS", "/redirected/sums", status=302)
        self.fixture.route("/releases/download/v1.0.0-test.1/" + ASSET, "/redirected/archive", status=302)
        self.fixture.route("/redirected/sums", sums)
        self.fixture.route("/redirected/archive", self.archive)
        self.fixture.route(
            "/releases.atom",
            '<feed><entry><link href="https://github.com/teknolista/pentapro/releases/tag/v1.0.0-test.1"/></entry></feed>',
        )
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/redirected/sums", self.fixture.requests)
        self.assertIn("/redirected/archive", self.fixture.requests)
        self.assertEqual((self.install_dir / "pro5").read_bytes(), GOOD_PRO5)

        shutil.rmtree(self.install_dir, ignore_errors=True)
        self.fixture.requests.clear()
        no_curl = self.make_tool_bin(exclude=("curl",))
        result = self.run_installer(
            env={
                "PRO5_RELEASES_URL": f"{self.fixture.base}/releases",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            },
            path_prefix=no_curl,
            replace_path=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("/redirected/sums", self.fixture.requests)
        self.assertIn("/redirected/archive", self.fixture.requests)

    def test_checksum_and_checksum_file_failures_preserve_previous_install(self):
        self.serve_release("/release")
        ok = self.install_from_download_url()
        self.assertEqual(ok.returncode, 0, ok.stderr)
        previous_pro5 = (self.install_dir / "pro5").read_bytes()
        previous_shim = (self.install_dir / "openspec").read_bytes()

        cases = {
            "mismatch": sums_line(self.archive, ASSET).replace(sha256(self.archive), "0" * 64),
            "missing": "0" * 64 + "  other-file.tar.gz\n",
            "duplicate": sums_line(self.archive) + sums_line(self.archive),
            "malformed": "not-a-digest  pro5-linux-x64.tar.gz\n",
        }
        for label, sums in cases.items():
            with self.subTest(label):
                self.fixture.requests.clear()
                self.serve_release("/release", sums=sums)
                result = self.install_from_download_url()
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual((self.install_dir / "pro5").read_bytes(), previous_pro5)
                self.assertEqual((self.install_dir / "openspec").read_bytes(), previous_shim)

    def test_archive_member_validation_and_version_probes_fail(self):
        self.serve_release("/release")
        ok = self.install_from_download_url()
        self.assertEqual(ok.returncode, 0, ok.stderr)
        previous_pro5 = (self.install_dir / "pro5").read_bytes()
        previous_shim = (self.install_dir / "openspec").read_bytes()

        bad_archives = {
            "missing_shim": make_archive(openspec=b"", extra={"other": b"x"}),
            "extra_member": make_archive(extra={"extra.txt": b"x"}),
            "bad_pro5_version": make_archive(pro5=b"#!/bin/sh\necho wrong\n", openspec=GOOD_SHIM),
            "bad_openspec_version": make_archive(pro5=GOOD_PRO5, openspec=b"#!/bin/sh\necho 2.3.0\n"),
            "failed_pro5_probe": make_archive(pro5=b"#!/bin/sh\nexit 1\n", openspec=GOOD_SHIM),
            "failed_openspec_probe": make_archive(pro5=GOOD_PRO5, openspec=b"#!/bin/sh\nexit 1\n"),
        }
        # Build a true missing-shim archive separately.
        buffer = io.BytesIO()
        with tarfile.open(fileobj=buffer, mode="w:gz") as tar:
            info = tarfile.TarInfo("pro5")
            info.size = len(GOOD_PRO5)
            info.mode = 0o755
            tar.addfile(info, io.BytesIO(GOOD_PRO5))
        bad_archives["missing_shim"] = buffer.getvalue()
        symlink_buffer = io.BytesIO()
        with tarfile.open(fileobj=symlink_buffer, mode="w:gz") as tar:
            for name, data in (("openspec", GOOD_SHIM),):
                info = tarfile.TarInfo(name)
                info.size = len(data)
                info.mode = 0o755
                tar.addfile(info, io.BytesIO(data))
            link = tarfile.TarInfo("pro5")
            link.type = tarfile.SYMTYPE
            link.linkname = "/bin/sh"
            tar.addfile(link)
        bad_archives["symlink_member"] = symlink_buffer.getvalue()

        for label, archive in bad_archives.items():
            with self.subTest(label):
                self.fixture.routes.clear()
                self.fixture.requests.clear()
                self.serve_release("/release", archive=archive)
                result = self.install_from_download_url()
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual((self.install_dir / "pro5").read_bytes(), previous_pro5)
                self.assertEqual((self.install_dir / "openspec").read_bytes(), previous_shim)

    def test_replacement_failure_restores_previous_pair(self):
        self.serve_release("/release")
        first = self.install_from_download_url()
        self.assertEqual(first.returncode, 0, first.stderr)
        previous_pro5 = (self.install_dir / "pro5").read_bytes()
        previous_shim = (self.install_dir / "openspec").read_bytes()
        new_archive = make_archive(pro5=GOOD_PRO5 + b"# new\n", openspec=GOOD_SHIM + b"# new\n")
        self.serve_release("/new", archive=new_archive)
        fake_mv = self.root / "fakemv"
        fake_mv.mkdir()
        script = fake_mv / "mv"
        script.write_text(
            "#!/bin/sh\n"
            "for arg in \"$@\"; do\n"
            "  case \"$arg\" in\n"
            "    */unpacked/openspec) echo 'injected replacement failure' >&2; exit 1;;\n"
            "  esac\n"
            "done\n"
            "exec /usr/bin/mv \"$@\"\n"
        )
        script.chmod(0o755)
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/new",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            },
            path_prefix=fake_mv,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.install_dir / "pro5").read_bytes(), previous_pro5)
        self.assertEqual((self.install_dir / "openspec").read_bytes(), previous_shim)

    def test_fresh_partial_replacement_cleans_up_and_restore_failure_is_reported(self):
        self.serve_release("/release")
        new_archive = make_archive(pro5=GOOD_PRO5 + b"# new\n", openspec=GOOD_SHIM + b"# new\n")
        self.serve_release("/new", archive=new_archive)
        fake_mv = self.root / "fakemv-fresh"
        fake_mv.mkdir()
        script = fake_mv / "mv"
        script.write_text(
            "#!/bin/sh\n"
            "for arg in \"$@\"; do\n"
            "  case \"$arg\" in\n"
            "    */unpacked/openspec) echo 'injected replacement failure' >&2; exit 1;;\n"
            "  esac\n"
            "done\n"
            "exec /usr/bin/mv \"$@\"\n"
        )
        script.chmod(0o755)
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/new",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            },
            path_prefix=fake_mv,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.install_dir / "pro5").exists())
        self.assertFalse((self.install_dir / "openspec").exists())

        ok = self.install_from_download_url()
        self.assertEqual(ok.returncode, 0, ok.stderr)
        previous_openspec = (self.install_dir / "openspec").read_bytes()
        fake_restore = self.root / "fakemv-restore"
        fake_restore.mkdir()
        script = fake_restore / "mv"
        script.write_text(
            "#!/bin/sh\n"
            "for arg in \"$@\"; do\n"
            "  case \"$arg\" in\n"
            "    */unpacked/openspec|*/backup/pro5) echo 'injected mv failure' >&2; exit 1;;\n"
            "  esac\n"
            "done\n"
            "exec /usr/bin/mv \"$@\"\n"
        )
        script.chmod(0o755)
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/new",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            },
            path_prefix=fake_restore,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("restoring previous installation failed", result.stderr)
        self.assertEqual((self.install_dir / "openspec").read_bytes(), previous_openspec)

    def test_non_regular_existing_targets_are_refused(self):
        self.install_dir.mkdir(parents=True, exist_ok=True)
        outside = self.root / "outside"
        outside.write_bytes(b"outside bytes")
        (self.install_dir / "pro5").symlink_to(outside)
        (self.install_dir / "openspec").write_bytes(b"old shim")
        self.serve_release("/release")
        result = self.install_from_download_url()
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.install_dir / "pro5").is_symlink())
        self.assertEqual(outside.read_bytes(), b"outside bytes")
        self.assertEqual((self.install_dir / "openspec").read_bytes(), b"old shim")

        (self.install_dir / "pro5").unlink()
        (self.install_dir / "pro5").mkdir()
        result = self.install_from_download_url()
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.install_dir / "pro5").is_dir())
        self.assertEqual((self.install_dir / "openspec").read_bytes(), b"old shim")

    def test_malformed_version_and_unsafe_urls_refused_before_requests(self):
        self.serve_release("/release")
        port = self.fixture.port
        bad_envs = [
            {"PRO5_VERSION": "1.0"},
            {"PRO5_VERSION": "latest "},
            {"PRO5_VERSION": "v1.0.0+build"},
            {"PRO5_VERSION": "v1.0.0-"},
            {"PRO5_VERSION": "v1.0.0-a..b"},
            {"PRO5_VERSION": "v1.0.0/a"},
            {"PRO5_VERSION": "v1.0.0 beta"},
            {"PRO5_VERSION": "v1.0.0\nevil"},
            {"PRO5_VERSION": "v1.0.0\t"},
            {"PRO5_RELEASES_URL": "http://example.com/releases"},
            {"PRO5_RELEASES_URL": "ftp://localhost/releases"},
            {"PRO5_RELEASES_URL": "https://user@example.com/releases"},
            {"PRO5_RELEASES_URL": "http://127.0.0.1:abc/releases"},
            {"PRO5_RELEASES_URL": "http://localhost.evil.example/releases"},
            {"PRO5_RELEASES_URL": "http://localhost@evil.example/releases"},
            {"PRO5_RELEASES_URL": f"http://127.0.0.1:{port}:{port}/releases"},
            {"PRO5_DOWNLOAD_URL": "http://example.com/release"},
            {"PRO5_DOWNLOAD_URL": "http://127.0.0.1:99999/release"},
            {"PRO5_DOWNLOAD_URL": f"http://127.0.0.1:{port}/release\nevil"},
            {"PRO5_DOWNLOAD_URL": f"http://127.0.0.1:{port}/release\u000b"},
        ]
        for extra in bad_envs:
            with self.subTest(extra):
                self.fixture.requests.clear()
                env = {
                    "PRO5_DOWNLOAD_URL": f"{self.fixture.base}/release",
                    "PRO5_INSTALL_DIR": str(self.install_dir),
                }
                env.update(extra)
                result = self.run_installer(env=env)
                self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(self.fixture.requests, [])
                self.assertFalse((self.install_dir / "pro5").exists())

    def test_loopback_hosts_allowed(self):
        self.serve_release("/release")
        port = self.fixture.port
        for host in ("127.0.0.1", "localhost"):
            with self.subTest(host):
                shutil.rmtree(self.install_dir, ignore_errors=True)
                self.fixture.requests.clear()
                result = self.run_installer(
                    env={
                        "PRO5_DOWNLOAD_URL": f"http://{host}:{port}/release",
                        "PRO5_INSTALL_DIR": str(self.install_dir),
                    }
                )
                self.assertEqual(result.returncode, 0, result.stderr)

        shutil.rmtree(self.install_dir, ignore_errors=True)
        v6 = FixtureServer(ipv6=True)
        self.addCleanup(v6.close)
        v6.route(f"/release/{ASSET}", self.archive)
        v6.route(f"/release/SHA256SUMS", sums_line(self.archive))
        result = self.run_installer(
            env={
                "PRO5_DOWNLOAD_URL": f"{v6.base}/release",
                "PRO5_INSTALL_DIR": str(self.install_dir),
            }
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.install_dir / "pro5").is_file())

    def test_unsupported_os_arch_and_musl_refused_without_requests(self):
        self.serve_release("/release")
        fake = self.root / "fakehost"
        fake.mkdir()
        variants = [
            ("darwin", {"uname": "#!/bin/sh\ncase \"$1\" in -s) echo Darwin;; -m) echo x86_64;; esac\n"}),
            ("arm64", {"uname": "#!/bin/sh\ncase \"$1\" in -s) echo Linux;; -m) echo aarch64;; esac\n"}),
            (
                "musl",
                {
                    "getconf": "#!/bin/sh\nexit 1\n",
                    "ldd": "#!/bin/sh\necho 'musl libc (x86_64)'\nexit 0\n",
                },
            ),
            (
                "unknown-libc",
                {
                    "getconf": "#!/bin/sh\nexit 1\n",
                    "ldd": "#!/bin/sh\necho 'uClibc 1.0'\nexit 0\n",
                },
            ),
        ]
        for label, overrides in variants:
            with self.subTest(label):
                shutil.rmtree(fake, ignore_errors=True)
                fake.mkdir()
                for name, content in overrides.items():
                    (fake / name).write_text(content)
                    (fake / name).chmod(0o755)
                self.fixture.requests.clear()
                result = self.install_from_download_url(path_prefix=fake)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(self.fixture.requests, [])
                self.assertFalse((self.install_dir / "pro5").exists())
                if label in ("musl", "unknown-libc"):
                    self.assertIn("glibc", result.stderr)

    def test_tool_fallbacks_and_missing_tool_failure(self):
        self.serve_release("/release")
        no_curl = self.make_tool_bin(exclude=("curl",))
        result = self.install_from_download_url(path_prefix=no_curl, replace_path=True)
        self.assertEqual(result.returncode, 0, result.stderr)

        shutil.rmtree(self.install_dir, ignore_errors=True)
        no_sha256sum = self.make_tool_bin(exclude=("sha256sum", "curl"))
        result = self.install_from_download_url(path_prefix=no_sha256sum, replace_path=True)
        self.assertEqual(result.returncode, 0, result.stderr)

        shutil.rmtree(self.install_dir, ignore_errors=True)
        no_checksum = self.make_tool_bin(exclude=("sha256sum", "shasum", "curl"))
        result = self.install_from_download_url(path_prefix=no_checksum, replace_path=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("sha256sum", result.stderr)
        self.assertIn("shasum", result.stderr)
        self.assertFalse((self.install_dir / "pro5").exists())

        shutil.rmtree(self.install_dir, ignore_errors=True)
        no_downloader = self.make_tool_bin(exclude=("curl", "wget"))
        result = self.install_from_download_url(path_prefix=no_downloader, replace_path=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("curl", result.stderr)
        self.assertIn("wget", result.stderr)
        self.assertFalse((self.install_dir / "pro5").exists())


if __name__ == "__main__":
    unittest.main()
