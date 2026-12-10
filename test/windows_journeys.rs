//! Native Windows behavioural journey (I9-D-21).
//!
//! The Linux/POSIX differential suite is intentionally not run on Windows;
//! this test exercises the portable command surface with Windows paths.
#![cfg(windows)]

use serde_json::Value;
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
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
