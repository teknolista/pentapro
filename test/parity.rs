//! Parity ledger inventory and probe check.
//!
//! Pre-acceptance the consolidated 2.3.0 base ledger is combined with the
//! I14 change-scoped overlay (2.4.1). After acceptance the merged base is
//! 2.4.1 and the overlay is gone. The default run validates both snapshots,
//! the matrix and requirement cross-references, the probe manifest and every
//! recorded probe. It also reports registry surfaces not covered by the
//! ledger. G-PARITY (`PENTAPRO_PARITY_STRICT=1`) requires the only uncovered
//! registry surfaces to be the explicit 79-surface pre-I13 baseline.

use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

const REGISTRY_REL: &str = "src/compat/completion/assets/command-registry.json";
const SNAPSHOT_REL: &str = "pentapro/proof/parity-registry-2.2.0.json";
const SNAPSHOT_230_REL: &str = "pentapro/proof/parity-registry-2.3.0.json";
const CONSOLIDATED_LEDGER_REL: &str = "pentapro/proof/parity-ledger.json";
const OVERLAY_LEDGER_REL: &str = "pentapro/changes/openspec-presets-store/parity-ledger-i14.json";
const OVERLAY_I15_REL: &str = "pentapro/changes/openspec-replacement/parity-ledger-i15.json";
const OVERLAY_I16_REL: &str = "pentapro/changes/openspec-repo-presets/parity-ledger-i16.json";
const OVERLAY_I17_REL: &str = "pentapro/changes/openspec-global-skills/parity-ledger-i17.json";
const OVERLAY_I18_REL: &str = "pentapro/changes/openspec-network-telemetry/parity-ledger-i18.json";
const OVERLAY_I19_REL: &str = "pentapro/changes/openspec-config-editor/parity-ledger-i19.json";
const PROBES_REL: &str = "pentapro/proof/parity-probes.json";
const I9_DIR_REL: &str = "pentapro/changes/archive/2026-12-10_engine-full-parity";
const I13_NAME: &str = "openspec-parity-refresh";
const I14_NAME: &str = "openspec-presets-store";
const I15_NAME: &str = "openspec-replacement";
const I16_NAME: &str = "openspec-repo-presets";
const I17_NAME: &str = "openspec-global-skills";
const I18_NAME: &str = "openspec-network-telemetry";
const I18_ACTIVE_REL: &str = "pentapro/changes/openspec-network-telemetry";
const I19_NAME: &str = "openspec-config-editor";
const I19_ACTIVE_REL: &str = "pentapro/changes/openspec-config-editor";

const SNAPSHOT_SHA: &str = "c58d3c5e64085879cb62bee85f4338882fd90892a8c8e075f255cad5cc691810";
const SNAPSHOT_230_SHA: &str = "ae3d32b8cb4b37ecd0f6e5fafcda7ca3b23f0649784a0594c1b7442836899ec2";
#[allow(dead_code)]
const OLD_COMMIT: &str = "f1cd852f4edce22b8df9548a4df889172ca8ff25";
const BASE_230_COMMIT: &str = "1cd87c4e811dbfe6f3bd380fe111aafa2fee017e";
const NEW_COMMIT: &str = "288182470c89874d098609396b98ce129ff4d4ab";
const BASELINE_COUNT: usize = 79;
const BASELINE_SHA: &str = "4c5525acbcb39dd0f01e85368a34f81b9ceb35a26450e39a4bd2a66bde3803a4";

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Ledger {
    schema_version: u32,
    upstream: Upstream,
    rows: Vec<Row>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Upstream {
    name: String,
    version: String,
    commit: String,
    registry_sha256: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    surface_key: String,
    kind: String,
    matrix: String,
    disposition: String,
    requirement: String,
    source: String,
    evidence: String,
    probe: Option<Probe>,
    human_review: Option<HumanReview>,
    owner: String,
    decision: Option<String>,
    #[serde(default)]
    supersedes: Option<String>,
}

#[derive(Debug, Deserialize, PartialEq, Eq, Clone)]
#[serde(deny_unknown_fields)]
struct Probe {
    fixture: String,
    argv: Vec<String>,
    expect: Expect,
}

#[derive(Debug, Deserialize, PartialEq, Eq, Clone)]
#[serde(deny_unknown_fields)]
struct Expect {
    exit: Option<i32>,
    stdout_contains: Option<String>,
    stderr_contains: Option<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct HumanReview {
    reviewer: String,
    reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    probes: Vec<ManifestProbe>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestProbe {
    id: String,
    fixture: String,
    argv: Vec<String>,
    expect: Expect,
}

#[derive(Debug, Deserialize)]
struct Baseline {
    schema_version: u32,
    surfaces: Vec<BaselineSurface>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineSurface {
    surface_key: String,
    kind: String,
    reason: String,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| {
        panic!("cannot read {}: {error}", path.display());
    })
}

fn strict() -> bool {
    std::env::var("PENTAPRO_PARITY_STRICT").is_ok_and(|value| value == "1")
}

fn matrix_ids(text: &str, family: &str) -> BTreeSet<String> {
    let pattern =
        Regex::new(r"(?m)^\|\s*((?:I9|I13|I14|I15|I16|I17|I18|I19)-[A-Z]+-\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .filter(|id| id.starts_with(&format!("{family}-")))
        .filter(|id| {
            !id.starts_with(&format!("{family}-D-")) && !id.starts_with(&format!("{family}-DEF-"))
        })
        .collect()
}

fn i9_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^###\s+(I9-R\d+)\b").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i13_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I13-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i14_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I14-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i15_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I15-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i16_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I16-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i17_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I17-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i18_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I18-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn i19_requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I19-R\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn registry_keys(text: &str) -> BTreeMap<String, String> {
    let value: serde_json::Value = serde_json::from_str(text).expect("registry is valid JSON");
    let mut keys = BTreeMap::new();
    for command in value.as_array().expect("registry is an array") {
        walk_registry(command, "", &mut keys);
    }
    keys
}

fn walk_registry(command: &serde_json::Value, prefix: &str, keys: &mut BTreeMap<String, String>) {
    let name = command["name"].as_str().expect("command name");
    let full = if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix} {name}")
    };
    keys.insert(
        full.clone(),
        if prefix.is_empty() {
            "command".to_owned()
        } else {
            "subcommand".to_owned()
        },
    );
    if let Some(flags) = command["flags"].as_array() {
        for flag in flags {
            let flag = flag["name"].as_str().expect("flag name");
            keys.insert(format!("{full} --{flag}"), "flag".to_owned());
        }
    }
    if let Some(subcommands) = command["subcommands"].as_array() {
        for subcommand in subcommands {
            walk_registry(subcommand, &full, keys);
        }
    }
}

fn family_prefix(value: &str) -> Option<&'static str> {
    if value.starts_with("I9-") {
        Some("I9")
    } else if value.starts_with("I13-") {
        Some("I13")
    } else if value.starts_with("I14-") {
        Some("I14")
    } else if value.starts_with("I15-") {
        Some("I15")
    } else if value.starts_with("I16-") {
        Some("I16")
    } else if value.starts_with("I17-") {
        Some("I17")
    } else if value.starts_with("I18-") {
        Some("I18")
    } else if value.starts_with("I19-") {
        Some("I19")
    } else {
        None
    }
}

fn family_rank(family: &str) -> u8 {
    match family {
        "I9" => 0,
        "I13" => 1,
        "I14" => 2,
        "I15" => 3,
        "I16" => 4,
        "I17" => 5,
        "I18" => 6,
        "I19" => 7,
        other => panic!("unknown family {other}"),
    }
}

fn row_family(row: &Row) -> Result<&'static str, String> {
    let matrix = family_prefix(&row.matrix)
        .ok_or_else(|| format!("row {} has a non-family matrix {}", row.id, row.matrix))?;
    let requirement = family_prefix(&row.requirement).ok_or_else(|| {
        format!(
            "row {} has a non-family requirement {}",
            row.id, row.requirement
        )
    })?;
    if matrix != requirement {
        return Err(format!(
            "row {} mixes matrix family {matrix} with requirement family {requirement}",
            row.id
        ));
    }
    if row.owner != matrix {
        return Err(format!(
            "row {} owner {} disagrees with matrix/requirement family {matrix}",
            row.id, row.owner
        ));
    }
    if let Some(id_family) = family_prefix(&row.id)
        && id_family != matrix
    {
        return Err(format!(
            "row {} id family {id_family} disagrees with matrix/requirement family {matrix}",
            row.id
        ));
    }
    Ok(matrix)
}

fn validate_surface_key(key: &str, kind: &str) {
    let command = r"[a-z][a-z0-9-]*(?: [a-z0-9][a-z0-9-]*)*";
    let pattern = match kind {
        "command" | "subcommand" => format!("^{command}$"),
        "flag" => format!("^{command} --[a-z][a-z0-9-]*$"),
        "alias" => format!("^{command}#alias:[a-z0-9-]+$"),
        "default" => format!("^{command}#default\\.[a-z0-9-]+$"),
        "env" => format!("^{command}#env:[A-Z][A-Z0-9_]*$"),
        "json" => format!("^{command}#json$"),
        "exit" => format!("^{command}#exit$"),
        "effect" => format!("^{command}#effect:[a-z0-9.-]+$"),
        other => panic!("unknown row kind {other:?} for {key}"),
    };
    assert!(
        Regex::new(&pattern).unwrap().is_match(key),
        "surface_key {key:?} does not match the canonical {kind} grammar"
    );
}

fn contract_dir(root: &Path, name: &str) -> PathBuf {
    let active = root.join("pentapro/changes").join(name);
    let mut matches = Vec::new();
    if active.join("product.md").is_file() && active.join("oracle-matrix.md").is_file() {
        matches.push(active);
    }
    let archive = root.join("pentapro/changes/archive");
    if let Ok(reader) = fs::read_dir(&archive) {
        for entry in reader.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let path = entry.path();
            let name_matches = entry
                .file_name()
                .to_string_lossy()
                .ends_with(&format!("_{name}"));
            if name_matches
                && path.join("product.md").is_file()
                && path.join("oracle-matrix.md").is_file()
            {
                matches.push(path);
            }
        }
    }
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one active or archived contract for {name}, found {matches:?}"
    );
    matches.remove(0)
}

fn normalize_relative_locator(token: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in token.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

fn is_i18_active_locator(normalized: &str) -> bool {
    normalized == I18_ACTIVE_REL || normalized.starts_with(&format!("{I18_ACTIVE_REL}/"))
}

fn contains_i18_stable_locator(root: &Path, text: &str) -> bool {
    let mut stable = false;
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|ch: char| {
            matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';' | '.' | ':')
        });
        let normalized = normalize_relative_locator(token);
        if normalized.as_deref().is_some_and(is_i18_active_locator) {
            return false;
        }
        if token.contains("://")
            || token.contains('*')
            || token.contains('<')
            || token.contains('>')
            || token.contains('{')
            || token.contains('}')
            || !token.contains('/')
            || token.starts_with('/')
        {
            continue;
        }
        let Some(normalized) = normalized else {
            continue;
        };
        if is_i18_active_locator(&normalized) {
            continue;
        }
        if root.join(&normalized).exists() {
            stable = true;
        }
    }
    stable
}

fn is_i19_active_locator(normalized: &str) -> bool {
    normalized == I19_ACTIVE_REL || normalized.starts_with(&format!("{I19_ACTIVE_REL}/"))
}

fn contains_i19_stable_locator(root: &Path, text: &str) -> bool {
    let mut stable = false;
    for raw in text.split_whitespace() {
        let token = raw.trim_matches(|ch: char| {
            matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';' | '.' | ':')
        });
        let normalized = normalize_relative_locator(token);
        if normalized.as_deref().is_some_and(is_i19_active_locator) {
            return false;
        }
        if token.contains("://")
            || token.contains('*')
            || token.contains('<')
            || token.contains('>')
            || token.contains('{')
            || token.contains('}')
            || !token.contains('/')
            || token.starts_with('/')
        {
            continue;
        }
        let Some(normalized) = normalized else {
            continue;
        };
        if is_i19_active_locator(&normalized) {
            continue;
        }
        if root.join(&normalized).exists() {
            stable = true;
        }
    }
    stable
}

fn validate_review_locator(root: &Path, row: &Row, review: &HumanReview) {
    assert!(
        !review.reviewer.trim().is_empty(),
        "row {} reviewer",
        row.id
    );
    assert!(!review.reason.trim().is_empty(), "row {} reason", row.id);
    if row.owner != "I9" {
        let located = review.reason.split_whitespace().any(|token| {
            let token = token.trim_matches(|ch: char| {
                matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';' | '.' | ':')
            });
            !token.contains("://")
                && token.contains('/')
                && !token.starts_with('/')
                && root.join(token).exists()
        });
        assert!(
            located,
            "row {} human_review reason must name an existing repository-relative path: {:?}",
            row.id, review.reason
        );
    }
}

struct Temp {
    dir: PathBuf,
}

impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pentapro-parity-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(dir.join("home")).expect("temp home");
        Self { dir }
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn run_probe(id: &str, probe: &Probe) {
    assert_eq!(
        probe.fixture, "empty",
        "probe {id}: only the empty fixture is defined"
    );
    let temp = Temp::new();
    let output = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&temp.dir)
        .env("HOME", temp.dir.join("home"))
        .env("OPENSPEC_TELEMETRY", "0")
        .env("OPENSPEC_NO_UPDATE_CHECK", "1")
        .env("OPENSPEC_NO_COMPLETIONS", "1")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_DATA_HOME")
        .args(&probe.argv)
        .output()
        .unwrap_or_else(|error| panic!("probe {id}: cannot launch binary: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if let Some(exit) = probe.expect.exit {
        assert_eq!(
            output.status.code(),
            Some(exit),
            "probe {id}: exit status mismatch; stdout={stdout:?} stderr={stderr:?}"
        );
    }
    if let Some(expected) = &probe.expect.stdout_contains {
        assert!(
            stdout.contains(expected),
            "probe {id}: stdout does not contain {expected:?}; got {stdout:?}"
        );
    }
    if let Some(expected) = &probe.expect.stderr_contains {
        assert!(
            stderr.contains(expected),
            "probe {id}: stderr does not contain {expected:?}; got {stderr:?}"
        );
    }
}

fn baseline_hash(baseline: &Baseline) -> String {
    let mut lines: Vec<String> = baseline
        .surfaces
        .iter()
        .map(|surface| format!("{}\t{}\n", surface.surface_key, surface.kind))
        .collect();
    lines.sort();
    format!("{:x}", Sha256::digest(lines.join("").as_bytes()))
}

const LIFECYCLE_SURFACES: [&str; 5] = [
    "lifecycle",
    "lifecycle actions",
    "lifecycle actions --at",
    "lifecycle actions --json",
    "lifecycle actions --store",
];

fn lifecycle_disposition_problem(rows: &[Row]) -> Result<(), String> {
    for key in LIFECYCLE_SURFACES {
        let row = rows
            .iter()
            .find(|row| row.surface_key == key)
            .ok_or_else(|| format!("lifecycle surface {key} is not ledger-covered"))?;
        if row.disposition != "implemented-pass" {
            return Err(format!(
                "lifecycle surface {key} has disposition {} (must be implemented-pass)",
                row.disposition
            ));
        }
    }
    Ok(())
}

fn missing_surfaces(
    covered: &BTreeSet<String>,
    registry: &BTreeMap<String, String>,
) -> BTreeSet<String> {
    registry
        .keys()
        .filter(|key| !covered.contains(*key))
        .cloned()
        .collect()
}

fn validate_i15_overlay(base: &Ledger, overlay: &Ledger) -> Result<(), String> {
    if base.upstream.version != "2.4.1" || overlay.upstream.version != "2.4.1" {
        return Err(format!(
            "I15 overlay requires same-version 2.4.1 base and overlay, got {} and {}",
            base.upstream.version, overlay.upstream.version
        ));
    }
    if overlay.upstream.commit != NEW_COMMIT || overlay.upstream.name != "openspec" {
        return Err("I15 overlay upstream identity mismatch".to_owned());
    }
    if overlay.upstream.registry_sha256 != base.upstream.registry_sha256 {
        return Err("I15 overlay registry hash disagrees with the base ledger".to_owned());
    }
    let mut ids: BTreeSet<String> = base.rows.iter().map(|row| row.id.clone()).collect();
    let mut keys: BTreeSet<String> = base
        .rows
        .iter()
        .map(|row| row.surface_key.clone())
        .collect();
    for row in &overlay.rows {
        if row.owner != "I15" {
            return Err(format!("overlay row {} is not owned by I15", row.id));
        }
        if !ids.insert(row.id.clone()) {
            return Err(format!("duplicate overlay row id {}", row.id));
        }
        if !keys.insert(row.surface_key.clone()) {
            return Err(format!("duplicate overlay surface_key {}", row.surface_key));
        }
        if row_family(row)? != "I15" {
            return Err(format!("overlay row {} is not in I15 family", row.id));
        }
    }
    Ok(())
}

fn matrix_requirements(text: &str, family: &str) -> Result<BTreeMap<String, String>, String> {
    let pattern = Regex::new(r"^\|\s*([A-Z0-9]+-[A-Z]+-\d+)\s*\|\s*([A-Z0-9]+-R\d+)\s*\|").unwrap();
    let prefix = format!("{family}-");
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let Some(captures) = pattern.captures(line) else {
            continue;
        };
        let id = captures[1].to_owned();
        if !id.starts_with(&prefix) {
            continue;
        }
        let requirement = captures[2].to_owned();
        if map.insert(id.clone(), requirement).is_some() {
            return Err(format!("duplicate matrix row {id}"));
        }
    }
    Ok(map)
}

fn expected_i16_surface(matrix: &str) -> Option<&'static str> {
    match matrix {
        "I16-PRESET-01" => Some("repo-download-cache"),
        "I16-PRESET-02" => Some("repo-git-profile"),
        "I16-PRESET-03" => Some("repo-error-classification"),
        "I16-PRESET-04" => Some("repo-add-links"),
        "I16-PRESET-05" => Some("repo-add-edit"),
        "I16-PRESET-06" => Some("repo-update-select"),
        "I16-PRESET-07" => Some("repo-update-guard"),
        "I16-PRESET-08" => Some("repo-update-diff"),
        "I16-PRESET-09" => Some("repo-prepare-extract"),
        "I16-PRESET-10" => Some("repo-parity-boundaries"),
        _ => None,
    }
}

fn expected_i17_surface(matrix: &str) -> Option<&'static str> {
    match matrix {
        "I17-SKILLS-01" => Some("global-skills-paths"),
        "I17-SKILLS-02" => Some("global-skills-install"),
        "I17-SKILLS-03" => Some("global-skills-removal"),
        "I17-INIT-01" => Some("global-skills-scope"),
        "I17-INIT-02" => Some("global-skills-init-move"),
        "I17-UPD-01" => Some("global-skills-update-branch"),
        "I17-UPD-02" => Some("global-skills-update-prompts"),
        "I17-UPD-03" => Some("global-skills-update-plan"),
        "I17-PROMPT-01" => Some("global-codex-prompts"),
        "I17-PROMPT-02" => Some("global-legacy-upgrade"),
        "I17-DOC-01" => Some("global-skills-boundaries"),
        _ => None,
    }
}

fn expected_i18_surface(matrix: &str) -> Option<&'static str> {
    match matrix {
        "I18-TELEMETRY-01" => Some("telemetry-config-tracking"),
        "I18-TELEMETRY-02" => Some("telemetry-action-hooks"),
        "I18-TIP-01" => Some("completion-tip"),
        "I18-CONFIG-01" => Some("telemetry-config-command"),
        "I18-VERSION-01" => Some("version-check-feed"),
        "I18-VERSION-02" => Some("version-check-report"),
        "I18-UPDATE-01" => Some("update-live-note"),
        "I18-INSTALL-01" => Some("standalone-install"),
        "I18-INSTALL-02" => Some("standalone-install-outcome"),
        "I18-FEEDBACK-01" => Some("feedback-format"),
        "I18-FEEDBACK-02" => Some("feedback-gh-flow"),
        "I18-BOUND-01" => Some("network-boundaries"),
        _ => None,
    }
}

fn contains_stable_locator(root: &Path, text: &str) -> bool {
    text.split_whitespace().any(|raw| {
        let token = raw.trim_matches(|ch: char| {
            matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';' | '.' | ':')
        });
        !token.contains("://")
            && !token.contains('*')
            && !token.contains('<')
            && !token.contains('>')
            && !token.contains('{')
            && !token.contains('}')
            && token.contains('/')
            && !token.starts_with('/')
            && !token.starts_with("pentapro/changes/openspec-global-skills/")
            && root.join(token).exists()
    })
}

fn expected_i17_disposition(matrix: &str) -> Option<(&'static str, Option<&'static str>)> {
    match matrix {
        "I17-SKILLS-01" | "I17-SKILLS-02" | "I17-SKILLS-03" | "I17-UPD-02" | "I17-PROMPT-02" => {
            Some(("implemented-divergence", Some("I17-D-02")))
        }
        "I17-UPD-01" => Some(("implemented-divergence", Some("I17-D-03"))),
        "I17-INIT-02" => Some(("implemented-divergence", Some("I17-D-05"))),
        "I17-INIT-01" | "I17-UPD-03" | "I17-PROMPT-01" | "I17-DOC-01" => {
            Some(("implemented-pass", None))
        }
        _ => None,
    }
}

fn expected_i18_disposition(matrix: &str) -> Option<(&'static str, Option<&'static str>)> {
    match matrix {
        "I18-TELEMETRY-01" | "I18-CONFIG-01" => Some(("implemented-divergence", Some("I18-D-05"))),
        "I18-TELEMETRY-02" => Some(("implemented-divergence", Some("I18-D-02"))),
        "I18-TIP-01" => Some(("implemented-divergence", Some("I18-D-06"))),
        "I18-VERSION-01" | "I18-VERSION-02" | "I18-UPDATE-01" => {
            Some(("implemented-divergence", Some("I18-D-03")))
        }
        "I18-INSTALL-01" | "I18-INSTALL-02" => Some(("implemented-divergence", Some("I18-D-04"))),
        "I18-FEEDBACK-01" => Some(("implemented-divergence", Some("I18-D-07"))),
        "I18-FEEDBACK-02" | "I18-BOUND-01" => Some(("implemented-pass", None)),
        _ => None,
    }
}

fn validate_i18_overlay(base: &Ledger, overlay: &Ledger) -> Result<(), String> {
    if base.schema_version != 1 || overlay.schema_version != 1 {
        return Err(format!(
            "I18 overlay requires schema_version 1, got {} and {}",
            base.schema_version, overlay.schema_version
        ));
    }
    if base.upstream.version != "2.4.1" || overlay.upstream.version != "2.4.1" {
        return Err(format!(
            "I18 overlay requires same-version 2.4.1 base and overlay, got {} and {}",
            base.upstream.version, overlay.upstream.version
        ));
    }
    if base.upstream.commit != NEW_COMMIT || base.upstream.name != "openspec" {
        return Err("I18 base upstream identity mismatch".to_owned());
    }
    if overlay.upstream.commit != NEW_COMMIT || overlay.upstream.name != "openspec" {
        return Err("I18 overlay upstream identity mismatch".to_owned());
    }
    if overlay.upstream.registry_sha256 != base.upstream.registry_sha256 {
        return Err("I18 overlay registry hash disagrees with the base ledger".to_owned());
    }
    if base.rows.len() != 470 {
        return Err(format!(
            "I18 overlay requires the 470-row merged base, got {}",
            base.rows.len()
        ));
    }
    if overlay.rows.len() != 12 {
        return Err(format!(
            "I18 overlay must contain 12 matrix rows, got {}",
            overlay.rows.len()
        ));
    }
    let root = root();
    let contract = contract_dir(&root, I18_NAME);
    let matrix_text = fs::read_to_string(contract.join("oracle-matrix.md"))
        .map_err(|error| format!("cannot read I18 matrix: {error}"))?;
    let matrix_requirements = matrix_requirements(&matrix_text, "I18")?;
    if matrix_requirements.len() != 12 {
        return Err(format!(
            "I18 oracle matrix must contain 12 requirement rows, got {}",
            matrix_requirements.len()
        ));
    }
    let product_text = fs::read_to_string(contract.join("product.md"))
        .map_err(|error| format!("cannot read I18 product requirements: {error}"))?;
    let product_requirements = i18_requirement_ids(&product_text);
    if product_requirements.len() != 7 {
        return Err(format!(
            "I18 product must declare 7 requirements, got {}",
            product_requirements.len()
        ));
    }
    let mut ids: BTreeSet<String> = base.rows.iter().map(|row| row.id.clone()).collect();
    let mut keys: BTreeSet<String> = base
        .rows
        .iter()
        .map(|row| row.surface_key.clone())
        .collect();
    let mut seen_matrix = BTreeSet::new();
    let mut covered_requirements = BTreeSet::new();
    let allowed_supersedes = [
        "PAR-VERSION-03",
        "PAR-INSTALL-01",
        "PAR-META-03",
        "PAR-FEEDBACK-01",
        "PAR-FEEDBACK-02",
    ];
    let mut superseded_targets: BTreeSet<String> = BTreeSet::new();
    let mut supersede_count = 0usize;
    for row in &overlay.rows {
        if row.owner != "I18" {
            return Err(format!("overlay row {} is not owned by I18", row.id));
        }
        if !ids.insert(row.id.clone()) {
            return Err(format!("duplicate overlay row id {}", row.id));
        }
        if !keys.insert(row.surface_key.clone()) {
            return Err(format!("duplicate overlay surface_key {}", row.surface_key));
        }
        if row_family(row)? != "I18" {
            return Err(format!("overlay row {} is not in I18 family", row.id));
        }
        if row.kind != "effect" {
            return Err(format!("overlay row {} must have kind effect", row.id));
        }
        if row.probe.is_some() {
            return Err(format!("overlay row {} must not carry a probe", row.id));
        }
        let Some(expected_surface) = expected_i18_surface(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unmapped I18 matrix {}",
                row.id, row.matrix
            ));
        };
        let expected_key = format!("network-telemetry#effect:{expected_surface}");
        if row.surface_key != expected_key {
            return Err(format!(
                "overlay row {} surface_key {} does not match expected {} for {}",
                row.id, row.surface_key, expected_key, row.matrix
            ));
        }
        let Some(expected_requirement) = matrix_requirements.get(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unknown I18 matrix {}",
                row.id, row.matrix
            ));
        };
        if &row.requirement != expected_requirement {
            return Err(format!(
                "overlay row {} requirement {} does not match matrix {} requirement {}",
                row.id, row.requirement, row.matrix, expected_requirement
            ));
        }
        if !seen_matrix.insert(row.matrix.clone()) {
            return Err(format!(
                "overlay row {} duplicates matrix mapping {}",
                row.id, row.matrix
            ));
        }
        covered_requirements.insert(row.requirement.clone());
        let Some((expected_disposition, expected_decision)) = expected_i18_disposition(&row.matrix)
        else {
            return Err(format!("overlay row {} has no disposition rule", row.id));
        };
        if row.disposition != expected_disposition {
            return Err(format!(
                "overlay row {} disposition {} does not match expected {}",
                row.id, row.disposition, expected_disposition
            ));
        }
        if row.decision.as_deref() != expected_decision {
            return Err(format!(
                "overlay row {} decision {:?} does not match expected {:?}",
                row.id, row.decision, expected_decision
            ));
        }
        if !contains_i18_stable_locator(&root, &row.evidence) {
            return Err(format!(
                "overlay row {} evidence must name an existing archive-stable repository path: {:?}",
                row.id, row.evidence
            ));
        }
        let review = row
            .human_review
            .as_ref()
            .ok_or_else(|| format!("overlay row {} needs human_review", row.id))?;
        if review.reviewer.trim().is_empty() {
            return Err(format!("overlay row {} reviewer is empty", row.id));
        }
        if !contains_i18_stable_locator(&root, &review.reason) {
            return Err(format!(
                "overlay row {} human_review reason must name an existing archive-stable repository path: {:?}",
                row.id, review.reason
            ));
        }
        if let Some(target) = &row.supersedes {
            if !allowed_supersedes.contains(&target.as_str()) {
                return Err(format!(
                    "I18 overlay row {} may not supersede {target}",
                    row.id
                ));
            }
            if !superseded_targets.insert(target.clone()) {
                return Err(format!("I18 overlay supersedes {target} more than once"));
            }
            supersede_count += 1;
        }
    }
    let matrix_keys: BTreeSet<String> = matrix_requirements.keys().cloned().collect();
    if seen_matrix != matrix_keys {
        return Err(format!(
            "I18 overlay matrix rows must cover exactly {:?}, got {:?}",
            matrix_keys, seen_matrix
        ));
    }
    if covered_requirements != product_requirements {
        return Err(format!(
            "I18 overlay requirements must cover exactly {:?}, got {:?}",
            product_requirements, covered_requirements
        ));
    }
    if supersede_count != 5 || superseded_targets.len() != 5 {
        return Err(format!(
            "I18 overlay must supersede PAR-VERSION-03, PAR-INSTALL-01, PAR-META-03, PAR-FEEDBACK-01 and PAR-FEEDBACK-02 once each, got {}",
            supersede_count
        ));
    }
    Ok(())
}

fn expected_i19_surface(matrix: &str) -> Option<&'static str> {
    match matrix {
        "I19-CMD-01" => Some("config-edit-command"),
        "I19-SPLIT-01" => Some("editor-command-split"),
        "I19-LAUNCH-01" => Some("editor-launch"),
        "I19-INIT-01" => Some("config-edit-initialization"),
        "I19-VALIDATE-01" => Some("config-edit-validation"),
        "I19-BOUND-01" => Some("config-edit-boundaries"),
        "I19-DOC-01" => Some("config-edit-parity-docs"),
        _ => None,
    }
}

fn expected_i19_disposition(matrix: &str) -> Option<(&'static str, Option<&'static str>)> {
    match matrix {
        "I19-CMD-01" => Some(("implemented-divergence", Some("I19-D-04"))),
        "I19-SPLIT-01" | "I19-LAUNCH-01" => Some(("implemented-divergence", Some("I19-D-02"))),
        "I19-INIT-01" | "I19-VALIDATE-01" => Some(("implemented-divergence", Some("I19-D-03"))),
        "I19-BOUND-01" | "I19-DOC-01" => Some(("implemented-pass", None)),
        _ => None,
    }
}

fn validate_i19_overlay(base: &Ledger, overlay: &Ledger) -> Result<(), String> {
    if base.schema_version != 1 || overlay.schema_version != 1 {
        return Err(format!(
            "I19 overlay requires schema_version 1, got {} and {}",
            base.schema_version, overlay.schema_version
        ));
    }
    if base.upstream.version != "2.4.1" || overlay.upstream.version != "2.4.1" {
        return Err(format!(
            "I19 overlay requires same-version 2.4.1 base and overlay, got {} and {}",
            base.upstream.version, overlay.upstream.version
        ));
    }
    if base.upstream.commit != NEW_COMMIT || base.upstream.name != "openspec" {
        return Err("I19 base upstream identity mismatch".to_owned());
    }
    if overlay.upstream.commit != NEW_COMMIT || overlay.upstream.name != "openspec" {
        return Err("I19 overlay upstream identity mismatch".to_owned());
    }
    if overlay.upstream.registry_sha256 != base.upstream.registry_sha256 {
        return Err("I19 overlay registry hash disagrees with the base ledger".to_owned());
    }
    if base.rows.len() != 482 {
        return Err(format!(
            "I19 overlay requires the 482-row merged base, got {}",
            base.rows.len()
        ));
    }
    if overlay.rows.len() != 7 {
        return Err(format!(
            "I19 overlay must contain 7 matrix rows, got {}",
            overlay.rows.len()
        ));
    }
    for owner in ["I15", "I16", "I17", "I18"] {
        if !base.rows.iter().any(|row| row.owner == owner) {
            return Err(format!("I19 base requires merged {owner} rows"));
        }
    }
    let root = root();
    let contract = contract_dir(&root, I19_NAME);
    let matrix_text = fs::read_to_string(contract.join("oracle-matrix.md"))
        .map_err(|error| format!("cannot read I19 matrix: {error}"))?;
    let matrix_requirements = matrix_requirements(&matrix_text, "I19")?;
    if matrix_requirements.len() != 7 {
        return Err(format!(
            "I19 oracle matrix must contain 7 requirement rows, got {}",
            matrix_requirements.len()
        ));
    }
    let product_text = fs::read_to_string(contract.join("product.md"))
        .map_err(|error| format!("cannot read I19 product requirements: {error}"))?;
    let product_requirements = i19_requirement_ids(&product_text);
    if product_requirements.len() != 5 {
        return Err(format!(
            "I19 product must declare 5 requirements, got {}",
            product_requirements.len()
        ));
    }
    let mut ids: BTreeSet<String> = base.rows.iter().map(|row| row.id.clone()).collect();
    let mut keys: BTreeSet<String> = base
        .rows
        .iter()
        .map(|row| row.surface_key.clone())
        .collect();
    let mut seen_matrix = BTreeSet::new();
    let mut covered_requirements = BTreeSet::new();
    let allowed_supersedes = ["MX-EXIST-04"];
    let mut superseded_targets: BTreeSet<String> = BTreeSet::new();
    let mut supersede_count = 0usize;
    for row in &overlay.rows {
        if row.owner != "I19" {
            return Err(format!("overlay row {} is not owned by I19", row.id));
        }
        if !ids.insert(row.id.clone()) {
            return Err(format!("duplicate overlay row id {}", row.id));
        }
        if !keys.insert(row.surface_key.clone()) {
            return Err(format!("duplicate overlay surface_key {}", row.surface_key));
        }
        if row_family(row)? != "I19" {
            return Err(format!("overlay row {} is not in I19 family", row.id));
        }
        if row.kind != "effect" {
            return Err(format!("overlay row {} must have kind effect", row.id));
        }
        if row.probe.is_some() {
            return Err(format!("overlay row {} must not carry a probe", row.id));
        }
        let Some(expected_surface) = expected_i19_surface(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unmapped I19 matrix {}",
                row.id, row.matrix
            ));
        };
        let expected_key = format!("config-editor#effect:{expected_surface}");
        if row.surface_key != expected_key {
            return Err(format!(
                "overlay row {} surface_key {} does not match expected {} for {}",
                row.id, row.surface_key, expected_key, row.matrix
            ));
        }
        let Some(expected_requirement) = matrix_requirements.get(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unknown I19 matrix {}",
                row.id, row.matrix
            ));
        };
        if &row.requirement != expected_requirement {
            return Err(format!(
                "overlay row {} requirement {} does not match matrix {} requirement {}",
                row.id, row.requirement, row.matrix, expected_requirement
            ));
        }
        if !seen_matrix.insert(row.matrix.clone()) {
            return Err(format!(
                "overlay row {} duplicates matrix mapping {}",
                row.id, row.matrix
            ));
        }
        covered_requirements.insert(row.requirement.clone());
        let Some((expected_disposition, expected_decision)) = expected_i19_disposition(&row.matrix)
        else {
            return Err(format!("overlay row {} has no disposition rule", row.id));
        };
        if row.disposition != expected_disposition {
            return Err(format!(
                "overlay row {} disposition {} does not match expected {}",
                row.id, row.disposition, expected_disposition
            ));
        }
        if row.decision.as_deref() != expected_decision {
            return Err(format!(
                "overlay row {} decision {:?} does not match expected {:?}",
                row.id, row.decision, expected_decision
            ));
        }
        if !contains_i19_stable_locator(&root, &row.evidence) {
            return Err(format!(
                "overlay row {} evidence must name an existing archive-stable repository path: {:?}",
                row.id, row.evidence
            ));
        }
        let review = row
            .human_review
            .as_ref()
            .ok_or_else(|| format!("overlay row {} needs human_review", row.id))?;
        if review.reviewer.trim().is_empty() {
            return Err(format!("overlay row {} reviewer is empty", row.id));
        }
        if !contains_i19_stable_locator(&root, &review.reason) {
            return Err(format!(
                "overlay row {} human_review reason must name an existing archive-stable repository path: {:?}",
                row.id, review.reason
            ));
        }
        if let Some(target) = &row.supersedes {
            if !allowed_supersedes.contains(&target.as_str()) {
                return Err(format!(
                    "I19 overlay row {} may not supersede {target}",
                    row.id
                ));
            }
            if !superseded_targets.insert(target.clone()) {
                return Err(format!("I19 overlay supersedes {target} more than once"));
            }
            supersede_count += 1;
        }
    }
    let matrix_keys: BTreeSet<String> = matrix_requirements.keys().cloned().collect();
    if seen_matrix != matrix_keys {
        return Err(format!(
            "I19 overlay matrix rows must cover exactly {:?}, got {:?}",
            matrix_keys, seen_matrix
        ));
    }
    if covered_requirements != product_requirements {
        return Err(format!(
            "I19 overlay requirements must cover exactly {:?}, got {:?}",
            product_requirements, covered_requirements
        ));
    }
    if supersede_count != 1
        || superseded_targets.len() != 1
        || !superseded_targets.contains("MX-EXIST-04")
    {
        return Err(format!(
            "I19 overlay must supersede MX-EXIST-04 once, got {}",
            supersede_count
        ));
    }
    Ok(())
}

fn validate_i17_overlay(base: &Ledger, overlay: &Ledger) -> Result<(), String> {
    if base.schema_version != 1 || overlay.schema_version != 1 {
        return Err(format!(
            "I17 overlay requires schema_version 1, got {} and {}",
            base.schema_version, overlay.schema_version
        ));
    }
    if base.upstream.version != "2.4.1" || overlay.upstream.version != "2.4.1" {
        return Err(format!(
            "I17 overlay requires same-version 2.4.1 base and overlay, got {} and {}",
            base.upstream.version, overlay.upstream.version
        ));
    }
    if base.upstream.commit != NEW_COMMIT || base.upstream.name != "openspec" {
        return Err("I17 base upstream identity mismatch".to_owned());
    }
    if overlay.upstream.commit != NEW_COMMIT || overlay.upstream.name != "openspec" {
        return Err("I17 overlay upstream identity mismatch".to_owned());
    }
    if overlay.upstream.registry_sha256 != base.upstream.registry_sha256 {
        return Err("I17 overlay registry hash disagrees with the base ledger".to_owned());
    }
    if base.rows.len() != 459 {
        return Err(format!(
            "I17 overlay requires the 459-row merged base, got {}",
            base.rows.len()
        ));
    }
    if overlay.rows.len() != 11 {
        return Err(format!(
            "I17 overlay must contain 11 matrix rows, got {}",
            overlay.rows.len()
        ));
    }
    let root = root();
    let contract = contract_dir(&root, I17_NAME);
    let matrix_text = fs::read_to_string(contract.join("oracle-matrix.md"))
        .map_err(|error| format!("cannot read I17 matrix: {error}"))?;
    let matrix_requirements = matrix_requirements(&matrix_text, "I17")?;
    if matrix_requirements.len() != 11 {
        return Err(format!(
            "I17 oracle matrix must contain 11 requirement rows, got {}",
            matrix_requirements.len()
        ));
    }
    let product_text = fs::read_to_string(contract.join("product.md"))
        .map_err(|error| format!("cannot read I17 product requirements: {error}"))?;
    let product_requirements = i17_requirement_ids(&product_text);
    if product_requirements.len() != 7 {
        return Err(format!(
            "I17 product must declare 7 requirements, got {}",
            product_requirements.len()
        ));
    }
    let mut ids: BTreeSet<String> = base.rows.iter().map(|row| row.id.clone()).collect();
    let mut keys: BTreeSet<String> = base
        .rows
        .iter()
        .map(|row| row.surface_key.clone())
        .collect();
    let mut seen_matrix = BTreeSet::new();
    let mut covered_requirements = BTreeSet::new();
    let allowed_supersedes = ["PAR-INIT-09", "I14-PAR-UPD-03", "I15-PAR-UPD-01"];
    let mut superseded_targets: BTreeSet<String> = BTreeSet::new();
    let mut supersede_count = 0usize;
    for row in &overlay.rows {
        if row.owner != "I17" {
            return Err(format!("overlay row {} is not owned by I17", row.id));
        }
        if !ids.insert(row.id.clone()) {
            return Err(format!("duplicate overlay row id {}", row.id));
        }
        if !keys.insert(row.surface_key.clone()) {
            return Err(format!("duplicate overlay surface_key {}", row.surface_key));
        }
        if row_family(row)? != "I17" {
            return Err(format!("overlay row {} is not in I17 family", row.id));
        }
        if row.kind != "effect" {
            return Err(format!("overlay row {} must have kind effect", row.id));
        }
        if row.probe.is_some() {
            return Err(format!("overlay row {} must not carry a probe", row.id));
        }
        let Some(expected_surface) = expected_i17_surface(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unmapped I17 matrix {}",
                row.id, row.matrix
            ));
        };
        let expected_key = format!("global-skills#effect:{expected_surface}");
        if row.surface_key != expected_key {
            return Err(format!(
                "overlay row {} surface_key {} does not match expected {} for {}",
                row.id, row.surface_key, expected_key, row.matrix
            ));
        }
        let Some(expected_requirement) = matrix_requirements.get(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unknown I17 matrix {}",
                row.id, row.matrix
            ));
        };
        if &row.requirement != expected_requirement {
            return Err(format!(
                "overlay row {} requirement {} does not match matrix {} requirement {}",
                row.id, row.requirement, row.matrix, expected_requirement
            ));
        }
        if !seen_matrix.insert(row.matrix.clone()) {
            return Err(format!(
                "overlay row {} duplicates matrix mapping {}",
                row.id, row.matrix
            ));
        }
        covered_requirements.insert(row.requirement.clone());
        let Some((expected_disposition, expected_decision)) = expected_i17_disposition(&row.matrix)
        else {
            return Err(format!("overlay row {} has no disposition rule", row.id));
        };
        if row.disposition != expected_disposition {
            return Err(format!(
                "overlay row {} disposition {} does not match expected {}",
                row.id, row.disposition, expected_disposition
            ));
        }
        if row.decision.as_deref() != expected_decision {
            return Err(format!(
                "overlay row {} decision {:?} does not match expected {:?}",
                row.id, row.decision, expected_decision
            ));
        }
        if !contains_stable_locator(&root, &row.evidence) {
            return Err(format!(
                "overlay row {} evidence must name an existing archive-stable repository path: {:?}",
                row.id, row.evidence
            ));
        }
        let review = row
            .human_review
            .as_ref()
            .ok_or_else(|| format!("overlay row {} needs human_review", row.id))?;
        if review.reviewer.trim().is_empty() {
            return Err(format!("overlay row {} reviewer is empty", row.id));
        }
        if !contains_stable_locator(&root, &review.reason) {
            return Err(format!(
                "overlay row {} human_review reason must name an existing archive-stable repository path: {:?}",
                row.id, review.reason
            ));
        }
        if let Some(target) = &row.supersedes {
            if !allowed_supersedes.contains(&target.as_str()) {
                return Err(format!(
                    "I17 overlay row {} may not supersede {target}",
                    row.id
                ));
            }
            if !superseded_targets.insert(target.clone()) {
                return Err(format!("I17 overlay supersedes {target} more than once"));
            }
            supersede_count += 1;
        }
    }
    let matrix_keys: BTreeSet<String> = matrix_requirements.keys().cloned().collect();
    if seen_matrix != matrix_keys {
        return Err(format!(
            "I17 overlay matrix rows must cover exactly {:?}, got {:?}",
            matrix_keys, seen_matrix
        ));
    }
    if covered_requirements != product_requirements {
        return Err(format!(
            "I17 overlay requirements must cover exactly {:?}, got {:?}",
            product_requirements, covered_requirements
        ));
    }
    if supersede_count != 3 || superseded_targets.len() != 3 {
        return Err(format!(
            "I17 overlay must supersede exactly PAR-INIT-09, I14-PAR-UPD-03 and I15-PAR-UPD-01 once each, got {}",
            supersede_count
        ));
    }
    Ok(())
}

#[test]
fn i17_overlay_same_version_validation_and_negative_controls() {
    let root = root();
    let overlay_path = root.join(OVERLAY_I17_REL);
    if !overlay_path.exists() {
        return;
    }
    let base: Ledger = serde_json::from_str(&read(&root.join(CONSOLIDATED_LEDGER_REL))).unwrap();
    let overlay: Ledger = serde_json::from_str(&read(&overlay_path)).unwrap();
    validate_i17_overlay(&base, &overlay).expect("I17 overlay validates");
    assert_eq!(base.upstream.version, "2.4.1");
    assert_eq!(base.rows.len(), 459, "I17 base row count changed");
    let mut wrong_schema = overlay.clone();
    wrong_schema.schema_version = 2;
    assert!(validate_i17_overlay(&base, &wrong_schema).is_err());
    let mut wrong_base_schema = base.clone();
    wrong_base_schema.schema_version = 2;
    assert!(validate_i17_overlay(&wrong_base_schema, &overlay).is_err());
    let mut wrong_version = overlay.clone();
    wrong_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_version).is_err());
    let mut wrong_commit = overlay.clone();
    wrong_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i17_overlay(&base, &wrong_commit).is_err());
    let mut wrong_hash = overlay.clone();
    wrong_hash.upstream.registry_sha256 = "0".repeat(64);
    assert!(validate_i17_overlay(&base, &wrong_hash).is_err());
    let mut wrong_owner = overlay.clone();
    wrong_owner.rows[0].owner = "I16".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_owner).is_err());
    let mut duplicate_key = overlay.clone();
    duplicate_key.rows[1].surface_key = base.rows[0].surface_key.clone();
    assert!(validate_i17_overlay(&base, &duplicate_key).is_err());
    let mut duplicate_id = overlay.clone();
    duplicate_id.rows[1].id = base.rows[0].id.clone();
    assert!(validate_i17_overlay(&base, &duplicate_id).is_err());
    let mut duplicate_overlay_key = overlay.clone();
    duplicate_overlay_key.rows[1].surface_key = duplicate_overlay_key.rows[0].surface_key.clone();
    assert!(validate_i17_overlay(&base, &duplicate_overlay_key).is_err());
    let mut wrong_family = overlay.clone();
    wrong_family.rows[0].matrix = "I16-PRESET-01".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_family).is_err());
    let mut wrong_matrix = overlay.clone();
    wrong_matrix.rows[0].matrix = "I17-UNKNOWN-99".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_matrix).is_err());
    let mut wrong_requirement = overlay.clone();
    wrong_requirement.rows[0].requirement = "I17-R2".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_requirement).is_err());
    let mut wrong_surface = overlay.clone();
    let swapped = wrong_surface.rows[0].surface_key.clone();
    wrong_surface.rows[0].surface_key = wrong_surface.rows[1].surface_key.clone();
    wrong_surface.rows[1].surface_key = swapped;
    assert!(validate_i17_overlay(&base, &wrong_surface).is_err());
    let mut wrong_evidence = overlay.clone();
    wrong_evidence.rows[0].evidence = "test/missing-i17-evidence.rs".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_evidence).is_err());
    let mut wildcard_evidence = overlay.clone();
    wildcard_evidence.rows[0].evidence = "test/i17*.rs".to_owned();
    assert!(validate_i17_overlay(&base, &wildcard_evidence).is_err());
    let mut wrong_review = overlay.clone();
    wrong_review.rows[0].human_review.as_mut().unwrap().reason =
        "Evidence: test/missing-i17-review.rs".to_owned();
    assert!(validate_i17_overlay(&base, &wrong_review).is_err());
    let mut wrong_disposition = overlay.clone();
    wrong_disposition.rows[0].disposition = "implemented-pass".to_owned();
    wrong_disposition.rows[0].decision = None;
    assert!(validate_i17_overlay(&base, &wrong_disposition).is_err());
    let mut wrong_decision = overlay.clone();
    wrong_decision.rows[0].decision = Some("I17-D-03".to_owned());
    assert!(validate_i17_overlay(&base, &wrong_decision).is_err());
    let mut wrong_supersedes = overlay.clone();
    let target_row = wrong_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("PAR-INIT-09"))
        .unwrap();
    target_row.supersedes = Some("I15-PAR-SHIM-01".to_owned());
    assert!(validate_i17_overlay(&base, &wrong_supersedes).is_err());
    let mut missing_supersedes = overlay.clone();
    missing_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("PAR-INIT-09"))
        .unwrap()
        .supersedes = None;
    assert!(validate_i17_overlay(&base, &missing_supersedes).is_err());
    let mut duplicate_supersedes = overlay.clone();
    let other = duplicate_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.is_none())
        .unwrap();
    other.supersedes = Some("PAR-INIT-09".to_owned());
    assert!(validate_i17_overlay(&base, &duplicate_supersedes).is_err());
    let mut wrong_base_version = base.clone();
    wrong_base_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i17_overlay(&wrong_base_version, &overlay).is_err());
    let mut wrong_base_count = base.clone();
    wrong_base_count.rows.pop();
    assert!(validate_i17_overlay(&wrong_base_count, &overlay).is_err());
    let mut wrong_base_commit = base.clone();
    wrong_base_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i17_overlay(&wrong_base_commit, &overlay).is_err());

    let contract = contract_dir(&root, I17_NAME);
    let matrix_text = read(&contract.join("oracle-matrix.md"));
    let matrix = matrix_ids(&matrix_text, "I17");
    let matrix_reqs = matrix_requirements(&matrix_text, "I17").expect("I17 requirement column");
    let requirements = i17_requirement_ids(&read(&contract.join("product.md")));
    assert_eq!(matrix.len(), 11, "I17 matrix row count changed");
    assert_eq!(
        matrix_reqs.len(),
        11,
        "I17 matrix requirement column count changed"
    );
    assert_eq!(requirements.len(), 7, "I17 requirement count changed");
    let overlay_matrix: BTreeSet<String> =
        overlay.rows.iter().map(|row| row.matrix.clone()).collect();
    let overlay_requirements: BTreeSet<String> = overlay
        .rows
        .iter()
        .map(|row| row.requirement.clone())
        .collect();
    assert_eq!(overlay_matrix, matrix, "I17 overlay matrix coverage");
    assert_eq!(
        overlay_requirements, requirements,
        "I17 overlay requirement coverage"
    );
    for row in &overlay.rows {
        assert_eq!(
            matrix_reqs.get(&row.matrix).map(String::as_str),
            Some(row.requirement.as_str()),
            "row {} matrix requirement mapping",
            row.id
        );
        assert_eq!(
            row.surface_key,
            format!(
                "global-skills#effect:{}",
                expected_i17_surface(&row.matrix).expect("expected surface")
            ),
            "row {} surface mapping",
            row.id
        );
        assert!(
            row.evidence.contains("test/i17.rs")
                || row.evidence.contains("test/parity.rs")
                || row.evidence.contains("test/differential.py"),
            "row {} evidence",
            row.id
        );
        let review = row.human_review.as_ref().unwrap();
        assert!(root.join("test/i17.rs").is_file());
        assert!(
            review.reason.contains("test/i17.rs")
                || review.reason.contains("test/parity.rs")
                || review.reason.contains("test/differential.py"),
            "row {} human_review locator",
            row.id
        );
    }
    let mut merged = base.clone();
    merged.rows.extend(overlay.rows.clone());
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for row in &merged.rows {
        assert!(ids.insert(row.id.clone()), "duplicate merged id {}", row.id);
        assert!(
            keys.insert(row.surface_key.clone()),
            "duplicate merged key {}",
            row.surface_key
        );
    }
    assert_eq!(merged.rows.len(), 470);
}

fn contains_existing_locator(root: &Path, text: &str) -> bool {
    text.split_whitespace().any(|token| {
        let token = token.trim_matches(|ch: char| {
            matches!(ch, '`' | '"' | '\'' | '(' | ')' | ',' | ';' | '.' | ':')
        });
        !token.contains("://")
            && token.contains('/')
            && !token.starts_with('/')
            && root.join(token).exists()
    })
}

fn validate_i16_overlay(base: &Ledger, overlay: &Ledger) -> Result<(), String> {
    if base.upstream.version != "2.4.1" || overlay.upstream.version != "2.4.1" {
        return Err(format!(
            "I16 overlay requires same-version 2.4.1 base and overlay, got {} and {}",
            base.upstream.version, overlay.upstream.version
        ));
    }
    if overlay.upstream.commit != NEW_COMMIT || overlay.upstream.name != "openspec" {
        return Err("I16 overlay upstream identity mismatch".to_owned());
    }
    if overlay.upstream.registry_sha256 != base.upstream.registry_sha256 {
        return Err("I16 overlay registry hash disagrees with the base ledger".to_owned());
    }
    if overlay.rows.len() != 10 {
        return Err(format!(
            "I16 overlay must contain 10 matrix rows, got {}",
            overlay.rows.len()
        ));
    }
    let root = root();
    let contract = contract_dir(&root, I16_NAME);
    let matrix_text = fs::read_to_string(contract.join("oracle-matrix.md"))
        .map_err(|error| format!("cannot read I16 matrix: {error}"))?;
    let matrix_requirements = matrix_requirements(&matrix_text, "I16")?;
    if matrix_requirements.len() != 10 {
        return Err(format!(
            "I16 oracle matrix must contain 10 requirement rows, got {}",
            matrix_requirements.len()
        ));
    }
    let product_text = fs::read_to_string(contract.join("product.md"))
        .map_err(|error| format!("cannot read I16 product requirements: {error}"))?;
    let product_requirements = i16_requirement_ids(&product_text);
    if product_requirements.len() != 4 {
        return Err(format!(
            "I16 product must declare 4 requirements, got {}",
            product_requirements.len()
        ));
    }
    let mut ids: BTreeSet<String> = base.rows.iter().map(|row| row.id.clone()).collect();
    let mut keys: BTreeSet<String> = base
        .rows
        .iter()
        .map(|row| row.surface_key.clone())
        .collect();
    let mut seen_matrix = BTreeSet::new();
    let mut covered_requirements = BTreeSet::new();
    let mut supersede_count = 0usize;
    for row in &overlay.rows {
        if row.owner != "I16" {
            return Err(format!("overlay row {} is not owned by I16", row.id));
        }
        if !ids.insert(row.id.clone()) {
            return Err(format!("duplicate overlay row id {}", row.id));
        }
        if !keys.insert(row.surface_key.clone()) {
            return Err(format!("duplicate overlay surface_key {}", row.surface_key));
        }
        if row_family(row)? != "I16" {
            return Err(format!("overlay row {} is not in I16 family", row.id));
        }
        let Some(expected_surface) = expected_i16_surface(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unmapped I16 matrix {}",
                row.id, row.matrix
            ));
        };
        let expected_key = format!("presets#effect:{expected_surface}");
        if row.surface_key != expected_key {
            return Err(format!(
                "overlay row {} surface_key {} does not match expected {} for {}",
                row.id, row.surface_key, expected_key, row.matrix
            ));
        }
        let Some(expected_requirement) = matrix_requirements.get(&row.matrix) else {
            return Err(format!(
                "overlay row {} references unknown I16 matrix {}",
                row.id, row.matrix
            ));
        };
        if &row.requirement != expected_requirement {
            return Err(format!(
                "overlay row {} requirement {} does not match matrix {} requirement {}",
                row.id, row.requirement, row.matrix, expected_requirement
            ));
        }
        if !seen_matrix.insert(row.matrix.clone()) {
            return Err(format!(
                "overlay row {} duplicates matrix mapping {}",
                row.id, row.matrix
            ));
        }
        covered_requirements.insert(row.requirement.clone());
        if !contains_existing_locator(&root, &row.evidence) {
            return Err(format!(
                "overlay row {} evidence must name an existing repository-relative path: {:?}",
                row.id, row.evidence
            ));
        }
        let review = row
            .human_review
            .as_ref()
            .ok_or_else(|| format!("overlay row {} needs human_review", row.id))?;
        if !contains_existing_locator(&root, &review.reason) {
            return Err(format!(
                "overlay row {} human_review reason must name an existing repository-relative path: {:?}",
                row.id, review.reason
            ));
        }
        if let Some(target) = &row.supersedes {
            if target != "I14-PAR-PRESET-02" {
                return Err(format!(
                    "I16 overlay row {} may only supersede I14-PAR-PRESET-02, got {target}",
                    row.id
                ));
            }
            supersede_count += 1;
        }
    }
    let matrix_keys: BTreeSet<String> = matrix_requirements.keys().cloned().collect();
    if seen_matrix != matrix_keys {
        return Err(format!(
            "I16 overlay matrix rows must cover exactly {:?}, got {:?}",
            matrix_keys, seen_matrix
        ));
    }
    if covered_requirements != product_requirements {
        return Err(format!(
            "I16 overlay requirements must cover exactly {:?}, got {:?}",
            product_requirements, covered_requirements
        ));
    }
    if supersede_count != 1 {
        return Err(format!(
            "I16 overlay must supersede I14-PAR-PRESET-02 exactly once, got {supersede_count}"
        ));
    }
    Ok(())
}

#[test]
fn i16_overlay_same_version_validation_and_negative_controls() {
    let root = root();
    let overlay_path = root.join(OVERLAY_I16_REL);
    if !overlay_path.exists() {
        return;
    }
    let base: Ledger = serde_json::from_str(&read(&root.join(CONSOLIDATED_LEDGER_REL))).unwrap();
    let overlay: Ledger = serde_json::from_str(&read(&overlay_path)).unwrap();
    validate_i16_overlay(&base, &overlay).expect("I16 overlay validates");
    assert_eq!(base.upstream.version, "2.4.1");
    assert_eq!(base.rows.len(), 449, "I16 base row count changed");
    let mut wrong_version = overlay.clone();
    wrong_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i16_overlay(&base, &wrong_version).is_err());
    let mut wrong_owner = overlay.clone();
    wrong_owner.rows[0].owner = "I14".to_owned();
    assert!(validate_i16_overlay(&base, &wrong_owner).is_err());
    let mut duplicate_key = overlay.clone();
    duplicate_key.rows[1].surface_key = base.rows[0].surface_key.clone();
    assert!(validate_i16_overlay(&base, &duplicate_key).is_err());
    let mut duplicate_id = overlay.clone();
    duplicate_id.rows[1].id = base.rows[0].id.clone();
    assert!(validate_i16_overlay(&base, &duplicate_id).is_err());
    let mut duplicate_overlay_key = overlay.clone();
    duplicate_overlay_key.rows[1].surface_key = duplicate_overlay_key.rows[0].surface_key.clone();
    assert!(validate_i16_overlay(&base, &duplicate_overlay_key).is_err());
    let mut wrong_family = overlay.clone();
    wrong_family.rows[0].matrix = "I14-PRESET-01".to_owned();
    assert!(validate_i16_overlay(&base, &wrong_family).is_err());
    let mut wrong_supersedes = overlay.clone();
    wrong_supersedes.rows[0].supersedes = Some("I15-PAR-SHIM-01".to_owned());
    assert!(validate_i16_overlay(&base, &wrong_supersedes).is_err());
    let mut missing_supersedes = overlay.clone();
    missing_supersedes.rows[0].supersedes = None;
    let supersede_count = overlay
        .rows
        .iter()
        .filter(|row| row.supersedes.as_deref() == Some("I14-PAR-PRESET-02"))
        .count();
    assert_eq!(
        supersede_count, 1,
        "I16 must supersede I14-PAR-PRESET-02 once"
    );
    assert!(validate_i16_overlay(&base, &missing_supersedes).is_err());
    let mut wrong_requirement = overlay.clone();
    wrong_requirement.rows[0].requirement = "I16-R2".to_owned();
    assert!(validate_i16_overlay(&base, &wrong_requirement).is_err());
    let mut wrong_surface = overlay.clone();
    let swapped_surface = wrong_surface.rows[3].surface_key.clone();
    wrong_surface.rows[3].surface_key = wrong_surface.rows[4].surface_key.clone();
    wrong_surface.rows[4].surface_key = swapped_surface;
    assert!(validate_i16_overlay(&base, &wrong_surface).is_err());
    let mut wrong_evidence = overlay.clone();
    wrong_evidence.rows[0].evidence = "test/missing-i16-evidence.rs".to_owned();
    assert!(validate_i16_overlay(&base, &wrong_evidence).is_err());

    let contract = contract_dir(&root, I16_NAME);
    let matrix_text = read(&contract.join("oracle-matrix.md"));
    let matrix = matrix_ids(&matrix_text, "I16");
    let matrix_reqs = matrix_requirements(&matrix_text, "I16").expect("I16 requirement column");
    let requirements = i16_requirement_ids(&read(&contract.join("product.md")));
    assert_eq!(matrix.len(), 10, "I16 matrix row count changed");
    assert_eq!(
        matrix_reqs.len(),
        10,
        "I16 requirement column count changed"
    );
    assert_eq!(requirements.len(), 4, "I16 requirement count changed");
    let overlay_matrix: BTreeSet<String> = overlay.rows.iter().map(|r| r.matrix.clone()).collect();
    let overlay_requirements: BTreeSet<String> =
        overlay.rows.iter().map(|r| r.requirement.clone()).collect();
    assert_eq!(overlay_matrix, matrix, "I16 overlay matrix coverage");
    assert_eq!(
        overlay_requirements, requirements,
        "I16 overlay requirement coverage"
    );
    for row in &overlay.rows {
        assert_eq!(
            matrix_reqs.get(&row.matrix).map(String::as_str),
            Some(row.requirement.as_str()),
            "row {} matrix requirement mapping",
            row.id
        );
        assert_eq!(
            row.surface_key,
            format!(
                "presets#effect:{}",
                expected_i16_surface(&row.matrix).expect("expected surface")
            ),
            "row {} surface mapping",
            row.id
        );
    }
    for row in &overlay.rows {
        assert_eq!(row.kind, "effect", "row {}", row.id);
        assert!(row.probe.is_none(), "row {} probe", row.id);
        let review = row
            .human_review
            .as_ref()
            .unwrap_or_else(|| panic!("row {} needs human_review", row.id));
        assert!(
            review.reason.contains("test/i16.rs"),
            "row {} locator",
            row.id
        );
        assert!(root.join("test/i16.rs").is_file());
    }
    let mut merged = base.clone();
    merged.rows.extend(overlay.rows.clone());
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for row in &merged.rows {
        assert!(ids.insert(row.id.clone()), "duplicate merged id {}", row.id);
        assert!(
            keys.insert(row.surface_key.clone()),
            "duplicate merged key {}",
            row.surface_key
        );
    }
    assert_eq!(merged.rows.len(), 459);
}

#[test]
fn i15_overlay_same_version_validation_and_negative_controls() {
    let root = root();
    let overlay_path = root.join(OVERLAY_I15_REL);
    if !overlay_path.exists() {
        return;
    }
    let base: Ledger = serde_json::from_str(&read(&root.join(CONSOLIDATED_LEDGER_REL))).unwrap();
    let overlay: Ledger = serde_json::from_str(&read(&overlay_path)).unwrap();
    validate_i15_overlay(&base, &overlay).expect("I15 overlay validates");
    let mut wrong_version = overlay.clone();
    wrong_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i15_overlay(&base, &wrong_version).is_err());
    let mut wrong_owner = overlay.clone();
    wrong_owner.rows[0].owner = "I14".to_owned();
    assert!(validate_i15_overlay(&base, &wrong_owner).is_err());
    let mut duplicate_key = overlay.clone();
    duplicate_key.rows[1].surface_key = base.rows[0].surface_key.clone();
    assert!(validate_i15_overlay(&base, &duplicate_key).is_err());
    let mut duplicate_id = overlay.clone();
    duplicate_id.rows[1].id = base.rows[0].id.clone();
    assert!(validate_i15_overlay(&base, &duplicate_id).is_err());
    let mut duplicate_overlay_key = overlay.clone();
    duplicate_overlay_key.rows[1].surface_key = duplicate_overlay_key.rows[0].surface_key.clone();
    assert!(validate_i15_overlay(&base, &duplicate_overlay_key).is_err());
}

#[test]
fn i18_overlay_same_version_validation_and_negative_controls() {
    let root = root();
    let overlay_path = root.join(OVERLAY_I18_REL);
    if !overlay_path.exists() {
        return;
    }
    let base: Ledger = serde_json::from_str(&read(&root.join(CONSOLIDATED_LEDGER_REL))).unwrap();
    let overlay: Ledger = serde_json::from_str(&read(&overlay_path)).unwrap();
    validate_i18_overlay(&base, &overlay).expect("I18 overlay validates");
    assert_eq!(base.upstream.version, "2.4.1");
    assert_eq!(base.rows.len(), 470, "I18 base row count changed");
    let pre_merge_matrix_total = [
        (root.join(I9_DIR_REL), "I9"),
        (contract_dir(&root, I13_NAME), "I13"),
        (contract_dir(&root, I14_NAME), "I14"),
        (contract_dir(&root, I15_NAME), "I15"),
        (contract_dir(&root, I16_NAME), "I16"),
        (contract_dir(&root, I17_NAME), "I17"),
    ]
    .into_iter()
    .map(|(dir, family)| matrix_ids(&read(&dir.join("oracle-matrix.md")), family).len())
    .sum::<usize>();
    assert_eq!(
        pre_merge_matrix_total, 376,
        "I18 pre-merge matrix row total changed"
    );
    for owner in ["I15", "I16", "I17"] {
        assert!(
            base.rows.iter().any(|row| row.owner == owner),
            "I18 base requires merged {owner} rows"
        );
    }
    let mut wrong_schema = overlay.clone();
    wrong_schema.schema_version = 2;
    assert!(validate_i18_overlay(&base, &wrong_schema).is_err());
    let mut wrong_base_schema = base.clone();
    wrong_base_schema.schema_version = 2;
    assert!(validate_i18_overlay(&wrong_base_schema, &overlay).is_err());
    let mut wrong_version = overlay.clone();
    wrong_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_version).is_err());
    let mut wrong_commit = overlay.clone();
    wrong_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i18_overlay(&base, &wrong_commit).is_err());
    let mut wrong_base_commit = base.clone();
    wrong_base_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i18_overlay(&wrong_base_commit, &overlay).is_err());
    let mut wrong_name = overlay.clone();
    wrong_name.upstream.name = "other".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_name).is_err());
    let mut wrong_hash = overlay.clone();
    wrong_hash.upstream.registry_sha256 = "0".repeat(64);
    assert!(validate_i18_overlay(&base, &wrong_hash).is_err());
    let mut wrong_base_hash = base.clone();
    wrong_base_hash.upstream.registry_sha256 = "0".repeat(64);
    assert!(validate_i18_overlay(&wrong_base_hash, &overlay).is_err());
    let mut wrong_owner = overlay.clone();
    wrong_owner.rows[0].owner = "I17".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_owner).is_err());
    let mut wrong_id_family = overlay.clone();
    wrong_id_family.rows[0].id = "I17-TEST-01".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_id_family).is_err());
    let mut duplicate_base_id = overlay.clone();
    duplicate_base_id.rows[1].id = base.rows[0].id.clone();
    assert!(validate_i18_overlay(&base, &duplicate_base_id).is_err());
    let mut duplicate_overlay_id = overlay.clone();
    duplicate_overlay_id.rows[1].id = duplicate_overlay_id.rows[0].id.clone();
    assert!(validate_i18_overlay(&base, &duplicate_overlay_id).is_err());
    let mut duplicate_key = overlay.clone();
    duplicate_key.rows[1].surface_key = base.rows[0].surface_key.clone();
    assert!(validate_i18_overlay(&base, &duplicate_key).is_err());
    let mut duplicate_overlay_key = overlay.clone();
    duplicate_overlay_key.rows[1].surface_key = duplicate_overlay_key.rows[0].surface_key.clone();
    assert!(validate_i18_overlay(&base, &duplicate_overlay_key).is_err());
    let mut wrong_family = overlay.clone();
    wrong_family.rows[0].matrix = "I17-UPD-01".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_family).is_err());
    let mut wrong_requirement_family = overlay.clone();
    wrong_requirement_family.rows[0].requirement = "I17-R1".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_requirement_family).is_err());
    let mut wrong_matrix = overlay.clone();
    wrong_matrix.rows[0].matrix = "I18-UNKNOWN-99".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_matrix).is_err());
    let mut wrong_requirement = overlay.clone();
    wrong_requirement.rows[0].requirement = "I18-R2".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_requirement).is_err());
    let mut wrong_surface = overlay.clone();
    let swapped = wrong_surface.rows[0].surface_key.clone();
    wrong_surface.rows[0].surface_key = wrong_surface.rows[1].surface_key.clone();
    wrong_surface.rows[1].surface_key = swapped;
    assert!(validate_i18_overlay(&base, &wrong_surface).is_err());
    let mut wrong_surface_slug = overlay.clone();
    wrong_surface_slug.rows[0].surface_key = "network-telemetry#effect:wrong".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_surface_slug).is_err());
    let mut wrong_kind = overlay.clone();
    wrong_kind.rows[0].kind = "command".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_kind).is_err());
    let mut unexpected_probe = overlay.clone();
    unexpected_probe.rows[0].probe = Some(Probe {
        fixture: "empty".to_owned(),
        argv: vec!["compat".to_owned()],
        expect: Expect {
            exit: Some(0),
            stdout_contains: None,
            stderr_contains: None,
        },
    });
    assert!(validate_i18_overlay(&base, &unexpected_probe).is_err());
    let mut wrong_evidence = overlay.clone();
    wrong_evidence.rows[0].evidence = "test/missing-i18-evidence.rs".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_evidence).is_err());
    let mut wildcard_evidence = overlay.clone();
    wildcard_evidence.rows[0].evidence = "test/i18*.rs".to_owned();
    assert!(validate_i18_overlay(&base, &wildcard_evidence).is_err());
    let mut active_evidence = overlay.clone();
    active_evidence.rows[0].evidence =
        "pentapro/changes/openspec-network-telemetry/oracle-matrix.md".to_owned();
    assert!(validate_i18_overlay(&base, &active_evidence).is_err());
    for alias in [
        "./pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
        "pentapro/changes/./openspec-network-telemetry/oracle-matrix.md",
        "pentapro/changes/openspec-network-telemetry/../openspec-network-telemetry/oracle-matrix.md",
    ] {
        let mut active_alias = overlay.clone();
        active_alias.rows[0].evidence = alias.to_owned();
        assert!(
            validate_i18_overlay(&base, &active_alias).is_err(),
            "active evidence alias {alias}"
        );
    }
    for (field, value) in [
        (
            "evidence",
            "test/i18.rs pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
        ),
        (
            "evidence",
            "./pentapro/changes/openspec-network-telemetry/oracle-matrix.md test/i18.rs",
        ),
        (
            "review",
            "Evidence: test/i18.rs pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
        ),
        (
            "review",
            "Evidence: ./pentapro/changes/openspec-network-telemetry/oracle-matrix.md test/i18.rs",
        ),
    ] {
        let mut mixed = overlay.clone();
        if field == "evidence" {
            mixed.rows[0].evidence = value.to_owned();
        } else {
            mixed.rows[0].human_review.as_mut().unwrap().reason = value.to_owned();
        }
        assert!(
            validate_i18_overlay(&base, &mixed).is_err(),
            "mixed stable+active {field} {value}"
        );
    }
    let mut missing_review = overlay.clone();
    missing_review.rows[0].human_review = None;
    assert!(validate_i18_overlay(&base, &missing_review).is_err());
    let mut empty_reviewer = overlay.clone();
    empty_reviewer.rows[0]
        .human_review
        .as_mut()
        .unwrap()
        .reviewer = "  ".to_owned();
    assert!(validate_i18_overlay(&base, &empty_reviewer).is_err());
    let mut wrong_review = overlay.clone();
    wrong_review.rows[0].human_review.as_mut().unwrap().reason =
        "Evidence: test/missing-i18-review.rs".to_owned();
    assert!(validate_i18_overlay(&base, &wrong_review).is_err());
    let mut active_review = overlay.clone();
    active_review.rows[0].human_review.as_mut().unwrap().reason =
        "Evidence: pentapro/changes/openspec-network-telemetry/oracle-matrix.md".to_owned();
    assert!(validate_i18_overlay(&base, &active_review).is_err());
    for alias in [
        "./pentapro/changes/openspec-network-telemetry/oracle-matrix.md",
        "pentapro/changes/./openspec-network-telemetry/oracle-matrix.md",
        "pentapro/changes/openspec-network-telemetry/../openspec-network-telemetry/oracle-matrix.md",
    ] {
        let mut active_review_alias = overlay.clone();
        active_review_alias.rows[0]
            .human_review
            .as_mut()
            .unwrap()
            .reason = format!("Evidence: {alias}");
        assert!(
            validate_i18_overlay(&base, &active_review_alias).is_err(),
            "active review alias {alias}"
        );
    }
    let mut wrong_disposition = overlay.clone();
    wrong_disposition.rows[0].disposition = "implemented-pass".to_owned();
    wrong_disposition.rows[0].decision = None;
    assert!(validate_i18_overlay(&base, &wrong_disposition).is_err());
    let mut wrong_decision = overlay.clone();
    wrong_decision.rows[0].decision = Some("I18-D-02".to_owned());
    assert!(validate_i18_overlay(&base, &wrong_decision).is_err());
    let mut wrong_supersedes = overlay.clone();
    let target_row = wrong_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("PAR-VERSION-03"))
        .unwrap();
    target_row.supersedes = Some("I15-PAR-SHIM-01".to_owned());
    assert!(validate_i18_overlay(&base, &wrong_supersedes).is_err());
    let mut missing_supersedes = overlay.clone();
    missing_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("PAR-VERSION-03"))
        .unwrap()
        .supersedes = None;
    assert!(validate_i18_overlay(&base, &missing_supersedes).is_err());
    let mut duplicate_supersedes = overlay.clone();
    let other_row = duplicate_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.is_none())
        .unwrap();
    other_row.supersedes = Some("PAR-VERSION-03".to_owned());
    assert!(validate_i18_overlay(&base, &duplicate_supersedes).is_err());
    let mut wrong_base_version = base.clone();
    wrong_base_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i18_overlay(&wrong_base_version, &overlay).is_err());
    let mut wrong_base_count = base.clone();
    wrong_base_count.rows.pop();
    assert!(validate_i18_overlay(&wrong_base_count, &overlay).is_err());
    let mut wrong_overlay_count = overlay.clone();
    wrong_overlay_count.rows.pop();
    assert!(validate_i18_overlay(&base, &wrong_overlay_count).is_err());

    let contract = contract_dir(&root, I18_NAME);
    let matrix_text = read(&contract.join("oracle-matrix.md"));
    let matrix = matrix_ids(&matrix_text, "I18");
    let matrix_reqs = matrix_requirements(&matrix_text, "I18").expect("I18 requirement column");
    let requirements = i18_requirement_ids(&read(&contract.join("product.md")));
    assert_eq!(matrix.len(), 12, "I18 matrix row count changed");
    assert_eq!(
        matrix_reqs.len(),
        12,
        "I18 matrix requirement column count changed"
    );
    assert_eq!(requirements.len(), 7, "I18 requirement count changed");
    let overlay_matrix: BTreeSet<String> =
        overlay.rows.iter().map(|row| row.matrix.clone()).collect();
    let overlay_requirements: BTreeSet<String> = overlay
        .rows
        .iter()
        .map(|row| row.requirement.clone())
        .collect();
    assert_eq!(overlay_matrix, matrix, "I18 overlay matrix coverage");
    assert_eq!(
        overlay_requirements, requirements,
        "I18 overlay requirement coverage"
    );
    assert!(root.join("test/i18.rs").is_file());
    for row in &overlay.rows {
        assert_eq!(
            matrix_reqs.get(&row.matrix).map(String::as_str),
            Some(row.requirement.as_str()),
            "row {} matrix requirement mapping",
            row.id
        );
        assert_eq!(
            row.surface_key,
            format!(
                "network-telemetry#effect:{}",
                expected_i18_surface(&row.matrix).expect("expected surface")
            ),
            "row {} surface mapping",
            row.id
        );
        assert_eq!(row.kind, "effect", "row {}", row.id);
        assert!(row.probe.is_none(), "row {} probe", row.id);
        assert!(
            row.evidence.contains("test/i18.rs")
                || row.evidence.contains("test/parity.rs")
                || row.evidence.contains("test/differential.py")
                || row.evidence.contains("test/config_profile.rs")
                || row.evidence.contains("src/"),
            "row {} evidence",
            row.id
        );
        let review = row.human_review.as_ref().unwrap();
        assert!(
            review.reason.contains("test/i18.rs")
                || review.reason.contains("test/parity.rs")
                || review.reason.contains("test/differential.py")
                || review.reason.contains("src/"),
            "row {} human_review locator",
            row.id
        );
    }
    let mut merged = base.clone();
    merged.rows.extend(overlay.rows.clone());
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for row in &merged.rows {
        assert!(ids.insert(row.id.clone()), "duplicate merged id {}", row.id);
        assert!(
            keys.insert(row.surface_key.clone()),
            "duplicate merged key {}",
            row.surface_key
        );
    }
    assert_eq!(merged.rows.len(), 482);
}

#[test]
fn i19_overlay_same_version_validation_and_negative_controls() {
    let root = root();
    let overlay_path = root.join(OVERLAY_I19_REL);
    if !overlay_path.exists() {
        return;
    }
    let base: Ledger = serde_json::from_str(&read(&root.join(CONSOLIDATED_LEDGER_REL))).unwrap();
    let overlay: Ledger = serde_json::from_str(&read(&overlay_path)).unwrap();
    validate_i19_overlay(&base, &overlay).expect("I19 overlay validates");
    assert_eq!(base.upstream.version, "2.4.1");
    assert_eq!(base.rows.len(), 482, "I19 base row count changed");
    assert_eq!(overlay.rows.len(), 7, "I19 overlay row count changed");
    let pre_merge_matrix_total = [
        (root.join(I9_DIR_REL), "I9"),
        (contract_dir(&root, I13_NAME), "I13"),
        (contract_dir(&root, I14_NAME), "I14"),
        (contract_dir(&root, I15_NAME), "I15"),
        (contract_dir(&root, I16_NAME), "I16"),
        (contract_dir(&root, I17_NAME), "I17"),
        (contract_dir(&root, I18_NAME), "I18"),
    ]
    .into_iter()
    .map(|(dir, family)| matrix_ids(&read(&dir.join("oracle-matrix.md")), family).len())
    .sum::<usize>();
    assert_eq!(
        pre_merge_matrix_total, 388,
        "I19 pre-merge matrix row total changed"
    );
    for owner in ["I15", "I16", "I17", "I18"] {
        assert!(
            base.rows.iter().any(|row| row.owner == owner),
            "I19 base requires merged {owner} rows"
        );
    }
    let mut wrong_schema = overlay.clone();
    wrong_schema.schema_version = 2;
    assert!(validate_i19_overlay(&base, &wrong_schema).is_err());
    let mut wrong_base_schema = base.clone();
    wrong_base_schema.schema_version = 2;
    assert!(validate_i19_overlay(&wrong_base_schema, &overlay).is_err());
    let mut wrong_version = overlay.clone();
    wrong_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_version).is_err());
    let mut wrong_base_version = base.clone();
    wrong_base_version.upstream.version = "2.4.0".to_owned();
    assert!(validate_i19_overlay(&wrong_base_version, &overlay).is_err());
    let mut wrong_commit = overlay.clone();
    wrong_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i19_overlay(&base, &wrong_commit).is_err());
    let mut wrong_base_commit = base.clone();
    wrong_base_commit.upstream.commit = BASE_230_COMMIT.to_owned();
    assert!(validate_i19_overlay(&wrong_base_commit, &overlay).is_err());
    let mut wrong_name = overlay.clone();
    wrong_name.upstream.name = "other".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_name).is_err());
    let mut wrong_base_name = base.clone();
    wrong_base_name.upstream.name = "other".to_owned();
    assert!(validate_i19_overlay(&wrong_base_name, &overlay).is_err());
    let mut wrong_hash = overlay.clone();
    wrong_hash.upstream.registry_sha256 = "0".repeat(64);
    assert!(validate_i19_overlay(&base, &wrong_hash).is_err());
    let mut wrong_base_hash = base.clone();
    wrong_base_hash.upstream.registry_sha256 = "0".repeat(64);
    assert!(validate_i19_overlay(&wrong_base_hash, &overlay).is_err());
    let mut wrong_owner = overlay.clone();
    wrong_owner.rows[0].owner = "I18".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_owner).is_err());
    let mut wrong_id_family = overlay.clone();
    wrong_id_family.rows[0].id = "I18-TEST-01".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_id_family).is_err());
    let mut duplicate_base_id = overlay.clone();
    duplicate_base_id.rows[1].id = base.rows[0].id.clone();
    assert!(validate_i19_overlay(&base, &duplicate_base_id).is_err());
    let mut duplicate_overlay_id = overlay.clone();
    duplicate_overlay_id.rows[1].id = duplicate_overlay_id.rows[0].id.clone();
    assert!(validate_i19_overlay(&base, &duplicate_overlay_id).is_err());
    let mut duplicate_key = overlay.clone();
    duplicate_key.rows[1].surface_key = base.rows[0].surface_key.clone();
    assert!(validate_i19_overlay(&base, &duplicate_key).is_err());
    let mut duplicate_overlay_key = overlay.clone();
    duplicate_overlay_key.rows[1].surface_key = duplicate_overlay_key.rows[0].surface_key.clone();
    assert!(validate_i19_overlay(&base, &duplicate_overlay_key).is_err());
    let mut wrong_family = overlay.clone();
    wrong_family.rows[0].matrix = "I18-CONFIG-01".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_family).is_err());
    let mut wrong_requirement_family = overlay.clone();
    wrong_requirement_family.rows[0].requirement = "I18-R1".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_requirement_family).is_err());
    let mut wrong_matrix = overlay.clone();
    wrong_matrix.rows[0].matrix = "I19-UNKNOWN-99".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_matrix).is_err());
    let mut wrong_requirement = overlay.clone();
    wrong_requirement.rows[0].requirement = "I19-R2".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_requirement).is_err());
    let mut duplicate_matrix = overlay.clone();
    duplicate_matrix.rows[1].matrix = duplicate_matrix.rows[0].matrix.clone();
    assert!(validate_i19_overlay(&base, &duplicate_matrix).is_err());
    let mut duplicate_requirement = overlay.clone();
    duplicate_requirement.rows[1].requirement = duplicate_requirement.rows[0].requirement.clone();
    assert!(validate_i19_overlay(&base, &duplicate_requirement).is_err());
    let mut wrong_surface = overlay.clone();
    let swapped = wrong_surface.rows[0].surface_key.clone();
    wrong_surface.rows[0].surface_key = wrong_surface.rows[1].surface_key.clone();
    wrong_surface.rows[1].surface_key = swapped;
    assert!(validate_i19_overlay(&base, &wrong_surface).is_err());
    let mut wrong_surface_slug = overlay.clone();
    wrong_surface_slug.rows[0].surface_key = "config-editor#effect:wrong".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_surface_slug).is_err());
    let mut wrong_kind = overlay.clone();
    wrong_kind.rows[0].kind = "command".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_kind).is_err());
    let mut unexpected_probe = overlay.clone();
    unexpected_probe.rows[0].probe = Some(Probe {
        fixture: "empty".to_owned(),
        argv: vec!["compat".to_owned()],
        expect: Expect {
            exit: Some(0),
            stdout_contains: None,
            stderr_contains: None,
        },
    });
    assert!(validate_i19_overlay(&base, &unexpected_probe).is_err());
    let mut wrong_evidence = overlay.clone();
    wrong_evidence.rows[0].evidence = "test/missing-i19-evidence.rs".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_evidence).is_err());
    let mut wildcard_evidence = overlay.clone();
    wildcard_evidence.rows[0].evidence = "test/i19*.rs".to_owned();
    assert!(validate_i19_overlay(&base, &wildcard_evidence).is_err());
    let mut active_evidence = overlay.clone();
    active_evidence.rows[0].evidence =
        "pentapro/changes/openspec-config-editor/oracle-matrix.md".to_owned();
    assert!(validate_i19_overlay(&base, &active_evidence).is_err());
    for alias in [
        "./pentapro/changes/openspec-config-editor/oracle-matrix.md",
        "pentapro/changes/./openspec-config-editor/oracle-matrix.md",
        "pentapro/changes/openspec-config-editor/../openspec-config-editor/oracle-matrix.md",
    ] {
        let mut active_alias = overlay.clone();
        active_alias.rows[0].evidence = alias.to_owned();
        assert!(
            validate_i19_overlay(&base, &active_alias).is_err(),
            "active evidence alias {alias}"
        );
    }
    for (field, value) in [
        (
            "evidence",
            "test/i19.rs pentapro/changes/openspec-config-editor/oracle-matrix.md",
        ),
        (
            "evidence",
            "./pentapro/changes/openspec-config-editor/oracle-matrix.md test/i19.rs",
        ),
        (
            "review",
            "Evidence: test/i19.rs pentapro/changes/openspec-config-editor/oracle-matrix.md",
        ),
        (
            "review",
            "Evidence: ./pentapro/changes/openspec-config-editor/oracle-matrix.md test/i19.rs",
        ),
    ] {
        let mut mixed = overlay.clone();
        if field == "evidence" {
            mixed.rows[0].evidence = value.to_owned();
        } else {
            mixed.rows[0].human_review.as_mut().unwrap().reason = value.to_owned();
        }
        assert!(
            validate_i19_overlay(&base, &mixed).is_err(),
            "mixed stable+active {field} {value}"
        );
    }
    let mut missing_review = overlay.clone();
    missing_review.rows[0].human_review = None;
    assert!(validate_i19_overlay(&base, &missing_review).is_err());
    let mut empty_reviewer = overlay.clone();
    empty_reviewer.rows[0]
        .human_review
        .as_mut()
        .unwrap()
        .reviewer = "  ".to_owned();
    assert!(validate_i19_overlay(&base, &empty_reviewer).is_err());
    let mut wrong_review = overlay.clone();
    wrong_review.rows[0].human_review.as_mut().unwrap().reason =
        "Evidence: test/missing-i19-review.rs".to_owned();
    assert!(validate_i19_overlay(&base, &wrong_review).is_err());
    let mut empty_reason = overlay.clone();
    empty_reason.rows[0].human_review.as_mut().unwrap().reason = "  ".to_owned();
    assert!(validate_i19_overlay(&base, &empty_reason).is_err());
    let mut active_review = overlay.clone();
    active_review.rows[0].human_review.as_mut().unwrap().reason =
        "Evidence: pentapro/changes/openspec-config-editor/oracle-matrix.md".to_owned();
    assert!(validate_i19_overlay(&base, &active_review).is_err());
    for alias in [
        "./pentapro/changes/openspec-config-editor/oracle-matrix.md",
        "pentapro/changes/./openspec-config-editor/oracle-matrix.md",
        "pentapro/changes/openspec-config-editor/../openspec-config-editor/oracle-matrix.md",
    ] {
        let mut active_review_alias = overlay.clone();
        active_review_alias.rows[0]
            .human_review
            .as_mut()
            .unwrap()
            .reason = format!("Evidence: {alias}");
        assert!(
            validate_i19_overlay(&base, &active_review_alias).is_err(),
            "active review alias {alias}"
        );
    }
    let mut wrong_disposition = overlay.clone();
    wrong_disposition.rows[0].disposition = "implemented-pass".to_owned();
    wrong_disposition.rows[0].decision = None;
    assert!(validate_i19_overlay(&base, &wrong_disposition).is_err());
    let mut wrong_decision = overlay.clone();
    wrong_decision.rows[0].decision = Some("I19-D-02".to_owned());
    assert!(validate_i19_overlay(&base, &wrong_decision).is_err());
    let mut wrong_supersedes = overlay.clone();
    let target_row = wrong_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("MX-EXIST-04"))
        .unwrap();
    target_row.supersedes = Some("I18-PAR-LOCATOR-01".to_owned());
    assert!(validate_i19_overlay(&base, &wrong_supersedes).is_err());
    let mut missing_supersedes = overlay.clone();
    missing_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.as_deref() == Some("MX-EXIST-04"))
        .unwrap()
        .supersedes = None;
    assert!(validate_i19_overlay(&base, &missing_supersedes).is_err());
    let mut duplicate_supersedes = overlay.clone();
    let other_row = duplicate_supersedes
        .rows
        .iter_mut()
        .find(|row| row.supersedes.is_none())
        .unwrap();
    other_row.supersedes = Some("MX-EXIST-04".to_owned());
    assert!(validate_i19_overlay(&base, &duplicate_supersedes).is_err());
    let mut wrong_base_count = base.clone();
    wrong_base_count.rows.pop();
    assert!(validate_i19_overlay(&wrong_base_count, &overlay).is_err());
    let mut wrong_overlay_count = overlay.clone();
    wrong_overlay_count.rows.pop();
    assert!(validate_i19_overlay(&base, &wrong_overlay_count).is_err());

    let contract = contract_dir(&root, I19_NAME);
    let matrix_text = read(&contract.join("oracle-matrix.md"));
    let matrix = matrix_ids(&matrix_text, "I19");
    let matrix_reqs = matrix_requirements(&matrix_text, "I19").expect("I19 requirement column");
    let requirements = i19_requirement_ids(&read(&contract.join("product.md")));
    assert_eq!(matrix.len(), 7, "I19 matrix row count changed");
    assert_eq!(
        matrix_reqs.len(),
        7,
        "I19 matrix requirement column count changed"
    );
    assert_eq!(requirements.len(), 5, "I19 requirement count changed");
    let overlay_matrix: BTreeSet<String> =
        overlay.rows.iter().map(|row| row.matrix.clone()).collect();
    let overlay_requirements: BTreeSet<String> = overlay
        .rows
        .iter()
        .map(|row| row.requirement.clone())
        .collect();
    assert_eq!(overlay_matrix, matrix, "I19 overlay matrix coverage");
    assert_eq!(
        overlay_requirements, requirements,
        "I19 overlay requirement coverage"
    );
    assert!(root.join("test/i19.rs").is_file());
    for row in &overlay.rows {
        assert_eq!(
            matrix_reqs.get(&row.matrix).map(String::as_str),
            Some(row.requirement.as_str()),
            "row {} matrix requirement mapping",
            row.id
        );
        let (expected_disposition, expected_decision) =
            expected_i19_disposition(&row.matrix).expect("expected disposition");
        assert_eq!(row.disposition, expected_disposition, "row {}", row.id);
        assert_eq!(
            row.decision.as_deref(),
            expected_decision,
            "row {} decision",
            row.id
        );
        assert_eq!(
            row.surface_key,
            format!(
                "config-editor#effect:{}",
                expected_i19_surface(&row.matrix).expect("expected surface")
            ),
            "row {} surface mapping",
            row.id
        );
        assert_eq!(row.kind, "effect", "row {}", row.id);
        assert!(row.probe.is_none(), "row {} probe", row.id);
        assert!(
            row.evidence.contains("test/i19.rs")
                || row.evidence.contains("test/config_profile.rs")
                || row.evidence.contains("test/parity.rs")
                || row.evidence.contains("src/")
                || row.evidence.contains("docs/agents/runs/")
                || row.evidence.contains("pentapro/proof/"),
            "row {} evidence",
            row.id
        );
        let review = row.human_review.as_ref().unwrap();
        assert!(
            review.reason.contains("test/i19.rs")
                || review.reason.contains("test/config_profile.rs")
                || review.reason.contains("test/parity.rs")
                || review.reason.contains("src/")
                || review.reason.contains("pentapro/"),
            "row {} human_review locator",
            row.id
        );
    }
    let mut merged = base.clone();
    merged.rows.extend(overlay.rows.clone());
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for row in &merged.rows {
        assert!(ids.insert(row.id.clone()), "duplicate merged id {}", row.id);
        assert!(
            keys.insert(row.surface_key.clone()),
            "duplicate merged key {}",
            row.surface_key
        );
    }
    assert_eq!(merged.rows.len(), 489);
}

#[test]
fn parity_ledger_matches_the_pinned_inventory() {
    let root = root();
    let base_path = root.join(CONSOLIDATED_LEDGER_REL);
    let overlay_path = root.join(OVERLAY_LEDGER_REL);
    let base: Ledger =
        serde_json::from_str(&read(&base_path)).expect("base parity ledger has the strict schema");
    assert_eq!(base.schema_version, 1, "base ledger schema_version");
    assert_eq!(base.upstream.name, "openspec", "upstream name");

    let overlay: Option<Ledger> = if overlay_path.exists() {
        Some(serde_json::from_str(&read(&overlay_path)).expect("I14 overlay has the strict schema"))
    } else {
        None
    };
    let i15_overlay_path = root.join(OVERLAY_I15_REL);
    let i15_overlay: Option<Ledger> = if i15_overlay_path.exists() {
        Some(
            serde_json::from_str(&read(&i15_overlay_path))
                .expect("I15 overlay has the strict schema"),
        )
    } else {
        None
    };
    let i16_overlay_path = root.join(OVERLAY_I16_REL);
    let i16_overlay: Option<Ledger> = if i16_overlay_path.exists() {
        Some(
            serde_json::from_str(&read(&i16_overlay_path))
                .expect("I16 overlay has the strict schema"),
        )
    } else {
        None
    };
    let i17_overlay_path = root.join(OVERLAY_I17_REL);
    let i17_overlay: Option<Ledger> = if i17_overlay_path.exists() {
        Some(
            serde_json::from_str(&read(&i17_overlay_path))
                .expect("I17 overlay has the strict schema"),
        )
    } else {
        None
    };
    let i18_overlay_path = root.join(OVERLAY_I18_REL);
    let i18_overlay: Option<Ledger> = if i18_overlay_path.exists() {
        Some(
            serde_json::from_str(&read(&i18_overlay_path))
                .expect("I18 overlay has the strict schema"),
        )
    } else {
        None
    };
    let i19_overlay_path = root.join(OVERLAY_I19_REL);
    let i19_overlay: Option<Ledger> = if i19_overlay_path.exists() {
        Some(
            serde_json::from_str(&read(&i19_overlay_path))
                .expect("I19 overlay has the strict schema"),
        )
    } else {
        None
    };
    let i15_dir = contract_dir(&root, I15_NAME);
    let i15_matrix = matrix_ids(&read(&i15_dir.join("oracle-matrix.md")), "I15");
    let i15_requirements = i15_requirement_ids(&read(&i15_dir.join("product.md")));
    let i16_dir = contract_dir(&root, I16_NAME);
    let i16_matrix = matrix_ids(&read(&i16_dir.join("oracle-matrix.md")), "I16");
    let i16_requirements = i16_requirement_ids(&read(&i16_dir.join("product.md")));
    let i17_dir = contract_dir(&root, I17_NAME);
    let i17_matrix = matrix_ids(&read(&i17_dir.join("oracle-matrix.md")), "I17");
    let i17_requirements = i17_requirement_ids(&read(&i17_dir.join("product.md")));
    let i18_dir = contract_dir(&root, I18_NAME);
    let i18_matrix = matrix_ids(&read(&i18_dir.join("oracle-matrix.md")), "I18");
    let i18_requirements = i18_requirement_ids(&read(&i18_dir.join("product.md")));
    let i19_dir = contract_dir(&root, I19_NAME);
    let i19_matrix = matrix_ids(&read(&i19_dir.join("oracle-matrix.md")), "I19");
    let i19_requirements = i19_requirement_ids(&read(&i19_dir.join("product.md")));

    let registry_text = read(&root.join(REGISTRY_REL));
    let registry = registry_keys(&registry_text);
    let digest = format!("{:x}", Sha256::digest(registry_text.as_bytes()));
    let snapshot_text = read(&root.join(SNAPSHOT_REL));
    let snapshot = registry_keys(&snapshot_text);
    let snapshot_digest = format!("{:x}", Sha256::digest(snapshot_text.as_bytes()));
    assert_eq!(
        snapshot_digest, SNAPSHOT_SHA,
        "2.2.0 registry snapshot hash changed"
    );
    assert_eq!(snapshot.len(), 192, "2.2.0 snapshot surface count");
    let snapshot_230_text = read(&root.join(SNAPSHOT_230_REL));
    let snapshot_230 = registry_keys(&snapshot_230_text);
    let snapshot_230_digest = format!("{:x}", Sha256::digest(snapshot_230_text.as_bytes()));
    assert_eq!(
        snapshot_230_digest, SNAPSHOT_230_SHA,
        "2.3.0 registry snapshot hash changed"
    );
    assert_eq!(snapshot_230.len(), 197, "2.3.0 snapshot surface count");
    assert_eq!(registry.len(), 207, "2.4.1 registry surface count");

    let i9_dir = root.join(I9_DIR_REL);
    let i13_dir = contract_dir(&root, I13_NAME);
    let i14_dir = contract_dir(&root, I14_NAME);
    let i9_matrix = matrix_ids(&read(&i9_dir.join("oracle-matrix.md")), "I9");
    let i9_requirements = i9_requirement_ids(&read(&i9_dir.join("product.md")));
    let i13_matrix = matrix_ids(&read(&i13_dir.join("oracle-matrix.md")), "I13");
    let i13_requirements = i13_requirement_ids(&read(&i13_dir.join("product.md")));
    let i14_matrix = matrix_ids(&read(&i14_dir.join("oracle-matrix.md")), "I14");
    let i14_requirements = i14_requirement_ids(&read(&i14_dir.join("product.md")));

    let base_row_count = base.rows.len();
    let mut rows: Vec<Row> = base.rows.clone();
    if let Some(overlay14) = overlay {
        assert_eq!(
            base.upstream.version, "2.3.0",
            "legacy I14 overlay base version"
        );
        assert_eq!(base.upstream.commit, BASE_230_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, SNAPSHOT_230_SHA,
            "base identity must equal the preserved 2.3.0 snapshot"
        );
        assert_eq!(base_row_count, 363, "2.3.0 base row count changed");
        assert_eq!(overlay14.schema_version, 1, "overlay schema_version");
        assert_eq!(overlay14.upstream.version, "2.4.1", "overlay version");
        assert_eq!(overlay14.upstream.commit, NEW_COMMIT, "overlay commit");
        assert_eq!(
            overlay14.upstream.registry_sha256, digest,
            "overlay registry hash must equal the current 2.4.1 registry"
        );
        assert!(
            overlay14.rows.iter().all(|row| row.owner == "I14"),
            "overlay may contain only I14 rows"
        );
        let overlay_ids: BTreeSet<&str> =
            overlay14.rows.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(
            overlay_ids.len(),
            overlay14.rows.len(),
            "duplicate overlay row id"
        );
        assert!(i15_overlay.is_none(), "cannot combine I14 and I15 overlays");
        rows.extend(overlay14.rows);
    } else if let Some(overlay15) = i15_overlay {
        assert_eq!(
            base.upstream.version, "2.4.1",
            "I15 overlay requires 2.4.1 base"
        );
        assert_eq!(base.upstream.commit, NEW_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, digest,
            "base registry hash must equal the current 2.4.1 registry"
        );
        assert_eq!(base_row_count, 434, "2.4.1 base row count changed");
        assert_eq!(overlay15.schema_version, 1, "I15 overlay schema_version");
        validate_i15_overlay(&base, &overlay15).unwrap_or_else(|error| panic!("{error}"));
        rows.extend(overlay15.rows);
    } else if let Some(overlay16) = i16_overlay {
        assert_eq!(
            base.upstream.version, "2.4.1",
            "I16 overlay requires 2.4.1 base"
        );
        assert_eq!(base.upstream.commit, NEW_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, digest,
            "base registry hash must equal the current 2.4.1 registry"
        );
        assert_eq!(base_row_count, 449, "2.4.1 base row count changed");
        assert!(
            base.rows.iter().any(|row| row.owner == "I15"),
            "2.4.1 base requires merged I15 rows"
        );
        assert!(i15_overlay.is_none(), "I15 overlay is already merged");
        assert!(i17_overlay.is_none(), "cannot combine I16 and I17 overlays");
        assert_eq!(overlay16.schema_version, 1, "I16 overlay schema_version");
        validate_i16_overlay(&base, &overlay16).unwrap_or_else(|error| panic!("{error}"));
        rows.extend(overlay16.rows);
    } else if let Some(overlay17) = i17_overlay {
        assert_eq!(
            base.upstream.version, "2.4.1",
            "I17 overlay requires 2.4.1 base"
        );
        assert_eq!(base.upstream.commit, NEW_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, digest,
            "base registry hash must equal the current 2.4.1 registry"
        );
        assert_eq!(base_row_count, 459, "2.4.1 base row count changed");
        assert!(
            base.rows.iter().any(|row| row.owner == "I15"),
            "2.4.1 base requires merged I15 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I16"),
            "2.4.1 base requires merged I16 rows"
        );
        assert!(i15_overlay.is_none(), "I15 overlay is already merged");
        assert!(i16_overlay.is_none(), "I16 overlay is already merged");
        assert_eq!(overlay17.schema_version, 1, "I17 overlay schema_version");
        validate_i17_overlay(&base, &overlay17).unwrap_or_else(|error| panic!("{error}"));
        rows.extend(overlay17.rows);
    } else if let Some(overlay18) = i18_overlay {
        assert_eq!(
            base.upstream.version, "2.4.1",
            "I18 overlay requires 2.4.1 base"
        );
        assert_eq!(base.upstream.commit, NEW_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, digest,
            "base registry hash must equal the current 2.4.1 registry"
        );
        assert_eq!(base_row_count, 470, "2.4.1 base row count changed");
        assert!(
            base.rows.iter().any(|row| row.owner == "I15"),
            "2.4.1 base requires merged I15 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I16"),
            "2.4.1 base requires merged I16 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I17"),
            "2.4.1 base requires merged I17 rows"
        );
        assert!(i15_overlay.is_none(), "I15 overlay is already merged");
        assert!(i16_overlay.is_none(), "I16 overlay is already merged");
        assert!(i17_overlay.is_none(), "I17 overlay is already merged");
        assert!(i19_overlay.is_none(), "cannot combine I18 and I19 overlays");
        assert_eq!(overlay18.schema_version, 1, "I18 overlay schema_version");
        validate_i18_overlay(&base, &overlay18).unwrap_or_else(|error| panic!("{error}"));
        rows.extend(overlay18.rows);
        assert_eq!(rows.len(), 482, "I18 merged row count changed");
    } else if let Some(overlay19) = i19_overlay {
        assert_eq!(
            base.upstream.version, "2.4.1",
            "I19 overlay requires 2.4.1 base"
        );
        assert_eq!(base.upstream.commit, NEW_COMMIT, "base commit");
        assert_eq!(
            base.upstream.registry_sha256, digest,
            "base registry hash must equal the current 2.4.1 registry"
        );
        assert_eq!(base_row_count, 482, "2.4.1 base row count changed");
        assert!(
            base.rows.iter().any(|row| row.owner == "I15"),
            "2.4.1 base requires merged I15 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I16"),
            "2.4.1 base requires merged I16 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I17"),
            "2.4.1 base requires merged I17 rows"
        );
        assert!(
            base.rows.iter().any(|row| row.owner == "I18"),
            "2.4.1 base requires merged I18 rows"
        );
        assert!(i15_overlay.is_none(), "I15 overlay is already merged");
        assert!(i16_overlay.is_none(), "I16 overlay is already merged");
        assert!(i17_overlay.is_none(), "I17 overlay is already merged");
        assert!(i18_overlay.is_none(), "I18 overlay is already merged");
        assert_eq!(overlay19.schema_version, 1, "I19 overlay schema_version");
        validate_i19_overlay(&base, &overlay19).unwrap_or_else(|error| panic!("{error}"));
        rows.extend(overlay19.rows);
        assert_eq!(rows.len(), 489, "I19 merged row count changed");
    } else {
        match base.upstream.version.as_str() {
            "2.4.1" => {
                assert_eq!(base.upstream.commit, NEW_COMMIT, "merged base commit");
                assert_eq!(
                    base.upstream.registry_sha256, digest,
                    "merged base registry hash must equal the current 2.4.1 registry"
                );
                assert!(
                    base.rows.iter().any(|row| row.owner == "I15"),
                    "2.4.1 base requires merged I15 rows or the I15 overlay"
                );
                assert!(
                    base.rows.iter().any(|row| row.owner == "I16"),
                    "2.4.1 base requires merged I16 rows or the I16 overlay"
                );
                assert!(
                    base.rows.iter().any(|row| row.owner == "I17"),
                    "2.4.1 base requires merged I17 rows or the I17 overlay"
                );
                assert!(
                    base.rows.iter().any(|row| row.owner == "I18"),
                    "2.4.1 base requires merged I18 rows or the I18 overlay"
                );
                assert!(
                    base.rows.iter().any(|row| row.owner == "I19"),
                    "2.4.1 base requires merged I19 rows or the I19 overlay"
                );
            }
            "2.3.0" => panic!("2.4.1 base requires the merged I14 rows; I14 overlay is missing"),
            version => panic!("unexpected ledger upstream version {version}"),
        }
    }

    let dispositions = [
        "implemented-pass",
        "implemented-divergence",
        "approved-safety-divergence",
        "not-required-1.0",
    ];
    let baseline: Baseline = serde_json::from_str(&read(
        &contract_dir(&root, I13_NAME).join("nested-registry-baseline.json"),
    ))
    .expect("baseline schema");
    assert_eq!(baseline.schema_version, 1, "baseline schema_version");
    assert_eq!(
        baseline.surfaces.len(),
        BASELINE_COUNT,
        "pre-I13 baseline surface count changed"
    );
    assert_eq!(
        baseline_hash(&baseline),
        BASELINE_SHA,
        "pre-I13 baseline surface hash changed"
    );
    let baseline_keys: BTreeSet<String> = baseline
        .surfaces
        .iter()
        .map(|surface| surface.surface_key.clone())
        .collect();
    assert_eq!(
        baseline_keys.len(),
        baseline.surfaces.len(),
        "duplicate baseline surface"
    );

    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut covered_registry = BTreeSet::new();
    let mut covered_matrix = BTreeMap::new();
    let mut covered_requirements = BTreeMap::new();
    let mut row_probes: BTreeMap<String, Probe> = BTreeMap::new();
    let base_ids: BTreeSet<String> = rows
        .iter()
        .filter(|row| row.owner == "I9")
        .map(|row| row.id.clone())
        .collect();
    let mut superseded: BTreeMap<String, String> = BTreeMap::new();
    let mut superseded_probe_ids: BTreeSet<String> = BTreeSet::new();

    for row in &rows {
        assert!(!row.id.is_empty(), "row id must not be empty");
        assert!(ids.insert(row.id.clone()), "duplicate row id {}", row.id);
        assert!(
            keys.insert(row.surface_key.clone()),
            "duplicate surface_key {}",
            row.surface_key
        );
        validate_surface_key(&row.surface_key, &row.kind);
        assert!(
            dispositions.contains(&row.disposition.as_str()),
            "row {} has invalid disposition {:?}",
            row.id,
            row.disposition
        );
        if row.disposition.contains("divergence") {
            assert!(
                row.decision
                    .as_deref()
                    .is_some_and(|value| !value.is_empty()),
                "divergent row {} must name a decision",
                row.id
            );
        }
        let family = row_family(row).unwrap_or_else(|error| panic!("{error}"));
        let matrix = match family {
            "I9" => &i9_matrix,
            "I13" => &i13_matrix,
            "I14" => &i14_matrix,
            "I15" => &i15_matrix,
            "I16" => &i16_matrix,
            "I17" => &i17_matrix,
            "I18" => &i18_matrix,
            "I19" => &i19_matrix,
            other => panic!("unknown family {other}"),
        };
        let requirements = match family {
            "I9" => &i9_requirements,
            "I13" => &i13_requirements,
            "I14" => &i14_requirements,
            "I15" => &i15_requirements,
            "I16" => &i16_requirements,
            "I17" => &i17_requirements,
            "I18" => &i18_requirements,
            "I19" => &i19_requirements,
            other => panic!("unknown family {other}"),
        };
        assert!(
            matrix.contains(&row.matrix),
            "row {} references unknown {family} matrix row {}",
            row.id,
            row.matrix
        );
        assert!(
            row.matrix.starts_with(&format!("{family}-")),
            "row {} mixes matrix families",
            row.id
        );
        covered_matrix
            .entry(family.to_owned())
            .or_insert_with(BTreeSet::new)
            .insert(row.matrix.clone());
        assert!(
            requirements.contains(&row.requirement),
            "row {} references unknown {family} requirement {}",
            row.id,
            row.requirement
        );
        assert!(
            row.requirement.starts_with(&format!("{family}-")),
            "row {} mixes requirement families",
            row.id
        );
        covered_requirements
            .entry(family.to_owned())
            .or_insert_with(BTreeSet::new)
            .insert(row.requirement.clone());
        assert!(
            !row.source.trim().is_empty(),
            "row {} has an empty source",
            row.id
        );
        assert!(
            !row.evidence.trim().is_empty(),
            "row {} has an empty evidence locator",
            row.id
        );

        let requires_probe = matches!(
            row.kind.as_str(),
            "default" | "env" | "json" | "exit" | "effect"
        );
        if requires_probe {
            assert!(
                row.probe.is_some() ^ row.human_review.is_some(),
                "row {} must carry exactly one probe or human_review",
                row.id
            );
        }
        if let Some(review) = &row.human_review {
            validate_review_locator(&root, row, review);
        }
        if let Some(probe) = &row.probe {
            let probe_id = row
                .evidence
                .strip_prefix("probe:")
                .unwrap_or_else(|| panic!("row {} probe evidence must be probe:<id>", row.id));
            assert!(
                row_probes
                    .insert(probe_id.to_owned(), probe.clone())
                    .is_none(),
                "duplicate probe id {probe_id}"
            );
        }

        if matches!(row.kind.as_str(), "command" | "flag" | "subcommand") {
            if let Some(expected_kind) = registry.get(&row.surface_key) {
                assert_eq!(
                    expected_kind, &row.kind,
                    "row {} kind disagrees with the registry",
                    row.id
                );
                covered_registry.insert(row.surface_key.clone());
            } else {
                assert!(
                    row.source.starts_with("native "),
                    "orphan registry surface_key {}",
                    row.surface_key
                );
            }
        }
    }

    let _ = &base_ids;
    for row in &rows {
        let Some(target) = &row.supersedes else {
            continue;
        };
        assert!(
            matches!(
                row.owner.as_str(),
                "I13" | "I14" | "I15" | "I16" | "I17" | "I18" | "I19"
            ),
            "only I13/I14/I15/I16/I17/I18/I19 rows may supersede"
        );
        let target_row = rows
            .iter()
            .find(|candidate| &candidate.id == target)
            .unwrap_or_else(|| panic!("row {} supersedes unknown row {target}", row.id));
        let target_requires_probe = matches!(
            target_row.kind.as_str(),
            "default" | "env" | "json" | "exit" | "effect"
        );
        if target_requires_probe {
            assert!(
                target_row.probe.is_some() ^ target_row.human_review.is_some(),
                "row {} supersedes a probe-required row without exactly one probe or human_review",
                row.id
            );
        } else {
            assert!(
                matches!(target_row.kind.as_str(), "command" | "flag" | "subcommand"),
                "row {} supersedes an unknown target kind {}",
                row.id,
                target_row.kind
            );
            assert!(
                !target_row.evidence.trim().is_empty(),
                "row {} supersedes a non-probe row without evidence",
                row.id
            );
        }
        assert!(
            family_rank(row_family(target_row).unwrap()) < family_rank(row_family(row).unwrap()),
            "row {} supersedes a row in the same or later family (self/forward/cycle): {}",
            row.id,
            target
        );
        assert!(
            superseded.insert(target.clone(), row.id.clone()).is_none(),
            "row {target} is superseded more than once"
        );
        if target_row.probe.is_some() {
            let probe_id = target_row
                .evidence
                .strip_prefix("probe:")
                .unwrap_or_else(|| {
                    panic!(
                        "superseded probe row {} evidence must be probe:<id>",
                        target_row.id
                    )
                });
            superseded_probe_ids.insert(probe_id.to_owned());
        }
    }

    let missing_registry = missing_surfaces(&covered_registry, &registry);
    for family in ["I9", "I13", "I14", "I15", "I16", "I17", "I18", "I19"] {
        let matrix = match family {
            "I9" => &i9_matrix,
            "I13" => &i13_matrix,
            "I14" => &i14_matrix,
            "I15" => &i15_matrix,
            "I16" => &i16_matrix,
            "I17" => &i17_matrix,
            "I18" => &i18_matrix,
            "I19" => &i19_matrix,
            _ => unreachable!(),
        };
        let covered = covered_matrix.get(family).cloned().unwrap_or_default();
        let missing: Vec<&String> = matrix.iter().filter(|id| !covered.contains(*id)).collect();
        assert!(
            missing.is_empty(),
            "G-PARITY: {} {family} matrix rows are unreferenced: {missing:?}",
            missing.len()
        );
    }
    for (family, requirements) in [
        ("I13", &i13_requirements),
        ("I14", &i14_requirements),
        ("I15", &i15_requirements),
        ("I16", &i16_requirements),
        ("I17", &i17_requirements),
        ("I18", &i18_requirements),
        ("I19", &i19_requirements),
    ] {
        let covered = covered_requirements
            .get(family)
            .cloned()
            .unwrap_or_default();
        let missing: Vec<&String> = requirements
            .iter()
            .filter(|id| !covered.contains(*id))
            .collect();
        assert!(
            missing.is_empty(),
            "{family} requirements without a ledger row: {missing:?}"
        );
    }
    for key in LIFECYCLE_SURFACES {
        assert!(
            covered_registry.contains(key),
            "lifecycle surface {key} must be ledger-covered"
        );
    }
    lifecycle_disposition_problem(&rows).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(i13_matrix.len(), 43, "I13 matrix row count changed");
    assert_eq!(i13_requirements.len(), 15, "I13 requirement count changed");
    assert_eq!(i14_matrix.len(), 60, "I14 matrix row count changed");
    assert_eq!(i14_requirements.len(), 15, "I14 requirement count changed");
    assert_eq!(i15_matrix.len(), 11, "I15 matrix row count changed");
    assert_eq!(i15_requirements.len(), 9, "I15 requirement count changed");
    assert_eq!(i16_matrix.len(), 10, "I16 matrix row count changed");
    assert_eq!(i16_requirements.len(), 4, "I16 requirement count changed");
    assert_eq!(i17_matrix.len(), 11, "I17 matrix row count changed");
    assert_eq!(i17_requirements.len(), 7, "I17 requirement count changed");
    assert_eq!(
        i9_matrix.len()
            + i13_matrix.len()
            + i14_matrix.len()
            + i15_matrix.len()
            + i16_matrix.len()
            + i17_matrix.len(),
        376,
        "pre-merge matrix row total changed"
    );
    assert_eq!(i18_matrix.len(), 12, "I18 matrix row count changed");
    assert_eq!(i18_requirements.len(), 7, "I18 requirement count changed");
    assert_eq!(i19_matrix.len(), 7, "I19 matrix row count changed");
    assert_eq!(i19_requirements.len(), 5, "I19 requirement count changed");
    assert_eq!(
        i9_matrix.len()
            + i13_matrix.len()
            + i14_matrix.len()
            + i15_matrix.len()
            + i16_matrix.len()
            + i17_matrix.len()
            + i18_matrix.len(),
        388,
        "pre-I19 matrix row total changed"
    );
    for key in &baseline_keys {
        assert!(
            registry.contains_key(key),
            "baseline surface {key} is absent from the current registry"
        );
    }

    let manifest: Manifest =
        serde_json::from_str(&read(&root.join(PROBES_REL))).expect("probe manifest schema");
    assert_eq!(manifest.schema_version, 1, "manifest schema_version");
    let mut manifest_ids = BTreeSet::new();
    for entry in &manifest.probes {
        assert!(
            manifest_ids.insert(entry.id.clone()),
            "duplicate manifest probe {}",
            entry.id
        );
        let recorded = row_probes
            .get(&entry.id)
            .unwrap_or_else(|| panic!("manifest probe {} has no ledger row", entry.id));
        assert_eq!(
            recorded,
            &Probe {
                fixture: entry.fixture.clone(),
                argv: entry.argv.clone(),
                expect: entry.expect.clone(),
            },
            "manifest probe {} disagrees with the ledger row",
            entry.id
        );
    }
    for probe_id in row_probes.keys() {
        assert!(
            manifest_ids.contains(probe_id),
            "ledger probe {probe_id} is missing from the manifest"
        );
    }
    for (probe_id, probe) in &row_probes {
        if superseded_probe_ids.contains(probe_id) {
            continue;
        }
        run_probe(probe_id, probe);
    }

    if strict() {
        assert_eq!(
            missing_registry, baseline_keys,
            "G-PARITY: uncovered registry surfaces must equal the explicit pre-I13 baseline"
        );
    } else {
        eprintln!(
            "parity coverage: {} ledger rows, {} registry surfaces, {} missing ({} baseline); I13 matrix {} rows; I14 matrix {} rows; I15 matrix {} rows; I16 matrix {} rows; I17 matrix {} rows; I18 matrix {} rows; I19 matrix {} rows",
            rows.len(),
            registry.len(),
            missing_registry.len(),
            baseline_keys.len(),
            i13_matrix.len(),
            i14_matrix.len(),
            i15_matrix.len(),
            i16_matrix.len(),
            i17_matrix.len(),
            i18_matrix.len(),
            i19_matrix.len()
        );
        if !missing_registry.is_empty() {
            let extra: Vec<&String> = missing_registry
                .difference(&baseline_keys)
                .take(12)
                .collect();
            if !extra.is_empty() {
                eprintln!("missing registry surfaces outside the baseline (first 12): {extra:?}");
            }
        }
    }
}

#[test]
fn registry_flattening_includes_nested_lifecycle_flags() {
    let registry = registry_keys(&read(&root().join(REGISTRY_REL)));
    assert_eq!(
        registry.get("lifecycle").map(String::as_str),
        Some("command")
    );
    assert_eq!(
        registry.get("lifecycle actions").map(String::as_str),
        Some("subcommand")
    );
    for flag in ["--at", "--json", "--store"] {
        assert_eq!(
            registry
                .get(&format!("lifecycle actions {flag}"))
                .map(String::as_str),
            Some("flag")
        );
    }
}

#[test]
fn baseline_excludes_lifecycle_and_any_new_missing_surface_is_visible() {
    let root = root();
    let baseline: Baseline = serde_json::from_str(&read(
        &contract_dir(&root, I13_NAME).join("nested-registry-baseline.json"),
    ))
    .expect("baseline schema");
    let baseline_keys: BTreeSet<String> = baseline
        .surfaces
        .iter()
        .map(|surface| surface.surface_key.clone())
        .collect();
    for surface in &baseline.surfaces {
        assert!(
            !surface.reason.trim().is_empty(),
            "baseline surface {} needs a reason",
            surface.surface_key
        );
    }
    for key in [
        "lifecycle",
        "lifecycle actions",
        "lifecycle actions --at",
        "lifecycle actions --json",
        "lifecycle actions --store",
    ] {
        assert!(
            !baseline_keys.contains(key),
            "baseline must not excuse {key}"
        );
    }
    let registry = registry_keys(&read(&root.join(REGISTRY_REL)));
    for surface in &baseline.surfaces {
        assert_eq!(
            registry.get(&surface.surface_key).map(String::as_str),
            Some(surface.kind.as_str()),
            "baseline kind mismatch for {}",
            surface.surface_key
        );
    }
    let mut covered: BTreeSet<String> = registry.keys().cloned().collect();
    covered.remove("lifecycle actions --json");
    let missing = missing_surfaces(&covered, &registry);
    assert_eq!(
        missing,
        BTreeSet::from(["lifecycle actions --json".to_owned()]),
        "a missing lifecycle surface must surface as uncovered, not be hidden by the baseline"
    );
}

#[test]
fn wrong_family_row_is_rejected() {
    let row = Row {
        id: "I13-FAKE".to_owned(),
        surface_key: "fake".to_owned(),
        kind: "effect".to_owned(),
        matrix: "I9-A-01".to_owned(),
        disposition: "implemented-pass".to_owned(),
        requirement: "I9-R1".to_owned(),
        source: "test".to_owned(),
        evidence: "test".to_owned(),
        probe: None,
        human_review: None,
        owner: "I9".to_owned(),
        decision: None,
        supersedes: None,
    };
    assert!(row_family(&row).is_err(), "I13 id with I9 family must fail");
    let mut mixed = row.clone();
    mixed.id = "MX-1".to_owned();
    mixed.matrix = "I13-A-01".to_owned();
    mixed.requirement = "I9-R1".to_owned();
    mixed.owner = "I13".to_owned();
    assert!(
        row_family(&mixed).is_err(),
        "mixed matrix/requirement must fail"
    );
    let from_row = row.clone();
    let mut i15 = row;
    i15.id = "I15-TEST".to_owned();
    i15.matrix = "I15-DOC-01".to_owned();
    i15.requirement = "I15-R6".to_owned();
    i15.owner = "I15".to_owned();
    assert_eq!(row_family(&i15).unwrap(), "I15");
    i15.matrix = "I14-UPD-01".to_owned();
    assert!(row_family(&i15).is_err());
    let mut i16 = Row {
        id: "I16-TEST".to_owned(),
        matrix: "I16-PRESET-01".to_owned(),
        requirement: "I16-R1".to_owned(),
        owner: "I16".to_owned(),
        ..from_row.clone()
    };
    assert_eq!(row_family(&i16).unwrap(), "I16");
    i16.requirement = "I15-R1".to_owned();
    assert!(row_family(&i16).is_err());
    let mut i17 = Row {
        id: "I17-TEST".to_owned(),
        matrix: "I17-SKILLS-01".to_owned(),
        requirement: "I17-R1".to_owned(),
        owner: "I17".to_owned(),
        ..from_row.clone()
    };
    assert_eq!(row_family(&i17).unwrap(), "I17");
    i17.matrix = "I16-PRESET-01".to_owned();
    assert!(row_family(&i17).is_err());
    let mut i18 = Row {
        id: "I18-TEST".to_owned(),
        matrix: "I18-TELEMETRY-01".to_owned(),
        requirement: "I18-R1".to_owned(),
        owner: "I18".to_owned(),
        ..from_row.clone()
    };
    assert_eq!(row_family(&i18).unwrap(), "I18");
    i18.matrix = "I17-SKILLS-01".to_owned();
    assert!(row_family(&i18).is_err());
    let mut i19 = Row {
        id: "I19-TEST-01".to_owned(),
        matrix: "I19-CMD-01".to_owned(),
        requirement: "I19-R1".to_owned(),
        owner: "I19".to_owned(),
        ..from_row.clone()
    };
    assert_eq!(row_family(&i19).unwrap(), "I19");
    i19.matrix = "I18-CONFIG-01".to_owned();
    assert!(row_family(&i19).is_err());
}

#[test]
fn lifecycle_surfaces_must_be_implemented_pass() {
    let mut rows = Vec::new();
    for key in LIFECYCLE_SURFACES {
        rows.push(Row {
            id: format!("ROW-{key}"),
            surface_key: key.to_owned(),
            kind: if key.contains(" --") {
                "flag".to_owned()
            } else if key == "lifecycle actions" {
                "subcommand".to_owned()
            } else {
                "command".to_owned()
            },
            matrix: "I13-LIFE-06".to_owned(),
            disposition: "implemented-pass".to_owned(),
            requirement: "I13-R7".to_owned(),
            source: "test".to_owned(),
            evidence: "test".to_owned(),
            probe: None,
            human_review: None,
            owner: "I13".to_owned(),
            decision: None,
            supersedes: None,
        });
    }
    assert!(lifecycle_disposition_problem(&rows).is_ok());
    rows[2].disposition = "implemented-divergence".to_owned();
    rows[2].decision = Some("I13-D-TEST".to_owned());
    assert!(lifecycle_disposition_problem(&rows).is_err());
}
