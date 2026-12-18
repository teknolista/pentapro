use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

const RULE: &str = "════════════════════════════════════════════════════════════";
const SECTION_RULE: &str = "────────────────────────────────────────────────────────────";
const FOOTER: &str = "Use openspec list --changes or openspec list --specs for detailed views";

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp {
    root: PathBuf,
    home: PathBuf,
    project: PathBuf,
    neutral: PathBuf,
}

impl Temp {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pentapro-view-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).unwrap();
        #[cfg(windows)]
        let root = fs::canonicalize(&root).unwrap();
        let home = root.join("home");
        let project = root.join("project");
        let neutral = root.join("neutral");
        for directory in [&home, &project, &neutral] {
            fs::create_dir_all(directory).unwrap();
        }
        Self {
            root,
            home,
            project,
            neutral,
        }
    }

    fn project(&self) -> &Path {
        &self.project
    }

    fn write(&self, relative: &str, bytes: &str) {
        self.write_in(&self.project, relative, bytes);
    }

    fn write_in(&self, base: &Path, relative: &str, bytes: &str) {
        let path = base.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn mkdir(&self, relative: &str) {
        fs::create_dir_all(self.project.join(relative)).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        let mut all = vec!["view"];
        all.extend_from_slice(args);
        self.run_compat(&all)
    }

    fn run_in(&self, directory: &Path, args: &[&str]) -> Output {
        let mut all = vec!["view"];
        all.extend_from_slice(args);
        self.run_compat_in(directory, &all)
    }

    fn run_compat(&self, args: &[&str]) -> Output {
        self.run_compat_in(&self.project, args)
    }

    fn run_compat_in(&self, directory: &Path, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(directory)
            .env("HOME", &self.home)
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("USERPROFILE")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME");
        #[cfg(windows)]
        command
            .env("APPDATA", self.home.join("AppData").join("Roaming"))
            .env("LOCALAPPDATA", self.home.join("AppData").join("Local"));
        command
            .arg("compat")
            .arg("openspec")
            .args(args)
            .output()
            .unwrap()
    }

    fn registry_one(&self, id: &str, root: &Path) {
        #[cfg(windows)]
        let path = self
            .home
            .join("AppData")
            .join("Local")
            .join("openspec")
            .join("stores")
            .join("registry.yaml");
        #[cfg(not(windows))]
        let path = self.home.join(".local/share/openspec/stores/registry.yaml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            path,
            format!(
                "version: 1\nstores:\n  {id}:\n    backend:\n      type: git\n      local_path: {}\n",
                root.display()
            ),
        )
        .unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).ok();
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn lines(output: &Output) -> Vec<String> {
    stdout(output).lines().map(str::to_owned).collect()
}

fn spec(requirement_count: usize) -> String {
    let mut text =
        String::from("# Capability\n\n## Purpose\n\nA capability.\n\n## Requirements\n\n");
    for index in 0..requirement_count {
        text.push_str(&format!(
            "### Requirement: R{index}\n\nThe system SHALL behave.\n\n#### Scenario: S\n\n- **WHEN** a\n- **THEN** b\n\n"
        ));
    }
    text
}

fn snapshot(directory: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, directory: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                walk(root, &path, files);
            } else if file_type.is_file() {
                files.insert(
                    path.strip_prefix(root).unwrap().to_path_buf(),
                    fs::read(&path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(directory, directory, &mut files);
    files
}

#[test]
fn empty_project_matches_the_pinned_dashboard() {
    let temp = Temp::new();
    temp.mkdir("openspec");

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stderr.is_empty());
    let expected = format!(
        "\nOpenSpec Dashboard\n\n{RULE}\nSummary:\n  ● Specifications: 0 specs, 0 requirements\n  ● Active Changes: 0 in progress\n  ● Completed Changes: 0\n\n{RULE}\n\n{FOOTER}\n"
    );
    assert_eq!(stdout(&output), expected);
    assert!(!stdout(&output).contains('\u{1b}'));
}

#[test]
fn mixed_project_renders_summary_sections_bars_and_workflow() {
    let temp = Temp::new();
    temp.mkdir("openspec/changes/draft-change");
    temp.write(
        "openspec/changes/active-change/tasks.md",
        "- [x] One\n- [ ] Two\n",
    );
    temp.write("openspec/changes/done-change/tasks.md", "- [x] One\n");
    temp.write("openspec/specs/alpha/spec.md", &spec(1));
    temp.write("openspec/specs/nested/beta/spec.md", &spec(2));

    let before = snapshot(temp.project());
    let output = temp.run(&[]);
    let after = snapshot(temp.project());
    assert_eq!(before, after, "view must not write project files");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(output.stderr.is_empty());

    let text = stdout(&output);
    assert!(!text.contains('\u{1b}'), "piped stdout must be plain");
    assert!(text.contains("  ● Specifications: 2 specs, 3 requirements"));
    assert!(text.contains("  ● Draft Changes: 1"));
    assert!(text.contains("  ● Active Changes: 1 in progress"));
    assert!(text.contains("  ● Completed Changes: 1"));
    assert!(text.contains("  ● Task Progress: 1/2 (50% complete)"));
    assert!(text.contains(SECTION_RULE));
    let bar = "█".repeat(10) + &"░".repeat(10);
    assert!(text.contains(&format!("  ◉ {:<30} [{}] 50%", "active-change", bar)));
    assert!(text.contains("    └─ [spec-driven] proposal→ specs design tasks✓"));
    assert!(text.contains("  ○ draft-change"));
    assert!(text.contains("  ✓ done-change"));

    let spec_lines: Vec<&str> = text
        .lines()
        .filter(|line| line.trim_start().starts_with('▪'))
        .collect();
    assert_eq!(
        spec_lines,
        [
            format!("  ▪ {:<30} 2 requirements", "nested/beta"),
            format!("  ▪ {:<30} 1 requirement", "alpha"),
        ]
    );
    assert!(text.ends_with(&format!("\n{RULE}\n\n{FOOTER}\n")));
}

#[test]
fn dot_directory_changes_are_included_and_archive_is_excluded() {
    let temp = Temp::new();
    temp.write("openspec/changes/.dot-change/tasks.md", "- [ ] Pending\n");
    temp.write(
        "openspec/changes/archive/2026-01-01-shipped/tasks.md",
        "- [ ] Pending\n",
    );

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(text.contains("  ◉ .dot-change"));
    assert!(!text.contains("2026-01-01-shipped"));
    assert!(!text.contains("archive"));
    assert!(text.contains("  ● Active Changes: 1 in progress"));
}

#[test]
fn active_changes_order_by_ratio_then_name() {
    let temp = Temp::new();
    temp.write(
        "openspec/changes/alpha-change/tasks.md",
        "- [ ] One\n- [ ] Two\n",
    );
    temp.write(
        "openspec/changes/beta-change/tasks.md",
        "- [x] One\n- [ ] Two\n",
    );
    temp.write(
        "openspec/changes/delta-change/tasks.md",
        "- [x] One\n- [ ] Two\n",
    );
    temp.write(
        "openspec/changes/gamma-change/tasks.md",
        "- [x] One\n- [x] Two\n- [ ] Three\n",
    );

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let names: Vec<String> = lines(&output)
        .into_iter()
        .filter(|line| line.contains('◉'))
        .map(|line| {
            let rest = line.split_once('◉').unwrap().1.trim_start();
            rest[..rest.find('[').unwrap()].trim().to_owned()
        })
        .collect();
    assert_eq!(
        names,
        [
            "alpha-change",
            "beta-change",
            "delta-change",
            "gamma-change"
        ]
    );
}

#[cfg(unix)]
#[test]
fn spec_discovery_counts_and_sorts_recursively_without_following_directory_links() {
    use std::os::unix::fs::symlink;

    let temp = Temp::new();
    temp.write("openspec/specs/alpha/spec.md", &spec(1));
    temp.write("openspec/specs/nested/beta/spec.md", &spec(2));
    temp.write("openspec/specs/.hidden/spec.md", &spec(5));
    temp.write("openspec/specs/broken/spec.md", "# no sections\n");
    temp.write("openspec/specs/spec.md", &spec(9));
    temp.write("shared/spec.md", &spec(2));
    temp.write("others/gamma/spec.md", &spec(7));
    fs::create_dir_all(temp.project().join("openspec/specs/linked")).unwrap();
    symlink(
        "../../../shared/spec.md",
        temp.project().join("openspec/specs/linked/spec.md"),
    )
    .unwrap();
    symlink(
        "../../../others",
        temp.project().join("openspec/specs/linkdir"),
    )
    .unwrap();

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let spec_lines: Vec<&str> = text
        .lines()
        .filter(|line| line.trim_start().starts_with('▪'))
        .collect();
    assert_eq!(
        spec_lines,
        [
            format!("  ▪ {:<30} 2 requirements", "linked"),
            format!("  ▪ {:<30} 2 requirements", "nested/beta"),
            format!("  ▪ {:<30} 1 requirement", "alpha"),
            format!("  ▪ {:<30} 0 requirements", "broken"),
        ]
    );
    assert!(!text.contains("gamma"));
    assert!(!text.contains("hidden"));
}

#[test]
fn workflow_states_skip_specs_and_warn_without_hiding_changes() {
    let temp = Temp::new();
    temp.write(
        "openspec/changes/skip-change/.openspec.yaml",
        "schema: spec-driven\nskip_specs: true\n",
    );
    temp.write("openspec/changes/skip-change/proposal.md", "# Proposal\n");
    temp.write("openspec/changes/skip-change/tasks.md", "- [ ] Refactor\n");
    temp.write(
        "openspec/changes/broken/.openspec.yaml",
        "schema: missing-workflow\n",
    );
    temp.write("openspec/changes/broken/tasks.md", "- [ ] Pending\n");

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let error = stderr(&output);
    assert!(
        error.contains("Could not load workflow status for \"broken\":")
            && error.contains("Unknown schema 'missing-workflow'"),
        "{error}"
    );
    let text = stdout(&output);
    assert!(text.contains("  ● Active Changes: 2 in progress"));
    assert!(text.contains("  ● Task Progress: 0/2 (0% complete)"));
    assert!(text.contains("    └─ [spec-driven] proposal✓ specs (skipped) design→ tasks✓"));
    assert_eq!(
        text.lines().filter(|line| line.contains("└─")).count(),
        1,
        "the broken change keeps task progress but has no workflow line"
    );
}

#[test]
fn workflow_warnings_sanitize_control_characters() {
    let temp = Temp::new();
    temp.write(
        "openspec/changes/broken/.openspec.yaml",
        r#"{"schema":"missing\u001b[2J\u009bH\r\nFORGED"}"#,
    );
    temp.write("openspec/changes/broken/tasks.md", "- [ ] Pending\n");

    let output = temp.run(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let error = stderr(&output);
    assert!(
        error.contains("Unknown schema 'missing?[2J?H??FORGED'"),
        "{error}"
    );
    assert!(
        !error.contains('\u{1b}'),
        "warning must not emit terminal controls"
    );
    assert!(stdout(&output).contains("  ● Task Progress: 0/1 (0% complete)"));
}

#[test]
fn store_selection_prints_the_banner_and_renders_the_store_root() {
    let temp = Temp::new();
    let store = temp.root.join("stores/acme");
    fs::create_dir_all(store.join("openspec/specs/alpha")).unwrap();
    fs::create_dir_all(store.join("openspec/changes/archive")).unwrap();
    fs::create_dir_all(store.join(".openspec-store")).unwrap();
    fs::write(store.join("openspec/config.yaml"), "version: 1\n").unwrap();
    fs::write(
        store.join(".openspec-store/store.yaml"),
        "version: 1\nid: acme\n",
    )
    .unwrap();
    fs::write(store.join("openspec/specs/alpha/spec.md"), spec(1)).unwrap();
    temp.registry_one("acme", &store);

    let output = temp.run_in(&temp.neutral, &["--store", "acme"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let banner = stderr(&output);
    assert!(
        banner.starts_with("Using OpenSpec root: acme ("),
        "{banner}"
    );
    assert!(
        banner.contains(&fs::canonicalize(&store).unwrap().display().to_string()),
        "{banner}"
    );
    assert!(
        stdout(&output).contains("  ● Specifications: 1 specs, 1 requirements"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn usage_and_resolution_failures_exit_one_with_the_pinned_channel() {
    let temp = Temp::new();

    let no_root = temp.run(&[]);
    assert_eq!(no_root.status.code(), Some(1));
    assert!(no_root.stdout.is_empty());
    assert_eq!(stderr(&no_root), "No openspec directory found\n");

    let json = temp.run(&["--json"]);
    assert_eq!(json.status.code(), Some(1));
    assert!(json.stdout.is_empty());
    assert_eq!(stderr(&json), "error: unknown option '--json'\n");

    let extra = temp.run(&["extra"]);
    assert_eq!(extra.status.code(), Some(1));
    assert_eq!(
        stderr(&extra),
        "error: too many arguments for 'view'. Expected 0 arguments but got 1.\n"
    );

    let unknown = temp.run(&["--bogus"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(stderr(&unknown), "error: unknown option '--bogus'\n");

    let missing = temp.run(&["--store"]);
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(
        stderr(&missing),
        "error: option '--store <id>' argument missing\n"
    );

    let missing_before_flag = temp.run(&["--store", "--no-color"]);
    assert_eq!(missing_before_flag.status.code(), Some(1));
    assert_eq!(
        stderr(&missing_before_flag),
        "error: option '--store <id>' argument missing\n"
    );

    let store_path = temp.run(&["--store-path", "/tmp/store"]);
    assert_eq!(store_path.status.code(), Some(1));
    let store_error = stderr(&store_path);
    assert!(store_error.contains("✖ Error: --store-path is not supported"));
    assert!(store_error.contains("Fix: openspec store register <path>"));

    let help = temp.run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).contains("Usage: pentapro compat openspec view [options]"));
}

#[test]
fn no_color_keeps_piped_output_identical() {
    let temp = Temp::new();
    temp.write(
        "openspec/changes/active-change/tasks.md",
        "- [x] One\n- [ ] Two\n",
    );

    let plain = temp.run(&[]);
    let no_color = temp.run(&["--no-color"]);
    let global_no_color = temp.run_compat(&["--no-color", "view"]);
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(no_color.status.code(), Some(0), "{}", stderr(&no_color));
    assert_eq!(
        global_no_color.status.code(),
        Some(0),
        "{}",
        stderr(&global_no_color)
    );
    assert_eq!(plain.stdout, no_color.stdout);
    assert_eq!(plain.stdout, global_no_color.stdout);
    assert!(!stdout(&plain).contains('\u{1b}'));
}

#[cfg(unix)]
#[test]
fn view_refuses_an_out_of_project_symlinked_spec_file() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new();
    let spec_dir = temp.project().join("openspec/specs/alpha");
    fs::create_dir_all(&spec_dir).unwrap();
    let outside = temp.root.join("outside-spec.md");
    fs::write(
        &outside,
        "# Outside\n\n## Purpose\n\nx\n\n## Requirements\n",
    )
    .unwrap();
    symlink(&outside, spec_dir.join("spec.md")).unwrap();

    let out = temp.run(&[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("outside the allowed directory"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(unix)]
#[test]
fn view_does_not_hang_on_a_config_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    let config = temp.project().join("openspec/config.yaml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let out = temp.run(&[]);
    assert_eq!(out.status.code(), Some(0));
}

#[cfg(unix)]
#[test]
fn view_does_not_hang_on_a_config_fifo_with_an_active_change() {
    use std::process::Command;
    let temp = Temp::new();
    temp.mkdir("openspec/changes/active");
    temp.write("openspec/changes/active/tasks.md", "- [ ] one\n");
    let config = temp.project().join("openspec/config.yaml");
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let out = temp.run(&[]);
    assert_eq!(out.status.code(), Some(0));
}

#[cfg(unix)]
#[test]
fn view_without_a_project_does_not_hang_on_a_global_config_fifo() {
    use std::process::Command;
    let temp = Temp::new();
    let config = temp.home.join(".config/openspec/config.json");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    assert!(
        Command::new("mkfifo")
            .arg(&config)
            .status()
            .unwrap()
            .success()
    );
    let out = temp.run_in(&temp.neutral, &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("No openspec directory found"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn interactive_view_quits_cleanly_on_a_pty() {
    if Command::new("script").arg("--version").output().is_err() {
        return;
    }
    let temp = Temp::new();
    temp.write(
        "openspec/specs/alpha/spec.md",
        "# alpha\n\n## Purpose\n\nA capability used by the interactive test.\n\n## Requirements\n\n### Requirement: R\nx\n\n#### Scenario: S\n- **WHEN** x\n- **THEN** y\n",
    );
    let binary = env!("CARGO_BIN_EXE_pentapro");
    #[cfg(target_os = "linux")]
    let command = format!("printf 'q' | script -qec '{binary} compat openspec view' /dev/null");
    #[cfg(target_os = "macos")]
    let command = format!("printf 'q' | script -q /dev/null '{binary}' compat openspec view");
    let out = Command::new("bash")
        .arg("-c")
        .arg(command)
        .current_dir(temp.project())
        .env("HOME", &temp.home)
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("OpenSpec Dashboard"), "{text}");
    assert!(!text.contains("✖ Error"));
}
