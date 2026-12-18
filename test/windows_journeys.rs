//! Native Windows behavioural journey (I9-D-21).
//!
//! The Linux/POSIX differential suite is intentionally not run on Windows;
//! this test exercises the portable command surface with Windows paths.
#![cfg(windows)]

use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "pentapro-windows-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        let path = fs::canonicalize(&path).unwrap();
        fs::create_dir(path.join("project")).unwrap();
        fs::create_dir(path.join("home")).unwrap();
        Self(path)
    }

    fn project(&self) -> PathBuf {
        self.0.join("project")
    }

    fn home(&self) -> PathBuf {
        self.0.join("home")
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pentapro"))
            .current_dir(self.project())
            .env("HOME", self.home())
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("USERPROFILE")
            .env_remove("APPDATA")
            .env_remove("LOCALAPPDATA")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .args(args)
            .output()
            .unwrap()
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(self.project())
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

const SPEC: &str = "# Alpha Specification\n\n## Purpose\n\nAlpha purpose.\n\n## Requirements\n\n### Requirement: Alpha\nThe system SHALL alpha.\n\n#### Scenario: Alpha\n- **WHEN** alpha\n- **THEN** beta\n";

const PROPOSAL: &str = "# Proposal\n\n## Why\n\nNeed the feature for the journey.\n\n## What Changes\n\n- Add beta.\n\n## Capabilities\n\n### New Capabilities\n\n### Modified Capabilities\n\n- alpha: add beta\n\n## Impact\n\nnone\n";

const DELTA: &str = "## ADDED Requirements\n### Requirement: Beta\nThe system SHALL beta.\n\n#### Scenario: Beta\n- **WHEN** beta\n- **THEN** gamma\n";

#[test]
fn native_windows_journey() {
    let temp = Temp::new();
    let project = temp.project();
    fs::create_dir_all(project.join("openspec/changes/archive")).unwrap();
    fs::create_dir_all(project.join("openspec/specs/alpha")).unwrap();
    fs::write(
        project.join("openspec/config.yaml"),
        "schema: spec-driven\n",
    )
    .unwrap();
    fs::write(project.join("openspec/specs/alpha/spec.md"), SPEC).unwrap();

    let version = temp.run(&["--version"]);
    assert!(version.status.success());

    let init = temp.run(&["init", "--json"]);
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    assert!(project.join("pentapro/product").is_dir());
    let dry_run = temp.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(
        dry_run.status.success(),
        "{}",
        String::from_utf8_lossy(&dry_run.stderr)
    );

    let list = temp.json(&["compat", "openspec", "list", "--specs", "--json"]);
    assert_eq!(list["specs"][0]["id"], "alpha");

    let show = temp.json(&[
        "compat", "openspec", "show", "alpha", "--type", "spec", "--json",
    ]);
    assert_eq!(show["id"], "alpha");

    let created = temp.run(&["compat", "openspec", "new", "change", "add-feature"]);
    assert!(
        created.status.success(),
        "{}",
        String::from_utf8_lossy(&created.stderr)
    );
    assert!(
        project
            .join("openspec/changes/add-feature/.openspec.yaml")
            .is_file()
    );
    fs::create_dir_all(project.join("openspec/changes/add-feature/specs/alpha")).unwrap();
    fs::write(
        project.join("openspec/changes/add-feature/proposal.md"),
        PROPOSAL,
    )
    .unwrap();
    fs::write(
        project.join("openspec/changes/add-feature/specs/alpha/spec.md"),
        DELTA,
    )
    .unwrap();

    let changes = temp.json(&["compat", "openspec", "list", "--json"]);
    assert!(
        changes["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|change| change["name"] == "add-feature")
    );

    let change = temp.json(&[
        "compat",
        "openspec",
        "show",
        "add-feature",
        "--type",
        "change",
        "--json",
    ]);
    assert_eq!(change["id"], "add-feature");

    let validation = temp.run(&["compat", "openspec", "validate", "--all", "--json"]);
    assert!(
        validation.status.success(),
        "{}",
        String::from_utf8_lossy(&validation.stdout)
    );

    let context = temp.run(&["compat", "openspec", "context", "--json"]);
    assert!(
        context.status.success(),
        "{}",
        String::from_utf8_lossy(&context.stderr)
    );
    let doctor = temp.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(
        doctor.status.success(),
        "{}",
        String::from_utf8_lossy(&doctor.stderr)
    );

    temp.git(&["init", "-q"]);
    temp.git(&["config", "user.email", "test@example.com"]);
    temp.git(&["config", "user.name", "Test"]);
    fs::write(project.join("README.md"), "seed\n").unwrap();
    temp.git(&["add", "README.md"]);
    temp.git(&["commit", "-qm", "seed"]);
    let receipt = project.join(".git/receipt.json");
    let exec = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&project)
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("USERPROFILE")
        .env_remove("APPDATA")
        .env_remove("LOCALAPPDATA")
        .args([
            "receipt",
            "exec",
            "--repo",
            project.to_str().unwrap(),
            "--receipt",
            receipt.to_str().unwrap(),
            "--timeout",
            "5",
            "--",
            "cmd",
            "/c",
            "exit 0",
        ])
        .output()
        .unwrap();
    assert!(
        exec.status.success(),
        "{}",
        String::from_utf8_lossy(&exec.stderr)
    );
    let verify = temp.run(&[
        "receipt",
        "verify",
        "--receipt",
        receipt.to_str().unwrap(),
        "--json",
    ]);
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

fn seed_repository(temp: &Temp) {
    let project = temp.project();
    temp.git(&["init", "-q"]);
    temp.git(&["config", "user.email", "test@example.com"]);
    temp.git(&["config", "user.name", "Test"]);
    fs::write(project.join("README.md"), "seed\n").unwrap();
    temp.git(&["add", "README.md"]);
    temp.git(&["commit", "-qm", "seed"]);
}

fn powershell_path(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

#[test]
fn hard_link_guard_refuses_two_links_and_symlinks() {
    let temp = Temp::new();
    let project = temp.project();
    seed_repository(&temp);

    let init = temp.run(&[
        "run",
        "init",
        "--run-id",
        "single",
        "--objective",
        "link guard",
        "--json",
    ]);
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    let check = temp.run(&["run", "check", "--run-id", "single", "--json"]);
    assert!(
        check.status.success(),
        "one-link record was refused: {}",
        String::from_utf8_lossy(&check.stderr)
    );

    let record = project.join("docs/agents/runs/single/run.json");
    let linked = project.join("docs/agents/runs/single/run.linked.json");
    fs::hard_link(&record, &linked).unwrap();
    let refused = temp.run(&["run", "check", "--run-id", "single", "--json"]);
    assert!(!refused.status.success(), "two-link record was accepted");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("Refusing"),
        "{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    fs::remove_file(&linked).unwrap();

    let symlink = project.join("docs/agents/runs/symlink/run.json");
    fs::create_dir_all(symlink.parent().unwrap()).unwrap();
    match std::os::windows::fs::symlink_file(&record, &symlink) {
        Ok(()) => {
            let refused = temp.run(&["run", "check", "--run-id", "symlink", "--json"]);
            assert!(!refused.status.success(), "symlinked record was accepted");
            assert!(
                String::from_utf8_lossy(&refused.stderr).contains("Refusing"),
                "{}",
                String::from_utf8_lossy(&refused.stderr)
            );
        }
        Err(error) => panic!(
            "I11-WIN-LINK unavailable: cannot create a file symlink ({error}); enable Developer Mode or run elevated"
        ),
    }
}

#[test]
fn delayed_grandchild_tree_is_terminated() {
    let temp = Temp::new();
    let project = temp.project();
    seed_repository(&temp);

    // Positive control: the script writes its markers when not killed. It has no
    // sleep so a slow runner cannot consume the receipt timeout before the
    // marker exists; the delayed marker is exercised by the negative case.
    let control = project.join("control");
    fs::create_dir_all(&control).unwrap();
    let control_ready = control.join("ready.txt");
    let control_pid = control.join("pid.txt");
    let control_final = control.join("final.txt");
    let control_script = control.join("grandchild.ps1");
    fs::write(
        &control_script,
        format!(
            "[System.IO.File]::WriteAllText('{}', [string]$PID)\n\
             [System.IO.File]::WriteAllText('{}', 'ready')\n\
             [System.IO.File]::WriteAllText('{}', 'final')\n",
            powershell_path(&control_pid),
            powershell_path(&control_ready),
            powershell_path(&control_final)
        ),
    )
    .unwrap();
    let control_run = temp.run(&[
        "receipt",
        "exec",
        "--repo",
        project.to_str().unwrap(),
        "--receipt",
        control.join("receipt.json").to_str().unwrap(),
        "--timeout",
        "60",
        "--",
        "powershell",
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        control_script.to_str().unwrap(),
    ]);
    assert!(
        control_run.status.success(),
        "positive control failed: {}",
        String::from_utf8_lossy(&control_run.stderr)
    );
    assert!(
        control_final.is_file(),
        "positive control did not write the final marker"
    );

    // Negative case: the direct child sleeps while the grandchild writes a
    // readiness marker and a delayed final marker.
    let timeout_dir = project.join("timeout");
    fs::create_dir_all(&timeout_dir).unwrap();
    let ready = timeout_dir.join("ready.txt");
    let pid_file = timeout_dir.join("pid.txt");
    let final_marker = timeout_dir.join("final.txt");
    let grandchild = timeout_dir.join("grandchild.ps1");
    fs::write(
        &grandchild,
        format!(
            "[System.IO.File]::WriteAllText('{}', [string]$PID)\n\
             [System.IO.File]::WriteAllText('{}', 'ready')\n\
             Start-Sleep -Seconds 30\n\
             [System.IO.File]::WriteAllText('{}', 'final')\n",
            powershell_path(&pid_file),
            powershell_path(&ready),
            powershell_path(&final_marker)
        ),
    )
    .unwrap();
    let child_script = timeout_dir.join("child.ps1");
    fs::write(
        &child_script,
        format!(
            "Start-Process -FilePath 'powershell' -ArgumentList @('-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File','{}') -WindowStyle Hidden\n\
             Start-Sleep -Seconds 60\n",
            powershell_path(&grandchild)
        ),
    )
    .unwrap();

    // A decoy named taskkill.exe in the project cwd must not be selected. If it
    // were, `cmd.exe /PID ... /T /F` would not understand the arguments and the
    // grandchild would survive this test.
    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    let decoy_source = PathBuf::from(system_root).join("System32").join("cmd.exe");
    fs::copy(decoy_source, project.join("taskkill.exe")).unwrap();

    let exec = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&project)
        .env("HOME", temp.home())
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("USERPROFILE")
        .env_remove("APPDATA")
        .env_remove("LOCALAPPDATA")
        .args([
            "receipt",
            "exec",
            "--repo",
            project.to_str().unwrap(),
            "--receipt",
            timeout_dir.join("receipt.json").to_str().unwrap(),
            "--timeout",
            "20",
            "--",
            "powershell",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            child_script.to_str().unwrap(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(20);
    while !ready.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        ready.exists(),
        "grandchild did not become ready before the timeout"
    );

    let output = exec.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(124),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Wait at least twice the final-marker delay before asserting absence.
    std::thread::sleep(Duration::from_secs(60));
    assert!(
        !final_marker.exists(),
        "grandchild survived the tree termination"
    );

    let pid = fs::read_to_string(&pid_file).unwrap().trim().to_owned();
    let alive = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "if (Get-Process -Id {pid} -ErrorAction SilentlyContinue) {{ Write-Output alive }}"
            ),
        ])
        .output()
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&alive.stdout).contains("alive"),
        "grandchild PID {pid} is still alive"
    );
}
