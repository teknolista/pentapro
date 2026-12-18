//! I16 OpenSpec repository-backed preset collections (download/cache, add,
//! update, command-scoped preparation, extract and security/error behavior).
#![cfg(not(windows))]

use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn git_command(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Preset Tester")
        .env("GIT_AUTHOR_EMAIL", "tester@example.com")
        .env("GIT_COMMITTER_NAME", "Preset Tester")
        .env("GIT_COMMITTER_EMAIL", "tester@example.com")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_SSH_COMMAND")
        .args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn git_ok(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> String {
    let out = git_command(dir, args, envs);
    assert!(
        out.status.success(),
        "git {:?} failed: {}{}",
        args,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

struct Temp {
    root: PathBuf,
    host: PathBuf,
    fake_bin: PathBuf,
    empty_bin: PathBuf,
    fake_ssh: PathBuf,
    connections: PathBuf,
    empty_config: PathBuf,
}

impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pentapro-i16-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        let root = fs::canonicalize({
            fs::create_dir_all(root.join("home")).unwrap();
            fs::create_dir_all(root.join("project")).unwrap();
            fs::create_dir_all(root.join("host")).unwrap();
            fs::create_dir_all(root.join("fakebin")).unwrap();
            fs::create_dir_all(root.join("emptybin")).unwrap();
            root.clone()
        })
        .unwrap();
        let empty_config = root.join("gitconfig-empty");
        fs::write(&empty_config, "").unwrap();
        let connections = root.join("connections.log");
        let fake_ssh = root.join("fake-ssh.sh");
        fs::write(
            &fake_ssh,
            r#"#!/bin/sh
LOG="${FAKE_SSH_LOG:?}"
printf '%s\n' "$*" >> "$LOG"
if [ -n "${FAKE_SSH_EDIT_FILE:-}" ] && [ ! -f "$LOG.edit-done" ]; then
  : > "$LOG.edit-done"
  if [ -n "${FAKE_SSH_EDIT_SOURCE:-}" ]; then cp "$FAKE_SSH_EDIT_SOURCE" "$FAKE_SSH_EDIT_FILE"; fi
  if [ -n "${FAKE_SSH_EDIT_APPEND:-}" ]; then printf '%s\n' "$FAKE_SSH_EDIT_APPEND" >> "$FAKE_SSH_EDIT_FILE"; fi
fi
case "${FAKE_SSH_FAILURE:-}" in
  offline) echo "ssh: Could not resolve hostname git.example.com: nodename nor servname provided" >&2; exit 255;;
  denied) echo "git@git.example.com: Permission denied (publickey)." >&2; exit 255;;
  *) ;;
esac
cmd=""
for arg in "$@"; do cmd="$arg"; done
case "$cmd" in
  git-upload-pack\ *) repo=${cmd#git-upload-pack } ;;
  *) echo "ERROR: unsupported ssh command" >&2; exit 1;;
esac
repo=$(printf '%s' "$repo" | sed "s/^'//; s/'$//; s#^/##")
dir="$FAKE_SSH_ROOT/$repo"
if [ ! -d "$dir" ] && [ -d "$dir.git" ]; then dir="$dir.git"; fi
if [ ! -d "$dir" ]; then echo "ERROR: Repository not found." >&2; exit 128; fi
exec git upload-pack "$dir"
"#,
        )
        .unwrap();
        fs::set_permissions(&fake_ssh, fs::Permissions::from_mode(0o755)).unwrap();
        let fake_git = root.join("fakebin/git");
        fs::write(
            &fake_git,
            r#"#!/bin/sh
LOG="${FAKE_GIT_LOG:?}"
{
  printf 'ARGS'
  for arg in "$@"; do printf '\t%s' "$arg"; done
  printf '\n'
  printf 'CWD=%s\n' "$PWD"
  printf 'ENV GIT_TERMINAL_PROMPT=%s\n' "${GIT_TERMINAL_PROMPT-<unset>}"
  printf 'ENV GCM_INTERACTIVE=%s\n' "${GCM_INTERACTIVE-<unset>}"
  printf 'ENV GIT_ASKPASS=%s\n' "${GIT_ASKPASS-<unset>}"
  printf 'ENV GIT_ALLOW_PROTOCOL=%s\n' "${GIT_ALLOW_PROTOCOL-<unset>}"
  printf 'ENV GIT_LFS_SKIP_SMUDGE=%s\n' "${GIT_LFS_SKIP_SMUDGE-<unset>}"
  printf 'ENV LC_ALL=%s\n' "${LC_ALL-<unset>}"
  printf 'ENV LANGUAGE=%s\n' "${LANGUAGE-<unset>}"
  printf 'ENV GIT_SSH_COMMAND=%s\n' "${GIT_SSH_COMMAND-<unset>}"
  printf 'ENV GIT_DIR=%s\n' "${GIT_DIR-<unset>}"
  printf 'ENV GIT_WORK_TREE=%s\n' "${GIT_WORK_TREE-<unset>}"
} >> "$LOG"
cmd=""
skip=0
for arg in "$@"; do
  if [ "$skip" = 1 ]; then skip=0; continue; fi
  if [ "$arg" = "-c" ]; then skip=1; continue; fi
  if [ -z "$cmd" ]; then cmd="$arg"; fi
done
mode="${FAKE_GIT_MODE:-success}"
if [ "$mode" = offline ] && [ "$cmd" != config ]; then
  echo "fatal: unable to access 'https://user:s3cret@github.com/acme/presets/': Could not resolve host: github.com" >&2
  exit 128
fi
if [ "$mode" = denied ] && [ "$cmd" != config ]; then
  echo "git@github.com: Permission denied (publickey)." >&2
  echo "fatal: Could not read from remote repository." >&2
  exit 128
fi
if [ "$mode" = no_such ] && [ "$cmd" != config ]; then
  echo "fatal: remote error: upload-pack: not our ref ${FAKE_GIT_SHA:-abc}" >&2
  exit 128
fi
if [ "$mode" = empty_error ] && [ "$cmd" != config ]; then
  exit 1
fi
if [ "$mode" = other_error ] && [ "$cmd" = fetch ]; then
  echo "fatal: unexpected transport problem" >&2
  exit 128
fi
if [ "$mode" = first_no_such ] && [ "$cmd" = fetch ]; then
  countfile="$LOG.fetch-count"
  count=0
  [ -f "$countfile" ] && count=$(cat "$countfile")
  count=$((count+1))
  printf '%s' "$count" > "$countfile"
  if [ "$count" = 1 ]; then
    echo "fatal: remote error: upload-pack: not our ref ${FAKE_GIT_SHA:-abc}" >&2
    exit 128
  fi
fi
if [ "$mode" = cat_fail ] && [ "$cmd" = cat-file ]; then
  echo "fatal: bad object ${FAKE_GIT_SHA:-abc}" >&2
  exit 128
fi
if [ "$mode" = cat_fail ] && [ "$cmd" = fetch ]; then
  countfile="$LOG.fetch-count"
  count=0
  [ -f "$countfile" ] && count=$(cat "$countfile")
  count=$((count+1))
  printf '%s' "$count" > "$countfile"
  if [ "$count" = 1 ]; then
    echo "fatal: remote error: upload-pack: not our ref ${FAKE_GIT_SHA:-abc}" >&2
    exit 128
  fi
fi
if [ "$mode" = ls_then_fetch_offline ]; then
  if [ "$cmd" = ls-remote ]; then
    printf '%s\tHEAD\n' "${FAKE_GIT_REMOTE_SHA:-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb}"
    exit 0
  fi
  if [ "$cmd" = fetch ]; then
    echo "fatal: unable to access 'https://github.com/acme/presets/': Could not resolve host: github.com" >&2
    exit 128
  fi
fi
if [ "$mode" = ls_empty ] && [ "$cmd" = ls-remote ]; then
  exit 0
fi
case "$cmd" in
  config) printf '%s\n' "${FAKE_GIT_SSH_OUTPUT:-}"; exit 0;;
  ls-remote) printf '%s\tHEAD\n' "${FAKE_GIT_REMOTE_SHA:-0123456789abcdef0123456789abcdef01234567}"; exit 0;;
  checkout)
    if [ -n "${FAKE_GIT_CREATE:-}" ]; then
      mkdir -p presets
      printf '%s' "$FAKE_GIT_CREATE" > presets/strict.yaml
    fi
    exit 0;;
  init|fetch|cat-file) exit 0;;
  *) exit 0;;
esac
"#,
        )
        .unwrap();
        fs::set_permissions(&fake_git, fs::Permissions::from_mode(0o755)).unwrap();
        Self {
            root: root.clone(),
            host: root.join("host"),
            fake_bin: root.join("fakebin"),
            empty_bin: root.join("emptybin"),
            fake_ssh,
            connections,
            empty_config,
        }
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }
    fn home(&self) -> PathBuf {
        self.root.join("home")
    }
    fn data(&self) -> PathBuf {
        self.root.join("data")
    }
    fn config_path(&self) -> PathBuf {
        self.project().join("openspec/config.yaml")
    }

    fn run_env(
        &self,
        cwd: &Path,
        args: &[&str],
        envs: &[(&str, &str)],
        removes: &[&str],
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(cwd)
            .stdin(Stdio::null())
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env("XDG_DATA_HOME", self.data())
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("GIT_CONFIG_GLOBAL", &self.empty_config)
            .env("GIT_CONFIG_SYSTEM", &self.empty_config)
            .env("GIT_SSH_COMMAND", &self.fake_ssh)
            .env("GIT_SSH_VARIANT", "ssh")
            .env("FAKE_SSH_ROOT", &self.host)
            .env("FAKE_SSH_LOG", &self.connections)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .env_remove("GIT_ALTERNATE_OBJECT_DIRECTORIES")
            .env_remove("GIT_COMMON_DIR")
            .args(args);
        for key in removes {
            command.env_remove(key);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_env(&self.project(), args, &[], &[])
    }

    fn run_with(&self, args: &[&str], envs: &[(&str, &str)], removes: &[&str]) -> Output {
        self.run_env(&self.project(), args, envs, removes)
    }

    fn config(&self, body: &str) {
        fs::create_dir_all(self.project().join("openspec")).unwrap();
        fs::write(self.config_path(), body).unwrap();
    }

    fn config_text(&self) -> String {
        fs::read_to_string(self.config_path()).unwrap()
    }

    fn change_with_meta(&self, id: &str, metadata: Option<&str>) {
        let dir = self.project().join("openspec/changes").join(id);
        fs::create_dir_all(&dir).unwrap();
        if let Some(metadata) = metadata {
            fs::write(dir.join(".openspec.yaml"), metadata).unwrap();
        }
        fs::write(dir.join("proposal.md"), "# Proposal\n").unwrap();
        fs::write(dir.join("tasks.md"), "# Tasks\n\n- [ ] 1. Do it\n").unwrap();
    }

    fn collection(&self, name: &str) -> PathBuf {
        let dir = self.project().join("collections").join(name);
        fs::create_dir_all(dir.join("presets")).unwrap();
        dir
    }

    fn preset(&self, collection: &Path, name: &str, body: &str) {
        fs::write(
            collection.join("presets").join(format!("{name}.yaml")),
            body,
        )
        .unwrap();
    }

    fn url(&self, repo: &str) -> String {
        format!("git@git.example.com:{repo}.git")
    }

    fn repo_dir(&self, repo: &str) -> PathBuf {
        self.host.join(format!("{repo}.git"))
    }

    fn commit_files(&self, repo: &str, files: &[(&str, Option<&str>)]) -> String {
        let dir = self.repo_dir(repo);
        fs::create_dir_all(&dir).unwrap();
        if !dir.join(".git").exists() {
            git_ok(&dir, &["init", "--quiet", "--initial-branch=main"], &[]);
        }
        for (name, content) in files {
            let path = dir.join(name);
            match content {
                None => {
                    let _ = fs::remove_file(&path);
                }
                Some(content) => {
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    fs::write(&path, content).unwrap();
                }
            }
        }
        git_ok(&dir, &["add", "--all"], &[]);
        git_ok(
            &dir,
            &["commit", "--quiet", "--allow-empty", "--message=Update"],
            &[],
        );
        git_ok(&dir, &["rev-parse", "HEAD"], &[]).trim().to_owned()
    }

    fn commit(&self, repo: &str, files: &[(&str, &str)]) -> String {
        let converted: Vec<(&str, Option<&str>)> = files
            .iter()
            .map(|(name, content)| (*name, Some(*content)))
            .collect();
        self.commit_files(repo, &converted)
    }

    fn commit_all(&self, repo: &str) -> String {
        let dir = self.repo_dir(repo);
        git_ok(&dir, &["add", "--all"], &[]);
        git_ok(
            &dir,
            &["commit", "--quiet", "--allow-empty", "--message=Update"],
            &[],
        );
        git_ok(&dir, &["rev-parse", "HEAD"], &[]).trim().to_owned()
    }

    fn commit_sha256(&self, repo: &str, files: &[(&str, &str)]) -> String {
        let dir = self.repo_dir(repo);
        fs::create_dir_all(&dir).unwrap();
        git_ok(
            &dir,
            &[
                "init",
                "--quiet",
                "--initial-branch=main",
                "--object-format=sha256",
            ],
            &[],
        );
        for (name, content) in files {
            let path = dir.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, content).unwrap();
        }
        git_ok(&dir, &["add", "--all"], &[]);
        git_ok(
            &dir,
            &["commit", "--quiet", "--allow-empty", "--message=Update"],
            &[],
        );
        git_ok(&dir, &["rev-parse", "HEAD"], &[]).trim().to_owned()
    }

    fn connections(&self) -> usize {
        fs::read_to_string(&self.connections)
            .map(|text| text.lines().filter(|line| !line.is_empty()).count())
            .unwrap_or(0)
    }

    fn cache_root(&self, repo_url: &str) -> PathBuf {
        let cleaned = repo_url.trim().trim_end_matches('/');
        let cleaned = cleaned.strip_suffix(".git").unwrap_or(cleaned);
        let name = cleaned
            .rsplit(['/', ':'])
            .find(|part| !part.is_empty())
            .unwrap_or("presets")
            .chars()
            .map(|ch| {
                if ch.is_alphanumeric() || matches!(ch, '_' | '.' | '-') {
                    ch
                } else {
                    '-'
                }
            })
            .take(40)
            .collect::<String>();
        let digest = Sha256::digest(repo_url.as_bytes());
        let hash: String = format!("{digest:x}").chars().take(12).collect();
        self.data()
            .join("openspec/presets")
            .join(format!("{name}-{hash}"))
    }

    fn cache_dir(&self, repo_url: &str, sha: &str) -> PathBuf {
        self.cache_root(repo_url).join(sha)
    }

    fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, current: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let kind = entry.file_type().unwrap();
                if kind.is_dir() {
                    walk(base, &path, out);
                } else if kind.is_file() {
                    out.insert(
                        path.strip_prefix(base)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                        fs::read(&path).unwrap_or_default(),
                    );
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.project(), &self.project(), &mut out);
        out
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON ({error}); stdout={:?} stderr={:?}",
            text(out),
            stderr(out)
        )
    })
}

const PRESET: &str = "schema: spec-driven\n";

fn repo_link(repo: &str, sha: &str, use_: &[&str]) -> String {
    format!(
        "presets:\n  - repo: {repo}\n    sha: {sha}\n    use: [{}]\n",
        use_.join(", ")
    )
}

#[test]
fn download_cache_reuse_offline_cleanup_and_notice() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", "schema: spec-driven\n"),
            ("README.md", "hi\n"),
        ],
    );
    let folder = t.collection("unused");
    t.preset(&folder, "strict", PRESET);
    t.config("schema: spec-driven\n");
    let out = t.run(&["compat", "openspec", "preset", "add", "strict", &repo]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!(
            "Linked strict from {repo} at {sha}.\nNew changes now use the preset strict instead of the schema spec-driven.\n"
        )
    );
    assert!(stderr(&out).contains(&format!("Downloading the preset collection {repo}...")));
    let dir = t.cache_dir(&repo, &sha);
    assert!(dir.is_dir(), "{}", dir.display());
    assert!(
        fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .all(|entry| entry.file_name() != ".git")
    );
    assert_eq!(
        fs::read_to_string(dir.join("presets/strict.yaml")).unwrap(),
        "schema: spec-driven\n"
    );
    assert_eq!(
        t.config_text(),
        format!(
            "presets:\n  - repo: {repo}\n    sha: {sha}\n    use: [strict]\n\nschema: spec-driven\n"
        )
    );
    let connections = t.connections();
    assert!(connections > 0);
    let config_before = t.config_text();

    // Cached: offline and network failure do not spawn Git or change config.
    let out = t.run_with(
        &["compat", "openspec", "status", "--json"],
        &[("FAKE_SSH_FAILURE", "offline")],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(t.connections(), connections);
    assert_eq!(t.config_text(), config_before);

    // Missing cache: implicit preparation downloads once, leaving a killed
    // sibling temp directory untouched.
    let leftover = t.cache_root(&repo).join(".tmp-killed");
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("half.txt"), "x").unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let out = t.run(&["compat", "openspec", "list"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(stderr(&out).contains(&format!("Downloading the preset collection {repo}...")));
    assert!(leftover.join("half.txt").is_file());
    assert!(
        fs::read_dir(t.cache_root(&repo))
            .unwrap()
            .flatten()
            .all(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                !name.starts_with(".tmp-") || name == ".tmp-killed"
            })
    );

    // Failure with a known commit: notice in human mode, JSON purity, exact
    // error/fix and unchanged project tree.
    fs::remove_dir_all(&dir).unwrap();
    let before = t.snapshot();
    let out = t.run_with(
        &["compat", "openspec", "list"],
        &[("FAKE_SSH_FAILURE", "offline")],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains(&format!("Downloading the preset collection {repo}...")));
    assert!(err.contains(&format!("Couldn't download the preset collection {repo}:")));
    assert!(err.contains("can't reach its git host"));
    assert!(
        err.contains(
            "Run openspec list somewhere with internet access, such as your own terminal. Or clone the repo yourself, and in openspec/config.yaml replace repo and sha with path."
        ),
        "{err}"
    );
    assert_eq!(t.snapshot(), before);

    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[("FAKE_SSH_FAILURE", "offline")],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_download_failed");
    assert_eq!(value["status"][0]["target"], "preset");
    assert!(
        value["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("replace repo and sha with path")
    );
    assert_eq!(t.snapshot(), before);
}

#[test]
fn concurrent_downloads_and_sha256_object_format() {
    let t = Arc::new(Temp::new());
    let repo = t.url("acme/presets");
    let sha = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let leftover = t.cache_root(&repo).join(".tmp-killed");
    fs::create_dir_all(&leftover).unwrap();
    let mut handles = Vec::new();
    for _ in 0..3 {
        let temp = Arc::clone(&t);
        handles.push(thread::spawn(move || {
            temp.run(&["compat", "openspec", "list", "--json"])
        }));
    }
    for handle in handles {
        let out = handle.join().unwrap();
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    }
    let dir = t.cache_dir(&repo, &sha);
    assert!(dir.is_dir());
    assert_eq!(
        fs::read_to_string(dir.join("presets/strict.yaml")).unwrap(),
        PRESET
    );
    let leftovers: Vec<String> = fs::read_dir(t.cache_root(&repo))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".tmp-"))
        .collect();
    assert_eq!(leftovers, vec![".tmp-killed".to_owned()]);

    // A 64-hex commit uses the SHA-256 object format and a 64-hex cache folder.
    let t2 = Temp::new();
    let sha256 = t2.commit_sha256("acme/sha-presets", &[("presets/strict.yaml", PRESET)]);
    assert_eq!(sha256.len(), 64);
    let repo2 = t2.url("acme/sha-presets");
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &sha256, &["strict"])
    ));
    let out = t2.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(t2.cache_dir(&repo2, &sha256).is_dir());
}

#[test]
fn real_git_line_endings_hooks_and_long_paths() {
    let t = Temp::new();
    let hooks = t.root.join("hooks");
    fs::create_dir_all(&hooks).unwrap();
    let ran = t.root.join("hook-ran");
    let hook = hooks.join("post-checkout");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\ntouch '{}'\n",
            ran.display().to_string().replace('\'', "'\\''")
        ),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let gitconfig = t.root.join("gitconfig-custom");
    fs::write(
        &gitconfig,
        format!(
            "[core]\n\tautocrlf = true\n\teol = crlf\n\thooksPath = {}\n",
            hooks.display()
        ),
    )
    .unwrap();
    let long_name = format!(
        "{}{}{}{}",
        "long-folder-name-".repeat(5),
        "/",
        "another-long-folder-name-".repeat(5),
        "/template.md"
    );
    let sha = t.commit(
        "acme/presets",
        &[
            (".gitattributes", "* text=auto\n"),
            ("presets/strict.yaml", "schema: spec-driven\ncontext: a\n"),
            (&long_name, "x"),
        ],
    );
    let repo = t.url("acme/presets");
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[("GIT_CONFIG_GLOBAL", gitconfig.to_str().unwrap())],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let dir = t.cache_dir(&repo, &sha);
    let preset = fs::read_to_string(dir.join("presets/strict.yaml")).unwrap();
    assert_eq!(preset, "schema: spec-driven\ncontext: a\n");
    assert!(!preset.contains('\r'));
    assert!(!ran.exists(), "user post-checkout hook ran");
    let long_file = dir.join(&long_name);
    assert!(long_file.to_string_lossy().len() > 260);
    assert_eq!(fs::read_to_string(long_file).unwrap(), "x");
}

#[test]
fn fake_git_profile_argv_env_and_fallback_fetch() {
    let t = Temp::new();
    let log = t.root.join("fake-git.log");
    let path_value = format!("{}:/usr/bin:/bin", t.fake_bin.display());
    let mode = "success";
    let log_value = log.to_str().unwrap();
    t.config("schema: spec-driven\n");
    let out = t.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "strict",
            "https://github.com/acme/presets",
        ],
        &[
            ("PATH", &path_value),
            ("FAKE_GIT_LOG", log_value),
            ("FAKE_GIT_MODE", mode),
            ("FAKE_GIT_CREATE", PRESET),
            (
                "FAKE_GIT_REMOTE_SHA",
                "0123456789abcdef0123456789abcdef01234567",
            ),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let calls = fs::read_to_string(&log).unwrap();
    let records: Vec<&str> = calls
        .split("ARGS")
        .filter(|block| !block.trim().is_empty())
        .collect();
    assert_eq!(records.len(), 4, "{calls}");
    for block in &records {
        assert!(block.contains("ENV GIT_TERMINAL_PROMPT=0"), "{block}");
        assert!(block.contains("ENV GCM_INTERACTIVE=never"), "{block}");
        assert!(block.contains("ENV GIT_ASKPASS=\n"), "{block}");
        assert!(
            block.contains("ENV GIT_ALLOW_PROTOCOL=https:ssh"),
            "{block}"
        );
        assert!(block.contains("ENV GIT_LFS_SKIP_SMUDGE=1"), "{block}");
        assert!(block.contains("ENV LC_ALL=C"), "{block}");
        assert!(block.contains("ENV LANGUAGE=C"), "{block}");
        assert!(block.contains("ENV GIT_DIR=<unset>"), "{block}");
        assert!(block.contains("ENV GIT_WORK_TREE=<unset>"), "{block}");
        assert!(block.contains("\t-c\tcore.askPass=\t"), "{block}");
        assert!(block.contains("\t-c\tcore.fsmonitor=false"), "{block}");
        assert!(block.contains("\t-c\tsubmodule.recurse=false"), "{block}");
        assert!(block.contains("\t-c\tcore.autocrlf=false"), "{block}");
        assert!(block.contains("\t-c\tcore.eol=lf"), "{block}");
        assert!(block.contains("\t-c\tcore.longpaths=true"), "{block}");
        assert!(block.contains("\t-c\tgc.auto=0"), "{block}");
        assert!(block.contains("\t-c\tmaintenance.auto=false"), "{block}");
        let hooks_line = block
            .lines()
            .find(|line| line.starts_with("ARGS") || line.contains("core.hooksPath="))
            .unwrap_or("");
        let _ = hooks_line;
    }
    assert!(calls.contains("\tinit\t--quiet\t--template="), "{calls}");
    assert!(
        calls.contains(
            "\tfetch\t--quiet\t--no-tags\t--no-recurse-submodules\t--depth=1\t--\thttps://github.com/acme/presets\t0123456789abcdef0123456789abcdef01234567"
        ),
        "{calls}"
    );
    assert!(
        calls.contains("\tcheckout\t--quiet\t--detach\t0123456789abcdef0123456789abcdef01234567"),
        "{calls}"
    );
    assert!(
        calls.contains("\tls-remote\t--\thttps://github.com/acme/presets\tHEAD"),
        "{calls}"
    );

    // SSH repository: raw config query (no -c args), configured command gets
    // BatchMode appended, and first fetch failure falls back to a full fetch.
    let t2 = Temp::new();
    let log2 = t2.root.join("fake-git2.log");
    let path2 = format!("{}:/usr/bin:/bin", t2.fake_bin.display());
    t2.config("schema: spec-driven\n");
    let out = t2.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "strict",
            "ssh://git@github.com/acme/presets",
        ],
        &[
            ("PATH", &path2),
            ("FAKE_GIT_LOG", log2.to_str().unwrap()),
            ("FAKE_GIT_MODE", "first_no_such"),
            ("FAKE_GIT_CREATE", PRESET),
            ("FAKE_GIT_SSH_OUTPUT", "ssh -i key"),
            (
                "FAKE_GIT_REMOTE_SHA",
                "0123456789abcdef0123456789abcdef01234567",
            ),
        ],
        &["GIT_SSH_COMMAND", "GIT_SSH"],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let calls2 = fs::read_to_string(&log2).unwrap();
    let blocks: Vec<&str> = calls2
        .split("ARGS")
        .filter(|block| !block.trim().is_empty())
        .collect();
    assert_eq!(blocks.len(), 8, "{calls2}");
    for index in [0usize, 2usize] {
        assert!(
            blocks[index].starts_with("\tconfig\t--get\tcore.sshCommand\n"),
            "{calls2}"
        );
        assert!(!blocks[index].contains("\t-c\t"), "{calls2}");
    }
    for index in [0usize, 2usize] {
        assert!(blocks[index].contains("ENV GIT_SSH_COMMAND=<unset>"));
    }
    for index in [1usize, 3, 4, 5, 6, 7] {
        assert!(
            blocks[index].contains("ENV GIT_SSH_COMMAND=ssh -i key -o BatchMode=yes"),
            "{}",
            blocks[index]
        );
    }
    let fetch_lines: Vec<&str> = blocks
        .iter()
        .map(|block| block.lines().next().unwrap_or(""))
        .filter(|args| args.contains("\tfetch\t"))
        .collect();
    assert_eq!(fetch_lines.len(), 2, "{calls2}");
    assert!(fetch_lines[0].contains("--depth=1"));
    assert!(!fetch_lines[1].contains("--depth=1"));
    assert!(calls2.contains("\tcat-file\t-e\t0123456789abcdef0123456789abcdef01234567^{commit}"));
}

#[test]
fn fake_git_error_matrix_and_missing_git() {
    let t = Temp::new();
    let repo = "https://github.com/acme/presets";
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let log = t.root.join("fake-git-errors.log");
    let path = format!("{}:/usr/bin:/bin", t.fake_bin.display());
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(repo, sha, &["strict"])
    ));
    let before = t.snapshot();

    // Offline: human notice + redacted reason + known-SHA fix; JSON pure.
    let out = t.run_with(
        &["compat", "openspec", "list"],
        &[
            ("PATH", &path),
            ("FAKE_GIT_LOG", log.to_str().unwrap()),
            ("FAKE_GIT_MODE", "offline"),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains(&format!("Downloading the preset collection {repo}...")));
    assert!(err.contains("can't reach its git host"));
    assert!(err.contains("https://github.com/acme/presets"));
    assert!(!err.contains("s3cret"), "{err}");
    assert!(err.contains("Run openspec list somewhere with internet access"));
    assert_eq!(t.snapshot(), before);

    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[
            ("PATH", &path),
            ("FAKE_GIT_LOG", log.to_str().unwrap()),
            ("FAKE_GIT_MODE", "offline"),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_download_failed");
    assert_eq!(value["status"][0]["target"], "preset");
    assert!(!value.to_string().contains("s3cret"));

    // Denied and generic/empty-error classification.
    for (mode, expected) in [
        ("denied", "Permission denied (publickey)"),
        ("empty_error", "Command failed: git"),
        ("other_error", "unexpected transport problem"),
    ] {
        let out = t.run_with(
            &["compat", "openspec", "list"],
            &[
                ("PATH", &path),
                ("FAKE_GIT_LOG", log.to_str().unwrap()),
                ("FAKE_GIT_MODE", mode),
            ],
            &["GIT_SSH_COMMAND"],
        );
        assert_eq!(out.status.code(), Some(1), "{mode}");
        let err = stderr(&out);
        assert!(err.contains(expected), "{mode}: {err}");
        assert!(
            err.contains(
                "Fix: Check the URL, and that you can clone the repo with Git on this machine."
            ),
            "{mode}: {err}"
        );
    }

    // No-such-commit with known SHA.
    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[
            ("PATH", &path),
            ("FAKE_GIT_LOG", log.to_str().unwrap()),
            ("FAKE_GIT_MODE", "no_such"),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_commit_missing");
    assert_eq!(value["status"][0]["target"], "preset");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains(&format!("doesn't have the commit {sha}"))
    );
    assert!(
        value["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("Move to its latest commit with: openspec preset update")
    );

    // Fallback fetch + cat-file failure preserves the original missing-commit error.
    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[
            ("PATH", &path),
            ("FAKE_GIT_LOG", log.to_str().unwrap()),
            ("FAKE_GIT_MODE", "cat_fail"),
            ("FAKE_GIT_SHA", sha),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_commit_missing");

    // Latest lookup with no commits on default branch.
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link("https://github.com/acme/other", sha, &["strict"])
    ));
    // Use preset add (new repo -> ls-remote) to exercise latest lookup.
    t.config("schema: spec-driven\n");
    let out = t.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "strict",
            "https://github.com/acme/other",
        ],
        &[
            ("PATH", &path),
            ("FAKE_GIT_LOG", log.to_str().unwrap()),
            ("FAKE_GIT_MODE", "ls_empty"),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("it has no commits on its default branch"));

    // Missing Git.
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(repo, sha, &["strict"])
    ));
    let out = t.run_with(
        &["compat", "openspec", "list", "--json"],
        &[("PATH", t.empty_bin.to_str().unwrap())],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_download_failed");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Git isn't installed.")
    );
    assert!(
        value["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("Install Git: https://git-scm.com/downloads")
    );

    // Data directory write failure (non-root).
    if unsafe { libc::geteuid() } != 0 {
        let t3 = Temp::new();
        let repo3 = "https://github.com/acme/presets";
        let sha3 = "0123456789abcdef0123456789abcdef01234567";
        t3.config(&format!(
            "schema: spec-driven\n{}",
            repo_link(repo3, sha3, &["strict"])
        ));
        let presets_dir = t3.data().join("openspec/presets");
        fs::create_dir_all(&presets_dir).unwrap();
        fs::set_permissions(&presets_dir, fs::Permissions::from_mode(0o555)).unwrap();
        let out = t3.run(&["compat", "openspec", "list", "--json"]);
        fs::set_permissions(&presets_dir, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(out.status.code(), Some(1));
        let value = json(&out);
        assert_eq!(value["status"][0]["code"], "preset_download_failed");
        assert!(
            value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains(&format!("can't write to {}.", presets_dir.display())),
            "{value}"
        );
        assert!(
            value["status"][0]["fix"]
                .as_str()
                .unwrap()
                .contains("such as your own terminal")
        );
    }
}

#[test]
fn add_repo_success_existing_mixed_and_default() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/lightweight.yaml", PRESET),
        ],
    );
    t.config("schema: custom\n");
    let out = t.run(&["compat", "openspec", "preset", "add", "strict", &repo]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!(
            "Linked strict from {repo} at {sha}.\nNew changes now use the preset strict instead of the schema custom.\n"
        )
    );
    assert!(t.config_text().contains(&format!(
        "presets:\n  - repo: {repo}\n    sha: {sha}\n    use: [strict]\n"
    )));
    let status = t.run(&["compat", "openspec", "new", "change", "demo", "--json"]);
    assert!(
        status.status.success(),
        "{} {}",
        text(&status),
        stderr(&status)
    );
    assert_eq!(json(&status)["change"]["preset"], "strict");

    // Extending an existing same-repo link uses the stored SHA, no ls-remote,
    // and the cached collection without spawning Git.
    let connections = t.connections();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "lightweight",
        repo.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!("Linked lightweight from {repo} at {sha}.\n")
    );
    assert_eq!(t.connections(), connections);
    assert!(
        t.config_text().contains("    use: [strict, lightweight]\n"),
        "{}",
        t.config_text()
    );

    // Mixed request prints Linked then Already, writes only the new name.
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "lightweight",
        repo.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(text(&out).contains(&format!(
        "Already linked from {repo} at {sha}: strict, lightweight.\n"
    )));
    let before_mixed = t.config_text();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "lightweight",
        "strict",
        repo.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!("Already linked from {repo} at {sha}: lightweight, strict.\n")
    );
    assert_eq!(t.config_text(), before_mixed);

    // Adding a new name to a repo link whose linked preset is invalid does not
    // validate the already-linked name.
    t.config(&format!(
        "presets:\n  - repo: {repo}\n    sha: {sha}\n    use: [strict]\n"
    ));
    let old_sha = sha.clone();
    // Replace strict with invalid content on a new commit, but keep linking old.
    let invalid_sha = t.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", "rule: oops\n"),
            ("presets/lightweight.yaml", PRESET),
        ],
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "lightweight",
        repo.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(t.config_text().contains(&format!("sha: {old_sha}")));
    assert!(t.config_text().contains("use: [strict, lightweight]"));
    assert_ne!(old_sha, invalid_sha);

    // Existing same-repo link at an older SHA validates only the new name at
    // the stored commit.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let first = t2.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/lightweight.yaml", PRESET),
        ],
    );
    t2.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/lightweight.yaml", PRESET),
        ],
    );
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &first, &["strict"])
    ));
    let out = t2.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let connections = t2.connections();
    let out = t2.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "lightweight",
        repo2.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!("Linked lightweight from {repo2} at {first}.\n")
    );
    assert_eq!(t2.connections(), connections);
    assert!(t2.config_text().contains(&format!("sha: {first}")));
    assert!(t2.config_text().contains("use: [strict, lightweight]"));

    // New-default fallback when config has no schema uses spec-driven.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let sha3 = t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t3.config("context: keep\n");
    let out = t3.run(&["compat", "openspec", "preset", "add", "strict", &repo3]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        text(&out)
            .contains("New changes now use the preset strict instead of the schema spec-driven."),
        "{}",
        text(&out)
    );
    assert!(t3.config_text().contains(&format!("sha: {sha3}")));

    // Shape-valid unrelated broken link does not block adding.
    let t4 = Temp::new();
    let gone = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    let broken =
        format!("  - repo: https://github.com/gone/presets\n    sha: {gone}\n    use: [other]\n");
    t4.config(&format!("schema: spec-driven\npresets:\n{broken}"));
    let local = t4.collection("base");
    t4.preset(&local, "strict", PRESET);
    let out = t4.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        local.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(t4.config_text().contains(gone));
    assert!(
        t4.config_text()
            .contains(&format!("path: {}", local.display()))
    );
}

#[test]
fn add_repo_local_replacement_and_default_order() {
    // Replacing the only local preset transfers the preceding comment and
    // prints the absolute resolved folder path.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/other.yaml", PRESET),
        ],
    );
    let folder = t.collection("base");
    t.config(&format!(
        "schema: spec-driven\npresets:\n  # Ours\n  - path: {}\n    use: [strict]\n",
        folder.display()
    ));
    let out = t.run(&["compat", "openspec", "preset", "add", "strict", &repo]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains(&format!("Linked strict from {repo} at {sha}.")),
        "{stdout:?} status={} stderr={:?}",
        out.status.code().unwrap_or(-1),
        stderr(&out)
    );
    assert!(stdout.contains(&format!(
        "Replaced the link to strict in {}.",
        folder.display()
    )));
    let config = t.config_text();
    assert!(config.contains("# Ours"), "{config}");
    assert!(!config.contains("path:"), "{config}");
    assert!(config.contains(&format!("- repo: {repo}")), "{config}");
    assert!(config.contains("use: [strict]"), "{config}");

    // Shared local folder: remove only the requested name, insert repo entry
    // after the first replaced entry.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let sha2 = t2.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/other.yaml", PRESET),
        ],
    );
    let folder2 = t2.collection("base");
    t2.preset(&folder2, "strict", PRESET);
    t2.preset(&folder2, "lightweight", PRESET);
    t2.config(&format!(
        "schema: spec-driven\npresets:\n  - path: {}\n    use: [lightweight, strict]\n",
        folder2.display()
    ));
    let out = t2.run(&["compat", "openspec", "preset", "add", "strict", &repo2]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = t2.config_text();
    let path = config.find("- path:").unwrap();
    let repo_at = config.find("- repo:").unwrap();
    assert!(path < repo_at, "{config}");
    assert!(config.contains("use: [lightweight]"), "{config}");
    assert!(config.contains("use: [strict]"), "{config}");
    let _ = sha2;

    // Replacing the default preset in a shared folder moves the repo entry
    // first and makes the replaced preset first in its use list.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let old_sha = t3.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/other.yaml", PRESET),
        ],
    );
    let folder3 = t3.collection("base");
    t3.preset(&folder3, "strict", PRESET);
    t3.preset(&folder3, "lightweight", PRESET);
    t3.config(&format!(
        "schema: spec-driven\npresets:\n  - path: {}\n    use: [strict, lightweight]\n  - repo: {repo3}\n    sha: {old_sha}\n    use: [other]\n",
        folder3.display()
    ));
    let out = t3.run(&["compat", "openspec", "preset", "add", "strict", &repo3]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = t3.config_text();
    let first_repo = config.find("- repo:").unwrap();
    let first_path = config.find("- path:").unwrap();
    assert!(first_repo < first_path, "{config}");
    assert!(
        config.contains("use: [strict, other]"),
        "default preset must move first: {config}"
    );
    assert!(config.contains("use: [lightweight]"), "{config}");
    let change = t3.run(&["compat", "openspec", "new", "change", "demo", "--json"]);
    assert!(
        change.status.success(),
        "{} {}",
        text(&change),
        stderr(&change)
    );
    assert_eq!(json(&change)["change"]["preset"], "strict");

    // Replacing a missing local folder still removes the stale entry.
    let t4 = Temp::new();
    let repo4 = t4.url("acme/presets");
    let sha4 = t4.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let gone_folder = t4.root.join("gone-folder");
    t4.config(&format!(
        "schema: spec-driven\npresets:\n  - path: {}\n    use: [strict]\n",
        gone_folder.display()
    ));
    let out = t4.run(&["compat", "openspec", "preset", "add", "strict", &repo4]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        text(&out).contains(&format!(
            "Replaced the link to strict in {}.",
            gone_folder.display()
        )),
        "{}",
        text(&out)
    );
    assert!(!t4.config_text().contains("path:"));
    assert!(t4.config_text().contains(&format!("sha: {sha4}")));
}

#[test]
fn add_repo_errors_conflicts_missing_labels_and_help() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);

    // Invalid URL secret is not echoed.
    t.config("schema: spec-driven\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "https://user:s3cret@github.com/acme/presets",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("That isn't a folder on this machine"));
    assert!(!stderr(&out).contains("s3cret"));

    // New-repo missing preset uses the plain missing-preset guidance.
    let out = t.run(&["compat", "openspec", "preset", "add", "gone", &repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("There's no preset named 'gone' in {repo}.")),
        "{err}"
    );
    assert!(
        err.contains("Check the name. A preset is a file in the preset collection's presets folder, such as presets/gone.yaml."),
        "{err}"
    );
    assert!(!err.contains("openspec preset update"), "{err}");

    // Existing repo link missing name points at updating the link.
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let out = t.run(&["compat", "openspec", "preset", "add", "gone", &repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "There's no preset named 'gone' in {repo} at the commit this project links."
        )),
        "{err}"
    );
    assert!(
        err.contains("run \"openspec preset update\", then this command again"),
        "{err}"
    );

    // Conflict from another repo and from a local folder source.
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let other_repo = t.url("other/presets");
    t.commit("other/presets", &[("presets/strict.yaml", PRESET)]);
    let before = t.config_text();
    let out = t.run(&["compat", "openspec", "preset", "add", "strict", &other_repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("'strict' is already linked from {repo}.")),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "To use this one instead, remove 'strict' from presets in {} first.",
            t.config_path().display()
        )),
        "{err}"
    );
    assert_eq!(t.config_text(), before);

    let folder = t.collection("base");
    t.preset(&folder, "strict", PRESET);
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "To use the local folder instead, edit {} by hand.",
            t.config_path().display()
        )),
        "{err}"
    );

    // Downloaded preset diagnostic labels use "that repo" and update suffix;
    // lifecycle diagnostics use the repo name and its own suffix.
    let t2 = Temp::new();
    let bad_repo = t2.url("acme/presets");
    t2.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\nrule: oops\n")],
    );
    t2.config("schema: spec-driven\n");
    let out = t2.run(&["compat", "openspec", "preset", "add", "strict", &bad_repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(
            "Fix: Remove it from presets/strict.yaml in that repo. A preset can set schema, context, rules, operations, lifecycle. If you've already linked the preset, then run: openspec preset update"
        ),
        "{err}"
    );
    assert!(!err.contains("data/"), "{err}");

    t2.commit(
        "acme/presets",
        &[(
            "presets/strict.yaml",
            "schema: spec-driven\nlifecycle: nope\n",
        )],
    );
    let out = t2.run(&["compat", "openspec", "preset", "add", "strict", &bad_repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "Fix lifecycle in presets/strict.yaml in {bad_repo}."
        )),
        "{err}"
    );
    assert!(!err.contains("data/"), "{err}");

    t2.commit("acme/presets", &[("presets/strict.yaml", "schema: gone\n")]);
    let out = t2.run(&["compat", "openspec", "preset", "add", "strict", &bad_repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("Add the schema as schemas/gone in that repo, or use a built-in schema."),
        "{err}"
    );
    assert!(!err.contains("data/"), "{err}");

    t2.commit("acme/presets", &[("presets/strict.yaml", "schema: [bad\n")]);
    let out = t2.run(&["compat", "openspec", "preset", "add", "strict", &bad_repo]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("Fix presets/strict.yaml in that repo."),
        "{err}"
    );

    // Downloaded lifecycle conflict uses the distinct suffix and repo label;
    // local conflict retains the unchanged local form.
    let lifecycle = "lifecycle:\n  actions:\n    verify-tests:\n      instructions: Go\n";
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    t3.commit(
        "acme/presets",
        &[("presets/strict.yaml", &format!("{PRESET}{lifecycle}"))],
    );
    t3.config(lifecycle);
    let out = t3.run(&["compat", "openspec", "preset", "add", "strict", &repo3]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let expected = format!(
        "Fix: Rename or remove 'verify-tests' in one of these files: presets/strict.yaml in {repo3}, {}. If you change the preset and it's already linked, then run: openspec preset update",
        t3.config_path().display()
    );
    assert!(err.contains(&expected), "{err}");

    let t4 = Temp::new();
    let local4 = t4.collection("base");
    t4.preset(&local4, "strict", &format!("{PRESET}{lifecycle}"));
    t4.config(lifecycle);
    let out = t4.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        local4.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let expected = format!(
        "Fix: Rename or remove 'verify-tests' in one of these files: {}, {}. ",
        local4.join("presets/strict.yaml").display(),
        t4.config_path().display()
    );
    assert!(err.contains(expected.trim_end()), "{err}");
    assert!(!err.contains("If you change the preset"), "{err}");

    // Alias presets list fails closed without writing.
    let t5 = Temp::new();
    let repo5 = t5.url("acme/presets");
    t5.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let folder5 = t5.collection("base");
    t5.preset(&folder5, "one", PRESET);
    let before5 = format!(
        "links: &links [{{path: {}, use: [one]}}]\npresets: *links\n",
        serde_json::to_string(&folder5).unwrap()
    );
    t5.config(&before5);
    let out = t5.run(&["compat", "openspec", "preset", "add", "strict", &repo5]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("Couldn't edit"), "{}", stderr(&out));
    assert_eq!(t5.config_text(), before5);

    // Help/usage text.
    let out = t.run(&["compat", "openspec", "preset", "--help"]);
    assert!(out.status.success());
    let help = text(&out);
    assert!(
        help.contains("Link presets from a repo or a local folder"),
        "{help}"
    );
    assert!(
        help.contains("Move linked presets to the latest commit of their repos"),
        "{help}"
    );
    let out = t.run(&["compat", "openspec", "preset", "add", "--help"]);
    assert!(out.status.success());
    assert!(
        text(&out).contains("Usage: openspec preset add <preset...> <repo-or-path>"),
        "{}",
        text(&out)
    );
}

fn schema_yaml(name: &str, artifacts: &[&str]) -> String {
    let mut text = format!("name: {name}\nversion: 1\ndescription: d\nartifacts:\n");
    for artifact in artifacts {
        text.push_str(&format!(
            "  - id: {artifact}\n    generates: {artifact}.md\n    description: d\n    template: {artifact}.md\n    instruction: i\n    requires: []\n"
        ));
    }
    text
}

fn schema_files(name: &str, artifacts: &[&str], template: &str) -> Vec<(String, String)> {
    let mut files = vec![(
        format!("schemas/{name}/schema.yaml"),
        schema_yaml(name, artifacts),
    )];
    for artifact in artifacts {
        files.push((
            format!("schemas/{name}/templates/{artifact}.md"),
            template.replace("{id}", artifact),
        ));
    }
    files
}

fn commit_owned(t: &Temp, repo: &str, files: Vec<(String, String)>) -> String {
    let converted: Vec<(&str, Option<&str>)> = files
        .iter()
        .map(|(name, content)| (name.as_str(), Some(content.as_str())))
        .collect();
    t.commit_files(repo, &converted)
}

#[test]
fn update_repo_selection_noop_sha_and_bytes() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let other = t.url("other/presets");
    let first = t.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/light.yaml", PRESET),
        ],
    );
    let other_first = t.commit("other/presets", &[("presets/other.yaml", PRESET)]);
    let local = t.collection("local");
    t.preset(&local, "local", PRESET);
    t.config(&format!(
        "schema: spec-driven\npresets:\n  - repo: {repo}\n    sha: {first}\n    use: [strict]\n  - path: {}\n    use: [local]\n  - repo: {other}\n    sha: {other_first}\n    use: [other]\n",
        local.display()
    ));
    let new_first = t.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    let new_other = t.commit(
        "other/presets",
        &[("presets/other.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains(&format!("Updated {repo}\nfrom {first}\nto {new_first}")));
    assert!(stdout.contains(&format!(
        "Updated {other}\nfrom {other_first}\nto {new_other}"
    )));
    assert!(t.config_text().contains(&format!("sha: {new_first}")));
    assert!(t.config_text().contains(&format!("sha: {new_other}")));
    assert!(
        t.config_text()
            .contains(&format!("path: {}", local.display()))
    );

    // Normalized repo argument updates only that repository.
    let newer = t.commit(
        "acme/presets",
        &[(
            "presets/strict.yaml",
            "schema: spec-driven\ncontext: Newer\n",
        )],
    );
    let newer_other = t.commit(
        "other/presets",
        &[(
            "presets/other.yaml",
            "schema: spec-driven\ncontext: Newer\n",
        )],
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "update",
        repo.trim_end_matches(".git").trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!text(&out).contains(&other));
    assert!(t.config_text().contains(&format!("sha: {newer}")));
    assert!(t.config_text().contains(&format!("sha: {new_other}")));
    assert_ne!(newer, newer_other);

    // Duplicate normalized links are all selected.
    let old_dup = newer.clone();
    t.config(&format!(
        "presets:\n  - repo: {repo}\n    sha: {old_dup}\n    use: [strict]\n  - repo: {}\n    sha: {old_dup}\n    use: [light]\n",
        repo.trim_end_matches(".git")
    ));
    let latest = t.commit(
        "acme/presets",
        &[(
            "presets/strict.yaml",
            "schema: spec-driven\ncontext: Latest\n",
        )],
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "update",
        repo.trim_end_matches(".git"),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        t.config_text().matches(&format!("sha: {latest}")).count(),
        2,
        "{}",
        t.config_text()
    );

    // Up-to-date returns early even when the linked preset is invalid, but
    // still performs ls-remote.
    let invalid = t.commit("acme/presets", &[("presets/strict.yaml", "rule: oops\n")]);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &invalid, &["strict"])
    ));
    let before = t.config_text();
    let connections = t.connections();
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(text(&out), format!("{repo} is already up to date.\n"));
    assert_eq!(t.config_text(), before);
    assert!(t.connections() > connections);
    assert_eq!(
        t.run(&["compat", "openspec", "status"]).status.code(),
        Some(1)
    );

    // Nothing to update / not-linked errors.
    t.config("presets: []\n");
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out),
        "There's nothing to update. This project doesn't link any presets from a repo.\n"
    );
    t.config("schema: spec-driven\n");
    let out = t.run(&["compat", "openspec", "preset", "update", &other]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("This project doesn't link that repo."),
        "{err}"
    );
    assert!(
        err.contains(
            "It doesn't link any repos. Link one with: openspec preset add <preset> <repo>"
        ),
        "{err}"
    );
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &first, &["strict"])
    ));
    let out = t.run(&["compat", "openspec", "preset", "update", &other]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("Use one of the repos it links: {repo}")),
        "{err}"
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "update",
        "https://u:s3cret@example.com/x",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("s3cret"));
    assert!(stderr(&out).contains("This project doesn't link that repo."));

    // SHA-only edit preserves comments, unrelated bytes and CRLF.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let old = t2.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let new = t2.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    let before = format!(
        "# Ours\r\nschema: spec-driven   # default\r\npresets:\r\n  # Theirs\r\n  - repo: {repo2}\r\n    sha: {old} # pinned\r\n    use:\r\n      - strict # why\r\ncontext: >\r\n  folded\r\n  text\r\n"
    );
    t2.config(&before);
    let out = t2.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(t2.config_text(), before.replace(&old, &new));
    assert!(!t2.config_text().replace("\r\n", "").contains('\n'));

    // Any selected failure prevents every SHA write.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let other3 = t3.url("other/presets");
    let a_old = t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let b_old = t3.commit("other/presets", &[("presets/other.yaml", PRESET)]);
    t3.config(&format!(
        "schema: spec-driven\npresets:\n  - repo: {repo3}\n    sha: {a_old}\n    use: [strict]\n  - repo: {other3}\n    sha: {b_old}\n    use: [other]\n"
    ));
    t3.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    fs::remove_dir_all(t3.repo_dir("other/presets")).unwrap();
    let before3 = t3.config_text();
    let out = t3.run(&["compat", "openspec", "preset", "update"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(t3.config_text(), before3);
    assert!(stderr(&out).contains(&other3));

    // openspec update does not update preset links or spawn Git.
    let t4 = Temp::new();
    let repo4 = t4.url("acme/presets");
    let old4 = t4.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t4.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo4, &old4, &["strict"])
    ));
    t4.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    let before4 = t4.config_text();
    let connections = t4.connections();
    let out = t4.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(t4.config_text(), before4);
    assert_eq!(t4.connections(), connections);

    // Direct update errors: latest lookup offline (unknown-SHA fix), denied,
    // and new-commit download offline (known-SHA fix) are not wrapped.
    let t5 = Temp::new();
    let repo5 = t5.url("acme/presets");
    let old5 = t5.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t5.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    t5.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo5, &old5, &["strict"])
    ));
    let before5 = t5.config_text();
    let out = t5.run_with(
        &["compat", "openspec", "preset", "update"],
        &[("FAKE_SSH_FAILURE", "offline")],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("Couldn't download the preset collection {repo5}")),
        "{err}"
    );
    assert!(err.contains("can't reach its git host"), "{err}");
    assert!(!err.contains("Couldn't update"), "{err}");
    assert!(
        err.contains("Run this command somewhere with internet access, such as your own terminal."),
        "{err}"
    );
    assert!(!err.contains("openspec list"), "{err}");
    assert_eq!(t5.config_text(), before5);
    let out = t5.run_with(
        &["compat", "openspec", "preset", "update"],
        &[("FAKE_SSH_FAILURE", "denied")],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Permission denied (publickey)"), "{err}");
    assert!(!err.contains("Couldn't update"), "{err}");

    let t6 = Temp::new();
    let repo6 = "https://github.com/acme/presets";
    let old6 = "0123456789abcdef0123456789abcdef01234567";
    t6.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(repo6, old6, &["strict"])
    ));
    let log6 = t6.root.join("fake-git-update.log");
    let path6 = format!("{}:/usr/bin:/bin", t6.fake_bin.display());
    let out = t6.run_with(
        &["compat", "openspec", "preset", "update"],
        &[
            ("PATH", &path6),
            ("FAKE_GIT_LOG", log6.to_str().unwrap()),
            ("FAKE_GIT_MODE", "ls_then_fetch_offline"),
            (
                "FAKE_GIT_REMOTE_SHA",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ),
        ],
        &["GIT_SSH_COMMAND"],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("Couldn't download the preset collection {repo6}")),
        "{err}"
    );
    assert!(err.contains("can't reach its git host"), "{err}");
    assert!(!err.contains("Couldn't update"), "{err}");
    assert!(
        err.contains("Run openspec list somewhere with internet access"),
        "{err}"
    );
    assert_eq!(
        t6.config_text(),
        format!(
            "schema: spec-driven\n{}",
            repo_link(repo6, old6, &["strict"])
        )
    );
}

#[test]
fn update_validation_wrapper_conflict_and_old_commit_unknown() {
    let lifecycle = "lifecycle:\n  actions:\n    verify-tests:\n      instructions: Go\n";
    for (label, new_files, expected) in [
        (
            "missing",
            vec![("presets/strict.yaml", None)],
            "There's no preset named 'strict' in REPO.".to_owned(),
        ),
        (
            "invalid",
            vec![("presets/strict.yaml", Some("rule: oops\n"))],
            "rule".to_owned(),
        ),
        (
            "schema",
            vec![("presets/strict.yaml", Some("schema: gone\n"))],
            "'gone'".to_owned(),
        ),
        (
            "lifecycle",
            vec![(
                "presets/strict.yaml",
                Some("schema: spec-driven\nlifecycle:\n  oops: 1\n"),
            )],
            "oops".to_owned(),
        ),
    ] {
        let t = Temp::new();
        let repo = t.url("acme/presets");
        let old = t.commit(
            "acme/presets",
            &[("presets/strict.yaml", PRESET), ("README.md", "hi\n")],
        );
        t.config(&format!(
            "schema: spec-driven\n{}",
            repo_link(&repo, &old, &["strict"])
        ));
        let new = t.commit_files("acme/presets", &new_files);
        let before = t.config_text();
        let out = t.run(&["compat", "openspec", "preset", "update"]);
        assert_eq!(out.status.code(), Some(1), "{label}");
        let err = stderr(&out);
        let prefix = format!("Couldn't update {repo} from {old} to {new}: ");
        assert!(err.contains(&prefix), "{label}: {err}");
        assert!(
            err.contains(&expected.replace("REPO", &repo)),
            "{label}: {err}"
        );
        assert!(
            err.contains(&format!(
                "Fix: Fix the preset in that repo, or remove it from presets in {}.",
                t.config_path().display()
            )),
            "{label}: {err}"
        );
        assert!(!err.contains("data/"), "{label}: {err}");
        assert_eq!(t.config_text(), before, "{label}");
    }

    // Lifecycle conflict keeps the downloaded distinct fix.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let old = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &old, &["strict"])
    ));
    fs::write(t.config_path(), format!("{}{}", t.config_text(), lifecycle)).unwrap();
    let new = t.commit(
        "acme/presets",
        &[("presets/strict.yaml", &format!("{PRESET}{lifecycle}"))],
    );
    let before = t.config_text();
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("Couldn't update {repo} from {old} to {new}: ")),
        "{err}"
    );
    let expected_fix = format!(
        "Fix: Rename or remove 'verify-tests' in one of these files: presets/strict.yaml in {repo}, {}. If you change the preset and it's already linked, then run: openspec preset update",
        t.config_path().display()
    );
    assert!(err.contains(&expected_fix), "{err}");
    assert_eq!(t.config_text(), before);

    // Missing old commit still updates the SHA, with unknown diff reason.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let gone = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    let latest = t2.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, gone, &["strict"])
    ));
    let out = t2.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains("Can't show what changed in strict."),
        "{stdout}"
    );
    assert!(stdout.contains(gone), "{stdout}");
    assert!(t2.config_text().contains(&format!("sha: {latest}")));
}

#[test]
fn update_concurrency_link_state_and_unrelated_edits() {
    // Reordering the link list while downloading fails preset_config_changed.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let other = t.url("other/presets");
    let old = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let other_old = t.commit("other/presets", &[("presets/other.yaml", PRESET)]);
    let ours = format!("  - repo: {repo}\n    sha: {old}\n    use: [strict]\n");
    let theirs = format!("  - repo: {other}\n    sha: {other_old}\n    use: [other]\n");
    t.config(&format!("schema: spec-driven\npresets:\n{ours}{theirs}"));
    // Cache the old commits without any concurrent edit.
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    t.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    let swapped = format!("schema: spec-driven\npresets:\n{theirs}{ours}");
    let swapped_path = t.root.join("swapped-config.yaml");
    fs::write(&swapped_path, &swapped).unwrap();
    let out = t.run_with(
        &["compat", "openspec", "preset", "update", &repo],
        &[
            ("FAKE_SSH_EDIT_FILE", t.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_SOURCE", swapped_path.to_str().unwrap()),
        ],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "{} changed while OpenSpec was updating its presets.",
            t.config_path().display()
        )),
        "{err}"
    );
    assert!(err.contains("Fix: Run the command again."), "{err}");
    assert_eq!(t.config_text(), swapped);

    // Unrelated concurrent edit is preserved and the update succeeds.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let old2 = t2.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    let new2 = t2.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &old2, &["strict"])
    ));
    let out = t2.run_with(
        &["compat", "openspec", "preset", "update"],
        &[
            ("FAKE_SSH_EDIT_FILE", t2.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_APPEND", "# concurrent\ncontext: preserved"),
        ],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = t2.config_text();
    assert!(
        config.contains("# concurrent\ncontext: preserved\n"),
        "{config}"
    );
    assert!(config.contains(&format!("sha: {new2}")), "{config}");

    // Malformed concurrent config surfaces a parse/edit error and stays intact.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let old3 = t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t3.commit(
        "acme/presets",
        &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
    );
    t3.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo3, &old3, &["strict"])
    ));
    let malformed = "schema: spec-driven\npresets: [unclosed\n";
    let malformed_path = t3.root.join("malformed-config.yaml");
    fs::write(&malformed_path, malformed).unwrap();
    let out = t3.run_with(
        &["compat", "openspec", "preset", "update"],
        &[
            ("FAKE_SSH_EDIT_FILE", t3.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_SOURCE", malformed_path.to_str().unwrap()),
        ],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("Couldn't read") || err.contains("Couldn't edit"),
        "{err}"
    );
    assert_eq!(t3.config_text(), malformed);
}

#[test]
fn update_diff_output_workspace_fence_and_names() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let mut old_files = vec![
        (
            "presets/strict.yaml".to_owned(),
            "schema: tdd\ncontext: Old context\n".to_owned(),
        ),
        ("presets/light.yaml".to_owned(), PRESET.to_owned()),
        ("presets/unlinked.yaml".to_owned(), PRESET.to_owned()),
    ];
    old_files.extend(schema_files("tdd", &["tests"], "# Old tests\n"));
    old_files.extend(schema_files("unused", &["tests"], "# Unused\n"));
    let old = commit_owned(&t, "acme/presets", old_files);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &old, &["strict", "light"])
    ));
    let mut new_files = vec![
        (
            "presets/strict.yaml".to_owned(),
            "schema: tdd\ncontext: New context\n".to_owned(),
        ),
        ("presets/light.yaml".to_owned(), "schema: new\n".to_owned()),
        (
            "presets/unlinked.yaml".to_owned(),
            "schema: spec-driven\ncontext: Unlinked\n".to_owned(),
        ),
    ];
    new_files.extend(schema_files(
        "tdd",
        &["tests"],
        "# New tests\n```\ncode\n```\n",
    ));
    new_files.extend(schema_files("new", &["tests"], "# Added\n```\ncode\n```\n"));
    new_files.extend(schema_files("unused", &["other"], "# Unused new\n"));
    let latest = commit_owned(&t, "acme/presets", new_files);
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.starts_with(&format!(
            "Updated {repo}\nfrom {old}\nto {latest}\n\nChanges to strict, light:\n\n````diff\n"
        )),
        "{stdout}"
    );
    assert!(stdout.ends_with("\n````\n"), "{stdout}");
    for line in [
        "--- old/presets/strict.yaml",
        "+++ new/presets/strict.yaml",
        "-context: Old context",
        "+context: New context",
        "+schema: new",
        "-# Old tests",
        "+# New tests",
        "+# Added",
    ] {
        assert!(
            stdout.lines().any(|text| text.trim_end() == line),
            "missing {line:?} in {stdout}"
        );
    }
    assert!(!stdout.to_lowercase().contains("unlinked"), "{stdout}");
    assert!(!stdout.contains("unused"), "{stdout}");
    assert!(!stdout.contains(t.root.to_str().unwrap()), "{stdout}");

    // Only the changed preset is named.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let mut old2 = vec![
        ("presets/strict.yaml".to_owned(), "schema: tdd\n".to_owned()),
        ("presets/light.yaml".to_owned(), PRESET.to_owned()),
        ("presets/other.yaml".to_owned(), "schema: docs\n".to_owned()),
    ];
    old2.extend(schema_files("tdd", &["tests"], "# Old tests\n"));
    old2.extend(schema_files("docs", &["tests"], "# Docs\n"));
    let old2_sha = commit_owned(&t2, "acme/presets", old2);
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &old2_sha, &["strict", "light", "other"])
    ));
    let mut new2 = vec![("presets/strict.yaml".to_owned(), "schema: tdd\n".to_owned())];
    new2.extend(schema_files("tdd", &["tests"], "# New tests\n"));
    new2.extend(schema_files("docs", &["tests"], "# Docs\n"));
    commit_owned(&t2, "acme/presets", new2);
    let out = t2.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("\n\nChanges to strict:\n\n"), "{stdout}");
    assert!(!stdout.contains("light"), "{stdout}");
    assert!(!stdout.contains("other"), "{stdout}");

    // Only unlinked files changed => No changes.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let old3 = t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t3.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo3, &old3, &["strict"])
    ));
    let new3 = t3.commit("acme/presets", &[("presets/other.yaml", PRESET)]);
    let out = t3.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!("Updated {repo3}\nfrom {old3}\nto {new3}\n\nNo changes to strict.\n")
    );

    // Mode-only change: equality ignores modes, diff stays non-empty and the
    // changed-empty fallback names every linked preset with a 3-backtick fence.
    let t4 = Temp::new();
    let repo4 = t4.url("acme/presets");
    let old4 = t4.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t4.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo4, &old4, &["strict"])
    ));
    let file = t4.repo_dir("acme/presets").join("presets/strict.yaml");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    let new4 = t4.commit_all("acme/presets");
    assert_ne!(old4, new4);
    let out = t4.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains(&format!(
            "Updated {repo4}\nfrom {old4}\nto {new4}\n\nChanges to strict:\n\n```diff\n"
        )),
        "{stdout}"
    );

    // Control/format characters become ? and CRLF is normalized to LF.
    let t5 = Temp::new();
    let repo5 = t5.url("acme/presets");
    let old5 = t5.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t5.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo5, &old5, &["strict"])
    ));
    let evil = "schema: spec-driven\ncontext: |\n  Evil \u{202e} text\n# \u{001b}[2K\u{001b}[1A\n";
    let evil_crlf = evil.replace('\n', "\r\n");
    let new5 = t5.commit("acme/presets", &[("presets/strict.yaml", &evil_crlf)]);
    let out = t5.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(!stdout.contains('\r'), "{stdout}");
    assert!(!stdout.contains('\u{202e}'), "{stdout}");
    assert!(!stdout.contains('\u{001b}'), "{stdout}");
    assert!(stdout.contains("+  Evil ? text"), "{stdout}");
    assert!(stdout.contains("+# ?[2K?[1A"), "{stdout}");
    let _ = new5;
}

#[test]
fn update_diff_old_invalid_shared_schema_symlink_and_unknown() {
    // Old side invalid still contributes its preset file; new side's valid
    // shared schema is copied from both sides for a full diff.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let mut old_files = vec![("presets/strict.yaml".to_owned(), "rule: oops\n".to_owned())];
    old_files.extend(schema_files("tdd", &["tests"], "# Old\n"));
    let old = commit_owned(&t, "acme/presets", old_files);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &old, &["strict"])
    ));
    let mut new_files = vec![("presets/strict.yaml".to_owned(), "schema: tdd\n".to_owned())];
    new_files.extend(schema_files("tdd", &["tests"], "# New\n"));
    commit_owned(&t, "acme/presets", new_files);
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("Changes to strict:"), "{stdout}");
    assert!(stdout.contains("-# Old"), "{stdout}");
    assert!(stdout.contains("+# New"), "{stdout}");
    assert!(
        stdout.contains("old/schemas/tdd/templates/tests.md"),
        "{stdout}"
    );
    assert!(
        stdout.contains("new/schemas/tdd/templates/tests.md"),
        "{stdout}"
    );

    // Symlink targets are preserved and compared by target value.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let mut old2 = vec![("presets/strict.yaml".to_owned(), "schema: tdd\n".to_owned())];
    old2.extend(schema_files("tdd", &["tests"], "# Same\n"));
    old2.push((
        "schemas/tdd/templates/other.md".to_owned(),
        "# Same\n".to_owned(),
    ));
    commit_owned(&t2, "acme/presets", old2);
    std::os::unix::fs::symlink(
        "tests.md",
        t2.repo_dir("acme/presets")
            .join("schemas/tdd/templates/link.md"),
    )
    .unwrap();
    let old2_sha = t2.commit_all("acme/presets");
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &old2_sha, &["strict"])
    ));
    let repo_dir = t2.repo_dir("acme/presets");
    fs::remove_file(repo_dir.join("schemas/tdd/templates/link.md")).unwrap();
    std::os::unix::fs::symlink("other.md", repo_dir.join("schemas/tdd/templates/link.md")).unwrap();
    let new2 = t2.commit_all("acme/presets");
    let out = t2.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("Changes to strict:"), "{stdout}");
    assert!(stdout.contains("link.md"), "{stdout}");
    assert!(!stdout.contains(t2.root.to_str().unwrap()), "{stdout}");
    let _ = new2;

    // Unknown old commit: Can't show... while the SHA still updates.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    let gone = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    let latest = t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t3.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo3, gone, &["strict"])
    ));
    let out = t3.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains("Can't show what changed in strict."),
        "{stdout}"
    );
    assert!(stdout.contains(gone), "{stdout}");
    assert!(t3.config_text().contains(&format!("sha: {latest}")));
}

fn setup_repo_link(temp: &Temp) -> (String, String) {
    let repo = temp.url("acme/presets");
    let sha = temp.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    temp.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    (repo, sha)
}

#[test]
fn preparing_commands_notice_json_suppression_cached_and_missing_cache() {
    let commands: Vec<Vec<&str>> = vec![
        vec!["list"],
        vec!["status", "--change", "add-login"],
        vec!["show", "add-login"],
        vec!["new", "change", "other"],
        vec!["instructions", "create"],
        vec!["instructions", "archive", "--change", "add-login"],
        vec!["archive", "add-login", "--yes"],
        vec!["validate", "--all"],
        vec!["context"],
        vec!["lifecycle", "actions"],
        vec!["change", "list"],
        vec!["schemas"],
        vec!["schema", "which", "--all"],
        vec!["templates"],
        vec!["view"],
    ];
    for args in commands {
        let t = Temp::new();
        let (repo, _sha) = setup_repo_link(&t);
        t.change_with_meta("add-login", Some("preset: strict\nskip_specs: true\n"));
        let mut full = vec!["compat", "openspec"];
        full.extend(args.iter().copied());
        let out = t.run(&full);
        assert!(
            out.status.success(),
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        assert!(
            stderr(&out).contains(&format!("Downloading the preset collection {repo}...")),
            "{args:?}: {}",
            stderr(&out)
        );
    }

    // --json keeps stdout pure and suppresses the notice on success.
    let t = Temp::new();
    let (repo, sha) = setup_repo_link(&t);
    t.change_with_meta("add-login", Some("preset: strict\n"));
    let out = t.run(&[
        "compat",
        "openspec",
        "status",
        "--change",
        "add-login",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["preset"], "strict");
    assert!(!stderr(&out).contains("Downloading"), "{}", stderr(&out));
    assert!(t.connections() > 0);

    // Cached command succeeds without Git and without spawning.
    let cache = t.cache_dir(&repo, &sha);
    assert!(cache.is_dir());
    let connections = t.connections();
    let path = t.empty_bin.to_str().unwrap();
    let out = t.run_with(
        &[
            "compat",
            "openspec",
            "status",
            "--change",
            "add-login",
            "--json",
        ],
        &[("PATH", path), ("FAKE_SSH_FAILURE", "offline")],
        &["GIT_SSH_COMMAND"],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!stderr(&out).contains("Downloading"));
    assert_eq!(t.connections(), connections);
    let out = t.run_with(
        &["compat", "openspec", "list"],
        &[("FAKE_SSH_FAILURE", "offline")],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!stderr(&out).contains("Downloading"));
    assert_eq!(t.connections(), connections);

    // Missing commit: JSON stdout only, human notice + error, tree unchanged.
    let missing = Temp::new();
    let repo_missing = missing.url("acme/presets");
    let gone = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    missing.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    missing.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo_missing, gone, &["strict"])
    ));
    missing.change_with_meta("add-login", Some("preset: strict\n"));
    let before = missing.snapshot();
    let out = missing.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_commit_missing");
    assert_eq!(value["status"][0]["target"], "preset");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains(gone)
    );
    assert_eq!(missing.snapshot(), before);

    let out = missing.run(&["compat", "openspec", "new", "change", "other", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"));
    assert_eq!(json(&out)["status"][0]["code"], "preset_commit_missing");
    assert!(!missing.project().join("openspec/changes/other").exists());
    assert_eq!(missing.snapshot(), before);

    let out = missing.run(&["compat", "openspec", "list"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "Downloading the preset collection {repo_missing}..."
        )),
        "{err}"
    );
    assert!(err.contains(gone), "{err}");
    assert!(
        err.contains("Move to its latest commit with: openspec preset update"),
        "{err}"
    );
    assert_eq!(missing.snapshot(), before);

    // Cached path exists as a non-directory => collection-missing branch.
    let t2 = Temp::new();
    let (repo2, sha2) = setup_repo_link(&t2);
    let bad_dir = t2.cache_dir(&repo2, &sha2);
    fs::create_dir_all(bad_dir.parent().unwrap()).unwrap();
    fs::write(&bad_dir, "not a directory").unwrap();
    let before2 = t2.snapshot();
    let out = t2.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_collection_missing");
    assert_eq!(value["status"][0]["target"], "config.presets");
    assert_eq!(
        value["status"][0]["message"],
        format!("The preset collection {repo2} isn't downloaded yet.")
    );
    assert_eq!(value["status"][0]["fix"], "Download it with: openspec list");
    assert_eq!(t2.snapshot(), before2);
}

#[test]
fn preparation_read_only_lifecycle_and_non_preparing_commands() {
    let lifecycle = "lifecycle:\n  actions:\n    verify-tests:\n      instructions: Go\n";
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit(
        "acme/presets",
        &[("presets/strict.yaml", &format!("{PRESET}{lifecycle}"))],
    );
    t.config(&format!(
        "schema: spec-driven\n{}{lifecycle}",
        repo_link(&repo, &sha, &["strict"])
    ));
    t.change_with_meta("add-login", Some("preset: strict\n"));

    // Preparation uses readPreset semantics only; lifecycle conflicts do not
    // make preparing commands fail.
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!stderr(&out).contains("Downloading"));

    let out = t.run(&["compat", "openspec", "lifecycle", "actions", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let entry = &value["presets"][0];
    assert_eq!(entry["name"], "strict");
    let issue = entry["error"]["issues"][0].as_str().unwrap();
    assert!(issue.contains("'verify-tests'"), "{value}");
    let fix = entry["error"]["fix"].as_str().unwrap();
    assert!(
        fix.contains(&format!("presets/strict.yaml in {repo}")),
        "{value}"
    );
    assert!(
        fix.ends_with(
            "If you change the preset and it's already linked, then run: openspec preset update"
        ),
        "{value}"
    );
    assert!(
        fix.contains(&format!("Rename or remove 'verify-tests' in one of these files: presets/strict.yaml in {repo}, {}", t.config_path().display())),
        "{value}"
    );
    assert!(!value.to_string().contains(&sha), "{value}");

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "apply",
        "--change",
        "add-login",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let fix = value["lifecycleError"]["fix"].as_str().unwrap();
    assert!(
        fix.contains(&format!("presets/strict.yaml in {repo}")),
        "{value}"
    );
    assert!(fix.ends_with("openspec preset update"), "{value}");
    assert!(!value.to_string().contains(&sha), "{value}");

    // Non-preparing commands never download or spawn Git.
    let t2 = Temp::new();
    let (repo2, sha2) = setup_repo_link(&t2);
    t2.change_with_meta("add-login", Some("preset: strict\n"));
    let commands: Vec<Vec<&str>> = vec![
        vec!["version", "--json"],
        vec!["--help"],
        vec!["completion", "bash"],
        vec!["__complete", "changes"],
        vec!["doctor", "--json"],
        vec!["update", "--dry-run", "--json"],
        vec!["init", "--tools", "none"],
        vec!["store", "list", "--json"],
        vec!["config", "list", "--json"],
    ];
    for args in commands {
        let mut full = vec!["compat", "openspec"];
        full.extend(args.iter().copied());
        let out = t2.run(&full);
        assert_eq!(
            t2.connections(),
            0,
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        assert!(!t2.cache_dir(&repo2, &sha2).exists(), "{args:?}");
    }
}

#[test]
fn extract_prepares_existing_repo_links_and_keeps_local_only_target() {
    // Success downloads an uncached existing repo link, prints the notice,
    // then creates a local path link alongside it.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t.config(&format!(
        "schema: spec-driven\npresets:\n  - repo: {repo}\n    sha: {sha}\n    use: [strict]\nrules:\n  proposal:\n    - project rule\n"
    ));
    let folder = t.root.join("extracted");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(
        stderr(&out).contains(&format!("Downloading the preset collection {repo}...")),
        "{}",
        stderr(&out)
    );
    assert!(folder.join("presets/mine.yaml").is_file());
    let config = t.config_text();
    assert!(config.contains(&format!("- repo: {repo}")), "{config}");
    assert!(
        config.contains(&format!("- path: {}", folder.display())),
        "{config}"
    );
    assert!(config.contains("use: [mine]"), "{config}");
    assert!(text(&out).contains("Created the preset mine:"));

    // Download failure blocks extraction before any write.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let gone = "3f9c2e1a7b5d4c0e9f8a1b2c3d4e5f6a7b8c9d0e";
    t2.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t2.config(&format!(
        "schema: spec-driven\npresets:\n  - repo: {repo2}\n    sha: {gone}\n    use: [strict]\nrules:\n  proposal:\n    - project rule\n"
    ));
    let folder2 = t2.root.join("extracted-fail");
    let before = t2.snapshot();
    let out = t2.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder2.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains(&format!("Downloading the preset collection {repo2}...")));
    assert!(stderr(&out).contains(gone));
    assert!(!folder2.exists());
    assert_eq!(t2.snapshot(), before);

    // A repo URL is not a valid local extract target.
    let t3 = Temp::new();
    t3.config("schema: spec-driven\ncontext: keep\n");
    let repo_url = "https://github.com/acme/presets";
    let folder3 = t3.root.join("never-created");
    let before3 = t3.snapshot();
    let out = t3.run(&["compat", "openspec", "preset", "extract", "mine", repo_url]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("The preset collection must be a folder on this machine."),
        "{err}"
    );
    assert!(!folder3.exists());
    assert_eq!(t3.snapshot(), before3);
}

#[test]
fn cache_name_uses_ascii_replacement_and_case_insensitive_suffix() {
    let t = Temp::new();
    let repo = "git@git.example.com:acme/PRESETS.GIT".to_owned();
    let sha = t.commit("acme/PRESETS.GIT", &[("presets/strict.yaml", PRESET)]);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let presets_root = t.data().join("openspec/presets");
    let names: Vec<String> = fs::read_dir(&presets_root)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(
        names[0].starts_with("PRESETS-") && !names[0].starts_with("PRESETS.GIT-"),
        "{names:?}"
    );
    assert!(presets_root.join(&names[0]).join(&sha).is_dir());

    // Unicode path characters are replaced by ASCII '-' in the parent name.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/café");
    let sha2 = t2.commit("acme/café", &[("presets/strict.yaml", PRESET)]);
    t2.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo2, &sha2, &["strict"])
    ));
    let out = t2.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let names2: Vec<String> = fs::read_dir(t2.data().join("openspec/presets"))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names2[0].starts_with("caf--"), "{names2:?}");
}

#[test]
fn missing_global_data_dir_fails_closed_without_relative_cache() {
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo, &sha, &["strict"])
    ));
    let before = t.snapshot();
    let removes = ["HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"];
    let out = t.run_with(&["compat", "openspec", "list", "--json"], &[], &removes);
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("Downloading"));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_download_failed");
    assert_eq!(value["status"][0]["target"], "preset");
    let message = value["status"][0]["message"].as_str().unwrap();
    assert_eq!(
        message,
        format!(
            "Couldn't download the preset collection {repo}: couldn't determine the global data directory."
        )
    );
    assert_eq!(
        value["status"][0]["fix"],
        "Set HOME or XDG_DATA_HOME so OpenSpec can store downloaded presets."
    );
    assert!(!t.project().join("presets").exists());
    assert_eq!(t.snapshot(), before);

    let subdir = t.project().join("nested");
    fs::create_dir_all(&subdir).unwrap();
    let before_nested = t.snapshot();
    let out = t.run_env(
        &subdir,
        &["compat", "openspec", "list", "--json"],
        &[],
        &removes,
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        json(&out)["status"][0]["message"].as_str().unwrap(),
        message
    );
    assert!(!subdir.join("presets").exists());
    assert_eq!(t.snapshot(), before_nested);

    let add_temp = Temp::new();
    add_temp.config("schema: spec-driven\ncontext: keep\n");
    let before_add = add_temp.snapshot();
    let out = add_temp.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "strict",
            "https://github.com/acme/presets",
        ],
        &[],
        &removes,
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(
            "Couldn't download the preset collection https://github.com/acme/presets: couldn't determine the global data directory."
        ),
        "{err}"
    );
    assert!(
        err.contains("Fix: Set HOME or XDG_DATA_HOME so OpenSpec can store downloaded presets."),
        "{err}"
    );
    assert!(!add_temp.project().join("presets").exists());
    assert_eq!(add_temp.snapshot(), before_add);

    // Local-folder adds need no global data directory.
    let local = add_temp.collection("base");
    add_temp.preset(&local, "strict", PRESET);
    let out = add_temp.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "strict",
            local.to_str().unwrap(),
        ],
        &[],
        &removes,
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!add_temp.project().join("presets").exists());
}

#[test]
fn add_preserves_unrelated_concurrent_edits_and_uses_current_conflicts() {
    // Unrelated concurrent setting/comment survives the network-bound edit.
    let t = Temp::new();
    let repo = t.url("acme/presets");
    let sha = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t.config("schema: spec-driven\n");
    let out = t.run_with(
        &["compat", "openspec", "preset", "add", "strict", &repo],
        &[
            ("FAKE_SSH_EDIT_FILE", t.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_APPEND", "# concurrent\ncontext: preserved"),
        ],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = t.config_text();
    assert!(
        config.contains("# concurrent\ncontext: preserved\n"),
        "{config}"
    );
    assert!(config.contains("schema: spec-driven"), "{config}");
    assert!(config.contains(&format!("- repo: {repo}")), "{config}");
    assert!(config.contains(&format!("sha: {sha}")), "{config}");
    assert!(config.contains("use: [strict]"), "{config}");

    // A concurrent unrelated link entry is preserved and indexed correctly.
    let t2 = Temp::new();
    let repo2 = t2.url("acme/presets");
    let sha2 = t2.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t2.config("schema: spec-driven\n");
    let extra = t2.root.join("extra-local");
    let concurrent = format!(
        "schema: spec-driven\npresets:\n  - path: {}\n    use: [other]\n# concurrent link\n",
        extra.display()
    );
    let source = t2.root.join("concurrent-extra.yaml");
    fs::write(&source, &concurrent).unwrap();
    let out = t2.run_with(
        &["compat", "openspec", "preset", "add", "strict", &repo2],
        &[
            ("FAKE_SSH_EDIT_FILE", t2.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_SOURCE", source.to_str().unwrap()),
        ],
        &[],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = t2.config_text();
    assert!(
        config.contains(&format!("path: {}", extra.display())),
        "{config}"
    );
    assert!(config.contains("use: [other]"), "{config}");
    assert!(config.contains("# concurrent link"), "{config}");
    assert!(config.contains(&format!("repo: {repo2}")), "{config}");
    assert!(config.contains(&format!("sha: {sha2}")), "{config}");
    assert!(!text(&out).contains("New changes now use the preset"));

    // Concurrent conflict on the current link state reports the add conflict.
    let t3 = Temp::new();
    let repo3 = t3.url("acme/presets");
    t3.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
    t3.config("schema: spec-driven\n");
    let other_repo = "https://github.com/other/presets";
    let other_sha = "0123456789abcdef0123456789abcdef01234567";
    let conflict = format!(
        "schema: spec-driven\n{}",
        repo_link(other_repo, other_sha, &["strict"])
    );
    let source3 = t3.root.join("concurrent-conflict.yaml");
    fs::write(&source3, &conflict).unwrap();
    let out = t3.run_with(
        &["compat", "openspec", "preset", "add", "strict", &repo3],
        &[
            ("FAKE_SSH_EDIT_FILE", t3.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_SOURCE", source3.to_str().unwrap()),
        ],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!("'strict' is already linked from {other_repo}.")),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "To use this one instead, remove 'strict' from presets in {} first.",
            t3.config_path().display()
        )),
        "{err}"
    );
    assert_eq!(t3.config_text(), conflict);
    assert!(!t3.config_text().contains(&repo3));

    // A semantic concurrent link removal fails closed rather than overwriting.
    let t4 = Temp::new();
    let repo4 = t4.url("acme/presets");
    let old4 = t4.commit(
        "acme/presets",
        &[
            ("presets/strict.yaml", PRESET),
            ("presets/lightweight.yaml", PRESET),
        ],
    );
    t4.config(&format!(
        "schema: spec-driven\n{}",
        repo_link(&repo4, &old4, &["strict"])
    ));
    let removed = "schema: spec-driven\ncontext: removed-link\n";
    let source4 = t4.root.join("concurrent-removed.yaml");
    fs::write(&source4, removed).unwrap();
    let out = t4.run_with(
        &[
            "compat",
            "openspec",
            "preset",
            "add",
            "lightweight",
            repo4.trim_end_matches(".git"),
        ],
        &[
            ("FAKE_SSH_EDIT_FILE", t4.config_path().to_str().unwrap()),
            ("FAKE_SSH_EDIT_SOURCE", source4.to_str().unwrap()),
        ],
        &[],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "{} changed while OpenSpec was adding its presets.",
            t4.config_path().display()
        )),
        "{err}"
    );
    assert!(err.contains("Fix: Run the command again."), "{err}");
    assert_eq!(t4.config_text(), removed);
}

#[test]
fn update_concurrency_link_add_remove_and_key_removal_returns_config_changed() {
    for (label, initial_links, edited_links) in [
        (
            "add-link-entry",
            "OWN",
            "  - path: /tmp/extra-presets\n    use: [extra]\nOWN",
        ),
        (
            "remove-link-entry",
            "  - path: /tmp/extra-presets\n    use: [extra]\nOWN",
            "OWN",
        ),
        ("remove-presets-key", "OWN", ""),
    ] {
        let t = Temp::new();
        let repo = t.url("acme/presets");
        let old = t.commit("acme/presets", &[("presets/strict.yaml", PRESET)]);
        let new = t.commit(
            "acme/presets",
            &[("presets/strict.yaml", "schema: spec-driven\ncontext: Hi\n")],
        );
        let own = format!("  - repo: {repo}\n    sha: {old}\n    use: [strict]\n");
        let initial = format!(
            "schema: spec-driven\npresets:\n{}",
            initial_links.replace("OWN", &own)
        );
        let edited_presets = edited_links.replace("OWN", &own);
        let edited = if edited_presets.is_empty() {
            "schema: spec-driven\ncontext: kept\n".to_owned()
        } else {
            format!("schema: spec-driven\npresets:\n{edited_presets}")
        };
        t.config(&initial);
        let edited_path = t.root.join(format!("edited-{label}.yaml"));
        fs::write(&edited_path, &edited).unwrap();
        let out = t.run_with(
            &["compat", "openspec", "preset", "update"],
            &[
                ("FAKE_SSH_EDIT_FILE", t.config_path().to_str().unwrap()),
                ("FAKE_SSH_EDIT_SOURCE", edited_path.to_str().unwrap()),
            ],
            &[],
        );
        assert_eq!(out.status.code(), Some(1), "{label}");
        let err = stderr(&out);
        assert!(
            err.contains(&format!(
                "{} changed while OpenSpec was updating its presets.",
                t.config_path().display()
            )),
            "{label}: {err}"
        );
        assert!(
            err.contains("Fix: Run the command again."),
            "{label}: {err}"
        );
        assert_eq!(t.config_text(), edited, "{label}");
        let _ = new;
    }
}
