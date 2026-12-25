use crate::utils::env_paths::{codex_home_from_env, home_dir_from_env};
use crate::utils::skill_layout::SKILL_FILE_NAME;
use clap::ValueEnum;
use jsonc_parser::cst::{CstInputValue, CstRootNode};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;
use toml_edit::{value, Array, DocumentMut, Item, Table};

const MCS_SKILL_COMPONENT_ID: &str = "codemod";
const MCS_SKILL_DIR_NAME: &str = "codemod";
const MCS_SKILL_VERSION: &str = "1.3.0";
const MCS_COMMAND_NAME: &str = "codemod";
const SKILL_PACKAGE_COMPATIBILITY_MARKER: &str = "codemod-compatibility: skill-package-v1";
const CODEMOD_COMPATIBILITY_MARKER_PREFIX: &str = "codemod-compatibility:";
const MCS_COMPATIBILITY_MARKER: &str = "codemod-compatibility: mcs-v1";
const MCS_VERSION_MARKER: &str = "codemod-skill-version: 1.3.0";
const CODEMOD_VERSION_MARKER_PREFIX: &str = "codemod-skill-version:";
const MCP_SERVER_NAME: &str = "codemod";
/// Codemod's hosted MCP server: streamable HTTP with OAuth 2.1.
pub const CODEMOD_REMOTE_MCP_URL: &str = "https://app.codemod.com/api/v1/mcp";
const CODEMOD_CLI_COMMAND: &str = "codemod";
const NPX_COMMAND: &str = "npx";
const NPX_YES_ARG: &str = "-y";
const NPX_CACHE_DIR_NAME: &str = "_npx";
const CODEMOD_NPM_PACKAGE: &str = "codemod";
const REQUIRED_FRONTMATTER_KEYS: [&str; 3] = ["name:", "description:", "allowed-tools:"];
const MCS_SKILL_MD: &str = include_str!("../templates/ai-native-cli/codemod-cli/SKILL.md");
const MCS_COMMAND_MD: &str =
    include_str!("../templates/ai-native-cli/codemod-cli/commands/codemod.md");

const SDK_MIGRATION_SKILL_COMPONENT_ID: &str = "sdk-migration";
const SDK_MIGRATION_SKILL_DIR_NAME: &str = "sdk-migration";
const SDK_MIGRATION_SKILL_COMMAND_RELATIVE_PATH: &str = "commands/sdk-migration.md";
const SDK_MIGRATION_OPENAI_YAML_RELATIVE_PATH: &str = "agents/openai.yaml";
pub const CODEMOD_MCP_COMPONENT_ID: &str = "codemod-mcp";
const SDK_MIGRATION_SKILL_VERSION: &str = "0.1.8";
#[cfg(test)]
const SDK_MIGRATION_VERSION_MARKER: &str = "codemod-skill-version: 0.1.8";
const SDK_MIGRATION_SKILL_MD: &str = include_str!("../../../../skills/sdk-migration/SKILL.md");
const SDK_MIGRATION_COMMAND_MD: &str =
    include_str!("../../../../skills/sdk-migration/commands/sdk-migration.md");
const SDK_MIGRATION_OPENAI_YAML: &str =
    include_str!("../../../../skills/sdk-migration/agents/openai.yaml");
/// SHA-256 of the `agents/openai.yaml` that codemod 2.1.0 to 2.2.1 copied into
/// every agent's `sdk-migration` folder.
const SDK_MIGRATION_RELEASED_OPENAI_YAML_SHA256: &str =
    "09ee5cdb13085de5108b7aa7194c35a0cad9396655ef53b0841e3ff11b2f9feb";
const SKILL_DISCOVERY_SECTION_BEGIN: &str = "<!-- codemod-skill-discovery:begin -->";
const SKILL_DISCOVERY_SECTION_END: &str = "<!-- codemod-skill-discovery:end -->";
const AGENTS_GUIDE_FILE_NAME: &str = "AGENTS.md";
const CLAUDE_GUIDE_FILE_NAME: &str = "CLAUDE.md";
const CODEMOD_MANAGED_STATE_SCHEMA_VERSION: &str = "1";
const CODEMOD_MANAGED_STATE_RELATIVE_PATH: &str = "codemod/managed-install-state.json";
const CODEMOD_MANAGED_STATE_LOCK_TIMEOUT_MILLIS: u64 = 3_000;
const CODEMOD_MANAGED_STATE_LOCK_RETRY_MILLIS: u64 = 200;
const CODEMOD_MANAGED_STATE_LOCK_STALE_SECS: u64 = 600;
const CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR: &str = "codemod/periodic-update";
const CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME: &str = "check-updates.sh";
const CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME: &str = "last-check-epoch-secs";
const CODEMOD_PERIODIC_UPDATE_DEFAULT_INTERVAL_SECS: u64 = 21_600;
const CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_FILE_NAME: &str = ".goosehints";
const CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN: &str = "<!-- codemod-periodic-update:begin -->";
const CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_END: &str = "<!-- codemod-periodic-update:end -->";
const GOOSE_CONFIG_RELATIVE_PATH: &str = ".config/goose/config.yaml";
const GOOSE_GLOBAL_ROOT_RELATIVE_DIR: &str = ".config/goose";
const GOOSE_GLOBAL_RECIPES_RELATIVE_DIR: &str = ".config/goose/recipes";
const CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOKS_FILE_NAME: &str = "hooks.json";
const CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME: &str = "afterAgentResponse";
const CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_DIR_NAME: &str = "plugins";
const CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_FILE_NAME: &str = "codemod-periodic-update.js";
const CODEMOD_PERIODIC_TRIGGER_OPENCODE_USER_CONFIG_RELATIVE_DIR: &str = ".config/opencode";
const CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_EVENT_NAME: &str = "session.idle";
const CODEMOD_PERIODIC_TRIGGER_CLAUDE_SETTINGS_FILE_NAME: &str = "settings.json";
const CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT: &str = "SessionStart";
const CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME: &str = "config.toml";
const CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_FILE_NAME: &str = "CODEMOD_PERIODIC_UPDATE.md";
const CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_BEGIN: &str =
    "<!-- codemod-periodic-update:begin -->";
const CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_END: &str = "<!-- codemod-periodic-update:end -->";
const CODEX_CONFIG_DIR_NAME: &str = ".codex";
const CODEX_WORKSPACE_SKILLS_RELATIVE_PATH: &str = ".agents/skills";
const ANTIGRAVITY_WORKSPACE_ROOT: &str = ".agents";
const ANTIGRAVITY_USER_ROOT: &str = ".gemini/antigravity";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkillPackageInstallSpec {
    pub id: String,
    pub version: String,
    pub description: String,
    pub source_dir: PathBuf,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Harness {
    #[default]
    Auto,
    Claude,
    Goose,
    Opencode,
    Cursor,
    Codex,
    #[value(hide = true)]
    Antigravity,
}

impl Harness {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Claude => "claude",
            Self::Goose => "goose",
            Self::Opencode => "opencode",
            Self::Cursor => "cursor",
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Auto => "your coding agent",
            Self::Claude => "Claude Code",
            Self::Goose => "Goose",
            Self::Opencode => "OpenCode",
            Self::Cursor => "Cursor",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum OutputFormat {
    #[default]
    Logs,
    Table,
    Json,
    Yaml,
}

impl OutputFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Logs => "logs",
            Self::Table => "table",
            Self::Json => "json",
            Self::Yaml => "yaml",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum, Default)]
pub enum PeriodicUpdatePolicy {
    Manual,
    Notify,
    #[default]
    AutoSafe,
}

impl PeriodicUpdatePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Notify => "notify",
            Self::AutoSafe => "auto-safe",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstallScope {
    Project,
    User,
}

impl InstallScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::User => "user",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstallRequest {
    pub scope: InstallScope,
    pub force: bool,
    /// Replace a `codemod` MCP entry that isn't Codemod's hosted one. Only an
    /// explicit `--force` sets this: accepting the skill overwrite prompt
    /// doesn't, and neither does the update check.
    pub replace_mcp_entry: bool,
    /// Nobody ran this by hand: the update check (or `codemod ai update`). A
    /// `codemod` MCP entry the user deleted isn't added back.
    pub unattended: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ManagedComponentKind {
    Skill,
    McpConfig,
    DiscoveryGuide,
    Command,
}

impl ManagedComponentKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::McpConfig => "mcp_config",
            Self::DiscoveryGuide => "discovery_guide",
            Self::Command => "command",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagedComponentSnapshot {
    pub id: String,
    pub kind: ManagedComponentKind,
    pub path: PathBuf,
    pub version: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ManagedStateWriteStatus {
    Created,
    Updated,
    Unchanged,
}

impl ManagedStateWriteStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Unchanged => "unchanged",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagedStateWriteResult {
    pub path: PathBuf,
    pub status: ManagedStateWriteStatus,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagedStateReadResult {
    pub path: PathBuf,
    pub components: Vec<ManagedComponentSnapshot>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PeriodicUpdateTriggerUpsertResult {
    pub tracked_paths: Vec<PathBuf>,
    pub updated_paths: Vec<PathBuf>,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PeriodicUpdateIntegrationKind {
    Hook,
    Plugin,
    Guidance,
    Notify,
}

impl PeriodicUpdateIntegrationKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Hook => "hook",
            Self::Plugin => "plugin",
            Self::Guidance => "guidance",
            Self::Notify => "notify",
        }
    }
}

#[derive(Clone, Debug)]
struct PeriodicUpdateTriggerStrategy {
    integration_path: PathBuf,
    integration_kind: PeriodicUpdateIntegrationKind,
    upsert: fn(&Path, &Path) -> AdapterResult<bool>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstalledSkill {
    pub name: String,
    pub path: PathBuf,
    pub version: Option<String>,
    pub scope: Option<InstallScope>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub enum VerificationStatus {
    Pass,
    Fail,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerificationCheck {
    pub skill: String,
    /// The skill's SKILL.md.
    pub path: PathBuf,
    pub scope: Option<InstallScope>,
    pub status: VerificationStatus,
    pub reason: Option<String>,
    /// What the user can do about a failed check.
    pub fix: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ManagedInstallState {
    schema_version: String,
    harness: String,
    scope: String,
    components: Vec<ManagedInstallStateComponent>,
    /// Components the user removed (`codemod-mcp`, `sdk-migration`). Only a
    /// run by hand adds them back.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    removed: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ManagedInstallStateComponent {
    id: String,
    kind: String,
    path: String,
    version: Option<String>,
    fingerprint: Option<String>,
}

#[derive(Clone, Copy, Debug)]
struct ManagedStateLockPolicy {
    timeout: Duration,
    retry_interval: Duration,
    stale_after: Duration,
}

impl ManagedStateLockPolicy {
    fn default_policy() -> Self {
        Self {
            timeout: Duration::from_millis(CODEMOD_MANAGED_STATE_LOCK_TIMEOUT_MILLIS),
            retry_interval: Duration::from_millis(CODEMOD_MANAGED_STATE_LOCK_RETRY_MILLIS),
            stale_after: Duration::from_secs(CODEMOD_MANAGED_STATE_LOCK_STALE_SECS),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ManagedStateLockMetadata {
    pid: u32,
    acquired_at_epoch_secs: u64,
}

#[derive(Debug)]
struct ManagedStateLockGuard {
    path: PathBuf,
    released: bool,
}

impl ManagedStateLockGuard {
    fn release(mut self) {
        self.released = true;
        let _ = release_managed_state_lock(&self.path);
    }
}

impl Drop for ManagedStateLockGuard {
    fn drop(&mut self) {
        if self.released {
            return;
        }
        let _ = release_managed_state_lock(&self.path);
    }
}

#[derive(Debug, Error)]
pub enum HarnessAdapterError {
    #[error("Unsupported harness: {0}")]
    UnsupportedHarness(String),
    #[error("Invalid skill package: {0}")]
    InvalidSkillPackage(String),
    #[error("Deferred interaction: {0}")]
    Deferred(String),
    #[error("Skill install failed: {0}")]
    InstallFailed(String),
    #[error("Unknown skill package id: {0}")]
    SkillPackageNotFound(String),
    #[error("Skill package install failed: {0}")]
    SkillPackageInstallFailed(String),
}

impl HarnessAdapterError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedHarness(_) => "E_UNSUPPORTED_HARNESS",
            Self::InvalidSkillPackage(_) => "E_SKILL_INVALID",
            Self::Deferred(_) => "E_DEFERRED_INTERACTION",
            Self::InstallFailed(_) => "E_SKILL_INSTALL_FAILED",
            Self::SkillPackageNotFound(_) => "E_SKILL_PACKAGE_NOT_FOUND",
            Self::SkillPackageInstallFailed(_) => "E_SKILL_PACKAGE_INSTALL_FAILED",
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            Self::UnsupportedHarness(_) => 20,
            Self::InvalidSkillPackage(_) => 21,
            Self::Deferred(_) => 22,
            Self::InstallFailed(_) => 22,
            Self::SkillPackageNotFound(_) => 27,
            Self::SkillPackageInstallFailed(_) => 28,
        }
    }

    pub fn hint(&self) -> &'static str {
        match self {
            Self::UnsupportedHarness(_) => {
                "Use --harness claude, --harness goose, --harness opencode, --harness cursor, or --harness codex."
            }
            Self::InvalidSkillPackage(_) => {
                "Run `npx codemod ai --force` to rewrite codemod's skill files, or delete the folder named above and run `npx codemod ai` again."
            }
            Self::Deferred(_) => "Re-run the step when you're ready to choose an option.",
            Self::InstallFailed(_) => "Retry with --force or check filesystem permissions.",
            Self::SkillPackageNotFound(_) => {
                "Run `codemod search <migration> --format json` to locate a valid package id."
            }
            Self::SkillPackageInstallFailed(_) => "Retry with --force or check filesystem permissions.",
        }
    }
}

pub type AdapterResult<T> = std::result::Result<T, HarnessAdapterError>;

pub trait HarnessAdapter: Send + Sync {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>>;
    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>>;
    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>>;
}

pub struct ResolvedAdapter {
    pub adapter: Box<dyn HarnessAdapter>,
    pub harness: Harness,
    pub warnings: Vec<String>,
    /// Why `--harness auto` picked this harness, for the install summary.
    pub detected_by: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct RuntimePaths {
    cwd: PathBuf,
    home_dir: Option<PathBuf>,
    /// Where Codex reads its user config: `$CODEX_HOME`, else `~/.codex`.
    codex_home: Option<PathBuf>,
    current_executable: Option<PathBuf>,
}

impl RuntimePaths {
    fn current() -> AdapterResult<Self> {
        Self::for_context(None, None)
    }

    fn for_context(
        working_directory: Option<&Path>,
        environment: Option<&HashMap<String, String>>,
    ) -> AdapterResult<Self> {
        let cwd = match working_directory {
            Some(path) => path.to_path_buf(),
            None => std::env::current_dir().map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "Unable to read current working directory: {error}"
                ))
            })?,
        };

        Ok(Self {
            cwd,
            home_dir: home_dir_from_env(environment),
            codex_home: codex_home_from_env(environment),
            current_executable: std::env::current_exe().ok(),
        })
    }
}

pub(crate) fn runtime_paths_for_execution(
    working_directory: Option<&Path>,
    environment: Option<&HashMap<String, String>>,
) -> AdapterResult<RuntimePaths> {
    RuntimePaths::for_context(working_directory, environment)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CodemodCliInvocation {
    command: String,
    args_prefix: Vec<String>,
}

impl CodemodCliInvocation {
    fn with_args(&self, additional_args: &[String]) -> Vec<String> {
        let mut args = self.args_prefix.clone();
        args.extend_from_slice(additional_args);
        args
    }
}

#[derive(Debug, Default)]
pub struct ClaudeHarnessAdapter;

impl HarnessAdapter for ClaudeHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Claude, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Claude, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Claude, &runtime_paths)
    }
}

#[derive(Debug, Default)]
pub struct GooseHarnessAdapter;

impl HarnessAdapter for GooseHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Goose, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Goose, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Goose, &runtime_paths)
    }
}

#[derive(Debug, Default)]
pub struct OpencodeHarnessAdapter;

impl HarnessAdapter for OpencodeHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Opencode, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Opencode, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Opencode, &runtime_paths)
    }
}

#[derive(Debug, Default)]
pub struct CursorHarnessAdapter;

impl HarnessAdapter for CursorHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Cursor, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Cursor, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Cursor, &runtime_paths)
    }
}

#[derive(Debug, Default)]
pub struct CodexHarnessAdapter;

impl HarnessAdapter for CodexHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Codex, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Codex, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Codex, &runtime_paths)
    }
}

#[derive(Debug, Default)]
pub struct AntigravityHarnessAdapter;

impl HarnessAdapter for AntigravityHarnessAdapter {
    fn install_skills(&self, request: &InstallRequest) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        install_mcs_skill_bundle_with_runtime(Harness::Antigravity, request, &runtime_paths)
    }

    fn list_skills(&self) -> AdapterResult<Vec<InstalledSkill>> {
        let runtime_paths = RuntimePaths::current()?;
        list_skills_with_runtime(Harness::Antigravity, &runtime_paths)
    }

    fn verify_skills(&self) -> AdapterResult<Vec<VerificationCheck>> {
        let runtime_paths = RuntimePaths::current()?;
        verify_skills_with_runtime(Harness::Antigravity, &runtime_paths)
    }
}

pub fn resolve_adapter(harness: Harness) -> AdapterResult<ResolvedAdapter> {
    let runtime_paths = RuntimePaths::current()?;
    if harness == Harness::Auto {
        if let Some(detected) = detect_harness_from_env(|name| std::env::var(name).ok()) {
            let mut resolved = resolve_adapter_with_runtime(detected, &runtime_paths)?;
            resolved.detected_by = Some(format!("running inside {}", detected.display_name()));
            return Ok(resolved);
        }
    }
    resolve_adapter_with_runtime(harness, &runtime_paths)
}

/// The harness of the agent whose variables are in the environment.
/// `codemod_agents` knows which variables each agent exports to the commands
/// it runs; an editor's terminal variable counts last, so an agent running
/// inside Cursor's terminal wins.
pub(crate) fn detect_harness_from_env(lookup: impl Fn(&str) -> Option<String>) -> Option<Harness> {
    let is_set = |name: &str| lookup(name).is_some_and(|value| !value.trim().is_empty());
    codemod_agents::agents_in_env(is_set)
        .into_iter()
        .find_map(|agent| harness_for_agent(agent.id()))
}

/// The harness for a `codemod_agents` agent id, for the agents that have one.
fn harness_for_agent(id: &str) -> Option<Harness> {
    match id {
        "claude-code" => Some(Harness::Claude),
        "codex" => Some(Harness::Codex),
        "cursor" => Some(Harness::Cursor),
        "opencode" => Some(Harness::Opencode),
        "goose" => Some(Harness::Goose),
        "antigravity" => Some(Harness::Antigravity),
        _ => None,
    }
}

pub(crate) fn resolve_adapter_with_runtime(
    harness: Harness,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<ResolvedAdapter> {
    let (resolved_harness, warnings, detected_by) = match harness {
        Harness::Auto => match detect_auto_harness_marker(&runtime_paths.cwd) {
            Some((detected, marker)) => (detected, Vec::new(), Some(format!("found {marker}"))),
            None => (Harness::Claude, vec![no_agent_detected_warning()], None),
        },
        explicit => (explicit, Vec::new(), None),
    };

    let adapter: Box<dyn HarnessAdapter> = match resolved_harness {
        Harness::Claude => Box::new(ClaudeHarnessAdapter),
        Harness::Goose => Box::new(GooseHarnessAdapter),
        Harness::Opencode => Box::new(OpencodeHarnessAdapter),
        Harness::Cursor => Box::new(CursorHarnessAdapter),
        Harness::Codex => Box::new(CodexHarnessAdapter),
        Harness::Antigravity => Box::new(AntigravityHarnessAdapter),
        Harness::Auto => return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string())),
    };

    Ok(ResolvedAdapter {
        adapter,
        harness: resolved_harness,
        warnings,
        detected_by,
    })
}

/// Names this version's `codemod ai`: a bare `npx codemod` is 1.x while 2.x
/// is a prerelease.
pub(crate) fn no_agent_detected_warning() -> String {
    format!(
        "No coding agent detected here, so Codemod was set up for Claude Code. Using a different agent? Run `{}`.",
        crate::utils::cli_command::npx_codemod("ai --harness <cursor|codex|opencode|goose>")
    )
}

fn detect_auto_harness_marker(cwd: &Path) -> Option<(Harness, &'static str)> {
    // OpenCode projects are frequently configured with only a root-level
    // `opencode.json`/`opencode.jsonc` (no `.opencode` directory), so treat
    // those files as OpenCode markers too.
    [
        (Harness::Claude, &[".claude"][..]),
        (Harness::Goose, &[".goose"][..]),
        (
            Harness::Opencode,
            &[".opencode", "opencode.json", "opencode.jsonc"][..],
        ),
        (Harness::Cursor, &[".cursor"][..]),
        (Harness::Codex, &[".codex"][..]),
        (Harness::Antigravity, &[".agents"][..]),
    ]
    .into_iter()
    .find_map(|(harness, markers)| {
        markers
            .iter()
            .find(|marker| cwd.join(marker).exists())
            .map(|marker| (harness, *marker))
    })
}

#[cfg(test)]
fn detect_auto_harness(cwd: &Path) -> Harness {
    detect_auto_harness_marker(cwd).map_or(Harness::Claude, |(harness, _)| harness)
}

pub fn resolve_install_scope(project: bool, user: bool) -> AdapterResult<InstallScope> {
    match (project, user) {
        (true, true) => Err(HarnessAdapterError::InstallFailed(
            "Conflicting scope flags: use either --project or --user".to_string(),
        )),
        (true, false) => Ok(InstallScope::Project),
        (false, true) => Ok(InstallScope::User),
        (false, false) => Ok(InstallScope::Project),
    }
}

pub fn install_restart_hint(harness: Harness) -> String {
    let mut message = format!(
        "Restart or reload your {} session so newly installed Codemod integrations are picked up.",
        harness.as_str()
    );

    if harness_supports_mcp(harness) {
        message.push_str(&format!(
            " Also make sure Codemod MCP is enabled in {}.",
            harness.as_str()
        ));
    }

    if harness == Harness::Goose {
        message.push_str(
            " Goose skills also require the Summon extension to be enabled before they appear in sessions.",
        );
    }

    message
}

/// What to do after `codemod ai` finishes, specific to the harness and scope
/// so the user can confirm Codemod is live and try it straight away.
pub fn install_next_steps(harness: Harness, scope: InstallScope) -> Vec<String> {
    let project = scope == InstallScope::Project;
    let restart = match (harness, project) {
        (Harness::Claude, true) => "Restart Claude Code in this folder and approve the `codemod` MCP server when it asks. Check it with `/mcp`.".to_string(),
        (Harness::Claude, false) => "Restart Claude Code. Check that `codemod` is connected with `/mcp`.".to_string(),
        (Harness::Cursor, _) => "Reload Cursor, then make sure `codemod` is turned on in Cursor Settings under MCP.".to_string(),
        (Harness::Codex, true) => "Restart Codex in this folder and trust the folder when it asks; Codex ignores `.codex/config.toml` in untrusted folders. Check it with `codex mcp list`.".to_string(),
        (Harness::Codex, false) => "Restart Codex. Check that `codemod` is listed with `codex mcp list`.".to_string(),
        (Harness::Goose, _) => "Restart Goose and enable the Summon extension; Goose skills only appear once it is on.".to_string(),
        (other, _) => format!("Restart {} so it picks up Codemod.", other.display_name()),
    };
    let has_command = match harness {
        Harness::Claude | Harness::Cursor | Harness::Opencode => true,
        Harness::Goose => !project,
        _ => false,
    };
    let try_it = if has_command {
        "Then try: `/codemod find deprecated APIs in this repo and migrate them`".to_string()
    } else {
        format!(
            "Then ask {}: \"Use the codemod skill to find deprecated APIs in this repo and migrate them\"",
            harness.display_name()
        )
    };
    vec![restart, try_it]
}

/// Refreshes the Codemod section in the agent's guide files (AGENTS.md,
/// CLAUDE.md, .goosehints). A file without the section only gets it when
/// `create_missing` is set, that is when the user said yes.
pub(crate) fn upsert_skill_discovery_guides_with_command_status(
    harness: Harness,
    scope: InstallScope,
    command_available: bool,
    create_missing: bool,
) -> AdapterResult<Vec<PathBuf>> {
    let runtime_paths = RuntimePaths::current()?;
    upsert_skill_discovery_guides_with_runtime_and_command_status(
        harness,
        scope,
        command_available,
        create_missing,
        &runtime_paths,
    )
}

/// Guide files that don't have the Codemod section yet.
pub fn skill_discovery_guides_missing_section(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<Vec<PathBuf>> {
    let runtime_paths = RuntimePaths::current()?;
    Ok(
        discovery_guide_paths_with_runtime(harness, scope, &runtime_paths)?
            .into_iter()
            .filter(|path| {
                !fs::read_to_string(path)
                    .is_ok_and(|content| content.contains(SKILL_DISCOVERY_SECTION_BEGIN))
            })
            .collect(),
    )
}

pub fn skill_discovery_guide_paths(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<Vec<PathBuf>> {
    let runtime_paths = RuntimePaths::current()?;
    discovery_guide_paths_with_runtime(harness, scope, &runtime_paths)
}

/// `create_goose_hints`: the user agreed to `.goosehints` (picked Goose, or
/// said yes to the guide files / passed `--agents-md`). Without it Goose's
/// update check, a block in `.goosehints`, is only kept up to date where an
/// earlier run added it.
pub fn upsert_periodic_update_trigger(
    harness: Harness,
    scope: InstallScope,
    periodic_policy: PeriodicUpdatePolicy,
    create_goose_hints: bool,
) -> AdapterResult<PeriodicUpdateTriggerUpsertResult> {
    let runtime_paths = RuntimePaths::current()?;
    upsert_periodic_update_trigger_with_options(
        harness,
        scope,
        periodic_policy,
        create_goose_hints,
        &runtime_paths,
    )
}

/// `--update-policy manual`: removes the update check an earlier install
/// added. Returns notes on what was removed.
pub fn remove_periodic_update_trigger(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<Vec<String>> {
    let runtime_paths = RuntimePaths::current()?;
    remove_periodic_update_trigger_with_runtime(harness, scope, &runtime_paths)
}

/// Files `codemod ai` would overwrite: they differ from what it installs and
/// may have been changed by hand.
pub fn mcs_install_files_to_overwrite(
    harness: Harness,
    scope: InstallScope,
    include_sdk_migration: bool,
) -> AdapterResult<Vec<PathBuf>> {
    let runtime_paths = RuntimePaths::current()?;
    mcs_install_files_to_overwrite_with_runtime(
        harness,
        scope,
        include_sdk_migration,
        &runtime_paths,
    )
}

#[cfg(test)]
fn upsert_periodic_update_trigger_with_runtime(
    harness: Harness,
    scope: InstallScope,
    periodic_policy: PeriodicUpdatePolicy,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PeriodicUpdateTriggerUpsertResult> {
    upsert_periodic_update_trigger_with_options(
        harness,
        scope,
        periodic_policy,
        true,
        runtime_paths,
    )
}

fn upsert_periodic_update_trigger_with_options(
    harness: Harness,
    scope: InstallScope,
    periodic_policy: PeriodicUpdatePolicy,
    create_goose_hints: bool,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PeriodicUpdateTriggerUpsertResult> {
    let harness_root = harness_root_for_scope(harness, scope, runtime_paths)?;
    let trigger_strategy =
        periodic_update_trigger_strategy(harness, scope, runtime_paths, &harness_root)?;
    let periodic_root = harness_root.join(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR);
    let runner_path = periodic_root.join(CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME);
    let state_path = periodic_root.join(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME);

    // Goose's update check is a note in `.goosehints`, a guide file: it is
    // created or added to only with the user's yes.
    if harness == Harness::Goose
        && !create_goose_hints
        && !fs::read_to_string(&trigger_strategy.integration_path)
            .is_ok_and(|content| content.contains(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN))
    {
        return Ok(PeriodicUpdateTriggerUpsertResult {
            tracked_paths: Vec::new(),
            updated_paths: Vec::new(),
            notes: vec![format!(
                "No update check was added: for Goose it is a note in {}, which codemod ai writes only with --agents-md or when you pick Goose. Run `npx codemod ai update` to update.",
                trigger_strategy.integration_path.display()
            )],
        });
    }

    let tracked_paths = vec![
        runner_path.clone(),
        trigger_strategy.integration_path.clone(),
    ];
    let mut updated_paths = Vec::new();
    let mut notes = Vec::new();
    let first_install = !runner_path.exists();

    let runner_updated = write_periodic_update_runner_script(
        harness,
        scope,
        periodic_policy,
        &runner_path,
        &state_path,
        runtime_paths,
    )?;
    if runner_updated {
        updated_paths.push(runner_path.clone());
    }
    if scope == InstallScope::Project {
        let ignore = ignore_periodic_update_stamp(&periodic_root)?;
        if let Some(ignore_path) = ignore.written {
            notes.push(format!(
                "Added {CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME} to {} so the update check's timestamp stays out of git.",
                ignore_path.display()
            ));
            updated_paths.push(ignore_path);
        }
        if let Some(stamp) = ignore.tracked_stamp {
            notes.push(format!(
                "{} is tracked in git, so .gitignore can't hide its changes. Run `git rm --cached {}` to stop tracking it.",
                stamp.display(),
                stamp.display()
            ));
        }
    }

    if let Some(user_config_path) =
        codex_user_notify_shadowed_by_project_install(harness, scope, runtime_paths)
    {
        // Earlier installs wrote the Codemod runner into the project config even
        // when the user config had its own `notify`. Drop that stale entry (only
        // when it is exactly the Codemod-managed runner) so the user's
        // integration applies again.
        if remove_codex_managed_notify(&trigger_strategy.integration_path, &runner_path)? {
            updated_paths.push(trigger_strategy.integration_path.clone());
            notes.push(format!(
                "Removed Codemod-managed `notify` from {} so the user-level `notify` in {} applies again.",
                trigger_strategy.integration_path.display(),
                user_config_path.display()
            ));
        }
        notes.push(format!(
            "Skipped Codex periodic update notify: {} already defines `notify`, and a project-level `notify` in {} would override it. Run `codemod ai update` manually to check for updates.",
            user_config_path.display(),
            trigger_strategy.integration_path.display()
        ));
    } else if (trigger_strategy.upsert)(&trigger_strategy.integration_path, &runner_path)? {
        updated_paths.push(trigger_strategy.integration_path.clone());
    }

    if runner_updated {
        notes.push(format!(
            "Installed periodic update runner: {}",
            runner_path.display()
        ));
        notes.push(
            "Periodic update manifest signature verification is enforced (`--require-signed-manifest` is baked into periodic runner command).".to_string(),
        );
    }
    if updated_paths
        .iter()
        .any(|path| path == &trigger_strategy.integration_path)
    {
        notes.push(format!(
            "Updated periodic update {}: {}",
            trigger_strategy.integration_kind.as_str(),
            trigger_strategy.integration_path.display()
        ));
    }

    if first_install {
        notes.push(update_check_enabled_note(
            harness,
            &trigger_strategy.integration_path,
            runtime_paths,
        ));
    }

    Ok(PeriodicUpdateTriggerUpsertResult {
        tracked_paths,
        updated_paths,
        notes,
    })
}

/// What [`ignore_periodic_update_stamp`] did.
#[derive(Debug, Default, PartialEq, Eq)]
struct StampIgnore {
    /// The `.gitignore` it created or added the entry to.
    written: Option<PathBuf>,
    /// The stamp, when git already tracks it: an ignore rule doesn't apply
    /// to a tracked file, so its changes still show.
    tracked_stamp: Option<PathBuf>,
}

/// The runner writes the time of its last check next to itself on every
/// session. In a project that file would show up in every `git status`, so
/// the folder's `.gitignore` gets an entry for it. Rules already in that
/// file are kept: the entry is appended, and only when no line names it.
fn ignore_periodic_update_stamp(periodic_root: &Path) -> AdapterResult<StampIgnore> {
    let path = periodic_root.join(".gitignore");
    let existing = match fs::read_to_string(&path) {
        Ok(existing) => Some(existing),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(HarnessAdapterError::InstallFailed(format!(
                "Failed to read {}: {error}",
                path.display()
            )))
        }
    };
    let mut result = StampIgnore::default();
    if !existing.as_deref().is_some_and(ignore_file_names_stamp) {
        let mut content = existing.unwrap_or_default();
        if !content.is_empty() && !content.ends_with('\n') {
            content.push('\n');
        }
        content.push_str(&format!(
            "# Written by `codemod ai`: the update check's last run, per machine.\n{CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME}\n"
        ));
        fs::create_dir_all(periodic_root).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create {}: {error}",
                periodic_root.display()
            ))
        })?;
        write_atomic(&path, content.as_bytes())?;
        result.written = Some(path);
    }
    let stamp = periodic_root.join(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME);
    if stamp.exists() && git_tracks(periodic_root, CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME) {
        result.tracked_stamp = Some(stamp);
    }
    Ok(result)
}

/// Whether a line of this `.gitignore` already ignores the stamp.
fn ignore_file_names_stamp(content: &str) -> bool {
    content.lines().map(str::trim).any(|line| {
        line == CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME
            || line.strip_prefix('/') == Some(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME)
    })
}

/// Whether git tracks `file` in `dir`. False outside a repository or
/// without git.
fn git_tracks(dir: &Path, file: &str) -> bool {
    std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["ls-files", "--error-unmatch", "--", file])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Shown once, when setup turns the update check on.
pub(crate) const UPDATE_CHECK_NOTE_PREFIX: &str = "Update check is on:";

/// Hidden `codemod ai` flag the update runner passes.
pub const UPDATE_CHECK_FLAG: &str = "--update-check";

fn update_check_enabled_note(
    harness: Harness,
    integration_path: &Path,
    runtime_paths: &RuntimePaths,
) -> String {
    let file = integration_path
        .strip_prefix(&runtime_paths.cwd)
        .map(|relative| relative.display().to_string())
        .or_else(|_| {
            runtime_paths
                .home_dir
                .as_deref()
                .and_then(|home| integration_path.strip_prefix(home).ok())
                .map(|relative| format!("~/{}", relative.display()))
                .ok_or(())
        })
        .unwrap_or_else(|_| integration_path.display().to_string());
    let hours = CODEMOD_PERIODIC_UPDATE_DEFAULT_INTERVAL_SECS / 3600;
    let how_to_turn_off = match harness {
        Harness::Goose | Harness::Antigravity => {
            format!("delete the Codemod update section from {file}")
        }
        Harness::Codex => {
            format!("delete the `notify` line that runs check-updates.sh from {file}")
        }
        Harness::Opencode => format!("delete {file}"),
        _ => format!("delete the check-updates.sh entry from {file}"),
    };
    format!(
        "{UPDATE_CHECK_NOTE_PREFIX} {} runs the newest Codemod CLI through npx at most every {hours} hours to keep Codemod's skills current. To turn it off, {how_to_turn_off}.",
        harness.display_name()
    )
}

fn harness_root_for_scope(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => Ok(match harness {
            Harness::Claude => runtime_paths.cwd.join(".claude"),
            Harness::Goose => runtime_paths.cwd.join(".goose"),
            Harness::Opencode => runtime_paths.cwd.join(".opencode"),
            Harness::Cursor => runtime_paths.cwd.join(".cursor"),
            Harness::Codex => runtime_paths.cwd.join(CODEX_CONFIG_DIR_NAME),
            Harness::Antigravity => runtime_paths.cwd.join(ANTIGRAVITY_WORKSPACE_ROOT),
            Harness::Auto => {
                return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
            }
        }),
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| match harness {
                Harness::Claude => home.join(".claude"),
                Harness::Goose => home.join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR),
                Harness::Opencode => home.join(".opencode"),
                Harness::Cursor => home.join(".cursor"),
                Harness::Codex => home.join(CODEX_CONFIG_DIR_NAME),
                Harness::Antigravity => home.join(ANTIGRAVITY_USER_ROOT),
                Harness::Auto => PathBuf::new(),
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            })
            .and_then(|root| {
                if root.as_os_str().is_empty() {
                    Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()))
                } else {
                    Ok(root)
                }
            }),
    }
}

fn periodic_update_trigger_strategy(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    harness_root: &Path,
) -> AdapterResult<PeriodicUpdateTriggerStrategy> {
    match harness {
        Harness::Claude => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: harness_root.join(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SETTINGS_FILE_NAME),
            integration_kind: PeriodicUpdateIntegrationKind::Hook,
            upsert: match scope {
                InstallScope::Project => upsert_claude_project_session_start_periodic_hook,
                InstallScope::User => upsert_claude_session_start_periodic_hook,
            },
        }),
        Harness::Goose => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: goose_hints_path_for_scope(scope, runtime_paths)?,
            integration_kind: PeriodicUpdateIntegrationKind::Guidance,
            upsert: upsert_goose_periodic_update_hints,
        }),
        Harness::Cursor => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: harness_root.join(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOKS_FILE_NAME),
            integration_kind: PeriodicUpdateIntegrationKind::Hook,
            upsert: match scope {
                InstallScope::Project => upsert_cursor_project_periodic_update_hook,
                InstallScope::User => upsert_cursor_periodic_update_hook,
            },
        }),
        Harness::Opencode => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: opencode_periodic_plugin_path_for_scope(
                scope,
                runtime_paths,
                harness_root,
            )?,
            integration_kind: PeriodicUpdateIntegrationKind::Plugin,
            upsert: upsert_opencode_periodic_update_plugin,
        }),
        Harness::Codex => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: codex_config_path_for_scope(scope, runtime_paths, harness_root)?,
            integration_kind: PeriodicUpdateIntegrationKind::Notify,
            upsert: upsert_codex_periodic_update_notify,
        }),
        Harness::Antigravity => Ok(PeriodicUpdateTriggerStrategy {
            integration_path: antigravity_periodic_hints_path_for_scope(
                scope,
                runtime_paths,
                harness_root,
            )?,
            integration_kind: PeriodicUpdateIntegrationKind::Guidance,
            upsert: upsert_antigravity_periodic_update_hints,
        }),
        Harness::Auto => Err(HarnessAdapterError::UnsupportedHarness(
            "auto is not valid for periodic trigger upsert".to_string(),
        )),
    }
}

fn codex_config_path_for_scope(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    harness_root: &Path,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => {
            Ok(harness_root.join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME))
        }
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| {
                home.join(CODEX_CONFIG_DIR_NAME)
                    .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME)
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            }),
    }
}

fn goose_hints_path_for_scope(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => Ok(runtime_paths
            .cwd
            .join(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_FILE_NAME)),
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| {
                home.join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR)
                    .join(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_FILE_NAME)
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            }),
    }
}

fn opencode_periodic_plugin_path_for_scope(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    harness_root: &Path,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => Ok(harness_root
            .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_DIR_NAME)
            .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_FILE_NAME)),
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| {
                home.join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_USER_CONFIG_RELATIVE_DIR)
                    .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_DIR_NAME)
                    .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_FILE_NAME)
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            }),
    }
}

fn antigravity_periodic_hints_path_for_scope(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    harness_root: &Path,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => {
            Ok(harness_root.join(CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_FILE_NAME))
        }
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| {
                home.join(ANTIGRAVITY_USER_ROOT)
                    .join(CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_FILE_NAME)
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            }),
    }
}

fn write_periodic_update_runner_script(
    harness: Harness,
    scope: InstallScope,
    periodic_policy: PeriodicUpdatePolicy,
    runner_path: &Path,
    state_path: &Path,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<bool> {
    let script = build_periodic_update_runner_script(
        harness,
        scope,
        periodic_policy,
        state_path,
        runtime_paths,
    );
    let updated = write_file_if_changed(runner_path, script.as_bytes())?;
    #[cfg(unix)]
    {
        ensure_executable_permissions(runner_path)?;
    }
    Ok(updated)
}

fn build_periodic_update_runner_script(
    harness: Harness,
    scope: InstallScope,
    periodic_policy: PeriodicUpdatePolicy,
    state_path: &Path,
    runtime_paths: &RuntimePaths,
) -> String {
    let scope_flag = match scope {
        InstallScope::Project => "--project",
        InstallScope::User => "--user",
    };
    let location_setup = match scope {
        InstallScope::User => format!(
            "STATE_FILE={}",
            shell_single_quote(&state_path.to_string_lossy())
        ),
        // A project runner may be committed, cloned, or moved, so resolve the state
        // file and project root from the script location instead of baking in paths.
        InstallScope::Project => {
            let state_file_name = state_path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME.to_string());
            let runner_dir_depth = state_path
                .parent()
                .and_then(|dir| dir.strip_prefix(&runtime_paths.cwd).ok())
                .map(|relative_dir| relative_dir.components().count())
                .unwrap_or(0);
            let project_root = std::iter::once("$SCRIPT_DIR")
                .chain(std::iter::repeat("..").take(runner_dir_depth))
                .collect::<Vec<_>>()
                .join("/");
            format!(
                "SCRIPT_DIR=\"$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\"\nSTATE_FILE=\"$SCRIPT_DIR\"/{state_file}\ncd \"{project_root}\" || exit 0",
                state_file = shell_single_quote(&state_file_name),
            )
        }
    };
    let install_args = vec![
        "ai".to_string(),
        "--harness".to_string(),
        harness.as_str().to_string(),
        scope_flag.to_string(),
        "--update-policy".to_string(),
        periodic_policy.as_str().to_string(),
        "--require-signed-manifest".to_string(),
        "--format".to_string(),
        "json".to_string(),
        // Tells the CLI nobody ran it by hand (see `InstallRequest::unattended`).
        UPDATE_CHECK_FLAG.to_string(),
    ];
    let invocation_attempts = codemod_cli_invocation_candidates(scope, runtime_paths)
        .iter()
        .map(|invocation| render_shell_invocation_attempt(invocation, &install_args))
        .collect::<Vec<_>>()
        .join("\n\n");
    format!(
        r#"#!/bin/sh
set -eu
{location_setup}
INTERVAL={default_interval}

NOW="$(date +%s 2>/dev/null || printf '0')"
if [ "$NOW" = "0" ]; then
  exit 0
fi

LAST=0
if [ -f "$STATE_FILE" ]; then
  LAST="$(cat "$STATE_FILE" 2>/dev/null || printf '0')"
  case "$LAST" in
    ''|*[!0-9]*) LAST=0 ;;
  esac
fi

if [ "$LAST" -gt 0 ] && [ $((NOW - LAST)) -lt "$INTERVAL" ]; then
  exit 0
fi

mkdir -p "$(dirname "$STATE_FILE")"
printf '%s\n' "$NOW" > "$STATE_FILE"

OUTPUT="$(
{{
{invocation_attempts}
  exit 127
}} 2>&1 || true
)"
if printf '%s' "$OUTPUT" | grep -Eq '"status"[[:space:]]*:[[:space:]]*"update_available"|"rolled_back"[[:space:]]*:[[:space:]]*true|"failed"[[:space:]]*:[[:space:]]*[1-9]'; then
  printf '%s\n' "$OUTPUT"
fi
"#,
        default_interval = CODEMOD_PERIODIC_UPDATE_DEFAULT_INTERVAL_SECS,
        invocation_attempts = invocation_attempts,
    )
}

fn upsert_claude_session_start_periodic_hook(
    settings_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let unquoted = runner_path.to_string_lossy().to_string();
    upsert_claude_session_start_hook_command(
        settings_path,
        &shell_quote_if_needed(&unquoted),
        |command| command == unquoted,
    )
}

/// A path as a shell word: as it is when it has only safe characters, else
/// single-quoted (a home folder with a space would split it otherwise).
fn shell_quote_if_needed(value: &str) -> String {
    if !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "/._-+:@%,=".contains(character))
    {
        value.to_string()
    } else {
        shell_single_quote(value)
    }
}

/// Project settings are shared through version control, so the hook resolves the
/// runner through Claude Code's `CLAUDE_PROJECT_DIR` instead of an absolute path.
/// Hooks previously written with an absolute runner path, from this or any other
/// checkout of the project, are replaced in place.
fn upsert_claude_project_session_start_periodic_hook(
    settings_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let relative_runner_path = runner_path
        .strip_prefix(
            settings_path
                .parent()
                .and_then(Path::parent)
                .unwrap_or(Path::new("")),
        )
        .unwrap_or(runner_path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/");
    upsert_claude_session_start_hook_command(
        settings_path,
        &format!("\"$CLAUDE_PROJECT_DIR\"/{relative_runner_path}"),
        |command| is_absolute_project_runner_command(command, &relative_runner_path),
    )
}

/// Whether a hook command is exactly an absolute path (Unix or Windows form) to
/// the project runner, which is how earlier Codemod installs wrote project hooks.
/// Ambiguous shell commands (including whitespace and quoting) are user-owned.
fn is_absolute_project_runner_command(command: &str, relative_runner_path: &str) -> bool {
    let normalized = command.replace('\\', "/");
    let Some(root) = normalized
        .strip_suffix(relative_runner_path)
        .and_then(|root| root.strip_suffix('/'))
    else {
        return false;
    };
    let bytes = normalized.as_bytes();
    let is_absolute = normalized.starts_with('/')
        || (bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && bytes[2] == b'/');
    let has_shell_syntax = root
        .chars()
        .any(|character| character.is_whitespace() || "'\"`$;&|<>()*?[]{}".contains(character));
    is_absolute && !has_shell_syntax
}

fn upsert_claude_session_start_hook_command(
    settings_path: &Path,
    command: &str,
    is_legacy_command: impl Fn(&str) -> bool,
) -> AdapterResult<bool> {
    let original = read_optional_config(settings_path, "Claude settings")?;
    let current = parse_json_config(original.as_deref(), settings_path, "Claude settings")?;
    let mut settings = current.clone();

    let Some(root_object) = settings.as_object_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Claude settings {} must contain a top-level JSON object",
            settings_path.display()
        )));
    };

    let hooks_value = root_object
        .entry("hooks".to_string())
        .or_insert_with(|| json!({}));
    let Some(hooks_object) = hooks_value.as_object_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Claude settings {} have non-object `hooks` entry",
            settings_path.display()
        )));
    };

    let session_start_value = hooks_object
        .entry(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT.to_string())
        .or_insert_with(|| json!([]));
    let Some(session_start_hooks) = session_start_value.as_array_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Claude settings {} have non-array `hooks.{}` entry",
            settings_path.display(),
            CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT
        )));
    };

    let is_command_hook = |hook: &Value, expected: &str| {
        hook.get("type").and_then(Value::as_str) == Some("command")
            && hook.get("command").and_then(Value::as_str) == Some(expected)
    };
    let runs_command = |entry: &Value| {
        entry
            .get("hooks")
            .and_then(Value::as_array)
            .is_some_and(|hooks| hooks.iter().any(|hook| is_command_hook(hook, command)))
    };
    let mut already_present = session_start_hooks.iter().any(runs_command);
    // A legacy hook may be dropped only when the new command already runs for every
    // session; a copy under a matcher covers just some sessions.
    let mut runs_unconditionally = session_start_hooks
        .iter()
        .any(|entry| entry.get("matcher").is_none() && runs_command(entry));
    // Rewrite the first legacy hook in place and drop the rest, removing only the
    // entries this leaves empty. Only the exact shapes earlier installs wrote are
    // touched: an entry with just `hooks`, holding hooks with just `type` and
    // `command`. Entries with a matcher or hooks with extra fields are user-owned.
    session_start_hooks.retain_mut(|entry| {
        if !entry
            .as_object()
            .is_some_and(|entry| entry.len() == 1 && entry.contains_key("hooks"))
        {
            return true;
        }
        let Some(hooks) = entry.get_mut("hooks").and_then(Value::as_array_mut) else {
            return true;
        };
        let original_len = hooks.len();
        hooks.retain_mut(|hook| {
            let is_legacy = hook.as_object().is_some_and(|hook| hook.len() == 2)
                && hook.get("type").and_then(Value::as_str) == Some("command")
                && hook
                    .get("command")
                    .and_then(Value::as_str)
                    .is_some_and(|existing| existing != command && is_legacy_command(existing));
            if !is_legacy {
                return true;
            }
            if runs_unconditionally {
                return false;
            }
            hook["command"] = json!(command);
            already_present = true;
            runs_unconditionally = true;
            true
        });
        !(hooks.is_empty() && hooks.len() < original_len)
    });

    if !already_present {
        session_start_hooks.push(json!({
            "hooks": [
                {
                    "type": "command",
                    "command": command
                }
            ]
        }));
    }

    write_json_config(settings_path, original.as_deref(), &current, &settings)
}

fn upsert_goose_periodic_update_hints(
    hints_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let existing = if hints_path.exists() {
        fs::read_to_string(hints_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read Goose hints file {}: {error}",
                hints_path.display()
            ))
        })?
    } else {
        String::new()
    };

    let block = render_goose_periodic_update_block(runner_path);
    let updated = upsert_managed_block(
        &existing,
        CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN,
        CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_END,
        &block,
    );
    if updated == existing {
        return Ok(false);
    }

    write_file_if_changed(hints_path, updated.as_bytes())
}

fn render_goose_periodic_update_block(runner_path: &Path) -> String {
    format!(
        r#"{begin}
Run this command once when a session starts to keep codemod-managed assets fresh (the command has cooldown + no-update quiet behavior):
`{runner_path}`
{end}"#,
        begin = CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN,
        runner_path = runner_path.display(),
        end = CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_END,
    )
}

fn upsert_cursor_periodic_update_hook(
    hooks_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let unquoted = runner_path.to_string_lossy().to_string();
    upsert_cursor_hook_command(hooks_path, &shell_quote_if_needed(&unquoted), |command| {
        command == unquoted
    })
}

/// Cursor runs project hooks from the project root, so a project hook names the
/// runner by its project-relative path: the file can be committed and works in
/// every checkout. Hooks earlier installs wrote with an absolute path to the
/// runner are rewritten in place.
fn upsert_cursor_project_periodic_update_hook(
    hooks_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let project_root = hooks_path
        .parent()
        .and_then(Path::parent)
        .unwrap_or(Path::new(""));
    let relative_runner_path = runner_path
        .strip_prefix(project_root)
        .unwrap_or(runner_path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/");
    upsert_cursor_hook_command(hooks_path, &relative_runner_path, |command| {
        is_absolute_project_runner_command(command, &relative_runner_path)
    })
}

fn upsert_cursor_hook_command(
    hooks_path: &Path,
    command: &str,
    is_legacy_command: impl Fn(&str) -> bool,
) -> AdapterResult<bool> {
    let original = read_optional_config(hooks_path, "Cursor hooks")?;
    let current = parse_json_config(original.as_deref(), hooks_path, "Cursor hooks")?;
    let mut hooks = current.clone();

    let Some(root_object) = hooks.as_object_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Cursor hooks {} must contain a top-level JSON object",
            hooks_path.display()
        )));
    };

    root_object
        .entry("version".to_string())
        .or_insert_with(|| json!(1));
    let hooks_value = root_object
        .entry("hooks".to_string())
        .or_insert_with(|| json!({}));
    let Some(hooks_object) = hooks_value.as_object_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Cursor hooks {} have non-object `hooks` entry",
            hooks_path.display()
        )));
    };

    let event_value = hooks_object
        .entry(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME.to_string())
        .or_insert_with(|| json!([]));
    let Some(event_hooks) = event_value.as_array_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Cursor hooks {} have non-array `hooks.{}` entry",
            hooks_path.display(),
            CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME
        )));
    };

    let mut already_present = event_hooks.iter().any(|entry| {
        entry
            .get("command")
            .and_then(Value::as_str)
            .is_some_and(|existing| existing == command)
    });
    // Rewrite the first legacy entry (exactly `{ "command": <absolute runner> }`)
    // and drop any others.
    event_hooks.retain_mut(|entry| {
        let is_legacy = entry.as_object().is_some_and(|entry| entry.len() == 1)
            && entry
                .get("command")
                .and_then(Value::as_str)
                .is_some_and(|existing| existing != command && is_legacy_command(existing));
        if !is_legacy {
            return true;
        }
        if already_present {
            return false;
        }
        entry["command"] = json!(command);
        already_present = true;
        true
    });

    if !already_present {
        event_hooks.push(json!({ "command": command }));
    }

    write_json_config(hooks_path, original.as_deref(), &current, &hooks)
}

fn upsert_opencode_periodic_update_plugin(
    plugin_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let content = render_opencode_periodic_update_plugin(runner_path)?;
    write_file_if_changed(plugin_path, content.as_bytes())
}

fn render_opencode_periodic_update_plugin(runner_path: &Path) -> AdapterResult<String> {
    let runner_literal =
        serde_json::to_string(&runner_path.to_string_lossy()).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to encode OpenCode runner path {}: {error}",
                runner_path.display()
            ))
        })?;
    let content = format!(
        r#"export async function CodemodPeriodicUpdate() {{
  const runnerPath = {runner_literal};
  return {{
    event: async ({{ event, $ }}) => {{
      if (event?.type !== "{event_name}") {{
        return;
      }}

      try {{
        await $`sh ${{runnerPath}}`;
      }} catch {{
        // Best-effort only: keep startup non-blocking.
      }}
    }},
  }};
}}
"#,
        event_name = CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_EVENT_NAME,
        runner_literal = runner_literal,
    );
    Ok(content)
}

fn upsert_codex_periodic_update_notify(
    config_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    if let Some(parent_dir) = config_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create Codex config directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    let existing = if config_path.exists() {
        fs::read_to_string(config_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read Codex config {}: {error}",
                config_path.display()
            ))
        })?
    } else {
        String::new()
    };

    let mut document = if existing.trim().is_empty() {
        DocumentMut::new()
    } else {
        existing.parse::<DocumentMut>().map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Codex config {} is not valid TOML: {error}",
                config_path.display()
            ))
        })?
    };

    let expected = vec!["sh".to_string(), runner_path.to_string_lossy().to_string()];
    if let Some(existing_notify) = read_notify_command(&document)? {
        if existing_notify != expected {
            // Preserve existing user notify integration if configured.
            return Ok(false);
        }
    }

    let mut notify = Array::new();
    for arg in expected {
        notify.push(arg);
    }
    document["notify"] = value(notify);

    write_user_config_file(
        config_path,
        toml_document_with_trailing_newline(&document).as_bytes(),
    )
}

/// Removes the project-level Codex `notify` entry when it exactly matches the
/// Codemod-managed periodic update runner. Any other `notify` value is left
/// untouched. Returns whether the config file changed.
fn remove_codex_managed_notify(config_path: &Path, runner_path: &Path) -> AdapterResult<bool> {
    if !config_path.is_file() {
        return Ok(false);
    }
    let existing = fs::read_to_string(config_path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read Codex config {}: {error}",
            config_path.display()
        ))
    })?;
    let mut document = existing.parse::<DocumentMut>().map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Codex config {} is not valid TOML: {error}",
            config_path.display()
        ))
    })?;

    let expected = vec!["sh".to_string(), runner_path.to_string_lossy().to_string()];
    if read_notify_command(&document)?.as_ref() != Some(&expected) {
        return Ok(false);
    }

    document.remove("notify");
    write_user_config_file(config_path, document.to_string().as_bytes())
}

/// A runner path relative to the project root, with `/` separators.
fn project_relative_runner_path(runner_path: &Path, project_root: &Path) -> String {
    runner_path
        .strip_prefix(project_root)
        .unwrap_or(runner_path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Backs up a file without replacing an existing backup, then deletes it.
fn remove_user_file_with_backup(path: &Path) -> AdapterResult<PathBuf> {
    require_writable_config_path(path)?;
    let bytes = fs::read(path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read {} before removing it: {error}",
            path.display()
        ))
    })?;
    let backup_path = back_up_config_file(path, &bytes)?;
    require_writable_config_path(path)?;
    fs::remove_file(path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!("Failed to remove {}: {error}", path.display()))
    })?;
    config_files_written()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(
            path.to_path_buf(),
            ConfigFileWrite {
                bytes: None,
                backup_path: Some(backup_path.clone()),
            },
        );
    Ok(backup_path)
}

/// Removes `block` (exactly as written) from `content`, with the blank line
/// that separated it. `None` when the block isn't there as it was written.
fn remove_exact_block(content: &str, block: &str) -> Option<String> {
    let start = content.find(block)?;
    let before = content[..start].trim_end_matches('\n');
    let after = content[start + block.len()..].trim_start_matches('\n');
    Some(match (before.is_empty(), after.is_empty()) {
        (true, true) => String::new(),
        (true, false) => after.to_string(),
        (false, true) => format!("{before}\n"),
        (false, false) => format!("{before}\n\n{after}"),
    })
}

/// Removes Claude `SessionStart` hooks `is_ours` matches, only in the exact
/// shape installs write: an entry with just `hooks`, holding a hook with just
/// `type: "command"` and `command`. Anything else is the user's.
fn remove_claude_session_start_hook(
    settings_path: &Path,
    is_ours: impl Fn(&str) -> bool,
) -> AdapterResult<bool> {
    let Some(original) = read_optional_config(settings_path, "Claude settings")? else {
        return Ok(false);
    };
    let current = parse_json_config(Some(&original), settings_path, "Claude settings")?;
    let mut settings = current.clone();
    let mut removed_any = false;
    if let Some(entries) = settings
        .get_mut("hooks")
        .and_then(|hooks| hooks.get_mut(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT))
        .and_then(Value::as_array_mut)
    {
        entries.retain_mut(|entry| {
            if !entry
                .as_object()
                .is_some_and(|entry| entry.len() == 1 && entry.contains_key("hooks"))
            {
                return true;
            }
            let Some(hooks) = entry.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = hooks.len();
            hooks.retain(|hook| {
                !(hook.as_object().is_some_and(|hook| hook.len() == 2)
                    && hook.get("type").and_then(Value::as_str) == Some("command")
                    && hook
                        .get("command")
                        .and_then(Value::as_str)
                        .is_some_and(&is_ours))
            });
            if hooks.len() == before {
                return true;
            }
            removed_any = true;
            !hooks.is_empty()
        });
    }
    if !removed_any {
        return Ok(false);
    }
    if let Some(hooks) = settings.get_mut("hooks").and_then(Value::as_object_mut) {
        if hooks
            .get(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT)
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty)
        {
            hooks.remove(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT);
        }
        if hooks.is_empty() {
            if let Some(root) = settings.as_object_mut() {
                root.remove("hooks");
            }
        }
    }
    write_json_config(settings_path, Some(&original), &current, &settings)
}

/// Removes Cursor `afterAgentResponse` entries `is_ours` matches, only in the
/// exact shape installs write: `{ "command": <runner> }`.
fn remove_cursor_hook(hooks_path: &Path, is_ours: impl Fn(&str) -> bool) -> AdapterResult<bool> {
    let Some(original) = read_optional_config(hooks_path, "Cursor hooks")? else {
        return Ok(false);
    };
    let current = parse_json_config(Some(&original), hooks_path, "Cursor hooks")?;
    let mut hooks = current.clone();
    let mut removed_any = false;
    if let Some(event_hooks) = hooks.get_mut("hooks").and_then(Value::as_object_mut) {
        if let Some(entries) = event_hooks
            .get_mut(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME)
            .and_then(Value::as_array_mut)
        {
            let before = entries.len();
            entries.retain(|entry| {
                !(entry.as_object().is_some_and(|entry| entry.len() == 1)
                    && entry
                        .get("command")
                        .and_then(Value::as_str)
                        .is_some_and(&is_ours))
            });
            removed_any = entries.len() < before;
            if removed_any && entries.is_empty() {
                event_hooks.remove(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME);
            }
        }
    }
    if !removed_any {
        return Ok(false);
    }
    write_json_config(hooks_path, Some(&original), &current, &hooks)
}

/// Removes a guidance block exactly as Codemod wrote it. The file is backed
/// up first, and deleted when nothing else is left in it.
fn remove_guidance_block(hints_path: &Path, block: &str) -> AdapterResult<bool> {
    let Ok(content) = fs::read_to_string(hints_path) else {
        return Ok(false);
    };
    let Some(updated) = remove_exact_block(&content, block) else {
        return Ok(false);
    };
    if updated.trim().is_empty() {
        remove_user_file_with_backup(hints_path)?;
        Ok(true)
    } else {
        write_user_config_file(hints_path, updated.as_bytes())
    }
}

fn remove_periodic_update_trigger_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<String>> {
    let harness_root = harness_root_for_scope(harness, scope, runtime_paths)?;
    let trigger_strategy =
        periodic_update_trigger_strategy(harness, scope, runtime_paths, &harness_root)?;
    let integration_path = &trigger_strategy.integration_path;
    let periodic_root = harness_root.join(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR);
    let runner_path = periodic_root.join(CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME);
    let unquoted_runner = runner_path.to_string_lossy().to_string();
    let quoted_runner = shell_quote_if_needed(&unquoted_runner);
    let is_user_runner = |command: &str| command == unquoted_runner || command == quoted_runner;

    let removed_hook = match harness {
        Harness::Claude => match scope {
            InstallScope::Project => {
                let project_root = integration_path
                    .parent()
                    .and_then(Path::parent)
                    .unwrap_or(Path::new(""));
                let relative = project_relative_runner_path(&runner_path, project_root);
                let portable = format!("\"$CLAUDE_PROJECT_DIR\"/{relative}");
                remove_claude_session_start_hook(integration_path, |command| {
                    command == portable || is_absolute_project_runner_command(command, &relative)
                })?
            }
            InstallScope::User => {
                remove_claude_session_start_hook(integration_path, is_user_runner)?
            }
        },
        Harness::Cursor => match scope {
            InstallScope::Project => {
                let project_root = integration_path
                    .parent()
                    .and_then(Path::parent)
                    .unwrap_or(Path::new(""));
                let relative = project_relative_runner_path(&runner_path, project_root);
                remove_cursor_hook(integration_path, |command| {
                    command == relative || is_absolute_project_runner_command(command, &relative)
                })?
            }
            InstallScope::User => remove_cursor_hook(integration_path, is_user_runner)?,
        },
        Harness::Codex => remove_codex_managed_notify(integration_path, &runner_path)?,
        Harness::Opencode => {
            let ours = render_opencode_periodic_update_plugin(&runner_path)?;
            if fs::read_to_string(integration_path).is_ok_and(|content| content == ours) {
                remove_user_file_with_backup(integration_path)?;
                true
            } else {
                false
            }
        }
        Harness::Goose => remove_guidance_block(
            integration_path,
            &render_goose_periodic_update_block(&runner_path),
        )?,
        Harness::Antigravity => remove_guidance_block(
            integration_path,
            &render_antigravity_periodic_update_block(&runner_path),
        )?,
        Harness::Auto => false,
    };

    let mut notes = Vec::new();
    if removed_hook {
        let original_path =
            fs::canonicalize(integration_path).unwrap_or_else(|_| integration_path.clone());
        let backup_path = config_files_written()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&original_path)
            .and_then(|write| write.backup_path.clone());
        let backup_note = backup_path
            .map(|path| format!(" The file before the change is at {}.", path.display()))
            .unwrap_or_default();
        notes.push(format!(
            "Removed the update check an earlier `codemod ai` added to {} (--update-policy manual).{backup_note}",
            integration_path.display(),
        ));
    }

    // The runner is Codemod's alone: delete it when it is exactly what an
    // install with an update check writes.
    let state_path = periodic_root.join(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME);
    let runner_is_ours = fs::read_to_string(&runner_path).is_ok_and(|content| {
        [PeriodicUpdatePolicy::Notify, PeriodicUpdatePolicy::AutoSafe]
            .into_iter()
            .any(|policy| {
                let script = build_periodic_update_runner_script(
                    harness,
                    scope,
                    policy,
                    &state_path,
                    runtime_paths,
                );
                // Runners from before the update-check flag are the same without it.
                content == script
                    || content == script.replace(&format!(" '{UPDATE_CHECK_FLAG}'"), "")
            })
    });
    if runner_is_ours {
        let _ = fs::remove_file(&runner_path);
        let _ = fs::remove_file(&state_path);
        let _ = fs::remove_dir(&periodic_root);
        if !removed_hook {
            notes.push(format!(
                "Removed the update runner {} (--update-policy manual).",
                runner_path.display()
            ));
        }
    }
    Ok(notes)
}

/// Codex layers a project `.codex/config.toml` on top of the user config, so a
/// project-level `notify` replaces the user's own `notify` integration. Returns
/// the user config path when a project install would shadow a user-managed
/// (non-Codemod) `notify` entry.
fn codex_user_notify_shadowed_by_project_install(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> Option<PathBuf> {
    if harness != Harness::Codex || !matches!(scope, InstallScope::Project) {
        return None;
    }
    let user_config_path = runtime_paths
        .codex_home
        .as_ref()?
        .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
    let document = fs::read_to_string(&user_config_path)
        .ok()?
        .parse::<DocumentMut>()
        .ok()?;
    document.get("notify")?;
    match read_notify_command(&document) {
        Ok(Some(notify)) if is_codemod_periodic_notify_command(&notify) => None,
        _ => Some(user_config_path),
    }
}

fn is_codemod_periodic_notify_command(notify: &[String]) -> bool {
    let runner_suffix = Path::new(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR)
        .join(CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME);
    matches!(notify, [shell, runner] if shell == "sh" && Path::new(runner).ends_with(&runner_suffix))
}

fn read_notify_command(document: &DocumentMut) -> AdapterResult<Option<Vec<String>>> {
    let Some(item) = document.get("notify") else {
        return Ok(None);
    };
    let Some(array) = item.as_array() else {
        return Err(HarnessAdapterError::InstallFailed(
            "Codex config has non-array `notify` entry".to_string(),
        ));
    };

    let mut values = Vec::with_capacity(array.len());
    for value in array.iter() {
        let Some(raw) = value.as_str() else {
            return Err(HarnessAdapterError::InstallFailed(
                "Codex config `notify` array must contain only strings".to_string(),
            ));
        };
        values.push(raw.to_string());
    }

    Ok(Some(values))
}

fn upsert_antigravity_periodic_update_hints(
    hints_path: &Path,
    runner_path: &Path,
) -> AdapterResult<bool> {
    let existing = if hints_path.exists() {
        fs::read_to_string(hints_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read Antigravity periodic guidance {}: {error}",
                hints_path.display()
            ))
        })?
    } else {
        String::new()
    };

    let block = render_antigravity_periodic_update_block(runner_path);
    let updated = upsert_managed_block(
        &existing,
        CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_BEGIN,
        CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_END,
        &block,
    );
    if updated == existing {
        return Ok(false);
    }

    write_file_if_changed(hints_path, updated.as_bytes())
}

fn render_antigravity_periodic_update_block(runner_path: &Path) -> String {
    format!(
        "{begin}\nRun this command when a session starts to keep codemod-managed assets fresh (cooldown + quiet no-update behavior):\n`{runner}`\n{end}\n",
        begin = CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_BEGIN,
        runner = runner_path.display(),
        end = CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_END,
    )
}

/// Ordered launchers for generated Codemod CLI invocations.
///
/// User-scoped files stay on one machine, so they may prefer the installing
/// executable, unless it lives in the npx cache, which npm can prune or replace.
/// Project-scoped files are shared across machines and never reference
/// machine-local executables.
fn codemod_cli_invocation_candidates(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> Vec<CodemodCliInvocation> {
    if scope == InstallScope::Project {
        return vec![codemod_cli_npx_invocation()];
    }
    let mut invocations = Vec::new();
    if let (InstallScope::User, Some(current_executable)) =
        (scope, runtime_paths.current_executable.as_ref())
    {
        if !is_npx_cache_path(current_executable) {
            invocations.push(CodemodCliInvocation {
                command: current_executable.to_string_lossy().to_string(),
                args_prefix: Vec::new(),
            });
        }
    }
    invocations.push(CodemodCliInvocation {
        command: CODEMOD_CLI_COMMAND.to_string(),
        args_prefix: Vec::new(),
    });
    invocations.push(codemod_cli_npx_invocation());
    invocations
}

fn is_npx_cache_path(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == NPX_CACHE_DIR_NAME)
}

/// `npx -y codemod` at its `latest` tag: the update check runs the newest CLI, which
/// refreshes the skills to its own versions.
fn codemod_cli_npx_invocation() -> CodemodCliInvocation {
    CodemodCliInvocation {
        command: NPX_COMMAND.to_string(),
        args_prefix: vec![
            NPX_YES_ARG.to_string(),
            format!("{CODEMOD_NPM_PACKAGE}@latest"),
        ],
    }
}

fn is_explicit_command_path(command: &str) -> bool {
    command.contains('/') || command.contains('\\')
}

fn render_shell_invocation_attempt(invocation: &CodemodCliInvocation, args: &[String]) -> String {
    let command_line = shell_command_line(&invocation.command, &invocation.with_args(args));
    let quoted_command = shell_single_quote(&invocation.command);
    if is_explicit_command_path(&invocation.command) {
        format!("if [ -x {quoted_command} ]; then\n  {command_line}\n  exit $?\nfi")
    } else {
        format!(
            "if command -v {quoted_command} >/dev/null 2>&1; then\n  {command_line}\n  exit $?\nfi"
        )
    }
}

fn shell_command_line(command: &str, args: &[String]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(shell_single_quote(command));
    parts.extend(args.iter().map(|arg| shell_single_quote(arg)));
    parts.join(" ")
}

fn shell_single_quote(value: &str) -> String {
    let escaped = value.replace('\'', "'\"'\"'");
    format!("'{escaped}'")
}

fn write_file_if_changed(path: &Path, bytes: &[u8]) -> AdapterResult<bool> {
    if let Some(parent_dir) = path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    if path.exists() {
        let existing = fs::read(path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read {}: {error}",
                path.display()
            ))
        })?;
        if existing == bytes {
            return Ok(false);
        }
    }

    fs::write(path, bytes).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!("Failed to write {}: {error}", path.display()))
    })?;
    Ok(true)
}

/// Suffix of the copy `codemod ai` keeps of a harness config file before it
/// changes it: `~/.claude.json` is backed up to `~/.claude.json.codemod-backup`.
pub const CONFIG_BACKUP_SUFFIX: &str = ".codemod-backup";

fn config_backup_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(CONFIG_BACKUP_SUFFIX);
    path.with_file_name(name)
}

fn back_up_config_file(path: &Path, bytes: &[u8]) -> AdapterResult<PathBuf> {
    let base = config_backup_path(path);
    let save = || -> std::io::Result<PathBuf> {
        let parent = base
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(bytes)?;
        if let Ok(metadata) = fs::metadata(path) {
            temp.as_file().set_permissions(metadata.permissions())?;
        }
        temp.as_file().sync_all()?;
        let mut suffix = 0u64;
        loop {
            let candidate = if suffix == 0 {
                base.clone()
            } else {
                let mut name = base.as_os_str().to_os_string();
                name.push(format!(".{suffix}"));
                PathBuf::from(name)
            };
            match temp.persist_noclobber(&candidate) {
                Ok(_) => return Ok(candidate),
                Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => {
                    temp = error.file;
                    suffix += 1;
                }
                Err(error) => return Err(error.into()),
            }
        }
    };
    save().map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to back up {} at {}: {error}",
            path.display(),
            base.display()
        ))
    })
}

struct ConfigFileWrite {
    bytes: Option<Vec<u8>>,
    backup_path: Option<PathBuf>,
}

/// What this process last wrote to each config file, so a second change in
/// one run (the MCP entry, then the update hook) keeps the backup of what the
/// user had instead of replacing it with our first write.
fn config_files_written() -> &'static std::sync::Mutex<HashMap<PathBuf, ConfigFileWrite>> {
    static WRITTEN: std::sync::OnceLock<std::sync::Mutex<HashMap<PathBuf, ConfigFileWrite>>> =
        std::sync::OnceLock::new();
    WRITTEN.get_or_init(Default::default)
}

fn require_writable_config_path(path: &Path) -> AdapterResult<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() || metadata.permissions().readonly() => {
            Err(HarnessAdapterError::InstallFailed(format!(
                "Left {} unchanged because it is a symlink or read-only.",
                path.display()
            )))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(HarnessAdapterError::InstallFailed(format!(
            "Failed to inspect {}: {error}",
            path.display()
        ))),
    }
}

/// Writes a harness config file that the user (or the harness) also edits,
/// such as `~/.claude.json`, `.cursor/mcp.json` or `~/.codex/config.toml`.
/// Unchanged content isn't written. Otherwise the current file is first copied
/// next to it (see [`CONFIG_BACKUP_SUFFIX`]), unless it is what this process
/// wrote there, then replaced atomically, so a crash mid-write can't leave
/// half a file. A symlinked config (dotfiles) is written through to its target.
fn write_user_config_file(path: &Path, bytes: &[u8]) -> AdapterResult<bool> {
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut written = config_files_written()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let existing = fs::read(&path);
    if existing.as_ref().is_ok_and(|existing| existing == bytes) {
        return Ok(false);
    }
    // The path above is canonical when a dotfiles link has a target. A
    // dangling link can't be canonicalized and must not be replaced.
    require_writable_config_path(&path)?;
    let backup_path = match existing {
        Ok(existing)
            if written.get(&path).and_then(|write| write.bytes.as_ref()) == Some(&existing) =>
        {
            written
                .get(&path)
                .and_then(|write| write.backup_path.clone())
        }
        Ok(existing) => Some(back_up_config_file(&path, &existing)?),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => {
            return Err(HarnessAdapterError::InstallFailed(format!(
                "Failed to read {}: {error}",
                path.display()
            )))
        }
    };
    write_atomic(&path, bytes)?;
    // Canonical now that the file exists, as the next call looks it up.
    let path = fs::canonicalize(&path).unwrap_or(path);
    written.insert(
        path,
        ConfigFileWrite {
            bytes: Some(bytes.to_vec()),
            backup_path,
        },
    );
    Ok(true)
}

/// Reads a config file, or `None` when it doesn't exist yet.
fn read_optional_config(path: &Path, label: &str) -> AdapterResult<Option<String>> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(HarnessAdapterError::InstallFailed(format!(
            "Failed to read {label} {}: {error}",
            path.display()
        ))),
    }
}

/// Parses a JSON config file (comments and trailing commas allowed, as Cursor
/// and OpenCode accept them). A missing or empty file is an empty object. A
/// file that doesn't parse is an error, and nothing is written.
fn parse_json_config(content: Option<&str>, path: &Path, label: &str) -> AdapterResult<Value> {
    let Some(content) = content else {
        return Ok(json!({}));
    };
    let value = parse_jsonc_value(content).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "{label} {} is not valid JSON, so codemod ai left it as it is: {error}",
            path.display()
        ))
    })?;
    match value {
        None => Ok(json!({})),
        Some(value @ Value::Object(_)) => Ok(value),
        Some(_) => Err(HarnessAdapterError::InstallFailed(format!(
            "{label} {} must contain a top-level JSON object",
            path.display()
        ))),
    }
}

/// Writes `updated` to a JSON config file that held `current` (parsed from
/// `original`). Only the values that differ are edited in the file's text, so
/// the user's formatting, key order, comments and every other key stay as
/// they are. A new file is written pretty-printed.
fn write_json_config(
    path: &Path,
    original: Option<&str>,
    current: &Value,
    updated: &Value,
) -> AdapterResult<bool> {
    if original.is_some() && current == updated {
        return Ok(false);
    }
    let edited = original
        .filter(|text| !text.trim().is_empty())
        .and_then(|text| edit_json_text(text, current, updated));
    let content = match edited {
        Some(content) => content,
        None => {
            let serialized = serde_json::to_string_pretty(updated).map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "Failed to serialize {}: {error}",
                    path.display()
                ))
            })?;
            format!("{serialized}\n")
        }
    };
    write_user_config_file(path, content.as_bytes())
}

/// Edits the JSON(C) text `original`, which parses to `current`, so it parses
/// to `updated`, touching only what differs. `None` when the text can't be
/// edited in place; the result is checked by parsing it again.
fn edit_json_text(original: &str, current: &Value, updated: &Value) -> Option<String> {
    let (Value::Object(current), Value::Object(updated)) = (current, updated) else {
        return None;
    };
    let root = CstRootNode::parse(original, &jsonc_parser::ParseOptions::default()).ok()?;
    sync_json_object(&root.object_value()?, current, updated)?;
    let mut edited = root.to_string();
    if original.ends_with('\n') && !edited.ends_with('\n') {
        edited.push('\n');
    }
    (parse_jsonc_value(&edited).ok()?.as_ref() == Some(&Value::Object(updated.clone())))
        .then_some(edited)
}

fn sync_json_object(
    object: &jsonc_parser::cst::CstObject,
    current: &serde_json::Map<String, Value>,
    updated: &serde_json::Map<String, Value>,
) -> Option<()> {
    for key in current.keys().filter(|key| !updated.contains_key(*key)) {
        object.get(key)?.remove();
    }
    for (key, new_value) in updated {
        match current.get(key) {
            None => {
                object.append(key, json_value_to_cst_input(new_value));
            }
            Some(old_value) if old_value == new_value => {}
            Some(old_value) => {
                let prop = object.get(key)?;
                match (old_value, new_value, prop.value()?) {
                    (Value::Object(old), Value::Object(new), node)
                        if node.as_object().is_some() =>
                    {
                        sync_json_object(&node.as_object()?, old, new)?
                    }
                    (Value::Array(old), Value::Array(new), node) if node.as_array().is_some() => {
                        sync_json_array(&node.as_array()?, old, new)?
                    }
                    _ => prop.set_value(json_value_to_cst_input(new_value)),
                }
            }
        }
    }
    Some(())
}

/// Edits an array element by element: changed elements in place, removed ones
/// dropped and new ones appended, so the user's other elements keep their
/// formatting and comments.
fn sync_json_array(
    array: &jsonc_parser::cst::CstArray,
    current: &[Value],
    updated: &[Value],
) -> Option<()> {
    let elements = array.elements();
    if elements.len() != current.len() {
        return None;
    }
    if current.len() == updated.len() {
        for (index, (old, new)) in current.iter().zip(updated).enumerate() {
            if old == new {
                continue;
            }
            let element = elements[index].clone();
            match (old, new) {
                (Value::Object(old), Value::Object(new)) if element.as_object().is_some() => {
                    sync_json_object(&element.as_object()?, old, new)?
                }
                (Value::Array(old), Value::Array(new)) if element.as_array().is_some() => {
                    sync_json_array(&element.as_array()?, old, new)?
                }
                _ => {
                    element.remove();
                    array.insert(index, json_value_to_cst_input(new));
                }
            }
        }
        return Some(());
    }
    // Keep the elements `updated` starts with, in order; drop the others and
    // append the rest of `updated`.
    let mut kept = 0;
    let mut removed = Vec::new();
    for (index, old) in current.iter().enumerate() {
        if updated.get(kept) == Some(old) {
            kept += 1;
        } else {
            removed.push(index);
        }
    }
    for index in removed.into_iter().rev() {
        elements[index].clone().remove();
    }
    for new in &updated[kept..] {
        array.append(json_value_to_cst_input(new));
    }
    Some(())
}

#[cfg(unix)]
fn ensure_executable_permissions(path: &Path) -> AdapterResult<()> {
    let metadata = fs::metadata(path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read file metadata {}: {error}",
            path.display()
        ))
    })?;
    let mut permissions = metadata.permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to set executable permissions on {}: {error}",
            path.display()
        ))
    })?;
    Ok(())
}

pub(crate) fn upsert_skill_discovery_guides_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    upsert_skill_discovery_guides_with_runtime_and_command_status(
        harness,
        scope,
        mcs_command_is_available(harness, scope),
        true,
        runtime_paths,
    )
}

fn upsert_skill_discovery_guides_with_runtime_and_command_status(
    harness: Harness,
    scope: InstallScope,
    command_available: bool,
    create_missing: bool,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    let skill_root_hint = skill_root_hint_for_scope(harness, scope)?;
    let discovery_block =
        render_skill_discovery_block(harness, &skill_root_hint, command_available);
    let discovery_paths = discovery_guide_paths_with_runtime(harness, scope, runtime_paths)?;
    let mut updated_files = Vec::new();

    for file_path in discovery_paths {
        if upsert_discovery_block_in_file(&file_path, &discovery_block, create_missing)? {
            updated_files.push(file_path);
        }
    }

    Ok(updated_files)
}

fn discovery_guide_paths_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    let docs_root = match (harness, scope) {
        (_, InstallScope::Project) => runtime_paths.cwd.clone(),
        (Harness::Goose, InstallScope::User) => runtime_paths
            .home_dir
            .clone()
            .map(|home| home.join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR))
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            })?,
        (_, InstallScope::User) => runtime_paths.home_dir.clone().ok_or_else(|| {
            HarnessAdapterError::InstallFailed(
                "Could not determine home directory for --user install".to_string(),
            )
        })?,
    };

    let paths = match harness {
        Harness::Claude => vec![docs_root.join(CLAUDE_GUIDE_FILE_NAME)],
        Harness::Opencode => vec![docs_root.join(AGENTS_GUIDE_FILE_NAME)],
        Harness::Goose => vec![
            docs_root.join(AGENTS_GUIDE_FILE_NAME),
            goose_hints_path_for_scope(scope, runtime_paths)?,
        ],
        Harness::Cursor => vec![docs_root.join(AGENTS_GUIDE_FILE_NAME)],
        Harness::Codex | Harness::Antigravity => vec![docs_root.join(AGENTS_GUIDE_FILE_NAME)],
        Harness::Auto => {
            return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
        }
    };

    Ok(paths)
}

pub(crate) fn skill_root_hint_for_scope(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<String> {
    Ok(match scope {
        InstallScope::Project => match harness {
            Harness::Claude => ".claude/skills".to_string(),
            Harness::Goose => ".goose/skills".to_string(),
            Harness::Opencode => ".opencode/skills".to_string(),
            Harness::Cursor => ".cursor/skills".to_string(),
            Harness::Codex => ".agents/skills".to_string(),
            Harness::Antigravity => ".agents/skills".to_string(),
            Harness::Auto => {
                return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
            }
        },
        InstallScope::User => match harness {
            Harness::Claude => "~/.claude/skills".to_string(),
            Harness::Goose => "~/.config/goose/skills".to_string(),
            Harness::Opencode => "~/.opencode/skills".to_string(),
            Harness::Cursor => "~/.cursor/skills".to_string(),
            Harness::Codex => "~/.agents/skills".to_string(),
            Harness::Antigravity => "~/.gemini/antigravity/skills".to_string(),
            Harness::Auto => {
                return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
            }
        },
    })
}

fn render_skill_discovery_block(
    harness: Harness,
    skill_root_hint: &str,
    command_available: bool,
) -> String {
    let command_line = if command_available {
        format!("- Or start with the `/{MCS_COMMAND_NAME}` command.\n")
    } else {
        String::new()
    };
    let mcp_line = if harness_supports_mcp(harness) {
        "- The `codemod` MCP server gives the same tools. Without it, run them from the terminal: `npx codemod ai tools` lists them.\n".to_string()
    } else {
        "- Run Codemod's tools from the terminal: `npx codemod ai tools` lists them.\n".to_string()
    };
    format!(
        "{SKILL_DISCOVERY_SECTION_BEGIN}
## Codemod
Added by `npx codemod ai`. Codemod makes one change across many files with a script instead of by hand: library and framework migrations, deprecated APIs, renames across files, codebase-wide security or cleanup sweeps.

- For a change like that, read the Codemod skill first: `{skill_root_hint}/{MCS_SKILL_DIR_NAME}/SKILL.md`.
{command_line}{mcp_line}- See the installed Codemod skills: `npx codemod ai list --harness {}`

{SKILL_DISCOVERY_SECTION_END}",
        harness.as_str(),
    )
}

fn upsert_discovery_block_in_file(
    file_path: &Path,
    block: &str,
    create_missing: bool,
) -> AdapterResult<bool> {
    let existing = if file_path.exists() {
        fs::read_to_string(file_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read {}: {error}",
                file_path.display()
            ))
        })?
    } else {
        String::new()
    };

    if !create_missing && !existing.contains(SKILL_DISCOVERY_SECTION_BEGIN) {
        return Ok(false);
    }
    let updated = upsert_managed_discovery_block(&existing, block);
    if updated == existing {
        return Ok(false);
    }

    if let Some(parent_dir) = file_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    fs::write(file_path, updated).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to write {}: {error}",
            file_path.display()
        ))
    })?;

    Ok(true)
}

fn upsert_managed_discovery_block(existing: &str, block: &str) -> String {
    upsert_managed_block(
        existing,
        SKILL_DISCOVERY_SECTION_BEGIN,
        SKILL_DISCOVERY_SECTION_END,
        block,
    )
}

fn upsert_managed_block(
    existing: &str,
    begin_marker: &str,
    end_marker: &str,
    block: &str,
) -> String {
    let mut existing = std::borrow::Cow::Borrowed(existing);
    if let Some(begin_index) = existing.find(begin_marker) {
        let after_begin = begin_index + begin_marker.len();
        match existing[after_begin..].find(end_marker) {
            Some(relative_end) => {
                let end_start = after_begin + relative_end;
                // A begin marker whose end marker was deleted, followed by a
                // complete block: replace only the complete one.
                let begin_index = existing[after_begin..end_start]
                    .rfind(begin_marker)
                    .map_or(begin_index, |nested| after_begin + nested);
                let end_index = end_start + end_marker.len();
                let mut updated = String::new();
                updated.push_str(&existing[..begin_index]);
                updated.push_str(block);
                updated.push_str(&existing[end_index..]);
                return updated;
            }
            None => {
                // The end marker was deleted by hand: drop the stray begin
                // marker line and add a fresh block, keeping the text after it.
                let line_end = existing[after_begin..]
                    .find('\n')
                    .map_or(existing.len(), |offset| after_begin + offset + 1);
                let mut without_marker = existing[..begin_index].to_string();
                without_marker.push_str(&existing[line_end..]);
                existing = std::borrow::Cow::Owned(without_marker);
            }
        }
    }
    let existing: &str = &existing;

    if existing.trim().is_empty() {
        return format!("{block}\n");
    }

    let mut updated = existing.trim_end_matches('\n').to_string();
    updated.push_str("\n\n");
    updated.push_str(block);
    updated.push('\n');
    updated
}

/// The managed files this run wrote.
#[derive(Clone, Copy, Debug)]
pub enum WrittenFiles<'a> {
    /// Setup ran: it wrote (or checked) every component.
    Setup(&'a [ManagedFileWrite]),
    /// `codemod ai update` wrote only these.
    Only(&'a [ManagedFileWrite]),
}

/// Ownership evidence for a successfully applied remote file. Fingerprint the
/// bytes we supplied to the writer, not whatever is on disk afterward.
#[derive(Clone, Debug)]
pub struct ManagedFileWrite {
    pub component_id: String,
    pub path: PathBuf,
    pub fingerprint: String,
}

/// Records the components `codemod ai` manages. Only a file this run wrote
/// gets the fingerprint of what is on disk now. Any other keeps its recorded
/// fingerprint, so a hand edit made since isn't recorded as Codemod's and
/// later replaced or removed without asking.
pub fn persist_managed_install_state(
    harness: Harness,
    scope: InstallScope,
    components: &[ManagedComponentSnapshot],
    written: WrittenFiles<'_>,
) -> AdapterResult<ManagedStateWriteResult> {
    let runtime_paths = RuntimePaths::current()?;
    persist_managed_install_state_with_options(harness, scope, components, written, &runtime_paths)
}

pub fn read_managed_install_state(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<Option<ManagedStateReadResult>> {
    let runtime_paths = RuntimePaths::current()?;
    read_managed_install_state_with_runtime(harness, scope, &runtime_paths)
}

#[cfg(test)]
fn persist_managed_install_state_with_runtime(
    harness: Harness,
    scope: InstallScope,
    components: &[ManagedComponentSnapshot],
    runtime_paths: &RuntimePaths,
) -> AdapterResult<ManagedStateWriteResult> {
    persist_managed_install_state_with_options(
        harness,
        scope,
        components,
        WrittenFiles::Setup(&[]),
        runtime_paths,
    )
}

fn persist_managed_install_state_with_options(
    harness: Harness,
    scope: InstallScope,
    components: &[ManagedComponentSnapshot],
    written: WrittenFiles<'_>,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<ManagedStateWriteResult> {
    let state_path = managed_state_path_for_harness(harness, scope, runtime_paths)?;
    let lock_guard = acquire_managed_state_lock(&state_path)?;
    let root = state_paths_root(scope, runtime_paths);
    let mut expected_state = build_managed_install_state(harness, scope, components, root);
    let previous = read_managed_install_state_if_present(&state_path)
        .ok()
        .flatten();
    if let Some(previous) = &previous {
        expected_state.removed = previous.removed.clone();
    }
    // Match by the file the entry names, not its spelling: a state before
    // 2.3.0 can record an absolute path where the new one is relative.
    let resolved = |entry: &ManagedInstallStateComponent| {
        normalize_lexically(&state_path_from_string(&entry.path, root))
    };
    if matches!(written, WrittenFiles::Only(_)) {
        for component in &mut expected_state.components {
            component.fingerprint = previous.as_ref().and_then(|previous| {
                previous
                    .components
                    .iter()
                    .find(|recorded| {
                        recorded.id == component.id && resolved(recorded) == resolved(component)
                    })
                    .and_then(|recorded| recorded.fingerprint.clone())
            });
        }
    }
    if let Some(previous) = previous {
        // Setup enumerates bundled files, not additional files from an earlier
        // archive. Keep their old fingerprints, including if they were edited.
        for mut recorded in previous.components {
            let path = resolved(&recorded);
            if recorded.kind == ManagedComponentKind::Skill.as_str()
                && path.is_file()
                && !expected_state
                    .components
                    .iter()
                    .any(|entry| resolved(entry) == path)
                && components.iter().any(|owner| {
                    owner.kind == ManagedComponentKind::Skill
                        && recorded.id.starts_with(&format!("{}-file:", owner.id))
                        && owner
                            .path
                            .parent()
                            .is_some_and(|parent| path.starts_with(normalize_lexically(parent)))
                })
            {
                recorded.path = state_path_string(&path, root);
                expected_state.components.push(recorded);
            }
        }
    }
    let writes = match written {
        WrittenFiles::Setup(writes) | WrittenFiles::Only(writes) => writes,
    };
    for write in writes {
        let path = normalize_lexically(&write.path);
        if let Some(entry) = expected_state
            .components
            .iter_mut()
            .find(|entry| resolved(entry) == path)
        {
            entry.fingerprint = Some(write.fingerprint.clone());
        } else {
            // Only a skill archive can install paths not in the component list.
            let path = state_path_string(&path, root);
            expected_state
                .components
                .push(ManagedInstallStateComponent {
                    id: format!("{}-file:{path}", write.component_id),
                    kind: ManagedComponentKind::Skill.as_str().to_string(),
                    path,
                    version: None,
                    fingerprint: Some(write.fingerprint.clone()),
                });
        }
    }
    sort_managed_components(&mut expected_state.components);
    let result = persist_managed_install_state_locked(&state_path, &expected_state);
    lock_guard.release();
    result
}

fn read_managed_install_state_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<ManagedStateReadResult>> {
    let state_path = managed_state_path_for_harness(harness, scope, runtime_paths)?;
    let Some(state) = read_managed_install_state_if_present(&state_path)? else {
        return Ok(None);
    };
    let components = managed_components_from_state(&state, state_paths_root(scope, runtime_paths))?;
    Ok(Some(ManagedStateReadResult {
        path: state_path,
        components,
    }))
}

fn persist_managed_install_state_locked(
    state_path: &Path,
    expected_state: &ManagedInstallState,
) -> AdapterResult<ManagedStateWriteResult> {
    let existing_state = read_managed_install_state_if_present(state_path)?;

    if existing_state.as_ref() == Some(expected_state) {
        return Ok(ManagedStateWriteResult {
            path: state_path.to_path_buf(),
            status: ManagedStateWriteStatus::Unchanged,
        });
    }

    if let Some(parent_dir) = state_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create managed state directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    let serialized = serde_json::to_string_pretty(expected_state).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to serialize managed install state {}: {error}",
            state_path.display()
        ))
    })?;

    write_atomic(state_path, format!("{serialized}\n").as_bytes())?;

    let status = if existing_state.is_some() {
        ManagedStateWriteStatus::Updated
    } else {
        ManagedStateWriteStatus::Created
    };

    Ok(ManagedStateWriteResult {
        path: state_path.to_path_buf(),
        status,
    })
}

fn managed_state_path_for_harness(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => Ok(match harness {
            Harness::Claude => runtime_paths.cwd.join(".claude"),
            Harness::Goose => runtime_paths.cwd.join(".goose"),
            Harness::Opencode => runtime_paths.cwd.join(".opencode"),
            Harness::Cursor => runtime_paths.cwd.join(".cursor"),
            Harness::Codex => runtime_paths.cwd.join(CODEX_CONFIG_DIR_NAME),
            Harness::Antigravity => runtime_paths.cwd.join(ANTIGRAVITY_WORKSPACE_ROOT),
            Harness::Auto => {
                return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
            }
        }
        .join(CODEMOD_MANAGED_STATE_RELATIVE_PATH)),
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| match harness {
                Harness::Claude => home.join(".claude"),
                Harness::Goose => home.join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR),
                Harness::Opencode => home.join(".opencode"),
                Harness::Cursor => home.join(".cursor"),
                Harness::Codex => home.join(CODEX_CONFIG_DIR_NAME),
                Harness::Antigravity => home.join(ANTIGRAVITY_USER_ROOT),
                Harness::Auto => PathBuf::new(),
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            })
            .and_then(|root| {
                if root.as_os_str().is_empty() {
                    Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()))
                } else {
                    Ok(root.join(CODEMOD_MANAGED_STATE_RELATIVE_PATH))
                }
            }),
    }
}

fn acquire_managed_state_lock(state_path: &Path) -> AdapterResult<ManagedStateLockGuard> {
    acquire_managed_state_lock_with_policy(state_path, ManagedStateLockPolicy::default_policy())
}

fn acquire_managed_state_lock_with_policy(
    state_path: &Path,
    policy: ManagedStateLockPolicy,
) -> AdapterResult<ManagedStateLockGuard> {
    let lock_path = managed_state_lock_path(state_path)?;
    if let Some(parent_dir) = lock_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create managed state lock directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    let started_at = Instant::now();
    loop {
        match try_create_managed_state_lock(&lock_path) {
            Ok(()) => {
                return Ok(ManagedStateLockGuard {
                    path: lock_path,
                    released: false,
                });
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if maybe_recover_stale_managed_state_lock(&lock_path, policy.stale_after)? {
                    continue;
                }
                if started_at.elapsed() >= policy.timeout {
                    return Err(HarnessAdapterError::InstallFailed(format!(
                        "Managed state lock acquisition timed out after {}ms (retry {}ms) for {}",
                        policy.timeout.as_millis(),
                        policy.retry_interval.as_millis(),
                        state_path.display()
                    )));
                }
                sleep(policy.retry_interval);
            }
            Err(error) => {
                return Err(HarnessAdapterError::InstallFailed(format!(
                    "Failed to acquire managed state lock {}: {error}",
                    lock_path.display()
                )));
            }
        }
    }
}

fn managed_state_lock_path(state_path: &Path) -> AdapterResult<PathBuf> {
    let parent_dir = state_path.parent().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(format!(
            "Managed state path {} is missing a parent directory",
            state_path.display()
        ))
    })?;
    let file_name = state_path.file_name().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(format!(
            "Managed state path {} is missing a file name",
            state_path.display()
        ))
    })?;
    let mut lock_name: OsString = file_name.to_os_string();
    lock_name.push(".lock");
    Ok(parent_dir.join(lock_name))
}

fn try_create_managed_state_lock(lock_path: &Path) -> std::io::Result<()> {
    let mut lock_file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(lock_path)?;
    let metadata = ManagedStateLockMetadata {
        pid: std::process::id(),
        acquired_at_epoch_secs: now_epoch_secs(),
    };
    let serialized = serde_json::to_vec(&metadata).map_err(std::io::Error::other)?;
    lock_file.write_all(&serialized)?;
    lock_file.flush()?;
    Ok(())
}

fn maybe_recover_stale_managed_state_lock(
    lock_path: &Path,
    stale_after: Duration,
) -> AdapterResult<bool> {
    let is_stale = is_managed_state_lock_stale(lock_path, stale_after)?;
    if !is_stale {
        return Ok(false);
    }

    fs::remove_file(lock_path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to remove stale managed state lock {}: {error}",
            lock_path.display()
        ))
    })?;
    Ok(true)
}

fn is_managed_state_lock_stale(lock_path: &Path, stale_after: Duration) -> AdapterResult<bool> {
    let payload = fs::read(lock_path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read managed state lock {}: {error}",
            lock_path.display()
        ))
    })?;

    match serde_json::from_slice::<ManagedStateLockMetadata>(&payload) {
        Ok(metadata) => {
            let age_secs = now_epoch_secs().saturating_sub(metadata.acquired_at_epoch_secs);
            Ok(age_secs > stale_after.as_secs())
        }
        Err(_) => {
            let metadata = fs::metadata(lock_path).map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "Failed to inspect managed state lock {}: {error}",
                    lock_path.display()
                ))
            })?;
            let modified_at = metadata.modified().map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "Failed to read managed state lock timestamp {}: {error}",
                    lock_path.display()
                ))
            })?;
            let age_secs = age_from_system_time_secs(modified_at);
            Ok(age_secs > stale_after.as_secs())
        }
    }
}

fn release_managed_state_lock(lock_path: &Path) -> std::io::Result<()> {
    match fs::remove_file(lock_path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> AdapterResult<()> {
    let parent_dir = path.parent().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(format!(
            "Managed state path {} is missing a parent directory",
            path.display()
        ))
    })?;
    fs::create_dir_all(parent_dir).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to create directory {}: {error}",
            parent_dir.display()
        ))
    })?;

    let temp_path = atomic_temp_path(path)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp_path)
        .map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to open temp file {} for atomic write: {error}",
                temp_path.display()
            ))
        })?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(&temp_path);
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Failed to write temp file {} for atomic write: {error}",
            temp_path.display()
        )));
    }
    drop(file);
    if let Ok(metadata) = fs::metadata(path) {
        let _ = fs::set_permissions(&temp_path, metadata.permissions());
    }

    fs::rename(&temp_path, path).map_err(|error| {
        let _ = fs::remove_file(&temp_path);
        HarnessAdapterError::InstallFailed(format!(
            "Failed to atomically replace {}: {error}",
            path.display()
        ))
    })?;
    Ok(())
}

fn atomic_temp_path(path: &Path) -> AdapterResult<PathBuf> {
    let parent_dir = path.parent().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(format!(
            "Managed state path {} is missing a parent directory",
            path.display()
        ))
    })?;
    let file_name = path.file_name().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(format!(
            "Managed state path {} is missing a file name",
            path.display()
        ))
    })?;
    let mut temp_name: OsString = file_name.to_os_string();
    temp_name.push(format!(
        ".tmp.{}.{}",
        std::process::id(),
        now_epoch_millis()
    ));
    Ok(parent_dir.join(temp_name))
}

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn now_epoch_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn age_from_system_time_secs(system_time: SystemTime) -> u64 {
    SystemTime::now()
        .duration_since(system_time)
        .unwrap_or_default()
        .as_secs()
}

fn read_managed_install_state_if_present(
    path: &Path,
) -> AdapterResult<Option<ManagedInstallState>> {
    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read managed install state {}: {error}",
            path.display()
        ))
    })?;

    match serde_json::from_str::<ManagedInstallState>(&content) {
        Ok(state) => Ok(Some(state)),
        Err(_) => Ok(None),
    }
}

/// The folder a project install's state paths are relative to: the project,
/// so the state file reads the same in every clone and is not rewritten by
/// the session hook in each one. A user install keeps absolute paths.
fn state_paths_root(scope: InstallScope, runtime_paths: &RuntimePaths) -> Option<&Path> {
    match scope {
        InstallScope::Project => Some(runtime_paths.cwd.as_path()),
        InstallScope::User => None,
    }
}

/// `path` as the state file records it: relative to `root` with `/`
/// separators when it is inside `root`, absolute otherwise.
fn state_path_string(path: &Path, root: Option<&Path>) -> String {
    match root.and_then(|root| path.strip_prefix(root).ok()) {
        Some(relative) => relative
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/"),
        None => path.to_string_lossy().to_string(),
    }
}

/// A path read from the state file: relative ones are inside `root`.
/// States written before 2.3.0 have absolute paths, which stay as they are.
fn state_path_from_string(path: &str, root: Option<&Path>) -> PathBuf {
    let path = Path::new(path);
    match root {
        Some(root) if path.is_relative() => root.join(path),
        _ => path.to_path_buf(),
    }
}

/// Whether `path` is inside `base` with no link on the way: neither it nor
/// a folder between `base` and it is a symlink. `base` itself may be one.
fn no_link_below(base: &Path, path: &Path) -> bool {
    path.starts_with(base)
        && path
            .ancestors()
            .take_while(|ancestor| *ancestor != base)
            .all(|ancestor| {
                fs::symlink_metadata(ancestor).is_ok_and(|meta| !meta.file_type().is_symlink())
            })
}

/// `path` with `.` and `..` resolved without touching the filesystem.
pub(crate) fn normalize_lexically(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !normalized.pop() {
                    normalized.push("..");
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

fn build_managed_install_state(
    harness: Harness,
    scope: InstallScope,
    components: &[ManagedComponentSnapshot],
    root: Option<&Path>,
) -> ManagedInstallState {
    let mut state_components = components
        .iter()
        .map(|snapshot| managed_state_component_from_snapshot(snapshot, root))
        .collect::<Vec<_>>();
    sort_managed_components(&mut state_components);

    ManagedInstallState {
        schema_version: CODEMOD_MANAGED_STATE_SCHEMA_VERSION.to_string(),
        harness: harness.as_str().to_string(),
        scope: scope.as_str().to_string(),
        components: state_components,
        removed: Vec::new(),
    }
}

fn sort_managed_components(components: &mut [ManagedInstallStateComponent]) {
    components.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.id.cmp(&right.id))
            .then_with(|| left.path.cmp(&right.path))
    });
}

fn managed_state_component_from_snapshot(
    snapshot: &ManagedComponentSnapshot,
    root: Option<&Path>,
) -> ManagedInstallStateComponent {
    // Only files Codemod owns whole are fingerprinted (to replace them without
    // `--force` while nobody changed them). A discovery guide, MCP config or
    // hook entry is a block in a file the user also edits (CLAUDE.md,
    // .mcp.json, settings.json): its fingerprint would change with every
    // edit of theirs and rewrite the state file for nothing.
    let fingerprint = match snapshot.kind {
        ManagedComponentKind::Skill | ManagedComponentKind::Command => {
            content_fingerprint(&snapshot.path)
        }
        ManagedComponentKind::McpConfig | ManagedComponentKind::DiscoveryGuide => None,
    };
    ManagedInstallStateComponent {
        id: snapshot.id.clone(),
        kind: snapshot.kind.as_str().to_string(),
        path: state_path_string(&snapshot.path, root),
        version: snapshot.version.clone(),
        fingerprint,
    }
}

fn managed_components_from_state(
    state: &ManagedInstallState,
    root: Option<&Path>,
) -> AdapterResult<Vec<ManagedComponentSnapshot>> {
    state
        .components
        .iter()
        .map(|component| managed_snapshot_from_state_component(component, root))
        .collect()
}

fn managed_snapshot_from_state_component(
    component: &ManagedInstallStateComponent,
    root: Option<&Path>,
) -> AdapterResult<ManagedComponentSnapshot> {
    let kind = managed_component_kind_from_state(&component.kind)?;
    Ok(ManagedComponentSnapshot {
        id: component.id.clone(),
        kind,
        path: state_path_from_string(&component.path, root),
        version: component.version.clone(),
    })
}

fn managed_component_kind_from_state(kind: &str) -> AdapterResult<ManagedComponentKind> {
    match kind {
        "skill" => Ok(ManagedComponentKind::Skill),
        "mcp_config" => Ok(ManagedComponentKind::McpConfig),
        "discovery_guide" => Ok(ManagedComponentKind::DiscoveryGuide),
        "command" => Ok(ManagedComponentKind::Command),
        unknown => Err(HarnessAdapterError::InstallFailed(format!(
            "Managed install state contains unsupported component kind `{unknown}`"
        ))),
    }
}

pub(crate) fn content_fingerprint(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(format!("{:x}", hasher.finalize()))
}

/// What Codemod last wrote to each skill and command file, by path: a file on
/// disk with other content was edited since.
pub type ManagedFileFingerprints = HashMap<PathBuf, String>;

/// The fingerprints the managed install state recorded.
pub fn recorded_file_fingerprints(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<ManagedFileFingerprints> {
    let runtime_paths = RuntimePaths::current()?;
    let state_path = managed_state_path_for_harness(harness, scope, &runtime_paths)?;
    let root = state_paths_root(scope, &runtime_paths);
    Ok(read_managed_install_state_if_present(&state_path)?
        .map(|state| state.components)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|component| {
            let path = normalize_lexically(&state_path_from_string(&component.path, root));
            Some((path, component.fingerprint?))
        })
        .collect())
}

/// The fingerprints of the files setup has just written.
pub fn current_file_fingerprints(
    components: &[ManagedComponentSnapshot],
) -> ManagedFileFingerprints {
    components
        .iter()
        .filter(|component| {
            matches!(
                component.kind,
                ManagedComponentKind::Skill | ManagedComponentKind::Command
            )
        })
        .filter_map(|component| {
            Some((
                normalize_lexically(&component.path),
                content_fingerprint(&component.path)?,
            ))
        })
        .collect()
}

/// Files codemod ai wrote before that nobody changed since: their content still
/// matches the fingerprint in the managed install state. Replacing them needs no
/// `--force`, so the update check can refresh Codemod's skills.
fn pristine_managed_paths(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> HashSet<PathBuf> {
    let Ok(state_path) = managed_state_path_for_harness(harness, scope, runtime_paths) else {
        return HashSet::new();
    };
    let Ok(Some(state)) = read_managed_install_state_if_present(&state_path) else {
        return HashSet::new();
    };
    let root = state_paths_root(scope, runtime_paths);
    state
        .components
        .iter()
        .map(|component| (component, state_path_from_string(&component.path, root)))
        .filter(|(component, path)| {
            component.fingerprint.is_some() && component.fingerprint == content_fingerprint(path)
        })
        .map(|(_, path)| path)
        .collect()
}

fn managed_state_has_component(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    component_id: &str,
) -> bool {
    managed_state_path_for_harness(harness, scope, runtime_paths)
        .ok()
        .and_then(|state_path| {
            read_managed_install_state_if_present(&state_path)
                .ok()
                .flatten()
        })
        .is_some_and(|state| {
            state
                .components
                .iter()
                .any(|component| component.id == component_id)
        })
}

fn managed_state_removed(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    component_id: &str,
) -> bool {
    managed_state_path_for_harness(harness, scope, runtime_paths)
        .ok()
        .and_then(|state_path| {
            read_managed_install_state_if_present(&state_path)
                .ok()
                .flatten()
        })
        .is_some_and(|state| state.removed.iter().any(|id| id == component_id))
}

/// Records in the managed state that the user removed a component
/// (`removed: true`) or asked for it again (`false`). Without a state file
/// there is nothing to record.
fn set_managed_state_removed(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
    component_id: &str,
    removed: bool,
) -> AdapterResult<()> {
    let state_path = managed_state_path_for_harness(harness, scope, runtime_paths)?;
    if !state_path.exists() {
        return Ok(());
    }
    let lock_guard = acquire_managed_state_lock(&state_path)?;
    let result = (|| {
        let Some(mut state) = read_managed_install_state_if_present(&state_path)? else {
            return Ok(());
        };
        let listed = state.removed.iter().any(|id| id == component_id);
        if removed == listed {
            return Ok(());
        }
        if removed {
            state.removed.push(component_id.to_string());
            state.removed.sort();
        } else {
            state.removed.retain(|id| id != component_id);
        }
        persist_managed_install_state_locked(&state_path, &state).map(|_| ())
    })();
    lock_guard.release();
    result
}

/// Whether a `codemod` MCP entry is in the harness config at `config_path`.
/// A config this can't read counts as having one, so a broken file is never
/// taken for a deleted entry.
fn mcp_config_has_codemod_entry(harness: Harness, config_path: &Path) -> bool {
    let read = |path: &Path| match fs::read_to_string(path) {
        Ok(content) => Some(Some(content)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(None),
        Err(_) => None,
    };
    let json_has = |path: &Path, keys: &[&[&str]]| match read(path) {
        None => true,
        Some(None) => false,
        Some(Some(content)) => match parse_jsonc_value(&content) {
            Ok(Some(value)) => keys.iter().any(|keys| {
                keys.iter()
                    .try_fold(&value, |value, key| value.get(key))
                    .is_some()
            }),
            Ok(None) => false,
            Err(_) => true,
        },
    };
    match harness {
        Harness::Claude | Harness::Cursor => {
            json_has(config_path, &[&["mcpServers", MCP_SERVER_NAME]])
        }
        // OpenCode merges `opencode.json` and `opencode.jsonc`.
        Harness::Opencode => {
            let paths = match config_path.parent() {
                Some(dir) => OPENCODE_CONFIG_FILE_NAMES
                    .iter()
                    .map(|name| dir.join(name))
                    .collect::<Vec<_>>(),
                None => vec![config_path.to_path_buf()],
            };
            paths.iter().any(|path| {
                json_has(
                    path,
                    &[
                        &["mcp", MCP_SERVER_NAME],
                        &["mcp", "servers", MCP_SERVER_NAME],
                    ],
                )
            })
        }
        Harness::Codex => match read(config_path) {
            None => true,
            Some(None) => false,
            Some(Some(content)) => match content.parse::<DocumentMut>() {
                Ok(document) => document
                    .get("mcp_servers")
                    .and_then(Item::as_table_like)
                    .is_some_and(|servers| servers.contains_key(MCP_SERVER_NAME)),
                Err(_) => true,
            },
        },
        Harness::Goose => match read(config_path) {
            None => true,
            Some(None) => false,
            Some(Some(content)) => match serde_yaml::from_str::<serde_yaml::Value>(&content) {
                Ok(document) => document
                    .get("extensions")
                    .and_then(|extensions| extensions.get(MCP_SERVER_NAME))
                    .is_some(),
                Err(_) => true,
            },
        },
        Harness::Antigravity | Harness::Auto => true,
    }
}

/// Whether the user removed the `codemod` MCP entry an earlier `codemod ai`
/// added: the removal is recorded, or the state lists the entry and its
/// config no longer has it.
fn mcp_entry_removed_by_user(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> bool {
    let Ok(state_path) = managed_state_path_for_harness(harness, scope, runtime_paths) else {
        return false;
    };
    let Ok(Some(state)) = read_managed_install_state_if_present(&state_path) else {
        return false;
    };
    if state
        .removed
        .iter()
        .any(|id| id == CODEMOD_MCP_COMPONENT_ID)
    {
        return true;
    }
    state
        .components
        .iter()
        .find(|component| component.id == CODEMOD_MCP_COMPONENT_ID)
        .is_some_and(|component| !mcp_config_has_codemod_entry(harness, Path::new(&component.path)))
}

/// Whether the managed state records that the user removed the `codemod` MCP
/// entry, so this run left it out.
pub fn mcp_entry_left_out_by_user(harness: Harness, scope: InstallScope) -> bool {
    RuntimePaths::current().is_ok_and(|runtime_paths| {
        managed_state_removed(harness, scope, &runtime_paths, CODEMOD_MCP_COMPONENT_ID)
    })
}

/// A pristine file can still be newer than the CLI's bundle. Prefer the
/// recorded version (it came from the manifest for a remote update), but
/// never replace it if the on-disk marker indicates an even newer version.
fn keep_skill_on_automatic_setup(
    harness: Harness,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
    skill: &mut InstalledSkill,
    bundled_content: &str,
    pristine: &HashSet<PathBuf>,
) -> bool {
    if !request.unattended || request.force || !pristine.contains(&skill.path) {
        return false;
    }
    let state_version = managed_state_path_for_harness(harness, request.scope, runtime_paths)
        .ok()
        .and_then(|path| read_managed_install_state_if_present(&path).ok().flatten())
        .and_then(|state| {
            let root = state_paths_root(request.scope, runtime_paths);
            state
                .components
                .into_iter()
                .find(|entry| {
                    entry.id == skill.name
                        && state_path_from_string(&entry.path, root) == skill.path
                })
                .and_then(|entry| entry.version)
        });
    let marker = read_skill_version_marker(&skill.path).ok();
    let installed = match (state_version, marker) {
        (Some(recorded), Some(marker)) => {
            match compare_skill_versions(&recorded, &marker) {
                Some(std::cmp::Ordering::Less) => Some(marker),
                Some(_) => Some(recorded),
                None => {
                    // Keep the non-comparable value in state so a later run
                    // cannot mistake the other (possibly stale) value for
                    // the installed version.
                    if parse_skill_version(&recorded).is_none() {
                        Some(recorded)
                    } else {
                        Some(marker)
                    }
                }
            }
        }
        (recorded, marker) => recorded.or(marker),
    };
    let comparison = installed
        .as_deref()
        .zip(skill.version.as_deref())
        .and_then(|(local, bundle)| compare_skill_versions(local, bundle));
    if comparison == Some(std::cmp::Ordering::Less)
        || (comparison == Some(std::cmp::Ordering::Equal)
            && fs::read(&skill.path).is_ok_and(|bytes| bytes == bundled_content.as_bytes()))
    {
        return false;
    }
    skill.version = installed;
    true
}

pub(crate) fn compare_skill_versions(left: &str, right: &str) -> Option<std::cmp::Ordering> {
    let left = parse_skill_version(left)?;
    let right = parse_skill_version(right)?;
    Some(left.cmp_precedence(&right))
}

fn parse_skill_version(value: &str) -> Option<semver::Version> {
    let (number, qualifier) = managed_version_parts(value)?;
    let (major, minor, patch) = number;
    if qualifier.is_empty() {
        Some(semver::Version::new(major, minor, patch))
    } else {
        semver::Version::parse(&format!("{major}.{minor}.{patch}{qualifier}")).ok()
    }
}

/// Managed manifests historically accept abbreviated numbers (`99` or
/// `99.0`). Fill missing parts or reject an unrecognizable version. Skill
/// comparisons also interpret the qualifier, so they can't downgrade a
/// release to a prerelease with the same number.
pub(crate) fn managed_version_parts(value: &str) -> Option<((u64, u64, u64), &str)> {
    let value = value.trim();
    let (number, qualifier) = value.split_at(value.find(['-', '+']).unwrap_or(value.len()));
    let mut parts = number.trim().split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(((major, minor, patch), qualifier))
}

fn install_mcs_skill_bundle_with_runtime(
    harness: Harness,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<InstalledSkill>> {
    validate_embedded_mcs_bundle()?;
    let pristine = pristine_managed_paths(harness, request.scope, runtime_paths);

    let skill_md_path = skills_root_for_harness(harness, request.scope, runtime_paths)?
        .join(MCS_SKILL_DIR_NAME)
        .join(SKILL_FILE_NAME);
    let mut skill = InstalledSkill {
        name: MCS_SKILL_COMPONENT_ID.to_string(),
        path: skill_md_path,
        version: Some(MCS_SKILL_VERSION.to_string()),
        scope: Some(request.scope),
    };
    if !keep_skill_on_automatic_setup(
        harness,
        request,
        runtime_paths,
        &mut skill,
        MCS_SKILL_MD,
        &pristine,
    ) {
        let force = request.force || pristine.contains(&skill.path);
        write_skill_file(&skill.path, MCS_SKILL_MD, force)?;
    }
    let mut installed = vec![skill];

    // The update check doesn't add back a `codemod` MCP entry the user
    // deleted; a run by hand does, and forgets the removal.
    if request.unattended && mcp_entry_removed_by_user(harness, request.scope, runtime_paths) {
        set_managed_state_removed(
            harness,
            request.scope,
            runtime_paths,
            CODEMOD_MCP_COMPONENT_ID,
            true,
        )?;
    } else if let Some(mcp_config_path) =
        maybe_install_mcp_server_config(harness, request, runtime_paths)?
    {
        installed.push(InstalledSkill {
            name: CODEMOD_MCP_COMPONENT_ID.to_string(),
            path: mcp_config_path,
            version: None,
            scope: Some(request.scope),
        });
        if !request.unattended {
            set_managed_state_removed(
                harness,
                request.scope,
                runtime_paths,
                CODEMOD_MCP_COMPONENT_ID,
                false,
            )?;
        }
    }

    Ok(installed)
}

/// The opt-in `sdk-migration` skill.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SdkMigrationInstall {
    Installed {
        skill: InstalledSkill,
        command_paths: Vec<PathBuf>,
        /// The skill's other files, recorded so an edit to one of them is
        /// noticed on its own.
        other_files: Vec<PathBuf>,
        /// Codex's `agents/openai.yaml` in another agent's folder, left there
        /// because it was edited.
        kept_openai_yaml: Option<PathBuf>,
    },
    /// A skill with that name is already there and codemod ai didn't install
    /// it, so it was left alone.
    SkippedUserSkill(PathBuf),
}

/// Whether an earlier `codemod ai` installed `sdk-migration` for this harness
/// and scope, so updates keep it without asking again.
pub fn sdk_migration_previously_installed(harness: Harness, scope: InstallScope) -> bool {
    RuntimePaths::current().is_ok_and(|runtime_paths| {
        managed_state_has_component(
            harness,
            scope,
            &runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
        ) && !managed_state_removed(
            harness,
            scope,
            &runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
        )
    })
}

/// What `codemod ai --remove sdk-migration` did.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SdkMigrationRemoval {
    /// Whether the managed state listed sdk-migration for this agent and scope.
    pub was_installed: bool,
    pub removed: Vec<PathBuf>,
    /// Files changed since `codemod ai` wrote them, left in place.
    pub kept: Vec<PathBuf>,
}

pub fn remove_sdk_migration_skill(
    harness: Harness,
    scope: InstallScope,
) -> AdapterResult<SdkMigrationRemoval> {
    let runtime_paths = RuntimePaths::current()?;
    remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths)
}

fn is_sdk_migration_component(id: &str) -> bool {
    id == SDK_MIGRATION_SKILL_COMPONENT_ID
        || id.starts_with("sdk-migration-file:")
        || id == format!("command:{SDK_MIGRATION_SKILL_COMPONENT_ID}")
}

/// Removes the `sdk-migration` files `codemod ai` recorded. A file is deleted
/// only when its content still has the recorded fingerprint (or, for a file an
/// older state didn't fingerprint, is exactly what this CLI ships); a file
/// the user changed is kept and listed. The removal is recorded so later runs
/// don't add the skill back unless `--sdk-migration` is passed.
fn remove_sdk_migration_skill_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<SdkMigrationRemoval> {
    let state_path = managed_state_path_for_harness(harness, scope, runtime_paths)?;
    let mut removal = SdkMigrationRemoval::default();
    if !state_path.exists() {
        return Ok(removal);
    }
    let lock_guard = acquire_managed_state_lock(&state_path)?;
    let result = (|| {
        let Some(mut state) = read_managed_install_state_if_present(&state_path)? else {
            return Ok(());
        };
        let recorded = state
            .components
            .iter()
            .filter(|component| is_sdk_migration_component(&component.id))
            .cloned()
            .collect::<Vec<_>>();
        if recorded.is_empty() {
            return Ok(());
        }
        removal.was_installed = true;

        let skill_root = skills_root_for_harness(harness, scope, runtime_paths)?
            .join(SDK_MIGRATION_SKILL_DIR_NAME);
        let mut shipped = sdk_migration_skill_files(harness, &skill_root);
        let command_path = mcs_command_entrypoint_path_for_harness(
            harness,
            scope,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
            runtime_paths,
        )?;
        if let Some(command_path) = &command_path {
            shipped.push((command_path.clone(), SDK_MIGRATION_COMMAND_MD));
        }
        // Only this checkout's (or this user's) skill folder and command file
        // can be deleted. A state path is never a target by itself: a state
        // written before 2.3.0 holds absolute paths, possibly another
        // checkout's, and a project state is shared by every clone.
        let root = state_paths_root(scope, runtime_paths);
        let skill_root = normalize_lexically(&skill_root);
        let command_path = command_path.map(|path| normalize_lexically(&path));
        let allowed = |path: &Path| {
            path.starts_with(&skill_root) && path != skill_root.as_path()
                || command_path.as_deref() == Some(path)
        };
        // Every file of the skill: the recorded ones with their fingerprint,
        // the others (an older state) compared with what this CLI ships.
        let mut candidates: Vec<(PathBuf, Option<String>)> = Vec::new();
        for component in &recorded {
            let path = normalize_lexically(&state_path_from_string(&component.path, root));
            if allowed(&path) && !candidates.iter().any(|(known, _)| *known == path) {
                candidates.push((path, component.fingerprint.clone()));
            }
        }
        for (path, content) in &shipped {
            let path = normalize_lexically(path);
            if !candidates.iter().any(|(known, _)| *known == path) {
                let mut hasher = Sha256::new();
                hasher.update(content.as_bytes());
                candidates.push((path, Some(format!("{:x}", hasher.finalize()))));
            }
        }
        // Nothing is removed through a link: not a file, not a folder, in
        // either scope. Without a folder to check against (no home), nothing
        // is removed.
        let base = match scope {
            InstallScope::Project => Some(runtime_paths.cwd.clone()),
            InstallScope::User => runtime_paths.home_dir.clone(),
        }
        .map(|base| normalize_lexically(&base));
        let confined = |path: &Path| {
            base.as_deref()
                .is_some_and(|base| no_link_below(base, path))
        };

        for (path, fingerprint) in candidates {
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_file() {
                continue;
            }
            if !confined(&path) {
                removal.kept.push(path);
                continue;
            }
            if fingerprint.is_some() && fingerprint == content_fingerprint(&path) {
                fs::remove_file(&path).map_err(|error| {
                    HarnessAdapterError::InstallFailed(format!(
                        "Failed to remove {}: {error}",
                        path.display()
                    ))
                })?;
                removal.removed.push(path);
            } else {
                removal.kept.push(path);
            }
        }
        // Drop the folders this left empty (never a folder with anything in it).
        for dir in [
            skill_root.join("commands"),
            skill_root.join("agents"),
            skill_root.clone(),
        ] {
            if confined(&dir) {
                let _ = fs::remove_dir(dir);
            }
        }

        state
            .components
            .retain(|component| !is_sdk_migration_component(&component.id));
        if !state
            .removed
            .iter()
            .any(|id| id == SDK_MIGRATION_SKILL_COMPONENT_ID)
        {
            state
                .removed
                .push(SDK_MIGRATION_SKILL_COMPONENT_ID.to_string());
            state.removed.sort();
        }
        persist_managed_install_state_locked(&state_path, &state).map(|_| ())
    })();
    lock_guard.release();
    result.map(|()| removal)
}

pub fn install_sdk_migration_skill(
    harness: Harness,
    request: &InstallRequest,
) -> AdapterResult<SdkMigrationInstall> {
    let runtime_paths = RuntimePaths::current()?;
    install_sdk_migration_skill_with_runtime(harness, request, &runtime_paths)
}

struct SdkMigrationPaths {
    skill_root: PathBuf,
    skill_md: PathBuf,
    /// Whether the folder is codemod ai's: recorded in the managed state, or
    /// identical to the bundled skill.
    owned: bool,
}

fn sdk_migration_paths(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<SdkMigrationPaths> {
    let skill_root =
        skills_root_for_harness(harness, scope, runtime_paths)?.join(SDK_MIGRATION_SKILL_DIR_NAME);
    let skill_md = skill_root.join(SKILL_FILE_NAME);
    let owned = !skill_md.exists()
        || managed_state_has_component(
            harness,
            scope,
            runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
        )
        || fs::read_to_string(&skill_md).is_ok_and(|content| content == SDK_MIGRATION_SKILL_MD);
    Ok(SdkMigrationPaths {
        skill_root,
        skill_md,
        owned,
    })
}

/// The files of the `sdk-migration` skill for a harness. `agents/openai.yaml`
/// is Codex's skill metadata, so only Codex gets it.
fn sdk_migration_skill_files(harness: Harness, skill_root: &Path) -> Vec<(PathBuf, &'static str)> {
    let mut files = vec![
        (skill_root.join(SKILL_FILE_NAME), SDK_MIGRATION_SKILL_MD),
        (
            skill_root.join(SDK_MIGRATION_SKILL_COMMAND_RELATIVE_PATH),
            SDK_MIGRATION_COMMAND_MD,
        ),
    ];
    if harness == Harness::Codex {
        files.push((
            skill_root.join(SDK_MIGRATION_OPENAI_YAML_RELATIVE_PATH),
            SDK_MIGRATION_OPENAI_YAML,
        ));
    }
    files
}

/// Earlier installs copied Codex's `agents/openai.yaml` into every agent's
/// folder. Removes that copy from another agent's folder when nobody changed
/// it, and returns its path when it was edited and stays (`--force` included:
/// it is not a file this agent's setup writes).
fn remove_stale_openai_yaml(
    harness: Harness,
    scope: InstallScope,
    skill_root: &Path,
    pristine: &HashSet<PathBuf>,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<PathBuf>> {
    let path = skill_root.join(SDK_MIGRATION_OPENAI_YAML_RELATIVE_PATH);
    if harness == Harness::Codex || !path.is_file() {
        return Ok(None);
    }
    // Codex and Antigravity share a project's `.agents/skills`: with Codex set
    // up there too, the file is Codex's own.
    let codex_root = skills_root_for_harness(Harness::Codex, scope, runtime_paths)?
        .join(SDK_MIGRATION_SKILL_DIR_NAME);
    if codex_root == skill_root
        && managed_state_has_component(
            Harness::Codex,
            scope,
            runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
        )
    {
        return Ok(None);
    }

    let shipped = fs::read(&path).is_ok_and(|bytes| bytes == SDK_MIGRATION_OPENAI_YAML.as_bytes())
        || content_fingerprint(&path).as_deref() == Some(SDK_MIGRATION_RELEASED_OPENAI_YAML_SHA256);
    if !shipped && !pristine.contains(&path) {
        return Ok(Some(path));
    }
    // Nothing is removed through a link: the folder may be another agent's.
    let base = match scope {
        InstallScope::Project => Some(&runtime_paths.cwd),
        InstallScope::User => runtime_paths.home_dir.as_ref(),
    };
    if base.is_some_and(|base| no_link_below(base, &path)) {
        let _ = fs::remove_file(&path);
        if let Some(agents_dir) = path.parent() {
            let _ = fs::remove_dir(agents_dir);
        }
    }
    Ok(None)
}

fn install_sdk_migration_skill_with_runtime(
    harness: Harness,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<SdkMigrationInstall> {
    let paths = sdk_migration_paths(harness, request.scope, runtime_paths)?;
    if !paths.owned {
        return Ok(SdkMigrationInstall::SkippedUserSkill(paths.skill_md));
    }

    let pristine = pristine_managed_paths(harness, request.scope, runtime_paths);
    let mut skill = InstalledSkill {
        name: SDK_MIGRATION_SKILL_COMPONENT_ID.to_string(),
        path: paths.skill_md,
        version: Some(SDK_MIGRATION_SKILL_VERSION.to_string()),
        scope: Some(request.scope),
    };
    if keep_skill_on_automatic_setup(
        harness,
        request,
        runtime_paths,
        &mut skill,
        SDK_MIGRATION_SKILL_MD,
        &pristine,
    ) {
        return Ok(SdkMigrationInstall::Installed {
            skill,
            command_paths: Vec::new(),
            other_files: Vec::new(),
            kept_openai_yaml: None,
        });
    }
    // Each file of the skill is checked on its own: an edit next to an
    // untouched SKILL.md is kept too. Check them all before writing any.
    let files = sdk_migration_skill_files(harness, &paths.skill_root);
    if !request.force {
        for (path, content) in &files {
            if !pristine.contains(path) && managed_text_file_requires_force(path, content)? {
                return Err(HarnessAdapterError::InstallFailed(format!(
                    "Skill file already exists at {}. Re-run with --force to overwrite.",
                    path.display()
                )));
            }
        }
    }
    for (path, content) in &files {
        write_skill_file(path, content, true)?;
    }
    let other_files = files
        .iter()
        .map(|(path, _)| path.clone())
        .filter(|path| path != &skill.path)
        .collect::<Vec<_>>();

    let kept_openai_yaml = remove_stale_openai_yaml(
        harness,
        request.scope,
        &paths.skill_root,
        &pristine,
        runtime_paths,
    )?;

    let mut command_paths = Vec::new();
    if let Some(command_path) = mcs_command_entrypoint_path_for_harness(
        harness,
        request.scope,
        SDK_MIGRATION_SKILL_COMPONENT_ID,
        runtime_paths,
    )? {
        let force = request.force || pristine.contains(&command_path);
        write_skill_file(&command_path, SDK_MIGRATION_COMMAND_MD, force)?;
        command_paths.push(command_path);
    }
    // Asked for again after `--remove sdk-migration`.
    set_managed_state_removed(
        harness,
        request.scope,
        runtime_paths,
        SDK_MIGRATION_SKILL_COMPONENT_ID,
        false,
    )?;

    Ok(SdkMigrationInstall::Installed {
        skill,
        command_paths,
        other_files,
        kept_openai_yaml,
    })
}

pub(crate) fn upsert_mcs_command_entrypoints_with_runtime(
    harness: Harness,
    scope: InstallScope,
    force: bool,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    let pristine = pristine_managed_paths(harness, scope, runtime_paths);
    match harness {
        Harness::Goose => {
            let force = force
                || goose_mcs_command_paths(scope, runtime_paths)?
                    .is_some_and(|(recipe_path, _)| pristine.contains(&recipe_path));
            upsert_goose_mcs_command_with_runtime(scope, force, runtime_paths)
        }
        _ => {
            let Some(command_path) = mcs_command_entrypoint_path_for_harness(
                harness,
                scope,
                MCS_COMMAND_NAME,
                runtime_paths,
            )?
            else {
                return Ok(Vec::new());
            };
            let force = force || pristine.contains(&command_path);
            write_skill_file(&command_path, MCS_COMMAND_MD, force)?;
            Ok(vec![command_path])
        }
    }
}

/// Files `codemod ai` would overwrite that differ from what it installs and
/// that it can't tell are untouched since it wrote them. The overwrite prompt
/// lists them.
fn mcs_install_files_to_overwrite_with_runtime(
    harness: Harness,
    scope: InstallScope,
    include_sdk_migration: bool,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    validate_embedded_mcs_bundle()?;
    let pristine = pristine_managed_paths(harness, scope, runtime_paths);
    let mut candidates: Vec<(PathBuf, String)> = vec![(
        skills_root_for_harness(harness, scope, runtime_paths)?
            .join(MCS_SKILL_DIR_NAME)
            .join(SKILL_FILE_NAME),
        MCS_SKILL_MD.to_string(),
    )];

    match harness {
        Harness::Goose => {
            if let Some((recipe_path, _)) = goose_mcs_command_paths(scope, runtime_paths)? {
                candidates.push((recipe_path, goose_mcs_recipe_content()));
            }
        }
        _ => {
            if let Some(command_path) = mcs_command_entrypoint_path_for_harness(
                harness,
                scope,
                MCS_COMMAND_NAME,
                runtime_paths,
            )? {
                candidates.push((command_path, MCS_COMMAND_MD.to_string()));
            }
        }
    }

    if include_sdk_migration {
        let paths = sdk_migration_paths(harness, scope, runtime_paths)?;
        // A user's own `sdk-migration` is skipped, never overwritten. Each
        // file is listed on its own (pristine ones are filtered out below).
        if paths.owned {
            for (path, content) in sdk_migration_skill_files(harness, &paths.skill_root) {
                candidates.push((path, content.to_string()));
            }
        }
        if let Some(command_path) = mcs_command_entrypoint_path_for_harness(
            harness,
            scope,
            SDK_MIGRATION_SKILL_COMPONENT_ID,
            runtime_paths,
        )? {
            candidates.push((command_path, SDK_MIGRATION_COMMAND_MD.to_string()));
        }
    }

    let mut files = Vec::new();
    for (path, content) in candidates {
        if !pristine.contains(&path) && managed_text_file_requires_force(&path, &content)? {
            files.push(path);
        }
    }
    if harness == Harness::Goose {
        if let Some((recipe_path, config_path)) = goose_mcs_command_paths(scope, runtime_paths)? {
            if goose_config_requires_force(&config_path, &recipe_path)? {
                files.push(config_path);
            }
        }
    }
    Ok(files)
}

#[cfg(test)]
fn mcs_install_requires_force_with_runtime(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<bool> {
    Ok(
        !mcs_install_files_to_overwrite_with_runtime(harness, scope, true, runtime_paths)?
            .is_empty(),
    )
}

pub(crate) fn install_package_skill_bundle_with_runtime(
    harness: Harness,
    package: &SkillPackageInstallSpec,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<InstalledSkill>> {
    validate_skill_package_install_spec(package)?;
    let skill_dir_name = skill_directory_name_for_package_id(&package.id);

    let skill_root =
        skills_root_for_harness(harness, request.scope, runtime_paths)?.join(skill_dir_name);
    let skill_md_path = skill_root.join("SKILL.md");

    write_package_skill_directory(&package.source_dir, &skill_root, request.force)?;

    Ok(vec![InstalledSkill {
        name: package.id.clone(),
        path: skill_md_path,
        version: Some(package.version.clone()),
        scope: Some(request.scope),
    }])
}

pub(crate) fn package_skill_install_requires_force_with_runtime(
    harness: Harness,
    scope: InstallScope,
    package: &SkillPackageInstallSpec,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<bool> {
    validate_skill_package_install_spec(package)?;

    let skill_dir_name = skill_directory_name_for_package_id(&package.id);
    let skill_root = skills_root_for_harness(harness, scope, runtime_paths)?.join(skill_dir_name);
    if !skill_root.exists() {
        return Ok(false);
    }

    Ok(!package_skill_directories_match(
        &package.source_dir,
        &skill_root,
    )?)
}

/// Where a package skill is installed, for the overwrite prompt.
pub(crate) fn package_skill_install_dir_with_runtime(
    harness: Harness,
    scope: InstallScope,
    package: &SkillPackageInstallSpec,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PathBuf> {
    Ok(skills_root_for_harness(harness, scope, runtime_paths)?
        .join(skill_directory_name_for_package_id(&package.id)))
}

fn skill_directory_name_for_package_id(package_id: &str) -> String {
    package_id
        .trim_start_matches('@')
        .replace(['/', '\\'], "__")
}

fn validate_skill_package_install_spec(package: &SkillPackageInstallSpec) -> AdapterResult<()> {
    let id = package.id.trim();
    if id.is_empty() {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Skill package id cannot be empty".to_string(),
        ));
    }

    if id.chars().any(char::is_whitespace) {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Skill package id cannot contain whitespace".to_string(),
        ));
    }

    if package.version.trim().is_empty() {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Skill package version cannot be empty".to_string(),
        ));
    }

    if package.description.trim().is_empty() {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Skill package description cannot be empty".to_string(),
        ));
    }

    if !package.source_dir.is_dir() {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Authored skill directory is missing: {}",
            package.source_dir.display()
        )));
    }

    let skill_md_path = package.source_dir.join("SKILL.md");
    if !skill_md_path.is_file() {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Authored skill file is missing: {}",
            skill_md_path.display()
        )));
    }

    let skill_md_content = fs::read_to_string(&skill_md_path).map_err(|error| {
        HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Failed to read authored skill file {}: {error}",
            skill_md_path.display()
        ))
    })?;
    validate_skill_content_for_install(&skill_md_content)?;

    Ok(())
}

fn validate_skill_content_for_install(content: &str) -> AdapterResult<()> {
    let Some(frontmatter) = extract_frontmatter(content) else {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Authored package SKILL.md is missing YAML frontmatter".to_string(),
        ));
    };

    if let Some(required_key) = missing_required_frontmatter_key(frontmatter) {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Authored package SKILL.md is missing required frontmatter key: {required_key}"
        )));
    }

    serde_yaml::from_str::<serde_yaml::Value>(frontmatter).map_err(|error| {
        HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Authored package SKILL.md frontmatter is invalid YAML: {error}"
        ))
    })?;

    match authored_skill_compatibility_marker(content) {
        None => {
            return Err(HarnessAdapterError::SkillPackageInstallFailed(
                "Authored package SKILL.md is missing compatibility marker".to_string(),
            ));
        }
        Some(marker) if marker != SKILL_PACKAGE_COMPATIBILITY_MARKER => {
            return Err(HarnessAdapterError::SkillPackageInstallFailed(format!(
                "Authored package SKILL.md has unsupported compatibility marker `{marker}`; expected `{SKILL_PACKAGE_COMPATIBILITY_MARKER}`"
            )));
        }
        Some(_) => {}
    }

    if !content.contains(CODEMOD_VERSION_MARKER_PREFIX) {
        return Err(HarnessAdapterError::SkillPackageInstallFailed(
            "Authored package SKILL.md is missing skill version marker".to_string(),
        ));
    }

    Ok(())
}

fn authored_skill_compatibility_marker(content: &str) -> Option<&str> {
    content
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(CODEMOD_COMPATIBILITY_MARKER_PREFIX))
}

/// Writes the hosted Codemod MCP entry for the harness. Returns the config
/// path when the entry is Codemod's hosted one, or `None` when the harness has
/// no MCP config for this scope or a `codemod` entry codemod ai didn't write
/// was left as it is.
fn install_mcp_server_config(
    harness: Harness,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<PathBuf>> {
    let Some(config_path) = mcp_config_path_for_harness(harness, request.scope, runtime_paths)?
    else {
        return Ok(None);
    };
    match upsert_codemod_mcp_server(harness, &config_path, request.replace_mcp_entry)? {
        McpEntryOutcome::Hosted => Ok(Some(config_path)),
        McpEntryOutcome::KeptExisting => Ok(None),
    }
}

fn maybe_install_mcp_server_config(
    harness: Harness,
    request: &InstallRequest,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<PathBuf>> {
    if !harness_supports_mcp(harness) {
        return Ok(None);
    }
    install_mcp_server_config(harness, request, runtime_paths)
}

fn harness_supports_mcp(harness: Harness) -> bool {
    !matches!(harness, Harness::Antigravity)
}

/// The file `codemod ai` writes the `codemod` MCP entry to, or `None` when
/// the harness has nowhere to put it for this scope.
pub fn mcp_config_path(harness: Harness, scope: InstallScope) -> AdapterResult<Option<PathBuf>> {
    if !harness_supports_mcp(harness) {
        return Ok(None);
    }
    let runtime_paths = RuntimePaths::current()?;
    mcp_config_path_for_harness(harness, scope, &runtime_paths)
}

/// What happened to the `codemod` MCP entry in a harness config.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum McpEntryOutcome {
    /// The hosted Codemod MCP entry is in place, written now or already there.
    Hosted,
    /// A `codemod` entry that codemod ai didn't write was left as it is.
    KeptExisting,
}

fn home_dir_for_user_scope(runtime_paths: &RuntimePaths) -> AdapterResult<&Path> {
    runtime_paths.home_dir.as_deref().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(
            "Could not determine home directory for --user install".to_string(),
        )
    })
}

fn mcp_config_path_for_harness(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<PathBuf>> {
    let path = match (harness, scope) {
        (Harness::Claude, InstallScope::Project) => runtime_paths.cwd.join(".mcp.json"),
        // Claude Code reads user-scoped MCP servers from `~/.claude.json`
        // (what `claude mcp add --scope user` writes); `~/.mcp.json` is only
        // read as a project file when Claude runs in the home directory.
        (Harness::Claude, InstallScope::User) => {
            home_dir_for_user_scope(runtime_paths)?.join(".claude.json")
        }
        // Goose reads extensions only from its user config; it has no
        // project-level MCP config.
        (Harness::Goose, InstallScope::Project) => return Ok(None),
        (Harness::Goose, InstallScope::User) => {
            home_dir_for_user_scope(runtime_paths)?.join(GOOSE_CONFIG_RELATIVE_PATH)
        }
        (Harness::Opencode, InstallScope::Project) => {
            opencode_config_path_in_dir(&runtime_paths.cwd)
        }
        (Harness::Opencode, InstallScope::User) => opencode_config_path_in_dir(
            &home_dir_for_user_scope(runtime_paths)?.join(".config/opencode"),
        ),
        (Harness::Cursor, InstallScope::Project) => runtime_paths.cwd.join(".cursor/mcp.json"),
        (Harness::Cursor, InstallScope::User) => {
            home_dir_for_user_scope(runtime_paths)?.join(".cursor/mcp.json")
        }
        (Harness::Codex, InstallScope::Project) => runtime_paths.cwd.join(".codex/config.toml"),
        (Harness::Codex, InstallScope::User) => {
            home_dir_for_user_scope(runtime_paths)?.join(".codex/config.toml")
        }
        (Harness::Antigravity, _) => return Ok(None),
        (Harness::Auto, _) => {
            return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
        }
    };
    Ok(Some(path))
}

/// Claude Code: `type: "http"` plus `url`. Cursor: a `url` entry.
fn expected_codemod_mcp_server_entry_json(harness: Harness) -> Value {
    match harness {
        Harness::Claude => json!({ "type": "http", "url": CODEMOD_REMOTE_MCP_URL }),
        _ => json!({ "url": CODEMOD_REMOTE_MCP_URL }),
    }
}

/// OpenCode's remote form. Written in the V1 shape (`mcp.<name>`), which
/// OpenCode V2 still reads.
fn expected_codemod_mcp_server_entry_opencode() -> Value {
    json!({
        "type": "remote",
        "url": CODEMOD_REMOTE_MCP_URL,
        "enabled": true
    })
}

fn entry_points_at_hosted_mcp(entry: &Value) -> bool {
    entry.get("url").and_then(Value::as_str) == Some(CODEMOD_REMOTE_MCP_URL)
}

const OPENCODE_CONFIG_SCHEMA_URL: &str = "https://opencode.ai/config.json";
const OPENCODE_CONFIG_FILE_NAMES: [&str; 2] = ["opencode.json", "opencode.jsonc"];

/// Adds the hosted `codemod` MCP entry to a harness config. Every other entry,
/// key, comment and the file's order are kept. A `codemod` entry that isn't
/// the hosted one (a local `npx codemod mcp`, a fork, extra settings) is the
/// user's and is left alone unless `replace_existing` (an explicit `--force`).
fn upsert_codemod_mcp_server(
    harness: Harness,
    config_path: &Path,
    replace_existing: bool,
) -> AdapterResult<McpEntryOutcome> {
    match harness {
        Harness::Codex => upsert_codemod_mcp_server_toml(config_path, replace_existing),
        Harness::Opencode => upsert_codemod_mcp_server_opencode_json(config_path, replace_existing),
        Harness::Goose => upsert_codemod_mcp_extension_goose(config_path, replace_existing),
        Harness::Claude | Harness::Cursor => {
            upsert_codemod_mcp_server_json(harness, config_path, replace_existing)
        }
        Harness::Antigravity => Err(HarnessAdapterError::UnsupportedHarness(
            "antigravity does not support Codemod MCP configuration yet".to_string(),
        )),
        Harness::Auto => Err(HarnessAdapterError::UnsupportedHarness("auto".to_string())),
    }
}

/// Claude Code and Cursor: `mcpServers.codemod`. Only that entry is added (or,
/// with `replace_existing`, replaced); the rest of the file stays as it is.
fn upsert_codemod_mcp_server_json(
    harness: Harness,
    config_path: &Path,
    replace_existing: bool,
) -> AdapterResult<McpEntryOutcome> {
    let original = read_optional_config(config_path, "MCP config")?;
    let current = parse_json_config(original.as_deref(), config_path, "MCP config")?;

    let mcp_servers = current.get("mcpServers");
    if mcp_servers.is_some_and(|servers| !servers.is_object()) {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "MCP config {} has non-object `mcpServers`; fix the JSON and run codemod ai again",
            config_path.display()
        )));
    }
    if let Some(existing_entry) = mcp_servers.and_then(|servers| servers.get(MCP_SERVER_NAME)) {
        if entry_points_at_hosted_mcp(existing_entry) {
            return Ok(McpEntryOutcome::Hosted);
        }
        if !replace_existing {
            return Ok(McpEntryOutcome::KeptExisting);
        }
    }

    let mut updated = current.clone();
    if let Some(root) = updated.as_object_mut() {
        if let Some(servers) = root
            .entry("mcpServers".to_string())
            .or_insert_with(|| json!({}))
            .as_object_mut()
        {
            servers.insert(
                MCP_SERVER_NAME.to_string(),
                expected_codemod_mcp_server_entry_json(harness),
            );
        }
    }
    write_json_config(config_path, original.as_deref(), &current, &updated)?;
    Ok(McpEntryOutcome::Hosted)
}

/// OpenCode loads both `opencode.json` and `opencode.jsonc` from a config
/// directory. Prefer the file that already defines the Codemod MCP server, then
/// whichever config file exists (`opencode.json` first), and only fall back to
/// creating `opencode.json` when neither exists.
fn opencode_config_path_in_dir(config_dir: &Path) -> PathBuf {
    let candidates = OPENCODE_CONFIG_FILE_NAMES.map(|file_name| config_dir.join(file_name));
    candidates
        .iter()
        .find(|path| opencode_config_defines_codemod_mcp(path))
        .or_else(|| candidates.iter().find(|path| path.is_file()))
        .unwrap_or(&candidates[0])
        .clone()
}

fn opencode_config_defines_codemod_mcp(config_path: &Path) -> bool {
    fs::read_to_string(config_path)
        .ok()
        .and_then(|content| parse_jsonc_value(&content).ok().flatten())
        .is_some_and(|config| {
            config.get("mcp").is_some_and(|mcp| {
                mcp.get(MCP_SERVER_NAME).is_some() || opencode_v2_codemod_entry(mcp).is_some()
            })
        })
}

/// `mcp.servers.codemod`, where OpenCode V2 keeps servers.
fn opencode_v2_codemod_entry(mcp: &Value) -> Option<&Value> {
    mcp.get("servers")?.get(MCP_SERVER_NAME)
}

/// OpenCode config files are JSONC: comments and trailing commas are allowed.
fn parse_jsonc_value(content: &str) -> Result<Option<Value>, jsonc_parser::errors::ParseError> {
    jsonc_parser::parse_to_serde_value(content, &jsonc_parser::ParseOptions::default())
}

fn json_value_to_cst_input(value: &Value) -> CstInputValue {
    match value {
        Value::Null => CstInputValue::Null,
        Value::Bool(value) => CstInputValue::Bool(*value),
        Value::Number(value) => CstInputValue::Number(value.to_string()),
        Value::String(value) => CstInputValue::String(value.clone()),
        Value::Array(items) => {
            CstInputValue::Array(items.iter().map(json_value_to_cst_input).collect())
        }
        Value::Object(entries) => CstInputValue::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), json_value_to_cst_input(value)))
                .collect(),
        ),
    }
}

fn upsert_codemod_mcp_server_opencode_json(
    config_path: &Path,
    replace_existing: bool,
) -> AdapterResult<McpEntryOutcome> {
    let expected_entry = expected_codemod_mcp_server_entry_opencode();

    // OpenCode merges `opencode.json` and `opencode.jsonc`, so a Codemod entry in
    // the sibling file must be kept consistent as well.
    let mut config_paths = vec![config_path.to_path_buf()];
    let is_opencode_config_file = config_path
        .file_name()
        .and_then(|file_name| file_name.to_str())
        .is_some_and(|file_name| OPENCODE_CONFIG_FILE_NAMES.contains(&file_name));
    if let (true, Some(config_dir)) = (is_opencode_config_file, config_path.parent()) {
        for file_name in OPENCODE_CONFIG_FILE_NAMES {
            let sibling_path = config_dir.join(file_name);
            if sibling_path != config_path && opencode_config_defines_codemod_mcp(&sibling_path) {
                config_paths.push(sibling_path);
            }
        }
    }

    // Check every file before writing any of them: one custom entry keeps all.
    let mut updates = Vec::new();
    for path in &config_paths {
        match render_opencode_config_update(path, &expected_entry, replace_existing)? {
            OpencodeConfigUpdate::KeptExisting => return Ok(McpEntryOutcome::KeptExisting),
            OpencodeConfigUpdate::Unchanged => {}
            OpencodeConfigUpdate::Write(content) => updates.push((path, content)),
        }
    }

    for (path, content) in updates {
        write_user_config_file(path, content.as_bytes())?;
    }

    Ok(McpEntryOutcome::Hosted)
}

enum OpencodeConfigUpdate {
    Unchanged,
    Write(String),
    KeptExisting,
}

/// The updated OpenCode config content. Existing files are edited through a
/// JSONC concrete syntax tree so comments, formatting, and unrelated settings
/// are preserved.
fn render_opencode_config_update(
    config_path: &Path,
    expected_entry: &Value,
    replace_existing: bool,
) -> AdapterResult<OpencodeConfigUpdate> {
    if !config_path.exists() {
        let mut mcp = serde_json::Map::new();
        mcp.insert(MCP_SERVER_NAME.to_string(), expected_entry.clone());
        let mut config = serde_json::Map::new();
        config.insert("$schema".to_string(), json!(OPENCODE_CONFIG_SCHEMA_URL));
        config.insert("mcp".to_string(), Value::Object(mcp));
        let serialized = serde_json::to_string_pretty(&Value::Object(config)).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to serialize MCP config {}: {error}",
                config_path.display()
            ))
        })?;
        return Ok(OpencodeConfigUpdate::Write(format!("{serialized}\n")));
    }

    let existing_content = fs::read_to_string(config_path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read MCP config {}: {error}",
            config_path.display()
        ))
    })?;
    let invalid_config_error = |error: jsonc_parser::errors::ParseError| {
        HarnessAdapterError::InstallFailed(format!(
            "MCP config {} is not valid JSON/JSONC: {error}",
            config_path.display()
        ))
    };
    let config = parse_jsonc_value(&existing_content).map_err(invalid_config_error)?;
    let root = CstRootNode::parse(&existing_content, &jsonc_parser::ParseOptions::default())
        .map_err(invalid_config_error)?;

    let top_level_object_error = || {
        HarnessAdapterError::InstallFailed(format!(
            "MCP config {} must contain a top-level JSON object",
            config_path.display()
        ))
    };
    let config_object = match &config {
        // Empty (or comment-only) file: start from an empty object.
        None => None,
        Some(Value::Object(config_object)) => Some(config_object),
        Some(_) => return Err(top_level_object_error()),
    };
    let root_object = match config_object {
        None => root.object_value_or_set(),
        Some(_) => root.object_value().ok_or_else(top_level_object_error)?,
    };

    let has_schema = config_object.is_some_and(|config| config.contains_key("$schema"));
    let mcp_value = config_object.and_then(|config| config.get("mcp"));
    if mcp_value.is_some_and(|mcp| !mcp.is_object()) {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "MCP config {} has non-object `mcp`; fix the JSON and run codemod ai again",
            config_path.display()
        )));
    }

    // A V2 `mcp.servers.codemod` entry wins over a V1 one, so it is the one to
    // check and replace; a V1 entry next to it stays as it is.
    if let Some(v2_entry) = mcp_value.and_then(opencode_v2_codemod_entry) {
        if entry_points_at_hosted_mcp(v2_entry) {
            return Ok(OpencodeConfigUpdate::Unchanged);
        }
        if !replace_existing {
            return Ok(OpencodeConfigUpdate::KeptExisting);
        }
        // V2 has no `enabled` field: servers connect unless `disabled`.
        root_object
            .object_value_or_set("mcp")
            .object_value_or_set("servers")
            .object_value_or_set(MCP_SERVER_NAME)
            .replace_with(json_value_to_cst_input(&json!({
                "type": "remote",
                "url": CODEMOD_REMOTE_MCP_URL
            })));
        return Ok(OpencodeConfigUpdate::Write(root.to_string()));
    }

    let existing_entry = mcp_value.and_then(|mcp| mcp.get(MCP_SERVER_NAME));
    let entry_is_hosted = existing_entry.is_some_and(entry_points_at_hosted_mcp);
    if existing_entry.is_some() && !entry_is_hosted && !replace_existing {
        return Ok(OpencodeConfigUpdate::KeptExisting);
    }
    if entry_is_hosted {
        return Ok(OpencodeConfigUpdate::Unchanged);
    }

    // Only the `codemod` entry is written; `$schema` is added to a new or
    // empty file only.
    if config_object.is_none() && !has_schema {
        root_object.insert(
            0,
            "$schema",
            CstInputValue::String(OPENCODE_CONFIG_SCHEMA_URL.to_string()),
        );
    }
    let mcp_object = root_object.object_value_or_set("mcp");
    let entry_value = json_value_to_cst_input(expected_entry);
    match mcp_object.get(MCP_SERVER_NAME) {
        Some(entry_prop) => entry_prop.set_value(entry_value),
        None => {
            mcp_object.append(MCP_SERVER_NAME, entry_value);
        }
    }

    let mut updated_content = root.to_string();
    if !updated_content.ends_with('\n') {
        updated_content.push('\n');
    }
    Ok(OpencodeConfigUpdate::Write(updated_content))
}

/// Codex: `[mcp_servers.codemod]` with `url`, Codex's streamable HTTP form.
fn upsert_codemod_mcp_server_toml(
    config_path: &Path,
    replace_existing: bool,
) -> AdapterResult<McpEntryOutcome> {
    let existing_content = if config_path.exists() {
        fs::read_to_string(config_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read MCP config {}: {error}",
                config_path.display()
            ))
        })?
    } else {
        String::new()
    };

    let mut document = if existing_content.trim().is_empty() {
        DocumentMut::new()
    } else {
        existing_content.parse::<DocumentMut>().map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "MCP config {} is not valid TOML: {error}",
                config_path.display()
            ))
        })?
    };

    if !document.as_table().contains_key("mcp_servers") {
        let mut servers = Table::new();
        servers.set_implicit(true);
        document["mcp_servers"] = Item::Table(servers);
    }
    let Some(mcp_servers) = document["mcp_servers"].as_table_like_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "MCP config {} has non-table `mcp_servers`; fix the TOML and run codemod ai again",
            config_path.display()
        )));
    };

    if let Some(existing) = mcp_servers.get(MCP_SERVER_NAME) {
        let Some(server) = existing.as_table_like() else {
            return Ok(McpEntryOutcome::KeptExisting);
        };
        if server.get("url").and_then(Item::as_str) == Some(CODEMOD_REMOTE_MCP_URL) {
            return Ok(McpEntryOutcome::Hosted);
        }
        if !replace_existing {
            return Ok(McpEntryOutcome::KeptExisting);
        }
        mcp_servers.remove(MCP_SERVER_NAME);
    }

    let mut server = Table::new();
    server["url"] = value(CODEMOD_REMOTE_MCP_URL);
    mcp_servers.insert(MCP_SERVER_NAME, Item::Table(server));

    write_user_config_file(
        config_path,
        toml_document_with_trailing_newline(&document).as_bytes(),
    )?;
    Ok(McpEntryOutcome::Hosted)
}

/// Serializes a TOML document ending in exactly one newline. A parsed document
/// keeps its trailing newline, so always appending one would grow the file on
/// every re-install.
fn toml_document_with_trailing_newline(document: &DocumentMut) -> String {
    let mut serialized = document.to_string();
    if !serialized.ends_with('\n') {
        serialized.push('\n');
    }
    serialized
}

/// Goose: an `extensions.codemod` entry of type `streamable_http` in
/// `~/.config/goose/config.yaml`, the shape Goose's config docs show.
fn expected_codemod_goose_extension() -> serde_yaml::Value {
    let mut mapping = serde_yaml::Mapping::new();
    let mut set = |key: &str, value: serde_yaml::Value| {
        mapping.insert(serde_yaml::Value::String(key.to_string()), value);
    };
    set(
        "type",
        serde_yaml::Value::String("streamable_http".to_string()),
    );
    set(
        "name",
        serde_yaml::Value::String(MCP_SERVER_NAME.to_string()),
    );
    set("enabled", serde_yaml::Value::Bool(true));
    set(
        "uri",
        serde_yaml::Value::String(CODEMOD_REMOTE_MCP_URL.to_string()),
    );
    set(
        "headers",
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new()),
    );
    set("env_keys", serde_yaml::Value::Sequence(Vec::new()));
    set(
        "envs",
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new()),
    );
    set("timeout", serde_yaml::Value::Number(300.into()));
    serde_yaml::Value::Mapping(mapping)
}

fn upsert_codemod_mcp_extension_goose(
    config_path: &Path,
    replace_existing: bool,
) -> AdapterResult<McpEntryOutcome> {
    let existing = read_optional_config(config_path, "Goose config")?.unwrap_or_default();

    let current = if existing.trim().is_empty() {
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new())
    } else {
        serde_yaml::from_str::<serde_yaml::Value>(&existing).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Goose config {} is not valid YAML, so codemod ai left it as it is: {error}",
                config_path.display()
            ))
        })?
    };
    let mut document = current.clone();

    let Some(root) = document.as_mapping_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Goose config {} must contain a top-level YAML mapping",
            config_path.display()
        )));
    };
    let extensions_value = root
        .entry(serde_yaml::Value::String("extensions".to_string()))
        .or_insert_with(|| serde_yaml::Value::Mapping(serde_yaml::Mapping::new()));
    let Some(extensions) = extensions_value.as_mapping_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Goose config {} has non-mapping `extensions`; fix the YAML and run codemod ai again",
            config_path.display()
        )));
    };

    let key = serde_yaml::Value::String(MCP_SERVER_NAME.to_string());
    if let Some(existing_entry) = extensions.get(&key) {
        let field = |name: &str| existing_entry.get(name).and_then(serde_yaml::Value::as_str);
        if field("type") == Some("streamable_http") && field("uri") == Some(CODEMOD_REMOTE_MCP_URL)
        {
            return Ok(McpEntryOutcome::Hosted);
        }
        if !replace_existing {
            return Ok(McpEntryOutcome::KeptExisting);
        }
    }

    extensions.insert(key, expected_codemod_goose_extension());

    // Edit the text so the user's comments and layout stay; fall back to
    // writing the whole document only when the edit doesn't parse back to it.
    let edited = goose_config_text_with_extension(&existing).filter(|text| {
        serde_yaml::from_str::<serde_yaml::Value>(text)
            .ok()
            .as_ref()
            == Some(&document)
    });
    let content = match edited {
        Some(text) => text,
        None => serde_yaml::to_string(&document).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to serialize Goose config {}: {error}",
                config_path.display()
            ))
        })?,
    };
    write_user_config_file(config_path, content.as_bytes())?;
    Ok(McpEntryOutcome::Hosted)
}

/// Goose's `config.yaml` text with `extensions.codemod` set to the hosted
/// entry: inserted at the end of a block-style `extensions:` mapping (or
/// replacing the `codemod:` entry in it), or a new `extensions:` at the end of
/// the file. Every other line is kept as it is. `None` when `extensions` is
/// written in a form this can't edit (flow style, anchors, ...).
fn goose_config_text_with_extension(existing: &str) -> Option<String> {
    let render = |indent: &str| -> Option<String> {
        let mut mapping = serde_yaml::Mapping::new();
        mapping.insert(
            serde_yaml::Value::String(MCP_SERVER_NAME.to_string()),
            expected_codemod_goose_extension(),
        );
        let text = serde_yaml::to_string(&serde_yaml::Value::Mapping(mapping)).ok()?;
        Some(
            text.lines()
                .map(|line| format!("{indent}{line}\n"))
                .collect(),
        )
    };
    let indent_of = |line: &str| line.len() - line.trim_start().len();
    let is_content = |line: &str| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#')
    };
    let is_key_line = |line: &str, key: &str| {
        line.strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(':'))
            .is_some_and(|rest| {
                let rest = rest.trim();
                rest.is_empty() || rest.starts_with('#')
            })
    };
    let with_newline = |mut text: String| {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text
    };

    let lines: Vec<&str> = existing.split_inclusive('\n').collect();
    let Some(start) = lines
        .iter()
        .position(|line| is_key_line(line, "extensions"))
    else {
        if lines
            .iter()
            .any(|line| line.trim_start().starts_with("extensions") && indent_of(line) == 0)
        {
            return None;
        }
        let mut text = with_newline(existing.to_string());
        text.push_str("extensions:\n");
        text.push_str(&render("  ")?);
        return Some(text);
    };

    // The block runs until the next line with content at column 0.
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| is_content(line) && indent_of(line) == 0)
        .map_or(lines.len(), |(index, _)| index);
    let children = &lines[start + 1..end];
    let indent_width = children
        .iter()
        .find(|line| is_content(line))
        .map(|line| indent_of(line))
        .unwrap_or(2);
    let indent = " ".repeat(indent_width);
    if children
        .iter()
        .filter(|line| is_content(line))
        .any(|line| !line.starts_with(&indent) || line.starts_with('\t'))
    {
        return None;
    }
    let block = render(&indent)?;

    let child_key = children.iter().position(|line| {
        indent_of(line) == indent_width && is_key_line(&line[indent_width..], MCP_SERVER_NAME)
    });
    let (replace_from, replace_to) = match child_key {
        Some(offset) => {
            let from = start + 1 + offset;
            let mut to = from + 1;
            while to < end && (!is_content(lines[to]) || indent_of(lines[to]) > indent_width) {
                to += 1;
            }
            while to > from + 1 && lines[to - 1].trim().is_empty() {
                to -= 1;
            }
            (from, to)
        }
        None => {
            // After the last child, before blank lines and comments that lead
            // into the next top-level key.
            let mut at = end;
            while at > start + 1 && !is_content(lines[at - 1]) {
                at -= 1;
            }
            (at, at)
        }
    };
    let mut text = with_newline(lines[..replace_from].concat());
    text.push_str(&block);
    text.push_str(&lines[replace_to..].concat());
    Some(text)
}

fn list_skills_with_runtime(
    harness: Harness,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<InstalledSkill>> {
    let mut installed = Vec::new();

    for (scope, skill_root) in skill_roots_for_listing(harness, runtime_paths)? {
        if !skill_root.exists() {
            continue;
        }

        let root_entries = fs::read_dir(&skill_root).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read skills directory {}: {error}",
                skill_root.display()
            ))
        })?;

        for entry in root_entries {
            let entry = entry.map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "Failed to read entry in {}: {error}",
                    skill_root.display()
                ))
            })?;

            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let Some(skill_name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };

            let skill_md_path = path.join("SKILL.md");
            if !skill_md_path.exists() {
                continue;
            }

            // Scope this command family to codemod-managed skills only.
            if !is_codemod_managed_skill(skill_name, &skill_md_path) {
                continue;
            }

            let version = read_skill_version_marker(&skill_md_path).ok();
            installed.push(InstalledSkill {
                name: skill_name.to_string(),
                path: skill_md_path,
                version,
                scope: Some(scope),
            });
        }
    }

    installed.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.path.cmp(&right.path))
    });

    Ok(installed)
}

fn verify_skills_with_runtime(
    harness: Harness,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<VerificationCheck>> {
    let installed = list_skills_with_runtime(harness, runtime_paths)?;
    let checks = installed
        .iter()
        .map(verify_installed_skill)
        .collect::<Vec<_>>();

    Ok(checks)
}

fn verify_installed_skill(skill: &InstalledSkill) -> VerificationCheck {
    let fail = |reason: String, fix: String| VerificationCheck {
        skill: skill.name.clone(),
        path: skill.path.clone(),
        scope: skill.scope,
        status: VerificationStatus::Fail,
        reason: Some(reason),
        fix: Some(fix),
    };
    const DELETE_FOLDER: &str = "or delete the folder";

    let content = match fs::read_to_string(&skill.path) {
        Ok(content) => content,
        Err(error) => {
            return fail(
                format!("failed to read SKILL.md: {error}"),
                format!("check the file's permissions, {DELETE_FOLDER}"),
            );
        }
    };

    let frontmatter = match extract_frontmatter(&content) {
        Some(frontmatter) => frontmatter,
        None => {
            return fail(
                "missing YAML frontmatter".to_string(),
                format!(
                    "start the file with a `---` block that has `name:`, `description:` and `allowed-tools:`, {DELETE_FOLDER}"
                ),
            );
        }
    };

    if let Some(required_key) = missing_required_frontmatter_key(frontmatter) {
        let key = required_key.trim_end_matches(':');
        return fail(
            format!("missing required frontmatter key `{key}`"),
            format!("add `{required_key}` to the frontmatter, {DELETE_FOLDER}"),
        );
    }

    let validation_profile = detect_skill_validation_profile(&content);

    if validation_profile == SkillValidationProfile::Unknown {
        return fail(
            "missing compatibility marker".to_string(),
            format!("add a `{SKILL_PACKAGE_COMPATIBILITY_MARKER}` line, {DELETE_FOLDER}"),
        );
    }

    if !content.contains(CODEMOD_VERSION_MARKER_PREFIX) {
        return fail(
            "missing skill version marker".to_string(),
            format!("add a `{CODEMOD_VERSION_MARKER_PREFIX} <version>` line, {DELETE_FOLDER}"),
        );
    }

    let allowed_tools = extract_allowed_tools(frontmatter);
    if allowed_tools.is_empty() {
        return fail(
            "allowed-tools must contain at least one entry".to_string(),
            format!("list at least one tool under `allowed-tools:`, {DELETE_FOLDER}"),
        );
    }

    if validation_profile == SkillValidationProfile::Mcs {
        for allowed_tool in &allowed_tools {
            if !is_safe_allowed_tool(allowed_tool) {
                return fail(
                    format!("unknown or unsafe allowed-tools entry: {allowed_tool}"),
                    format!(
                        "limit `allowed-tools` to `Bash(codemod ...)` or `Bash(npx codemod ...)` entries, {DELETE_FOLDER}"
                    ),
                );
            }
        }
    }

    VerificationCheck {
        skill: skill.name.clone(),
        path: skill.path.clone(),
        scope: skill.scope,
        status: VerificationStatus::Pass,
        reason: None,
        fix: None,
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum SkillValidationProfile {
    Mcs,
    PackageSkill,
    Unknown,
}

fn detect_skill_validation_profile(content: &str) -> SkillValidationProfile {
    match authored_skill_compatibility_marker(content) {
        Some(MCS_COMPATIBILITY_MARKER) => {
            return SkillValidationProfile::Mcs;
        }
        Some(SKILL_PACKAGE_COMPATIBILITY_MARKER) => {
            return SkillValidationProfile::PackageSkill;
        }
        Some(_) | None => {}
    }

    SkillValidationProfile::Unknown
}

fn extract_frontmatter(content: &str) -> Option<&str> {
    if !content.starts_with("---") {
        return None;
    }

    let remaining = &content[3..];
    let end_marker_index = remaining.find("\n---")?;
    Some(remaining[..end_marker_index].trim())
}

fn extract_allowed_tools(frontmatter: &str) -> Vec<String> {
    let mut allowed_tools = Vec::new();
    let mut reading_allowed_tools = false;

    for line in frontmatter.lines() {
        let trimmed_line = line.trim();

        if !reading_allowed_tools {
            if trimmed_line == "allowed-tools:" {
                reading_allowed_tools = true;
            }
            continue;
        }

        if trimmed_line.starts_with("- ") {
            allowed_tools.push(trimmed_line.trim_start_matches("- ").trim().to_string());
            continue;
        }

        if trimmed_line.is_empty() {
            continue;
        }

        if !line.starts_with(' ') && !line.starts_with('\t') {
            break;
        }
    }

    allowed_tools
}

fn missing_required_frontmatter_key(frontmatter: &str) -> Option<&'static str> {
    REQUIRED_FRONTMATTER_KEYS
        .iter()
        .find(|required_key| {
            !frontmatter
                .lines()
                .any(|line| line.trim().starts_with(**required_key))
        })
        .copied()
}

fn is_safe_allowed_tool(allowed_tool: &str) -> bool {
    allowed_tool.starts_with("Bash(codemod ") || allowed_tool.starts_with("Bash(npx codemod ")
}

fn is_codemod_managed_skill(skill_name: &str, skill_md_path: &Path) -> bool {
    if skill_name.starts_with("codemod") {
        return true;
    }

    let Ok(skill_md_content) = fs::read_to_string(skill_md_path) else {
        return false;
    };

    skill_md_content.contains(CODEMOD_COMPATIBILITY_MARKER_PREFIX)
        || skill_md_content.contains(CODEMOD_VERSION_MARKER_PREFIX)
}

fn read_skill_version_marker(skill_md_path: &Path) -> AdapterResult<String> {
    let skill_md_content = fs::read_to_string(skill_md_path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to read {}: {error}",
            skill_md_path.display()
        ))
    })?;

    for line in skill_md_content.lines() {
        let trimmed = line.trim();
        if let Some(version) = trimmed.strip_prefix("codemod-skill-version:") {
            let version = version.trim();
            if !version.is_empty() {
                return Ok(version.to_string());
            }
        }
    }

    Err(HarnessAdapterError::InvalidSkillPackage(format!(
        "Missing skill version marker in {}",
        skill_md_path.display()
    )))
}

fn skill_roots_for_listing(
    harness: Harness,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<(InstallScope, PathBuf)>> {
    let project_root = skills_root_for_harness(harness, InstallScope::Project, runtime_paths)?;

    if runtime_paths.home_dir.is_none() {
        return Ok(vec![(InstallScope::Project, project_root)]);
    }

    let user_root = skills_root_for_harness(harness, InstallScope::User, runtime_paths)?;
    // When run from the home directory (or a symlink to it), the project and
    // user skill roots are the same directory; list it once as user scope so
    // installed skills are not reported twice.
    if same_existing_path(&project_root, &user_root) {
        return Ok(vec![(InstallScope::User, user_root)]);
    }

    Ok(vec![
        (InstallScope::Project, project_root),
        (InstallScope::User, user_root),
    ])
}

fn same_existing_path(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn validate_embedded_mcs_bundle() -> AdapterResult<()> {
    let Some(frontmatter) = extract_frontmatter(MCS_SKILL_MD) else {
        return Err(HarnessAdapterError::InvalidSkillPackage(
            "SKILL.md is missing YAML frontmatter".to_string(),
        ));
    };

    if let Some(required_key) = missing_required_frontmatter_key(frontmatter) {
        return Err(HarnessAdapterError::InvalidSkillPackage(format!(
            "SKILL.md is missing required frontmatter key: {required_key}"
        )));
    }

    serde_yaml::from_str::<serde_yaml::Value>(frontmatter).map_err(|error| {
        HarnessAdapterError::InvalidSkillPackage(format!(
            "SKILL.md frontmatter is invalid YAML: {error}"
        ))
    })?;

    if !MCS_SKILL_MD.contains(MCS_COMPATIBILITY_MARKER) {
        return Err(HarnessAdapterError::InvalidSkillPackage(
            "SKILL.md is missing compatibility marker".to_string(),
        ));
    }

    if !MCS_SKILL_MD.contains(MCS_VERSION_MARKER) {
        return Err(HarnessAdapterError::InvalidSkillPackage(
            "SKILL.md is missing skill version marker".to_string(),
        ));
    }

    if MCS_COMMAND_MD.trim().is_empty() {
        return Err(HarnessAdapterError::InvalidSkillPackage(
            "commands/codemod.md is empty".to_string(),
        ));
    }

    Ok(())
}

fn skills_root_for_harness(
    harness: Harness,
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<PathBuf> {
    match scope {
        InstallScope::Project => Ok(match harness {
            Harness::Claude => runtime_paths.cwd.join(".claude/skills"),
            Harness::Goose => runtime_paths.cwd.join(".goose/skills"),
            Harness::Opencode => runtime_paths.cwd.join(".opencode/skills"),
            Harness::Cursor => runtime_paths.cwd.join(".cursor/skills"),
            Harness::Codex => runtime_paths.cwd.join(CODEX_WORKSPACE_SKILLS_RELATIVE_PATH),
            Harness::Antigravity => runtime_paths.cwd.join(".agents/skills"),
            Harness::Auto => {
                return Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()));
            }
        }),
        InstallScope::User => runtime_paths
            .home_dir
            .as_ref()
            .map(|home| match harness {
                Harness::Claude => home.join(".claude/skills"),
                Harness::Goose => home.join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR).join("skills"),
                Harness::Opencode => home.join(".opencode/skills"),
                Harness::Cursor => home.join(".cursor/skills"),
                Harness::Codex => home.join(".agents/skills"),
                Harness::Antigravity => home.join(".gemini/antigravity/skills"),
                Harness::Auto => PathBuf::new(),
            })
            .ok_or_else(|| {
                HarnessAdapterError::InstallFailed(
                    "Could not determine home directory for --user install".to_string(),
                )
            })
            .and_then(|root| {
                if root.as_os_str().is_empty() {
                    Err(HarnessAdapterError::UnsupportedHarness("auto".to_string()))
                } else {
                    Ok(root)
                }
            }),
    }
}

fn mcs_command_is_available(harness: Harness, scope: InstallScope) -> bool {
    match harness {
        Harness::Claude | Harness::Opencode | Harness::Cursor | Harness::Antigravity => true,
        Harness::Goose => scope == InstallScope::User,
        Harness::Codex | Harness::Auto => false,
    }
}

fn mcs_command_entrypoint_path_for_harness(
    harness: Harness,
    scope: InstallScope,
    command_name: &str,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<PathBuf>> {
    let file_name = format!("{command_name}.md");
    match harness {
        Harness::Claude => Ok(Some(match scope {
            InstallScope::Project => runtime_paths.cwd.join(".claude/commands").join(&file_name),
            InstallScope::User => runtime_paths
                .home_dir
                .as_ref()
                .ok_or_else(|| {
                    HarnessAdapterError::InstallFailed(
                        "Could not determine home directory for --user install".to_string(),
                    )
                })?
                .join(".claude/commands")
                .join(&file_name),
        })),
        Harness::Opencode => Ok(Some(match scope {
            InstallScope::Project => runtime_paths
                .cwd
                .join(".opencode/commands")
                .join(&file_name),
            InstallScope::User => runtime_paths
                .home_dir
                .as_ref()
                .ok_or_else(|| {
                    HarnessAdapterError::InstallFailed(
                        "Could not determine home directory for --user install".to_string(),
                    )
                })?
                .join(".config/opencode/commands")
                .join(&file_name),
        })),
        Harness::Cursor => Ok(Some(match scope {
            InstallScope::Project => runtime_paths.cwd.join(".cursor/commands").join(&file_name),
            InstallScope::User => runtime_paths
                .home_dir
                .as_ref()
                .ok_or_else(|| {
                    HarnessAdapterError::InstallFailed(
                        "Could not determine home directory for --user install".to_string(),
                    )
                })?
                .join(".cursor/commands")
                .join(&file_name),
        })),
        Harness::Antigravity => Ok(Some(match scope {
            InstallScope::Project => runtime_paths.cwd.join(".agents/workflows").join(&file_name),
            InstallScope::User => runtime_paths
                .home_dir
                .as_ref()
                .ok_or_else(|| {
                    HarnessAdapterError::InstallFailed(
                        "Could not determine home directory for --user install".to_string(),
                    )
                })?
                .join(".gemini/antigravity/global_workflows")
                .join(&file_name),
        })),
        Harness::Goose | Harness::Codex => Ok(None),
        Harness::Auto => Err(HarnessAdapterError::UnsupportedHarness("auto".to_string())),
    }
}

fn upsert_goose_mcs_command_with_runtime(
    scope: InstallScope,
    force: bool,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Vec<PathBuf>> {
    let Some((recipe_path, config_path)) = goose_mcs_command_paths(scope, runtime_paths)? else {
        return Ok(Vec::new());
    };

    let recipe_content = goose_mcs_recipe_content();
    write_skill_file(&recipe_path, &recipe_content, force)?;
    upsert_goose_slash_command_config(&config_path, &recipe_path, force)?;

    Ok(vec![recipe_path, config_path])
}

fn goose_mcs_command_paths(
    scope: InstallScope,
    runtime_paths: &RuntimePaths,
) -> AdapterResult<Option<(PathBuf, PathBuf)>> {
    if scope == InstallScope::Project {
        return Ok(None);
    }

    let home_dir = runtime_paths.home_dir.as_ref().ok_or_else(|| {
        HarnessAdapterError::InstallFailed(
            "Could not determine home directory for --user install".to_string(),
        )
    })?;

    let recipe_path = home_dir
        .join(GOOSE_GLOBAL_RECIPES_RELATIVE_DIR)
        .join(format!("{MCS_COMMAND_NAME}.yaml"));
    let config_path = home_dir.join(GOOSE_CONFIG_RELATIVE_PATH);
    Ok(Some((recipe_path, config_path)))
}

fn goose_mcs_recipe_content() -> String {
    let indented_instructions = MCS_COMMAND_MD
        .trim()
        .lines()
        .map(|line| format!("  {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "version: 1.0.0\ntitle: codemod\ndescription: Search, run, or create codemods with the installed Codemod master skill.\ninstructions: |\n{indented_instructions}\n"
    )
}

fn goose_config_requires_force(config_path: &Path, recipe_path: &Path) -> AdapterResult<bool> {
    let existing = if config_path.exists() {
        fs::read_to_string(config_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read Goose config {}: {error}",
                config_path.display()
            ))
        })?
    } else {
        return Ok(false);
    };

    let document = serde_yaml::from_str::<serde_yaml::Value>(&existing).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Goose config {} is not valid YAML: {error}",
            config_path.display()
        ))
    })?;

    let Some(entry) = goose_slash_command_entry(document, MCS_COMMAND_NAME) else {
        return Ok(false);
    };

    let existing_recipe_path = entry
        .get(serde_yaml::Value::String("recipe_path".to_string()))
        .and_then(serde_yaml::Value::as_str)
        .unwrap_or_default();

    Ok(existing_recipe_path != recipe_path.to_string_lossy())
}

fn upsert_goose_slash_command_config(
    config_path: &Path,
    recipe_path: &Path,
    force: bool,
) -> AdapterResult<()> {
    let existing = if config_path.exists() {
        fs::read_to_string(config_path).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to read Goose config {}: {error}",
                config_path.display()
            ))
        })?
    } else {
        String::new()
    };

    let mut document = if existing.trim().is_empty() {
        serde_yaml::Value::Mapping(serde_yaml::Mapping::new())
    } else {
        serde_yaml::from_str::<serde_yaml::Value>(&existing).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Goose config {} is not valid YAML: {error}",
                config_path.display()
            ))
        })?
    };

    let Some(root) = document.as_mapping_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Goose config {} must contain a top-level YAML mapping",
            config_path.display()
        )));
    };

    let slash_commands_key = serde_yaml::Value::String("slash_commands".to_string());
    let commands_value = root
        .entry(slash_commands_key)
        .or_insert_with(|| serde_yaml::Value::Sequence(Vec::new()));
    let Some(commands) = commands_value.as_sequence_mut() else {
        return Err(HarnessAdapterError::InstallFailed(format!(
            "Goose config {} has non-sequence `slash_commands` entry",
            config_path.display()
        )));
    };

    let recipe_path_str = recipe_path.to_string_lossy().to_string();
    let mut found = false;
    let original_document = document_before_slash_command(&existing);

    for command in commands.iter_mut() {
        let Some(mapping) = command.as_mapping_mut() else {
            continue;
        };

        let command_name = mapping
            .get(serde_yaml::Value::String("command".to_string()))
            .and_then(serde_yaml::Value::as_str);
        if command_name != Some(MCS_COMMAND_NAME) {
            continue;
        }

        let recipe_key = serde_yaml::Value::String("recipe_path".to_string());
        let current_recipe = mapping
            .get(&recipe_key)
            .and_then(serde_yaml::Value::as_str)
            .unwrap_or_default();
        if current_recipe != recipe_path_str && !force {
            return Err(HarnessAdapterError::InstallFailed(format!(
                "Goose config already registers /{MCS_COMMAND_NAME}. Re-run with --force to overwrite."
            )));
        }

        mapping.insert(
            recipe_key,
            serde_yaml::Value::String(recipe_path_str.clone()),
        );
        found = true;
        break;
    }

    if !found {
        let mut mapping = serde_yaml::Mapping::new();
        mapping.insert(
            serde_yaml::Value::String("command".to_string()),
            serde_yaml::Value::String(MCS_COMMAND_NAME.to_string()),
        );
        mapping.insert(
            serde_yaml::Value::String("recipe_path".to_string()),
            serde_yaml::Value::String(recipe_path_str),
        );
        commands.push(serde_yaml::Value::Mapping(mapping.clone()));
        // Append the entry to the text so comments and layout stay.
        let appended = goose_config_text_with_slash_command(&existing, &mapping).filter(|text| {
            serde_yaml::from_str::<serde_yaml::Value>(text)
                .ok()
                .as_ref()
                == Some(&document)
        });
        if let Some(text) = appended {
            write_user_config_file(config_path, text.as_bytes())?;
            return Ok(());
        }
    }
    if original_document.as_ref() == Some(&document) {
        return Ok(());
    }

    let serialized = serde_yaml::to_string(&document).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!(
            "Failed to serialize Goose config {}: {error}",
            config_path.display()
        ))
    })?;
    write_user_config_file(config_path, serialized.as_bytes())?;
    Ok(())
}

fn document_before_slash_command(existing: &str) -> Option<serde_yaml::Value> {
    if existing.trim().is_empty() {
        return None;
    }
    serde_yaml::from_str(existing).ok()
}

/// Goose's `config.yaml` text with `entry` appended to the block-style
/// `slash_commands:` list (or a new list at the end of the file). `None` when
/// the list is written in a form this can't edit.
fn goose_config_text_with_slash_command(
    existing: &str,
    entry: &serde_yaml::Mapping,
) -> Option<String> {
    let rendered = serde_yaml::to_string(&serde_yaml::Value::Mapping(entry.clone())).ok()?;
    let render = |indent: &str| -> String {
        rendered
            .lines()
            .enumerate()
            .map(|(index, line)| {
                let marker = if index == 0 { "- " } else { "  " };
                format!("{indent}{marker}{line}\n")
            })
            .collect()
    };
    let indent_of = |line: &str| line.len() - line.trim_start().len();
    let is_content = |line: &str| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with('#')
    };
    let lines: Vec<&str> = existing.split_inclusive('\n').collect();
    let start = lines.iter().position(|line| {
        line.strip_prefix("slash_commands:")
            .is_some_and(|rest| rest.trim().is_empty() || rest.trim().starts_with('#'))
    });
    let text = |prefix: String, insert: String, rest: String| {
        let mut prefix = prefix;
        if !prefix.is_empty() && !prefix.ends_with('\n') {
            prefix.push('\n');
        }
        prefix + insert.as_str() + rest.as_str()
    };
    let Some(start) = start else {
        if lines.iter().any(|line| line.starts_with("slash_commands")) {
            return None;
        }
        return Some(text(
            existing.to_string(),
            format!("slash_commands:\n{}", render("")),
            String::new(),
        ));
    };
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| is_content(line) && indent_of(line) == 0 && !line.starts_with('-'))
        .map_or(lines.len(), |(index, _)| index);
    let first_item = lines[start + 1..end].iter().find(|line| is_content(line))?;
    if !first_item.trim_start().starts_with("- ") {
        return None;
    }
    let indent = " ".repeat(indent_of(first_item));
    let mut at = end;
    while at > start + 1 && !is_content(lines[at - 1]) {
        at -= 1;
    }
    Some(text(
        lines[..at].concat(),
        render(&indent),
        lines[at..].concat(),
    ))
}

fn goose_slash_command_entry(
    document: serde_yaml::Value,
    command_name: &str,
) -> Option<serde_yaml::Mapping> {
    document
        .as_mapping()?
        .get(serde_yaml::Value::String("slash_commands".to_string()))?
        .as_sequence()?
        .iter()
        .filter_map(serde_yaml::Value::as_mapping)
        .find(|mapping| {
            mapping
                .get(serde_yaml::Value::String("command".to_string()))
                .and_then(serde_yaml::Value::as_str)
                == Some(command_name)
        })
        .cloned()
}

fn write_skill_file(path: &Path, content: &str, force: bool) -> AdapterResult<()> {
    if path.exists() && !force {
        if managed_text_file_requires_force(path, content)? {
            return Err(HarnessAdapterError::InstallFailed(format!(
                "Skill file already exists at {}. Re-run with --force to overwrite.",
                path.display()
            )));
        }

        return Ok(());
    }

    if let Some(parent_dir) = path.parent() {
        fs::create_dir_all(parent_dir).map_err(|error| {
            HarnessAdapterError::InstallFailed(format!(
                "Failed to create directory {}: {error}",
                parent_dir.display()
            ))
        })?;
    }

    fs::write(path, content).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!("Failed to write {}: {error}", path.display()))
    })?;

    Ok(())
}

fn managed_text_file_requires_force(path: &Path, content: &str) -> AdapterResult<bool> {
    if !path.exists() {
        return Ok(false);
    }

    let existing = fs::read_to_string(path).map_err(|error| {
        HarnessAdapterError::InstallFailed(format!("Failed to read {}: {error}", path.display()))
    })?;
    Ok(existing != content)
}

fn write_package_skill_directory(
    source_dir: &Path,
    destination_dir: &Path,
    force: bool,
) -> AdapterResult<()> {
    if destination_dir.exists() {
        if force {
            fs::remove_dir_all(destination_dir).map_err(|error| {
                HarnessAdapterError::SkillPackageInstallFailed(format!(
                    "Failed to remove existing skill directory {}: {error}",
                    destination_dir.display()
                ))
            })?;
        } else if package_skill_directories_match(source_dir, destination_dir)? {
            // Idempotent install: existing files already match authored skill content.
            return Ok(());
        } else {
            return Err(HarnessAdapterError::SkillPackageInstallFailed(format!(
                "Skill directory already exists at {} with different content. Re-run with --force to overwrite.",
                destination_dir.display()
            )));
        }
    }

    copy_directory_recursive(source_dir, destination_dir)
}

fn copy_directory_recursive(source_dir: &Path, destination_dir: &Path) -> AdapterResult<()> {
    fs::create_dir_all(destination_dir).map_err(|error| {
        HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Failed to create destination skill directory {}: {error}",
            destination_dir.display()
        ))
    })?;

    let entries = fs::read_dir(source_dir).map_err(|error| {
        HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Failed to read source skill directory {}: {error}",
            source_dir.display()
        ))
    })?;

    for entry in entries {
        let entry = entry.map_err(|error| {
            HarnessAdapterError::SkillPackageInstallFailed(format!(
                "Failed to read entry in source skill directory {}: {error}",
                source_dir.display()
            ))
        })?;
        let source_path = entry.path();
        let destination_path = destination_dir.join(entry.file_name());

        if source_path.is_dir() {
            copy_directory_recursive(&source_path, &destination_path)?;
        } else if source_path.is_file() {
            if let Some(parent_dir) = destination_path.parent() {
                fs::create_dir_all(parent_dir).map_err(|error| {
                    HarnessAdapterError::SkillPackageInstallFailed(format!(
                        "Failed to create destination directory {}: {error}",
                        parent_dir.display()
                    ))
                })?;
            }
            fs::copy(&source_path, &destination_path).map_err(|error| {
                HarnessAdapterError::SkillPackageInstallFailed(format!(
                    "Failed to copy skill file {} -> {}: {error}",
                    source_path.display(),
                    destination_path.display()
                ))
            })?;
        }
    }

    Ok(())
}

fn package_skill_directories_match(
    source_dir: &Path,
    destination_dir: &Path,
) -> AdapterResult<bool> {
    let source_files = collect_relative_files(source_dir)?;
    let destination_files = collect_relative_files(destination_dir)?;

    if source_files != destination_files {
        return Ok(false);
    }

    for relative_path in source_files {
        let source_content = fs::read(source_dir.join(&relative_path)).map_err(|error| {
            HarnessAdapterError::SkillPackageInstallFailed(format!(
                "Failed to read source skill file {}: {error}",
                source_dir.join(&relative_path).display()
            ))
        })?;
        let destination_content =
            fs::read(destination_dir.join(&relative_path)).map_err(|error| {
                HarnessAdapterError::SkillPackageInstallFailed(format!(
                    "Failed to read destination skill file {}: {error}",
                    destination_dir.join(&relative_path).display()
                ))
            })?;

        if source_content != destination_content {
            return Ok(false);
        }
    }

    Ok(true)
}

fn collect_relative_files(root_dir: &Path) -> AdapterResult<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_relative_files_recursive(root_dir, root_dir, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_relative_files_recursive(
    root_dir: &Path,
    current_dir: &Path,
    files: &mut Vec<PathBuf>,
) -> AdapterResult<()> {
    let entries = fs::read_dir(current_dir).map_err(|error| {
        HarnessAdapterError::SkillPackageInstallFailed(format!(
            "Failed to read skill directory {}: {error}",
            current_dir.display()
        ))
    })?;

    for entry in entries {
        let entry = entry.map_err(|error| {
            HarnessAdapterError::SkillPackageInstallFailed(format!(
                "Failed to read entry in skill directory {}: {error}",
                current_dir.display()
            ))
        })?;
        let path = entry.path();
        if path.is_dir() {
            collect_relative_files_recursive(root_dir, &path, files)?;
            continue;
        }

        if path.is_file() {
            let relative_path = path.strip_prefix(root_dir).map_err(|error| {
                HarnessAdapterError::SkillPackageInstallFailed(format!(
                    "Failed to normalize skill file path {}: {error}",
                    path.display()
                ))
            })?;
            files.push(relative_path.to_path_buf());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::manifest::CodemodManifest;
    use crate::utils::package_validation::validate_skill_behavior;
    use crate::utils::skill_layout::{
        derive_skill_name_from_package_name, AGENTS_SKILL_ROOT_RELATIVE_PATH,
    };
    use std::path::Path;
    use tempfile::tempdir;

    const ALL_HARNESSES: [Harness; 6] = [
        Harness::Claude,
        Harness::Goose,
        Harness::Opencode,
        Harness::Cursor,
        Harness::Codex,
        Harness::Antigravity,
    ];

    const MCP_CAPABLE_HARNESSES: [Harness; 5] = [
        Harness::Claude,
        Harness::Goose,
        Harness::Opencode,
        Harness::Cursor,
        Harness::Codex,
    ];

    fn expected_harness_root(
        runtime_paths: &RuntimePaths,
        harness: Harness,
        scope: InstallScope,
    ) -> PathBuf {
        match harness {
            Harness::Claude => match scope {
                InstallScope::Project => runtime_paths.cwd.join(".claude"),
                InstallScope::User => runtime_paths.home_dir.as_ref().unwrap().join(".claude"),
            },
            Harness::Goose => match scope {
                InstallScope::Project => runtime_paths.cwd.join(".goose"),
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR),
            },
            Harness::Opencode => match scope {
                InstallScope::Project => runtime_paths.cwd.join(".opencode"),
                InstallScope::User => runtime_paths.home_dir.as_ref().unwrap().join(".opencode"),
            },
            Harness::Cursor => match scope {
                InstallScope::Project => runtime_paths.cwd.join(".cursor"),
                InstallScope::User => runtime_paths.home_dir.as_ref().unwrap().join(".cursor"),
            },
            Harness::Codex => match scope {
                InstallScope::Project => runtime_paths.cwd.join(CODEX_CONFIG_DIR_NAME),
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(CODEX_CONFIG_DIR_NAME),
            },
            Harness::Antigravity => match scope {
                InstallScope::Project => runtime_paths.cwd.join(ANTIGRAVITY_WORKSPACE_ROOT),
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(ANTIGRAVITY_USER_ROOT),
            },
            Harness::Auto => panic!("auto is not valid for harness-specific tests"),
        }
    }

    fn expected_project_mcp_path(
        runtime_paths: &RuntimePaths,
        harness: Harness,
    ) -> Option<PathBuf> {
        match harness {
            Harness::Claude => Some(runtime_paths.cwd.join(".mcp.json")),
            Harness::Opencode => Some(runtime_paths.cwd.join("opencode.json")),
            Harness::Cursor => Some(runtime_paths.cwd.join(".cursor/mcp.json")),
            Harness::Codex => Some(runtime_paths.cwd.join(".codex/config.toml")),
            Harness::Goose | Harness::Antigravity => None,
            Harness::Auto => panic!("auto is not valid for harness-specific tests"),
        }
    }

    fn expected_mcs_command_path(
        runtime_paths: &RuntimePaths,
        harness: Harness,
        scope: InstallScope,
        command_name: &str,
    ) -> Option<PathBuf> {
        let file_name = format!("{command_name}.md");
        match harness {
            Harness::Claude => Some(match scope {
                InstallScope::Project => {
                    runtime_paths.cwd.join(".claude/commands").join(&file_name)
                }
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(".claude/commands")
                    .join(&file_name),
            }),
            Harness::Opencode => Some(match scope {
                InstallScope::Project => runtime_paths
                    .cwd
                    .join(".opencode/commands")
                    .join(&file_name),
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(".config/opencode/commands")
                    .join(&file_name),
            }),
            Harness::Cursor => Some(match scope {
                InstallScope::Project => {
                    runtime_paths.cwd.join(".cursor/commands").join(&file_name)
                }
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(".cursor/commands")
                    .join(&file_name),
            }),
            Harness::Antigravity => Some(match scope {
                InstallScope::Project => {
                    runtime_paths.cwd.join(".agents/workflows").join(&file_name)
                }
                InstallScope::User => runtime_paths
                    .home_dir
                    .as_ref()
                    .unwrap()
                    .join(".gemini/antigravity/global_workflows")
                    .join(&file_name),
            }),
            Harness::Goose | Harness::Codex | Harness::Auto => None,
        }
    }

    fn expected_goose_mcs_command_paths(runtime_paths: &RuntimePaths) -> Vec<PathBuf> {
        let home_dir = runtime_paths.home_dir.as_ref().unwrap();
        vec![
            home_dir
                .join(GOOSE_GLOBAL_RECIPES_RELATIVE_DIR)
                .join(format!("{MCS_COMMAND_NAME}.yaml")),
            home_dir.join(GOOSE_CONFIG_RELATIVE_PATH),
        ]
    }

    fn expected_managed_state_path(
        runtime_paths: &RuntimePaths,
        harness: Harness,
        scope: InstallScope,
    ) -> PathBuf {
        expected_harness_root(runtime_paths, harness, scope)
            .join(CODEMOD_MANAGED_STATE_RELATIVE_PATH)
    }

    fn expected_periodic_runner_path(
        runtime_paths: &RuntimePaths,
        harness: Harness,
        scope: InstallScope,
    ) -> PathBuf {
        expected_harness_root(runtime_paths, harness, scope)
            .join(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR)
            .join(CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME)
    }

    fn expected_periodic_integration_path(
        runtime_paths: &RuntimePaths,
        harness: Harness,
        scope: InstallScope,
    ) -> PathBuf {
        let harness_root = expected_harness_root(runtime_paths, harness, scope);
        periodic_update_trigger_strategy(harness, scope, runtime_paths, &harness_root)
            .unwrap()
            .integration_path
    }

    fn runtime_paths_with_temp_roots() -> (RuntimePaths, tempfile::TempDir) {
        let temp_dir = tempdir().unwrap();
        let bin_dir = temp_dir.path().join("bin");
        std::fs::create_dir_all(&bin_dir).unwrap();
        let codemod_executable = bin_dir.join("codemod");
        fs::write(&codemod_executable, "#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            let mut permissions = fs::metadata(&codemod_executable).unwrap().permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(&codemod_executable, permissions).unwrap();
        }

        let runtime_paths = RuntimePaths {
            cwd: temp_dir.path().join("workspace"),
            home_dir: Some(temp_dir.path().join("home")),
            codex_home: Some(temp_dir.path().join("home").join(CODEX_CONFIG_DIR_NAME)),
            current_executable: Some(codemod_executable),
        };
        std::fs::create_dir_all(&runtime_paths.cwd).unwrap();
        std::fs::create_dir_all(runtime_paths.home_dir.as_ref().unwrap()).unwrap();
        (runtime_paths, temp_dir)
    }

    const CLAUDE_PROJECT_RUNNER_COMMAND: &str =
        "\"$CLAUDE_PROJECT_DIR\"/.claude/codemod/periodic-update/check-updates.sh";
    const LEGACY_UNIX_NPX_LAUNCHER: &str =
        "/Users/dev/.npm/_npx/0a1b2c3d/node_modules/@codemod.com/cli-darwin-arm64/codemod";
    const LEGACY_WINDOWS_NPX_LAUNCHER: &str = r"C:\Users\dev\AppData\Local\npm-cache\_npx\0a1b2c3d\node_modules\@codemod.com\cli-win32-x64-msvc\codemod.exe";
    const LEGACY_PROJECT_RUNNER: &str =
        "/machine-a/project/.claude/codemod/periodic-update/check-updates.sh";
    const PROJECT_RUNNER_RELATIVE_PATH: &str = ".claude/codemod/periodic-update/check-updates.sh";

    fn claude_session_start_commands(settings: &str) -> Vec<String> {
        let settings: Value = serde_json::from_str(settings).unwrap();
        settings["hooks"][CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|entry| entry["hooks"].as_array().unwrap().iter())
            .filter_map(|hook| hook["command"].as_str().map(str::to_string))
            .collect()
    }

    fn write_fake_executable(path: &Path, script: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, script).unwrap();
        #[cfg(unix)]
        {
            let mut permissions = fs::metadata(path).unwrap().permissions();
            permissions.set_mode(0o755);
            fs::set_permissions(path, permissions).unwrap();
        }
    }

    /// A project whose path contains spaces, installed by a CLI that npx launched
    /// from its package cache, with npx's transient `.bin` shim first on PATH.
    fn npx_launched_runtime_paths(root: &Path, project_dir_name: &str) -> RuntimePaths {
        let npx_modules = root.join("npm cache/_npx/0a1b2c3d/node_modules");
        let npx_executable = npx_modules.join("@codemod.com/cli-darwin-arm64/codemod");
        write_fake_executable(&npx_executable, "#!/bin/sh\nexit 0\n");
        write_fake_executable(&npx_modules.join(".bin/codemod"), "#!/bin/sh\nexit 0\n");
        let home_dir = root.join("home dir");
        let runtime_paths = RuntimePaths {
            cwd: root.join(project_dir_name),
            home_dir: Some(home_dir.clone()),
            codex_home: Some(home_dir.join(CODEX_CONFIG_DIR_NAME)),
            current_executable: Some(npx_executable),
        };
        fs::create_dir_all(&runtime_paths.cwd).unwrap();
        fs::create_dir_all(&home_dir).unwrap();
        runtime_paths
    }

    fn install_mcp(
        harness: Harness,
        scope: InstallScope,
        runtime_paths: &RuntimePaths,
    ) -> Option<PathBuf> {
        install_mcp_server_config(
            harness,
            &InstallRequest {
                scope,
                force: false,
                replace_mcp_entry: false,
                unattended: false,
            },
            runtime_paths,
        )
        .unwrap()
    }

    /// Writes a Claude MCP config holding `codemod` plus an unrelated user server.
    fn write_claude_mcp_config(path: &Path, codemod: Value) -> String {
        let content = json!({ "mcpServers": {
            "codemod": codemod,
            "custom": { "command": "node", "args": ["server.js"] }
        } })
        .to_string();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &content).unwrap();
        content
    }

    fn read_json(path: &Path) -> Value {
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    fn install_claude_project_hook(
        runtime_paths: &RuntimePaths,
    ) -> PeriodicUpdateTriggerUpsertResult {
        upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::Manual,
            runtime_paths,
        )
        .unwrap()
    }

    /// Commits `.claude/settings.json` with one SessionStart entry per given entry.
    fn commit_claude_session_start(runtime_paths: &RuntimePaths, entries: Vec<Value>) -> PathBuf {
        let settings_path = runtime_paths.cwd.join(".claude/settings.json");
        fs::create_dir_all(settings_path.parent().unwrap()).unwrap();
        fs::write(
            &settings_path,
            json!({ "hooks": { "SessionStart": entries } }).to_string(),
        )
        .unwrap();
        settings_path
    }

    fn command_hook(command: &str) -> Value {
        json!({ "hooks": [{ "type": "command", "command": command }] })
    }

    fn session_start_after_project_install(runtime_paths: &RuntimePaths) -> Vec<String> {
        install_claude_project_hook(runtime_paths);
        claude_session_start_commands(
            &fs::read_to_string(runtime_paths.cwd.join(".claude/settings.json")).unwrap(),
        )
    }

    #[test]
    fn project_mcp_entry_is_the_hosted_server_in_each_harness_format() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let cwd = &runtime_paths.cwd;

        let claude = install_mcp(Harness::Claude, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(claude, cwd.join(".mcp.json"));
        assert_eq!(
            read_json(&claude)["mcpServers"]["codemod"],
            json!({ "type": "http", "url": CODEMOD_REMOTE_MCP_URL })
        );

        let cursor = install_mcp(Harness::Cursor, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(cursor, cwd.join(".cursor/mcp.json"));
        assert_eq!(
            read_json(&cursor)["mcpServers"]["codemod"],
            json!({ "url": CODEMOD_REMOTE_MCP_URL })
        );

        let opencode =
            install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(opencode, cwd.join("opencode.json"));
        assert_eq!(
            read_json(&opencode)["mcp"]["codemod"],
            json!({ "type": "remote", "url": CODEMOD_REMOTE_MCP_URL, "enabled": true })
        );

        let codex = install_mcp(Harness::Codex, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(codex, cwd.join(".codex/config.toml"));
        assert_eq!(
            fs::read_to_string(&codex).unwrap(),
            format!("[mcp_servers.codemod]\nurl = \"{CODEMOD_REMOTE_MCP_URL}\"\n")
        );

        // Goose reads extensions only from its user config.
        assert_eq!(
            install_mcp(Harness::Goose, InstallScope::Project, &runtime_paths),
            None
        );
        assert!(!cwd.join(".goose/mcp.json").exists());
    }

    #[test]
    fn user_mcp_entry_is_the_hosted_server_in_each_harness_format() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let home = runtime_paths.home_dir.clone().unwrap();

        let claude = install_mcp(Harness::Claude, InstallScope::User, &runtime_paths).unwrap();
        assert_eq!(claude, home.join(".claude.json"));
        assert_eq!(
            read_json(&claude)["mcpServers"]["codemod"],
            json!({ "type": "http", "url": CODEMOD_REMOTE_MCP_URL })
        );

        let goose = install_mcp(Harness::Goose, InstallScope::User, &runtime_paths).unwrap();
        assert_eq!(goose, home.join(".config/goose/config.yaml"));
        let config: serde_yaml::Value =
            serde_yaml::from_str(&fs::read_to_string(&goose).unwrap()).unwrap();
        let extension = &config["extensions"]["codemod"];
        assert_eq!(extension["type"].as_str(), Some("streamable_http"));
        assert_eq!(extension["uri"].as_str(), Some(CODEMOD_REMOTE_MCP_URL));
        assert_eq!(extension["enabled"].as_bool(), Some(true));

        let codex = install_mcp(Harness::Codex, InstallScope::User, &runtime_paths).unwrap();
        assert!(fs::read_to_string(codex)
            .unwrap()
            .contains(&format!("url = \"{CODEMOD_REMOTE_MCP_URL}\"")));
    }

    #[test]
    fn mcp_config_pins_no_cli_version() {
        let temp_dir = tempdir().unwrap();
        let runtime_paths = npx_launched_runtime_paths(temp_dir.path(), "my project");
        for harness in MCP_CAPABLE_HARNESSES {
            for scope in [InstallScope::Project, InstallScope::User] {
                let Some(path) = install_mcp(harness, scope, &runtime_paths) else {
                    continue;
                };
                let content = fs::read_to_string(&path).unwrap();
                assert!(
                    !content.contains("codemod@"),
                    "{harness:?} {scope:?}: {content}"
                );
                assert!(
                    !content.contains("command"),
                    "{harness:?} {scope:?}: {content}"
                );
            }
        }
    }

    #[test]
    fn project_install_writes_no_machine_specific_paths_into_committed_files() {
        let temp_dir = tempdir().unwrap();
        let runtime_paths = npx_launched_runtime_paths(temp_dir.path(), "my project");
        let mut committed = vec![runtime_paths.cwd.join(".mcp.json")];
        install_mcp(Harness::Claude, InstallScope::Project, &runtime_paths).unwrap();
        committed.extend(install_claude_project_hook(&runtime_paths).tracked_paths);
        let machine_root = temp_dir.path().to_string_lossy().to_string();
        let leaks: Vec<_> = committed
            .iter()
            .filter(|path| {
                let content = fs::read_to_string(path).unwrap();
                content.contains(&machine_root) || content.contains(NPX_CACHE_DIR_NAME)
            })
            .collect();
        assert!(leaks.is_empty(), "machine paths leaked into {leaks:?}");
    }

    fn install_mcp_forced(
        harness: Harness,
        scope: InstallScope,
        runtime_paths: &RuntimePaths,
    ) -> Option<PathBuf> {
        install_mcp_server_config(
            harness,
            &InstallRequest {
                scope,
                force: true,
                replace_mcp_entry: true,
                unattended: false,
            },
            runtime_paths,
        )
        .unwrap()
    }

    #[test]
    fn local_mcp_entries_are_kept_unless_forced() {
        // codemod ai can't tell whether it or the user wrote these, so it
        // leaves them; an explicit --force moves them to the hosted server.
        for local in [
            json!({ "command": "npx", "args": ["-y", "codemod@2.1.0", "mcp"] }),
            json!({ "command": "npx", "args": ["codemod", "mcp"] }),
            json!({ "command": "codemod", "args": ["mcp"] }),
            json!({ "command": LEGACY_UNIX_NPX_LAUNCHER, "args": ["mcp"] }),
            json!({ "command": LEGACY_WINDOWS_NPX_LAUNCHER, "args": ["mcp"] }),
        ] {
            for harness in [Harness::Claude, Harness::Cursor] {
                for scope in [InstallScope::Project, InstallScope::User] {
                    let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
                    let config_path = mcp_config_path_for_harness(harness, scope, &runtime_paths)
                        .unwrap()
                        .unwrap();
                    let committed = write_claude_mcp_config(&config_path, local.clone());
                    assert_eq!(install_mcp(harness, scope, &runtime_paths), None, "{local}");
                    assert_eq!(fs::read_to_string(&config_path).unwrap(), committed);
                    assert!(!config_backup_path(&config_path).exists());

                    assert_eq!(
                        install_mcp_forced(harness, scope, &runtime_paths),
                        Some(config_path.clone())
                    );
                    let after = read_json(&config_path);
                    assert_eq!(
                        after["mcpServers"]["codemod"],
                        expected_codemod_mcp_server_entry_json(harness),
                        "{local}"
                    );
                    assert_eq!(
                        after["mcpServers"]["custom"],
                        json!({ "command": "node", "args": ["server.js"] })
                    );
                    assert_eq!(
                        fs::read_to_string(config_backup_path(&config_path)).unwrap(),
                        committed
                    );
                }
            }
        }
    }

    #[test]
    fn local_codex_and_opencode_entries_are_kept_unless_forced() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let codex_path = runtime_paths.cwd.join(".codex/config.toml");
        fs::create_dir_all(codex_path.parent().unwrap()).unwrap();
        let codex = "# my settings\nmodel = \"o3\"\n\n[mcp_servers.codemod]\ncommand = \"npx\"\nargs = [\"-y\", \"codemod@2.1.0\", \"mcp\"]\n";
        fs::write(&codex_path, codex).unwrap();
        assert_eq!(
            install_mcp(Harness::Codex, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&codex_path).unwrap(), codex);
        install_mcp_forced(Harness::Codex, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(
            fs::read_to_string(&codex_path).unwrap(),
            format!(
                "# my settings\nmodel = \"o3\"\n\n[mcp_servers.codemod]\nurl = \"{CODEMOD_REMOTE_MCP_URL}\"\n"
            )
        );

        let opencode_path = runtime_paths.cwd.join("opencode.json");
        let opencode = json!({ "$schema": OPENCODE_CONFIG_SCHEMA_URL, "mcp": { "codemod": {
            "type": "local", "enabled": true,
            "command": ["npx", "-y", "codemod@2.1.0", "mcp"]
        } } })
        .to_string();
        fs::write(&opencode_path, &opencode).unwrap();
        assert_eq!(
            install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&opencode_path).unwrap(), opencode);
        install_mcp_forced(Harness::Opencode, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(
            read_json(&opencode_path)["mcp"]["codemod"],
            json!({ "type": "remote", "url": CODEMOD_REMOTE_MCP_URL, "enabled": true })
        );
    }

    /// OpenCode V2 keeps servers in `mcp.servers`; that entry wins over
    /// `mcp.codemod`, so it is the one `--force` replaces, in V2's shape.
    #[test]
    fn a_v2_opencode_entry_is_kept_unless_forced() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join("opencode.jsonc");
        let config = |entry: &str| {
            format!(
                r#"{{
  // project settings
  "mcp": {{
    "timeout": {{ "startup": 45000 }}, // slow network
    // the V1 entry
    "codemod": {{ "type": "local", "command": ["codemod", "mcp"], "enabled": false }},
    "servers": {{
      /* team server */
      "other": {{ "type": "remote", "url": "https://example.com/mcp", }},
      // codemod server
      "codemod": {entry}, // after codemod
    }},
  }},
}}
"#
            )
        };
        let custom = config(r#"{ "type": "local", "command": ["codemod", "mcp"] }"#);
        fs::write(&config_path, &custom).unwrap();

        assert_eq!(
            install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&config_path).unwrap(), custom);
        assert!(!config_backup_path(&config_path).exists());

        assert_eq!(
            install_mcp_forced(Harness::Opencode, InstallScope::Project, &runtime_paths),
            Some(config_path.clone())
        );
        let forced = fs::read_to_string(&config_path).unwrap();
        assert_eq!(
            forced,
            config(&format!(
                "{{\n        \"type\": \"remote\",\n        \"url\": \"{CODEMOD_REMOTE_MCP_URL}\"\n      }}"
            ))
        );
        assert_eq!(
            fs::read_to_string(config_backup_path(&config_path)).unwrap(),
            custom
        );

        // Forcing again changes nothing.
        install_mcp_forced(Harness::Opencode, InstallScope::Project, &runtime_paths).unwrap();
        assert_eq!(fs::read_to_string(&config_path).unwrap(), forced);
    }

    #[test]
    fn a_v2_opencode_entry_in_the_other_config_file_is_kept_unless_forced() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let json_path = runtime_paths.cwd.join("opencode.json");
        let jsonc_path = runtime_paths.cwd.join("opencode.jsonc");
        let json_content = "{ \"model\": \"anthropic/claude\" }\n";
        let jsonc_content = "{\n  // custom codemod server\n  \"mcp\": { \"servers\": { \"codemod\": { \"type\": \"local\", \"command\": [\"custom\"] } } },\n}\n";
        fs::write(&json_path, json_content).unwrap();
        fs::write(&jsonc_path, jsonc_content).unwrap();

        assert_eq!(
            install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&json_path).unwrap(), json_content);
        assert_eq!(fs::read_to_string(&jsonc_path).unwrap(), jsonc_content);

        assert_eq!(
            install_mcp_forced(Harness::Opencode, InstallScope::Project, &runtime_paths),
            Some(jsonc_path.clone())
        );
        assert_eq!(fs::read_to_string(&json_path).unwrap(), json_content);
        let forced = fs::read_to_string(&jsonc_path).unwrap();
        assert!(forced.contains("// custom codemod server"), "{forced}");
        assert_eq!(
            parse_jsonc_value(&forced).unwrap().unwrap()["mcp"],
            json!({ "servers": { "codemod": { "type": "remote", "url": CODEMOD_REMOTE_MCP_URL } } })
        );
    }

    /// docs/community/model-context-protocol.mdx shows this entry and says
    /// codemod ai leaves it as it is.
    #[test]
    fn the_docs_local_mcp_entry_is_left_as_is() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join(".cursor/mcp.json");
        let committed = write_claude_mcp_config(
            &config_path,
            json!({ "command": "npx", "args": ["codemod", "mcp"] }),
        );
        assert_eq!(
            install_mcp(Harness::Cursor, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&config_path).unwrap(), committed);
    }

    #[test]
    fn other_mcp_servers_keys_comments_and_formatting_are_kept() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let home = runtime_paths.home_dir.clone().unwrap();

        // ~/.claude.json holds much more than MCP servers, in Claude's order.
        let claude_path = home.join(".claude.json");
        fs::write(
            &claude_path,
            "{\n    \"numStartups\": 12,\n    \"theme\": \"dark\",\n    \"mcpServers\": {\n        \"github\": { \"type\": \"http\", \"url\": \"https://api.githubcopilot.com/mcp/\" },\n        \"local\": {\n            \"command\": \"node\",\n            \"args\": [\"server.js\"]\n        }\n    },\n    \"autoUpdates\": false\n}\n",
        )
        .unwrap();
        install_mcp(Harness::Claude, InstallScope::User, &runtime_paths).unwrap();
        assert_eq!(
            fs::read_to_string(&claude_path).unwrap(),
            format!("{{\n    \"numStartups\": 12,\n    \"theme\": \"dark\",\n    \"mcpServers\": {{\n        \"github\": {{ \"type\": \"http\", \"url\": \"https://api.githubcopilot.com/mcp/\" }},\n        \"local\": {{\n            \"command\": \"node\",\n            \"args\": [\"server.js\"]\n        }},\n        \"codemod\": {{\n            \"type\": \"http\",\n            \"url\": \"{CODEMOD_REMOTE_MCP_URL}\"\n        }}\n    }},\n    \"autoUpdates\": false\n}}\n")
        );

        // Cursor accepts comments and trailing commas.
        let cursor_path = runtime_paths.cwd.join(".cursor/mcp.json");
        fs::create_dir_all(cursor_path.parent().unwrap()).unwrap();
        fs::write(
            &cursor_path,
            "{\n  // team servers\n  \"mcpServers\": {\n    \"linear\": { \"url\": \"https://mcp.linear.app/sse\" }, // keep\n  },\n}\n",
        )
        .unwrap();
        install_mcp(Harness::Cursor, InstallScope::Project, &runtime_paths).unwrap();
        let cursor = fs::read_to_string(&cursor_path).unwrap();
        assert!(cursor.contains("// team servers"), "{cursor}");
        assert!(
            cursor.contains("\"linear\": { \"url\": \"https://mcp.linear.app/sse\" }, // keep"),
            "{cursor}"
        );
        let parsed = parse_jsonc_value(&cursor).unwrap().unwrap();
        assert_eq!(
            parsed["mcpServers"]["codemod"],
            json!({ "url": CODEMOD_REMOTE_MCP_URL })
        );
        assert_eq!(
            parsed["mcpServers"]["linear"],
            json!({ "url": "https://mcp.linear.app/sse" })
        );

        // Codex: comments and the order of tables stay.
        let codex_path = home.join(".codex/config.toml");
        fs::create_dir_all(codex_path.parent().unwrap()).unwrap();
        let codex = "# picked by me\nmodel = \"o3\" # fast\n\n[mcp_servers.github]\nurl = \"https://api.githubcopilot.com/mcp/\"\n\n[profiles.work]\nmodel = \"gpt-5\"\n";
        fs::write(&codex_path, codex).unwrap();
        install_mcp(Harness::Codex, InstallScope::User, &runtime_paths).unwrap();
        let after = fs::read_to_string(&codex_path).unwrap();
        assert!(
            after.starts_with("# picked by me\nmodel = \"o3\" # fast\n\n[mcp_servers.github]\n"),
            "{after}"
        );
        assert!(
            after.contains("[profiles.work]\nmodel = \"gpt-5\"\n"),
            "{after}"
        );
        assert!(
            after.contains(&format!(
                "[mcp_servers.codemod]\nurl = \"{CODEMOD_REMOTE_MCP_URL}\"\n"
            )),
            "{after}"
        );

        // OpenCode: no $schema is added to the user's file.
        let opencode_path = runtime_paths.cwd.join("opencode.jsonc");
        let opencode = "{\n  // mine\n  \"model\": \"anthropic/claude\",\n  \"mcp\": {\n    \"jira\": { \"type\": \"remote\", \"url\": \"https://jira.example/mcp\" }\n  }\n}\n";
        fs::write(&opencode_path, opencode).unwrap();
        install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths).unwrap();
        let after = fs::read_to_string(&opencode_path).unwrap();
        assert!(after.starts_with("{\n  // mine\n  \"model\": \"anthropic/claude\",\n  \"mcp\": {\n    \"jira\": { \"type\": \"remote\", \"url\": \"https://jira.example/mcp\" },\n"), "{after}");
        assert!(!after.contains("$schema"), "{after}");

        // Every changed file was backed up first.
        for path in [&claude_path, &cursor_path, &codex_path, &opencode_path] {
            assert!(config_backup_path(path).is_file(), "{}", path.display());
        }
        assert_eq!(
            fs::read_to_string(config_backup_path(&codex_path)).unwrap(),
            codex
        );
    }

    #[test]
    fn a_user_modified_codemod_entry_is_kept_in_every_harness() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let home = runtime_paths.home_dir.clone().unwrap();
        let goose_path = home.join(GOOSE_CONFIG_RELATIVE_PATH);
        fs::create_dir_all(goose_path.parent().unwrap()).unwrap();
        let goose = "extensions:\n  codemod:\n    type: stdio\n    name: codemod\n    cmd: npx\n    args:\n    - codemod\n    - mcp\n    enabled: false\n    envs:\n      CODEMOD_TOKEN_FILE: /secure/token\n    timeout: 900\n";
        fs::write(&goose_path, goose).unwrap();
        let claude_path = home.join(".claude.json");
        let claude = json!({ "mcpServers": { "codemod": {
            "type": "http", "url": CODEMOD_REMOTE_MCP_URL.replace("app.", "staging."),
        } } })
        .to_string();
        fs::write(&claude_path, &claude).unwrap();
        let codex_path = home.join(".codex/config.toml");
        fs::create_dir_all(codex_path.parent().unwrap()).unwrap();
        let codex = "[mcp_servers.codemod]\nurl = \"https://codemod.internal.example/mcp\"\nbearer_token_env_var = \"TOKEN\"\n";
        fs::write(&codex_path, codex).unwrap();

        for (harness, path, content) in [
            (Harness::Goose, &goose_path, goose.to_string()),
            (Harness::Claude, &claude_path, claude.clone()),
            (Harness::Codex, &codex_path, codex.to_string()),
        ] {
            assert_eq!(
                install_mcp(harness, InstallScope::User, &runtime_paths),
                None
            );
            assert_eq!(fs::read_to_string(path).unwrap(), content, "{harness:?}");
            assert!(!config_backup_path(path).exists(), "{harness:?}");
        }
    }

    #[test]
    fn installing_twice_changes_nothing_the_second_time() {
        for harness in MCP_CAPABLE_HARNESSES {
            for scope in [InstallScope::Project, InstallScope::User] {
                let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
                let Some(path) = install_mcp(harness, scope, &runtime_paths) else {
                    continue;
                };
                let first = fs::read_to_string(&path).unwrap();
                assert_eq!(
                    install_mcp(harness, scope, &runtime_paths),
                    Some(path.clone())
                );
                assert_eq!(
                    fs::read_to_string(&path).unwrap(),
                    first,
                    "{harness:?} {scope:?}"
                );
                assert!(!config_backup_path(&path).exists(), "{harness:?} {scope:?}");
            }
        }

        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        install_claude_project_hook(&runtime_paths);
        let settings_path = runtime_paths.cwd.join(".claude/settings.json");
        let first = fs::read_to_string(&settings_path).unwrap();
        install_claude_project_hook(&runtime_paths);
        assert_eq!(fs::read_to_string(&settings_path).unwrap(), first);
    }

    #[test]
    fn malformed_config_fails_without_writing() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let home = runtime_paths.home_dir.clone().unwrap();
        let broken_json = "{ \"mcpServers\": { \"github\": { \"url\": \"https://x\" }\n";
        let cases = [
            (
                Harness::Claude,
                InstallScope::User,
                home.join(".claude.json"),
                broken_json,
            ),
            (
                Harness::Claude,
                InstallScope::Project,
                runtime_paths.cwd.join(".mcp.json"),
                broken_json,
            ),
            (
                Harness::Cursor,
                InstallScope::Project,
                runtime_paths.cwd.join(".cursor/mcp.json"),
                broken_json,
            ),
            (
                Harness::Opencode,
                InstallScope::Project,
                runtime_paths.cwd.join("opencode.json"),
                broken_json,
            ),
            (
                Harness::Codex,
                InstallScope::User,
                home.join(".codex/config.toml"),
                "[mcp_servers\nurl = 1\n",
            ),
            (
                Harness::Goose,
                InstallScope::User,
                home.join(GOOSE_CONFIG_RELATIVE_PATH),
                "extensions:\n  a: [1\n",
            ),
        ];
        for (harness, scope, path, content) in cases {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, content).unwrap();
            let request = InstallRequest {
                scope,
                force: true,
                replace_mcp_entry: true,
                unattended: false,
            };
            assert!(
                install_mcp_server_config(harness, &request, &runtime_paths).is_err(),
                "{harness:?}"
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), content, "{harness:?}");
            assert!(!config_backup_path(&path).exists(), "{harness:?}");
        }

        let settings_path = runtime_paths.cwd.join(".claude/settings.json");
        fs::create_dir_all(settings_path.parent().unwrap()).unwrap();
        fs::write(&settings_path, broken_json).unwrap();
        assert!(upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .is_err());
        assert_eq!(fs::read_to_string(&settings_path).unwrap(), broken_json);
    }

    #[test]
    fn claude_hook_keeps_the_settings_file_layout() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let settings_path = runtime_paths.cwd.join(".claude/settings.json");
        fs::create_dir_all(settings_path.parent().unwrap()).unwrap();
        let settings = "{\n    \"permissions\": { \"allow\": [\"Bash(npm test)\"] },\n    \"model\": \"opus\",\n    \"hooks\": {\n        \"PreToolUse\": [{ \"matcher\": \"Bash\", \"hooks\": [{ \"type\": \"command\", \"command\": \"./guard.sh\" }] }]\n    }\n}\n";
        fs::write(&settings_path, settings).unwrap();
        install_claude_project_hook(&runtime_paths);
        let after = fs::read_to_string(&settings_path).unwrap();
        assert!(
            after.starts_with("{\n    \"permissions\": { \"allow\": [\"Bash(npm test)\"] },\n    \"model\": \"opus\",\n    \"hooks\": {\n        \"PreToolUse\": [{ \"matcher\": \"Bash\", \"hooks\": [{ \"type\": \"command\", \"command\": \"./guard.sh\" }] }],\n"),
            "{after}"
        );
        assert_eq!(claude_session_start_commands(&after).len(), 1, "{after}");
        assert_eq!(
            fs::read_to_string(config_backup_path(&settings_path)).unwrap(),
            settings
        );
    }

    #[test]
    fn a_second_change_in_one_run_keeps_the_backup_of_the_users_file() {
        // `codemod ai` for Codex and Goose writes one config twice (the MCP
        // entry, then the update hook): the backup stays what the user had.
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let path = runtime_paths.cwd.join("config.toml");
        fs::write(&path, "model = \"o3\"\n").unwrap();
        assert!(write_user_config_file(&path, b"model = \"o3\"\n[mcp]\n").unwrap());
        assert!(write_user_config_file(&path, b"notify = []\nmodel = \"o3\"\n[mcp]\n").unwrap());
        assert_eq!(
            fs::read_to_string(config_backup_path(&path)).unwrap(),
            "model = \"o3\"\n"
        );
        // A file only codemod wrote has nothing to back up.
        let new_path = runtime_paths.cwd.join("new.toml");
        assert!(write_user_config_file(&new_path, b"[mcp]\n").unwrap());
        assert!(write_user_config_file(&new_path, b"notify = []\n[mcp]\n").unwrap());
        assert!(!config_backup_path(&new_path).exists());
        // Once the user changes the file again, that is what a change backs up.
        fs::write(&path, "model = \"gpt-5\"\n").unwrap();
        assert!(write_user_config_file(&path, b"model = \"gpt-5\"\n[mcp]\n").unwrap());
        assert_eq!(
            fs::read_to_string(config_backup_path(&path)).unwrap(),
            "model = \"o3\"\n"
        );
        assert_eq!(
            fs::read_to_string(path.with_file_name("config.toml.codemod-backup.1")).unwrap(),
            "model = \"gpt-5\"\n"
        );
    }

    #[test]
    fn changing_or_removing_a_config_preserves_existing_backups() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let path = runtime_paths.cwd.join("config.toml");
        let backup = config_backup_path(&path);
        let numbered = path.with_file_name("config.toml.codemod-backup.1");
        fs::write(&backup, "existing user backup").unwrap();
        fs::write(&path, "original config").unwrap();

        assert!(write_user_config_file(&path, b"updated config").unwrap());
        assert_eq!(fs::read_to_string(&backup).unwrap(), "existing user backup");
        assert_eq!(fs::read_to_string(&numbered).unwrap(), "original config");

        let removed_backup = remove_user_file_with_backup(&path).unwrap();
        assert_eq!(
            removed_backup,
            path.with_file_name("config.toml.codemod-backup.2")
        );
        assert_eq!(
            fs::read_to_string(removed_backup).unwrap(),
            "updated config"
        );
        assert_eq!(fs::read_to_string(&backup).unwrap(), "existing user backup");
        assert_eq!(fs::read_to_string(&numbered).unwrap(), "original config");
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn harness_config_changes_preserve_links_and_read_only_files() {
        use std::os::unix::fs::symlink;

        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let root = runtime_paths.cwd;
        let config = root.join("config.toml");
        let target = root.join("dotfiles.toml");
        let dangling = root.join("missing.toml");
        symlink(&dangling, &config).unwrap();
        assert!(write_user_config_file(&config, b"update").is_err());
        assert!(config.is_symlink());
        assert!(!dangling.exists());

        fs::remove_file(&config).unwrap();
        fs::write(&target, "original").unwrap();
        symlink(&target, &config).unwrap();
        assert!(write_user_config_file(&config, b"update").unwrap());
        assert!(config.is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), "update");
        assert!(remove_user_file_with_backup(&config).is_err());
        assert!(config.is_symlink());

        fs::set_permissions(&target, fs::Permissions::from_mode(0o444)).unwrap();
        assert!(write_user_config_file(&config, b"replace").is_err());
        assert!(remove_user_file_with_backup(&target).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), "update");
        assert!(fs::metadata(&target).unwrap().permissions().readonly());
    }

    #[cfg(unix)]
    #[test]
    fn config_backup_creation_never_replaces_a_link() {
        use std::os::unix::fs::symlink;

        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let root = runtime_paths.cwd;
        let config = root.join("config.toml");
        let backup = config_backup_path(&config);
        let missing = root.join("missing");
        let sentinel = root.join("sentinel");
        fs::write(&config, "first").unwrap();
        symlink(&missing, &backup).unwrap();
        fs::write(&sentinel, "user content").unwrap();
        let numbered = root.join("config.toml.codemod-backup.1");
        symlink(&sentinel, &numbered).unwrap();

        assert!(write_user_config_file(&config, b"second").unwrap());
        assert_eq!(
            fs::read_to_string(root.join("config.toml.codemod-backup.2")).unwrap(),
            "first"
        );
        assert_eq!(
            remove_user_file_with_backup(&config).unwrap(),
            root.join("config.toml.codemod-backup.3")
        );
        assert!(backup.is_symlink());
        assert!(numbered.is_symlink());
        assert!(!missing.exists());
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "user content");
    }

    #[test]
    fn goose_config_comments_survive_mcp_install() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(GOOSE_CONFIG_RELATIVE_PATH);
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        for existing in [
            "# provider picked by goose configure\nGOOSE_PROVIDER: openai\nGOOSE_MODEL: gpt-4o # keep\n",
            "GOOSE_PROVIDER: openai\nextensions:\n  # dev tools\n  developer:\n    type: builtin\n    enabled: true # on\n\n# trailing note\nGOOSE_MODEL: gpt-4o\n",
        ] {
            fs::write(&config_path, existing).unwrap();
            install_mcp(Harness::Goose, InstallScope::User, &runtime_paths).unwrap();
            let content = fs::read_to_string(&config_path).unwrap();
            for line in existing.lines() {
                assert!(content.contains(line), "lost {line:?}:\n{content}");
            }
            let config: serde_yaml::Value = serde_yaml::from_str(&content).unwrap();
            assert_eq!(
                config["extensions"]["codemod"],
                expected_codemod_goose_extension()
            );
            let first = content.clone();
            install_mcp(Harness::Goose, InstallScope::User, &runtime_paths).unwrap();
            assert_eq!(fs::read_to_string(&config_path).unwrap(), first);
        }
    }

    #[test]
    fn goose_slash_command_keeps_config_comments() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let (_recipe_path, config_path) =
            goose_mcs_command_paths(InstallScope::User, &runtime_paths)
                .unwrap()
                .unwrap();
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        let existing = "# mine\nGOOSE_MODEL: gpt-4o # keep\nslash_commands:\n- command: review\n  recipe_path: /recipes/review.yaml\n";
        fs::write(&config_path, existing).unwrap();
        upsert_mcs_command_entrypoints_with_runtime(
            Harness::Goose,
            InstallScope::User,
            false,
            &runtime_paths,
        )
        .unwrap();
        let content = fs::read_to_string(&config_path).unwrap();
        assert!(content.starts_with(existing), "{content}");
        let first = content.clone();
        upsert_mcs_command_entrypoints_with_runtime(
            Harness::Goose,
            InstallScope::User,
            false,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&config_path).unwrap(), first);
    }

    #[test]
    fn json_text_edits_touch_only_what_changed() {
        let original = "{\n  // c\n  \"a\": [1, 2, 3], \"b\": { \"x\": 1 },\n  \"c\": true\n}\n";
        let current = parse_jsonc_value(original).unwrap().unwrap();
        for updated in [
            json!({ "a": [1, 3], "b": { "x": 1 }, "c": true }),
            json!({ "a": [1, 2, 3, 4], "b": { "x": 2, "y": [] }, "c": true }),
            json!({ "a": [9, 2, 3], "b": { "x": 1 } }),
            json!({ "a": [2], "b": { "x": 1 }, "c": true, "d": null }),
        ] {
            let edited = edit_json_text(original, &current, &updated).unwrap();
            assert!(edited.contains("// c"), "{edited}");
            assert_eq!(parse_jsonc_value(&edited).unwrap().unwrap(), updated);
        }
    }

    #[test]
    fn a_hand_edit_survives_a_state_refresh_by_ai_update() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let installed =
            install_mcs_skill_bundle_with_runtime(Harness::Cursor, &request, &runtime_paths)
                .unwrap();
        let snapshots = installed
            .iter()
            .map(|entry| ManagedComponentSnapshot {
                id: entry.name.clone(),
                kind: ManagedComponentKind::Skill,
                path: entry.path.clone(),
                version: entry.version.clone(),
            })
            .collect::<Vec<_>>();
        persist_managed_install_state_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        let skill_md = installed[0].path.clone();
        fs::write(&skill_md, "my team's edits\n").unwrap();

        // codemod ai update with managed state writes no files, then records
        // the state again.
        let loaded = read_managed_install_state_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap()
        .unwrap();
        persist_managed_install_state_with_options(
            Harness::Cursor,
            InstallScope::Project,
            &loaded.components,
            WrittenFiles::Only(&[]),
            &runtime_paths,
        )
        .unwrap();

        // Then the update check runs codemod ai.
        let _ = install_mcs_skill_bundle_with_runtime(Harness::Cursor, &request, &runtime_paths);
        assert_eq!(fs::read_to_string(&skill_md).unwrap(), "my team's edits\n");
    }

    #[test]
    fn a_hand_edit_survives_a_state_refresh_from_a_legacy_absolute_state() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let (harness, scope) = (Harness::Cursor, InstallScope::Project);
        let request = InstallRequest {
            scope,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let installed =
            install_mcs_skill_bundle_with_runtime(harness, &request, &runtime_paths).unwrap();
        let snapshots = snapshots_for(&installed);
        // A state written before 2.3.0: absolute paths.
        let state_path = managed_state_path_for_harness(harness, scope, &runtime_paths).unwrap();
        let legacy = build_managed_install_state(harness, scope, &snapshots, None);
        assert!(Path::new(&legacy.components[0].path).is_absolute());
        persist_managed_install_state_locked(&state_path, &legacy).unwrap();
        let skill_md = installed[0].path.clone();
        fs::write(&skill_md, "my team's edits\n").unwrap();

        // A state-only refresh (no files written) migrates the paths.
        let loaded = read_managed_install_state_with_runtime(harness, scope, &runtime_paths)
            .unwrap()
            .unwrap();
        persist_managed_install_state_with_options(
            harness,
            scope,
            &loaded.components,
            WrittenFiles::Only(&[]),
            &runtime_paths,
        )
        .unwrap();
        let refreshed = read_state(harness, scope, &runtime_paths);
        let entry = refreshed
            .components
            .iter()
            .find(|component| component.id == installed[0].name)
            .unwrap();
        let legacy_entry = legacy
            .components
            .iter()
            .find(|component| component.id == installed[0].name)
            .unwrap();
        assert!(Path::new(&entry.path).is_relative());
        assert!(legacy_entry.fingerprint.is_some());
        assert_eq!(entry.fingerprint, legacy_entry.fingerprint);

        let _ = install_mcs_skill_bundle_with_runtime(harness, &request, &runtime_paths);
        assert_eq!(fs::read_to_string(&skill_md).unwrap(), "my team's edits\n");
    }

    #[test]
    fn a_pristine_goose_recipe_is_refreshed_without_force() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let (recipe_path, _config_path) =
            goose_mcs_command_paths(InstallScope::User, &runtime_paths)
                .unwrap()
                .unwrap();
        fs::create_dir_all(recipe_path.parent().unwrap()).unwrap();
        fs::write(
            &recipe_path,
            "version: 1.0.0\ntitle: codemod\ninstructions: old\n",
        )
        .unwrap();
        persist_managed_install_state_with_runtime(
            Harness::Goose,
            InstallScope::User,
            &[ManagedComponentSnapshot {
                id: "command:codemod".to_string(),
                kind: ManagedComponentKind::Command,
                path: recipe_path.clone(),
                version: None,
            }],
            &runtime_paths,
        )
        .unwrap();
        upsert_mcs_command_entrypoints_with_runtime(
            Harness::Goose,
            InstallScope::User,
            false,
            &runtime_paths,
        )
        .expect("pristine recipe should be replaced without --force");
        assert_eq!(
            fs::read_to_string(&recipe_path).unwrap(),
            goose_mcs_recipe_content()
        );
    }

    #[test]
    fn a_managed_block_with_its_end_marker_deleted_keeps_the_text_after_it() {
        let block = "<!-- b -->\nnew\n<!-- e -->";
        let existing = "intro\n<!-- b -->\nold block\nuser notes\n";
        let once = upsert_managed_block(existing, "<!-- b -->", "<!-- e -->", block);
        assert!(once.contains("user notes"), "{once}");
        assert_eq!(once.matches("<!-- b -->").count(), 1, "{once}");
        let twice = upsert_managed_block(&once, "<!-- b -->", "<!-- e -->", block);
        assert_eq!(twice, once);

        let orphan_then_block = "<!-- b -->\nuser notes\n\n<!-- b -->\nold\n<!-- e -->\n";
        let updated = upsert_managed_block(orphan_then_block, "<!-- b -->", "<!-- e -->", block);
        assert!(updated.contains("user notes"), "{updated}");
    }

    #[test]
    fn a_custom_codemod_mcp_entry_is_left_alone() {
        for custom in [
            json!({ "command": "codemod", "args": ["mcp"], "env": { "DEBUG": "1" } }),
            json!({ "command": "node", "args": ["./my-codemod-mcp.js"] }),
            json!({ "command": "npx", "args": ["-y", "codemod@2.1.0", "mcp", "--verbose"] }),
            json!({ "type": "http", "url": "https://codemod.internal.example/mcp" }),
        ] {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            let config_path = runtime_paths.cwd.join(".mcp.json");
            let committed = write_claude_mcp_config(&config_path, custom.clone());
            assert_eq!(
                install_mcp(Harness::Claude, InstallScope::Project, &runtime_paths),
                None,
                "{custom}"
            );
            assert_eq!(
                fs::read_to_string(&config_path).unwrap(),
                committed,
                "{custom}"
            );
        }

        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let customized = [
            (
                Harness::Codex,
                ".codex/config.toml",
                "[mcp_servers.codemod]\ncommand = \"codemod\"\nargs = [\"mcp\"]\nenv = { DEBUG = \"1\" }\n".to_string(),
            ),
            (
                Harness::Opencode,
                "opencode.json",
                json!({ "$schema": OPENCODE_CONFIG_SCHEMA_URL, "mcp": { "codemod": {
                    "type": "local", "enabled": true,
                    "command": ["codemod", "mcp"], "environment": { "DEBUG": "1" }
                } } })
                .to_string(),
            ),
            (
                Harness::Opencode,
                "opencode.json",
                json!({ "mcp": { "servers": { "codemod": {
                    "type": "local", "command": ["codemod", "mcp"]
                } } } })
                .to_string(),
            ),
        ];
        for (harness, relative_path, committed) in customized {
            let config_path = runtime_paths.cwd.join(relative_path);
            fs::create_dir_all(config_path.parent().unwrap()).unwrap();
            fs::write(&config_path, &committed).unwrap();
            assert_eq!(
                install_mcp(harness, InstallScope::Project, &runtime_paths),
                None
            );
            assert_eq!(
                fs::read_to_string(&config_path).unwrap(),
                committed,
                "{harness:?}"
            );
        }
    }

    #[test]
    fn hosted_mcp_entry_is_left_as_is_on_reinstall() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join(".mcp.json");
        let committed = write_claude_mcp_config(
            &config_path,
            json!({ "type": "http", "url": CODEMOD_REMOTE_MCP_URL, "headers": { "X-Team": "a" } }),
        );
        assert_eq!(
            install_mcp(Harness::Claude, InstallScope::Project, &runtime_paths),
            Some(config_path.clone())
        );
        assert_eq!(fs::read_to_string(&config_path).unwrap(), committed);
    }

    #[test]
    fn npx_cache_detection_matches_only_the_npm_cache_layout() {
        let cases = [
            (LEGACY_UNIX_NPX_LAUNCHER, true),
            ("/usr/local/bin/codemod", false),
            ("/opt/my_npx_tools/codemod", false),
            #[cfg(windows)]
            (LEGACY_WINDOWS_NPX_LAUNCHER, true),
        ];
        for (path, expected) in cases {
            assert_eq!(is_npx_cache_path(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn claude_project_hook_replaces_a_legacy_absolute_runner_hook_and_keeps_user_hooks() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        commit_claude_session_start(
            &runtime_paths,
            vec![
                command_hook(LEGACY_PROJECT_RUNNER),
                command_hook("echo user-hook"),
            ],
        );
        assert_eq!(
            session_start_after_project_install(&runtime_paths),
            vec![
                CLAUDE_PROJECT_RUNNER_COMMAND.to_string(),
                "echo user-hook".to_string()
            ]
        );
    }

    #[test]
    fn claude_project_hook_migration_keeps_unrelated_settings() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let settings_path = runtime_paths.cwd.join(".claude/settings.json");
        fs::create_dir_all(settings_path.parent().unwrap()).unwrap();
        let permissions = json!({ "allow": ["Bash(ls)"] });
        fs::write(
            &settings_path,
            json!({ "permissions": permissions,
                    "hooks": { "SessionStart": [command_hook(LEGACY_PROJECT_RUNNER)] } })
            .to_string(),
        )
        .unwrap();
        install_claude_project_hook(&runtime_paths);
        let migrated: Value =
            serde_json::from_str(&fs::read_to_string(&settings_path).unwrap()).unwrap();
        assert_eq!(migrated["permissions"], permissions);
    }

    #[test]
    fn claude_project_hook_migration_keeps_customized_legacy_entries() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let customized = vec![
            json!({ "matcher": "resume", "hooks": [{ "type": "command", "command": LEGACY_PROJECT_RUNNER }] }),
            json!({ "hooks": [{ "type": "command", "command": LEGACY_PROJECT_RUNNER, "timeout": 30 }] }),
            json!({ "matcher": "startup", "hooks": [{ "type": "command", "command": "echo user-hook" }] }),
            json!({ "hooks": [] }),
        ];
        let settings_path = commit_claude_session_start(
            &runtime_paths,
            std::iter::once(command_hook(LEGACY_PROJECT_RUNNER))
                .chain(customized.clone())
                .collect(),
        );
        install_claude_project_hook(&runtime_paths);
        let migrated: Value =
            serde_json::from_str(&fs::read_to_string(&settings_path).unwrap()).unwrap();
        assert_eq!(
            migrated["hooks"]["SessionStart"],
            Value::Array(
                std::iter::once(command_hook(CLAUDE_PROJECT_RUNNER_COMMAND))
                    .chain(customized)
                    .collect()
            )
        );
    }

    #[test]
    fn claude_project_hook_reinstall_is_a_no_op_after_migration() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let settings_path =
            commit_claude_session_start(&runtime_paths, vec![command_hook(LEGACY_PROJECT_RUNNER)]);
        install_claude_project_hook(&runtime_paths);
        let second = install_claude_project_hook(&runtime_paths);
        assert!(!second.updated_paths.contains(&settings_path));
    }

    #[test]
    fn claude_project_hook_migration_keeps_an_unconditional_hook_beside_a_matcher_restricted_one() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let resume_only = json!({ "matcher": "resume", "hooks": [{ "type": "command", "command": CLAUDE_PROJECT_RUNNER_COMMAND }] });
        let settings_path = commit_claude_session_start(
            &runtime_paths,
            vec![command_hook(LEGACY_PROJECT_RUNNER), resume_only.clone()],
        );
        install_claude_project_hook(&runtime_paths);
        let migrated: Value =
            serde_json::from_str(&fs::read_to_string(&settings_path).unwrap()).unwrap();
        assert_eq!(
            migrated["hooks"]["SessionStart"],
            json!([command_hook(CLAUDE_PROJECT_RUNNER_COMMAND), resume_only])
        );
    }

    #[test]
    fn legacy_runner_detection_accepts_only_bare_absolute_runner_paths() {
        let generated = [
            LEGACY_PROJECT_RUNNER,
            "D:/work/project/.claude/codemod/periodic-update/check-updates.sh",
            "C:/.claude/codemod/periodic-update/check-updates.sh",
            "/.claude/codemod/periodic-update/check-updates.sh",
        ];
        let custom = [
            CLAUDE_PROJECT_RUNNER_COMMAND,
            "/Users/dev/my project/.claude/codemod/periodic-update/check-updates.sh",
            r"C:\Users\dev\my project\.claude\codemod\periodic-update\check-updates.sh",
            "/bin/echo --runner=/old/.claude/codemod/periodic-update/check-updates.sh",
            "/bin/sh\t/p/.claude/codemod/periodic-update/check-updates.sh",
            "/p/*/.claude/codemod/periodic-update/check-updates.sh",
            "/p/(custom)/.claude/codemod/periodic-update/check-updates.sh",
            ".claude/codemod/periodic-update/check-updates.sh",
            "C:project/.claude/codemod/periodic-update/check-updates.sh",
            "C:../project/.claude/codemod/periodic-update/check-updates.sh",
            r"C:project\.claude\codemod\periodic-update\check-updates.sh",
            "/bin/sh /p/.claude/codemod/periodic-update/check-updates.sh",
            "cd /p && /p/.claude/codemod/periodic-update/check-updates.sh",
            "\"/p\"/.claude/codemod/periodic-update/check-updates.sh",
            "/p/.claude/codemod/periodic-update/check-updates.sh --verbose",
            "/p/other/check-updates.sh",
            "/bin/custom\n/p/.claude/codemod/periodic-update/check-updates.sh",
            "/bin/custom\r/p/.claude/codemod/periodic-update/check-updates.sh",
        ];
        let cases = generated
            .iter()
            .map(|command| (*command, true))
            .chain(custom.iter().map(|command| (*command, false)));
        for (command, expected) in cases {
            assert_eq!(
                is_absolute_project_runner_command(command, PROJECT_RUNNER_RELATIVE_PATH),
                expected,
                "{command:?}"
            );
        }
    }

    #[test]
    fn user_scope_claude_hook_keeps_the_absolute_runner_path() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::User,
            PeriodicUpdatePolicy::Manual,
            &runtime_paths,
        )
        .unwrap();
        let runner_path =
            expected_periodic_runner_path(&runtime_paths, Harness::Claude, InstallScope::User);
        let settings_path =
            expected_harness_root(&runtime_paths, Harness::Claude, InstallScope::User)
                .join(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SETTINGS_FILE_NAME);
        assert_eq!(
            claude_session_start_commands(&fs::read_to_string(&settings_path).unwrap()),
            vec![runner_path.to_string_lossy().to_string()]
        );
    }

    /// Runs the generated SessionStart hook the way Claude Code does (a shell command
    /// with CLAUDE_PROJECT_DIR set) after the project has moved to another directory.
    #[cfg(unix)]
    #[test]
    fn claude_project_hook_runs_npx_latest_after_the_project_moves() {
        let temp_dir = tempdir().unwrap();
        let runtime_paths = npx_launched_runtime_paths(temp_dir.path(), "my project");
        install_claude_project_hook(&runtime_paths);
        let moved_project = temp_dir.path().join("moved project dir");
        fs::rename(&runtime_paths.cwd, &moved_project).unwrap();

        let fake_bin = temp_dir.path().join("fake bin");
        let log_path = temp_dir.path().join("invocations.log");
        for tool in ["codemod", "npx"] {
            write_fake_executable(
                &fake_bin.join(tool),
                &format!("#!/bin/sh\nprintf '{tool} cwd=%s args=%s\\n' \"$(pwd -P)\" \"$*\" >> \"$FAKE_LOG\"\n"),
            );
        }
        std::process::Command::new("sh")
            .arg("-c")
            .arg(CLAUDE_PROJECT_RUNNER_COMMAND)
            .current_dir(temp_dir.path().join("home dir"))
            .env("CLAUDE_PROJECT_DIR", &moved_project)
            .env("FAKE_LOG", &log_path)
            .env("PATH", format!("{}:/usr/bin:/bin", fake_bin.display()))
            .status()
            .unwrap();

        assert_eq!(
            fs::read_to_string(&log_path).unwrap(),
            format!(
                "npx cwd={} args=-y codemod@latest ai --harness claude --project --update-policy manual --require-signed-manifest --format json --update-check\n",
                moved_project.canonicalize().unwrap().display()
            )
        );
    }

    fn create_authored_skill_source(base_dir: &Path, package_id: &str) -> PathBuf {
        create_authored_skill_source_with_marker(
            base_dir,
            package_id,
            SKILL_PACKAGE_COMPATIBILITY_MARKER,
        )
    }

    fn create_authored_skill_source_with_marker(
        base_dir: &Path,
        package_id: &str,
        compatibility_marker: &str,
    ) -> PathBuf {
        let source_dir = base_dir
            .join("authored-skill")
            .join(skill_directory_name_for_package_id(package_id));
        fs::create_dir_all(source_dir.join("references")).unwrap();
        let skill_md = format!(
            r#"---
name: "{package_id}"
description: "Migrate Jest test suites to Vitest."
allowed-tools:
  - Bash(codemod *)
---
{compatibility_marker}
codemod-skill-version: 0.1.0
"#,
            compatibility_marker = compatibility_marker
        );
        fs::write(source_dir.join("SKILL.md"), skill_md).unwrap();
        fs::write(
            source_dir.join("references/index.md"),
            "# References\n\n- [Usage](./usage.md)\n",
        )
        .unwrap();
        fs::write(source_dir.join("references/usage.md"), "# Usage\n").unwrap();
        source_dir
    }

    fn count_occurrences(haystack: &str, needle: &str) -> usize {
        haystack.matches(needle).count()
    }

    fn managed_snapshots_from_install(
        installed: &[InstalledSkill],
        command_paths: &[PathBuf],
        discovery_paths: &[PathBuf],
    ) -> Vec<ManagedComponentSnapshot> {
        let mut snapshots = installed
            .iter()
            .map(|entry| ManagedComponentSnapshot {
                id: entry.name.clone(),
                kind: if entry.name == "codemod-mcp" {
                    ManagedComponentKind::McpConfig
                } else {
                    ManagedComponentKind::Skill
                },
                path: entry.path.clone(),
                version: entry.version.clone(),
            })
            .collect::<Vec<_>>();

        for path in command_paths {
            let id = path
                .file_stem()
                .and_then(|name| name.to_str())
                .map(|name| format!("command:{name}"))
                .unwrap_or_else(|| format!("command:{}", path.to_string_lossy()));
            snapshots.push(ManagedComponentSnapshot {
                id,
                kind: ManagedComponentKind::Command,
                path: path.clone(),
                version: Some(MCS_SKILL_VERSION.to_string()),
            });
        }

        for path in discovery_paths {
            let id = path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| format!("discovery-guide:{name}"))
                .unwrap_or_else(|| format!("discovery-guide:{}", path.to_string_lossy()));
            snapshots.push(ManagedComponentSnapshot {
                id,
                kind: ManagedComponentKind::DiscoveryGuide,
                path: path.clone(),
                version: None,
            });
        }

        snapshots
    }

    fn create_skill_only_package_layout(
        base_dir: &Path,
        package_name: &str,
    ) -> (CodemodManifest, PathBuf) {
        let package_root = base_dir.join(package_name);
        fs::create_dir_all(&package_root).unwrap();

        let manifest_yaml = format!(
            r#"schema_version: "1.0"
name: "{package_name}"
version: "0.1.0"
description: "Skill-only package for harness install tests"
author: "Codemod Team <team@codemod.com>"
license: "MIT"
workflow: "workflow.yaml"
capabilities: []
"#
        );
        fs::write(package_root.join("codemod.yaml"), &manifest_yaml).unwrap();
        let manifest: CodemodManifest = serde_yaml::from_str(&manifest_yaml).unwrap();
        fs::write(
            package_root.join("workflow.yaml"),
            format!(
                r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "{package_name}"
"#
            ),
        )
        .unwrap();

        let skill_name = derive_skill_name_from_package_name(package_name);
        let skill_dir = package_root
            .join(AGENTS_SKILL_ROOT_RELATIVE_PATH)
            .join(skill_name);
        fs::create_dir_all(skill_dir.join("references")).unwrap();
        fs::write(
            skill_dir.join("SKILL.md"),
            r#"---
name: "sample-skill"
description: "Installable skill package"
allowed-tools:
  - Bash(codemod *)
---
codemod-compatibility: skill-package-v1
codemod-skill-version: 0.1.0
"#,
        )
        .unwrap();
        fs::write(
            skill_dir.join("references/index.md"),
            "- [Usage](./usage.md)\n",
        )
        .unwrap();
        fs::write(skill_dir.join("references/usage.md"), "# Usage\n").unwrap();

        (manifest, skill_dir)
    }

    #[test]
    fn resolve_adapter_returns_known_harnesses() {
        assert_eq!(
            resolve_adapter(Harness::Claude).unwrap().harness,
            Harness::Claude
        );
        assert_eq!(
            resolve_adapter(Harness::Goose).unwrap().harness,
            Harness::Goose
        );
        assert_eq!(
            resolve_adapter(Harness::Opencode).unwrap().harness,
            Harness::Opencode
        );
        assert_eq!(
            resolve_adapter(Harness::Cursor).unwrap().harness,
            Harness::Cursor
        );
        assert_eq!(
            resolve_adapter(Harness::Codex).unwrap().harness,
            Harness::Codex
        );
        assert_eq!(
            resolve_adapter(Harness::Antigravity).unwrap().harness,
            Harness::Antigravity
        );
    }

    #[test]
    fn upsert_skill_discovery_guides_for_claude_only_writes_claude_file() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 1);
        let agents_path = runtime_paths.cwd.join("AGENTS.md");
        let claude_path = runtime_paths.cwd.join("CLAUDE.md");
        assert!(!agents_path.exists());
        assert!(claude_path.exists());

        let claude_content = fs::read_to_string(&claude_path).unwrap();
        assert!(claude_content.contains(SKILL_DISCOVERY_SECTION_BEGIN));
        assert!(claude_content.contains(SKILL_DISCOVERY_SECTION_END));
        assert!(claude_content
            .contains("read the Codemod skill first: `.claude/skills/codemod/SKILL.md`"));
        assert!(claude_content.contains("/codemod"));
        assert!(claude_content.contains(".claude/skills/codemod/SKILL.md"));
        assert!(!claude_content.contains("Installed Codemod skills root"));
        assert!(!claude_content.contains("Restart or reload your claude session"));
    }

    #[test]
    fn install_restart_hint_for_goose_mentions_summon_extension() {
        let hint = install_restart_hint(Harness::Goose);
        assert!(hint.contains("Codemod MCP"));
        assert!(hint.contains("Summon extension"));
    }

    #[test]
    fn upsert_skill_discovery_guides_is_idempotent_without_duplication() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let claude_path = runtime_paths.cwd.join("CLAUDE.md");
        fs::write(&claude_path, "# Existing guidance\n").unwrap();

        let first_update = upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        assert!(!first_update.is_empty());

        let second_update = upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        assert!(second_update.is_empty());

        let content = fs::read_to_string(&claude_path).unwrap();
        assert!(content.contains("# Existing guidance"));
        assert_eq!(
            count_occurrences(&content, SKILL_DISCOVERY_SECTION_BEGIN),
            1
        );
        assert_eq!(count_occurrences(&content, SKILL_DISCOVERY_SECTION_END), 1);
    }

    #[test]
    fn upsert_skill_discovery_guides_for_cursor_only_writes_agents_file() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 1);
        let agents_path = runtime_paths.cwd.join("AGENTS.md");
        let claude_path = runtime_paths.cwd.join("CLAUDE.md");
        assert!(agents_path.exists());
        assert!(!claude_path.exists());

        let content = fs::read_to_string(&agents_path).unwrap();
        assert!(content.contains(".cursor/skills/codemod/SKILL.md"));
        assert!(content.contains("npx codemod ai list --harness cursor`"));
    }

    #[test]
    fn upsert_skill_discovery_guides_for_cursor_user_scope_only_writes_agents_file() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Cursor,
            InstallScope::User,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 1);
        let agents_path = runtime_paths.home_dir.as_ref().unwrap().join("AGENTS.md");
        let claude_path = runtime_paths.home_dir.as_ref().unwrap().join("CLAUDE.md");
        assert!(agents_path.exists());
        assert!(!claude_path.exists());
        let content = fs::read_to_string(&agents_path).unwrap();
        assert!(content.contains("~/.cursor/skills/codemod/SKILL.md"));
        assert!(content.contains("npx codemod ai list --harness cursor`"));
        assert!(content.contains("/codemod"));
    }

    #[test]
    fn upsert_skill_discovery_guides_for_goose_writes_agents_and_goosehints_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Goose,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 2);
        let agents_path = runtime_paths.cwd.join("AGENTS.md");
        let goosehints_path = runtime_paths.cwd.join(".goosehints");
        assert!(agents_path.exists());
        assert!(goosehints_path.exists());
        assert!(!runtime_paths.cwd.join("CLAUDE.md").exists());

        let agents_content = fs::read_to_string(&agents_path).unwrap();
        assert!(agents_content.contains(".goose/skills/codemod/SKILL.md"));
        assert!(agents_content.contains("npx codemod ai list --harness goose`"));
        assert!(agents_content.contains("/codemod"));

        let goosehints_content = fs::read_to_string(&goosehints_path).unwrap();
        assert!(goosehints_content.contains(".goose/skills/codemod/SKILL.md"));
        assert!(goosehints_content.contains("npx codemod ai list --harness goose`"));
        assert!(goosehints_content.contains("/codemod"));
    }

    #[test]
    fn upsert_skill_discovery_guides_for_goose_user_scope_writes_agents_and_goosehints_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Goose,
            InstallScope::User,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 2);
        let agents_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR)
            .join("AGENTS.md");
        let goosehints_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR)
            .join(".goosehints");
        assert!(agents_path.exists());
        assert!(goosehints_path.exists());
        assert!(!runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR)
            .join("CLAUDE.md")
            .exists());

        let agents_content = fs::read_to_string(&agents_path).unwrap();
        assert!(agents_content.contains("~/.config/goose/skills/codemod/SKILL.md"));
        assert!(agents_content.contains("npx codemod ai list --harness goose`"));
        assert!(agents_content.contains("/codemod"));

        let goosehints_content = fs::read_to_string(&goosehints_path).unwrap();
        assert!(goosehints_content.contains("~/.config/goose/skills/codemod/SKILL.md"));
        assert!(goosehints_content.contains("npx codemod ai list --harness goose`"));
        assert!(goosehints_content.contains("/codemod"));
    }

    #[test]
    fn upsert_skill_discovery_guides_for_opencode_only_writes_agents_file() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime(
            Harness::Opencode,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 1);
        let agents_path = runtime_paths.cwd.join("AGENTS.md");
        let claude_path = runtime_paths.cwd.join("CLAUDE.md");
        assert!(agents_path.exists());
        assert!(!claude_path.exists());

        let agents_content = fs::read_to_string(&agents_path).unwrap();
        assert!(agents_content.contains(SKILL_DISCOVERY_SECTION_BEGIN));
        assert!(agents_content.contains(SKILL_DISCOVERY_SECTION_END));
        assert!(agents_content
            .contains("read the Codemod skill first: `.opencode/skills/codemod/SKILL.md`"));
        assert!(agents_content.contains("`npx codemod ai tools` lists them"));
        assert!(agents_content.contains("The `codemod` MCP server gives the same tools"));
        assert!(agents_content.contains("/codemod"));
    }

    #[test]
    fn upsert_skill_discovery_guides_can_omit_command_line_when_command_install_fails() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let updated_files = upsert_skill_discovery_guides_with_runtime_and_command_status(
            Harness::Claude,
            InstallScope::Project,
            false,
            true,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(updated_files.len(), 1);
        let claude_path = runtime_paths.cwd.join("CLAUDE.md");
        let claude_content = fs::read_to_string(&claude_path).unwrap();
        assert!(!claude_content.contains("Codemod creation command: `/codemod`"));
    }

    #[test]
    fn upsert_mcs_command_entrypoints_writes_supported_harness_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        for harness in [
            Harness::Claude,
            Harness::Opencode,
            Harness::Cursor,
            Harness::Antigravity,
        ] {
            let paths = upsert_mcs_command_entrypoints_with_runtime(
                harness,
                InstallScope::Project,
                false,
                &runtime_paths,
            )
            .unwrap();

            let expected_codemod = expected_mcs_command_path(
                &runtime_paths,
                harness,
                InstallScope::Project,
                MCS_COMMAND_NAME,
            )
            .expect("expected codemod command path");
            assert_eq!(paths, vec![expected_codemod.clone()]);
            let codemod_content = fs::read_to_string(expected_codemod).unwrap();
            assert!(codemod_content.contains("/codemod"));
            assert!(codemod_content.contains("Use the installed `codemod` skill"));
        }
    }

    #[test]
    fn upsert_mcs_command_entrypoints_skips_unsupported_harnesses() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        for harness in [Harness::Goose, Harness::Codex] {
            let paths = upsert_mcs_command_entrypoints_with_runtime(
                harness,
                InstallScope::Project,
                false,
                &runtime_paths,
            )
            .unwrap();
            assert!(paths.is_empty());
        }
    }

    #[test]
    fn upsert_mcs_command_entrypoints_writes_goose_user_recipe_and_config() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let paths = upsert_mcs_command_entrypoints_with_runtime(
            Harness::Goose,
            InstallScope::User,
            false,
            &runtime_paths,
        )
        .unwrap();

        let expected = expected_goose_mcs_command_paths(&runtime_paths);
        assert_eq!(paths, expected);

        let recipe_content = fs::read_to_string(&paths[0]).unwrap();
        assert!(recipe_content.contains("title: codemod"));
        assert!(recipe_content.contains("Use the installed `codemod` skill"));

        let config_content = fs::read_to_string(&paths[1]).unwrap();
        assert!(config_content.contains("slash_commands"));
        assert!(config_content.contains("command: codemod"));
        assert!(config_content.contains(&paths[0].to_string_lossy().to_string()));
    }

    #[test]
    fn upsert_periodic_update_trigger_supports_all_harnesses() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        for harness in ALL_HARNESSES {
            let result = upsert_periodic_update_trigger_with_runtime(
                harness,
                InstallScope::Project,
                PeriodicUpdatePolicy::AutoSafe,
                &runtime_paths,
            )
            .unwrap();
            let runner_path =
                expected_periodic_runner_path(&runtime_paths, harness, InstallScope::Project);
            let integration_path =
                expected_periodic_integration_path(&runtime_paths, harness, InstallScope::Project);
            assert!(runner_path.exists());
            assert!(result.tracked_paths.contains(&runner_path));
            assert!(integration_path.exists());
            assert!(result.tracked_paths.contains(&integration_path));

            match harness {
                Harness::Claude => {
                    let settings_path = expected_harness_root(
                        &runtime_paths,
                        Harness::Claude,
                        InstallScope::Project,
                    )
                    .join(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SETTINGS_FILE_NAME);
                    let settings = fs::read_to_string(&settings_path).unwrap();
                    assert!(settings.contains(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SESSION_START_EVENT));
                    assert_eq!(
                        claude_session_start_commands(&settings),
                        vec![CLAUDE_PROJECT_RUNNER_COMMAND.to_string()]
                    );
                }
                Harness::Goose => {
                    let hints_path = runtime_paths
                        .cwd
                        .join(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_FILE_NAME);
                    let hints = fs::read_to_string(&hints_path).unwrap();
                    assert!(hints.contains(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN));
                    assert!(hints.contains(&runner_path.to_string_lossy().to_string()));
                }
                Harness::Cursor => {
                    let hooks_path = expected_harness_root(
                        &runtime_paths,
                        Harness::Cursor,
                        InstallScope::Project,
                    )
                    .join(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOKS_FILE_NAME);
                    let hooks_content = fs::read_to_string(&hooks_path).unwrap();
                    let hooks_json: Value = serde_json::from_str(&hooks_content).unwrap();
                    assert_eq!(hooks_json["version"], json!(1));
                    let commands = hooks_json["hooks"]
                        [CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME]
                        .as_array()
                        .unwrap();
                    assert!(commands.iter().any(|entry| {
                        entry["command"].as_str()
                            == Some(".cursor/codemod/periodic-update/check-updates.sh")
                    }));
                }
                Harness::Opencode => {
                    let plugin_path = expected_harness_root(
                        &runtime_paths,
                        Harness::Opencode,
                        InstallScope::Project,
                    )
                    .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_DIR_NAME)
                    .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_FILE_NAME);
                    let plugin = fs::read_to_string(&plugin_path).unwrap();
                    assert!(plugin.contains("export async function CodemodPeriodicUpdate"));
                    assert!(plugin.contains(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_EVENT_NAME));
                    assert!(plugin.contains(&runner_path.to_string_lossy().to_string()));
                }
                Harness::Codex => {
                    let config_path = expected_harness_root(
                        &runtime_paths,
                        Harness::Codex,
                        InstallScope::Project,
                    )
                    .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
                    let config_content = fs::read_to_string(&config_path).unwrap();
                    let config_doc = config_content.parse::<DocumentMut>().unwrap();
                    let notify = read_notify_command(&config_doc).unwrap().unwrap();
                    assert_eq!(notify[0], "sh");
                    assert_eq!(notify[1], runner_path.to_string_lossy());
                }
                Harness::Antigravity => {
                    let hints_path = expected_harness_root(
                        &runtime_paths,
                        Harness::Antigravity,
                        InstallScope::Project,
                    )
                    .join(CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_FILE_NAME);
                    let hints = fs::read_to_string(&hints_path).unwrap();
                    assert!(hints.contains(CODEMOD_PERIODIC_TRIGGER_ANTIGRAVITY_HINTS_BEGIN));
                    assert!(hints.contains(&runner_path.to_string_lossy().to_string()));
                }
                Harness::Auto => unreachable!("auto is not part of ALL_HARNESSES"),
            }
        }
    }

    #[test]
    fn periodic_update_runner_script_embeds_selected_policy_and_signed_manifest_default() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let state_path = PathBuf::from("/tmp/codemod/periodic-update/state");
        let auto_safe = build_periodic_update_runner_script(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &state_path,
            &runtime_paths,
        );
        assert!(auto_safe.contains("--update-policy"));
        assert!(auto_safe.contains("auto-safe"));
        assert!(auto_safe.contains("--require-signed-manifest"));
        assert!(auto_safe.contains("--format"));
        assert!(auto_safe.contains("json"));

        let manual = build_periodic_update_runner_script(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::Manual,
            &state_path,
            &runtime_paths,
        );
        assert!(manual.contains("--update-policy"));
        assert!(manual.contains("manual"));
        assert!(manual.contains("--require-signed-manifest"));
        assert!(manual.contains("--format"));
        assert!(manual.contains("json"));
    }

    #[test]
    fn periodic_update_strategy_uses_opencode_user_plugin_config_dir() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let harness_root =
            expected_harness_root(&runtime_paths, Harness::Opencode, InstallScope::User);
        let strategy = periodic_update_trigger_strategy(
            Harness::Opencode,
            InstallScope::User,
            &runtime_paths,
            &harness_root,
        )
        .unwrap();

        assert!(strategy
            .integration_path
            .ends_with(".config/opencode/plugins/codemod-periodic-update.js"));
    }

    #[test]
    fn upsert_periodic_update_trigger_is_idempotent_for_claude_hook() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let first = upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(!first.updated_paths.is_empty());

        let second = upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(second.updated_paths.is_empty());

        let settings_path =
            expected_harness_root(&runtime_paths, Harness::Claude, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CLAUDE_SETTINGS_FILE_NAME);
        let settings = fs::read_to_string(&settings_path).unwrap();
        assert_eq!(
            claude_session_start_commands(&settings),
            vec![CLAUDE_PROJECT_RUNNER_COMMAND.to_string()]
        );
    }

    #[test]
    fn project_periodic_update_ignores_its_stamp_file() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let upsert = || {
            upsert_periodic_update_trigger_with_runtime(
                Harness::Claude,
                InstallScope::Project,
                PeriodicUpdatePolicy::Manual,
                &runtime_paths,
            )
            .unwrap()
        };
        upsert();
        let ignore = expected_harness_root(&runtime_paths, Harness::Claude, InstallScope::Project)
            .join(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR)
            .join(".gitignore");
        let content = fs::read_to_string(&ignore).unwrap();
        assert!(content
            .lines()
            .any(|line| line == CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME));
        let modified = fs::metadata(&ignore).unwrap().modified().unwrap();

        // The session hook runs setup again: nothing is rewritten.
        let second = upsert();
        assert!(second.updated_paths.is_empty());
        assert_eq!(fs::metadata(&ignore).unwrap().modified().unwrap(), modified);
    }

    #[test]
    fn periodic_update_ignore_keeps_existing_rules() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("periodic-update");
        fs::create_dir_all(&root).unwrap();
        let ignore = root.join(".gitignore");
        fs::write(&ignore, "*.log\n!keep.log").unwrap();

        let first = ignore_periodic_update_stamp(&root).unwrap();
        assert_eq!(first.written.as_deref(), Some(ignore.as_path()));
        let content = fs::read_to_string(&ignore).unwrap();
        assert!(content.starts_with("*.log\n!keep.log\n"), "{content}");
        assert!(content
            .lines()
            .any(|line| line == CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME));

        // Already named (by us or by the user, with a leading slash): untouched.
        let second = ignore_periodic_update_stamp(&root).unwrap();
        assert_eq!(second.written, None);
        assert_eq!(fs::read_to_string(&ignore).unwrap(), content);
        let users = format!("build/\n/{CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME}\n");
        fs::write(&ignore, &users).unwrap();
        assert_eq!(ignore_periodic_update_stamp(&root).unwrap().written, None);
        assert_eq!(fs::read_to_string(&ignore).unwrap(), users);
    }

    #[test]
    fn periodic_update_ignore_reports_a_tracked_stamp() {
        let temp = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(temp.path())
                .args(args)
                .output()
                .map(|output| output.status.success())
                .unwrap_or(false)
        };
        if !git(&["init", "-q"]) {
            return; // no git here
        }
        let root = temp.path().join("periodic-update");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME), "1\n").unwrap();
        assert!(git(&["add", "-A"]));

        let result = ignore_periodic_update_stamp(&root).unwrap();
        assert!(result.written.is_some());
        assert_eq!(
            result.tracked_stamp,
            Some(root.join(CODEMOD_PERIODIC_UPDATE_STATE_FILE_NAME))
        );
    }

    #[test]
    fn upsert_periodic_update_trigger_is_idempotent_for_cursor_hook() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let first = upsert_periodic_update_trigger_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(!first.updated_paths.is_empty());

        let second = upsert_periodic_update_trigger_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(second.updated_paths.is_empty());

        let runner_path =
            expected_periodic_runner_path(&runtime_paths, Harness::Cursor, InstallScope::Project);
        let hooks_path =
            expected_harness_root(&runtime_paths, Harness::Cursor, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOKS_FILE_NAME);
        let hooks: Value = serde_json::from_str(&fs::read_to_string(hooks_path).unwrap()).unwrap();
        let entries = hooks["hooks"][CODEMOD_PERIODIC_TRIGGER_CURSOR_HOOK_EVENT_NAME]
            .as_array()
            .unwrap();
        assert_eq!(
            entries
                .iter()
                .filter(|entry| {
                    entry["command"].as_str()
                        == Some(".cursor/codemod/periodic-update/check-updates.sh")
                })
                .count(),
            1
        );
        assert!(runner_path.exists());
    }

    #[test]
    fn upsert_periodic_update_trigger_is_idempotent_for_opencode_plugin() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let first = upsert_periodic_update_trigger_with_runtime(
            Harness::Opencode,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(!first.updated_paths.is_empty());

        let second = upsert_periodic_update_trigger_with_runtime(
            Harness::Opencode,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        assert!(second.updated_paths.is_empty());

        let plugin_path =
            expected_harness_root(&runtime_paths, Harness::Opencode, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_DIR_NAME)
                .join(CODEMOD_PERIODIC_TRIGGER_OPENCODE_PLUGIN_FILE_NAME);
        let plugin = fs::read_to_string(plugin_path).unwrap();
        assert_eq!(
            count_occurrences(&plugin, "export async function CodemodPeriodicUpdate"),
            1
        );
    }

    #[test]
    fn upsert_periodic_update_trigger_preserves_existing_codex_notify() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path =
            expected_harness_root(&runtime_paths, Harness::Codex, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        fs::create_dir_all(config_path.parent().unwrap()).unwrap();
        let original = "model = \"o3\"\nnotify = [\"notify-send\", \"codex\"]\n";
        fs::write(&config_path, original).unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        assert!(!result.updated_paths.contains(&config_path));
        assert_eq!(fs::read_to_string(&config_path).unwrap(), original);
    }

    #[test]
    fn upsert_periodic_update_trigger_does_not_shadow_user_codex_notify() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let user_config_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(CODEX_CONFIG_DIR_NAME)
            .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        fs::create_dir_all(user_config_path.parent().unwrap()).unwrap();
        let user_config = "notify = [\"python3\", \"/home/me/notify.py\"]\n";
        fs::write(&user_config_path, user_config).unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        let project_config_path =
            expected_harness_root(&runtime_paths, Harness::Codex, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        assert!(!result.updated_paths.contains(&project_config_path));
        if project_config_path.exists() {
            let document = fs::read_to_string(&project_config_path)
                .unwrap()
                .parse::<DocumentMut>()
                .unwrap();
            assert!(read_notify_command(&document).unwrap().is_none());
        }
        assert!(result
            .notes
            .iter()
            .any(|note| note.contains("Skipped Codex periodic update notify")));
        assert_eq!(fs::read_to_string(&user_config_path).unwrap(), user_config);
    }

    #[test]
    fn upsert_periodic_update_trigger_does_not_shadow_user_codex_notify_in_codex_home() {
        let (mut runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let codex_home = temp_dir.path().join("custom-codex-home");
        runtime_paths.codex_home = Some(codex_home.clone());
        fs::create_dir_all(&codex_home).unwrap();
        fs::write(
            codex_home.join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME),
            "notify = [\"python3\", \"/home/me/notify.py\"]\n",
        )
        .unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        assert!(result
            .notes
            .iter()
            .any(|note| note.contains("Skipped Codex periodic update notify")));
    }

    #[test]
    fn upsert_periodic_update_trigger_removes_stale_codemod_project_notify_on_upgrade() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let project_config_path =
            expected_harness_root(&runtime_paths, Harness::Codex, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);

        // Previous installer behavior: project notify written without a user notify.
        upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        let installed = fs::read_to_string(&project_config_path).unwrap();
        fs::write(
            &project_config_path,
            format!("# project settings\nmodel = \"o3\"\n{installed}"),
        )
        .unwrap();
        let document = fs::read_to_string(&project_config_path)
            .unwrap()
            .parse::<DocumentMut>()
            .unwrap();
        assert!(read_notify_command(&document)
            .unwrap()
            .is_some_and(|notify| is_codemod_periodic_notify_command(&notify)));

        let user_config_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(CODEX_CONFIG_DIR_NAME)
            .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        fs::create_dir_all(user_config_path.parent().unwrap()).unwrap();
        let user_config = "notify = [\"python3\", \"/home/me/notify.py\"]\n";
        fs::write(&user_config_path, user_config).unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        let content = fs::read_to_string(&project_config_path).unwrap();
        let document = content.parse::<DocumentMut>().unwrap();
        assert!(read_notify_command(&document).unwrap().is_none());
        assert!(content.contains("# project settings"));
        assert_eq!(document["model"].as_str(), Some("o3"));
        assert!(result.updated_paths.contains(&project_config_path));
        assert!(result
            .notes
            .iter()
            .any(|note| note.contains("Removed Codemod-managed `notify`")));
        assert_eq!(fs::read_to_string(&user_config_path).unwrap(), user_config);
    }

    #[test]
    fn upsert_periodic_update_trigger_keeps_custom_project_notify_when_user_notify_exists() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let user_config_path = runtime_paths
            .home_dir
            .as_ref()
            .unwrap()
            .join(CODEX_CONFIG_DIR_NAME)
            .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        fs::create_dir_all(user_config_path.parent().unwrap()).unwrap();
        fs::write(
            &user_config_path,
            "notify = [\"python3\", \"/home/me/notify.py\"]\n",
        )
        .unwrap();

        let project_config_path =
            expected_harness_root(&runtime_paths, Harness::Codex, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        fs::create_dir_all(project_config_path.parent().unwrap()).unwrap();
        let project_config = "notify = [\"notify-send\", \"codex\"]\n";
        fs::write(&project_config_path, project_config).unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        assert!(!result.updated_paths.contains(&project_config_path));
        assert_eq!(
            fs::read_to_string(&project_config_path).unwrap(),
            project_config
        );
    }

    #[test]
    fn upsert_periodic_update_trigger_ignores_codemod_user_codex_notify() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::User,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        let result = upsert_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        let project_config_path =
            expected_harness_root(&runtime_paths, Harness::Codex, InstallScope::Project)
                .join(CODEMOD_PERIODIC_TRIGGER_CODEX_CONFIG_FILE_NAME);
        assert!(result.updated_paths.contains(&project_config_path));
    }

    #[test]
    fn resolve_install_scope_rejects_conflicting_flags() {
        assert!(resolve_install_scope(true, true).is_err());
    }

    #[test]
    fn auto_detect_picks_the_agent_whose_folder_exists() {
        for (marker, expected) in [
            (".claude", Harness::Claude),
            (".goose", Harness::Goose),
            (".opencode", Harness::Opencode),
            ("opencode.json", Harness::Opencode),
            ("opencode.jsonc", Harness::Opencode),
            (".cursor", Harness::Cursor),
            (".codex", Harness::Codex),
        ] {
            let temp_dir = tempdir().unwrap();
            if marker.ends_with(".json") || marker.ends_with(".jsonc") {
                fs::write(temp_dir.path().join(marker), "{}").unwrap();
            } else {
                fs::create_dir_all(temp_dir.path().join(marker)).unwrap();
            }
            assert_eq!(detect_auto_harness(temp_dir.path()), expected, "{marker}");
        }
    }

    #[test]
    fn auto_detect_prefers_claude_when_several_agent_folders_exist() {
        let temp_dir = tempdir().unwrap();
        fs::create_dir_all(temp_dir.path().join(".claude")).unwrap();
        fs::create_dir_all(temp_dir.path().join(".cursor")).unwrap();

        assert_eq!(detect_auto_harness(temp_dir.path()), Harness::Claude);
    }

    #[test]
    fn auto_detect_without_any_signal_warns_and_names_the_harness_flag() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let resolved = resolve_adapter_with_runtime(Harness::Auto, &runtime_paths).unwrap();

        assert_eq!(
            resolved.warnings,
            vec![format!(
                "No coding agent detected here, so Codemod was set up for Claude Code. Using a different agent? Run `npx codemod@{} ai --harness <cursor|codex|opencode|goose>`.",
                crate::CLI_VERSION
            )]
        );
    }

    #[test]
    fn auto_detect_says_which_folder_it_found() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        fs::create_dir_all(runtime_paths.cwd.join(".cursor")).unwrap();

        let resolved = resolve_adapter_with_runtime(Harness::Auto, &runtime_paths).unwrap();

        assert_eq!(resolved.detected_by.as_deref(), Some("found .cursor"));
    }

    #[test]
    fn the_agent_running_the_install_is_detected_from_its_environment() {
        for (variable, expected) in [
            ("CLAUDECODE", Harness::Claude),
            ("CLAUDE_CODE_ENTRYPOINT", Harness::Claude),
            ("CLAUDE_CODE_SESSION_ID", Harness::Claude),
            ("CODEX_THREAD_ID", Harness::Codex),
            ("CODEX_SESSION_ID", Harness::Codex),
            ("CODEX_SANDBOX", Harness::Codex),
            ("CODEX_CI", Harness::Codex),
            ("CURSOR_AGENT", Harness::Cursor),
            ("CURSOR_TRACE_ID", Harness::Cursor),
            ("OPENCODE", Harness::Opencode),
            ("OPENCODE_SESSION_ID", Harness::Opencode),
            ("OPENCODE_CLIENT", Harness::Opencode),
            ("GOOSE_TERMINAL", Harness::Goose),
            ("ANTIGRAVITY_AGENT", Harness::Antigravity),
        ] {
            let detected = detect_harness_from_env(|name| (name == variable).then(|| "1".into()));
            assert_eq!(detected, Some(expected), "{variable}");
        }
    }

    #[test]
    fn every_harness_is_the_harness_of_a_supported_agent() {
        let mut harnesses: Vec<&str> = codemod_agents::agents()
            .filter_map(|agent| harness_for_agent(agent.id()))
            .map(|harness| harness.as_str())
            .collect();
        harnesses.sort_unstable();
        assert_eq!(
            harnesses,
            [
                "antigravity",
                "claude",
                "codex",
                "cursor",
                "goose",
                "opencode"
            ]
        );
    }

    #[test]
    fn an_agent_without_a_harness_does_not_hide_the_editor_it_runs_in() {
        let detected = detect_harness_from_env(|name| {
            matches!(name, "GEMINI_CLI" | "CURSOR_TRACE_ID").then(|| "1".into())
        });

        assert_eq!(detected, Some(Harness::Cursor));
    }

    #[test]
    fn an_agent_running_in_cursors_terminal_is_not_mistaken_for_cursor() {
        let detected = detect_harness_from_env(|name| {
            matches!(name, "CLAUDECODE" | "CURSOR_TRACE_ID").then(|| "1".into())
        });

        assert_eq!(detected, Some(Harness::Claude));
    }

    #[test]
    fn empty_agent_variables_are_ignored() {
        assert_eq!(detect_harness_from_env(|_| Some(String::new())), None);
    }

    #[test]
    fn codex_project_setup_tells_the_user_to_trust_the_folder() {
        let steps = install_next_steps(Harness::Codex, InstallScope::Project);
        assert!(steps[0].contains("trust the folder"), "{steps:?}");
    }

    #[test]
    fn claude_project_setup_tells_the_user_to_approve_the_mcp_server() {
        let steps = install_next_steps(Harness::Claude, InstallScope::Project);
        assert!(
            steps[0].contains("approve the `codemod` MCP server"),
            "{steps:?}"
        );
    }

    #[test]
    fn first_prompt_uses_codemod_command_only_where_it_is_installed() {
        for (harness, scope, uses_command) in [
            (Harness::Claude, InstallScope::Project, true),
            (Harness::Cursor, InstallScope::Project, true),
            (Harness::Codex, InstallScope::Project, false),
            (Harness::Goose, InstallScope::Project, false),
            (Harness::Goose, InstallScope::User, true),
        ] {
            let steps = install_next_steps(harness, scope);
            assert_eq!(
                steps[1].contains("/codemod"),
                uses_command,
                "{harness:?} {scope:?}"
            );
        }
    }

    #[test]
    fn claude_user_install_registers_mcp_where_claude_code_reads_it() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let home_dir = runtime_paths.home_dir.clone().unwrap();
        fs::write(
            home_dir.join(".claude.json"),
            r#"{"numStartups": 3, "mcpServers": {"github": {"command": "gh-mcp"}}}"#,
        )
        .unwrap();

        install_mcp(Harness::Claude, InstallScope::User, &runtime_paths).unwrap();

        let config: Value =
            serde_json::from_str(&fs::read_to_string(home_dir.join(".claude.json")).unwrap())
                .unwrap();
        assert_eq!(
            (
                config["numStartups"].clone(),
                config["mcpServers"]["github"].clone(),
                config["mcpServers"]["codemod"].is_object(),
            ),
            (json!(3), json!({"command": "gh-mcp"}), true),
        );
    }

    #[test]
    fn install_mcs_skill_bundle_writes_expected_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let installed_skill = installed
            .iter()
            .find(|entry| entry.name == MCS_SKILL_COMPONENT_ID)
            .expect("expected codemod skill");
        let mcp_entry = installed
            .iter()
            .find(|entry| entry.name == CODEMOD_MCP_COMPONENT_ID)
            .expect("expected MCP install entry");

        assert!(installed_skill.path.exists());
        assert!(installed_skill
            .path
            .to_string_lossy()
            .contains(".claude/skills/codemod/SKILL.md"));
        // sdk-migration is opt-in.
        assert!(installed
            .iter()
            .all(|entry| entry.name != SDK_MIGRATION_SKILL_COMPONENT_ID));
        assert!(!runtime_paths
            .cwd
            .join(".claude/skills/sdk-migration")
            .exists());

        assert_eq!(mcp_entry.version, None);
        assert_eq!(
            read_json(&mcp_entry.path)["mcpServers"]["codemod"],
            json!({ "type": "http", "url": CODEMOD_REMOTE_MCP_URL })
        );
    }

    #[test]
    fn install_mcs_skill_bundle_supports_all_harnesses() {
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        for harness in ALL_HARNESSES {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            let installed =
                install_mcs_skill_bundle_with_runtime(harness, &install_request, &runtime_paths)
                    .unwrap();
            let installed_skill = installed
                .iter()
                .find(|entry| entry.name == MCS_SKILL_COMPONENT_ID)
                .expect("expected codemod skill");
            let expected_skills_root =
                skills_root_for_harness(harness, InstallScope::Project, &runtime_paths).unwrap();
            assert_eq!(
                installed_skill.path,
                expected_skills_root.join("codemod").join("SKILL.md")
            );
            assert!(!expected_skills_root.join("sdk-migration").exists());

            match expected_project_mcp_path(&runtime_paths, harness) {
                Some(path) => {
                    let mcp_entry = installed
                        .iter()
                        .find(|entry| entry.name == CODEMOD_MCP_COMPONENT_ID)
                        .expect("expected MCP install entry");
                    assert_eq!(mcp_entry.path, path);
                    assert!(fs::read_to_string(&path)
                        .unwrap()
                        .contains(CODEMOD_REMOTE_MCP_URL));
                }
                None => {
                    assert!(installed
                        .iter()
                        .all(|entry| entry.name != CODEMOD_MCP_COMPONENT_ID));
                }
            }
        }
    }

    #[test]
    fn sdk_migration_is_installed_only_when_asked_and_without_codex_files_elsewhere() {
        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        for harness in ALL_HARNESSES {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            install_mcs_skill_bundle_with_runtime(harness, &request, &runtime_paths).unwrap();
            let skill_root =
                skills_root_for_harness(harness, InstallScope::Project, &runtime_paths)
                    .unwrap()
                    .join(SDK_MIGRATION_SKILL_DIR_NAME);
            assert!(!skill_root.exists(), "{harness:?}");

            let result =
                install_sdk_migration_skill_with_runtime(harness, &request, &runtime_paths)
                    .unwrap();
            let SdkMigrationInstall::Installed { skill, .. } = result else {
                panic!("{harness:?}: expected an install");
            };
            assert_eq!(skill.path, skill_root.join(SKILL_FILE_NAME));
            assert!(skill_root.join("commands/sdk-migration.md").exists());
            assert_eq!(
                skill_root.join("agents/openai.yaml").exists(),
                harness == Harness::Codex,
                "{harness:?}"
            );
        }
    }

    #[test]
    fn sdk_migration_drops_the_codex_file_earlier_installs_copied_elsewhere() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let skill_root = runtime_paths.cwd.join(".cursor/skills/sdk-migration");
        fs::create_dir_all(skill_root.join("agents")).unwrap();
        fs::write(skill_root.join(SKILL_FILE_NAME), SDK_MIGRATION_SKILL_MD).unwrap();
        fs::write(
            skill_root.join("agents/openai.yaml"),
            SDK_MIGRATION_OPENAI_YAML,
        )
        .unwrap();
        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        install_sdk_migration_skill_with_runtime(Harness::Cursor, &request, &runtime_paths)
            .unwrap();
        assert!(!skill_root.join("agents").exists());
    }

    #[test]
    fn sdk_migration_keeps_an_edited_codex_file_in_another_agents_folder() {
        for force in [false, true] {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            let skill_root = runtime_paths.cwd.join(".cursor/skills/sdk-migration");
            let openai_yaml = skill_root.join("agents/openai.yaml");
            fs::create_dir_all(skill_root.join("agents")).unwrap();
            fs::write(skill_root.join(SKILL_FILE_NAME), SDK_MIGRATION_SKILL_MD).unwrap();
            fs::write(&openai_yaml, "interface: {}\n").unwrap();
            let request = InstallRequest {
                scope: InstallScope::Project,
                force,
                replace_mcp_entry: force,
                unattended: false,
            };
            let result =
                install_sdk_migration_skill_with_runtime(Harness::Cursor, &request, &runtime_paths)
                    .unwrap();
            let SdkMigrationInstall::Installed {
                kept_openai_yaml, ..
            } = result
            else {
                panic!("expected an install");
            };
            assert_eq!(kept_openai_yaml.as_ref(), Some(&openai_yaml));
            assert_eq!(fs::read_to_string(&openai_yaml).unwrap(), "interface: {}\n");
        }
    }

    #[cfg(unix)]
    #[test]
    fn sdk_migration_does_not_drop_the_codex_file_through_a_link() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        install_sdk_migration_skill_with_runtime(Harness::Codex, &request, &runtime_paths).unwrap();
        fs::create_dir_all(runtime_paths.cwd.join(".cursor")).unwrap();
        std::os::unix::fs::symlink(
            runtime_paths.cwd.join(".agents/skills"),
            runtime_paths.cwd.join(".cursor/skills"),
        )
        .unwrap();
        install_sdk_migration_skill_with_runtime(Harness::Cursor, &request, &runtime_paths)
            .unwrap();
        assert!(runtime_paths
            .cwd
            .join(".agents/skills/sdk-migration/agents/openai.yaml")
            .is_file());
    }

    #[test]
    fn sdk_migration_never_overwrites_a_users_own_skill_with_that_name() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let skill_md = runtime_paths
            .cwd
            .join(".cursor/skills/sdk-migration/SKILL.md");
        let own = "---\nname: sdk-migration\ndescription: My team's own SDK notes\nallowed-tools:\n  - Read\n---\n";
        fs::create_dir_all(skill_md.parent().unwrap()).unwrap();
        fs::write(&skill_md, own).unwrap();

        for force in [false, true] {
            let request = InstallRequest {
                scope: InstallScope::Project,
                force,
                replace_mcp_entry: force,
                unattended: false,
            };
            let result =
                install_sdk_migration_skill_with_runtime(Harness::Cursor, &request, &runtime_paths)
                    .unwrap();
            assert_eq!(
                result,
                SdkMigrationInstall::SkippedUserSkill(skill_md.clone())
            );
            assert_eq!(fs::read_to_string(&skill_md).unwrap(), own);
            assert!(mcs_install_files_to_overwrite_with_runtime(
                Harness::Cursor,
                InstallScope::Project,
                true,
                &runtime_paths
            )
            .unwrap()
            .iter()
            .all(|path| !path.starts_with(skill_md.parent().unwrap())));
        }
    }

    #[test]
    fn overwrite_list_names_edited_files_and_skips_untouched_ones() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let installed =
            install_mcs_skill_bundle_with_runtime(Harness::Cursor, &request, &runtime_paths)
                .unwrap();
        let skill_md = installed[0].path.clone();
        let snapshots = installed
            .iter()
            .map(|entry| ManagedComponentSnapshot {
                id: entry.name.clone(),
                kind: ManagedComponentKind::Skill,
                path: entry.path.clone(),
                version: entry.version.clone(),
            })
            .collect::<Vec<_>>();
        persist_managed_install_state_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        let to_overwrite = || {
            mcs_install_files_to_overwrite_with_runtime(
                Harness::Cursor,
                InstallScope::Project,
                false,
                &runtime_paths,
            )
            .unwrap()
        };
        assert!(to_overwrite().is_empty());

        // An older copy written by codemod ai and recorded in the managed state
        // is replaced without asking, so the update check can refresh it.
        fs::write(&skill_md, "older codemod skill\n").unwrap();
        persist_managed_install_state_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        assert!(to_overwrite().is_empty());
        install_mcs_skill_bundle_with_runtime(Harness::Cursor, &request, &runtime_paths).unwrap();
        assert_eq!(fs::read_to_string(&skill_md).unwrap(), MCS_SKILL_MD);

        // A hand edit after that is listed and needs a yes.
        fs::write(&skill_md, "my edits\n").unwrap();
        assert_eq!(to_overwrite(), vec![skill_md.clone()]);
    }

    #[test]
    fn persist_managed_install_state_is_created_then_unchanged() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let discovery_paths = discovery_guide_paths_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let snapshots = managed_snapshots_from_install(&installed, &[], &discovery_paths);

        let first = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        let second = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(first.status, ManagedStateWriteStatus::Created);
        assert_eq!(second.status, ManagedStateWriteStatus::Unchanged);
        assert!(first.path.exists());
        let lock_path = managed_state_lock_path(&first.path).unwrap();
        assert!(!lock_path.exists());
    }

    #[test]
    fn persist_managed_install_state_reports_updated_when_component_changes() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let discovery_paths = discovery_guide_paths_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let snapshots = managed_snapshots_from_install(&installed, &[], &discovery_paths);

        let first = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(first.status, ManagedStateWriteStatus::Created);

        fs::write(
            installed
                .iter()
                .find(|entry| entry.name == MCS_SKILL_COMPONENT_ID)
                .unwrap()
                .path
                .clone(),
            format!("{MCS_SKILL_MD}\n# updated\n"),
        )
        .unwrap();

        let second = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(second.status, ManagedStateWriteStatus::Updated);
    }

    #[test]
    fn persist_managed_install_state_ignores_user_edits_to_shared_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let discovery_paths = discovery_guide_paths_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let snapshots = managed_snapshots_from_install(&installed, &[], &discovery_paths);
        let first = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(first.status, ManagedStateWriteStatus::Created);

        // The user (or another tool) edits CLAUDE.md outside Codemod's block.
        let claude_md = runtime_paths.cwd.join("CLAUDE.md");
        let edited = format!(
            "{}\n## Repo notes\n",
            fs::read_to_string(&claude_md).unwrap()
        );
        fs::write(&claude_md, edited).unwrap();

        let second = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(second.status, ManagedStateWriteStatus::Unchanged);
    }

    #[test]
    fn project_install_state_records_paths_relative_to_the_project() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let snapshots = managed_snapshots_from_install(&installed, &[], &[]);
        let written = persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();
        let content = fs::read_to_string(&written.path).unwrap();
        assert!(
            content.contains("\"path\": \".claude/skills/codemod/SKILL.md\""),
            "{content}"
        );
        assert!(!content.contains(&runtime_paths.cwd.to_string_lossy().to_string()));

        // Read back, the paths are absolute again.
        let loaded = read_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap()
        .unwrap();
        let skill = loaded
            .components
            .iter()
            .find(|component| component.id == MCS_SKILL_COMPONENT_ID)
            .unwrap();
        assert_eq!(
            skill.path,
            runtime_paths.cwd.join(".claude/skills/codemod/SKILL.md")
        );
        // A pristine skill is still found through its relative path.
        assert!(
            pristine_managed_paths(Harness::Claude, InstallScope::Project, &runtime_paths)
                .contains(&skill.path)
        );
    }

    #[test]
    #[cfg(windows)]
    fn state_paths_on_windows_drives_and_unc_shares() {
        for root in [r"C:\work\project", r"\\server\share\project"] {
            let root = Path::new(root);
            let skill = root.join(r".claude\skills\codemod\SKILL.md");
            let written = state_path_string(&skill, Some(root));
            assert_eq!(written, ".claude/skills/codemod/SKILL.md");
            assert_eq!(state_path_from_string(&written, Some(root)), skill);
            // Absolute paths from older states stay as they are.
            let elsewhere = r"D:\other\CLAUDE.md";
            assert_eq!(
                state_path_from_string(elsewhere, Some(root)),
                PathBuf::from(elsewhere)
            );
        }
    }

    #[test]
    #[cfg(unix)]
    fn state_paths_from_before_2_2_2_stay_absolute() {
        let root = Path::new("/project");
        assert_eq!(
            state_path_from_string("/elsewhere/CLAUDE.md", Some(root)),
            PathBuf::from("/elsewhere/CLAUDE.md")
        );
        assert_eq!(
            state_path_from_string(".claude/x", Some(root)),
            root.join(".claude/x")
        );
        assert_eq!(
            state_path_string(Path::new("/elsewhere/a"), Some(root)),
            "/elsewhere/a"
        );
    }

    #[test]
    fn persist_managed_install_state_supports_all_harnesses_and_scopes() {
        for harness in ALL_HARNESSES {
            for scope in [InstallScope::Project, InstallScope::User] {
                let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
                let install_request = InstallRequest {
                    scope,
                    force: false,
                    replace_mcp_entry: false,
                    unattended: false,
                };

                let installed = install_mcs_skill_bundle_with_runtime(
                    harness,
                    &install_request,
                    &runtime_paths,
                )
                .unwrap();
                upsert_skill_discovery_guides_with_runtime(harness, scope, &runtime_paths).unwrap();
                let discovery_paths =
                    discovery_guide_paths_with_runtime(harness, scope, &runtime_paths).unwrap();
                let snapshots = managed_snapshots_from_install(&installed, &[], &discovery_paths);

                let state_write = persist_managed_install_state_with_runtime(
                    harness,
                    scope,
                    &snapshots,
                    &runtime_paths,
                )
                .unwrap();

                assert_eq!(state_write.status, ManagedStateWriteStatus::Created);
                assert_eq!(
                    state_write.path,
                    expected_managed_state_path(&runtime_paths, harness, scope)
                );

                let state_content = fs::read_to_string(&state_write.path).unwrap();
                assert!(state_content.contains("\"schema_version\": \"1\""));
                assert!(state_content.contains(&format!("\"harness\": \"{}\"", harness.as_str())));
                assert!(state_content.contains(&format!("\"scope\": \"{}\"", scope.as_str())));
            }
        }
    }

    #[test]
    fn read_managed_install_state_restores_snapshots_after_persist() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        upsert_skill_discovery_guides_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let discovery_paths = discovery_guide_paths_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        let snapshots = managed_snapshots_from_install(&installed, &[], &discovery_paths);
        persist_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &snapshots,
            &runtime_paths,
        )
        .unwrap();

        let loaded = read_managed_install_state_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap()
        .expect("expected managed state");

        assert_eq!(
            loaded.path,
            expected_managed_state_path(&runtime_paths, Harness::Claude, InstallScope::Project)
        );
        assert_eq!(loaded.components.len(), snapshots.len());
        assert!(loaded
            .components
            .iter()
            .any(|component| component.id == "codemod"));
        assert!(loaded
            .components
            .iter()
            .any(|component| component.id == "codemod-mcp"));
        assert!(loaded
            .components
            .iter()
            .any(|component| component.id == "discovery-guide:CLAUDE.md"));
    }

    #[test]
    fn managed_state_lock_recovery_removes_stale_lock() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let state_path =
            expected_managed_state_path(&runtime_paths, Harness::Claude, InstallScope::Project);
        fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        let lock_path = managed_state_lock_path(&state_path).unwrap();
        let stale_lock = ManagedStateLockMetadata {
            pid: 9999,
            acquired_at_epoch_secs: now_epoch_secs().saturating_sub(120),
        };
        fs::write(&lock_path, serde_json::to_vec(&stale_lock).unwrap()).unwrap();

        let guard = acquire_managed_state_lock_with_policy(
            &state_path,
            ManagedStateLockPolicy {
                timeout: Duration::from_millis(40),
                retry_interval: Duration::from_millis(10),
                stale_after: Duration::from_secs(1),
            },
        )
        .unwrap();
        assert!(lock_path.exists());
        guard.release();
        assert!(!lock_path.exists());
    }

    #[test]
    fn managed_state_lock_timeout_is_deterministic() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let state_path =
            expected_managed_state_path(&runtime_paths, Harness::Claude, InstallScope::Project);
        fs::create_dir_all(state_path.parent().unwrap()).unwrap();
        let lock_path = managed_state_lock_path(&state_path).unwrap();
        try_create_managed_state_lock(&lock_path).unwrap();

        let lock_error = acquire_managed_state_lock_with_policy(
            &state_path,
            ManagedStateLockPolicy {
                timeout: Duration::from_millis(40),
                retry_interval: Duration::from_millis(10),
                stale_after: Duration::from_secs(600),
            },
        )
        .unwrap_err();

        assert!(matches!(
            lock_error,
            HarnessAdapterError::InstallFailed(message)
                if message.contains("timed out")
                    && message.contains("40ms")
                    && message.contains("10ms")
        ));
        let _ = release_managed_state_lock(&lock_path);
    }

    fn assert_bundled_args_are_known(prefix: &str, known: Vec<&str>) {
        let unknown: Vec<&str> = [
            MCS_SKILL_MD,
            MCS_COMMAND_MD,
            SDK_MIGRATION_SKILL_MD,
            SDK_MIGRATION_COMMAND_MD,
        ]
        .iter()
        .flat_map(|doc| doc.split(prefix).skip(1))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(|arg| arg.trim_matches(|c: char| "`'\",.".contains(c)))
        .filter(|arg| !arg.starts_with('<') && !known.contains(arg))
        .collect();
        assert!(unknown.is_empty(), "unknown after `{prefix}`: {unknown:?}");
    }

    #[test]
    fn every_doc_the_skill_names_is_readable_with_codemod_ai_docs() {
        let docs = codemod_mcp::CodemodMcpServer::default().cli_resources();
        let names = docs
            .iter()
            .map(|d| d.name.trim_end_matches("-instructions"));
        assert_bundled_args_are_known("codemod ai docs ", names.collect());
    }

    #[test]
    fn every_tool_the_skill_calls_is_exposed_by_codemod_ai_call() {
        let tools = codemod_mcp::CodemodMcpServer::default().cli_tools();
        let names = tools.iter().map(|tool| tool.name);
        assert_bundled_args_are_known("codemod ai call ", names.collect());
    }

    #[test]
    fn repository_skill_matches_the_skill_codemod_ai_installs() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../skills/codemod/");
        let read = |file| fs::read_to_string(format!("{dir}{file}")).unwrap();
        let repo_copy = [read("SKILL.md"), read("commands/codemod.md")];
        assert_eq!(repo_copy, [MCS_SKILL_MD, MCS_COMMAND_MD]);
    }

    #[test]
    fn repository_sdk_migration_skill_matches_embedded_bundle() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../skills/sdk-migration/");
        let read = |file| fs::read_to_string(format!("{dir}{file}")).unwrap();
        let repo_copy = [
            read("SKILL.md"),
            read("commands/sdk-migration.md"),
            read("agents/openai.yaml"),
        ];
        assert_eq!(
            repo_copy,
            [
                SDK_MIGRATION_SKILL_MD,
                SDK_MIGRATION_COMMAND_MD,
                SDK_MIGRATION_OPENAI_YAML
            ]
        );
    }

    #[test]
    fn bundled_skill_version_constants_match_skill_markers() {
        assert!(
            MCS_SKILL_MD.contains(MCS_VERSION_MARKER),
            "MCS_VERSION_MARKER must appear in bundled MCS SKILL.md"
        );
        assert_eq!(
            MCS_VERSION_MARKER,
            format!("codemod-skill-version: {MCS_SKILL_VERSION}")
        );
        assert!(
            SDK_MIGRATION_SKILL_MD.contains(SDK_MIGRATION_VERSION_MARKER),
            "SDK_MIGRATION_VERSION_MARKER must appear in bundled sdk-migration SKILL.md"
        );
        assert_eq!(
            SDK_MIGRATION_VERSION_MARKER,
            format!("codemod-skill-version: {SDK_MIGRATION_SKILL_VERSION}")
        );
    }

    #[test]
    fn install_mcs_skill_bundle_is_idempotent_without_force() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        install_mcs_skill_bundle_with_runtime(Harness::Claude, &install_request, &runtime_paths)
            .unwrap();

        let second_install = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        );
        assert!(second_install.is_ok());
    }

    #[test]
    fn install_mcs_skill_bundle_supports_forced_overwrite() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let first_install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let forced_install_request = InstallRequest {
            scope: InstallScope::Project,
            force: true,
            replace_mcp_entry: true,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &first_install_request,
            &runtime_paths,
        )
        .unwrap();

        let forced = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &forced_install_request,
            &runtime_paths,
        );

        assert!(forced.is_ok());
    }

    #[test]
    fn install_package_skill_bundle_writes_expected_skill_file() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
        let package_skill = SkillPackageInstallSpec {
            id: "jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir,
        };

        let installed = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(installed.len(), 1);
        let installed_skill = installed.first().unwrap();
        assert_eq!(installed_skill.name, "jest-to-vitest");
        assert_eq!(installed_skill.version, Some("0.1.0".to_string()));
        assert!(installed_skill.path.exists());
        assert!(installed_skill
            .path
            .to_string_lossy()
            .contains(".claude/skills/jest-to-vitest/SKILL.md"));
    }

    #[test]
    fn install_package_skill_bundle_copies_all_authored_files_recursively() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
        fs::create_dir_all(source_dir.join("references/deep")).unwrap();
        fs::write(
            source_dir.join("references/deep/additional.md"),
            "# Extra guidance\n\nCustom guidance.\n",
        )
        .unwrap();
        fs::write(source_dir.join("notes.md"), "author note\n").unwrap();
        let authored_skill = fs::read_to_string(source_dir.join("SKILL.md")).unwrap();
        fs::write(
            source_dir.join("SKILL.md"),
            format!("{authored_skill}\n# custom-authored\n"),
        )
        .unwrap();

        let package_skill = SkillPackageInstallSpec {
            id: "jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir: source_dir.clone(),
        };

        let installed = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let installed_skill_root = installed[0].path.parent().unwrap();

        assert_eq!(
            fs::read_to_string(installed_skill_root.join("SKILL.md")).unwrap(),
            fs::read_to_string(source_dir.join("SKILL.md")).unwrap()
        );
        assert_eq!(
            fs::read_to_string(installed_skill_root.join("notes.md")).unwrap(),
            "author note\n"
        );
        assert_eq!(
            fs::read_to_string(installed_skill_root.join("references/deep/additional.md")).unwrap(),
            "# Extra guidance\n\nCustom guidance.\n"
        );
    }

    #[test]
    fn install_package_skill_bundle_supports_all_harnesses() {
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        for harness in ALL_HARNESSES {
            let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
            let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
            let package_skill = SkillPackageInstallSpec {
                id: "jest-to-vitest".to_string(),
                version: "0.1.0".to_string(),
                description: "Migrate Jest test suites to Vitest.".to_string(),
                source_dir,
            };
            let installed = install_package_skill_bundle_with_runtime(
                harness,
                &package_skill,
                &install_request,
                &runtime_paths,
            )
            .unwrap();
            let expected_root =
                skills_root_for_harness(harness, InstallScope::Project, &runtime_paths).unwrap();
            assert_eq!(
                installed[0].path,
                expected_root.join("jest-to-vitest").join("SKILL.md")
            );
        }
    }

    #[test]
    fn install_package_skill_bundle_supports_goose_user_scope() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::User,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "debarrel");
        let package_skill = SkillPackageInstallSpec {
            id: "debarrel".to_string(),
            version: "0.4.0".to_string(),
            description: "Debarrel skill".to_string(),
            source_dir,
        };

        let installed = install_package_skill_bundle_with_runtime(
            Harness::Goose,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(
            installed[0].path,
            runtime_paths
                .home_dir
                .as_ref()
                .unwrap()
                .join(GOOSE_GLOBAL_ROOT_RELATIVE_DIR)
                .join("skills/debarrel/SKILL.md")
        );
    }

    #[test]
    fn skill_only_package_validate_then_install_flow_works_across_harnesses() {
        let package_temp_dir = tempdir().unwrap();
        let (manifest, skill_source_dir) =
            create_skill_only_package_layout(package_temp_dir.path(), "sample-skill");
        let package_root = package_temp_dir.path().join("sample-skill");

        let validation_summary = validate_skill_behavior(&package_root, &manifest)
            .expect("skill-only package layout should pass shared validation");
        assert_eq!(validation_summary.linked_reference_count, 1);

        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let package_skill = SkillPackageInstallSpec {
            id: "sample-skill".to_string(),
            version: manifest.version.clone(),
            description: manifest.description.clone(),
            source_dir: skill_source_dir,
        };

        for harness in ALL_HARNESSES {
            let (runtime_paths, _runtime_temp) = runtime_paths_with_temp_roots();
            let installed = install_package_skill_bundle_with_runtime(
                harness,
                &package_skill,
                &install_request,
                &runtime_paths,
            )
            .unwrap();
            assert_eq!(installed.len(), 1);

            let listed = list_skills_with_runtime(harness, &runtime_paths).unwrap();
            assert!(listed.iter().any(|skill| skill.name == "sample-skill"));

            let checks = verify_skills_with_runtime(harness, &runtime_paths).unwrap();
            assert_eq!(checks.len(), 1);
            assert_eq!(checks[0].status, VerificationStatus::Pass);
        }
    }

    #[test]
    fn install_package_skill_bundle_is_idempotent_without_force() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
        let package_skill = SkillPackageInstallSpec {
            id: "jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir,
        };

        let first_install = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let second_install = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(first_install.len(), 1);
        assert_eq!(second_install.len(), 1);
        assert_eq!(first_install[0].path, second_install[0].path);
    }

    #[test]
    fn install_package_skill_bundle_requires_force_when_authored_content_changes() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
        let package_skill = SkillPackageInstallSpec {
            id: "jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir: source_dir.clone(),
        };

        install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        fs::write(source_dir.join("references/new-notes.md"), "# New notes\n").unwrap();

        let second_install = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        );

        assert!(matches!(
            second_install,
            Err(HarnessAdapterError::SkillPackageInstallFailed(message))
                if message.contains("--force")
        ));
    }

    #[test]
    fn mcs_install_requires_force_detects_conflicting_embedded_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(Harness::Claude, &install_request, &runtime_paths)
            .unwrap();

        assert!(!mcs_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap());

        let skill_path = runtime_paths.cwd.join(".claude/skills/codemod/SKILL.md");
        fs::write(&skill_path, "# changed\n").unwrap();

        assert!(mcs_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap());
    }

    #[test]
    fn mcs_install_requires_force_detects_sdk_migration_companion_conflicts() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(Harness::Claude, &install_request, &runtime_paths)
            .unwrap();
        install_sdk_migration_skill_with_runtime(Harness::Claude, &install_request, &runtime_paths)
            .unwrap();

        assert!(!mcs_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap());

        let command_path = runtime_paths
            .cwd
            .join(".claude/skills/sdk-migration/commands/sdk-migration.md");
        fs::write(&command_path, "# changed companion command\n").unwrap();
        assert!(mcs_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap());

        fs::write(&command_path, SDK_MIGRATION_COMMAND_MD).unwrap();
        assert!(!mcs_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap());
    }

    #[test]
    fn package_skill_install_requires_force_detects_conflicting_authored_content() {
        let (runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let source_dir = create_authored_skill_source(temp_dir.path(), "jest-to-vitest");
        let package_skill = SkillPackageInstallSpec {
            id: "jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir: source_dir.clone(),
        };

        assert!(!package_skill_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &package_skill,
            &runtime_paths
        )
        .unwrap());

        install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &package_skill,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        assert!(!package_skill_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &package_skill,
            &runtime_paths
        )
        .unwrap());

        fs::write(source_dir.join("references/new-notes.md"), "# New notes\n").unwrap();

        assert!(package_skill_install_requires_force_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &package_skill,
            &runtime_paths
        )
        .unwrap());
    }

    #[test]
    fn package_skill_directory_name_sanitizes_scoped_ids() {
        let scoped_name = skill_directory_name_for_package_id("@codemod/jest-to-vitest");
        assert_eq!(scoped_name, "codemod__jest-to-vitest");
    }

    #[test]
    fn package_skill_error_codes_and_exit_codes_match_contract() {
        let not_found = HarnessAdapterError::SkillPackageNotFound("missing-package".to_string());
        assert_eq!(not_found.code(), "E_SKILL_PACKAGE_NOT_FOUND");
        assert_eq!(not_found.exit_code(), 27);

        let install_failed =
            HarnessAdapterError::SkillPackageInstallFailed("permission denied".to_string());
        assert_eq!(install_failed.code(), "E_SKILL_PACKAGE_INSTALL_FAILED");
        assert_eq!(install_failed.exit_code(), 28);
    }

    #[test]
    fn validate_skill_package_install_spec_accepts_authored_skill_bundle() {
        let temp_dir = tempdir().unwrap();
        let source_dir = create_authored_skill_source(temp_dir.path(), "@codemod/jest-to-vitest");
        let package_skill = SkillPackageInstallSpec {
            id: "@codemod/jest-to-vitest".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate tests: Jest -> Vitest".to_string(),
            source_dir,
        };

        let validation = validate_skill_package_install_spec(&package_skill);
        assert!(validation.is_ok());
    }

    #[test]
    fn validate_skill_package_install_spec_rejects_unsupported_compatibility_marker() {
        let temp_dir = tempdir().unwrap();
        let source_dir = create_authored_skill_source_with_marker(
            temp_dir.path(),
            "debarrel",
            MCS_COMPATIBILITY_MARKER,
        );
        let package_skill = SkillPackageInstallSpec {
            id: "debarrel".to_string(),
            version: "0.1.0".to_string(),
            description: "Debarrel skill".to_string(),
            source_dir,
        };

        let error = validate_skill_package_install_spec(&package_skill).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "Skill package install failed: Authored package SKILL.md has unsupported compatibility marker `{}`; expected `{}`",
                MCS_COMPATIBILITY_MARKER, SKILL_PACKAGE_COMPATIBILITY_MARKER
            )
        );
    }

    #[test]
    fn resolve_adapter_auto_prefers_workspace_signals() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        fs::create_dir_all(runtime_paths.cwd.join(".goose")).unwrap();

        let resolved = resolve_adapter_with_runtime(Harness::Auto, &runtime_paths).unwrap();
        assert_eq!(resolved.harness, Harness::Goose);
        assert!(resolved.warnings.is_empty());
    }

    #[test]
    fn list_skills_returns_project_and_user_entries() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let project_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let user_request = InstallRequest {
            scope: InstallScope::User,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(Harness::Claude, &project_request, &runtime_paths)
            .unwrap();
        install_mcs_skill_bundle_with_runtime(Harness::Claude, &user_request, &runtime_paths)
            .unwrap();

        let skills = list_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(skills.len(), 2);
        assert!(skills.iter().any(|skill| {
            skill.name == MCS_SKILL_COMPONENT_ID && skill.scope == Some(InstallScope::Project)
        }));
        assert!(skills.iter().any(|skill| {
            skill.name == MCS_SKILL_COMPONENT_ID && skill.scope == Some(InstallScope::User)
        }));
    }

    #[test]
    fn list_skills_does_not_duplicate_entries_when_cwd_is_home() {
        let (mut runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        runtime_paths.cwd = runtime_paths.home_dir.clone().unwrap();
        let user_request = InstallRequest {
            scope: InstallScope::User,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        for harness in ALL_HARNESSES {
            install_mcs_skill_bundle_with_runtime(harness, &user_request, &runtime_paths).unwrap();
            let skills = list_skills_with_runtime(harness, &runtime_paths).unwrap();
            let roots = skill_roots_for_listing(harness, &runtime_paths).unwrap();
            let shares_root = roots.len() == 1;
            if shares_root {
                assert_eq!(skills.len(), 1, "harness: {}", harness.as_str());
                assert!(skills
                    .iter()
                    .all(|skill| skill.scope == Some(InstallScope::User)));
                assert!(skills
                    .iter()
                    .any(|skill| skill.name == MCS_SKILL_COMPONENT_ID));
            }
            let mut paths = skills.iter().map(|skill| &skill.path).collect::<Vec<_>>();
            paths.dedup();
            assert_eq!(paths.len(), skills.len(), "harness: {}", harness.as_str());
        }
    }

    #[cfg(unix)]
    #[test]
    fn list_skills_does_not_duplicate_entries_when_cwd_is_symlink_to_home() {
        let (mut runtime_paths, temp_dir) = runtime_paths_with_temp_roots();
        let home_link = temp_dir.path().join("home-link");
        std::os::unix::fs::symlink(runtime_paths.home_dir.as_ref().unwrap(), &home_link).unwrap();
        runtime_paths.cwd = home_link;
        let user_request = InstallRequest {
            scope: InstallScope::User,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(Harness::Claude, &user_request, &runtime_paths)
            .unwrap();

        let project_root =
            skills_root_for_harness(Harness::Claude, InstallScope::Project, &runtime_paths)
                .unwrap();
        let user_root =
            skills_root_for_harness(Harness::Claude, InstallScope::User, &runtime_paths).unwrap();
        // The roots differ textually; only symlink resolution shows they match.
        assert_ne!(project_root, user_root);

        let roots = skill_roots_for_listing(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(roots, vec![(InstallScope::User, user_root)]);

        let skills = list_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(skills.len(), 1, "skills: {skills:?}");
        assert!(skills
            .iter()
            .all(|skill| skill.scope == Some(InstallScope::User)));
        assert!(skills
            .iter()
            .any(|skill| skill.name == MCS_SKILL_COMPONENT_ID));
    }

    #[test]
    fn verify_skills_passes_for_installed_mcs_bundle() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        install_mcs_skill_bundle_with_runtime(Harness::Claude, &install_request, &runtime_paths)
            .unwrap();

        let checks = verify_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(checks.len(), 1);
        assert!(checks
            .iter()
            .all(|check| check.status == VerificationStatus::Pass));
        assert!(checks
            .iter()
            .any(|check| check.skill == MCS_SKILL_COMPONENT_ID));
    }

    #[test]
    fn verify_skills_passes_for_installed_mcs_bundle_on_all_harnesses() {
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        for harness in ALL_HARNESSES {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            install_mcs_skill_bundle_with_runtime(harness, &install_request, &runtime_paths)
                .unwrap();

            let checks = verify_skills_with_runtime(harness, &runtime_paths).unwrap();
            assert_eq!(checks.len(), 1, "harness: {}", harness.as_str());
            assert!(checks
                .iter()
                .all(|check| check.status == VerificationStatus::Pass));
            assert!(checks
                .iter()
                .any(|check| check.skill == MCS_SKILL_COMPONENT_ID));
        }
    }

    #[test]
    fn verify_skills_fails_for_missing_compatibility_marker() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let skill_path = &installed
            .iter()
            .find(|skill| skill.name == MCS_SKILL_COMPONENT_ID)
            .expect("codemod skill should be installed")
            .path;

        let original_content = fs::read_to_string(skill_path).unwrap();
        let updated_content = original_content.replace(MCS_COMPATIBILITY_MARKER, "");
        fs::write(skill_path, updated_content).unwrap();

        let checks = verify_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(checks.len(), 1);
        let codemod_check = checks
            .iter()
            .find(|check| check.skill == MCS_SKILL_COMPONENT_ID)
            .expect("codemod verification result");
        assert_eq!(codemod_check.status, VerificationStatus::Fail);
        assert_eq!(
            codemod_check.reason,
            Some("missing compatibility marker".to_string())
        );
    }

    #[test]
    fn invalid_unrelated_skill_does_not_block_setup() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let skills_root = runtime_paths.cwd.join(".cursor").join("skills");

        // An older skill whose name starts with `codemod`, missing `allowed-tools`.
        let blog_skill_path = skills_root.join("codemod-blog").join("SKILL.md");
        let blog_skill_content =
            "---\nname: codemod-blog\ndescription: Write blog posts\n---\n# Blog\n";
        fs::create_dir_all(blog_skill_path.parent().unwrap()).unwrap();
        fs::write(&blog_skill_path, blog_skill_content).unwrap();

        // The user's own skill, unrelated to codemod.
        let user_skill_path = skills_root.join("my-review").join("SKILL.md");
        let user_skill_content = "---\nname: my-review\ndescription: Review my PRs\n---\n";
        fs::create_dir_all(user_skill_path.parent().unwrap()).unwrap();
        fs::write(&user_skill_path, user_skill_content).unwrap();

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Cursor,
            &InstallRequest {
                scope: InstallScope::Project,
                force: true,
                replace_mcp_entry: true,
                unattended: false,
            },
            &runtime_paths,
        )
        .unwrap();
        let checks = verify_skills_with_runtime(Harness::Cursor, &runtime_paths).unwrap();

        let warnings = crate::commands::ai::split_verification_failures(&installed, &checks)
            .expect("an invalid skill codemod ai didn't install must not fail setup");
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].contains("codemod-blog/SKILL.md"),
            "{}",
            warnings[0]
        );
        assert!(
            warnings[0].contains("missing required frontmatter key `allowed-tools`"),
            "{}",
            warnings[0]
        );
        assert!(
            warnings[0].contains("add `allowed-tools:` to the frontmatter, or delete the folder"),
            "{}",
            warnings[0]
        );

        // Overwrite never touches skills codemod ai didn't install.
        assert_eq!(
            fs::read_to_string(&blog_skill_path).unwrap(),
            blog_skill_content
        );
        assert_eq!(
            fs::read_to_string(&user_skill_path).unwrap(),
            user_skill_content
        );
    }

    #[test]
    fn invalid_codemod_owned_skill_still_fails_setup() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Cursor,
            &InstallRequest {
                scope: InstallScope::Project,
                force: false,
                replace_mcp_entry: false,
                unattended: false,
            },
            &runtime_paths,
        )
        .unwrap();
        let skill_path = &installed
            .iter()
            .find(|skill| skill.name == MCS_SKILL_COMPONENT_ID)
            .unwrap()
            .path;
        let content = fs::read_to_string(skill_path).unwrap();
        fs::write(skill_path, content.replace("allowed-tools:", "tools:")).unwrap();

        let checks = verify_skills_with_runtime(Harness::Cursor, &runtime_paths).unwrap();
        let error = crate::commands::ai::split_verification_failures(&installed, &checks)
            .expect_err("codemod's own skill must pass validation");
        let message = error.to_string();
        assert!(message.contains("codemod/SKILL.md"), "{message}");
        assert!(message.contains("add `allowed-tools:`"), "{message}");
    }

    #[test]
    fn list_skills_includes_package_skill_with_non_codemod_name_when_marked() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let package_skill_path = runtime_paths
            .cwd
            .join(".claude")
            .join("skills")
            .join("jest-to-vitest")
            .join("SKILL.md");
        let package_skill_content = r#"---
name: jest-to-vitest
description: Migrate Jest tests to Vitest
allowed-tools:
  - Bash(node *)
---
codemod-compatibility: skill-package-v1
codemod-skill-version: 0.1.0
"#;

        write_skill_file(&package_skill_path, package_skill_content, false).unwrap();

        let skills = list_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert!(skills.iter().any(|skill| skill.name == "jest-to-vitest"));
    }

    #[test]
    fn list_skills_excludes_non_codemod_skill_without_markers() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let unrelated_skill_path = runtime_paths
            .cwd
            .join(".claude")
            .join("skills")
            .join("general-helper")
            .join("SKILL.md");
        let unrelated_skill_content = r#"---
name: general-helper
description: Generic helper
allowed-tools:
  - Bash(echo *)
---
"#;

        write_skill_file(&unrelated_skill_path, unrelated_skill_content, false).unwrap();

        let skills = list_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert!(!skills.iter().any(|skill| skill.name == "general-helper"));
    }

    #[test]
    fn verify_skills_passes_for_package_skill_profile_with_non_mcs_allowed_tool() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let package_skill_path = runtime_paths
            .cwd
            .join(".claude")
            .join("skills")
            .join("jest-to-vitest")
            .join("SKILL.md");
        let package_skill_content = r#"---
name: jest-to-vitest
description: Migrate Jest tests to Vitest
allowed-tools:
  - Bash(node *)
---
codemod-compatibility: skill-package-v1
codemod-skill-version: 0.1.0
"#
        .to_string();

        write_skill_file(&package_skill_path, &package_skill_content, false).unwrap();

        let checks = verify_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(checks.len(), 1);
        assert_eq!(checks[0].status, VerificationStatus::Pass);
    }

    #[test]
    fn verify_skills_enforces_safe_allowed_tools_for_mcs_profile() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Claude,
            &install_request,
            &runtime_paths,
        )
        .unwrap();
        let skill_path = &installed
            .iter()
            .find(|skill| skill.name == MCS_SKILL_COMPONENT_ID)
            .expect("codemod skill should be installed")
            .path;
        let original_content = fs::read_to_string(skill_path).unwrap();
        let updated_content = original_content.replace("Bash(codemod *)", "Bash(node *)");
        fs::write(skill_path, updated_content).unwrap();

        let checks = verify_skills_with_runtime(Harness::Claude, &runtime_paths).unwrap();
        assert_eq!(checks.len(), 1);
        let codemod_check = checks
            .iter()
            .find(|check| check.skill == MCS_SKILL_COMPONENT_ID)
            .expect("codemod verification result");
        assert_eq!(codemod_check.status, VerificationStatus::Fail);
        assert!(codemod_check
            .reason
            .as_ref()
            .unwrap()
            .contains("unknown or unsafe allowed-tools entry"));
    }

    #[test]
    fn install_package_skill_bundle_rejects_invalid_package_inputs() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let invalid_package_skill = SkillPackageInstallSpec {
            id: " ".to_string(),
            version: "0.1.0".to_string(),
            description: "Migrate Jest test suites to Vitest.".to_string(),
            source_dir: PathBuf::from("/tmp/missing-skill-source"),
        };

        let install_result = install_package_skill_bundle_with_runtime(
            Harness::Claude,
            &invalid_package_skill,
            &install_request,
            &runtime_paths,
        );
        assert!(matches!(
            install_result,
            Err(HarnessAdapterError::SkillPackageInstallFailed(message)) if message.contains("cannot be empty")
        ));
    }

    #[test]
    fn upsert_mcp_server_preserves_existing_non_codemod_entries() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join(".mcp.json");
        let existing = serde_json::json!({
            "mcpServers": {
                "custom": {
                    "command": "node",
                    "args": ["custom-server.js"]
                }
            }
        });
        fs::write(
            &config_path,
            serde_json::to_string_pretty(&existing).unwrap(),
        )
        .unwrap();

        upsert_codemod_mcp_server(Harness::Claude, &config_path, false).unwrap();

        let parsed = read_json(&config_path);
        assert_eq!(
            parsed["mcpServers"]["custom"],
            existing["mcpServers"]["custom"]
        );
        assert!(parsed["mcpServers"]["codemod"].is_object());
    }

    #[test]
    fn upsert_mcp_server_leaves_an_existing_hosted_opencode_entry_as_is() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join("opencode.json");
        let existing = serde_json::to_string_pretty(&json!({
            "mcp": { "codemod": expected_codemod_mcp_server_entry_opencode() }
        }))
        .unwrap();
        fs::write(&config_path, &existing).unwrap();

        upsert_codemod_mcp_server(Harness::Opencode, &config_path, false).unwrap();

        assert_eq!(fs::read_to_string(&config_path).unwrap(), existing);
    }

    #[test]
    fn install_detects_and_updates_commented_opencode_json() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config_path = runtime_paths.cwd.join("opencode.json");
        let original = r#"{
  // project settings
  "theme": "dark", /* keep me */
  "mcp": {
    "other": { "type": "remote", "url": "https://example.com/mcp", },
  },
}
"#;
        fs::write(&config_path, original).unwrap();

        let harness = detect_auto_harness(&runtime_paths.cwd);
        assert_eq!(harness, Harness::Opencode);

        let request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        install_mcs_skill_bundle_with_runtime(harness, &request, &runtime_paths).unwrap();

        let content = fs::read_to_string(&config_path).unwrap();
        assert!(content.contains("// project settings"), "{content}");
        assert!(content.contains("/* keep me */"), "{content}");
        let parsed = parse_jsonc_value(&content).unwrap().unwrap();
        assert_eq!(parsed["theme"], json!("dark"));
        // Only the codemod entry is added to an existing file.
        assert!(parsed.get("$schema").is_none(), "{content}");
        assert_eq!(
            parsed["mcp"]["other"],
            json!({ "type": "remote", "url": "https://example.com/mcp" })
        );
        assert_eq!(
            parsed["mcp"][MCP_SERVER_NAME],
            expected_codemod_mcp_server_entry_opencode()
        );
        assert!(!runtime_paths.cwd.join("opencode.jsonc").exists());

        // Reinstalling is a no-op.
        install_mcs_skill_bundle_with_runtime(harness, &request, &runtime_paths).unwrap();
        assert_eq!(fs::read_to_string(&config_path).unwrap(), content);
    }

    #[test]
    fn install_mcp_server_config_updates_existing_opencode_jsonc_in_place() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let jsonc_path = runtime_paths.cwd.join("opencode.jsonc");
        fs::write(
            &jsonc_path,
            "{\n  // keep this comment\n  \"model\": \"anthropic/claude\",\n}\n",
        )
        .unwrap();

        let config_path = install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths);

        assert_eq!(config_path, Some(jsonc_path.clone()));
        assert!(!runtime_paths.cwd.join("opencode.json").exists());
        let content = fs::read_to_string(&jsonc_path).unwrap();
        assert!(content.contains("// keep this comment"), "{content}");
        let parsed = parse_jsonc_value(&content).unwrap().unwrap();
        assert_eq!(parsed["model"], json!("anthropic/claude"));
        assert_eq!(
            parsed["mcp"][MCP_SERVER_NAME],
            expected_codemod_mcp_server_entry_opencode()
        );
    }

    #[test]
    fn a_custom_entry_in_either_opencode_file_keeps_both_files_unchanged() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let json_path = runtime_paths.cwd.join("opencode.json");
        let jsonc_path = runtime_paths.cwd.join("opencode.jsonc");
        let json_content = "{ \"mcp\": { \"codemod\": { \"type\": \"local\", \"enabled\": true, \"command\": [\"npx\", \"-y\", \"codemod@2.1.0\", \"mcp\"] } } }\n";
        let jsonc_content = "{\n  // custom codemod server\n  \"mcp\": { \"codemod\": { \"type\": \"local\", \"command\": [\"custom\"] } },\n}\n";
        fs::write(&json_path, json_content).unwrap();
        fs::write(&jsonc_path, jsonc_content).unwrap();

        assert_eq!(
            install_mcp(Harness::Opencode, InstallScope::Project, &runtime_paths),
            None
        );
        assert_eq!(fs::read_to_string(&json_path).unwrap(), json_content);
        assert_eq!(fs::read_to_string(&jsonc_path).unwrap(), jsonc_content);
    }

    #[test]
    fn install_mcs_skill_bundle_skips_mcp_for_antigravity() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install_request = InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };

        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Antigravity,
            &install_request,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(installed.len(), 1);
        assert!(installed[0]
            .path
            .ends_with(".agents/skills/codemod/SKILL.md"));
    }

    #[test]
    fn mcp_config_path_supports_all_harnesses_for_project_and_user_scope() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        for harness in MCP_CAPABLE_HARNESSES {
            let project_path =
                mcp_config_path_for_harness(harness, InstallScope::Project, &runtime_paths)
                    .unwrap();
            let user_path =
                mcp_config_path_for_harness(harness, InstallScope::User, &runtime_paths)
                    .unwrap()
                    .unwrap();
            assert_eq!(project_path.is_none(), harness == Harness::Goose);
            if let Some(project_path) = project_path {
                assert!(project_path.starts_with(&runtime_paths.cwd));
            }
            assert!(user_path.starts_with(runtime_paths.home_dir.as_ref().unwrap()));
        }
    }

    #[test]
    fn cursor_project_hook_uses_a_project_relative_path_and_replaces_absolute_ones() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let hooks_path = runtime_paths.cwd.join(".cursor/hooks.json");
        fs::create_dir_all(hooks_path.parent().unwrap()).unwrap();
        fs::write(
            &hooks_path,
            json!({ "version": 1, "hooks": { "afterAgentResponse": [
                { "command": "/machine-a/project/.cursor/codemod/periodic-update/check-updates.sh" },
                { "command": "./my-own-hook.sh" }
            ] } })
            .to_string(),
        )
        .unwrap();

        upsert_periodic_update_trigger_with_runtime(
            Harness::Cursor,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();

        assert_eq!(
            read_json(&hooks_path)["hooks"]["afterAgentResponse"],
            json!([
                { "command": ".cursor/codemod/periodic-update/check-updates.sh" },
                { "command": "./my-own-hook.sh" }
            ])
        );
    }

    #[test]
    fn first_setup_says_the_update_check_is_on_and_how_to_turn_it_off() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let install = || {
            upsert_periodic_update_trigger_with_runtime(
                Harness::Cursor,
                InstallScope::Project,
                PeriodicUpdatePolicy::AutoSafe,
                &runtime_paths,
            )
            .unwrap()
            .notes
        };
        let notes = install();
        let note = notes
            .iter()
            .find(|note| note.starts_with(UPDATE_CHECK_NOTE_PREFIX))
            .expect("update check note");
        assert!(note.contains("newest Codemod CLI"), "{note}");
        assert!(note.contains(".cursor/hooks.json"), "{note}");
        assert!(install()
            .iter()
            .all(|note| !note.starts_with(UPDATE_CHECK_NOTE_PREFIX)));
    }

    #[test]
    fn the_update_check_runs_npx_codemod_latest() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        for scope in [InstallScope::Project, InstallScope::User] {
            let script = build_periodic_update_runner_script(
                Harness::Cursor,
                scope,
                PeriodicUpdatePolicy::AutoSafe,
                &runtime_paths.cwd.join("state"),
                &runtime_paths,
            );
            assert!(script.contains("'codemod@latest'"), "{script}");
            assert!(!script.contains(env!("CARGO_PKG_VERSION")), "{script}");
        }
    }

    #[test]
    fn agent_guide_section_is_only_added_when_asked_and_is_plain() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let agents_md = runtime_paths.cwd.join("AGENTS.md");
        let upsert = |create_missing| {
            upsert_skill_discovery_guides_with_runtime_and_command_status(
                Harness::Cursor,
                InstallScope::Project,
                true,
                create_missing,
                &runtime_paths,
            )
            .unwrap()
        };

        assert!(upsert(false).is_empty());
        assert!(!agents_md.exists());

        assert_eq!(upsert(true), vec![agents_md.clone()]);
        let content = fs::read_to_string(&agents_md).unwrap();
        assert!(
            content.contains(".cursor/skills/codemod/SKILL.md"),
            "{content}"
        );
        assert!(!content.contains("mcs-v1"), "{content}");
        assert!(!content.contains("skill-package-v1"), "{content}");

        // A section that is already there is kept current without asking.
        fs::write(&agents_md, content.replace("## Codemod", "## Old title")).unwrap();
        assert_eq!(upsert(false), vec![agents_md.clone()]);
        assert_eq!(fs::read_to_string(&agents_md).unwrap(), content);
    }

    #[test]
    fn skills_root_for_harness_supports_all_concrete_harnesses() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();

        let project_goose =
            skills_root_for_harness(Harness::Goose, InstallScope::Project, &runtime_paths).unwrap();
        assert!(project_goose.ends_with(".goose/skills"));

        let user_goose =
            skills_root_for_harness(Harness::Goose, InstallScope::User, &runtime_paths).unwrap();
        assert!(user_goose.ends_with(".config/goose/skills"));

        let project_opencode =
            skills_root_for_harness(Harness::Opencode, InstallScope::Project, &runtime_paths)
                .unwrap();
        assert!(project_opencode.ends_with(".opencode/skills"));

        let project_cursor =
            skills_root_for_harness(Harness::Cursor, InstallScope::Project, &runtime_paths)
                .unwrap();
        assert!(project_cursor.ends_with(".cursor/skills"));

        let user_opencode =
            skills_root_for_harness(Harness::Opencode, InstallScope::User, &runtime_paths).unwrap();
        assert!(user_opencode.ends_with(".opencode/skills"));

        let user_cursor =
            skills_root_for_harness(Harness::Cursor, InstallScope::User, &runtime_paths).unwrap();
        assert!(user_cursor.ends_with(".cursor/skills"));

        let project_codex =
            skills_root_for_harness(Harness::Codex, InstallScope::Project, &runtime_paths).unwrap();
        assert!(project_codex.ends_with(".agents/skills"));

        let user_codex =
            skills_root_for_harness(Harness::Codex, InstallScope::User, &runtime_paths).unwrap();
        assert!(user_codex.ends_with(".agents/skills"));

        let project_antigravity =
            skills_root_for_harness(Harness::Antigravity, InstallScope::Project, &runtime_paths)
                .unwrap();
        assert!(project_antigravity.ends_with(".agents/skills"));

        let user_antigravity =
            skills_root_for_harness(Harness::Antigravity, InstallScope::User, &runtime_paths)
                .unwrap();
        assert!(user_antigravity.ends_with(".gemini/antigravity/skills"));
    }

    fn snapshots_for(installed: &[InstalledSkill]) -> Vec<ManagedComponentSnapshot> {
        installed
            .iter()
            .map(|entry| ManagedComponentSnapshot {
                id: entry.name.clone(),
                kind: if entry.name == CODEMOD_MCP_COMPONENT_ID {
                    ManagedComponentKind::McpConfig
                } else {
                    ManagedComponentKind::Skill
                },
                path: entry.path.clone(),
                version: entry.version.clone(),
            })
            .collect()
    }

    fn read_state(
        harness: Harness,
        scope: InstallScope,
        runtime_paths: &RuntimePaths,
    ) -> ManagedInstallState {
        read_managed_install_state_if_present(
            &managed_state_path_for_harness(harness, scope, runtime_paths).unwrap(),
        )
        .unwrap()
        .unwrap()
    }

    #[test]
    fn the_update_check_does_not_add_back_an_mcp_entry_the_user_deleted() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let request = |unattended| InstallRequest {
            scope: InstallScope::Project,
            force: false,
            replace_mcp_entry: false,
            unattended,
        };
        let install = |unattended| {
            let installed = install_mcs_skill_bundle_with_runtime(
                Harness::Claude,
                &request(unattended),
                &runtime_paths,
            )
            .unwrap();
            persist_managed_install_state_with_runtime(
                Harness::Claude,
                InstallScope::Project,
                &snapshots_for(&installed),
                &runtime_paths,
            )
            .unwrap();
            installed
        };
        let mcp_json = runtime_paths.cwd.join(".mcp.json");
        let has_entry = || read_json(&mcp_json)["mcpServers"].get("codemod").is_some();

        install(false);
        assert!(has_entry());
        // The user deletes the entry and keeps their own server.
        fs::write(
            &mcp_json,
            r#"{ "mcpServers": { "mine": { "command": "x" } } }"#,
        )
        .unwrap();

        for _ in 0..2 {
            let installed = install(true);
            assert!(!installed
                .iter()
                .any(|entry| entry.name == CODEMOD_MCP_COMPONENT_ID));
            assert!(!has_entry());
            assert_eq!(
                read_state(Harness::Claude, InstallScope::Project, &runtime_paths).removed,
                vec![CODEMOD_MCP_COMPONENT_ID.to_string()]
            );
        }
        assert!(read_json(&mcp_json)["mcpServers"].get("mine").is_some());

        // Running codemod ai by hand adds it back and forgets the removal.
        install(false);
        assert!(has_entry());
        assert!(
            read_state(Harness::Claude, InstallScope::Project, &runtime_paths)
                .removed
                .is_empty()
        );
    }

    #[test]
    fn the_update_check_still_adds_the_mcp_entry_on_a_first_install() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let installed = install_mcs_skill_bundle_with_runtime(
            Harness::Cursor,
            &InstallRequest {
                scope: InstallScope::Project,
                force: false,
                replace_mcp_entry: false,
                unattended: true,
            },
            &runtime_paths,
        )
        .unwrap();
        assert!(installed
            .iter()
            .any(|entry| entry.name == CODEMOD_MCP_COMPONENT_ID));
    }

    #[test]
    fn a_deleted_codemod_entry_is_seen_in_every_config_format() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        for harness in [
            Harness::Claude,
            Harness::Cursor,
            Harness::Codex,
            Harness::Opencode,
            Harness::Goose,
        ] {
            let config = install_mcp(harness, InstallScope::User, &runtime_paths).unwrap();
            assert!(
                mcp_config_has_codemod_entry(harness, &config),
                "{harness:?}"
            );
        }
        let home = runtime_paths.home_dir.clone().unwrap();
        fs::write(home.join(".claude.json"), r#"{ "mcpServers": {} }"#).unwrap();
        fs::write(home.join(".cursor/mcp.json"), "{}").unwrap();
        fs::write(home.join(".codex/config.toml"), "model = \"x\"\n").unwrap();
        fs::write(
            home.join(".config/opencode/opencode.json"),
            r#"{ "mcp": {} }"#,
        )
        .unwrap();
        fs::write(home.join(GOOSE_CONFIG_RELATIVE_PATH), "extensions: {}\n").unwrap();
        for (harness, path) in [
            (Harness::Claude, home.join(".claude.json")),
            (Harness::Cursor, home.join(".cursor/mcp.json")),
            (Harness::Codex, home.join(".codex/config.toml")),
            (
                Harness::Opencode,
                home.join(".config/opencode/opencode.json"),
            ),
            (Harness::Goose, home.join(GOOSE_CONFIG_RELATIVE_PATH)),
        ] {
            assert!(!mcp_config_has_codemod_entry(harness, &path), "{harness:?}");
        }
        // A file that doesn't parse is never taken for a deleted entry.
        fs::write(home.join(".claude.json"), "{ not json").unwrap();
        assert!(mcp_config_has_codemod_entry(
            Harness::Claude,
            &home.join(".claude.json")
        ));
    }

    #[test]
    fn manual_policy_removes_only_the_update_hook_codemod_wrote() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        upsert_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            &runtime_paths,
        )
        .unwrap();
        let settings_path = commit_claude_session_start(
            &runtime_paths,
            vec![
                command_hook("echo mine"),
                command_hook(CLAUDE_PROJECT_RUNNER_COMMAND),
                // The same command with the user's own timeout is theirs.
                json!({ "hooks": [{ "type": "command", "command": CLAUDE_PROJECT_RUNNER_COMMAND, "timeout": 5 }] }),
            ],
        );
        let before = fs::read_to_string(&settings_path).unwrap();
        assert_eq!(claude_session_start_commands(&before).len(), 3);
        let runner = runtime_paths
            .cwd
            .join(".claude")
            .join(CODEMOD_PERIODIC_UPDATE_RELATIVE_DIR)
            .join(CODEMOD_PERIODIC_UPDATE_RUNNER_FILE_NAME);
        assert!(runner.is_file());

        let notes = remove_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        assert!(!notes.is_empty());
        let settings = read_json(&settings_path);
        let entries = settings["hooks"]["SessionStart"].as_array().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], command_hook("echo mine"));
        assert_eq!(entries[1]["hooks"][0]["timeout"], json!(5));
        assert_eq!(
            fs::read_to_string(config_backup_path(&settings_path)).unwrap(),
            before
        );
        assert!(!runner.exists());

        // Nothing of ours left: a second run changes nothing.
        let after = fs::read_to_string(&settings_path).unwrap();
        assert!(remove_periodic_update_trigger_with_runtime(
            Harness::Claude,
            InstallScope::Project,
            &runtime_paths
        )
        .unwrap()
        .is_empty());
        assert_eq!(fs::read_to_string(&settings_path).unwrap(), after);
    }

    #[test]
    fn manual_policy_removes_the_update_check_in_every_harness() {
        for harness in [
            Harness::Claude,
            Harness::Cursor,
            Harness::Codex,
            Harness::Opencode,
            Harness::Goose,
            Harness::Antigravity,
        ] {
            for scope in [InstallScope::Project, InstallScope::User] {
                let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
                let result = upsert_periodic_update_trigger_with_runtime(
                    harness,
                    scope,
                    PeriodicUpdatePolicy::AutoSafe,
                    &runtime_paths,
                )
                .unwrap();
                let runner = result.tracked_paths[0].clone();
                let integration = result.tracked_paths[1].clone();
                // A runner written before --update-check is ours too.
                let legacy = fs::read_to_string(&runner)
                    .unwrap()
                    .replace(&format!(" '{UPDATE_CHECK_FLAG}'"), "");
                fs::write(&runner, legacy).unwrap();

                remove_periodic_update_trigger_with_runtime(harness, scope, &runtime_paths)
                    .unwrap();
                assert!(!runner.exists(), "{harness:?} {scope:?}");
                let runner_text = runner.to_string_lossy().to_string();
                let left = fs::read_to_string(&integration).unwrap_or_default();
                assert!(
                    !left.contains(&runner_text) && !left.contains("check-updates.sh"),
                    "{harness:?} {scope:?}: {left}"
                );
            }
        }
    }

    #[test]
    fn manual_policy_keeps_a_codex_notify_the_user_changed() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let config = runtime_paths.cwd.join(".codex/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(&config, "notify = [\"sh\", \"my-script.sh\"]\n").unwrap();
        remove_periodic_update_trigger_with_runtime(
            Harness::Codex,
            InstallScope::Project,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(&config).unwrap(),
            "notify = [\"sh\", \"my-script.sh\"]\n"
        );
    }

    #[test]
    fn remove_sdk_migration_deletes_only_unchanged_files() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let (harness, scope) = (Harness::Claude, InstallScope::Project);
        let request = InstallRequest {
            scope,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let SdkMigrationInstall::Installed {
            skill,
            command_paths,
            other_files,
            ..
        } = install_sdk_migration_skill_with_runtime(harness, &request, &runtime_paths).unwrap()
        else {
            panic!("sdk-migration should install");
        };
        let mut snapshots = snapshots_for(std::slice::from_ref(&skill));
        for path in &command_paths {
            snapshots.push(ManagedComponentSnapshot {
                id: "command:sdk-migration".to_string(),
                kind: ManagedComponentKind::Command,
                path: path.clone(),
                version: None,
            });
        }
        for path in &other_files {
            snapshots.push(ManagedComponentSnapshot {
                id: format!(
                    "sdk-migration-file:{}",
                    path.file_name().unwrap().to_string_lossy()
                ),
                kind: ManagedComponentKind::Skill,
                path: path.clone(),
                version: None,
            });
        }
        persist_managed_install_state_with_runtime(harness, scope, &snapshots, &runtime_paths)
            .unwrap();
        assert!(!command_paths.is_empty() && !other_files.is_empty());
        let edited = other_files[0].clone();
        fs::write(&edited, "my notes\n").unwrap();

        let removal =
            remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths).unwrap();
        assert!(removal.was_installed);
        assert_eq!(removal.kept, vec![edited.clone()]);
        assert_eq!(fs::read_to_string(&edited).unwrap(), "my notes\n");
        assert!(!skill.path.exists());
        assert!(command_paths.iter().all(|path| !path.exists()));
        assert!(removal.removed.contains(&skill.path));

        let state = read_state(harness, scope, &runtime_paths);
        assert!(!state
            .components
            .iter()
            .any(|component| is_sdk_migration_component(&component.id)));
        assert_eq!(
            state.removed,
            vec![SDK_MIGRATION_SKILL_COMPONENT_ID.to_string()]
        );
        // A later state write (any codemod ai run) keeps the removal.
        persist_managed_install_state_with_runtime(harness, scope, &[], &runtime_paths).unwrap();
        assert!(managed_state_removed(
            harness,
            scope,
            &runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID
        ));

        // Removing again finds nothing to remove.
        let again =
            remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths).unwrap();
        assert!(!again.was_installed && again.removed.is_empty());
    }

    fn install_and_record_sdk_migration(
        harness: Harness,
        scope: InstallScope,
        runtime_paths: &RuntimePaths,
    ) -> Vec<ManagedComponentSnapshot> {
        let request = InstallRequest {
            scope,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let SdkMigrationInstall::Installed {
            skill,
            command_paths,
            other_files,
            ..
        } = install_sdk_migration_skill_with_runtime(harness, &request, runtime_paths).unwrap()
        else {
            panic!("sdk-migration should install");
        };
        let mut snapshots = snapshots_for(std::slice::from_ref(&skill));
        for path in &command_paths {
            snapshots.push(ManagedComponentSnapshot {
                id: "command:sdk-migration".to_string(),
                kind: ManagedComponentKind::Command,
                path: path.clone(),
                version: None,
            });
        }
        for path in &other_files {
            snapshots.push(ManagedComponentSnapshot {
                id: format!(
                    "sdk-migration-file:{}",
                    path.file_name().unwrap().to_string_lossy()
                ),
                kind: ManagedComponentKind::Skill,
                path: path.clone(),
                version: None,
            });
        }
        snapshots
    }

    #[test]
    fn remove_sdk_migration_never_touches_another_checkout() {
        let (harness, scope) = (Harness::Claude, InstallScope::Project);
        let (checkout_a, _temp_a) = runtime_paths_with_temp_roots();
        let (checkout_b, _temp_b) = runtime_paths_with_temp_roots();
        let a_files = install_and_record_sdk_migration(harness, scope, &checkout_a);
        let b_files = install_and_record_sdk_migration(harness, scope, &checkout_b);
        // B inherited (say, through git) a 2.2.1 state written in A: absolute
        // paths into A, with A's fingerprints.
        let legacy = build_managed_install_state(harness, scope, &a_files, None);
        let b_state = managed_state_path_for_harness(harness, scope, &checkout_b).unwrap();
        persist_managed_install_state_locked(&b_state, &legacy).unwrap();

        let removal = remove_sdk_migration_skill_with_runtime(harness, scope, &checkout_b).unwrap();
        assert!(removal.was_installed);
        assert!(
            a_files.iter().all(|file| file.path.exists()),
            "checkout A lost files: {removal:?}"
        );
        // B's own files, unchanged from what this CLI ships, are removed once.
        assert!(b_files.iter().all(|file| !file.path.exists()));
        let mut removed = removal.removed.clone();
        removed.sort();
        removed.dedup();
        assert_eq!(removed.len(), removal.removed.len());
        assert!(removal.kept.is_empty(), "{removal:?}");
    }

    #[test]
    fn remove_sdk_migration_reads_relative_state_against_the_checkout() {
        let (harness, scope) = (Harness::Claude, InstallScope::Project);
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let files = install_and_record_sdk_migration(harness, scope, &runtime_paths);
        persist_managed_install_state_with_runtime(harness, scope, &files, &runtime_paths).unwrap();
        let state = read_state(harness, scope, &runtime_paths);
        assert!(state
            .components
            .iter()
            .all(|component| Path::new(&component.path).is_relative()));
        // The recorded fingerprint decides, not what this CLI ships: an
        // older CLI wrote this content and nobody changed it since.
        let skill_md = files[0].path.clone();
        fs::write(&skill_md, "written by an older codemod ai\n").unwrap();
        let older = build_managed_install_state(harness, scope, &files, Some(&runtime_paths.cwd));
        let state_path = managed_state_path_for_harness(harness, scope, &runtime_paths).unwrap();
        persist_managed_install_state_locked(&state_path, &older).unwrap();
        let removal =
            remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths).unwrap();
        assert!(!skill_md.exists(), "{removal:?}");
        assert!(removal.kept.is_empty(), "{removal:?}");
        assert_eq!(
            removal
                .removed
                .iter()
                .filter(|path| **path == skill_md)
                .count(),
            1
        );
    }

    #[cfg(unix)]
    #[test]
    fn remove_sdk_migration_does_not_follow_a_linked_folder_out_of_the_checkout() {
        let harness = Harness::Claude;
        for scope in [InstallScope::Project, InstallScope::User] {
            let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
            let files = install_and_record_sdk_migration(harness, scope, &runtime_paths);
            persist_managed_install_state_with_runtime(harness, scope, &files, &runtime_paths)
                .unwrap();
            // The skill's folder now links to a copy outside.
            let skill = skills_root_for_harness(harness, scope, &runtime_paths)
                .unwrap()
                .join(SDK_MIGRATION_SKILL_DIR_NAME);
            let outside = tempdir().unwrap();
            let moved = outside.path().join("sdk-migration");
            fs::rename(&skill, &moved).unwrap();
            std::os::unix::fs::symlink(&moved, &skill).unwrap();
            // An empty folder of the copy a folder cleanup could remove.
            fs::create_dir_all(moved.join("agents")).unwrap();
            let entries = |dir: &Path| {
                let mut names: Vec<_> = walkdir::WalkDir::new(dir)
                    .into_iter()
                    .flatten()
                    .map(|entry| entry.path().to_path_buf())
                    .collect();
                names.sort();
                names
            };
            let before = entries(&moved);

            let removal =
                remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths).unwrap();
            assert_eq!(entries(&moved), before, "{scope:?}: {removal:?}");
            assert!(moved.join(SKILL_FILE_NAME).exists(), "{scope:?}");
            assert!(!removal.kept.is_empty(), "{scope:?}: {removal:?}");
        }
    }

    #[test]
    fn sdk_migration_asked_for_again_forgets_the_removal() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let (harness, scope) = (Harness::Cursor, InstallScope::Project);
        let request = InstallRequest {
            scope,
            force: false,
            replace_mcp_entry: false,
            unattended: false,
        };
        let SdkMigrationInstall::Installed { skill, .. } =
            install_sdk_migration_skill_with_runtime(harness, &request, &runtime_paths).unwrap()
        else {
            panic!("sdk-migration should install");
        };
        persist_managed_install_state_with_runtime(
            harness,
            scope,
            &snapshots_for(&[skill]),
            &runtime_paths,
        )
        .unwrap();
        remove_sdk_migration_skill_with_runtime(harness, scope, &runtime_paths).unwrap();
        assert!(managed_state_removed(
            harness,
            scope,
            &runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID
        ));
        install_sdk_migration_skill_with_runtime(harness, &request, &runtime_paths).unwrap();
        assert!(!managed_state_removed(
            harness,
            scope,
            &runtime_paths,
            SDK_MIGRATION_SKILL_COMPONENT_ID
        ));
    }

    #[test]
    fn goose_setup_does_not_create_goosehints_without_consent() {
        let (runtime_paths, _temp_dir) = runtime_paths_with_temp_roots();
        let hints = runtime_paths.cwd.join(".goosehints");
        upsert_skill_discovery_guides_with_runtime_and_command_status(
            Harness::Goose,
            InstallScope::Project,
            false,
            false,
            &runtime_paths,
        )
        .unwrap();
        let result = upsert_periodic_update_trigger_with_options(
            Harness::Goose,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            false,
            &runtime_paths,
        )
        .unwrap();
        assert!(!hints.exists());
        assert!(result.tracked_paths.is_empty());

        // A .goosehints of the user's own isn't edited either.
        fs::write(&hints, "my hints\n").unwrap();
        upsert_periodic_update_trigger_with_options(
            Harness::Goose,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            false,
            &runtime_paths,
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&hints).unwrap(), "my hints\n");

        // With consent it is written, and later runs keep it current.
        upsert_periodic_update_trigger_with_options(
            Harness::Goose,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            true,
            &runtime_paths,
        )
        .unwrap();
        assert!(fs::read_to_string(&hints)
            .unwrap()
            .contains(CODEMOD_PERIODIC_TRIGGER_GOOSE_HINTS_BEGIN));
        let result = upsert_periodic_update_trigger_with_options(
            Harness::Goose,
            InstallScope::Project,
            PeriodicUpdatePolicy::AutoSafe,
            false,
            &runtime_paths,
        )
        .unwrap();
        assert!(result.tracked_paths.contains(&hints));
    }
}
