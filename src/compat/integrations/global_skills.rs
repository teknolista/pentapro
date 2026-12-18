//! Global skill scope for OpenSpec 2.4.1: the pinned `skills` 1.9.1 agent
//! table, machine-wide install/refresh/removal, lock files and change
//! classification, and the machine install lock.

use serde::Serialize;
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::{
    HostEnv, OPENSPEC_TARGET_VERSION, Platform, assets, catalog,
    plan::PlanAction,
    skills::{ALL_WORKFLOWS, ROUTER_WORKFLOW},
};

pub const GLOBAL_LOCK_FILE: &str = "global-skills.lock";
pub const LOCK_WAIT: Duration = Duration::from_secs(60);
pub const LOCK_STALE: Duration = Duration::from_secs(10 * 60);
pub const LOCK_RETRY: Duration = Duration::from_millis(200);

pub const GLOBAL_WARNING_HEADER: &str =
    "These files are shared across projects. They contain edits or could not be verified:";
pub const GLOBAL_KEPT_PREFIX: &str = "Global skills were left unchanged. ";
pub const GLOBAL_KEPT_MOVES: &str = "This project kept its own skills. ";
pub const GLOBAL_KEPT_SUFFIX: &str =
    "Save your edits outside the listed skill folders before retrying.";
pub const GLOBAL_KEPT_NONINTERACTIVE_SUFFIX: &str =
    " To review the changes, run again in a terminal without --tools. Use --force to discard them.";
pub const GLOBAL_APPROVE_PROMPT: &str =
    "Discard these changes and update the global skills? [y/N] ";
pub const GLOBAL_LOCK_TIMEOUT_PREFIX: &str = "Another openspec run is still changing the skills for this machine. Run this again when it has finished. If no other run is going, delete ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalSkillsError {
    pub code: &'static str,
    pub message: String,
}

impl GlobalSkillsError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GlobalDirSpec {
    Null,
    Shared,
    Home(&'static str),
    ConfigHome(&'static str),
    ClaudeHome,
    AutohandHome,
    GrokHome,
    HermesHome,
    VibeHome,
    ReasonixHome,
    Openclaw,
    UniversalRaw,
}

#[derive(Debug, Clone, Copy)]
pub struct InstallerAgent {
    pub id: &'static str,
    pub skills_dir: &'static str,
    global: GlobalDirSpec,
}

impl InstallerAgent {
    pub fn universal(&self) -> bool {
        self.skills_dir == ".agents/skills"
    }

    pub fn global_reads_canonical(&self) -> bool {
        self.universal() && !matches!(self.id, "antigravity" | "antigravity-cli")
    }

    pub fn supports_global(&self) -> bool {
        !matches!(self.global, GlobalDirSpec::Null)
    }

    pub fn project_skills_dir(&self) -> &'static str {
        self.skills_dir
    }
}

macro_rules! agent {
    ($id:expr, $dir:expr, $global:expr) => {
        InstallerAgent {
            id: $id,
            skills_dir: $dir,
            global: $global,
        }
    };
}

/// Pinned `skills` 1.9.1 `agents` key order and table (79 rows).
pub static INSTALLER_AGENTS: &[InstallerAgent] = &[
    agent!(
        "aider-desk",
        ".aider-desk/skills",
        GlobalDirSpec::Home(".aider-desk/skills")
    ),
    agent!(
        "amp",
        ".agents/skills",
        GlobalDirSpec::ConfigHome("agents/skills")
    ),
    agent!(
        "antigravity",
        ".agents/skills",
        GlobalDirSpec::Home(".gemini/config/skills")
    ),
    agent!(
        "antigravity-cli",
        ".agents/skills",
        GlobalDirSpec::Home(".gemini/config/skills")
    ),
    agent!(
        "astrbot",
        "data/skills",
        GlobalDirSpec::Home(".astrbot/data/skills")
    ),
    agent!(
        "autohand-code",
        ".autohand/skills",
        GlobalDirSpec::AutohandHome
    ),
    agent!(
        "augment",
        ".augment/skills",
        GlobalDirSpec::Home(".augment/skills")
    ),
    agent!("bob", ".bob/skills", GlobalDirSpec::Home(".bob/skills")),
    agent!("claude-code", ".claude/skills", GlobalDirSpec::ClaudeHome),
    agent!("openclaw", "skills", GlobalDirSpec::Openclaw),
    agent!("cline", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "codearts-agent",
        ".codeartsdoer/skills",
        GlobalDirSpec::Home(".codeartsdoer/skills")
    ),
    agent!(
        "codebuddy",
        ".codebuddy/skills",
        GlobalDirSpec::Home(".codebuddy/skills")
    ),
    agent!(
        "codemaker",
        ".codemaker/skills",
        GlobalDirSpec::Home(".codemaker/skills")
    ),
    agent!(
        "codestudio",
        ".codestudio/skills",
        GlobalDirSpec::Home(".codestudio/skills")
    ),
    agent!("codex", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "command-code",
        ".commandcode/skills",
        GlobalDirSpec::Home(".commandcode/skills")
    ),
    agent!(
        "continue",
        ".continue/skills",
        GlobalDirSpec::Home(".continue/skills")
    ),
    agent!(
        "cortex",
        ".cortex/skills",
        GlobalDirSpec::Home(".snowflake/cortex/skills")
    ),
    agent!(
        "crush",
        ".crush/skills",
        GlobalDirSpec::Home(".config/crush/skills")
    ),
    agent!(
        "cursor",
        ".agents/skills",
        GlobalDirSpec::Home(".cursor/skills")
    ),
    agent!(
        "deepagents",
        ".agents/skills",
        GlobalDirSpec::Home(".deepagents/agent/skills")
    ),
    agent!(
        "devin",
        ".devin/skills",
        GlobalDirSpec::ConfigHome("devin/skills")
    ),
    agent!("dexto", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "droid",
        ".agents/skills",
        GlobalDirSpec::Home(".factory/skills")
    ),
    agent!("eve", "agent/skills", GlobalDirSpec::Null),
    agent!(
        "firebender",
        ".agents/skills",
        GlobalDirSpec::Home(".firebender/skills")
    ),
    agent!(
        "forgecode",
        ".forge/skills",
        GlobalDirSpec::Home(".forge/skills")
    ),
    agent!("fx", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "gemini-cli",
        ".agents/skills",
        GlobalDirSpec::Home(".gemini/skills")
    ),
    agent!(
        "github-copilot",
        ".agents/skills",
        GlobalDirSpec::Home(".copilot/skills")
    ),
    agent!(
        "goose",
        ".goose/skills",
        GlobalDirSpec::ConfigHome("goose/skills")
    ),
    agent!("grok", ".grok/skills", GlobalDirSpec::GrokHome),
    agent!("hermes-agent", ".hermes/skills", GlobalDirSpec::HermesHome),
    agent!(
        "inference-sh",
        ".inferencesh/skills",
        GlobalDirSpec::Home(".inferencesh/skills")
    ),
    agent!("jazz", ".jazz/skills", GlobalDirSpec::Home(".jazz/skills")),
    agent!(
        "junie",
        ".junie/skills",
        GlobalDirSpec::Home(".junie/skills")
    ),
    agent!(
        "iflow-cli",
        ".iflow/skills",
        GlobalDirSpec::Home(".iflow/skills")
    ),
    agent!(
        "kilo",
        ".agents/skills",
        GlobalDirSpec::Home(".kilo/skills")
    ),
    agent!(
        "kimchi",
        ".kimchi/skills",
        GlobalDirSpec::Home(".config/kimchi/harness/skills")
    ),
    agent!("kimi-code-cli", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "kiro-cli",
        ".kiro/skills",
        GlobalDirSpec::Home(".kiro/skills")
    ),
    agent!("kode", ".kode/skills", GlobalDirSpec::Home(".kode/skills")),
    agent!(
        "lingma",
        ".lingma/skills",
        GlobalDirSpec::Home(".lingma/skills")
    ),
    agent!("loaf", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "mcpjam",
        ".mcpjam/skills",
        GlobalDirSpec::Home(".mcpjam/skills")
    ),
    agent!(
        "minimax-code",
        ".minimax/skills",
        GlobalDirSpec::Home(".minimax/skills")
    ),
    agent!("mistral-vibe", ".vibe/skills", GlobalDirSpec::VibeHome),
    agent!(
        "moxby",
        ".moxby/skills",
        GlobalDirSpec::Home(".moxby/skills")
    ),
    agent!("mux", ".mux/skills", GlobalDirSpec::Home(".mux/skills")),
    agent!(
        "opencode",
        ".agents/skills",
        GlobalDirSpec::ConfigHome("opencode/skills")
    ),
    agent!(
        "openhands",
        ".openhands/skills",
        GlobalDirSpec::Home(".openhands/skills")
    ),
    agent!("ona", ".ona/skills", GlobalDirSpec::Home(".ona/skills")),
    agent!("pi", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "posit-assistant",
        ".posit/assistant/skills",
        GlobalDirSpec::Home(".posit/assistant/skills")
    ),
    agent!(
        "qoder",
        ".qoder/skills",
        GlobalDirSpec::Home(".qoder/skills")
    ),
    agent!(
        "qoder-cn",
        ".qoder/skills",
        GlobalDirSpec::Home(".qoder-cn/skills")
    ),
    agent!(
        "qwen-code",
        ".qwen/skills",
        GlobalDirSpec::Home(".qwen/skills")
    ),
    agent!(
        "replit",
        ".agents/skills",
        GlobalDirSpec::ConfigHome("agents/skills")
    ),
    agent!("reasonix", ".reasonix/skills", GlobalDirSpec::ReasonixHome),
    agent!(
        "rovodev",
        ".rovodev/skills",
        GlobalDirSpec::Home(".rovodev/skills")
    ),
    agent!("roo", ".roo/skills", GlobalDirSpec::Home(".roo/skills")),
    agent!("sarvam-code", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "tabnine-cli",
        ".tabnine/agent/skills",
        GlobalDirSpec::Home(".tabnine/agent/skills")
    ),
    agent!(
        "terramind",
        ".terramind/skills",
        GlobalDirSpec::Home(".terramind/skills")
    ),
    agent!(
        "tinycloud",
        ".tinycloud/skills",
        GlobalDirSpec::Home(".tinycloud/skills")
    ),
    agent!("trae", ".trae/skills", GlobalDirSpec::Home(".trae/skills")),
    agent!(
        "trae-cn",
        ".trae/skills",
        GlobalDirSpec::Home(".trae-cn/skills")
    ),
    agent!("warp", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "windsurf",
        ".windsurf/skills",
        GlobalDirSpec::Home(".codeium/windsurf/skills")
    ),
    agent!("zed", ".agents/skills", GlobalDirSpec::Shared),
    agent!(
        "zcode",
        ".zcode/skills",
        GlobalDirSpec::Home(".zcode/skills")
    ),
    agent!(
        "zencoder",
        ".zencoder/skills",
        GlobalDirSpec::Home(".zencoder/skills")
    ),
    agent!(
        "zenflow",
        ".zencoder/skills",
        GlobalDirSpec::Home(".zencoder/skills")
    ),
    agent!(
        "neovate",
        ".neovate/skills",
        GlobalDirSpec::Home(".neovate/skills")
    ),
    agent!(
        "pochi",
        ".pochi/skills",
        GlobalDirSpec::Home(".pochi/skills")
    ),
    agent!("promptscript", ".agents/skills", GlobalDirSpec::Null),
    agent!("adal", ".adal/skills", GlobalDirSpec::Home(".adal/skills")),
    agent!("universal", ".agents/skills", GlobalDirSpec::UniversalRaw),
];

pub fn installer_agents() -> &'static [InstallerAgent] {
    INSTALLER_AGENTS
}

pub fn installer_agent(id: &str) -> Option<&'static InstallerAgent> {
    INSTALLER_AGENTS.iter().find(|agent| agent.id == id)
}

pub fn installer_agent_id_for_public(tool_id: &str) -> String {
    let resolved = catalog::resolve_alias(tool_id);
    if let Some(tool) = catalog::tool(&resolved) {
        if let Some(agent) = installer_agent(&tool.installer_id) {
            return agent.id.to_owned();
        }
        return "universal".to_owned();
    }
    if let Some(agent) = installer_agent(&resolved) {
        return agent.id.to_owned();
    }
    if let Some(agent) = installer_agent(tool_id) {
        return agent.id.to_owned();
    }
    "universal".to_owned()
}

pub fn supports_global_skills(tool_id: &str) -> bool {
    installer_agent(&installer_agent_id_for_public(tool_id))
        .map(InstallerAgent::supports_global)
        .unwrap_or(false)
}

fn home_dir(env: &HostEnv) -> Option<PathBuf> {
    env.home_dir().map(Path::to_path_buf)
}

fn configured_raw(value: &Option<PathBuf>) -> Option<PathBuf> {
    value
        .as_ref()
        .filter(|path| !path.as_os_str().is_empty())
        .cloned()
}

fn trimmed_path(value: &Option<PathBuf>) -> Option<PathBuf> {
    let path = value.as_ref()?;
    let text = path.to_string_lossy();
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| PathBuf::from(trimmed))
}

fn config_home(env: &HostEnv) -> Option<PathBuf> {
    configured_raw(&env.xdg_config_home).or_else(|| home_dir(env).map(|home| home.join(".config")))
}

fn claude_home(env: &HostEnv) -> Option<PathBuf> {
    trimmed_path(&env.claude_config_dir).or_else(|| home_dir(env).map(|home| home.join(".claude")))
}

fn autohand_home(env: &HostEnv) -> Option<PathBuf> {
    trimmed_path(&env.autohand_home).or_else(|| home_dir(env).map(|home| home.join(".autohand")))
}

fn grok_home(env: &HostEnv) -> Option<PathBuf> {
    trimmed_path(&env.grok_home).or_else(|| home_dir(env).map(|home| home.join(".grok")))
}

fn hermes_home(env: &HostEnv) -> Option<PathBuf> {
    trimmed_path(&env.hermes_home).or_else(|| home_dir(env).map(|home| home.join(".hermes")))
}

fn vibe_home(env: &HostEnv) -> Option<PathBuf> {
    trimmed_path(&env.vibe_home).or_else(|| home_dir(env).map(|home| home.join(".vibe")))
}

fn reasonix_home(env: &HostEnv) -> Option<PathBuf> {
    if let Some(value) = trimmed_path(&env.reasonix_home) {
        return Some(value);
    }
    if env.platform == Platform::Windows {
        if let Some(app_data) = trimmed_path(&env.app_data) {
            return Some(app_data.join("reasonix"));
        }
        return home_dir(env).map(|home| home.join("AppData").join("Roaming").join("reasonix"));
    }
    home_dir(env).map(|home| home.join(".reasonix"))
}

pub fn shared_skills_dir(env: &HostEnv) -> Option<PathBuf> {
    home_dir(env).map(|home| home.join(".agents").join("skills"))
}

/// The raw pinned `agent.globalSkillsDir` expression (including `universal`
/// resolving to `configHome/agents/skills`), never `None` for a null table cell
/// chain: `None` means either null or no home directory.
pub fn raw_global_skills_dir(env: &HostEnv, agent: &InstallerAgent) -> Option<PathBuf> {
    match agent.global {
        GlobalDirSpec::Null => None,
        GlobalDirSpec::Shared => shared_skills_dir(env),
        GlobalDirSpec::Home(relative) => home_dir(env).map(|home| join_relative(&home, relative)),
        GlobalDirSpec::ConfigHome(relative) => {
            config_home(env).map(|base| join_relative(&base, relative))
        }
        GlobalDirSpec::ClaudeHome => claude_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::AutohandHome => autohand_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::GrokHome => grok_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::HermesHome => hermes_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::VibeHome => vibe_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::ReasonixHome => reasonix_home(env).map(|home| home.join("skills")),
        GlobalDirSpec::Openclaw => home_dir(env).map(|home| {
            for (candidate, relative) in [
                (".openclaw", ".openclaw/skills"),
                (".clawdbot", ".clawdbot/skills"),
                (".moltbot", ".moltbot/skills"),
            ] {
                if home.join(candidate).exists() {
                    return join_relative(&home, relative);
                }
            }
            join_relative(&home, ".openclaw/skills")
        }),
        GlobalDirSpec::UniversalRaw => {
            config_home(env).map(|base| base.join("agents").join("skills"))
        }
    }
}

fn join_relative(base: &Path, relative: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for part in relative.split('/') {
        if !part.is_empty() {
            out.push(part);
        }
    }
    out
}

/// The base directory `skills` uses for an agent at global scope.
pub fn agent_global_base(env: &HostEnv, agent: &InstallerAgent) -> Option<PathBuf> {
    if agent.global_reads_canonical() {
        return shared_skills_dir(env);
    }
    if let Some(dir) = raw_global_skills_dir(env, agent) {
        return Some(dir);
    }
    if matches!(agent.global, GlobalDirSpec::Null) {
        return home_dir(env).map(|home| join_relative(&home, agent.skills_dir));
    }
    None
}

pub fn agent_global_install_path(
    env: &HostEnv,
    agent: &InstallerAgent,
    skill: &str,
) -> Option<PathBuf> {
    agent_global_base(env, agent).map(|base| base.join(skill))
}

/// Pinned `globalDirectories()` map insertion order.
pub fn global_directories(env: &HostEnv) -> Vec<(String, PathBuf)> {
    let Some(shared) = shared_skills_dir(env) else {
        return Vec::new();
    };
    let mut dirs = vec![("universal".to_owned(), shared)];
    for agent in INSTALLER_AGENTS {
        if (!agent.universal() || matches!(agent.id, "antigravity" | "antigravity-cli"))
            && agent.supports_global()
            && let Some(dir) = raw_global_skills_dir(env, agent)
        {
            dirs.push((agent.id.to_owned(), dir));
        }
    }
    dirs
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlobalSkillsSnapshot {
    pub skills: Vec<String>,
    pub agents: Vec<String>,
}

pub fn read_global_skills(env: &HostEnv) -> GlobalSkillsSnapshot {
    let mut agents = Vec::new();
    let mut skills: Vec<String> = Vec::new();
    for (agent, dir) in global_directories(env) {
        let mut matched = false;
        for name in catalog::skill_names() {
            if dir.join(name).join("SKILL.md").exists() {
                matched = true;
                if !skills.iter().any(|existing| existing == name) {
                    skills.push(name.clone());
                }
            }
        }
        if matched {
            agents.push(agent);
        }
    }
    GlobalSkillsSnapshot { skills, agents }
}

pub fn is_home_folder(env: &HostEnv, project: &Path) -> bool {
    let real = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| normalize_path(path));
    let Some(home) = home_dir(env) else {
        return false;
    };
    real(project) == real(&home)
}

pub fn project_has_own_skills(env: &HostEnv, project: &Path, ops: &dyn super::plan::Ops) -> bool {
    if is_home_folder(env, project) {
        return false;
    }
    super::detect::configured_tools(project, ops)
        .into_iter()
        .any(|tool| tool.global_skills_dir.is_none())
}

pub fn normalize_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

pub fn normalize_components(path: &Path) -> PathBuf {
    let path = normalize_path(path);
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn path_relative(from: &Path, to: &Path) -> Option<PathBuf> {
    let from = normalize_components(from);
    let to = normalize_components(to);
    if from.components().next() != to.components().next() {
        return None;
    }
    let from_components: Vec<_> = from.components().collect();
    let to_components: Vec<_> = to.components().collect();
    let common = from_components
        .iter()
        .zip(to_components.iter())
        .take_while(|(left, right)| left == right)
        .count();
    let mut result = PathBuf::new();
    for _ in common..from_components.len() {
        result.push("..");
    }
    for component in &to_components[common..] {
        result.push(component.as_os_str());
    }
    Some(result)
}

pub fn display_global_path(home: Option<&Path>, path: &Path) -> String {
    let absolute = normalize_components(path);
    let display = match home {
        Some(home) => {
            let home = normalize_components(home);
            match path_relative(&home, &absolute) {
                Some(relative) => {
                    let text = relative.to_string_lossy().replace('\\', "/");
                    if text.starts_with("..") || Path::new(&text).is_absolute() {
                        absolute.to_string_lossy().into_owned()
                    } else {
                        format!("~/{text}")
                    }
                }
                None => absolute.to_string_lossy().into_owned(),
            }
        }
        None => absolute.to_string_lossy().into_owned(),
    };
    display.replace('\\', "/")
}

// ── Lock files ───────────────────────────────────────────────────────────────

pub fn global_state_lock_path(env: &HostEnv) -> Option<PathBuf> {
    if let Some(state_home) = configured_raw(&env.xdg_state_home) {
        return Some(state_home.join("skills").join(".skill-lock.json"));
    }
    home_dir(env).map(|home| home.join(".agents").join(".skill-lock.json"))
}

pub fn fresh_skill_lock() -> serde_json::Value {
    serde_json::json!({
        "version": 3,
        "skills": {},
        "dismissed": {}
    })
}

fn json_truthy(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(value) => *value,
        serde_json::Value::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        serde_json::Value::String(text) => !text.is_empty(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => true,
    }
}

/// `readGlobalSkillLock`: restarts fresh on unreadable, invalid, old, or
/// missing-skills input; preserves all parsed fields for a usable lock.
pub fn read_global_skill_lock(env: &HostEnv) -> Option<(PathBuf, serde_json::Value)> {
    let path = global_state_lock_path(env)?;
    let mut lock = fresh_skill_lock();
    if let Ok(text) = fs::read_to_string(&path)
        && let Ok(saved) = serde_json::from_str::<serde_json::Value>(&text)
    {
        let version = saved.get("version").and_then(serde_json::Value::as_f64);
        let skills = saved.get("skills");
        if version.is_some_and(|version| version >= 3.0) && skills.is_some_and(json_truthy) {
            lock = saved;
        }
    }
    Some((path, lock))
}

fn lock_shape_ok(value: &serde_json::Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let version_ok = object
        .get("version")
        .and_then(serde_json::Value::as_f64)
        .is_some();
    let skills_ok = object
        .get("skills")
        .is_some_and(|skills| skills.is_object() || skills.is_array());
    version_ok && skills_ok
}

pub fn lock_invalid_message(path: &Path, reason: &str) -> String {
    format!(
        "Invalid {}: {reason}. Fix or delete the file, then retry.",
        path.display()
    )
}

/// `readSkillLock` from `skills` 1.9.1 (strict removal lock reader).
pub fn read_skill_lock_strict(env: &HostEnv) -> Result<(PathBuf, serde_json::Value), String> {
    let path = global_state_lock_path(env).ok_or_else(|| "No global state lock path".to_owned())?;
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((path, fresh_skill_lock()));
        }
        Err(error) => return Err(error.to_string()),
    };
    let parsed: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| lock_invalid_message(&path, &error.to_string()))?;
    if !lock_shape_ok(&parsed) {
        return Err(lock_invalid_message(
            &path,
            "expected an object with \"version\" and \"skills\"",
        ));
    }
    let version = parsed
        .get("version")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);
    if version < 3.0 {
        return Ok((path, fresh_skill_lock()));
    }
    Ok((path, parsed))
}

fn write_all_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)
}

fn write_skill_lock_strict_value(env: &HostEnv, lock: &serde_json::Value) -> Result<(), String> {
    let path = global_state_lock_path(env).ok_or_else(|| "No global state lock path".to_owned())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let target = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if fs::symlink_metadata(&target).is_ok() {
        // `access(target, W_OK)`: readonly files fail before the temp write.
        if is_readonly(&target) {
            return Err(format!("permission denied: {}", target.display()));
        }
    }
    let content = serde_json::to_string_pretty(lock).unwrap_or_else(|_| "null".to_owned());
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let serial = std::process::id();
    let mut temp = parent.join(format!(
        ".{}.{serial}.{}.tmp",
        target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "lock".to_owned()),
        monotonic_counter()
    ));
    let mut attempts = 0;
    while temp.exists() && attempts < 100 {
        attempts += 1;
        temp = parent.join(format!(
            ".{}.{serial}.{}.tmp",
            target
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "lock".to_owned()),
            monotonic_counter()
        ));
    }
    if let Err(error) = fs::write(&temp, content) {
        let _ = fs::remove_file(&temp);
        return Err(format!("{}: {error}", temp.display()));
    }
    if let Err(error) = fs::rename(&temp, &target) {
        let _ = fs::remove_file(&temp);
        return Err(format!("{}: {error}", target.display()));
    }
    Ok(())
}

fn is_readonly(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|metadata| metadata.permissions().readonly())
        .unwrap_or(false)
}

fn monotonic_counter() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

fn iso_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let total_seconds = now.as_secs() as i64;
    let millis = now.subsec_millis();
    let days = total_seconds.div_euclid(86_400);
    let seconds_of_day = total_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3600;
    let minute = (seconds_of_day % 3600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m, d)
}

pub fn expected_skill_files(name: &str) -> Vec<(String, String)> {
    assets::skill_files(name)
        .iter()
        .map(|(path, bytes)| {
            (
                (*path).to_owned(),
                String::from_utf8_lossy(bytes).replace("\r\n", "\n"),
            )
        })
        .collect()
}

fn record_global_skills(
    env: &HostEnv,
    names: &[String],
    expected: &[(String, Vec<(String, String)>)],
    version: &str,
) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    let Some((lock_path, mut lock)) = read_global_skill_lock(env) else {
        return Err("No global state lock path".to_owned());
    };
    let now = iso_now();
    let Some(object) = lock.as_object_mut() else {
        return Err("Global skill lock is not an object".to_owned());
    };
    if !object
        .get("skills")
        .is_some_and(serde_json::Value::is_object)
    {
        // Match JSON.stringify's behavior for a non-object accepted skills value:
        // named properties on an array/primitive are not serialized.
    } else {
        let skills_map = object
            .get_mut("skills")
            .and_then(serde_json::Value::as_object_mut)
            .expect("checked object");
        for name in names {
            let existing_installed = skills_map
                .get(name)
                .and_then(serde_json::Value::as_object)
                .and_then(|entry| entry.get("installedAt"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned);
            let files = expected
                .iter()
                .find(|(skill, _)| skill == name)
                .map(|(_, files)| files.clone())
                .unwrap_or_default();
            let hash = skill_folder_hash(&files);
            let mut entry = serde_json::Map::new();
            entry.insert(
                "source".to_owned(),
                serde_json::Value::String("Fission-AI/OpenSpec".to_owned()),
            );
            entry.insert(
                "sourceType".to_owned(),
                serde_json::Value::String("github".to_owned()),
            );
            entry.insert(
                "sourceUrl".to_owned(),
                serde_json::Value::String("https://github.com/Fission-AI/OpenSpec.git".to_owned()),
            );
            entry.insert(
                "ref".to_owned(),
                serde_json::Value::String(format!("v{version}")),
            );
            entry.insert(
                "skillPath".to_owned(),
                serde_json::Value::String(format!("skills/{name}/SKILL.md")),
            );
            entry.insert(
                "skillFolderHash".to_owned(),
                serde_json::Value::String(hash),
            );
            entry.insert(
                "installedAt".to_owned(),
                serde_json::Value::String(existing_installed.unwrap_or_else(|| now.clone())),
            );
            entry.insert(
                "updatedAt".to_owned(),
                serde_json::Value::String(now.clone()),
            );
            skills_map.insert(name.clone(), serde_json::Value::Object(entry));
        }
    }
    let content = serde_json::to_string_pretty(&lock).unwrap_or_else(|_| "null".to_owned());
    if let Some(parent) = lock_path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(&lock_path, content).map_err(|error| format!("{}: {error}", lock_path.display()))
}

// ── SHA-1 and Git tree hash ─────────────────────────────────────────────────

pub fn sha1_hex(bytes: &[u8]) -> String {
    let digest = sha1(bytes);
    let mut out = String::with_capacity(40);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub fn sha1(bytes: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (index, word) in chunk.chunks_exact(4).enumerate() {
            w[index] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for index in 16..80 {
            w[index] = (w[index - 3] ^ w[index - 8] ^ w[index - 14] ^ w[index - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (index, word) in w.iter().enumerate() {
            let (f, k) = match index {
                0..=19 => ((b & c) | ((!b) & d), 0x5a827999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdcu32),
                _ => (b ^ c ^ d, 0xca62c1d6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (index, word) in h.iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn git_object(kind: &str, body: &[u8]) -> [u8; 20] {
    let header = format!("{kind} {}\0", body.len());
    let mut data = Vec::with_capacity(header.len() + body.len());
    data.extend_from_slice(header.as_bytes());
    data.extend_from_slice(body);
    sha1(&data)
}

pub fn skill_folder_hash(files: &[(String, String)]) -> String {
    fn tree(entries: &[(String, String)]) -> [u8; 20] {
        let mut blobs: Vec<(String, [u8; 20])> = Vec::new();
        let mut dirs: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for (file, text) in entries {
            let mut parts = file.splitn(2, '/');
            let head = parts.next().unwrap_or("");
            if let Some(rest) = parts.next() {
                if let Some((_, children)) = dirs.iter_mut().find(|(name, _)| name == head) {
                    children.push((rest.to_owned(), text.clone()));
                } else {
                    dirs.push((head.to_owned(), vec![(rest.to_owned(), text.clone())]));
                }
            } else {
                blobs.push((head.to_owned(), git_object("blob", text.as_bytes())));
            }
        }
        let mut rows: Vec<(String, Vec<u8>)> = Vec::new();
        for (name, sha) in blobs {
            let mut row = format!("100644 {name}\0").into_bytes();
            row.extend_from_slice(&sha);
            rows.push((name, row));
        }
        for (name, children) in dirs {
            let mut row = format!("40000 {name}\0").into_bytes();
            row.extend_from_slice(&tree(&children));
            rows.push((format!("{name}/"), row));
        }
        rows.sort_by(|left, right| left.0.cmp(&right.0));
        let body: Vec<u8> = rows.into_iter().flat_map(|(_, row)| row).collect();
        git_object("tree", &body)
    }
    let mut out = String::with_capacity(40);
    for byte in tree(files) {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

// ── Change classification ───────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GlobalEdit {
    Clean,
    Edited,
    Unknown,
}

impl GlobalEdit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Edited => "edited",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GlobalSkillChange {
    pub path: String,
    pub action: PlanAction,
    pub edit: GlobalEdit,
}

fn lstat_is_symlink(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|metadata| metadata.file_type().is_symlink())
        .unwrap_or(false)
}

fn lstat_exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn read_folder(
    dir: &Path,
    files: &mut Vec<(String, Option<String>)>,
    prefix: &str,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let file = entry.path();
        let key = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            read_folder(&file, files, &format!("{key}/"))?;
            continue;
        }
        if file_type.is_file() {
            let value = match fs::read(&file) {
                Ok(bytes) => Some(String::from_utf8_lossy(&bytes).replace("\r\n", "\n")),
                Err(_) => None,
            };
            files.push((key, value));
        } else {
            files.push((key, None));
        }
    }
    Ok(())
}

fn is_git_tree_hash(hash: &str) -> bool {
    hash.len() == 40
        && hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[allow(clippy::too_many_arguments)]
pub fn global_skill_changes(
    name: &str,
    shared: &Path,
    directories: &[PathBuf],
    released: &[(String, String)],
    installed_hash: Option<&str>,
    remove: bool,
    force: bool,
    home: Option<&Path>,
) -> Vec<GlobalSkillChange> {
    global_skill_changes_result(
        name,
        shared,
        directories,
        released,
        installed_hash,
        remove,
        force,
        home,
    )
    .unwrap_or_default()
}

#[allow(clippy::too_many_arguments)]
pub fn global_skill_changes_result(
    name: &str,
    shared: &Path,
    directories: &[PathBuf],
    released: &[(String, String)],
    installed_hash: Option<&str>,
    remove: bool,
    force: bool,
    home: Option<&Path>,
) -> Result<Vec<GlobalSkillChange>, String> {
    let known = installed_hash.is_some_and(is_git_tree_hash);
    let same_release = if known {
        skill_folder_hash(released) == installed_hash.unwrap_or("")
    } else {
        false
    };
    let canonical = shared.join(name);
    let mut changes = Vec::new();
    let mut needed = remove || force;
    let released_map: Vec<(&str, &str)> = released
        .iter()
        .map(|(file, text)| (file.as_str(), text.as_str()))
        .collect();
    let released_get = |file: &str| {
        released_map
            .iter()
            .find(|(candidate, _)| *candidate == file)
            .map(|(_, text)| *text)
    };
    let mut seen_dirs: HashSet<&Path> = HashSet::new();
    for dir in directories {
        if !seen_dirs.insert(dir.as_path()) {
            continue;
        }
        let folder = dir.join(name);
        let spot = display_global_path(home, &folder);
        let stats = fs::symlink_metadata(&folder).ok();
        if stats.is_none() && remove {
            continue;
        }
        if dir != shared
            && stats
                .as_ref()
                .is_some_and(|metadata| metadata.file_type().is_symlink())
        {
            let mut skipped = false;
            if let Ok(link) = fs::read_link(&folder) {
                let resolved = if link.is_absolute() {
                    normalize_components(&link)
                } else {
                    normalize_components(&dir.join(&link))
                };
                if resolved == normalize_components(&canonical) {
                    if remove {
                        changes.push(GlobalSkillChange {
                            path: spot.clone(),
                            action: PlanAction::Delete,
                            edit: GlobalEdit::Clean,
                        });
                    }
                    skipped = true;
                }
            }
            if !skipped {
                if let (Ok(real_folder), Ok(real_canonical)) =
                    (fs::canonicalize(&folder), fs::canonicalize(&canonical))
                    && real_folder == real_canonical
                {
                    if remove {
                        changes.push(GlobalSkillChange {
                            path: spot.clone(),
                            action: PlanAction::Delete,
                            edit: GlobalEdit::Clean,
                        });
                    }
                    skipped = true;
                }
            }
            if skipped {
                continue;
            }
        }
        if stats.is_none() && dir != shared {
            changes.push(GlobalSkillChange {
                path: spot.clone(),
                action: PlanAction::Add,
                edit: GlobalEdit::Clean,
            });
            needed = true;
            continue;
        }
        if let Some(metadata) = &stats
            && !metadata.file_type().is_dir()
        {
            changes.push(GlobalSkillChange {
                path: spot.clone(),
                action: if remove {
                    PlanAction::Delete
                } else {
                    PlanAction::Update
                },
                edit: GlobalEdit::Unknown,
            });
            needed = true;
            continue;
        }
        let mut files: Vec<(String, Option<String>)> = Vec::new();
        if stats.is_some() {
            read_folder(&folder, &mut files, "")
                .map_err(|error| format!("{}: {error}", folder.display()))?;
        }
        let pristine = known
            && !same_release
            && files.iter().all(|(_, value)| value.is_some())
            && skill_folder_hash(
                &files
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone().unwrap_or_default()))
                    .collect::<Vec<_>>(),
            ) == installed_hash.unwrap_or("");
        let mut union: Vec<String> = Vec::new();
        for (key, _) in &files {
            if !union.iter().any(|existing| existing == key) {
                union.push(key.clone());
            }
        }
        for (key, _) in released {
            if !union.iter().any(|existing| existing == key) {
                union.push(key.clone());
            }
        }
        for file in union {
            let existing = files.iter().find(|(key, _)| *key == file);
            let exists = existing.is_some();
            let wanted = !remove && released_get(&file).is_some();
            if !exists && !wanted {
                continue;
            }
            let file_value = existing.and_then(|(_, value)| value.as_deref());
            let matches = released_get(&file).is_some_and(|text| file_value == Some(text));
            if wanted && !matches {
                needed = true;
            }
            if wanted && matches && !force {
                continue;
            }
            let action = if !exists {
                PlanAction::Add
            } else if wanted {
                PlanAction::Update
            } else {
                PlanAction::Delete
            };
            let edit = if !exists || matches || pristine {
                GlobalEdit::Clean
            } else if same_release && file_value.is_some() {
                GlobalEdit::Edited
            } else {
                GlobalEdit::Unknown
            };
            changes.push(GlobalSkillChange {
                path: format!("{spot}/{file}"),
                action,
                edit,
            });
        }
    }
    if needed { Ok(changes) } else { Ok(Vec::new()) }
}

// ── Approval and messages ───────────────────────────────────────────────────

pub fn describe_removed_skills(names: &[String], done: bool) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let one = names.len() == 1;
    Some(format!(
        "{} {} skill{} your workflow profile doesn't include: {}. To keep {}, add {} with: openspec config profile",
        if done {
            "Removed"
        } else {
            "Update will remove"
        },
        names.len(),
        if one { "" } else { "s" },
        names.join(", "),
        if one { "it" } else { "them" },
        if one {
            "its workflow"
        } else {
            "their workflows"
        }
    ))
}

fn confirm_global_changes(
    changes: &[GlobalSkillChange],
    interactive: bool,
    moves_project: bool,
) -> Result<(), GlobalSkillsError> {
    let at_risk: Vec<&GlobalSkillChange> = changes
        .iter()
        .filter(|change| change.edit != GlobalEdit::Clean)
        .collect();
    if at_risk.is_empty() {
        return Ok(());
    }
    let mut warning_lines = vec![GLOBAL_WARNING_HEADER.to_owned()];
    for change in &at_risk {
        warning_lines.push(format!(
            "  {}  {} ({})",
            change.action.as_str(),
            change.path,
            change.edit.as_str()
        ));
    }
    let warning = warning_lines.join("\n");
    let mut accepted = false;
    if interactive {
        println!("{warning}");
        let _ = io::stdout().flush();
        accepted = super::prompt::confirm(GLOBAL_APPROVE_PROMPT, false);
    }
    if accepted {
        return Ok(());
    }
    let mut message = String::new();
    if !interactive {
        message.push_str(&warning);
        message.push('\n');
    }
    message.push_str(GLOBAL_KEPT_PREFIX);
    if moves_project {
        message.push_str(GLOBAL_KEPT_MOVES);
    }
    message.push_str(GLOBAL_KEPT_SUFFIX);
    if !interactive {
        message.push_str(GLOBAL_KEPT_NONINTERACTIVE_SUFFIX);
    }
    Err(GlobalSkillsError::new("global_skills_unchanged", message))
}

fn select_global_skills(workflows: &[String]) -> Vec<String> {
    let with_router: Vec<String> =
        if workflows.is_empty() || workflows.iter().any(|workflow| workflow == ROUTER_WORKFLOW) {
            workflows.to_vec()
        } else {
            let mut list = workflows.to_vec();
            list.push(ROUTER_WORKFLOW.to_owned());
            list
        };
    let wanted: HashSet<&str> = with_router.iter().map(String::as_str).collect();
    catalog::skill_templates()
        .iter()
        .filter(|template| wanted.contains(template.workflow_id.as_str()))
        .map(|template| template.dir_name.clone())
        .collect()
}

fn ordered_unique<'a>(values: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut out = Vec::new();
    for value in values {
        if !out.iter().any(|existing| existing == value) {
            out.push(value.to_owned());
        }
    }
    out
}

fn universal_supported_agents() -> Vec<&'static InstallerAgent> {
    INSTALLER_AGENTS
        .iter()
        .filter(|agent| agent.universal() && agent.supports_global())
        .collect()
}

fn install_mode_copy(agents: &[String]) -> bool {
    if agents.iter().all(|agent| agent == "eve") {
        return true;
    }
    let mut dirs: Vec<&str> = Vec::new();
    for id in agents {
        if let Some(agent) = installer_agent(id)
            && !dirs.contains(&agent.skills_dir)
        {
            dirs.push(agent.skills_dir);
        }
    }
    dirs.len() <= 1
}

fn category_dir_skills(path: &Path) -> Vec<String> {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return Vec::new();
    };
    if !metadata.file_type().is_dir() || path.join("SKILL.md").exists() {
        return Vec::new();
    }
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.join(&name).join("SKILL.md").exists() {
                names.push(name);
            }
        }
    }
    names
}

fn assert_not_category_dir(path: &Path) -> Result<(), String> {
    let skills = category_dir_skills(path);
    if !skills.is_empty() {
        let shown: Vec<&str> = skills.iter().take(8).map(String::as_str).collect();
        let suffix = if skills.len() > 8 { ", ..." } else { "" };
        return Err(format!(
            "Refusing to replace {}: it is a category directory with nested skills ({}{suffix}). Installing would delete them.",
            path.display(),
            shown.join(", ")
        ));
    }
    Ok(())
}

fn remove_path_no_follow(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            #[cfg(unix)]
            {
                fs::remove_file(path)
            }
            #[cfg(not(unix))]
            {
                fs::remove_dir(path).or_else(|_| fs::remove_file(path))
            }
        }
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn clean_and_create_directory(path: &Path) -> Result<(), String> {
    assert_not_category_dir(path)?;
    let _ = remove_path_no_follow(path);
    fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn write_expected_files(dir: &Path, files: &[(String, String)]) -> Result<(), String> {
    for (relative, content) in files {
        let path = join_relative(dir, relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        fs::write(&path, content).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    Ok(())
}

fn relative_link_target(from_dir: &Path, target: &Path) -> PathBuf {
    let from = fs::canonicalize(from_dir).unwrap_or_else(|_| normalize_components(from_dir));
    let to = normalize_components(target);
    path_relative(&from, &to).unwrap_or_else(|| to.clone())
}

fn create_symlink_to(target: &Path, link_path: &Path) -> Result<(), LinkError> {
    let resolved_target = normalize_components(target);
    let resolved_link = normalize_components(link_path);
    let real_target =
        fs::canonicalize(&resolved_target).unwrap_or_else(|_| resolved_target.clone());
    let real_link = fs::canonicalize(&resolved_link).unwrap_or_else(|_| resolved_link.clone());
    if real_target == real_link {
        return Ok(());
    }
    let parent_target = resolved_target
        .parent()
        .map(|parent| fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf()));
    let parent_link = resolved_link
        .parent()
        .map(|parent| fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf()));
    if parent_target.is_some() && parent_target == parent_link {
        return Ok(());
    }
    assert_not_category_dir(link_path).map_err(LinkError::Category)?;
    if lstat_exists(link_path) {
        let _ = if lstat_is_symlink(link_path) {
            remove_path_no_follow(link_path)
        } else {
            fs::remove_dir_all(link_path).or_else(|_| fs::remove_file(link_path))
        };
    }
    if let Some(parent) = link_path.parent() {
        fs::create_dir_all(parent).map_err(|_| LinkError::Failed)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let parent = link_path.parent().unwrap_or_else(|| Path::new("."));
        let relative = relative_link_target(parent, &resolved_target);
        symlink(relative, link_path).map_err(|_| LinkError::Failed)
    }
    #[cfg(windows)]
    {
        let absolute_target =
            fs::canonicalize(&resolved_target).unwrap_or_else(|_| resolved_target.clone());
        create_windows_junction(&absolute_target, link_path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (&resolved_target, link_path);
        Err(LinkError::Failed)
    }
}

#[derive(Debug)]
enum LinkError {
    Category(String),
    Failed,
}

#[cfg(windows)]
fn create_windows_junction(target: &Path, link_path: &Path) -> Result<(), LinkError> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    type Handle = *mut c_void;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 0x1;
    const FILE_SHARE_WRITE: u32 = 0x2;
    const FILE_SHARE_DELETE: u32 = 0x4;
    const OPEN_EXISTING: u32 = 3;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
    const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA000_0003;
    const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileW(
            name: *const u16,
            access: u32,
            share: u32,
            security: *const c_void,
            disposition: u32,
            flags: u32,
            template: Handle,
        ) -> Handle;
        fn DeviceIoControl(
            handle: Handle,
            code: u32,
            in_buffer: *const c_void,
            in_size: u32,
            out_buffer: *mut c_void,
            out_size: u32,
            returned: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    let wide_target: Vec<u16> = target.as_os_str().encode_wide().collect();
    let (print_wide, substitute_wide): (Vec<u16>, Vec<u16>) =
        if wide_target.starts_with(&[b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16]) {
            let rest = &wide_target[4..];
            if rest.starts_with(&[b'U' as u16, b'N' as u16, b'C' as u16, b'\\' as u16]) {
                let unc_rest = &rest[4..];
                let print = [b'\\' as u16, b'\\' as u16]
                    .into_iter()
                    .chain(unc_rest.iter().copied())
                    .collect::<Vec<u16>>();
                let substitute = [b'\\' as u16, b'?' as u16, b'?' as u16, b'\\' as u16]
                    .into_iter()
                    .chain(rest.iter().copied())
                    .collect::<Vec<u16>>();
                (print, substitute)
            } else {
                let substitute = [b'\\' as u16, b'?' as u16, b'?' as u16, b'\\' as u16]
                    .into_iter()
                    .chain(rest.iter().copied())
                    .collect::<Vec<u16>>();
                (rest.to_vec(), substitute)
            }
        } else {
            let substitute = [b'\\' as u16, b'?' as u16, b'?' as u16, b'\\' as u16]
                .into_iter()
                .chain(wide_target.iter().copied())
                .collect::<Vec<u16>>();
            (wide_target.clone(), substitute)
        };
    let substitute_len = substitute_wide
        .len()
        .checked_mul(2)
        .and_then(|bytes| u16::try_from(bytes).ok())
        .ok_or(LinkError::Failed)?;
    let print_offset = substitute_len.checked_add(2).ok_or(LinkError::Failed)?;
    let print_len = print_wide
        .len()
        .checked_mul(2)
        .and_then(|bytes| u16::try_from(bytes).ok())
        .ok_or(LinkError::Failed)?;
    let mut path_buffer: Vec<u16> =
        Vec::with_capacity(substitute_wide.len() + print_wide.len() + 2);
    path_buffer.extend_from_slice(&substitute_wide);
    path_buffer.push(0);
    path_buffer.extend_from_slice(&print_wide);
    path_buffer.push(0);
    let path_bytes = path_buffer
        .len()
        .checked_mul(2)
        .and_then(|bytes| u16::try_from(bytes).ok())
        .ok_or(LinkError::Failed)?;
    let reparse_data_length = 8u16.checked_add(path_bytes).ok_or(LinkError::Failed)?;
    let mut buffer: Vec<u8> = Vec::with_capacity(8 + reparse_data_length as usize);
    buffer.extend_from_slice(&IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes());
    buffer.extend_from_slice(&reparse_data_length.to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&0u16.to_le_bytes());
    buffer.extend_from_slice(&substitute_len.to_le_bytes());
    buffer.extend_from_slice(&print_offset.to_le_bytes());
    buffer.extend_from_slice(&print_len.to_le_bytes());
    for unit in path_buffer {
        buffer.extend_from_slice(&unit.to_le_bytes());
    }

    if fs::create_dir(link_path).is_err() {
        return Err(LinkError::Failed);
    }
    let mut wide_link: Vec<u16> = link_path.as_os_str().encode_wide().collect();
    wide_link.push(0);
    // SAFETY: all pointers reference live buffers for the duration of the
    // synchronous Win32 calls; the directory handle is closed before return.
    let handle = unsafe {
        CreateFileW(
            wide_link.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        let _ = fs::remove_dir(link_path);
        return Err(LinkError::Failed);
    }
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            FSCTL_SET_REPARSE_POINT,
            buffer.as_ptr().cast::<c_void>(),
            buffer.len() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    unsafe {
        CloseHandle(handle);
    }
    if ok == 0 {
        let _ = fs::remove_dir(link_path);
        return Err(LinkError::Failed);
    }
    Ok(())
}

fn read_file_matches_expected(dir: &Path, files: &[(String, String)]) -> bool {
    for (relative, expected) in files {
        let path = join_relative(dir, relative);
        let Ok(bytes) = fs::read(&path) else {
            return false;
        };
        let found = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        if found != *expected {
            return false;
        }
    }
    true
}

#[derive(Debug, Clone, Default)]
pub struct GlobalInstallInput {
    pub tool_ids: Option<Vec<String>>,
    pub workflows: Vec<String>,
    pub version: String,
    pub dry_run: bool,
    pub overwrite_edits: bool,
    pub rewrite_current: bool,
    pub interactive: bool,
    pub moves_project: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GlobalInstallResult {
    pub skills: Vec<String>,
    pub removed_skills: Vec<String>,
    pub unchanged: bool,
    pub changes: Vec<GlobalSkillChange>,
}

pub fn install_global_skills(
    env: &HostEnv,
    input: &GlobalInstallInput,
) -> Result<GlobalInstallResult, GlobalSkillsError> {
    if input.dry_run {
        return refresh_global_skills(env, input);
    }
    with_global_skills_lock(env, || refresh_global_skills(env, input))
}

fn refresh_global_skills(
    env: &HostEnv,
    input: &GlobalInstallInput,
) -> Result<GlobalInstallResult, GlobalSkillsError> {
    let version = if input.version.is_empty() {
        OPENSPEC_TARGET_VERSION
    } else {
        input.version.as_str()
    };
    let before = read_global_skills(env);
    let mut agent_ids: Vec<String> = vec!["universal".to_owned()];
    for agent in &before.agents {
        if !agent_ids.iter().any(|existing| existing == agent) {
            agent_ids.push(agent.clone());
        }
    }
    if let Some(tool_ids) = &input.tool_ids {
        for id in tool_ids {
            let installer = installer_agent_id_for_public(id);
            if !agent_ids.iter().any(|existing| existing == &installer) {
                agent_ids.push(installer);
            }
        }
    }
    let selected_skills = select_global_skills(&input.workflows);
    if input.moves_project && selected_skills.is_empty() {
        return Ok(GlobalInstallResult {
            skills: Vec::new(),
            removed_skills: Vec::new(),
            unchanged: true,
            changes: Vec::new(),
        });
    }
    let removed_skills: Vec<String> = before
        .skills
        .iter()
        .filter(|name| !selected_skills.iter().any(|selected| selected == *name))
        .cloned()
        .collect();
    let dirs = global_directories(env);
    let shared = shared_skills_dir(env).ok_or_else(|| {
        GlobalSkillsError::new(
            "global_skills_no_home",
            "No home directory for global skills",
        )
    })?;
    let dir_for_agent = |agent: &str| -> PathBuf {
        dirs.iter()
            .find(|(key, _)| key == agent)
            .map(|(_, dir)| dir.clone())
            .unwrap_or_else(|| shared.clone())
    };
    let mut targets_by_dir: Vec<PathBuf> = Vec::new();
    for agent in &agent_ids {
        let dir = dir_for_agent(agent);
        if !targets_by_dir.contains(&dir) {
            targets_by_dir.push(dir);
        }
    }
    let universal = universal_supported_agents();
    let mut removal_dirs = targets_by_dir.clone();
    for agent in &universal {
        if let Some(dir) = raw_global_skills_dir(env, agent)
            && !removal_dirs.contains(&dir)
        {
            removal_dirs.push(dir);
        }
    }
    let (_, lock) = read_global_skill_lock(env).ok_or_else(|| {
        GlobalSkillsError::new(
            "global_skills_no_home",
            "No home directory for global skills",
        )
    })?;
    let lock_skills = lock.get("skills").and_then(serde_json::Value::as_object);
    let mut all_expected: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for name in catalog::skill_names() {
        all_expected.push((name.clone(), expected_skill_files(name)));
    }
    let mut changes = Vec::new();
    let mut install_names = Vec::new();
    for name in selected_skills.iter().chain(removed_skills.iter()) {
        let remove = removed_skills.iter().any(|removed| removed == name);
        let record = lock_skills.and_then(|skills| skills.get(name));
        let installed_hash = record
            .filter(|entry| {
                entry.get("source").and_then(serde_json::Value::as_str)
                    == Some("Fission-AI/OpenSpec")
            })
            .and_then(|entry| entry.get("skillFolderHash"))
            .and_then(serde_json::Value::as_str);
        let released = all_expected
            .iter()
            .find(|(skill, _)| skill == name)
            .map(|(_, files)| files.as_slice())
            .unwrap_or(&[]);
        let files = global_skill_changes_result(
            name,
            &shared,
            if remove {
                &removal_dirs
            } else {
                &targets_by_dir
            },
            released,
            installed_hash,
            remove,
            input.rewrite_current,
            env.home_dir(),
        )
        .map_err(|message| GlobalSkillsError::new("global_skills_scan_failed", message))?;
        if !files.is_empty() && !remove {
            install_names.push(name.clone());
        }
        changes.extend(files);
    }
    let unchanged = install_names.is_empty() && removed_skills.is_empty();
    if !unchanged && !input.dry_run {
        if !input.overwrite_edits {
            confirm_global_changes(&changes, input.interactive, input.moves_project)?;
        }
        install_skill_files(env, &agent_ids, &install_names, &all_expected, version)?;
        let mut removal_agents = agent_ids.clone();
        for agent in &universal {
            if !removal_agents.iter().any(|existing| existing == agent.id) {
                removal_agents.push(agent.id.to_owned());
            }
        }
        remove_managed_skills(env, &removal_agents, &removed_skills)?;
        let mut left: Vec<String> = Vec::new();
        for agent in &agent_ids {
            let dir = dir_for_agent(agent);
            for name in &removed_skills {
                let spot = dir.join(name);
                if lstat_exists(&spot) {
                    let path = spot.to_string_lossy().into_owned();
                    if !left.contains(&path) {
                        left.push(path);
                    }
                }
            }
        }
        if !left.is_empty() {
            return Err(GlobalSkillsError::new(
                "global_skills_remove_left",
                format!(
                    "Could not remove {}. Remove {} by hand, then run openspec update again.",
                    left.join(", "),
                    if left.len() == 1 { "it" } else { "them" }
                ),
            ));
        }
    }
    Ok(GlobalInstallResult {
        skills: selected_skills,
        removed_skills,
        unchanged,
        changes,
    })
}

fn install_skill_files(
    env: &HostEnv,
    agent_ids: &[String],
    names: &[String],
    all_expected: &[(String, Vec<(String, String)>)],
    version: &str,
) -> Result<(), GlobalSkillsError> {
    if names.is_empty() {
        return Ok(());
    }
    let shared = shared_skills_dir(env).ok_or_else(|| {
        GlobalSkillsError::new(
            "global_skills_no_home",
            "No home directory for global skills",
        )
    })?;
    let copy_mode = install_mode_copy(agent_ids);
    let mut failures: Vec<(String, String)> = Vec::new();
    let mut installed_skills: Vec<String> = Vec::new();
    for name in names {
        let files = all_expected
            .iter()
            .find(|(skill, _)| skill == name)
            .map(|(_, files)| files.clone())
            .unwrap_or_default();
        for agent_id in agent_ids {
            let Some(agent) = installer_agent(agent_id) else {
                continue;
            };
            if !agent.supports_global() {
                let message = format!(
                    "Failed to install {name} for {agent_id}: {} does not support global skill installation",
                    agent_id
                );
                record_failure(&mut failures, agent_id, message);
                continue;
            }
            let canonical = shared.join(name);
            let result: Result<PathBuf, String> = (|| {
                if copy_mode {
                    let target = agent_global_install_path(env, agent, name)
                        .ok_or_else(|| "No global skills directory".to_owned())?;
                    clean_and_create_directory(&target)?;
                    write_expected_files(&target, &files)?;
                    return Ok(target);
                }
                assert_not_category_dir(&canonical)?;
                if !agent.global_reads_canonical() {
                    let target = agent_global_install_path(env, agent, name)
                        .ok_or_else(|| "No global skills directory".to_owned())?;
                    assert_not_category_dir(&target)?;
                }
                clean_and_create_directory(&canonical)?;
                write_expected_files(&canonical, &files)?;
                if agent.global_reads_canonical() {
                    return Ok(canonical.clone());
                }
                let target = agent_global_install_path(env, agent, name)
                    .ok_or_else(|| "No global skills directory".to_owned())?;
                match create_symlink_to(&canonical, &target) {
                    Ok(()) => Ok(target),
                    Err(LinkError::Category(message)) => Err(message),
                    Err(LinkError::Failed) => {
                        clean_and_create_directory(&target)?;
                        write_expected_files(&target, &files)?;
                        Ok(target)
                    }
                }
            })();
            match result {
                Ok(_) => {
                    if !installed_skills.iter().any(|skill| skill == name) {
                        installed_skills.push(name.clone());
                    }
                }
                Err(detail) => {
                    let message = format!("Failed to install {name} for {agent_id}: {detail}");
                    record_failure(&mut failures, agent_id, message);
                }
            }
        }
    }
    // Record the lock after files are in place, before reporting failures, as
    // the pinned installer does.
    record_global_skills(env, &installed_skills, all_expected, version)
        .map_err(|message| GlobalSkillsError::new("global_skills_lock_failed", message))?;
    for agent_id in agent_ids {
        if failures.iter().any(|(failed, _)| failed == agent_id) {
            continue;
        }
        let Some(agent) = installer_agent(agent_id) else {
            continue;
        };
        for name in names {
            let Some(files) = all_expected
                .iter()
                .find(|(skill, _)| skill == name)
                .map(|(_, files)| files.as_slice())
            else {
                continue;
            };
            let target = agent_global_install_path(env, agent, name);
            let matches = target
                .as_deref()
                .map(|dir| read_file_matches_expected(dir, files))
                .unwrap_or(false);
            if !matches {
                let message = format!("{agent_id} did not install {name}");
                record_failure(&mut failures, agent_id, message);
                break;
            }
        }
    }
    if !failures.is_empty() {
        return Err(GlobalSkillsError::new(
            "global_skills_install_failed",
            failures
                .into_iter()
                .map(|(_, message)| message)
                .collect::<Vec<_>>()
                .join("\n"),
        ));
    }
    Ok(())
}

fn record_failure(failures: &mut Vec<(String, String)>, agent: &str, message: String) {
    if let Some(existing) = failures.iter_mut().find(|(key, _)| key == agent) {
        existing.1 = message;
    } else {
        failures.push((agent.to_owned(), message));
    }
}

// ── Removal ─────────────────────────────────────────────────────────────────

fn sanitize_skill_name(name: &str) -> String {
    // Pinned `sanitizeName`: lowercase, collapse runs outside [a-z0-9._] to
    // "-", trim leading/trailing "." or "-", cap at 255, fall back when empty.
    let lowercase = name.to_lowercase();
    let mut out = String::new();
    let mut replacing = false;
    for ch in lowercase.chars() {
        if ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_') {
            out.push(ch);
            replacing = false;
        } else if !replacing {
            out.push('-');
            replacing = true;
        }
    }
    let trimmed = out.trim_matches(|ch| ch == '.' || ch == '-');
    let capped: String = trimmed.chars().take(255).collect();
    if capped.is_empty() {
        "unnamed-skill".to_owned()
    } else {
        capped
    }
}

fn package_json_has_dependency(path: &Path, dependency: &str) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    for key in ["dependencies", "devDependencies"] {
        if value
            .get(key)
            .and_then(serde_json::Value::as_object)
            .is_some_and(|map| map.contains_key(dependency))
        {
            return true;
        }
    }
    false
}

fn sarvam_home(env: &HostEnv) -> Option<PathBuf> {
    let env_value = std::env::var("SARVAM_HOME").ok();
    let trimmed = env_value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(value) = trimmed {
        return Some(PathBuf::from(value));
    }
    home_dir(env).map(|home| home.join(".sarvam"))
}

/// Pinned Codex detection: `codexHome = trimmed CODEX_HOME || home/.codex`;
/// installed iff that root or `/etc/codex` exists (no home fallback once a
/// custom CODEX_HOME is set).
pub fn codex_installed(env: &HostEnv, etc_codex: &Path) -> bool {
    let codex_home =
        trimmed_path(&env.codex_home).or_else(|| home_dir(env).map(|home| home.join(".codex")));
    codex_home.as_deref().is_some_and(|path| path.exists()) || etc_codex.exists()
}

pub fn detect_installed_agents(env: &HostEnv, cwd: &Path) -> Vec<String> {
    detect_installed_agents_with_codex_etc(env, cwd, Path::new("/etc/codex"))
}

/// Detection with the `/etc/codex` root injected for deterministic tests.
pub fn detect_installed_agents_with_codex_etc(
    env: &HostEnv,
    cwd: &Path,
    etc_codex: &Path,
) -> Vec<String> {
    let home = home_dir(env);
    let config = config_home(env);
    let exists = |path: &Path| path.exists();
    let mut found = Vec::new();
    for agent in INSTALLER_AGENTS {
        let installed = match agent.id {
            "aider-desk" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".aider-desk"))),
            "amp" => config
                .as_ref()
                .is_some_and(|base| exists(&base.join("amp"))),
            "antigravity" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".gemini/antigravity"))),
            "antigravity-cli" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".gemini/antigravity-cli"))),
            "astrbot" => {
                exists(&cwd.join("data/skills"))
                    || home
                        .as_ref()
                        .is_some_and(|home| exists(&home.join(".astrbot")))
            }
            "autohand-code" => autohand_home(env).is_some_and(|path| exists(&path)),
            "augment" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".augment"))),
            "bob" => home.as_ref().is_some_and(|home| exists(&home.join(".bob"))),
            "claude-code" => claude_home(env).is_some_and(|path| exists(&path)),
            "openclaw" => home.as_ref().is_some_and(|home| {
                exists(&home.join(".openclaw"))
                    || exists(&home.join(".clawdbot"))
                    || exists(&home.join(".moltbot"))
            }),
            "cline" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".cline"))),
            "codearts-agent" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".codeartsdoer"))),
            "codebuddy" => {
                exists(&cwd.join(".codebuddy"))
                    || home
                        .as_ref()
                        .is_some_and(|home| exists(&home.join(".codebuddy")))
            }
            "codemaker" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".codemaker"))),
            "codestudio" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".codestudio"))),
            "codex" => codex_installed(env, etc_codex),
            "command-code" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".commandcode"))),
            "continue" => {
                exists(&cwd.join(".continue"))
                    || home
                        .as_ref()
                        .is_some_and(|home| exists(&home.join(".continue")))
            }
            "cortex" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".snowflake/cortex"))),
            "crush" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".config/crush"))),
            "cursor" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".cursor"))),
            "deepagents" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".deepagents"))),
            "devin" => config
                .as_ref()
                .is_some_and(|base| exists(&base.join("devin"))),
            "dexto" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".dexto"))),
            "droid" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".factory"))),
            "eve" => {
                exists(&cwd.join("agent"))
                    && package_json_has_dependency(&cwd.join("package.json"), "eve")
            }
            "firebender" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".firebender"))),
            "forgecode" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".forge"))),
            "fx" => home.as_ref().is_some_and(|home| exists(&home.join(".fx"))),
            "gemini-cli" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".gemini"))),
            "github-copilot" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".copilot"))),
            "goose" => config
                .as_ref()
                .is_some_and(|base| exists(&base.join("goose"))),
            "grok" => grok_home(env).is_some_and(|path| exists(&path)),
            "hermes-agent" => hermes_home(env).is_some_and(|path| exists(&path)),
            "inference-sh" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".inferencesh"))),
            "jazz" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".jazz")) || exists(&cwd.join(".jazz"))),
            "junie" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".junie"))),
            "iflow-cli" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".iflow"))),
            "kilo" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".kilo")) || exists(&home.join(".kilocode"))),
            "kimchi" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".config/kimchi"))),
            "kimi-code-cli" => home.as_ref().is_some_and(|home| {
                exists(&home.join(".kimi-code")) || exists(&home.join(".kimi"))
            }),
            "kiro-cli" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".kiro"))),
            "kode" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".kode"))),
            "lingma" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".lingma"))),
            "loaf" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".loaf"))),
            "mcpjam" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".mcpjam"))),
            "minimax-code" => {
                home.as_ref()
                    .is_some_and(|home| exists(&home.join(".minimax")))
                    || exists(Path::new("/Applications/MiniMax Code.app"))
            }
            "mistral-vibe" => vibe_home(env).is_some_and(|path| exists(&path)),
            "moxby" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".moxby"))),
            "mux" => home.as_ref().is_some_and(|home| exists(&home.join(".mux"))),
            "opencode" => config
                .as_ref()
                .is_some_and(|base| exists(&base.join("opencode"))),
            "openhands" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".openhands"))),
            "ona" => home.as_ref().is_some_and(|home| exists(&home.join(".ona"))),
            "pi" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".pi/agent"))),
            "posit-assistant" => home.as_ref().is_some_and(|home| {
                exists(&home.join(".posit/assistant")) || exists(&home.join(".positai"))
            }),
            "qoder" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".qoder"))),
            "qoder-cn" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".qoder-cn"))),
            "qwen-code" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".qwen"))),
            "replit" => exists(&cwd.join(".replit")),
            "reasonix" => reasonix_home(env).is_some_and(|path| exists(&path)),
            "rovodev" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".rovodev"))),
            "roo" => home.as_ref().is_some_and(|home| exists(&home.join(".roo"))),
            "sarvam-code" => sarvam_home(env).is_some_and(|path| exists(&path)),
            "tabnine-cli" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".tabnine"))),
            "terramind" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".terramind"))),
            "tinycloud" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".tinycloud"))),
            "trae" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".trae"))),
            "trae-cn" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".trae-cn"))),
            "warp" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".warp"))),
            "windsurf" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".codeium/windsurf"))),
            "zed" => {
                config
                    .as_ref()
                    .is_some_and(|base| exists(&base.join("zed")))
                    || trimmed_path(&env.app_data).is_some_and(|app| exists(&app.join("Zed")))
                    || std::env::var("FLATPAK_XDG_CONFIG_HOME")
                        .ok()
                        .map(|value| value.trim().to_owned())
                        .filter(|value| !value.is_empty())
                        .is_some_and(|value| exists(&PathBuf::from(value).join("zed")))
            }
            "zcode" => {
                home.as_ref()
                    .is_some_and(|home| exists(&home.join(".zcode")))
                    || exists(Path::new("/Applications/ZCode.app"))
            }
            "zencoder" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".zencoder"))),
            "zenflow" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".zencoder"))),
            "neovate" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".neovate"))),
            "pochi" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".pochi"))),
            "promptscript" => {
                exists(&cwd.join(".promptscript")) || exists(&cwd.join("promptscript.yaml"))
            }
            "adal" => home
                .as_ref()
                .is_some_and(|home| exists(&home.join(".adal"))),
            "universal" => false,
            _ => false,
        };
        if installed {
            found.push(agent.id.to_owned());
        }
    }
    found
}

fn remove_skill_from_lock(env: &HostEnv, skill_name: &str) -> Result<(), String> {
    let (_, mut lock) = read_skill_lock_strict(env)?;
    let root_name = sanitize_skill_name(skill_name);
    let existing = lock
        .get_mut("skills")
        .and_then(serde_json::Value::as_object_mut);
    let Some(skills_map) = existing else {
        return Ok(());
    };
    let key = skills_map
        .keys()
        .find(|key| sanitize_skill_name(key) == root_name)
        .cloned();
    let Some(key) = key else {
        return Ok(());
    };
    skills_map.remove(&key);
    write_skill_lock_strict_value(env, &lock)
}

pub fn remove_managed_skills(
    env: &HostEnv,
    agents: &[String],
    names: &[String],
) -> Result<(), GlobalSkillsError> {
    if names.is_empty() {
        return Ok(());
    }
    let shared = shared_skills_dir(env).ok_or_else(|| {
        GlobalSkillsError::new(
            "global_skills_no_home",
            "No home directory for global skills",
        )
    })?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    // Top-level strict lock read before the per-skill loop, matching the
    // `skills` package `removeSkills` call in this flow.
    let (_, top_lock) = read_skill_lock_strict(env)
        .map_err(|message| GlobalSkillsError::new("global_skills_lock_invalid", message))?;
    let lock_keys: Vec<String> = top_lock
        .get("skills")
        .and_then(serde_json::Value::as_object)
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default();
    let target_agents: Vec<&'static InstallerAgent> = agents
        .iter()
        .filter_map(|id| installer_agent(id))
        .filter(|agent| agent.supports_global())
        .collect();
    let mut failed: Vec<String> = Vec::new();
    for skill_name in names {
        let sanitized = sanitize_skill_name(skill_name);
        // `resolveSkillsToRemove`: the requested name must match an installed
        // name or lock key, otherwise it is simply not selected.
        let lock_match = lock_keys
            .iter()
            .find(|key| sanitize_skill_name(key) == sanitized);
        let scan_names = scan_installed_skill_names(env);
        let installed_match = scan_names
            .iter()
            .find(|key| sanitize_skill_name(key) == sanitized);
        if lock_match.is_none() && installed_match.is_none() {
            continue;
        }
        let canonical = shared.join(&sanitized);
        let outcome: Result<(), String> = (|| {
            for agent in &target_agents {
                let skill_path = agent_global_install_path(env, agent, &sanitized)
                    .unwrap_or_else(|| shared.join(&sanitized));
                let mut paths = vec![skill_path];
                if let Some(raw) = raw_global_skills_dir(env, agent) {
                    let raw_path = raw.join(&sanitized);
                    if !paths.contains(&raw_path) {
                        paths.push(raw_path);
                    }
                }
                for path in paths {
                    if path == canonical {
                        continue;
                    }
                    let Ok(metadata) = fs::symlink_metadata(&path) else {
                        continue;
                    };
                    if !metadata.file_type().is_symlink() {
                        if let (Ok(real_path), Ok(real_canonical)) =
                            (fs::canonicalize(&path), fs::canonicalize(&canonical))
                            && real_path == real_canonical
                        {
                            continue;
                        }
                    }
                    let _ = remove_path_no_follow(&path);
                }
            }
            let remaining = detect_installed_agents(env, &cwd);
            let mut still_used = false;
            for agent_id in &remaining {
                if !agent_supports_global(agent_id)
                    || target_agents.iter().any(|agent| agent.id == agent_id)
                {
                    continue;
                }
                if let Some(agent) = installer_agent(agent_id)
                    && let Some(path) = agent_global_install_path(env, agent, &sanitized)
                    && lstat_exists(&path)
                {
                    still_used = true;
                    break;
                }
            }
            if !still_used {
                remove_path_no_follow(&canonical).map_err(|error| error.to_string())?;
            }
            // Per-skill lock handling reads strict lock again, then writes
            // atomically only when the skill is no longer used.
            let _ = read_skill_lock_strict(env)?;
            if !still_used {
                remove_skill_from_lock(env, skill_name)?;
            }
            Ok(())
        })();
        if let Err(detail) = outcome {
            failed.push(format!("Failed to remove {skill_name}: {detail}"));
        }
    }
    if !failed.is_empty() {
        return Err(GlobalSkillsError::new(
            "global_skills_remove_failed",
            failed.join("\n"),
        ));
    }
    Ok(())
}

fn agent_supports_global(agent_id: &str) -> bool {
    installer_agent(agent_id).is_some_and(InstallerAgent::supports_global)
}

fn scan_installed_skill_names(env: &HostEnv) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut add_from = |dir: &Path| {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                || fs::metadata(&path)
                    .map(|meta| meta.is_dir())
                    .unwrap_or(false);
            if !is_dir || !path.join("SKILL.md").exists() {
                continue;
            }
            if !names.iter().any(|existing| existing == &name) {
                names.push(name);
            }
        }
    };
    if let Some(shared) = shared_skills_dir(env) {
        add_from(&shared);
    }
    for agent in INSTALLER_AGENTS {
        if let Some(dir) = raw_global_skills_dir(env, agent) {
            add_from(&dir);
        }
    }
    names.sort();
    names
}

// ── Machine install lock ────────────────────────────────────────────────────

fn process_running(pid: u32) -> bool {
    #[cfg(unix)]
    {
        // Only positive pids in the signed i32 range can be passed to kill(2):
        // 0/-pid would target a process group and an overflowing cast would
        // turn an out-of-range pid into a negative or zero group id.
        if pid == 0 || pid > i32::MAX as u32 {
            return false;
        }
        let result = unsafe {
            unsafe extern "C" {
                fn kill(pid: i32, signal: i32) -> i32;
            }
            kill(pid as i32, 0)
        };
        if result == 0 {
            return true;
        }
        let error = io::Error::last_os_error();
        error.raw_os_error() == Some(1) // EPERM: process exists
    }
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        type Handle = *mut c_void;
        const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
        const STILL_ACTIVE: u32 = 259;
        const ERROR_ACCESS_DENIED: u32 = 5;
        const ERROR_INVALID_PARAMETER: u32 = 87;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn OpenProcess(access: u32, inherit: i32, process_id: u32) -> Handle;
            fn GetExitCodeProcess(process: Handle, exit_code: *mut u32) -> i32;
            fn CloseHandle(handle: Handle) -> i32;
            fn GetLastError() -> u32;
        }
        // SAFETY: OpenProcess only opens a query handle for the supplied pid;
        // the handle is always closed when non-null.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            // ERROR_ACCESS_DENIED means the process exists but cannot be queried
            // (EPERM semantics); invalid-parameter means no such process.
            return unsafe { GetLastError() } != ERROR_INVALID_PARAMETER;
        }
        let mut exit_code = 0u32;
        let queried = unsafe { GetExitCodeProcess(handle, &mut exit_code) };
        let query_error = (queried == 0).then(|| unsafe { GetLastError() });
        unsafe {
            CloseHandle(handle);
        }
        if let Some(error) = query_error {
            // Query failure is treated conservatively as a live owner; the
            // lock still times out after the bounded wait.
            return error == ERROR_ACCESS_DENIED || error != ERROR_INVALID_PARAMETER;
        }
        exit_code == STILL_ACTIVE
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
        true
    }
}

fn parse_pid(text: &str) -> Option<u32> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(value) = trimmed.parse::<i64>() {
        return (value > 0).then_some(value as u32);
    }
    if let Ok(value) = trimmed.parse::<f64>()
        && value.is_finite()
        && value.fract() == 0.0
        && value > 0.0
        && value <= u32::MAX as f64
    {
        return Some(value as u32);
    }
    None
}

fn with_global_skills_lock<T>(
    env: &HostEnv,
    work: impl FnOnce() -> Result<T, GlobalSkillsError>,
) -> Result<T, GlobalSkillsError> {
    let Some(data_dir) = env.global_data_dir() else {
        return work();
    };
    let lock = data_dir.join(GLOBAL_LOCK_FILE);
    let owner = lock.join("pid");
    let deadline = SystemTime::now() + LOCK_WAIT;
    let mut held = false;
    loop {
        if let Some(parent) = lock.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match fs::create_dir(&lock) {
            Ok(()) => match fs::write(&owner, std::process::id().to_string()) {
                Ok(()) => {
                    held = true;
                    break;
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(_) => break,
            },
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(_) => break,
        }
        let metadata = match fs::metadata(&lock) {
            Ok(metadata) => metadata,
            Err(_) => break,
        };
        let now = SystemTime::now();
        let age_ms = metadata
            .modified()
            .ok()
            .and_then(|modified| now.duration_since(modified).ok())
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0);
        let pid = fs::read_to_string(&owner)
            .ok()
            .and_then(|text| parse_pid(&text));
        let abandoned = match pid {
            Some(pid) => !process_running(pid),
            None => age_ms > LOCK_STALE.as_millis() as i64,
        };
        if abandoned {
            let _ = fs::remove_dir_all(&lock);
            continue;
        }
        if SystemTime::now() > deadline {
            return Err(GlobalSkillsError::new(
                "global_skills_lock_timeout",
                format!("{}{}", GLOBAL_LOCK_TIMEOUT_PREFIX, lock.to_string_lossy()),
            ));
        }
        std::thread::sleep(LOCK_RETRY);
    }
    let result = work();
    if held {
        let _ = fs::remove_dir_all(&lock);
    }
    result
}

// ── Profile migration / helpers shared by flows ─────────────────────────────

pub fn with_router(workflows: &[String]) -> Vec<String> {
    if workflows.is_empty() || workflows.iter().any(|workflow| workflow == ROUTER_WORKFLOW) {
        workflows.to_vec()
    } else {
        let mut list = workflows.to_vec();
        list.push(ROUTER_WORKFLOW.to_owned());
        list
    }
}

pub fn skill_workflows(workflows: &[String]) -> Vec<String> {
    with_router(workflows)
        .into_iter()
        .filter(|workflow| {
            workflow == ROUTER_WORKFLOW
                || ALL_WORKFLOWS.iter().any(|candidate| candidate == workflow)
        })
        .collect()
}

pub fn unique_installer_ids(ids: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for id in ids {
        let resolved = installer_agent_id_for_public(id);
        if !out.iter().any(|existing| existing == &resolved) {
            out.push(resolved);
        }
    }
    out
}

pub fn unique_strings(ids: &[String]) -> Vec<String> {
    ordered_unique(ids.iter().map(String::as_str))
}

/// Pinned truthiness: any truthy saved `skillsScope` resolves from the saved
/// value; only the exact string `"global"` chooses global, every other truthy
/// JSON value resolves project. Falsy values fall through to default scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedGlobalSkillsScope {
    Global,
    Project,
}

pub fn read_saved_global_skills_scope(env: &HostEnv) -> Option<SavedGlobalSkillsScope> {
    let path = env.global_config_path()?;
    let text = super::read_regular_text(&path)?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    if !value.is_object() {
        return None;
    }
    let saved = value.get("skillsScope")?;
    if !json_truthy(saved) {
        return None;
    }
    Some(if saved.as_str() == Some("global") {
        SavedGlobalSkillsScope::Global
    } else {
        SavedGlobalSkillsScope::Project
    })
}

/// Whether any working directory project still has OpenSpec-managed content
/// under a renamed tool root (the same predicate update uses for `keepsOwnSkills`).
pub fn project_configured_ids(project: &Path, ops: &dyn super::plan::Ops) -> Vec<String> {
    super::detect::configured_tool_ids(project, ops)
}

pub fn tool_supports_global_public(tool_id: &str) -> bool {
    supports_global_skills(tool_id)
}

pub fn skills_for_workflows(workflows: &[String]) -> Vec<String> {
    select_global_skills(workflows)
}

pub fn skill_files_for(name: &str) -> Vec<(String, String)> {
    expected_skill_files(name)
}

pub fn skill_count_for(workflows: &[String]) -> usize {
    select_global_skills(workflows).len()
}

pub fn profile_skill_reference(workflow_or_command: &str) -> String {
    if let Some(dir) = catalog::skill_dir_for_workflow(workflow_or_command) {
        format!("/{dir}")
    } else {
        format!("/{workflow_or_command}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_table_has_pinned_order_count_and_universal_set() {
        assert_eq!(INSTALLER_AGENTS.len(), 79);
        let ids: Vec<&str> = INSTALLER_AGENTS.iter().map(|agent| agent.id).collect();
        assert_eq!(ids.first(), Some(&"aider-desk"));
        assert_eq!(ids.last(), Some(&"universal"));
        assert!(ids.iter().position(|id| *id == "claude-code").is_some());
        let universal: Vec<&str> = INSTALLER_AGENTS
            .iter()
            .filter(|agent| agent.universal())
            .map(|agent| agent.id)
            .collect();
        assert_eq!(universal.len(), 24);
        for id in [
            "amp",
            "antigravity",
            "antigravity-cli",
            "cline",
            "codex",
            "cursor",
            "deepagents",
            "dexto",
            "droid",
            "firebender",
            "fx",
            "gemini-cli",
            "github-copilot",
            "kilo",
            "kimi-code-cli",
            "loaf",
            "opencode",
            "pi",
            "replit",
            "sarvam-code",
            "warp",
            "zed",
            "promptscript",
            "universal",
        ] {
            assert!(universal.contains(&id), "missing universal {id}");
        }
        assert!(
            !installer_agent("antigravity")
                .unwrap()
                .global_reads_canonical()
        );
        assert!(
            !installer_agent("antigravity-cli")
                .unwrap()
                .global_reads_canonical()
        );
        assert!(installer_agent("codex").unwrap().global_reads_canonical());
        assert!(!supports_global_skills("eve"));
        assert!(!supports_global_skills("promptscript"));
        assert!(supports_global_skills("claude"));
        assert!(supports_global_skills("windsurf"));
        assert_eq!(installer_agent_id_for_public("windsurf"), "devin");
    }

    #[test]
    fn sha1_known_vectors() {
        assert_eq!(sha1_hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            sha1_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
    }

    #[test]
    fn git_tree_hash_matches_pinned_core_skills() {
        let expected = [
            ("openspec", "e26caba2ff68d750aba21dfdc33076518d51255d"),
            (
                "openspec-propose",
                "fb31ea4a9f7696cf9bb74d029e8249fabb8a9424",
            ),
            (
                "openspec-explore",
                "a122e25677ac7acd31ea5c973d5c9b5f96db6c36",
            ),
            (
                "openspec-apply-change",
                "a6d101c33afebfe583f2382acb0d992676e0c7f7",
            ),
            (
                "openspec-update-change",
                "97f98e4e90bcdb707a73e265531bb141a8bdd726",
            ),
            (
                "openspec-sync-specs",
                "a1fee0ebcb41b64780fd7279eb71ae935bba8d12",
            ),
            (
                "openspec-archive-change",
                "9c820e6e8301620560e480b69289b20a9c94f93d",
            ),
        ];
        for (name, hash) in expected {
            assert_eq!(
                skill_folder_hash(&expected_skill_files(name)),
                hash,
                "{name}"
            );
        }
    }

    #[test]
    fn display_path_collapses_home_and_normalizes_slashes() {
        let base = std::env::temp_dir();
        let home = base.join("pentapro-home");
        let inside = home.join(".agents/skills/x/SKILL.md");
        assert_eq!(
            display_global_path(Some(&home), &inside),
            "~/.agents/skills/x/SKILL.md"
        );
        let other = base.join("pentapro-other").join("x");
        let expected = other.to_string_lossy().replace('\\', "/");
        assert_eq!(display_global_path(Some(&home), &other), expected);
    }

    #[cfg(unix)]
    #[test]
    fn process_liveness_queries_current_and_exited_pid() {
        assert!(process_running(std::process::id()));
        assert!(!process_running(0));
        assert!(!process_running((i32::MAX as u32) + 1));
        assert!(!process_running(u32::MAX));
        let mut child = std::process::Command::new("true").spawn().unwrap();
        let pid = child.id();
        assert!(child.wait().unwrap().success());
        assert!(!process_running(pid));
    }

    #[test]
    fn sanitize_skill_name_matches_pinned_rules() {
        assert_eq!(sanitize_skill_name("OpenSpec Propose"), "openspec-propose");
        assert_eq!(sanitize_skill_name("  My__Skill!! 2  "), "my__skill-2");
        assert_eq!(sanitize_skill_name("..hidden.."), "hidden");
        assert_eq!(sanitize_skill_name("--__--"), "__");
        assert_eq!(sanitize_skill_name("***"), "unnamed-skill");
        assert_eq!(sanitize_skill_name("a--b - c"), "a-b-c");
        assert_eq!(sanitize_skill_name("a.b_c"), "a.b_c");
        assert_eq!(sanitize_skill_name(""), "unnamed-skill");
        let long = format!("{}x", "a".repeat(300));
        assert_eq!(sanitize_skill_name(&long).len(), 255);
        for name in [
            "openspec",
            "openspec-propose",
            "openspec-explore",
            "openspec-new-change",
            "openspec-continue-change",
            "openspec-apply-change",
            "openspec-update-change",
            "openspec-ff-change",
            "openspec-sync-specs",
            "openspec-archive-change",
            "openspec-bulk-archive-change",
            "openspec-verify-change",
            "openspec-onboard",
        ] {
            assert_eq!(sanitize_skill_name(name), name);
        }
    }

    #[cfg(windows)]
    #[test]
    fn windows_junction_uses_absolute_target_and_process_liveness_queries() {
        let root = std::env::temp_dir().join(format!("i17-junction-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let target = root.join("target");
        let link = root.join("link");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("marker.txt"), "junction target").unwrap();
        let absolute = fs::canonicalize(&target).unwrap();
        create_windows_junction(&absolute, &link).unwrap();
        assert_eq!(
            fs::read_to_string(link.join("marker.txt")).unwrap(),
            "junction target"
        );
        let metadata = fs::symlink_metadata(&link).unwrap();
        assert!(
            metadata.file_type().is_symlink() || metadata.file_type().is_dir(),
            "junction is a reparse directory"
        );
        remove_path_no_follow(&link).unwrap();
        assert!(target.join("marker.txt").is_file());
        assert!(process_running(std::process::id()));
        assert!(!process_running(u32::MAX));
        let _ = fs::remove_dir_all(&root);
    }
}
