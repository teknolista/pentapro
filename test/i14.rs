//! I14 OpenSpec 2.4.1 presets, dedicated stores and update `asks`.
#![cfg(not(windows))]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "pentapro-i14-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        #[cfg(target_os = "macos")]
        let p = fs::canonicalize(&p).unwrap();
        fs::create_dir(p.join("home")).unwrap();
        fs::create_dir(p.join("project")).unwrap();
        Self(p)
    }
    fn project(&self) -> PathBuf {
        self.0.join("project")
    }
    fn home(&self) -> PathBuf {
        self.0.join("home")
    }
    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.project(), args)
    }
    fn run_in(&self, directory: &Path, args: &[&str]) -> Output {
        self.run_env_in(directory, args, &[])
    }
    fn run_env_in(&self, directory: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_pentapro"));
        command
            .current_dir(directory)
            .env("HOME", self.home())
            .env("OPENSPEC_SKILLS_SCOPE", "project")
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("OPENSPEC_NO_COMPLETIONS", "1")
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_DATA_HOME")
            .args(args);
        for (key, value) in envs {
            command.env(key, value);
        }
        command.output().unwrap()
    }
    fn config(&self, body: &str) {
        fs::create_dir_all(self.project().join("openspec")).unwrap();
        fs::write(self.project().join("openspec/config.yaml"), body).unwrap();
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
    fn registry_one(&self, id: &str, root: &Path) {
        let path = self
            .home()
            .join(".local/share/openspec/stores/registry.yaml");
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
        fs::remove_dir_all(&self.0).ok();
    }
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON ({error}); stdout={:?} stderr={:?}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn version_registry_and_help_surfaces_report_241() {
    let t = Temp::new();
    let out = t.run(&["compat", "openspec", "version"]);
    assert!(out.status.success());
    assert_eq!(text(&out), "OpenSpec 2.4.1 (standalone)\n");
    let out = t.run(&["compat", "openspec", "version", "--json"]);
    assert_eq!(json(&out)["version"], "2.4.1");

    let out = t.run(&["compat", "openspec", "preset"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out).contains("Usage: openspec preset"));
    let out = t.run(&["compat", "openspec", "preset", "--help"]);
    assert!(out.status.success());
    let help = text(&out);
    for command in ["add <preset...>", "update [repo]", "extract <preset>"] {
        assert!(help.contains(command), "{help}");
    }
    let out = t.run(&["compat", "openspec", "store", "--help"]);
    let help = text(&out);
    let bind = help.find("bind <path>").unwrap();
    let unbind = help.find("unbind").unwrap();
    let doctor = help.find("doctor").unwrap();
    assert!(bind < unbind && unbind < doctor, "{help}");
    let out = t.run(&["compat", "openspec", "new", "change", "--help"]);
    assert!(text(&out).contains("--preset"));
    let out = t.run(&["compat", "openspec", "config", "profile", "--help"]);
    let help = text(&out);
    assert!(help.contains("[name]\n"));
    assert!(help.contains("Configure workflow profile"));
}

#[test]
fn preset_add_local_is_relative_and_idempotent() {
    let t = Temp::new();
    t.config("# keep comment\nschema: spec-driven\ncontext: hello\n");
    let collection = t.collection("base");
    t.preset(
        &collection,
        "strict",
        "schema: spec-driven\ncontext: preset context\n",
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        format!(
            "Linked strict from {}.\nNew changes now use the preset strict instead of the schema spec-driven.\n",
            collection.display()
        )
    );
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains("# keep comment\nschema: spec-driven\ncontext: hello\n"),
        "{config}"
    );
    assert!(config.contains("presets:"), "{config}");
    assert!(config.contains("path: ../collections/base"), "{config}");
    assert!(config.contains("use: [strict]"), "{config}");

    let before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "./collections/base",
    ]);
    assert!(out.status.success());
    assert_eq!(
        text(&out),
        format!("Already linked from {}: strict.\n", collection.display())
    );
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "strict",
        "plain",
        "invalid_bad",
        "./collections/base",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("can't be a preset's name"));
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
}

#[test]
fn preset_add_errors_repo_refusal_and_unsafe_edit() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.preset(&collection, "two", "schema: spec-driven\n");
    let other = t.collection("other");
    t.preset(&other, "two", "schema: spec-driven\n");

    let out = t.run(&["compat", "openspec", "preset", "add"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("Give at least one preset"));
    assert!(out.stdout.is_empty());

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "https://127.0.0.1:1/acme/presets",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("Couldn't download the preset collection https://127.0.0.1:1/acme/presets"),
        "{err}"
    );
    assert!(!err.contains("This build is offline"), "{err}");
    assert_eq!(
        fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\n"
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "/definitely/not/here",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("That isn't a folder on this machine, or a repo URL"));

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "two",
        collection.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "two",
        other.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("is already linked from"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn preset_add_rejects_unsafe_flow_config_without_write() {
    let t = Temp::new();
    t.config("{schema: spec-driven}\n");
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    let before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        collection.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("Couldn't edit"), "{}", stderr(&out));
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
}

#[test]
fn preset_update_local_only_and_repo_errors() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets:\n  - path: ./collections/base\n    use: [one]\n");
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");

    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success());
    assert_eq!(
        text(&out),
        "There's nothing to update. This project doesn't link any presets from a repo.\n"
    );

    let out = t.run(&["compat", "openspec", "preset", "update", "org/repo"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("This project doesn't link that repo."),
        "{err}"
    );
    assert!(err.contains("It doesn't link any repos."), "{err}");

    let before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    t.config(
        "schema: spec-driven\npresets:\n  - repo: https://127.0.0.1:1/acme/presets.git\n    sha: 0123456789abcdef0123456789abcdef01234567\n    use: [one]\n",
    );
    let before_repo = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(
            "Couldn't download the preset collection https://127.0.0.1:1/acme/presets.git"
        ),
        "{err}"
    );
    assert!(!err.contains("This build is offline"), "{err}");
    assert_eq!(
        before_repo,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "update",
        "https://127.0.0.1:1/acme/presets",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains(
            "Couldn't download the preset collection https://127.0.0.1:1/acme/presets.git"
        ),
        "{err}"
    );
    assert!(!err.contains("This build is offline"), "{err}");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "update",
        "https://github.com/other/repo",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out)
            .contains("Use one of the repos it links: https://127.0.0.1:1/acme/presets.git")
    );
    let _ = before;
}

fn make_project_schema(project: &Path, name: &str, spec: bool) {
    let dir = project.join("openspec/schemas").join(name);
    fs::create_dir_all(dir.join("templates")).unwrap();
    let specs = if spec {
        "  - id: specs\n    generates: \"specs/**/*.md\"\n    description: specs\n    template: spec.md\n    instruction: write specs\n"
    } else {
        ""
    };
    fs::write(
        dir.join("schema.yaml"),
        format!(
            "name: {name}\nversion: 1\ndescription: project schema\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: proposal\n    template: proposal.md\n    instruction: write proposal\n{specs}  - id: tasks\n    generates: tasks.md\n    description: tasks\n    template: tasks.md\n    instruction: write tasks\n    requires: [proposal]\n"
        ),
    )
    .unwrap();
    for template in ["proposal.md", "spec.md", "tasks.md"] {
        fs::write(dir.join("templates").join(template), "template\n").unwrap();
    }
}

#[test]
fn preset_extract_moves_settings_and_updates_changes() {
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    t.config(
        "schema: custom\ncontext: keep me\nrules:\n  proposal:\n    - project rule\noperations:\n  apply:\n    guidance:\n      - apply guidance\nlifecycle:\n  actions:\n    review:\n      title: Review\n      instructions: Check it.\n  triggers:\n    - on: change.apply.before\n      action: review\n      mode: suggest\n",
    );
    t.change_with_meta("fresh", None);
    t.change_with_meta(
        "same",
        Some("schema: custom\ncreated: 2026-01-01\nskip_specs: true\n"),
    );
    t.change_with_meta("other", Some("schema: spec-driven\n"));
    t.change_with_meta("already", Some("preset: existing\n"));
    t.change_with_meta("malformed", Some("not: [valid\n"));

    let folder = t.0.join("extracted");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains(&format!(
            "Created the preset mine: {}\n",
            folder.join("presets/mine.yaml").display()
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains("Changes that now use it: fresh, same"),
        "{stdout}"
    );
    assert!(
        stdout.contains("The preset is linked by its path, which works only on this machine."),
        "{stdout}"
    );
    assert!(
        stdout.contains("  openspec preset add mine <repo>"),
        "{stdout}"
    );
    let err = stderr(&out);
    assert!(
        err.contains("Warning: these changes no longer get the project's "),
        "{err}"
    );
    assert!(err.contains("other"), "{err}");

    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("context: keep me"), "{config}");
    assert!(!config.contains("schema: custom"), "{config}");
    assert!(!config.contains("rules:"), "{config}");
    assert!(!config.contains("operations:"), "{config}");
    assert!(!config.contains("lifecycle:"), "{config}");
    assert!(config.contains("presets:"), "{config}");
    assert!(config.contains("use: [mine]"), "{config}");

    let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
    assert!(preset.contains("schema: custom"), "{preset}");
    assert!(!preset.contains("context:"), "{preset}");
    assert!(preset.contains("project rule"), "{preset}");
    assert!(preset.contains("apply guidance"), "{preset}");
    assert!(preset.contains("lifecycle:"), "{preset}");
    assert!(folder.join("schemas/custom/schema.yaml").is_file());
    assert!(!t.project().join("openspec/schemas/custom").exists());

    assert_eq!(
        fs::read_to_string(t.project().join("openspec/changes/fresh/.openspec.yaml")).unwrap(),
        "preset: mine\n"
    );
    let same =
        fs::read_to_string(t.project().join("openspec/changes/same/.openspec.yaml")).unwrap();
    assert!(same.contains("preset: mine"), "{same}");
    assert!(!same.contains("schema:"), "{same}");
    assert!(same.contains("created: 2026-01-01"), "{same}");
    assert!(same.contains("skip_specs: true"), "{same}");
    assert_eq!(
        fs::read_to_string(t.project().join("openspec/changes/other/.openspec.yaml")).unwrap(),
        "schema: spec-driven\n"
    );
    assert_eq!(
        fs::read_to_string(t.project().join("openspec/changes/already/.openspec.yaml")).unwrap(),
        "preset: existing\n"
    );
    assert_eq!(
        fs::read_to_string(
            t.project()
                .join("openspec/changes/malformed/.openspec.yaml")
        )
        .unwrap(),
        "not: [valid\n"
    );
}

#[test]
fn preset_selection_metadata_and_skip_specs() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let collection = t.collection("base");
    make_project_schema(&t.project(), "noop", false);
    let col_schema = collection.join("schemas/noop");
    fs::create_dir_all(col_schema.join("templates")).unwrap();
    fs::write(
        col_schema.join("schema.yaml"),
        "name: noop\nversion: 1\ndescription: no specs\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: proposal.md\n    instruction: p\n",
    )
    .unwrap();
    fs::write(col_schema.join("templates/proposal.md"), "x\n").unwrap();
    t.preset(&collection, "strict", "schema: noop\n");
    t.preset(&collection, "plain", "schema: spec-driven\n");
    let add = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "plain",
        "./collections/base",
    ]);
    assert!(add.status.success(), "{}", stderr(&add));

    let out = t.run(&["compat", "openspec", "new", "change", "a", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let a = json(&out);
    assert_eq!(a["change"]["preset"], "strict");
    assert_eq!(a["change"]["schema"], "noop");
    assert!(a["root"]["path"].is_string());
    let meta = fs::read_to_string(t.project().join("openspec/changes/a/.openspec.yaml")).unwrap();
    assert!(meta.contains("preset: strict"), "{meta}");
    assert!(!meta.contains("schema:"), "{meta}");
    assert!(meta.contains("skip_specs: true"), "{meta}");

    let out = t.run(&[
        "compat", "openspec", "new", "change", "b", "--preset", "plain", "--json",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let b = json(&out);
    assert_eq!(b["change"]["preset"], "plain");
    assert_eq!(b["change"]["schema"], "spec-driven");
    let meta = fs::read_to_string(t.project().join("openspec/changes/b/.openspec.yaml")).unwrap();
    assert!(!meta.contains("skip_specs"), "{meta}");

    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "c",
        "--schema",
        "spec-driven",
        "--json",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let c = json(&out);
    assert!(c["change"].get("preset").is_none(), "{c}");
    let meta = fs::read_to_string(t.project().join("openspec/changes/c/.openspec.yaml")).unwrap();
    assert!(meta.contains("schema: spec-driven"), "{meta}");

    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "d",
        "--preset",
        "plain",
        "--schema",
        "spec-driven",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_and_schema");

    let out = t.run(&[
        "compat", "openspec", "new", "change", "e", "--preset", "missing", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_not_linked");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("There's no linked preset named 'missing'")
    );
    assert!(
        value["status"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("Link it with: openspec preset add missing <repo-or-path>")
    );
}

#[test]
fn preset_consumers_report_fields_and_errors() {
    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: project context\n");
    let collection = t.collection("base");
    t.preset(
        &collection,
        "strict",
        "schema: spec-driven\ncontext: preset context\n",
    );
    let add = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "strict",
        "./collections/base",
    ]);
    assert!(add.status.success(), "{}", stderr(&add));
    let out = t.run(&["compat", "openspec", "new", "change", "demo"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(text(&out).contains("Schema: spec-driven"));
    assert!(text(&out).contains("Preset: strict"));

    let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["preset"], "strict");
    assert_eq!(
        value["root"]["path"],
        t.project().to_string_lossy().as_ref()
    );

    let out = t.run(&["compat", "openspec", "status", "--change", "demo"]);
    let stdout = text(&out);
    assert!(stdout.contains("Change: demo"), "{stdout}");
    assert!(stdout.contains("Schema: spec-driven"), "{stdout}");
    assert!(stdout.contains("Preset: strict"), "{stdout}");
    let schema_at = stdout.find("Schema:").unwrap();
    let preset_at = stdout.find("Preset:").unwrap();
    assert!(schema_at < preset_at);

    let out = t.run(&["compat", "openspec", "instructions", "create", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["preset"], "strict");
    assert_eq!(value["context"], "preset context\n\nproject context");
    assert_eq!(
        value["root"]["path"],
        t.project().to_string_lossy().as_ref()
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["preset"], "strict");
    assert_eq!(value["context"], "preset context\n\nproject context");
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
    ]);
    let stdout = text(&out);
    let tag = stdout.find("<artifact").unwrap();
    let preset_at = stdout.find("Preset: strict").unwrap();
    assert!(tag < preset_at, "{stdout}");

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "apply",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(json(&out)["preset"], "strict");
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "archive",
        "--change",
        "demo",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let stdout = text(&out);
    assert!(
        stdout.contains("## Archive Inputs: demo\n\nPreset: strict\n\n"),
        "{stdout}"
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
        "--preset",
        "strict",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("--preset works only with: openspec instructions create."));

    // Override schema on an existing preset change loads settings but resolves schema dir.
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict]\nrules:\n  proposal:\n    - rule\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
        "--schema",
        "spec-driven",
        "--json",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert_eq!(value["preset"], "strict");
    assert_eq!(value["schemaName"], "spec-driven");
    assert_eq!(value["rules"], serde_json::json!(["rule"]));
}

#[test]
fn preset_consumer_errors_and_list_view_progress() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    t.change_with_meta("linked", Some("preset: gone\n"));
    t.change_with_meta("plain", Some("schema: spec-driven\nskip_specs: true\n"));
    for (args, expected) in [
        (
            vec![
                "compat", "openspec", "status", "--change", "linked", "--json",
            ],
            "preset_not_linked",
        ),
        (
            vec!["compat", "openspec", "validate", "linked", "--json"],
            "preset_not_linked",
        ),
        (
            vec!["compat", "openspec", "show", "linked", "--json"],
            "preset_not_linked",
        ),
        (
            vec!["compat", "openspec", "archive", "linked", "--json"],
            "preset_not_linked",
        ),
        (
            vec!["compat", "openspec", "change", "show", "linked", "--json"],
            "preset_not_linked",
        ),
        (
            vec![
                "compat", "openspec", "change", "validate", "linked", "--json",
            ],
            "preset_not_linked",
        ),
    ] {
        let out = t.run(&args);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        let value = json(&out);
        assert_eq!(value["status"][0]["code"], expected, "{args:?}: {value}");
    }
    let out = t.run(&["compat", "openspec", "archive", "linked", "--json"]);
    let value = json(&out);
    assert!(value["archive"].is_null());
    assert!(value["root"]["path"].is_string());
    assert!(t.project().join("openspec/changes/linked").is_dir());

    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert!(
        value["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "linked")
    );

    let out = t.run(&["compat", "openspec", "status", "--all", "--json"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{} {}",
        text(&out),
        stderr(&out)
    );
    let value = json(&out);
    let changes = value["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 2, "{value}");
    assert!(changes.iter().any(|c| {
        c["status"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["code"] == "preset_not_linked")
    }));

    // Task progress resolves the preset schema directory, not the same-named project schema.
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [alpha, beta]\n",
    );
    let alpha = t.collection("base");
    let beta = t.project().join("collections/base2");
    fs::create_dir_all(beta.join("presets")).unwrap();
    let schema_yaml = |tasks: &str| {
        format!(
            "name: shared\nversion: 1\ndescription: shared\nartifacts:\n  - id: tasks\n    generates: {tasks}\n    description: tasks\n    template: tasks.md\n    instruction: t\n"
        )
    };
    let alpha_schema = alpha.join("schemas/shared");
    let beta_schema = beta.join("schemas/shared");
    for dir in [&alpha_schema, &beta_schema] {
        fs::create_dir_all(dir.join("templates")).unwrap();
        fs::write(dir.join("templates/tasks.md"), "x").unwrap();
    }
    fs::write(alpha_schema.join("schema.yaml"), schema_yaml("tasks.md")).unwrap();
    fs::write(beta_schema.join("schema.yaml"), schema_yaml("other.md")).unwrap();
    t.preset(&alpha, "alpha", "schema: shared\n");
    t.preset(&beta, "beta", "schema: shared\n");
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [alpha]\n  - path: ../collections/base2\n    use: [beta]\n");
    t.change_with_meta("change-alpha", Some("preset: alpha\n"));
    fs::write(
        t.project().join("openspec/changes/change-alpha/tasks.md"),
        "- [x] 1. done\n- [ ] 2. todo\n",
    )
    .unwrap();
    t.change_with_meta("change-beta", Some("preset: beta\n"));
    fs::write(
        t.project().join("openspec/changes/change-beta/other.md"),
        "- [ ] 1. todo\n- [ ] 2. todo\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let changes = value["changes"].as_array().unwrap();
    let alpha_entry = changes
        .iter()
        .find(|c| c["name"] == "change-alpha")
        .unwrap();
    let beta_entry = changes.iter().find(|c| c["name"] == "change-beta").unwrap();
    assert_eq!(alpha_entry["completedTasks"], 1);
    assert_eq!(alpha_entry["totalTasks"], 2);
    assert_eq!(beta_entry["completedTasks"], 0);
    assert_eq!(beta_entry["totalTasks"], 2);

    let out = t.run(&["compat", "openspec", "view", "--no-color"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let dashboard = text(&out);
    assert!(dashboard.matches("└─ [shared]").count() >= 2, "{dashboard}");
    assert!(dashboard.contains("change-alpha"), "{dashboard}");
    assert!(dashboard.contains("change-beta"), "{dashboard}");
}

fn make_checkout(t: &Temp, rel: &str, id: &str) -> PathBuf {
    let root = t.0.join(rel);
    fs::create_dir_all(root.join("openspec/specs")).unwrap();
    fs::create_dir_all(root.join("openspec/changes/archive")).unwrap();
    fs::write(root.join("openspec/config.yaml"), "schema: spec-driven\n").unwrap();
    fs::create_dir_all(root.join(".openspec-store")).unwrap();
    fs::write(
        root.join(".openspec-store/store.yaml"),
        format!("version: 1\nid: {id}\n"),
    )
    .unwrap();
    root
}

#[test]
fn store_map_categories_and_pointer_consumers() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: shared\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["root"]["store_id"], "team");
    assert_eq!(value["root"]["path"], store.to_string_lossy().as_ref());
    assert!(value["root"].get("binding").is_none());

    for (body, problem) in [
        (
            "store: 123\n",
            "the store key must be a store id, or a map with id and checkout",
        ),
        (
            "store:\n  nested: id\n",
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'",
        ),
        (
            "store:\n  id: team\n  checkout: weird\n",
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'",
        ),
        (
            "store:\n  id: 5\n",
            "a store map needs an id, and may only add checkout set to 'shared' or 'dedicated'",
        ),
    ] {
        t.config(body);
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{body}");
        let value = json(&out);
        let status = &value["status"][0];
        assert_eq!(status["code"], "invalid_store_pointer", "{value}");
        assert_eq!(status["target"], "store.pointer");
        assert!(
            status["message"].as_str().unwrap().contains(problem),
            "{status}"
        );
        assert!(
            status["fix"].as_str().unwrap().contains("Edit "),
            "{status}"
        );
    }
    t.config("store:\n  id: Bad_ID\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "invalid_store_id");

    // Pointer-only repository config with presets is rejected.
    t.config("schema: spec-driven\nstore: team\npresets:\n  - path: ./p\n    use: [one]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_link_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("only points to the store 'team'")
    );
}

#[test]
fn store_bind_unbind_and_dedicated_root_flow() {
    let t = Temp::new();
    let shared = make_checkout(&t, "stores/team-shared", "team");
    t.registry_one("team", &shared);
    fs::write(
        t.home().join(".local/share/openspec/stores/registry.yaml"),
        format!(
            "version: 1\nstores:\n  team:\n    backend:\n      type: git\n      local_path: {}\n      remote: https://example.com/team.git\n",
            shared.display()
        ),
    )
    .unwrap();
    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");

    // Unbound dedicated project fails with recovery agent and no registered fallback.
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let value = json(&out);
    let status = &value["status"][0];
    assert_eq!(status["code"], "store_checkout_unbound");
    assert_eq!(status["target"], "store.checkout");
    assert_eq!(status["recovery"], "agent");
    assert_eq!(
        status["message"],
        "This project needs its own checkout of 'team'."
    );
    let fix = status["fix"].as_str().unwrap();
    assert!(fix.contains("You can base it on the registered checkout at"));
    assert!(fix.contains("(remote: https://example.com/team.git)"));
    assert!(fix.contains("but that checkout itself cannot be bound."));
    assert!(fix.contains("openspec store bind <new-path>"));

    // Registered shared checkout cannot be bound.
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        shared.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "store_bind_registered_checkout");
    assert!(value["store"].is_null());
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("registered (shared) checkout")
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let project = fs::canonicalize(t.project()).unwrap();
    let checkout = fs::canonicalize(&dedicated).unwrap();
    assert_eq!(value["store"], "team");
    assert_eq!(value["project"], project.to_string_lossy().as_ref());
    assert_eq!(value["path"], checkout.to_string_lossy().as_ref());
    assert_eq!(value["changed"], true);
    assert_eq!(value["status"], serde_json::json!([]));
    let binding_path = t.project().join("openspec/.local/store-checkout.yaml");
    assert_eq!(value["binding"], binding_path.to_string_lossy().as_ref());
    let binding = fs::read_to_string(&binding_path).unwrap();
    assert!(
        binding.starts_with("version: 1\nstore: team\npath: "),
        "{binding}"
    );
    assert!(
        binding.contains(&format!("project: {}", project.display())),
        "{binding}"
    );
    assert_eq!(
        fs::read_to_string(t.project().join("openspec/.local/.gitignore")).unwrap(),
        "*\n"
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
        "--json",
    ]);
    assert!(out.status.success());
    assert_eq!(json(&out)["changed"], false);

    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["root"]["path"], checkout.to_string_lossy().as_ref());
    assert_eq!(value["root"]["store_id"], "team");
    assert_eq!(
        value["root"]["binding"],
        binding_path.to_string_lossy().as_ref()
    );

    let out = t.run(&["compat", "openspec", "status"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        "No active changes. Create one with: openspec new change <name> --store team\n"
    );
    let err = stderr(&out);
    assert!(
        err.contains(&format!(
            "Using OpenSpec root: team ({})",
            checkout.display()
        )),
        "{err}"
    );
    assert!(
        err.contains(&format!("Bound in: {}", binding_path.display())),
        "{err}"
    );

    // --store from inside the bound checkout uses it with no binding field.
    let out = t.run_in(
        &dedicated,
        &["compat", "openspec", "list", "--json", "--store", "team"],
    );
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["root"]["path"], checkout.to_string_lossy().as_ref());
    assert_eq!(value["root"]["source"], "store");
    assert!(value["root"].get("binding").is_none());

    // A different checkout fails already bound without replacement.
    let other = make_checkout(&t, "checkouts/team-other", "team");
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        other.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "store_bind_already_bound");
    assert!(binding_path.is_file());

    let out = t.run(&["compat", "openspec", "store", "unbind", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["removed"], true);
    assert_eq!(value["path"], checkout.to_string_lossy().as_ref());
    assert_eq!(value["project"], project.to_string_lossy().as_ref());
    assert!(!binding_path.exists());
    assert!(dedicated.is_dir());

    let out = t.run(&["compat", "openspec", "store", "unbind", "--json"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(value["removed"], false);
    assert!(value["path"].is_null());

    // Copied/moved project has an invalid binding (recovery user).
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let copied = t.0.join("copied");
    fs::create_dir_all(copied.join("openspec/.local")).unwrap();
    fs::write(
        copied.join("openspec/config.yaml"),
        "schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n",
    )
    .unwrap();
    fs::copy(
        &binding_path,
        copied.join("openspec/.local/store-checkout.yaml"),
    )
    .unwrap();
    let out = t.run_in(&copied, &["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    let status = &value["status"][0];
    assert_eq!(status["code"], "store_checkout_binding_invalid");
    assert_eq!(status["recovery"], "user");
    assert!(
        status["message"]
            .as_str()
            .unwrap()
            .contains("This directory looks copied or moved")
    );
}

#[test]
fn store_bind_rejects_invalid_targets_and_unsafe_paths() {
    let t = Temp::new();
    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");

    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        "/missing/checkout",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "store_bind_not_a_checkout");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("does not exist.")
    );

    // Planning root is not a pointer project.
    let planning = t.0.join("planning");
    fs::create_dir_all(planning.join("openspec/specs")).unwrap();
    fs::write(
        planning.join("openspec/config.yaml"),
        "schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n",
    )
    .unwrap();
    let out = t.run_in(
        &planning,
        &[
            "compat",
            "openspec",
            "store",
            "bind",
            dedicated.to_str().unwrap(),
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        json(&out)["status"][0]["code"],
        "store_bind_not_a_pointer_project"
    );

    // Shared pointer is not dedicated.
    t.config("schema: spec-driven\nstore: team\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "store_bind_not_dedicated");

    // Plain-file .local preserves the original file and reports store_error.
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let local = t.project().join("openspec/.local");
    fs::write(&local, "keep\n").unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "store_error");
    assert_ne!(
        value["status"][0]["message"],
        "Could not write the store checkout binding."
    );
    assert_eq!(fs::read_to_string(&local).unwrap(), "keep\n");
    assert!(
        !t.project()
            .join("openspec/.local/store-checkout.yaml")
            .exists()
    );
    fs::remove_file(&local).unwrap();

    // Symlinked .local is refused as unsafe.
    let elsewhere = t.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &local).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "store_bind_unsafe_path");
    assert!(elsewhere.read_dir().unwrap().next().is_none());
    fs::remove_file(&local).unwrap();
}

#[test]
fn store_doctor_root_failure_and_binding_shapes() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert!(value["root"].is_null());
    assert!(value["store"].is_null());
    assert_eq!(value["references"], serde_json::json!([]));
    assert_eq!(value["status"][0]["code"], "store_checkout_unbound");

    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    let bind = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
    ]);
    assert!(bind.status.success(), "{}", stderr(&bind));
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let root = &value["root"];
    assert_eq!(root["healthy"], true);
    assert_eq!(root["store_id"], "team");
    assert_eq!(root["source"], "declared");
    assert!(root["binding"].is_string());
    assert_eq!(value["store"]["id"], "team");
    assert_eq!(value["store"]["metadata"]["present"], true);
    assert_eq!(value["store"]["metadata"]["valid"], true);
    assert_eq!(value["references"], serde_json::json!([]));
    assert_eq!(value["status"], serde_json::json!([]));
    assert!(root["status"].is_array());

    let out = t.run(&["compat", "openspec", "doctor"]);
    assert!(out.status.success());
    let stdout = text(&out);
    assert!(stdout.contains("Doctor\n\nRoot\n"), "{stdout}");
    assert!(stdout.contains("  Store: team (metadata ok)\n"), "{stdout}");
    assert!(
        stdout.contains(&format!("  Bound checkout: {}\n", dedicated.display())),
        "{stdout}"
    );
    assert!(stdout.contains("  Binding file: "), "{stdout}");
    assert!(stdout.contains("References\n  (none declared)"), "{stdout}");
}

#[test]
fn update_dry_run_asks_partial_truth_table() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    fs::create_dir_all(t.project().join(".claude/skills/openspec-propose")).unwrap();
    fs::write(
        t.home().join(".config/openspec/config.json"),
        "{\"featureFlags\":{},\"profile\":\"core\"}\n",
    )
    .ok();
    fs::create_dir_all(t.home().join(".config/openspec")).unwrap();
    fs::write(
        t.home().join(".config/openspec/config.json"),
        "{\"featureFlags\":{},\"profile\":\"core\"}\n",
    )
    .unwrap();

    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let text_out = text(&out);
    let value: serde_json::Value = serde_json::from_str(&text_out).unwrap();
    let positions = ["\"changes\":", "\"notes\":", "\"failures\":", "\"asks\":"]
        .map(|key| text_out.find(key).unwrap());
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{text_out}"
    );
    assert_eq!(value["asks"], false);

    // .windsurf skill directory without --force makes asks true.
    let windsurf_skill = t.project().join(".windsurf/skills/openspec-propose");
    fs::create_dir_all(&windsurf_skill).unwrap();
    let before = fs::read_dir(t.project()).unwrap().count();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value: serde_json::Value = serde_json::from_str(&text(&out)).unwrap();
    assert_eq!(value["asks"], true);
    assert_eq!(fs::read_dir(t.project()).unwrap().count(), before);

    let out = t.run(&[
        "compat",
        "openspec",
        "update",
        "--dry-run",
        "--json",
        "--force",
    ]);
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_str(&text(&out)).unwrap();
    assert_eq!(value["asks"], false);
    assert!(windsurf_skill.is_dir());

    // Command-only .windsurf content does not ask.
    fs::remove_dir_all(t.project().join(".windsurf")).unwrap();
    fs::create_dir_all(t.project().join(".windsurf/workflows")).unwrap();
    fs::write(
        t.project().join(".windsurf/workflows/opsx-propose.md"),
        "x\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "update", "--dry-run", "--json"]);
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_str(&text(&out)).unwrap();
    assert_eq!(value["asks"], false);

    // Missing project error document includes asks:false in position.
    let empty = t.0.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let out = t.run_in(
        &empty,
        &["compat", "openspec", "update", "--dry-run", "--json"],
    );
    assert_eq!(out.status.code(), Some(1));
    let error_text = text(&out);
    let asks_at = error_text.find("\"asks\": false").unwrap();
    let status_at = error_text.find("\"status\": [").unwrap();
    let failures_at = error_text.find("\"failures\": []").unwrap();
    assert!(failures_at < asks_at && asks_at < status_at, "{error_text}");
    let value: serde_json::Value = serde_json::from_str(&error_text).unwrap();
    assert_eq!(value["asks"], false);

    let out = t.run(&["compat", "openspec", "update", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(stderr(&out).contains("--json is only available with --dry-run."));
}

#[test]
fn preset_preparation_is_command_scoped() {
    let t = Temp::new();
    t.config(
        "schema: spec-driven\npresets:\n  - repo: https://127.0.0.1:1/acme/presets.git\n    sha: 0123456789abcdef0123456789abcdef01234567\n    use: [one]\n",
    );
    let before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    for args in [
        vec!["compat", "openspec", "list", "--json"],
        vec!["compat", "openspec", "status", "--json"],
        vec!["compat", "openspec", "instructions", "create", "--json"],
        vec!["compat", "openspec", "validate", "--all", "--json"],
        vec!["compat", "openspec", "show", "x"],
        vec!["compat", "openspec", "new", "change", "x"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let stdout = text(&out);
        let stderr_text = stderr(&out);
        let combined = format!("{stdout}{stderr_text}");
        assert!(
            combined.contains(
                "Couldn't download the preset collection https://127.0.0.1:1/acme/presets.git"
            ),
            "{args:?}: {combined}"
        );
        assert!(
            !combined.contains("This build is offline"),
            "{args:?}: {combined}"
        );
        if args.contains(&"--json") {
            let value = json(&out);
            assert_eq!(
                value["status"][0]["code"], "preset_download_failed",
                "{args:?}: {value}"
            );
        } else {
            assert!(stderr_text.contains("Error:"), "{args:?}: {combined}");
        }
    }
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );

    // doctor and non-root commands opt out of preset preparation.
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["root"]["healthy"], true);
    let out = t.run(&["compat", "openspec", "config", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = t.run(&["compat", "openspec", "store", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = t.run(&["compat", "openspec", "version", "--json"]);
    assert!(out.status.success());
    assert_eq!(
        before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
}

#[test]
fn preset_collection_containment_and_schema_isolation() {
    let t = Temp::new();
    let collection = t.collection("base");
    let outside = t.0.join("outside");
    fs::create_dir_all(outside.join("templates")).unwrap();
    fs::write(
        outside.join("schema.yaml"),
        "name: outside\nversion: 1\ndescription: out\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: proposal.md\n    instruction: p\n",
    )
    .unwrap();
    fs::write(outside.join("templates/proposal.md"), "x\n").unwrap();
    let escaped_schema = collection.join("schemas/outside");
    fs::create_dir_all(collection.join("schemas")).unwrap();
    std::os::unix::fs::symlink(&outside, &escaped_schema).unwrap();
    t.preset(&collection, "bad", "schema: outside\n");

    // Inside-collection schema link is allowed.
    let inside_target = collection.join("schemas/real");
    fs::create_dir_all(inside_target.join("templates")).unwrap();
    fs::write(
        inside_target.join("schema.yaml"),
        "name: real\nversion: 1\ndescription: real\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: proposal.md\n    instruction: p\n",
    )
    .unwrap();
    fs::write(inside_target.join("templates/proposal.md"), "x\n").unwrap();
    let inside_link = collection.join("schemas/alias");
    std::os::unix::fs::symlink(&inside_target, &inside_link).unwrap();
    t.preset(&collection, "good", "schema: alias\n");

    // Escaping preset file link is rejected.
    let outside_preset = t.0.join("outside-preset.yaml");
    fs::write(&outside_preset, "schema: alias\n").unwrap();
    std::os::unix::fs::symlink(&outside_preset, collection.join("presets/linked.yaml")).unwrap();

    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [bad]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("outside its preset collection"),
        "{value}"
    );

    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [linked]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    let message = value["status"][0]["message"].as_str().unwrap();
    assert!(
        message.contains("can't be read:") && message.contains("outside"),
        "{value}"
    );

    // The preset-local schema is available only through its preset.
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [good]\n");
    let out = t.run(&["compat", "openspec", "schemas", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let schemas: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let names: Vec<&str> = schemas
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    assert_eq!(names, ["spec-driven"]);
    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "one",
        "--precision",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let out = t.run(&[
        "compat", "openspec", "new", "change", "one", "--schema", "alias", "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "change_error");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Schema 'alias' not found")
    );
    let out = t.run(&["compat", "openspec", "new", "change", "ok", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["change"]["schema"], "alias");
}

#[test]
fn preset_merge_rules_guidance_and_warnings() {
    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(
        &collection,
        "strict",
        "schema: spec-driven\ncontext: \"  preset context  \"\nrules:\n  proposal:\n    - preset rule\n  bogus:\n    - bad preset rule\noperations:\n  apply:\n    guidance:\n      - preset apply\n  archive:\n    guidance:\n      - preset archive\n",
    );
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict]\ncontext: project context\nrules:\n  proposal:\n    - project rule\n  also-bogus:\n    - bad project rule\noperations:\n  apply:\n    guidance:\n      - project apply\n  archive:\n    guidance:\n      - project archive\n",
    );
    let out = t.run(&["compat", "openspec", "new", "change", "demo"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    fs::write(
        t.project().join("openspec/changes/demo/proposal.md"),
        "# Proposal\n",
    )
    .unwrap();

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["context"], "preset context\n\nproject context");
    assert_eq!(
        value["rules"],
        serde_json::json!(["preset rule", "project rule"])
    );
    let err = stderr(&out);
    assert!(err.contains("Preset 'strict': Unknown artifact ID in rules: \"bogus\". The preset's schema, spec-driven, has: proposal, specs, design, tasks"), "{err}");
    assert!(
        err.contains("Unknown artifact ID in rules: \"also-bogus\"."),
        "{err}"
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "apply",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(
        value["operationGuidance"],
        serde_json::json!(["preset apply", "project apply"])
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "archive",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(
        value["operationGuidance"],
        serde_json::json!(["preset archive", "project archive"])
    );

    let out = t.run(&["compat", "openspec", "instructions", "create", "--json"]);
    assert!(out.status.success());
    assert!(json(&out).get("operationGuidance").is_none());

    // Invalid preset settings fail preparing commands even for unrelated changes.
    t.preset(&collection, "broken", "schema: spec-driven\ncontext: |\n");
    let huge = format!(
        "schema: spec-driven\ncontext: {}\n",
        "x".repeat(50 * 1024 + 1)
    );
    t.preset(&collection, "broken", &huge);
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict, broken]\n",
    );
    let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "doctor must not prepare presets");
}

#[test]
fn preset_lifecycle_per_command_semantics() {
    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(
        &collection,
        "strict",
        "schema: spec-driven\nlifecycle:\n  actions:\n    preset-review:\n      title: Preset review\n      instructions: Check preset.\n  triggers:\n    - on: change.apply.before\n      action: preset-review\n      mode: suggest\n",
    );
    t.preset(&collection, "empty", "schema: spec-driven\n");
    t.preset(
        &collection,
        "nomatch",
        "schema: spec-driven\nlifecycle:\n  actions:\n    only-create:\n      title: Only create\n      instructions: Check.\n  triggers:\n    - on: change.create.before\n      action: only-create\n      mode: auto\n",
    );
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict, empty, nomatch]\nlifecycle:\n  actions:\n    project-deploy:\n      title: Deploy\n      instructions: Deploy.\n  triggers:\n    - on: change.apply.before\n      action: project-deploy\n      mode: suggest\n",
    );
    let out = t.run(&["compat", "openspec", "lifecycle", "actions", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["hooks"][0]["hook"], "change.apply.before");
    assert_eq!(value["hooks"][0]["actions"][0]["id"], "project-deploy");
    let presets_array = value["presets"].as_array().unwrap();
    assert_eq!(presets_array.len(), 2, "{value}");
    assert_eq!(presets_array[0]["name"], "strict");
    assert_eq!(presets_array[0]["hooks"][0]["hook"], "change.apply.before");
    assert_eq!(presets_array[1]["name"], "nomatch");
    assert_eq!(presets_array[1]["hooks"][0]["hook"], "change.create.before");

    let out = t.run(&[
        "compat",
        "openspec",
        "lifecycle",
        "actions",
        "--at",
        "change.apply.before",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["actions"][0]["id"], "project-deploy");
    let presets_array = value["presets"].as_array().unwrap();
    assert_eq!(presets_array.len(), 1, "{value}");
    assert_eq!(presets_array[0]["name"], "strict");
    assert_eq!(presets_array[0]["actions"][0]["id"], "preset-review");

    let out = t.run(&[
        "compat",
        "openspec",
        "lifecycle",
        "actions",
        "--at",
        "change.archive.before",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["presets"], serde_json::json!([]));

    let out = t.run(&[
        "compat",
        "openspec",
        "lifecycle",
        "actions",
        "--at",
        "change.apply.before",
    ]);
    assert!(out.status.success(), "{}", stderr(&out));
    let stdout = text(&out);
    assert!(stdout.contains("Preset: strict"), "{stdout}");
    assert!(stdout.contains("preset-review"), "{stdout}");
    assert!(!stdout.contains("Preset: empty"), "{stdout}");
    assert!(!stdout.contains("Preset: nomatch"), "{stdout}");

    // Duplicate action id conflicts across preset and project.
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict]\nlifecycle:\n  actions:\n    preset-review:\n      title: Project duplicate\n      instructions: Duplicate.\n  triggers:\n    - on: change.apply.before\n      action: preset-review\n      mode: auto\n",
    );
    let out = t.run(&["compat", "openspec", "lifecycle", "actions", "--json"]);
    assert!(
        out.status.success(),
        "exit 0 for per-preset error: {}",
        stderr(&out)
    );
    let value = json(&out);
    let entry = &value["presets"][0];
    assert_eq!(entry["name"], "strict");
    assert!(
        entry["error"]["issues"][0]
            .as_str()
            .unwrap()
            .contains("The action 'preset-review' is in both"),
        "{value}"
    );
    let preset_file = collection.join("presets/strict.yaml").display().to_string();
    let project_file = t
        .project()
        .join("openspec/config.yaml")
        .display()
        .to_string();
    assert!(
        entry["error"]["issues"][0]
            .as_str()
            .unwrap()
            .contains(&preset_file)
    );
    assert!(
        entry["error"]["issues"][0]
            .as_str()
            .unwrap()
            .contains(&project_file)
    );

    let out = t.run(&["compat", "openspec", "instructions", "create", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let value = json(&out);
    assert!(value.get("lifecycle").is_none(), "{value}");
    assert!(
        value["lifecycleError"]["issues"][0]
            .as_str()
            .unwrap()
            .contains("The action 'preset-review' is in both")
    );
    assert!(value["root"]["path"].is_string());

    let out = t.run(&["compat", "openspec", "status", "--all", "--json"]);
    assert!(!text(&out).contains("lifecycleError"), "{}", text(&out));

    let out = t.run(&["compat", "openspec", "validate", "--all", "--json"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{} {}",
        text(&out),
        stderr(&out)
    );
    let value = json(&out);
    let lifecycle = value["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "lifecycle")
        .unwrap();
    assert_eq!(lifecycle["valid"], false, "{value}");
    assert!(
        lifecycle["issues"][0]["message"]
            .as_str()
            .unwrap()
            .contains("The action 'preset-review' is in both"),
        "{value}"
    );
}

#[test]
fn preset_lifecycle_invalid_on_add_and_validate_prefixed() {
    let t = Temp::new();
    let collection = t.collection("base");
    let invalid = "schema: spec-driven\nlifecycle:\n  actions:\n    x:\n      unknown: field\n";
    t.preset(&collection, "invalid", invalid);
    t.config("schema: spec-driven\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "invalid",
        collection.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("has invalid lifecycle actions:"), "{err}");
    assert!(err.contains("Fix lifecycle in"), "{err}");
    assert_eq!(
        fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap(),
        "schema: spec-driven\n"
    );

    // A valid linked preset with malformed lifecycle (placed by hand) is prefixed in validate --all.
    t.preset(
        &collection,
        "manual",
        "schema: spec-driven\nlifecycle:\n  actions:\n    y:\n      unknown: field\n",
    );
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [manual]\n");
    let out = t.run(&["compat", "openspec", "validate", "--all", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    let lifecycle = value["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == "lifecycle")
        .unwrap();
    let preset_file = collection.join("presets/manual.yaml").display().to_string();
    let message = lifecycle["issues"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(&format!("Preset 'manual' ({preset_file}): ")),
        "{message}"
    );
    // With a real change, lifecycle error exits 0 on archive instructions.
    let out = t.run(&["compat", "openspec", "new", "change", "nope"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "archive",
        "--change",
        "nope",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert!(value.get("lifecycle").is_none(), "{value}");
    let message = value["lifecycleError"]["issues"][0].as_str().unwrap();
    assert!(
        message.contains("Unknown key(s) in lifecycle.actions.y: unknown."),
        "{message}"
    );
}

#[test]
fn preset_metadata_unreadable_both_fields_and_missing_file() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let collection = t.collection("base");
    t.preset(&collection, "strict", "schema: spec-driven\n");
    t.change_with_meta("both", Some("schema: does-not-exist\npreset: strict\n"));
    t.change_with_meta("empty", Some("preset: \"\"\n"));
    t.change_with_meta("nonstring", Some("preset: [a]\n"));
    t.change_with_meta("bad-yaml", Some("preset: [unclosed\n"));
    t.change_with_meta("unrelated-bad-yaml", Some("other: [unclosed\n"));
    t.change_with_meta("missing-file", Some("preset: strict\n"));

    let out = t.run(&["compat", "openspec", "status", "--change", "both", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "preset_not_linked");

    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [strict]\n");
    let out = t.run(&["compat", "openspec", "status", "--change", "both", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["preset"], "strict");
    assert_eq!(value["schemaName"], "spec-driven");

    for name in ["empty", "nonstring", "bad-yaml"] {
        let out = t.run(&["compat", "openspec", "status", "--change", name, "--json"]);
        assert_eq!(out.status.code(), Some(1), "{name}");
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "preset_unreadable",
            "{name}: {value}"
        );
        assert!(
            value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains("Can't tell which preset the change")
        );
    }
    let out = t.run(&["compat", "openspec", "show", "unrelated-bad-yaml", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));

    fs::remove_file(collection.join("presets/strict.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "status",
        "--change",
        "missing-file",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["status"][0]["code"], "preset_not_found");
}

#[test]
fn preset_extract_builtin_schema_and_collisions() {
    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: stay\n");
    let folder = t.0.join("extracted-builtin");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "builtin",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!folder.join("schemas/spec-driven").exists());
    let preset = fs::read_to_string(folder.join("presets/builtin.yaml")).unwrap();
    assert_eq!(preset, "schema: spec-driven\n");

    // Existing preset file and linked name collisions.
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "builtin",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("This project already links a preset named 'builtin'."));

    let other = t.0.join("other-extract");
    fs::create_dir_all(other.join("presets")).unwrap();
    fs::write(other.join("presets/taken.yaml"), "schema: spec-driven\n").unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "taken",
        other.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("There's already a preset named 'taken':"));

    let collision = t.0.join("collision");
    fs::create_dir_all(collision.join("schemas/spec-driven")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "fresh",
        collision.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("The preset would use the schema 'spec-driven', and there's already a schema with that name:"));
}

#[test]
fn preset_add_absolute_path_is_written_absolute() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let outside = t.0.join("outside-collection");
    fs::create_dir_all(outside.join("presets")).unwrap();
    fs::write(outside.join("presets/one.yaml"), "schema: spec-driven\n").unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        outside.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains(&format!("path: {}", outside.display())),
        "{config}"
    );
}

#[test]
fn doctor_reports_malformed_pointer_warning_without_failing_root() {
    let t = Temp::new();
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: bad\n");
    fs::create_dir_all(t.project().join("openspec/specs")).unwrap();
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["root"]["healthy"], true);
    assert_eq!(value["root"]["status"], serde_json::json!([]));
    assert_eq!(value["status"][0]["code"], "root_pointer_invalid");
}

#[test]
fn repo_url_grammar_rejects_invalid_ssh_and_scheme_forms() {
    let t = Temp::new();
    let sha = "0123456789abcdef0123456789abcdef01234567";
    let invalid = [
        (
            "bad/user@github.com:acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        (
            "a@b@github.com:acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        ("github.com:", "needs an HTTPS or SSH URL in repo."),
        ("git@github.com:", "needs an HTTPS or SSH URL in repo."),
        (
            "git@github.com::acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        (
            "https://user@github.com/acme/presets",
            "has a username or password in its repo URL.",
        ),
        (
            "https://-host/acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        (
            "ssh://-user@github.com/acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        (
            "http://github.com/acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
        (
            "-https://github.com/acme/presets",
            "needs an HTTPS or SSH URL in repo.",
        ),
    ];
    for (url, problem) in invalid {
        t.config(&format!(
            "schema: spec-driven\npresets:\n  - repo: \"{url}\"\n    sha: {sha}\n    use: [one]\n"
        ));
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{url}: {}", text(&out));
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "preset_link_invalid",
            "{url}: {value}"
        );
        assert_eq!(value["status"][0]["target"], "config.presets[0]");
        assert!(
            value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains(problem),
            "{url}: {value}"
        );
        assert!(
            !value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains(url),
            "URL must not be echoed"
        );
    }
    for url in [
        "https://github.com/acme/presets",
        "ssh://git@github.com/acme/presets",
        "git@github.com:acme/presets.git",
    ] {
        t.config(&format!(
            "schema: spec-driven\npresets:\n  - repo: {url}\n    sha: {sha}\n    use: [one]\n"
        ));
        // preset update parses links without preparing/downloading them.
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "update",
            "https://github.com/other/repo",
        ]);
        assert_eq!(out.status.code(), Some(1), "{url}");
        let err = stderr(&out);
        assert!(
            err.contains("This project doesn't link that repo."),
            "{url}: {err}"
        );
        assert!(!err.contains("needs an HTTPS or SSH URL"), "{url}: {err}");
    }
    t.config("schema: spec-driven\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "bad/user@github.com:acme/presets",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out)
            .contains("That isn't a folder on this machine, or a repo URL that OpenSpec can use.")
    );
}

#[test]
fn preset_add_and_extract_accept_empty_presets_list() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets: []\ncontext: stay\n");
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("context: stay"), "{config}");
    assert!(
        config.contains("presets:\n  - path: ../collections/base\n    use: [one]\n"),
        "{config}"
    );

    t.config("schema: spec-driven\npresets: [ ]\ncontext: keep\n");
    let folder = t.0.join("extracted-empty");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("context: keep"), "{config}");
    assert!(config.contains("use: [mine]"), "{config}");
    assert!(folder.join("presets/mine.yaml").is_file());
}

#[test]
fn preset_extract_ignores_invalid_context_and_schema_types() {
    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: 123\n");
    let folder = t.0.join("extracted-context");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("context: 123"), "{config}");
    assert!(folder.join("presets/mine.yaml").is_file());

    let t = Temp::new();
    let huge = "x".repeat(50 * 1024 + 1);
    t.config(&format!("schema: spec-driven\ncontext: {huge}\n"));
    let folder = t.0.join("extracted-large");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));

    let t = Temp::new();
    t.config("schema: 123\nrules:\n  proposal: [rule]\n");
    let folder = t.0.join("extracted-schema-type");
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
        stderr(&out).to_lowercase().contains("schema"),
        "{}",
        stderr(&out)
    );
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("schema:"), "{config}");
    assert!(config.contains("use: [mine]"), "{config}");

    // Strict validation still rejects malformed project rules.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules:\n  proposal: not-a-list\n");
    let folder = t.0.join("extracted-rules");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("The project's settings aren't valid:"),
        "{err}"
    );
}

#[test]
fn new_change_skip_specs_uses_posix_normalized_paths() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let make_schema = |name: &str, generates: &str| {
        let dir = t.project().join("openspec/schemas").join(name);
        fs::create_dir_all(dir.join("templates")).unwrap();
        fs::write(
            dir.join("schema.yaml"),
            format!(
                "name: {name}\nversion: 1\ndescription: d\nartifacts:\n  - id: specs\n    generates: \"{generates}\"\n    description: s\n    template: spec.md\n    instruction: write\n"
            ),
        )
        .unwrap();
        fs::write(dir.join("templates/spec.md"), "x\n").unwrap();
    };
    make_schema("dot-specs", "./specs/spec.md");
    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "a",
        "--schema",
        "dot-specs",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let meta = fs::read_to_string(t.project().join("openspec/changes/a/.openspec.yaml")).unwrap();
    assert!(!meta.contains("skip_specs"), "{meta}");

    make_schema("slash-specs", "specs/");
    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "c",
        "--schema",
        "slash-specs",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let meta = fs::read_to_string(t.project().join("openspec/changes/c/.openspec.yaml")).unwrap();
    assert!(!meta.contains("skip_specs"), "{meta}");
}

#[test]
fn preset_commands_print_dedicated_store_banner() {
    let t = Temp::new();
    let shared = make_checkout(&t, "stores/team-shared", "team");
    t.registry_one("team", &shared);
    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let bind = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
    ]);
    assert!(bind.status.success(), "{}", stderr(&bind));
    let binding = fs::canonicalize(t.project())
        .unwrap()
        .join("openspec/.local/store-checkout.yaml");
    let checkout = fs::canonicalize(&dedicated).unwrap();
    let banner = format!(
        "Using OpenSpec root: team ({})\nBound in: {}\n",
        checkout.display(),
        binding.display()
    );
    let outside = t.0.join("outside-one");
    fs::create_dir_all(outside.join("presets")).unwrap();
    fs::write(outside.join("presets/one.yaml"), "schema: spec-driven\n").unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        outside.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(stderr(&out).starts_with(&banner), "{}", stderr(&out));

    let out = t.run(&["compat", "openspec", "preset", "update"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).starts_with(&banner), "{}", stderr(&out));

    let folder = t.0.join("dedicated-extract");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(stderr(&out).starts_with(&banner), "{}", stderr(&out));
}

#[test]
fn preset_preparation_failure_omits_null_root_optionals() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets:\n  - path: ./missing\n    use: [one]\n");
    for args in [
        vec!["compat", "openspec", "list", "--json"],
        vec!["compat", "openspec", "status", "--all", "--json"],
        vec!["compat", "openspec", "schemas", "--json"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let value = json(&out);
        let root = value["root"].as_object().unwrap();
        let keys: Vec<&str> = root.keys().map(String::as_str).collect();
        assert_eq!(keys, ["path", "source"], "{args:?}: {value}");
        assert_eq!(value["status"][0]["code"], "preset_collection_missing");
    }
}

#[test]
fn non_string_use_element_reports_pinned_kebab_message() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets:\n  - path: ./collections/base\n    use: [123]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    let status = &value["status"][0];
    assert_eq!(status["code"], "preset_link_invalid");
    let message = status["message"].as_str().unwrap();
    let file = t.project().join("openspec/config.yaml");
    assert_eq!(
        message,
        format!(
            "presets[0] in {} lists '123' in use. A preset's name must be kebab-case with lowercase letters, numbers, and single hyphen separators.",
            file.display()
        )
    );
}

fn tree_bytes(root: &Path) -> std::collections::BTreeMap<String, (u32, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut std::collections::BTreeMap<String, (u32, Vec<u8>)>) {
        let mut entries: Vec<_> = fs::read_dir(dir).unwrap().flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let file_type = entry.file_type().unwrap();
            if file_type.is_dir() {
                let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
                out.insert(format!("{rel}/"), (mode, Vec::new()));
                walk(root, &path, out);
            } else {
                let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
                out.insert(rel, (mode, fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn preset_extract_rolls_back_config_and_metadata_write_failures() {
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    t.config("schema: custom\ncontext: keep\nrules:\n  proposal:\n    - rule\n");
    t.change_with_meta("demo", Some("schema: custom\ncreated: 2026-01-01\n"));
    let config_path = t.project().join("openspec/config.yaml");
    let metadata_path = t.project().join("openspec/changes/demo/.openspec.yaml");
    let before = tree_bytes(&t.project());

    // Failure writing the project config after the preset folder/schema/file steps.
    let original_mode = fs::metadata(&config_path).unwrap().permissions().mode();
    fs::set_permissions(&config_path, fs::Permissions::from_mode(0o444)).unwrap();
    let folder = t.0.join("rollback-config");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Couldn't create the preset:"), "{err}");
    assert!(err.contains("Nothing was changed."), "{err}");
    fs::set_permissions(&config_path, fs::Permissions::from_mode(original_mode)).unwrap();
    assert_eq!(before, tree_bytes(&t.project()));
    assert!(!folder.exists());

    // Failure writing active-change metadata rolls back config and newly written files.
    let metadata_mode = fs::metadata(&metadata_path).unwrap().permissions().mode();
    fs::set_permissions(&metadata_path, fs::Permissions::from_mode(0o444)).unwrap();
    let folder = t.0.join("rollback-metadata");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Couldn't create the preset:"), "{err}");
    assert!(err.contains("Nothing was changed."), "{err}");
    fs::set_permissions(&metadata_path, fs::Permissions::from_mode(metadata_mode)).unwrap();
    assert_eq!(before, tree_bytes(&t.project()));
    assert!(!folder.exists());
}

#[test]
fn preset_edit_preserves_comments_inside_presets_and_link_order() {
    let t = Temp::new();
    let a = t.project().join("collections/a");
    let b = t.project().join("collections/b");
    let c = t.project().join("collections/c");
    for (dir, name) in [(&a, "one"), (&b, "b1"), (&c, "c1")] {
        fs::create_dir_all(dir.join("presets")).unwrap();
        fs::write(
            dir.join("presets").join(format!("{name}.yaml")),
            "schema: spec-driven\n",
        )
        .unwrap();
    }
    t.preset(&b, "b2", "schema: spec-driven\n");
    fs::create_dir_all(b.join("presets")).unwrap();
    t.config(
        "schema: spec-driven\npresets:\n  - path: ../collections/a\n    use: [one]\n# between\n  - path: ../collections/b\n    use: [b1]\n",
    );
    let original_comment = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "b2",
        "./collections/b",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("# between\n"), "{config}");
    assert!(
        config.contains("  - path: ../collections/b\n    use: [b1, b2]"),
        "{config}"
    );
    assert_eq!(
        config.matches("- path: ../collections/b").count(),
        1,
        "{config}"
    );
    assert!(
        config.find("../collections/a").unwrap() < config.find("../collections/b").unwrap(),
        "{config}"
    );

    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "c1",
        "./collections/c",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    let pos_a = config.find("../collections/a").unwrap();
    let pos_b = config.find("../collections/b").unwrap();
    let pos_c = config.find("../collections/c").unwrap();
    assert!(pos_a < pos_b && pos_b < pos_c, "{config}");
    assert!(config.contains("# between\n"), "{config}");
    let _ = original_comment;

    // CRLF and comments survive an add as bytes.
    t.config("schema: spec-driven\r\n# keep\r\ncontext: stay\r\n");
    let before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/a",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let after = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(after.contains("# keep\r\ncontext: stay\r\n"), "{after}");
    assert!(!after.replace("\r\n", "").contains('\n'), "{after}");
    assert!(before.ends_with(b"context: stay\r\n"));
}

#[test]
fn preset_commands_fail_closed_on_unreadable_or_escaping_config() {
    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.config("schema: spec-driven\n");
    let config_path = t.project().join("openspec/config.yaml");
    let invalid = b"schema: spec-driven\n# \xff\xfe invalid\ncontext: keep\n".to_vec();
    fs::write(&config_path, &invalid).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("Couldn't read") || err.contains("Couldn't edit"),
        "{err}"
    );
    assert_eq!(fs::read(&config_path).unwrap(), invalid);

    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.config("schema: spec-driven\n");
    let config_path = t.project().join("openspec/config.yaml");
    let outside = t.0.join("outside-config.yaml");
    fs::write(&outside, "schema: spec-driven\n# outside\n").unwrap();
    fs::remove_file(&config_path).unwrap();
    std::os::unix::fs::symlink(&outside, &config_path).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Couldn't edit") || stderr(&out).contains("Couldn't read"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        fs::read_to_string(&outside).unwrap(),
        "schema: spec-driven\n# outside\n"
    );
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        t.0.join("extracted").to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(&outside).unwrap(),
        "schema: spec-driven\n# outside\n"
    );
    assert!(!t.0.join("extracted").exists());
}

#[test]
fn preset_template_symlink_containment() {
    let t = Temp::new();
    let collection = t.collection("base");
    let schema = collection.join("schemas/x");
    fs::create_dir_all(schema.join("templates")).unwrap();
    fs::write(
        schema.join("schema.yaml"),
        "name: x\nversion: 1\ndescription: x\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: t.md\n    instruction: p\n",
    )
    .unwrap();
    let outside = t.0.join("outside-template.md");
    fs::write(&outside, "SECRET-OUTSIDE-CONTENT\n").unwrap();
    std::os::unix::fs::symlink(&outside, schema.join("templates/t.md")).unwrap();
    t.preset(&collection, "bad", "schema: x\n");
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [bad]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("outside its preset collection"),
        "{value}"
    );

    // An inside-collection template symlink is allowed and read.
    let t = Temp::new();
    let collection = t.collection("base");
    let schema = collection.join("schemas/x");
    fs::create_dir_all(schema.join("templates")).unwrap();
    fs::write(
        schema.join("schema.yaml"),
        "name: x\nversion: 1\ndescription: x\nartifacts:\n  - id: proposal\n    generates: proposal.md\n    description: p\n    template: t.md\n    instruction: p\n",
    )
    .unwrap();
    fs::write(schema.join("templates/real.md"), "INSIDE-TEMPLATE\n").unwrap();
    std::os::unix::fs::symlink(
        schema.join("templates/real.md"),
        schema.join("templates/t.md"),
    )
    .unwrap();
    t.preset(&collection, "good", "schema: x\n");
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [good]\n");
    let out = t.run(&["compat", "openspec", "new", "change", "demo"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = t.run(&[
        "compat",
        "openspec",
        "instructions",
        "proposal",
        "--change",
        "demo",
        "--json",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["template"], "INSIDE-TEMPLATE\n");
}

#[test]
fn new_change_rejects_schema_suffix_in_metadata() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    make_project_schema(&t.project(), "custom", false);
    let out = t.run(&[
        "compat",
        "openspec",
        "new",
        "change",
        "foo",
        "--schema",
        "custom.yaml",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "change_error");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Schema 'custom.yaml' not found.")
    );
    assert!(!t.project().join("openspec/changes/foo").exists());
}

#[test]
fn scaffolded_metadata_only_change_reports_preset_errors_across_consumers() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let dir = t.project().join("openspec/changes/demo");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(".openspec.yaml"), "preset: gone\n").unwrap();
    for args in [
        vec!["compat", "openspec", "show", "demo", "--json"],
        vec!["compat", "openspec", "validate", "demo", "--json"],
        vec!["compat", "openspec", "archive", "demo", "--json"],
    ] {
        let out = t.run(&args);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "preset_not_linked",
            "{args:?}: {value}"
        );
    }
    assert!(dir.is_dir());
}

#[test]
fn status_with_no_active_changes_is_success_with_root() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let out = t.run(&["compat", "openspec", "status", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["changes"], serde_json::json!([]));
    assert_eq!(value["message"], "No active changes.");
    assert_eq!(
        value["root"]["path"],
        t.project().to_string_lossy().as_ref()
    );
    assert_eq!(value["root"]["source"], "nearest");

    let out = t.run(&["compat", "openspec", "status", "--all", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    assert_eq!(value["message"], "No active changes.");
    assert_eq!(value["changes"], serde_json::json!([]));

    let out = t.run(&["compat", "openspec", "status"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(
        text(&out),
        "No active changes. Create one with: openspec new change <name>\n"
    );
}

#[test]
fn archived_list_uses_preset_schema_task_progress() {
    let t = Temp::new();
    let collection = t.collection("base");
    let schema = collection.join("schemas/shared");
    fs::create_dir_all(schema.join("templates")).unwrap();
    fs::write(
        schema.join("schema.yaml"),
        "name: shared\nversion: 1\ndescription: s\nartifacts:\n  - id: tasks\n    generates: other.md\n    description: t\n    template: tasks.md\n    instruction: t\n",
    )
    .unwrap();
    fs::write(schema.join("templates/tasks.md"), "x\n").unwrap();
    t.preset(&collection, "alpha", "schema: shared\n");
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [alpha]\n");
    let archived = t.project().join("openspec/changes/archive/2026-01-01-old");
    fs::create_dir_all(&archived).unwrap();
    fs::write(archived.join(".openspec.yaml"), "preset: alpha\n").unwrap();
    fs::write(archived.join("other.md"), "- [x] 1. done\n- [ ] 2. todo\n").unwrap();
    let out = t.run(&["compat", "openspec", "list", "--archived", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let entry = &value["changes"][0];
    assert_eq!(entry["name"], "2026-01-01-old");
    assert_eq!(entry["completedTasks"], 1);
    assert_eq!(entry["totalTasks"], 2);
    assert_eq!(entry["status"], "in-progress");

    let active = t.project().join("openspec/changes/active");
    fs::create_dir_all(&active).unwrap();
    fs::write(active.join(".openspec.yaml"), "preset: alpha\n").unwrap();
    fs::write(active.join("other.md"), "- [x] 1. done\n").unwrap();
    let out = t.run(&["compat", "openspec", "change", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let value = json(&out);
    let entries = value.as_array().unwrap();
    assert_eq!(entries[0]["id"], "active");
    assert_eq!(entries[0]["taskStatus"]["total"], 1);
    assert_eq!(entries[0]["taskStatus"]["completed"], 1);

    let out = t.run(&["compat", "openspec", "validate", "--archived", "--json"]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "{} {}",
        text(&out),
        stderr(&out)
    );
    let value = json(&out);
    assert_eq!(value["items"][0]["id"], "2026-01-01-old");
    assert!(
        value["items"][0]["issues"][0]["message"]
            .as_str()
            .unwrap()
            .contains("1 incomplete task (1/2 completed)")
    );
}

#[test]
fn schema_and_templates_commands_prepare_presets() {
    let t = Temp::new();
    t.config(
        "schema: spec-driven\npresets:\n  - repo: https://127.0.0.1:1/acme/presets.git\n    sha: 0123456789abcdef0123456789abcdef01234567\n    use: [one]\n",
    );
    for args in [
        vec!["compat", "openspec", "templates"],
        vec!["compat", "openspec", "schema", "which"],
    ] {
        let out = t.run(&args);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        let err = stderr(&out);
        assert!(
            err.contains(
                "Couldn't download the preset collection https://127.0.0.1:1/acme/presets.git"
            ),
            "{args:?}: {err}"
        );
        assert!(!err.contains("This build is offline"), "{args:?}: {err}");
    }
}

#[test]
fn preset_extract_rolls_back_schema_copy_and_original_removal_failures() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    fs::set_permissions(
        t.project().join("openspec/schemas/custom"),
        fs::Permissions::from_mode(0o750),
    )
    .unwrap();
    fs::set_permissions(
        t.project().join("openspec/schemas/custom/templates"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::set_permissions(
        t.project()
            .join("openspec/schemas/custom/templates/proposal.md"),
        fs::Permissions::from_mode(0o640),
    )
    .unwrap();
    t.config("schema: custom\ncontext: keep\n");
    let before = tree_bytes(&t.project());

    // Schema copy failure when the collection folder cannot be written.
    let folder = t.0.join("rollback-schema-copy");
    fs::create_dir_all(&folder).unwrap();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Nothing was changed."),
        "{}",
        stderr(&out)
    );
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(before, tree_bytes(&t.project()));
    assert!(!folder.join("schemas/custom").exists());

    // Preset write failure after the schema copy step.
    let folder = t.0.join("rollback-preset");
    fs::create_dir_all(folder.join("presets")).unwrap();
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o555)).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Nothing was changed."),
        "{}",
        stderr(&out)
    );
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(before, tree_bytes(&t.project()));
    assert!(!folder.join("schemas/custom").exists());
    assert!(!folder.join("presets/mine.yaml").exists());

    // Final-step failure removing the original project schema restores it from the copy.
    let schemas_dir = t.project().join("openspec/schemas");
    let original_mode = fs::metadata(&schemas_dir).unwrap().permissions().mode();
    fs::set_permissions(&schemas_dir, fs::Permissions::from_mode(0o555)).unwrap();
    let folder = t.0.join("rollback-remove");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    fs::set_permissions(&schemas_dir, fs::Permissions::from_mode(original_mode)).unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("Nothing was changed."),
        "{}",
        stderr(&out)
    );
    assert_eq!(before, tree_bytes(&t.project()));
    assert!(!folder.exists());
}

#[test]
fn init_pointer_parser_agrees_with_root_for_malformed_lifecycle_and_tags() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("store:\n  id: team\n  checkout: shared\nlifecycle: *missing\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["root"]["store_id"], "team");
    let out = t.run(&["compat", "openspec", "init", "--tools", "none"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert!(!t.project().join("openspec/changes").exists());

    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("store: !<tag:yaml.org,2002:str> team\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["root"]["store_id"], "team");
    let out = t.run(&["compat", "openspec", "init", "--tools", "none"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("{schema: spec-driven, store: team, lifecycle: *missing}\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    assert_eq!(json(&out)["root"]["store_id"], "team");
    let out = t.run(&["compat", "openspec", "init", "--tools", "none"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
}

#[test]
fn empty_presets_placeholder_preserves_inline_comment_and_uppercase_null() {
    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    for (value, comment) in [
        ("[] # keep", Some("# keep")),
        ("Null # note", Some("# note")),
        ("!!null # tag", Some("# tag")),
    ] {
        t.config(&format!(
            "schema: spec-driven\npresets: {value}\ncontext: stay\n"
        ));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "add",
            "one",
            "./collections/base",
        ]);
        assert!(
            out.status.success(),
            "{value}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(
            config.contains("  - path: ../collections/base\n    use: [one]\n"),
            "{config}"
        );
        if let Some(comment) = comment {
            assert!(config.contains(&format!("  {comment}\n")), "{config}");
        }
        assert!(config.contains("context: stay"), "{config}");
    }

    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.config("\u{feff}presets: !!null\nschema: spec-driven\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "one",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains("use: [one]"),
        "BOM !!null placeholder: {config:?}"
    );
    assert!(config.starts_with('\u{feff}'), "{config:?}");

    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.config("schema: spec-driven\npresets: [] # keep\ncontext: stay\n");
    let folder = t.0.join("extracted-comment");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains(&format!("  - path: {}", folder.display())),
        "{config}"
    );
    assert!(config.contains("  # keep\n"), "{config}");
    assert!(config.contains("context: stay"), "{config}");
}

#[test]
fn schema_commands_print_dedicated_store_banner_and_dedicated_failure_key_order() {
    let t = Temp::new();
    let shared = make_checkout(&t, "stores/team-shared", "team");
    t.registry_one("team", &shared);
    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    make_project_schema(&dedicated, "demo", false);
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let bind = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
    ]);
    assert!(bind.status.success(), "{}", stderr(&bind));
    let project = fs::canonicalize(t.project()).unwrap();
    let checkout = fs::canonicalize(&dedicated).unwrap();
    let binding = project.join("openspec/.local/store-checkout.yaml");
    let banner = format!(
        "Using OpenSpec root: team ({})\nBound in: {}\n",
        checkout.display(),
        binding.display()
    );
    for args in [
        vec!["compat", "openspec", "schema", "which", "demo"],
        vec!["compat", "openspec", "schema", "validate", "demo"],
        vec!["compat", "openspec", "templates", "--schema", "demo"],
        vec!["compat", "openspec", "schema", "fork", "demo", "demo-copy"],
        vec![
            "compat",
            "openspec",
            "schema",
            "init",
            "demo-new",
            "--artifacts",
            "proposal,tasks",
        ],
    ] {
        let out = t.run(&args);
        assert!(
            out.status.success(),
            "{args:?}: {} {}",
            text(&out),
            stderr(&out)
        );
        assert!(stderr(&out).contains(&banner), "{args:?}: {}", stderr(&out));
    }

    fs::write(
        dedicated.join("openspec/config.yaml"),
        "schema: spec-driven\npresets:\n  - path: ./missing\n    use: [one]\n",
    )
    .unwrap();
    for args in [
        vec!["compat", "openspec", "list", "--json"],
        vec!["compat", "openspec", "status", "--all", "--json"],
        vec!["compat", "openspec", "schemas", "--json"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let raw = text(&out);
        let root_start = raw.find("\"root\":").unwrap();
        let root_text = &raw[root_start..];
        let indices = [
            root_text.find("\"path\"").unwrap(),
            root_text.find("\"source\"").unwrap(),
            root_text.find("\"store_id\"").unwrap(),
            root_text.find("\"binding\"").unwrap(),
        ];
        assert!(
            indices.windows(2).all(|pair| pair[0] < pair[1]),
            "{args:?}: {raw}"
        );
        assert_eq!(json(&out)["status"][0]["code"], "preset_collection_missing");
    }
}

#[test]
fn preset_non_string_keys_are_strict_unknown_fields() {
    let t = Temp::new();
    t.config(
        "schema: spec-driven\npresets:\n  - path: ./collections/base\n    1: x\n    use: [one]\n",
    );
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_link_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("has an unknown field: 1.")
    );

    let collection = t.collection("base");
    fs::write(
        collection.join("presets/one.yaml"),
        "schema: spec-driven\n123: x\n",
    )
    .unwrap();
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [one]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("sets 123, which a preset can't set.")
    );
}

#[test]
fn doctor_inspects_resolved_root_health_and_diagnostics() {
    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/changes")).unwrap();
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let raw = text(&out);
    let value = json(&out);
    assert_eq!(value["root"]["healthy"], false);
    let status = &value["root"]["status"][0];
    assert_eq!(status["severity"], "error");
    assert_eq!(status["code"], "openspec_config_missing");
    assert_eq!(status["target"], "openspec.config");
    let severity = raw.find("\"severity\": \"error\"").unwrap();
    let code = raw.find("\"code\": \"openspec_config_missing\"").unwrap();
    let message = raw
        .find("\"message\": \"Missing openspec/config.yaml")
        .unwrap();
    let target = raw.find("\"target\": \"openspec.config\"").unwrap();
    assert!(
        severity < code && code < message && message < target,
        "{raw}"
    );

    let out = t.run(&["compat", "openspec", "doctor"]);
    assert!(out.status.success());
    let human = text(&out);
    assert!(human.contains("  OpenSpec root: unhealthy\n"), "{human}");
    assert!(
        human.contains("  - Missing openspec/config.yaml or openspec/config.yml.\n"),
        "{human}"
    );

    let t = Temp::new();
    fs::create_dir_all(t.project().join("openspec/config.yaml")).unwrap();
    fs::create_dir_all(t.project().join("openspec/changes")).unwrap();
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(value["root"]["healthy"], false);
    assert_eq!(
        value["root"]["status"][0]["code"],
        "openspec_config_not_file"
    );

    let t = Temp::new();
    t.config("schema: spec-driven\n");
    let out = t.run(&["compat", "openspec", "doctor", "--json"]);
    assert!(out.status.success());
    let value = json(&out);
    assert_eq!(value["root"]["healthy"], true);
    assert_eq!(value["root"]["status"], serde_json::json!([]));
    assert_eq!(value["status"], serde_json::json!([]));
    assert_eq!(value["references"], serde_json::json!([]));
}

#[test]
fn preset_edit_handles_indentless_sequences_flow_settings_and_semantic_mismatch() {
    let t = Temp::new();
    let collection = t.collection("base");
    t.preset(&collection, "one", "schema: spec-driven\n");
    t.preset(&collection, "two", "schema: spec-driven\n");
    t.config("schema: spec-driven\npresets:\n- path: ../collections/base\n  use: [one]\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "add",
        "two",
        "./collections/base",
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(
        config.contains("- path: ../collections/base\n  use: [one, two]\n"),
        "{config}"
    );

    let folder = t.0.join("extracted-indentless");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.contains("- path: "), "{config}");
    assert!(
        config.contains("    use: [mine]\n") || config.contains("  use: [mine]\n"),
        "{config}"
    );
    assert!(folder.join("presets/mine.yaml").is_file());

    // Multi-line flow mapping moved out during extract.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules: {\n  proposal: [rule]\n}\ncontext: keep\n");
    let folder = t.0.join("extracted-flow");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(!config.contains("rules:"), "{config}");
    assert!(config.contains("context: keep"), "{config}");
    let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
    assert!(preset.contains("rules: {"), "{preset}");
    assert!(preset.contains("proposal: [rule]"), "{preset}");
    assert!(
        t.run(&["compat", "openspec", "list", "--json"])
            .status
            .success()
    );

    // Removing an anchor still referenced elsewhere fails as an edit error, not a read error.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules: &shared\n  proposal: [rule]\nextra: *shared\n");
    let folder = t.0.join("extracted-anchor");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Couldn't edit"), "{err}");
    assert!(!err.contains("Couldn't read"), "{err}");
    assert!(!err.contains("malformed YAML"), "{err}");
}

#[test]
fn store_map_non_string_key_is_invalid_across_consumers() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("store:\n  id: team\n  1: extra\n");
    for args in [
        vec!["compat", "openspec", "list", "--json"],
        vec!["compat", "openspec", "doctor", "--json"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "invalid_store_pointer",
            "{args:?}: {value}"
        );
        assert!(
            value["status"][0]["message"]
                .as_str()
                .unwrap()
                .contains("a store map needs an id")
        );
    }
    let out = t.run(&["compat", "openspec", "init", "--tools", "none"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("The store declaration in"), "{err}");
    assert!(err.contains("a store map needs an id"), "{err}");
    assert!(
        err.contains("Fix or remove the store: line before running openspec init."),
        "{err}"
    );
    assert!(!text(&out).contains("initialized"), "{}", text(&out));
}

#[test]
fn preset_operations_numeric_key_is_rejected() {
    let t = Temp::new();
    let collection = t.collection("base");
    fs::write(
        collection.join("presets/badop.yaml"),
        "schema: spec-driven\noperations:\n  1:\n    guidance: [x]\n",
    )
    .unwrap();
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/base\n    use: [badop]\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_invalid");
    assert!(
        value["status"][0]["message"]
            .as_str()
            .unwrap()
            .contains("Unknown operation ID '1'.")
    );
}

#[test]
fn status_all_entries_keep_success_and_failure_field_order() {
    let t = Temp::new();
    t.config("schema: spec-driven\n");
    t.change_with_meta("aaa-good", Some("schema: spec-driven\nskip_specs: true\n"));
    t.change_with_meta("zzz-bad", Some("preset: gone\n"));
    let out = t.run(&["compat", "openspec", "status", "--all", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let raw = text(&out);
    let good = raw.find("\"changeName\": \"aaa-good\"").unwrap();
    let schema = raw[good..].find("\"schemaName\": \"spec-driven\"").unwrap() + good;
    let home = raw[good..].find("\"planningHome\":").unwrap() + good;
    let root = raw[good..].find("\"changeRoot\":").unwrap() + good;
    assert!(good < schema && schema < home && home < root, "{raw}");
    let bad = raw.find("\"changeName\": \"zzz-bad\"").unwrap();
    let status = raw[bad..].find("\"status\": [").unwrap() + bad;
    let severity = raw[bad..].find("\"severity\": \"error\"").unwrap() + bad;
    let code = raw[bad..].find("\"code\": \"preset_not_linked\"").unwrap() + bad;
    let message = raw[bad..].find("\"message\":").unwrap() + bad;
    let target = raw[bad..].find("\"target\": \"preset\"").unwrap() + bad;
    let fix = raw[bad..].find("\"fix\":").unwrap() + bad;
    assert!(
        bad < status
            && status < severity
            && severity < code
            && code < message
            && message < target
            && target < fix,
        "{raw}"
    );

    // Error payloads and doctor failure preserve pinned key order.
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success());
    let t2 = Temp::new();
    let empty = t2.0.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let out = t2.run_in(&empty, &["compat", "openspec", "doctor", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let raw = text(&out);
    let root = raw.find("\"root\":").unwrap();
    let store = raw.find("\"store\":").unwrap();
    let references = raw.find("\"references\":").unwrap();
    let status = raw.find("\"status\":").unwrap();
    assert!(
        root < store && store < references && references < status,
        "{raw}"
    );
    let severity = raw.find("\"severity\": \"error\"").unwrap();
    let code = raw.find("\"code\": \"no_openspec_root\"").unwrap();
    let message = raw.find("\"message\":").unwrap();
    let target = raw.find("\"target\": \"openspec.root\"").unwrap();
    let fix = raw.find("\"fix\":").unwrap();
    assert!(
        severity < code && code < message && message < target && target < fix,
        "{raw}"
    );
}

#[test]
fn preset_and_store_diagnostic_key_order_across_commands() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets:\n  - path: ./missing\n    use: [one]\n");
    for args in [
        vec!["compat", "openspec", "list", "--json"],
        vec!["compat", "openspec", "status", "--all", "--json"],
        vec!["compat", "openspec", "schemas", "--json"],
        vec!["compat", "openspec", "context", "--json"],
        vec!["compat", "openspec", "instructions", "create", "--json"],
        vec!["compat", "openspec", "lifecycle", "actions", "--json"],
    ] {
        let out = t.run(&args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let raw = text(&out);
        let severity = raw.find("\"severity\": \"error\"").unwrap();
        let code = raw.find("\"code\": \"preset_collection_missing\"").unwrap();
        let message = raw.find("\"message\":").unwrap();
        let target = raw.find("\"target\": \"config.presets\"").unwrap();
        let fix = raw.find("\"fix\":").unwrap();
        assert!(
            severity < code && code < message && message < target && target < fix,
            "{args:?}: {raw}"
        );
    }

    let t = Temp::new();
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let out = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        "/missing/checkout",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let raw = text(&out);
    for key in [
        "\"store\":",
        "\"project\":",
        "\"path\":",
        "\"binding\":",
        "\"status\":",
    ] {
        assert!(raw.contains(key), "{raw}");
    }
    let severity = raw.find("\"severity\": \"error\"").unwrap();
    let code = raw.find("\"code\": \"store_bind_not_a_checkout\"").unwrap();
    let message = raw.find("\"message\":").unwrap();
    let target = raw.find("\"target\": \"store.checkout\"").unwrap();
    let fix = raw.find("\"fix\":").unwrap();
    assert!(
        severity < code && code < message && message < target && target < fix,
        "{raw}"
    );
}

#[test]
fn pointer_quoted_block_lifecycle_and_extract_warnings() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    t.config("store: team\n\"lifecycle\": *missing\n");
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let out = t.run(&["compat", "openspec", "init", "--tools", "none"]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));

    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: 123\n");
    let folder = t.0.join("extracted-warning");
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
        stderr(&out).to_lowercase().contains("context"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn preset_extract_replaces_multiline_schema_metadata_and_keeps_change_valid() {
    for (label, header) in [("folded", ">-"), ("literal", "|-")] {
        let t = Temp::new();
        t.config("schema: spec-driven\n");
        t.change_with_meta(
            "demo",
            Some(&format!(
                "schema: {header}\n  spec-driven\ncreated: 2026-01-01\n"
            )),
        );
        let folder = t.0.join(format!("extracted-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let metadata =
            fs::read_to_string(t.project().join("openspec/changes/demo/.openspec.yaml")).unwrap();
        assert_eq!(
            metadata, "preset: mine\ncreated: 2026-01-01\n",
            "{label}: {metadata}"
        );
        assert!(!metadata.contains("schema:"), "{label}: {metadata}");
        assert!(!metadata.contains("spec-driven"), "{label}: {metadata}");
        let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let value = json(&out);
        assert_eq!(value["changeName"], "demo");
        assert_eq!(value["schemaName"], "spec-driven");
        assert!(
            folder.join("presets/mine.yaml").is_file(),
            "{label}: preset missing"
        );
    }
}

#[test]
fn preset_extract_moves_settings_after_plain_scalars_with_flow_punctuation() {
    let cases = [
        (
            "bracket",
            "schema: spec-driven\ncontext: a [ b\nrules:\n  proposal: [rule]\n",
            "rules",
            "proposal: [rule]",
        ),
        (
            "brace",
            "schema: spec-driven\ncontext: a { b\noperations:\n  apply:\n    guidance: [g]\n",
            "operations",
            "guidance: [g]",
        ),
        (
            "nested-bracket",
            "schema: spec-driven\ncontext:\n  a [ b\nrules:\n  proposal: [rule]\n",
            "rules",
            "proposal: [rule]",
        ),
    ];
    for (label, config_body, key, needle) in cases {
        let t = Temp::new();
        t.config(config_body);
        let folder = t.0.join(format!("extracted-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(!config.contains(&format!("{key}:")), "{label}: {config}");
        assert!(config.contains("context:"), "{label}: {config}");
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains(&format!("{key}:")), "{label}: {preset}");
        assert!(preset.contains(needle), "{label}: {preset}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }
}

#[test]
fn preset_extract_handles_bom_config() {
    let t = Temp::new();
    t.config("\u{feff}schema: spec-driven\nrules:\n  proposal: [rule]\ncontext: stay\n");
    let folder = t.0.join("extracted-bom");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
    assert!(config.starts_with('\u{feff}'), "{}", config.escape_debug());
    assert!(config.contains("presets:"), "{config}");
    assert!(config.contains("context: stay"), "{config}");
    assert!(!config.contains("rules:"), "{config}");
    assert!(!config.contains("schema:"), "{config}");
    let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
    assert!(preset.contains("rules:"), "{preset}");
    assert!(preset.contains("proposal: [rule]"), "{preset}");
    assert!(
        t.run(&["compat", "openspec", "list", "--json"])
            .status
            .success()
    );
}

#[test]
fn context_failure_root_json_matches_pinned_shape_plain_and_dedicated() {
    let t = Temp::new();
    t.config("schema: spec-driven\npresets:\n  - path: ./missing\n    use: [one]\n");
    let out = t.run(&["compat", "openspec", "context", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let raw = text(&out);
    let root = raw.find("\"root\":").unwrap();
    let path = raw.find("\"path\":").unwrap();
    let source = raw.find("\"source\": \"nearest\"").unwrap();
    let members = raw.find("\"members\":").unwrap();
    let status = raw.find("\"status\":").unwrap();
    assert!(
        root < path && path < source && source < members && members < status,
        "{raw}"
    );
    assert!(!raw.contains("\"role\""), "{raw}");
    assert!(!raw.contains("store_id"), "{raw}");
    assert!(!raw.contains("binding"), "{raw}");
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "preset_collection_missing");

    let t = Temp::new();
    let shared = make_checkout(&t, "stores/team-shared", "team");
    t.registry_one("team", &shared);
    let dedicated = make_checkout(&t, "checkouts/team-dedicated", "team");
    t.config("schema: spec-driven\nstore:\n  id: team\n  checkout: dedicated\n");
    let bind = t.run(&[
        "compat",
        "openspec",
        "store",
        "bind",
        dedicated.to_str().unwrap(),
    ]);
    assert!(bind.status.success(), "{}", stderr(&bind));
    fs::write(
        dedicated.join("openspec/config.yaml"),
        "schema: spec-driven\npresets:\n  - path: ./missing\n    use: [one]\n",
    )
    .unwrap();
    let out = t.run(&["compat", "openspec", "context", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let raw = text(&out);
    let root = raw.find("\"root\":").unwrap();
    let path = raw.find("\"path\":").unwrap();
    let source = raw.find("\"source\":").unwrap();
    let store_id = raw.find("\"store_id\": \"team\"").unwrap();
    let binding = raw.find("\"binding\":").unwrap();
    let members = raw.find("\"members\":").unwrap();
    let status = raw.find("\"status\":").unwrap();
    assert!(
        root < path
            && path < source
            && source < store_id
            && store_id < binding
            && binding < members
            && members < status,
        "{raw}"
    );
    assert!(!raw.contains("\"role\""), "{raw}");
    let value = json(&out);
    assert_eq!(value["root"]["store_id"], "team");
    assert_eq!(value["status"][0]["code"], "preset_collection_missing");
}

#[test]
fn preset_extract_rejects_preexisting_symlink_targets_without_changes() {
    // Dangling preset-file symlink must not escape the collection or be removed.
    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: keep\nrules:\n  proposal: [rule]\n");
    let collection = t.project().join("collections/sym-file");
    fs::create_dir_all(collection.join("presets")).unwrap();
    let outside = t.0.join("outside-leak.yaml");
    let link = collection.join("presets/mine.yaml");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    let config_before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        collection.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("There's already a preset named 'mine':"),
        "{err}"
    );
    assert!(!outside.exists(), "preset write escaped the collection");
    assert!(
        fs::symlink_metadata(&link).is_ok_and(|metadata| metadata.file_type().is_symlink()),
        "pre-existing symlink was modified"
    );
    assert_eq!(
        config_before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );

    // A symlinked presets folder is rejected before any write.
    let t = Temp::new();
    t.config("schema: spec-driven\ncontext: keep\nrules:\n  proposal: [rule]\n");
    let collection = t.project().join("collections/sym-dir");
    fs::create_dir_all(&collection).unwrap();
    let outside_dir = t.0.join("outside-presets");
    fs::create_dir_all(&outside_dir).unwrap();
    let presets_link = collection.join("presets");
    std::os::unix::fs::symlink(&outside_dir, &presets_link).unwrap();
    let config_before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        collection.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("not a regular folder"), "{err}");
    assert!(!outside_dir.join("mine.yaml").exists());
    assert!(fs::read_dir(&outside_dir).unwrap().next().is_none());
    assert!(
        fs::symlink_metadata(&presets_link).is_ok_and(|metadata| metadata.file_type().is_symlink()),
        "pre-existing presets symlink was modified"
    );
    assert_eq!(
        config_before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
}

#[test]
fn preset_extract_uses_parsed_spans_for_flow_quotes_and_key_spellings() {
    let flow_cases = [
        (
            "tagged-quote",
            "schema: spec-driven\nextra: {\n  a: !!str \"x { y\"\n}\nrules:\n  proposal: [rule]\n",
            false,
            false,
        ),
        (
            "anchored-quote",
            "schema: spec-driven\nextra: {\n  a: &q \"x { y\"\n}\nrules:\n  proposal: [rule]\n",
            false,
            false,
        ),
        (
            "context-flow",
            "schema: spec-driven\ncontext: {\n  a: !!str \"x { y\"\n}\nrules:\n  proposal: [rule]\n",
            false,
            false,
        ),
        (
            "crlf-flow",
            "schema: spec-driven\r\nextra: {\r\n  a: !!str \"x { y\"\r\n}\r\nrules:\r\n  proposal: [rule]\r\n",
            false,
            false,
        ),
        (
            "bom-flow",
            "\u{feff}schema: spec-driven\nextra: {\n  a: !!str \"x { y\"\n}\nrules:\n  proposal: [rule]\n",
            true,
            false,
        ),
    ];
    for (label, config_body, expect_bom, _) in flow_cases {
        let t = Temp::new();
        t.config(config_body);
        let folder = t.0.join(format!("extracted-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert_eq!(
            config.starts_with('\u{feff}'),
            expect_bom,
            "{label}: {config:?}"
        );
        assert!(!config.contains("rules:"), "{label}: {config}");
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains("rules:"), "{label}: {preset}");
        assert!(preset.contains("proposal: [rule]"), "{label}: {preset}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }

    for (label, config_body, preset_needle) in [
        (
            "tagged-key",
            "!!str rules:\n  proposal: [rule]\ncontext: keep\n",
            "proposal: [rule]",
        ),
        (
            "escaped-key",
            "\"rul\\u0065s\":\n  proposal: [rule]\ncontext: keep\n",
            "proposal: [rule]",
        ),
    ] {
        let t = Temp::new();
        t.config(config_body);
        let folder = t.0.join(format!("extracted-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(!config.contains("proposal: [rule]"), "{label}: {config}");
        assert!(config.contains("context: keep"), "{label}: {config}");
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains(preset_needle), "{label}: {preset}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }

    // Explicit keys are unsupported and fail closed before writes for both commands.
    for args_kind in ["extract", "add"] {
        let t = Temp::new();
        let collection = t.collection("base");
        t.preset(&collection, "one", "schema: spec-driven\n");
        t.config("schema: spec-driven\n? rules\n:\n  proposal: [rule]\ncontext: keep\n");
        let config_path = t.project().join("openspec/config.yaml");
        let before = fs::read(&config_path).unwrap();
        let folder = t.0.join("extracted-explicit");
        let out = if args_kind == "extract" {
            t.run(&[
                "compat",
                "openspec",
                "preset",
                "extract",
                "mine",
                folder.to_str().unwrap(),
            ])
        } else {
            t.run(&[
                "compat",
                "openspec",
                "preset",
                "add",
                "one",
                "./collections/base",
            ])
        };
        assert_eq!(out.status.code(), Some(1), "{args_kind}: {}", text(&out));
        let err = stderr(&out);
        assert!(err.contains("Couldn't edit"), "{args_kind}: {err}");
        assert!(!err.contains("malformed YAML"), "{args_kind}: {err}");
        assert_eq!(fs::read(&config_path).unwrap(), before, "{args_kind}");
        assert!(!folder.exists(), "{args_kind}");
    }
}

#[test]
fn preset_extract_fails_closed_on_metadata_annotations() {
    let cases = [
        (
            "alias",
            "base: &s spec-driven\nschema: *s\ncreated: 2026-01-01\n",
        ),
        ("anchor", "schema: &s spec-driven\ncreated: 2026-01-01\n"),
        ("tag", "schema: !!str spec-driven\ncreated: 2026-01-01\n"),
        (
            "block-anchor",
            "schema: &s >-\n  spec-driven\ncreated: 2026-01-01\n",
        ),
    ];
    for (label, metadata_body) in cases {
        let t = Temp::new();
        t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
        t.change_with_meta("demo", Some(metadata_body));
        let metadata_path = t.project().join("openspec/changes/demo/.openspec.yaml");
        let config_path = t.project().join("openspec/config.yaml");
        let metadata_before = fs::read(&metadata_path).unwrap();
        let config_before = fs::read(&config_path).unwrap();
        let folder = t.0.join(format!("extracted-metadata-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert_eq!(out.status.code(), Some(1), "{label}: {}", text(&out));
        let err = stderr(&out);
        assert!(err.contains("Couldn't edit"), "{label}: {err}");
        assert!(err.contains("Edit it by hand."), "{label}: {err}");
        assert_eq!(
            fs::read(&metadata_path).unwrap(),
            metadata_before,
            "{label}"
        );
        assert_eq!(fs::read(&config_path).unwrap(), config_before, "{label}");
        assert!(!folder.exists(), "{label}");
    }
}

#[test]
fn preset_extract_symlink_preflight_preserves_pinned_error_precedence() {
    // Linked-name collision wins over the symlinked target directory.
    let t = Temp::new();
    let good = t.collection("good");
    t.preset(&good, "mine", "schema: spec-driven\n");
    t.config("schema: spec-driven\npresets:\n  - path: ../collections/good\n    use: [mine]\n");
    let target = t.project().join("collections/sym");
    fs::create_dir_all(&target).unwrap();
    let outside = t.0.join("outside-precedence");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, target.join("presets")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        target.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("This project already links a preset named 'mine'."),
        "{}",
        stderr(&out)
    );
    assert!(fs::read_dir(&outside).unwrap().next().is_none());

    // Project settings validation precedes the symlinked target directory check.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules:\n  proposal: not-a-list\n");
    let target = t.project().join("collections/sym");
    fs::create_dir_all(&target).unwrap();
    let outside = t.0.join("outside-invalid");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, target.join("presets")).unwrap();
    let config_before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        target.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("The project's settings aren't valid:"),
        "{err}"
    );
    assert!(!err.contains("not a regular folder"), "{err}");
    assert_eq!(
        config_before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
    assert!(fs::read_dir(&outside).unwrap().next().is_none());

    // Schema-default and lifecycle validation precede the symlink target check.
    for (label, config_body, expected) in [
        (
            "invalid-schema",
            "schema: missing-default\n",
            "Can't use the project's default schema:",
        ),
        (
            "invalid-lifecycle",
            "schema: spec-driven\nlifecycle:\n  actions:\n    x:\n      unknown: field\n",
            "The project's lifecycle actions aren't valid:",
        ),
    ] {
        let t = Temp::new();
        t.config(config_body);
        let target = t.project().join("collections/sym");
        fs::create_dir_all(&target).unwrap();
        let outside = t.0.join(format!("outside-{label}"));
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, target.join("presets")).unwrap();
        let config_before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            target.to_str().unwrap(),
        ]);
        assert_eq!(out.status.code(), Some(1), "{label}: {}", text(&out));
        let err = stderr(&out);
        assert!(err.contains(expected), "{label}: {err}");
        assert!(!err.contains("not a regular folder"), "{label}: {err}");
        assert_eq!(
            config_before,
            fs::read(t.project().join("openspec/config.yaml")).unwrap()
        );
        assert!(fs::read_dir(&outside).unwrap().next().is_none());
    }
}

#[test]
fn preset_extract_handles_metadata_and_schema_symlinks_and_inside_root_config_link() {
    // Active-change metadata symlink is skipped untouched with a warning.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
    t.change_with_meta("demo", None);
    let metadata_path = t.project().join("openspec/changes/demo/.openspec.yaml");
    let outside_metadata = t.0.join("outside-metadata.yaml");
    fs::write(
        &outside_metadata,
        "schema: spec-driven\ncreated: 2026-01-01\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&outside_metadata, &metadata_path).unwrap();
    let folder = t.0.join("extracted-metadata-symlink");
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
        stderr(&out).contains("these changes no longer get the project's rules: demo"),
        "{}",
        stderr(&out)
    );
    assert!(
        fs::symlink_metadata(&metadata_path)
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
    );
    assert_eq!(
        fs::read_to_string(&outside_metadata).unwrap(),
        "schema: spec-driven\ncreated: 2026-01-01\n"
    );
    assert!(
        fs::read_to_string(folder.join("presets/mine.yaml"))
            .unwrap()
            .contains("proposal: [rule]")
    );

    // A symlinked schemas directory is rejected before any write.
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    t.config("schema: custom\nrules:\n  proposal: [rule]\n");
    let collection = t.project().join("collections/sym-schema");
    fs::create_dir_all(&collection).unwrap();
    let outside_schemas = t.0.join("outside-schemas");
    fs::create_dir_all(&outside_schemas).unwrap();
    let schemas_link = collection.join("schemas");
    std::os::unix::fs::symlink(&outside_schemas, &schemas_link).unwrap();
    let config_before = fs::read(t.project().join("openspec/config.yaml")).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        collection.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("not a regular folder"), "{err}");
    assert!(fs::read_dir(&outside_schemas).unwrap().next().is_none());
    assert!(
        fs::symlink_metadata(&schemas_link).is_ok_and(|metadata| metadata.file_type().is_symlink())
    );
    assert_eq!(
        config_before,
        fs::read(t.project().join("openspec/config.yaml")).unwrap()
    );
    assert!(!collection.join("presets/mine.yaml").exists());

    // An inside-root config symlink is rejected by safe write handling and rolled back.
    let t = Temp::new();
    t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
    let openspec = t.project().join("openspec");
    let config_path = openspec.join("config.yaml");
    let real_config = openspec.join("real-config.yaml");
    fs::rename(&config_path, &real_config).unwrap();
    std::os::unix::fs::symlink(&real_config, &config_path).unwrap();
    let target_before = fs::read(&real_config).unwrap();
    let folder = t.0.join("extracted-config-symlink");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("config.yaml is not a regular file."), "{err}");
    assert!(err.contains("Nothing was changed."), "{err}");
    assert!(
        fs::symlink_metadata(&config_path).is_ok_and(|metadata| metadata.file_type().is_symlink())
    );
    assert_eq!(fs::read(&real_config).unwrap(), target_before);
    assert!(!folder.exists());
}

#[test]
fn preset_extract_preserves_hash_lines_inside_moved_block_scalars() {
    for (label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        let t = Temp::new();
        let config_body = [
            "schema: spec-driven",
            "rules:",
            "  proposal:",
            "    - |",
            "      keep me",
            "      #notcomment",
            "context: keep",
        ]
        .join(newline)
            + newline;
        t.config(&config_body);
        let folder = t.0.join(format!("extracted-hash-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(!config.contains("rules:"), "{label}: {config}");
        assert!(!config.contains("#notcomment"), "{label}: {config}");
        assert!(
            config.contains(&format!("context: keep{newline}")),
            "{label}: {config}"
        );
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains("rules:\n"), "{label}: {preset}");
        assert!(preset.contains("      #notcomment\n"), "{label}: {preset}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }

    for (label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        let t = Temp::new();
        let config_body = [
            "schema: spec-driven",
            "lifecycle:",
            "  actions:",
            "    build:",
            "      title: Build",
            "      instructions: |",
            "        echo build",
            "        # end of build",
            "context: keep",
        ]
        .join(newline)
            + newline;
        t.config(&config_body);
        let folder = t.0.join(format!("extracted-lifecycle-hash-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(!config.contains("lifecycle:"), "{label}: {config}");
        assert!(!config.contains("# end of build"), "{label}: {config}");
        assert!(
            config.contains(&format!("context: keep{newline}")),
            "{label}: {config}"
        );
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains("instructions: |\n"), "{label}: {preset}");
        assert!(
            preset.contains("        # end of build\n"),
            "{label}: {preset}"
        );
    }
}

#[test]
fn preset_add_and_extract_extend_bare_dash_preset_items() {
    for (label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        for command in ["add", "extract"] {
            let t = Temp::new();
            let collection = t.collection("base");
            t.preset(&collection, "one", "schema: spec-driven\n");
            t.preset(&collection, "two", "schema: spec-driven\n");
            let config_body = [
                "schema: spec-driven",
                "presets:",
                "  -",
                "    path: ../collections/base",
                "    use: [one]",
            ]
            .join(newline)
                + newline;
            t.config(&config_body);
            let out = if command == "add" {
                t.run(&[
                    "compat",
                    "openspec",
                    "preset",
                    "add",
                    "two",
                    "./collections/base",
                ])
            } else {
                t.run(&[
                    "compat",
                    "openspec",
                    "preset",
                    "extract",
                    "mine",
                    collection.to_str().unwrap(),
                ])
            };
            assert!(
                out.status.success(),
                "{label}/{command}: {} {}",
                text(&out),
                stderr(&out)
            );
            let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
            let expected_use = if command == "add" {
                format!("    use: [one, two]{newline}")
            } else {
                format!("    use: [one, mine]{newline}")
            };
            assert!(
                config.contains(&expected_use),
                "{label}/{command}: {config:?}"
            );
            assert_eq!(
                config.matches("path: ../collections/base").count(),
                1,
                "{label}/{command}: {config:?}"
            );
            assert_eq!(
                config.matches("  -").count(),
                1,
                "{label}/{command}: {config:?}"
            );
            assert!(
                config.contains(&format!("  -{newline}")),
                "{label}/{command}: {config:?}"
            );
            if command == "extract" {
                assert!(collection.join("presets/mine.yaml").is_file());
            }
        }
    }
}

#[test]
fn preset_extract_fails_closed_on_header_flow_metadata() {
    let cases = [
        ("plain-header", "---\n{\n  schema: spec-driven\n}\n"),
        (
            "comment-header",
            "# header\n---\n{\n  schema: spec-driven\n}\n",
        ),
        (
            "directive-header",
            "%YAML 1.2\n---\n{\n  schema: spec-driven\n}\n",
        ),
        ("same-line-header", "--- { schema: spec-driven }\n"),
        (
            "tagged-flow-header",
            "---\n!!map {\n  schema: spec-driven\n}\n",
        ),
        (
            "custom-tag-flow",
            "---\n!custom {\n  schema: spec-driven\n}\n",
        ),
        (
            "anchored-flow-header",
            "---\n&a {\n  schema: spec-driven\n}\n",
        ),
        (
            "tag-anchor-flow",
            "---\n!!map &a {\n  schema: spec-driven\n}\n",
        ),
        (
            "anchor-tag-flow",
            "---\n&a !!map {\n  schema: spec-driven\n}\n",
        ),
        ("tagged-single-line", "!!map { schema: spec-driven }\n"),
        (
            "tagged-flow-no-header",
            "!!map {\n  schema: spec-driven\n}\n",
        ),
        (
            "custom-tag-flow-no-header",
            "!custom {\n  schema: spec-driven\n}\n",
        ),
        (
            "anchored-flow-no-header",
            "&a {\n  schema: spec-driven\n}\n",
        ),
        (
            "tag-anchor-flow-no-header",
            "!!map &a {\n  schema: spec-driven\n}\n",
        ),
        (
            "anchor-tag-flow-no-header",
            "&a !!map {\n  schema: spec-driven\n}\n",
        ),
    ];
    for (label, metadata_body) in cases {
        let t = Temp::new();
        t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
        t.change_with_meta("demo", Some(metadata_body));
        let metadata_path = t.project().join("openspec/changes/demo/.openspec.yaml");
        let config_path = t.project().join("openspec/config.yaml");
        let metadata_before = fs::read(&metadata_path).unwrap();
        let config_before = fs::read(&config_path).unwrap();
        let folder = t.0.join(format!("extracted-header-flow-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert_eq!(out.status.code(), Some(1), "{label}: {}", text(&out));
        let err = stderr(&out);
        assert!(err.contains("Couldn't edit"), "{label}: {err}");
        assert!(err.contains("Edit it by hand."), "{label}: {err}");
        assert_eq!(
            fs::read(&metadata_path).unwrap(),
            metadata_before,
            "{label}"
        );
        assert_eq!(fs::read(&config_path).unwrap(), config_before, "{label}");
        assert!(!folder.exists(), "{label}");
    }
}

#[test]
fn preset_extract_preserves_block_scalar_trailing_newlines_semantically() {
    fn parsed_top(text: &str, key: &str) -> saphyr::YamlOwned {
        use saphyr::LoadableYamlNode;
        let mut docs = saphyr::YamlOwned::load_from_str(text).expect("valid YAML");
        assert_eq!(docs.len(), 1);
        let document = docs.remove(0);
        let mapping = document.as_mapping().expect("mapping root");
        mapping
            .iter()
            .find_map(|(name, value)| (name.as_str() == Some(key)).then(|| value.clone()))
            .unwrap_or_else(|| panic!("missing top-level key {key}"))
    }
    fn assert_moved_preserved(original: &str, preset: &str, keys: &[&str]) {
        for key in keys {
            assert_eq!(
                parsed_top(preset, key),
                parsed_top(original, key),
                "moved value changed for {key}; preset={preset:?}"
            );
        }
    }
    fn extract(t: &Temp, folder: &Path) {
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    }
    fn preset(folder: &Path) -> String {
        fs::read_to_string(folder.join("presets/mine.yaml")).unwrap()
    }

    // Keep-chomping rules before a following top-level key, LF and CRLF.
    for (label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        let t = Temp::new();
        let config = [
            "schema: spec-driven",
            "rules:",
            "  proposal:",
            "    - |+",
            "      line1",
            "      line2",
            "",
            "",
            "context: keep",
        ]
        .join(newline)
            + newline;
        t.config(&config);
        let folder = t.0.join(format!("extracted-keep-rules-{label}"));
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(&config, &raw, &["rules"]);
        assert!(raw.ends_with("      line2\n\n\n"), "{label}: {raw:?}");
        let edited = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(edited.contains("context: keep"), "{label}: {edited}");
    }

    // Folded keep-chomping rules before a following key.
    {
        let t = Temp::new();
        let config = "schema: spec-driven\nrules:\n  proposal:\n    - >+\n      line1\n      line2\n\ncontext: keep\n";
        t.config(config);
        let folder = t.0.join("extracted-folded-keep");
        extract(&t, &folder);
        assert_moved_preserved(config, &preset(&folder), &["rules"]);
    }

    // Keep-chomping rules at EOF with trailing blank lines (LF/CRLF/folded).
    for (label, header, newline) in [
        ("keep-lf", "|+", "\n"),
        ("keep-crlf", "|+", "\r\n"),
        ("folded-keep-crlf", ">+", "\r\n"),
    ] {
        let t = Temp::new();
        let config = format!(
            "schema: spec-driven{newline}rules:{newline}  proposal:{newline}    - {header}{newline}      line1{newline}{newline}"
        );
        t.config(&config);
        let folder = t.0.join(format!("extracted-keep-eof-{label}"));
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(&config, &raw, &["rules"]);
        assert!(raw.ends_with("      line1\n\n"), "{label}: {raw:?}");
    }

    // Clip/folded/keep EOF block scalars without a final newline keep bytes.
    for (label, header) in [
        ("literal-eof-nonl", "|"),
        ("folded-eof-nonl", ">"),
        ("keep-eof-nonl", "|+"),
    ] {
        let t = Temp::new();
        let config =
            format!("schema: spec-driven\nrules:\n  proposal:\n    - {header}\n      line1");
        t.config(&config);
        let folder = t.0.join(format!("extracted-{label}"));
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(&config, &raw, &["rules"]);
        assert!(raw.ends_with("      line1"), "{label}: {raw:?}");
    }

    // Keep-chomping operations guidance before a following key.
    {
        let t = Temp::new();
        let config = "schema: spec-driven\noperations:\n  apply:\n    guidance:\n      - |+\n        line1\n\ncontext: keep\n";
        t.config(config);
        let folder = t.0.join("extracted-keep-ops");
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(config, &raw, &["operations"]);
        assert!(raw.ends_with("        line1\n\n"));
    }

    // Keep-chomping lifecycle instructions as the last moved child.
    {
        let t = Temp::new();
        let config = "schema: spec-driven\nlifecycle:\n  triggers:\n    - on: change.apply.before\n      action: build\n      mode: suggest\n  actions:\n    build:\n      title: Build\n      instructions: |+\n        echo build\n        # end\n\ncontext: keep\n";
        t.config(config);
        let folder = t.0.join("extracted-keep-lifecycle");
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(config, &raw, &["lifecycle"]);
        assert!(raw.ends_with("        # end\n\n"), "{raw:?}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    }

    // Multiple moved settings preserve keep-chomping trailing newlines too.
    {
        let t = Temp::new();
        let config = "schema: spec-driven\nrules:\n  proposal:\n    - |+\n      line1\n\noperations:\n  apply:\n    guidance:\n      - keep\ncontext: keep\n";
        t.config(config);
        let folder = t.0.join("extracted-keep-multiple");
        extract(&t, &folder);
        assert_moved_preserved(config, &preset(&folder), &["rules", "operations"]);
    }

    // Reverse source order with an EOF no-final-newline block scalar last.
    for (newline_label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        for header in ["|", "|+", ">", ">+"] {
            let t = Temp::new();
            let config = [
                "schema: spec-driven",
                "lifecycle: {actions: {build: {title: Build, instructions: echo build}}}",
                "operations:",
                "  apply:",
                "    guidance:",
                &format!("      - {header}"),
                "        line1",
            ]
            .join(newline);
            t.config(&config);
            let folder = t.0.join(format!(
                "extracted-reversed-{newline_label}-{}",
                header.len()
            ));
            extract(&t, &folder);
            let raw = preset(&folder);
            assert_moved_preserved(&config, &raw, &["lifecycle", "operations"]);
            assert!(raw.contains("\nlifecycle: "), "{header}: {raw}");
            assert!(raw.contains("\noperations:\n"), "{header}: {raw}");
            assert!(!raw.contains("line1lifecycle"), "{header}: {raw}");
            assert!(raw.ends_with("        line1"), "{header}: {raw:?}");
        }
    }
    for (newline_label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        for header in ["|", "|+", ">", ">+"] {
            let t = Temp::new();
            let config = [
                "schema: spec-driven",
                "operations:",
                "  apply:",
                "    guidance:",
                "      - keep",
                "rules:",
                "  proposal:",
                &format!("    - {header}"),
                "      line1",
            ]
            .join(newline);
            t.config(&config);
            let folder = t.0.join(format!(
                "extracted-ops-before-eof-rules-{newline_label}-{}",
                header.len()
            ));
            extract(&t, &folder);
            let raw = preset(&folder);
            assert_moved_preserved(&config, &raw, &["operations", "rules"]);
            assert!(raw.contains("\noperations:\n"), "{header}: {raw}");
            assert!(raw.contains("\nrules:\n"), "{header}: {raw}");
            assert!(!raw.contains("line1operations"), "{header}: {raw}");
            assert!(raw.ends_with("      line1"), "{header}: {raw:?}");
        }
    }
    // Empty inline lifecycle before an EOF operations block scalar (LF/CRLF).
    for (newline_label, newline) in [("lf", "\n"), ("crlf", "\r\n")] {
        let t = Temp::new();
        let config = [
            "schema: spec-driven",
            "lifecycle: {}",
            "operations:",
            "  apply:",
            "    guidance:",
            "      - |",
            "        line1",
        ]
        .join(newline);
        t.config(&config);
        let folder = t.0.join(format!(
            "extracted-empty-lifecycle-before-eof-operations-{newline_label}"
        ));
        extract(&t, &folder);
        let raw = preset(&folder);
        assert_moved_preserved(&config, &raw, &["lifecycle", "operations"]);
        assert!(
            raw.contains("lifecycle: {}\noperations:\n"),
            "{newline_label}: {raw}"
        );
        assert!(!raw.contains("line1lifecycle"), "{raw}");
    }
}

#[test]
fn preset_extract_accepts_block_root_mapping_ending_in_flow_value() {
    let cases = [
        (
            "lf-nonl",
            "schema: spec-driven\nrules: {proposal: [rule]}",
            false,
        ),
        (
            "lf",
            "schema: spec-driven\nrules: {proposal: [rule]}\n",
            false,
        ),
        (
            "crlf",
            "schema: spec-driven\r\nrules: {proposal: [rule]}\r\n",
            false,
        ),
        (
            "bom",
            "\u{feff}schema: spec-driven\nrules: {\n  proposal: [rule]\n}\n",
            true,
        ),
        (
            "multiline-nonl",
            "schema: spec-driven\nrules: {\n  proposal: [rule]\n}",
            false,
        ),
        (
            "trailing-comment",
            "schema: spec-driven\nrules: {\n  proposal: [rule]\n}\n# tail\n",
            false,
        ),
    ];
    fn parsed_top(text: &str, key: &str) -> saphyr::YamlOwned {
        use saphyr::LoadableYamlNode;
        let mut docs = saphyr::YamlOwned::load_from_str(text).expect("valid YAML");
        assert_eq!(docs.len(), 1);
        let document = docs.remove(0);
        let mapping = document.as_mapping().expect("mapping root");
        mapping
            .iter()
            .find_map(|(name, value)| (name.as_str() == Some(key)).then(|| value.clone()))
            .unwrap_or_else(|| panic!("missing top-level key {key}"))
    }
    for (label, config_body, expect_bom) in cases {
        let t = Temp::new();
        t.config(config_body);
        let folder = t.0.join(format!("extracted-root-flow-end-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert_eq!(
            config.starts_with('\u{feff}'),
            expect_bom,
            "{label}: {config:?}"
        );
        assert!(!config.contains("rules:"), "{label}: {config}");
        if label == "trailing-comment" {
            assert!(config.contains("# tail\n"), "{label}: {config}");
        }
        let preset = fs::read_to_string(folder.join("presets/mine.yaml")).unwrap();
        assert!(preset.contains("rules:"), "{label}: {preset}");
        assert!(preset.contains("proposal: [rule]"), "{label}: {preset}");
        assert_eq!(
            parsed_top(&preset, "rules"),
            parsed_top(config_body, "rules"),
            "{label}"
        );
        assert!(
            t.run(&["compat", "openspec", "list", "--json"])
                .status
                .success(),
            "{label}"
        );
    }
}

#[test]
fn preset_extract_warning_uses_canonical_moved_order() {
    let t = Temp::new();
    t.config(
        "schema: spec-driven\nlifecycle: {}\nrules:\n  proposal: [rule]\noperations:\n  apply:\n    guidance:\n      - keep\ncontext: stay\n",
    );
    t.change_with_meta("other", Some("schema: custom\n"));
    let folder = t.0.join("extracted-reversed-warning");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let err = stderr(&out);
    assert!(
        err.contains(
            "Warning: these changes no longer get the project's rules, operations, lifecycle: other"
        ),
        "{err}"
    );
    assert!(folder.join("presets/mine.yaml").is_file());
}

#[test]
fn preset_add_preserves_document_header_comments_above_new_setting() {
    let new_entry = "presets:\n  - path: ../collections/base\n    use: [one]\n";
    let cases = [
        (
            "comment-blank",
            "---\n# c\n\nschema: spec-driven\n",
            format!("---\n# c\n\n{new_entry}\nschema: spec-driven\n"),
        ),
        (
            "comment-noblank",
            "---\n# c\nschema: spec-driven\n",
            format!("---\n{new_entry}\n# c\nschema: spec-driven\n"),
        ),
        (
            "blank-comment",
            "---\n\n# c\nschema: spec-driven\n",
            format!("---\n{new_entry}\n# c\nschema: spec-driven\n"),
        ),
        (
            "two-comments-noblank",
            "---\n# c1\n# c2\nschema: spec-driven\n",
            format!("---\n{new_entry}\n# c1\n# c2\nschema: spec-driven\n"),
        ),
        (
            "top-comment-header-comment-blank",
            "# top\n---\n# c\n\nschema: spec-driven\n",
            format!("# top\n---\n# c\n\n{new_entry}\nschema: spec-driven\n"),
        ),
        (
            "blank-comment-blank",
            "---\n\n# c\n\nschema: spec-driven\n",
            format!("---\n{new_entry}\n# c\n\nschema: spec-driven\n"),
        ),
        (
            "noheader-multiblank",
            "# c\n\n\nschema: spec-driven\n",
            format!("# c\n\n\n{new_entry}\nschema: spec-driven\n"),
        ),
        (
            "noheader-trailing-spaces",
            "# c\n\n   ",
            format!("# c\n\n{new_entry}\n   "),
        ),
        (
            "noheader-comment-spaces-nonl",
            "# c\n   ",
            format!("{new_entry}\n# c\n   "),
        ),
        (
            "tab-header",
            "---\t# doc\nschema: spec-driven\n",
            format!("---\t# doc\n{new_entry}\nschema: spec-driven\n"),
        ),
        (
            "tab-header-crlf",
            "---\t# doc\r\nschema: spec-driven\r\n",
            format!(
                "---\t# doc\r\n{}\r\nschema: spec-driven\r\n",
                new_entry.replace('\n', "\r\n")
            ),
        ),
        (
            "bom-comment-multiblank",
            "\u{feff}# c\n\n\nschema: spec-driven\n",
            format!("\u{feff}# c\n\n\n{new_entry}\nschema: spec-driven\n"),
        ),
    ];
    for (label, source, expected) in cases {
        let t = Temp::new();
        t.config(source);
        let collection = t.collection("base");
        t.preset(&collection, "one", "schema: spec-driven\n");
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "add",
            "one",
            "./collections/base",
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert_eq!(config, expected, "{label}");
    }
}

#[test]
fn preset_extract_preserves_metadata_schema_comments() {
    for (label, newline, metadata_body, expected_comment) in [
        (
            "inline-comment",
            "\n",
            "schema: # note\n  spec-driven\ncreated: 2026-01-01\n".to_owned(),
            "preset: mine # note\n",
        ),
        (
            "inline-comment-crlf",
            "\r\n",
            "schema: # note\r\n  spec-driven\r\ncreated: 2026-01-01\r\n".to_owned(),
            "preset: mine # note\r\n",
        ),
        (
            "between-comment",
            "\n",
            "schema:\n  # about schema\n  spec-driven\ncreated: 2026-01-01\n".to_owned(),
            "  # about schema\npreset: mine\n",
        ),
        (
            "between-comment-crlf",
            "\r\n",
            "schema:\r\n  # about schema\r\n  spec-driven\r\ncreated: 2026-01-01\r\n".to_owned(),
            "  # about schema\r\npreset: mine\r\n",
        ),
    ] {
        let t = Temp::new();
        t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
        t.change_with_meta("demo", Some(&metadata_body));
        let folder = t.0.join(format!("extracted-metadata-comment-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let metadata =
            fs::read_to_string(t.project().join("openspec/changes/demo/.openspec.yaml")).unwrap();
        assert!(metadata.contains(expected_comment), "{label}: {metadata:?}");
        assert!(
            metadata.contains(&format!("created: 2026-01-01{newline}")),
            "{label}: {metadata:?}"
        );
        assert!(
            metadata.contains(&format!("preset: mine{newline}"))
                || metadata.contains(&format!("preset: mine # note{newline}")),
            "{label}: {metadata:?}"
        );
        let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }
    for (label, metadata_body, expected_comments) in [
        (
            "continuation-inline-lf",
            "schema: # note\n  spec-driven # value note\ncreated: 2026-01-01\n",
            vec!["# note", "  # value note\n"],
        ),
        (
            "continuation-inline-crlf",
            "schema:\r\n  # about\r\n  spec-driven # value note\r\ncreated: 2026-01-01\r\n",
            vec!["# about", "  # value note\r\n"],
        ),
        (
            "continuation-inline-eof-lf",
            "schema:\n  spec-driven # value note",
            vec!["  # value note\n", "preset: mine\n"],
        ),
        (
            "continuation-inline-eof-crlf",
            "schema:\r\n  # about\r\n  spec-driven # value note",
            vec!["# about", "  # value note\r\n", "preset: mine\r\n"],
        ),
        (
            "quoted-continuation-eof",
            "schema:\n  \"spec-driven\" # value note",
            vec!["  # value note\n", "preset: mine\n"],
        ),
        (
            "comment-only-eof",
            "schema:\n  spec-driven\n  # trailing",
            vec!["  # trailing", "preset: mine\n"],
        ),
    ] {
        let t = Temp::new();
        t.config("schema: spec-driven\nrules:\n  proposal: [rule]\n");
        t.change_with_meta("demo", Some(metadata_body));
        let folder = t.0.join(format!("extracted-metadata-cont-{label}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            folder.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let metadata =
            fs::read_to_string(t.project().join("openspec/changes/demo/.openspec.yaml")).unwrap();
        for comment in expected_comments {
            assert!(metadata.contains(comment), "{label}: {metadata:?}");
        }
        let out = t.run(&["compat", "openspec", "status", "--change", "demo", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }
}

#[test]
fn preset_add_and_extract_extend_quoted_tagged_and_indentless_use_lists() {
    for (label, entry, expected_use, expected_line) in [
        (
            "quoted-add",
            "  - path: ../collections/base\n    \"use\": [one]\n",
            "    \"use\": [one, two]\n",
            "quoted",
        ),
        (
            "tagged-add",
            "  - path: ../collections/base\n    !!str use: [one]\n",
            "    !!str use: [one, two]\n",
            "tagged",
        ),
        (
            "use-before-path-add",
            "  - use: [one]\n    path: ../collections/base\n",
            "  - use: [one, two]\n",
            "use-before-path",
        ),
        (
            "indentless-block-add",
            "  - path: ../collections/base\n    use:\n    - one\n",
            "    use:\n    - one\n    - two\n",
            "indentless",
        ),
        (
            "use-before-path-block-child-add",
            "  - use:\n      - one\n    path: ../collections/base\n",
            "  - use:\n      - one\n      - two\n    path: ../collections/base\n",
            "use-before-path-block",
        ),
        (
            "use-before-path-indentless-child-add",
            "  - use:\n    - one\n    path: ../collections/base\n",
            "  - use:\n    - one\n    - two\n    path: ../collections/base\n",
            "use-before-path-indentless",
        ),
        (
            "quoted-use-before-path-block-child-add",
            "  - \"use\":\n      - one\n    path: ../collections/base\n",
            "  - \"use\":\n      - one\n      - two\n    path: ../collections/base\n",
            "quoted-use-before-path-block",
        ),
    ] {
        let t = Temp::new();
        let collection = t.collection("base");
        t.preset(&collection, "one", "schema: spec-driven\n");
        t.preset(&collection, "two", "schema: spec-driven\n");
        t.config(&format!("schema: spec-driven\npresets:\n{entry}"));
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "add",
            "two",
            "./collections/base",
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(config.contains(expected_use), "{label}: {config:?}");
        assert_eq!(config.matches("path:").count(), 1, "{label}: {config:?}");
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let _ = expected_line;
    }

    for (label, entry, expected) in [
        (
            "quoted-flow-extract",
            "    \"use\": [one]\n",
            "    \"use\": [one, mine]\n",
        ),
        (
            "use-before-path-block-extract",
            "  - use:\n      - one\n    path: ../collections/base\n",
            "  - use:\n      - one\n      - mine\n    path: ../collections/base\n",
        ),
        (
            "use-before-path-indentless-extract",
            "  - use:\n    - one\n    path: ../collections/base\n",
            "  - use:\n    - one\n    - mine\n    path: ../collections/base\n",
        ),
    ] {
        let t = Temp::new();
        let collection = t.collection("base");
        t.preset(&collection, "one", "schema: spec-driven\n");
        let config_body = if entry.starts_with("    ") {
            format!("schema: spec-driven\npresets:\n  - path: ../collections/base\n{entry}")
        } else {
            format!("schema: spec-driven\npresets:\n{entry}")
        };
        t.config(&config_body);
        let out = t.run(&[
            "compat",
            "openspec",
            "preset",
            "extract",
            "mine",
            collection.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
        let config = fs::read_to_string(t.project().join("openspec/config.yaml")).unwrap();
        assert!(config.contains(expected), "{label}: {config:?}");
        assert_eq!(config.matches("path:").count(), 1, "{label}: {config:?}");
        assert!(collection.join("presets/mine.yaml").is_file());
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }
}

#[test]
fn preset_extract_preserves_copied_schema_directory_modes() {
    use std::os::unix::fs::PermissionsExt;
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    let schema_dir = t.project().join("openspec/schemas/custom");
    let templates = schema_dir.join("templates");
    fs::set_permissions(&schema_dir, fs::Permissions::from_mode(0o750)).unwrap();
    fs::set_permissions(&templates, fs::Permissions::from_mode(0o700)).unwrap();
    fs::set_permissions(
        templates.join("proposal.md"),
        fs::Permissions::from_mode(0o640),
    )
    .unwrap();
    t.config("schema: custom\nrules:\n  proposal: [rule]\n");
    let folder = t.0.join("extracted-dir-modes");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert!(out.status.success(), "{} {}", text(&out), stderr(&out));
    let copied_schema = folder.join("schemas/custom");
    let copied_templates = copied_schema.join("templates");
    assert_eq!(
        fs::metadata(&copied_schema).unwrap().permissions().mode() & 0o777,
        0o750
    );
    assert_eq!(
        fs::metadata(&copied_templates)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(copied_templates.join("proposal.md"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
}

#[test]
fn presets_explicit_null_requires_top_level_value() {
    let valid = [(
        "bom-later-line",
        "\u{feff}schema: spec-driven\npresets: !!null\n",
    )];
    for (label, config_body) in valid {
        let t = Temp::new();
        t.config(config_body);
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert!(
            out.status.success(),
            "{label}: {} {}",
            text(&out),
            stderr(&out)
        );
    }

    let invalid = [
        (
            "block-decoy",
            "schema: spec-driven\ncontext: |\n  presets: !!null\npresets: !!int foo\n",
        ),
        (
            "nested-decoy",
            "schema: spec-driven\nnote:\n  presets: !!null\npresets: !!bool nope\n",
        ),
        (
            "bom-block-decoy",
            "\u{feff}schema: spec-driven\ncontext: |\n  presets: !!null\npresets: !!float nope\n",
        ),
        ("plain-bad-tag", "schema: spec-driven\npresets: !!int foo\n"),
        (
            "bom-upper-crlf",
            "\u{feff}presets: !!NULL # note\r\nschema: spec-driven\r\n",
        ),
        (
            "upper-uri-tag",
            "\u{feff}schema: spec-driven\npresets: !<TAG:yaml.org,2002:null>\n",
        ),
    ];
    for (label, config_body) in invalid {
        let t = Temp::new();
        t.config(config_body);
        let out = t.run(&["compat", "openspec", "list", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{label}: {}", text(&out));
        let value = json(&out);
        assert_eq!(
            value["status"][0]["code"], "preset_link_invalid",
            "{label}: {value}"
        );
        assert_eq!(
            value["status"][0]["target"], "config.presets",
            "{label}: {value}"
        );
        let out = t.run(&["compat", "openspec", "new", "change", "demo", "--json"]);
        assert_eq!(out.status.code(), Some(1), "{label}: {}", text(&out));
        assert!(
            !t.project().join("openspec/changes/demo").exists(),
            "{label}"
        );
    }
}

#[test]
fn preset_extract_cleans_readonly_schema_copies_on_failure() {
    use std::os::unix::fs::PermissionsExt;
    // Preset write failure with a read-only copied schema root.
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    fs::set_permissions(
        t.project().join("openspec/schemas/custom/templates"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::set_permissions(
        t.project().join("openspec/schemas/custom"),
        fs::Permissions::from_mode(0o555),
    )
    .unwrap();
    t.config("schema: custom\nrules:\n  proposal: [rule]\n");
    let before = tree_bytes(&t.project());
    let folder = t.0.join("readonly-write-failure");
    fs::create_dir_all(folder.join("presets")).unwrap();
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o555)).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Nothing was changed."), "{err}");
    assert!(!err.contains("preset_extract_incomplete"), "{err}");
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!folder.join("schemas/custom").exists());
    assert!(
        fs::read_dir(folder.join("presets"))
            .unwrap()
            .next()
            .is_none()
    );
    assert_eq!(before, tree_bytes(&t.project()));

    // Nested read-only directory with preset write failure.
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    fs::set_permissions(
        t.project().join("openspec/schemas/custom"),
        fs::Permissions::from_mode(0o750),
    )
    .unwrap();
    fs::set_permissions(
        t.project().join("openspec/schemas/custom/templates"),
        fs::Permissions::from_mode(0o555),
    )
    .unwrap();
    t.config("schema: custom\nrules:\n  proposal: [rule]\n");
    let folder = t.0.join("readonly-nested-write-failure");
    fs::create_dir_all(folder.join("presets")).unwrap();
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o555)).unwrap();
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Nothing was changed."), "{err}");
    assert!(!err.contains("preset_extract_incomplete"), "{err}");
    fs::set_permissions(folder.join("presets"), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!folder.join("schemas/custom").exists());

    // Final project-schema removal failure with read-only source restores everything.
    let t = Temp::new();
    make_project_schema(&t.project(), "custom", false);
    fs::set_permissions(
        t.project().join("openspec/schemas/custom/templates"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::set_permissions(
        t.project().join("openspec/schemas/custom"),
        fs::Permissions::from_mode(0o555),
    )
    .unwrap();
    t.config("schema: custom\ncontext: keep\n");
    let before = tree_bytes(&t.project());
    let folder = t.0.join("readonly-remove-failure");
    let out = t.run(&[
        "compat",
        "openspec",
        "preset",
        "extract",
        "mine",
        folder.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("Nothing was changed."), "{err}");
    assert!(!err.contains("preset_extract_incomplete"), "{err}");
    assert!(!folder.exists());
    assert_eq!(before, tree_bytes(&t.project()));
}

#[test]
fn file_origin_store_hint_matches_registered_store() {
    let t = Temp::new();
    let store = make_checkout(&t, "stores/team", "team");
    t.registry_one("team", &store);
    let repo = t.project();
    for args in [
        vec!["init", "-q"],
        vec!["remote", "add", "origin", "file:///srv/git/team.git"],
    ] {
        let out = Command::new("git")
            .current_dir(&repo)
            .args(&args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {:?}: {}{}",
            args,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let out = t.run(&["compat", "openspec", "list", "--json"]);
    assert_eq!(out.status.code(), Some(1));
    let value = json(&out);
    assert_eq!(value["status"][0]["code"], "no_root_with_registered_stores");
    let message = value["status"][0]["message"].as_str().unwrap();
    assert!(
        message.contains("This repo's origin name matches the registered store \"team\""),
        "{value}"
    );
    let fix = value["status"][0]["fix"].as_str().unwrap();
    assert!(fix.contains("--store team"), "{value}");
}
