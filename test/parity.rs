//! Parity ledger inventory and probe check (I9 S1).
//!
//! The default run validates the ledger, the pinned registry hash, the matrix
//! and requirement cross-references, the probe manifest and every recorded
//! probe. It also reports the registry surfaces that are not yet in the ledger.
//! G-PARITY runs the same test with `PENTAPRO_PARITY_STRICT=1`, which turns any
//! missing surface or unreferenced matrix row into a failure.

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
const ACTIVE_LEDGER_REL: &str = "pentapro/changes/engine-full-parity/parity-ledger.json";
const CONSOLIDATED_LEDGER_REL: &str = "pentapro/proof/parity-ledger.json";
const PROBES_REL: &str = "pentapro/proof/parity-probes.json";
const MATRIX_REL: &str = "pentapro/changes/archive/2026-12-10_engine-full-parity/oracle-matrix.md";
const PRODUCT_REL: &str = "pentapro/changes/archive/2026-12-10_engine-full-parity/product.md";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    schema_version: u32,
    upstream: Upstream,
    rows: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Upstream {
    name: String,
    version: String,
    commit: String,
    registry_sha256: String,
}

#[derive(Debug, Deserialize)]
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

#[derive(Debug, Deserialize)]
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

fn matrix_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^\|\s*(I9-[A-Z]+-\d+)\s*\|").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .filter(|id| !id.starts_with("I9-D-") && !id.starts_with("I9-DEF-"))
        .collect()
}

fn requirement_ids(text: &str) -> BTreeSet<String> {
    let pattern = Regex::new(r"(?m)^###\s+(I9-R\d+)\b").unwrap();
    pattern
        .captures_iter(text)
        .map(|capture| capture[1].to_owned())
        .collect()
}

fn registry_keys(text: &str) -> BTreeMap<String, &'static str> {
    let value: serde_json::Value = serde_json::from_str(text).expect("registry is valid JSON");
    let commands = value.as_array().expect("registry is an array");
    let mut keys = BTreeMap::new();
    for command in commands {
        let name = command["name"].as_str().expect("command name");
        keys.insert(name.to_owned(), "command");
        if let Some(flags) = command["flags"].as_array() {
            for flag in flags {
                let flag = flag["name"].as_str().expect("flag name");
                keys.insert(format!("{name} --{flag}"), "flag");
            }
        }
    }
    keys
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
        "effect" => format!("^{command}#effect:[a-z0-9-]+$"),
        other => panic!("unknown row kind {other:?} for {key}"),
    };
    assert!(
        Regex::new(&pattern).unwrap().is_match(key),
        "surface_key {key:?} does not match the canonical {kind} grammar"
    );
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
        "probe {id}: only the empty fixture is defined in S1"
    );
    let temp = Temp::new();
    let output = Command::new(env!("CARGO_BIN_EXE_pentapro"))
        .current_dir(&temp.dir)
        .env("HOME", temp.dir.join("home"))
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

#[test]
fn parity_ledger_matches_the_pinned_inventory() {
    let root = root();
    let active = root.join(ACTIVE_LEDGER_REL);
    let consolidated = root.join(CONSOLIDATED_LEDGER_REL);
    assert!(
        !(active.exists() && consolidated.exists()),
        "parity ledger exists in both the active-change and consolidated paths"
    );
    let ledger_path = if consolidated.exists() {
        consolidated
    } else {
        assert!(
            active.exists(),
            "parity ledger is missing from both canonical paths"
        );
        active
    };

    let ledger: Ledger =
        serde_json::from_str(&read(&ledger_path)).expect("parity ledger has the strict schema");
    assert_eq!(ledger.schema_version, 1, "ledger schema_version");
    assert_eq!(ledger.upstream.name, "openspec", "upstream name");
    assert_eq!(ledger.upstream.version, "2.2.0", "upstream version");
    assert_eq!(
        ledger.upstream.commit, "f1cd852f4edce22b8df9548a4df889172ca8ff25",
        "upstream commit"
    );

    let registry_text = read(&root.join(REGISTRY_REL));
    let digest = format!("{:x}", Sha256::digest(registry_text.as_bytes()));
    assert_eq!(
        digest, ledger.upstream.registry_sha256,
        "registry SHA-256 differs from the pinned ledger upstream hash"
    );

    let matrix = read(&root.join(MATRIX_REL));
    let products = read(&root.join(PRODUCT_REL));
    let matrix = matrix_ids(&matrix);
    let requirements = requirement_ids(&products);
    let registry = registry_keys(&registry_text);

    let dispositions = [
        "implemented-pass",
        "implemented-divergence",
        "approved-safety-divergence",
        "not-required-1.0",
    ];
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    let mut covered_matrix = BTreeSet::new();
    let mut covered_registry = BTreeSet::new();
    let mut row_probes: BTreeMap<String, Probe> = BTreeMap::new();

    for row in &ledger.rows {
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
        assert!(
            matrix.contains(&row.matrix),
            "row {} references unknown matrix row {}",
            row.id,
            row.matrix
        );
        covered_matrix.insert(row.matrix.clone());
        assert!(
            requirements.contains(&row.requirement),
            "row {} references unknown requirement {}",
            row.id,
            row.requirement
        );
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
        assert_eq!(row.owner, "I9", "row {} owner", row.id);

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
            assert!(
                !review.reviewer.trim().is_empty(),
                "row {} reviewer",
                row.id
            );
            assert!(!review.reason.trim().is_empty(), "row {} reason", row.id);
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

        if matches!(row.kind.as_str(), "command" | "flag") {
            if let Some(expected_kind) = registry.get(&row.surface_key) {
                assert_eq!(
                    *expected_kind, row.kind,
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
        } else if row.kind == "subcommand" {
            let parent = row.surface_key.split_whitespace().next().unwrap_or("");
            assert!(
                registry.contains_key(parent),
                "subcommand row {} has unknown parent {parent}",
                row.id
            );
        }
    }

    let missing_registry: Vec<&String> = registry
        .keys()
        .filter(|key| !covered_registry.contains(*key))
        .collect();
    let missing_matrix: Vec<&String> = matrix
        .iter()
        .filter(|id| !covered_matrix.contains(*id))
        .collect();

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
        run_probe(probe_id, probe);
    }

    let strict_mode = strict();
    if strict_mode {
        assert!(
            missing_registry.is_empty(),
            "G-PARITY: {} registry surfaces are missing from the ledger: {:?}",
            missing_registry.len(),
            missing_registry
        );
        assert!(
            missing_matrix.is_empty(),
            "G-PARITY: {} matrix rows are not referenced by the ledger: {:?}",
            missing_matrix.len(),
            missing_matrix
        );
    } else {
        eprintln!(
            "parity coverage: {} ledger rows, {} registry surfaces, {} missing; {} matrix rows, {} unreferenced (strict: PENTAPRO_PARITY_STRICT=1)",
            ledger.rows.len(),
            registry.len(),
            missing_registry.len(),
            matrix.len(),
            missing_matrix.len()
        );
        if !missing_registry.is_empty() {
            let preview: Vec<&&String> = missing_registry.iter().take(12).collect();
            eprintln!("missing registry surfaces (first 12): {preview:?}");
        }
    }
}
