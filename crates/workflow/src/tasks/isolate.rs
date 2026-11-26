//! What steps that run JavaScript in their own isolates share: `forEachFile`
//! callbacks and function steps both run in sandbox [`Worker`]s with every
//! `codemod:*` module, the LLRT modules the run's capabilities allow, and
//! relative or package imports resolved from the workflow's directory, plus
//! `codemod-internal:dependencies` (`registry`, `semver`, the dependency
//! graph) backed by the run's package registry.

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use butterflow_core::jssg_runner::{SemanticMode, SemanticTypes};
use codemod_deps::Registry;
use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_sandbox::sandbox::resolvers::OxcResolver;
use codemod_sandbox::sandbox::runtime_module::{RuntimeEvent, RuntimeEventKind};
use codemod_sandbox::SemanticProvider;
use codemod_sandbox::{Worker, WorkerOptions};
use rquickjs::async_with;
use serde_json::Value;

use super::TaskContext;
use crate::deps_host::{self, DEPENDENCIES_MODULE};
use crate::events::Event;
use crate::interaction::{Approval, Decision};

/// `codemod/workflow` in isolates.
const ISOLATE_WORKFLOW_MODULE: &str = "codemod-internal:isolate-workflow";
const ISOLATE_GIT_MODULE: &str = "codemod-internal:isolate-git";
/// `codemod/assess` in isolates and the workflow body.
pub(crate) const ASSESS_MODULE: &str = "codemod-internal:assess";

/// What the YAML translation's callbacks run jssg transforms with.
pub(crate) const JSSG_COMPAT_MODULE: &str = "codemod-internal:jssg-compat";

/// Shared by every worker of one step.
pub(crate) struct StepIsolates {
    pub resolver: Arc<OxcResolver>,
    pub registry: Option<Arc<dyn Registry>>,
    /// What the step's code may use: the run's capabilities, and those the
    /// step asked for and was given.
    pub capabilities: HashSet<LlrtSupportedModules>,
    /// Semantic analysis for roots `parse(file)` makes.
    pub semantic_provider: Option<Arc<dyn SemanticProvider>>,
}

impl StepIsolates {
    /// `code`: the step's module, to tell whether it may write by itself.
    pub fn new(task: &TaskContext<'_>, code: Option<&str>) -> Result<Self, String> {
        if code.is_none_or(|code| code_may_write(task, code)) {
            writes_itself(task, &task.run.services.capabilities)?;
        }
        let resolver = OxcResolver::new(task.run.bundle_dir.clone(), None)
            .map_err(|e| format!("cannot resolve imports from the workflow directory: {e}"))?;
        Ok(Self {
            resolver: Arc::new(resolver),
            registry: task.run.services.package_registry.clone(),
            capabilities: task.run.services.capabilities.clone(),
            semantic_provider: None,
        })
    }

    /// Options for one worker. `console` output and `codemod/runtime`
    /// progress become the step's log lines.
    pub fn worker_options(
        &self,
        task: &TaskContext<'_>,
        default_language: Option<String>,
    ) -> WorkerOptions<OxcResolver> {
        let run = task.run;
        let events = Arc::clone(&run.events);
        let at = task.at();
        WorkerOptions {
            capabilities: self.capabilities.clone(),
            resolver: Arc::clone(&self.resolver),
            modules: isolate_modules(),
            codemod_modules: isolate_codemod_modules(),
            llm_request_handler: None,
            runtime_event_callback: Some(Arc::new(move |event: RuntimeEvent| {
                if event.kind != RuntimeEventKind::SetCurrentUnit {
                    events.emit(Event::StepLog {
                        at: at.clone(),
                        line: butterflow_core::jssg_runner::format_runtime_event(&event),
                    });
                }
            })),
            cancel: Arc::clone(&task.cancel),
            dry_run: run.dry_run,
            target_directory: run.target.clone(),
            default_language,
            semantic_provider: self.semantic_provider.clone(),
            // In a dry run, `jssgTransform` starts from what earlier steps
            // would have left.
            pending_files: run
                .overlay
                .as_ref()
                .map(super::overlay::Overlay::pending_files),
        }
    }
}

/// The in-memory modules every isolate has. The callback prelude takes its
/// helpers from the orchestrator; `registry` and `semver` come from the
/// dependencies module.
pub(crate) fn isolate_modules() -> Vec<(String, String)> {
    vec![
        (
            crate::run::ORCHESTRATOR_MODULE.to_string(),
            crate::js::orchestrator().to_string(),
        ),
        (
            crate::run::SEMVER_MODULE.to_string(),
            crate::js::semver_module().to_string(),
        ),
        (
            DEPENDENCIES_MODULE.to_string(),
            crate::js::dependencies_module().to_string(),
        ),
        (
            ISOLATE_WORKFLOW_MODULE.to_string(),
            crate::js::isolate_workflow_module().to_string(),
        ),
        (
            ISOLATE_GIT_MODULE.to_string(),
            crate::js::isolate_git_module().to_string(),
        ),
        (
            JSSG_COMPAT_MODULE.to_string(),
            crate::js::jssg_compat_module().to_string(),
        ),
        (
            ASSESS_MODULE.to_string(),
            crate::js::assess_module().to_string(),
        ),
    ]
}

/// Steps, callbacks and the files they import may import `codemod/deps`
/// and `codemod/assess`, and `codemod/workflow` and `codemod/git` for
/// helpers they share with the body.
pub(crate) fn isolate_codemod_modules() -> Vec<(&'static str, String)> {
    vec![
        ("workflow", ISOLATE_WORKFLOW_MODULE.to_string()),
        ("git", ISOLATE_GIT_MODULE.to_string()),
        ("deps", DEPENDENCIES_MODULE.to_string()),
        ("assess", ASSESS_MODULE.to_string()),
    ]
}

/// The capabilities a step's code gets: the run's, and the ones it asks for
/// that the run does not grant, when the person running it approves them.
/// What is not approved is logged, and code that needs it fails. In a dry
/// run, workers install neither `fs` nor `child_process` whatever is granted.
pub(crate) fn capabilities(
    task: &TaskContext<'_>,
    requested: &[String],
) -> Result<HashSet<LlrtSupportedModules>, String> {
    let granted = &task.run.services.capabilities;
    let mut result = granted.clone();
    let mut missing = Vec::new();
    for name in requested {
        let module = LlrtSupportedModules::from_str(name).map_err(|_| {
            format!("unknown capability '{name}': use \"fs\", \"fetch\" or \"child_process\"")
        })?;
        if !granted.contains(&module) {
            missing.push((name.clone(), module));
        }
    }
    if missing.is_empty() {
        return Ok(result);
    }
    let names: Vec<String> = missing.iter().map(|(name, _)| name.clone()).collect();
    match task.approve(&Approval::Capabilities {
        modules: names.clone(),
    }) {
        Decision::Approved => result.extend(missing.into_iter().map(|(_, module)| module)),
        Decision::Denied | Decision::Deferred => {
            task.log(format!("capabilities not granted: {}", names.join(", ")))
        }
    }
    Ok(result)
}

/// The capabilities for a task's code, as [`capabilities`], checked like a
/// write when they let that code change files itself (`fs`, `child_process`).
pub(crate) fn capabilities_for_code(
    task: &TaskContext<'_>,
    requested: &[String],
    code: Option<&str>,
) -> Result<HashSet<LlrtSupportedModules>, String> {
    let granted = capabilities(task, requested)?;
    if code.is_none_or(|code| code_may_write(task, code)) {
        writes_itself(task, &granted)?;
    }
    Ok(granted)
}

/// Whether a step's module, or a local file it imports (followed from the
/// workflow's directory), imports `fs` or `child_process`: only then can its
/// code change files without the engine. A text scan, on the safe side.
fn code_may_write(task: &TaskContext<'_>, code: &str) -> bool {
    let mut pending: Vec<(std::path::PathBuf, String)> =
        vec![(task.run.bundle_dir.join("__step.ts"), code.to_string())];
    let mut seen = std::collections::HashSet::new();
    while let Some((path, text)) = pending.pop() {
        for specifier in import_specifiers(&text) {
            let bare = specifier.strip_prefix("node:").unwrap_or(&specifier);
            if matches!(bare, "fs" | "fs/promises" | "child_process") {
                return true;
            }
            if !(specifier.starts_with("./") || specifier.starts_with("../")) {
                continue;
            }
            let base = path.parent().unwrap_or(std::path::Path::new("."));
            let file = base.join(&specifier);
            let candidates = [
                file.clone(),
                file.with_extension("ts"),
                file.join("index.ts"),
            ];
            let Some(found) = candidates.into_iter().find(|c| c.is_file()) else {
                continue;
            };
            if seen.insert(found.clone()) {
                if let Ok(text) = std::fs::read_to_string(&found) {
                    pending.push((found, text));
                }
            }
        }
    }
    false
}

/// `from "x"`, `import "x"`, `import("x")` and `require("x")` specifiers.
fn import_specifiers(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for marker in ["from ", "import ", "import(", "require("] {
        let mut rest = text;
        while let Some(i) = rest.find(marker) {
            rest = &rest[i + marker.len()..];
            let trimmed = rest.trim_start();
            let Some(quote) = trimmed
                .chars()
                .next()
                .filter(|c| matches!(c, '"' | '\'' | '`'))
            else {
                continue;
            };
            if let Some(end) = trimmed[1..].find(quote) {
                out.push(trimmed[1..1 + end].to_string());
            }
        }
    }
    out
}

/// Code with `fs` or `child_process` may change files without the engine:
/// that counts as a write.
fn writes_itself(
    task: &TaskContext<'_>,
    capabilities: &HashSet<LlrtSupportedModules>,
) -> Result<(), String> {
    if capabilities.contains(&LlrtSupportedModules::Fs)
        || capabilities.contains(&LlrtSupportedModules::ChildProcess)
    {
        task.run.before_write()?;
    }
    Ok(())
}

/// The semantic analysis a `semanticAnalysis` option asks for: `"file"`
/// (the default), `"workspace"` (the whole target, or `{ mode, root,
/// types }`), or `"none"`. `types: "ts7"` turns on the TypeScript 7
/// checker (workspace mode only).
pub(crate) fn semantic_mode(
    task: &TaskContext<'_>,
    option: Option<&Value>,
) -> Result<SemanticMode, String> {
    let target = &task.run.target;
    Ok(match option {
        None => SemanticMode::File,
        Some(Value::String(mode)) if mode == "none" => SemanticMode::None,
        Some(Value::String(mode)) if mode == "file" => SemanticMode::File,
        Some(Value::String(mode)) if mode == "workspace" => {
            SemanticMode::Workspace(target.clone(), SemanticTypes::Off)
        }
        Some(Value::Object(detail)) => {
            let types = match detail.get("types") {
                None | Some(Value::Null) => SemanticTypes::Off,
                Some(Value::String(types)) if types == "none" => SemanticTypes::Off,
                Some(Value::String(types)) if types == "ts7" => SemanticTypes::Ts7,
                Some(other) => {
                    return Err(format!(
                        "semanticAnalysis.types must be 'ts7' or 'none', not {other}"
                    ))
                }
            };
            let mode = detail.get("mode").and_then(Value::as_str);
            if types != SemanticTypes::Off && mode != Some("workspace") {
                return Err("semanticAnalysis.types needs mode: 'workspace'".into());
            }
            match mode {
                Some("none") => SemanticMode::None,
                Some("file") => SemanticMode::File,
                Some("workspace") => SemanticMode::Workspace(
                    detail
                        .get("root")
                        .and_then(Value::as_str)
                        .map(|root| target.join(root))
                        .unwrap_or_else(|| target.clone()),
                    types,
                ),
                _ => {
                    return Err(
                        "semanticAnalysis.mode must be 'none', 'file' or 'workspace'".into(),
                    )
                }
            }
        }
        Some(other) => {
            return Err(format!(
                "semanticAnalysis must be 'file', 'workspace', 'none' or an object, not {other}"
            ))
        }
    })
}

/// The analyses that only answer whole-workspace questions: code that
/// imports one gets workspace scope. `dataflow` and `symbols` follow the
/// step's scope instead (file by default), and `crawl` and `lookup` go
/// wherever their lookups do.
const ANALYSES: &[&str] = &["callGraph", "types", "entryPoints", "join"];

/// The semantic analysis code gets: what `semanticAnalysis` says, or
/// workspace scope when it names none and the code imports a
/// whole-workspace analysis from `codemod/ast-grep`. Importing `types` turns the TypeScript 7 checker on,
/// also under `semanticAnalysis: "workspace"`, unless the option sets
/// `types` itself.
pub(crate) fn semantic_mode_for(
    task: &TaskContext<'_>,
    option: Option<&Value>,
    code: &str,
) -> Result<SemanticMode, String> {
    let imported = imported_analyses(code);
    let types = if imported.contains(&"types") {
        SemanticTypes::Ts7
    } else {
        SemanticTypes::Off
    };
    match option {
        None if !imported.is_empty() => Ok(SemanticMode::Workspace(task.run.target.clone(), types)),
        _ => {
            let sets_types = option
                .and_then(|value| value.get("types"))
                .is_some_and(|value| !value.is_null());
            Ok(match semantic_mode(task, option)? {
                SemanticMode::Workspace(root, SemanticTypes::Off) if !sets_types => {
                    SemanticMode::Workspace(root, types)
                }
                mode => mode,
            })
        }
    }
}

/// The analyses `code` imports from `codemod/ast-grep`, by name or through
/// a namespace (`sg.callGraph(...)`).
pub(crate) fn imported_analyses(code: &str) -> Vec<&'static str> {
    static IMPORT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"import\s+(?:type\s+)?([^;]*?)\s*from\s*["']codemod[/:]ast-grep["']"#)
            .expect("a valid pattern")
    });
    let mut found = Vec::new();
    for clause in IMPORT
        .captures_iter(code)
        .map(|c| c.get(1).map_or("", |m| m.as_str()))
    {
        if let Some(named) = clause
            .split_once('{')
            .and_then(|(_, rest)| rest.split_once('}'))
        {
            for name in named.0.split(',') {
                let name = name.trim().trim_start_matches("type ").trim();
                let name = name.split_whitespace().next().unwrap_or("");
                if let Some(analysis) = ANALYSES.iter().find(|a| **a == name) {
                    found.push(*analysis);
                }
            }
        }
        let namespace = clause
            .split_once("* as ")
            .map(|(_, rest)| rest.trim())
            .or_else(|| (!clause.contains('{')).then(|| clause.trim()))
            .filter(|n| !n.is_empty());
        if let Some(namespace) = namespace {
            for analysis in ANALYSES {
                if code.contains(&format!("{namespace}.{analysis}(")) {
                    found.push(*analysis);
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// The rules in `semanticAnalysis.entryPoints`: each
/// `{ files?, exports?, decorators?, kind }`, naming exports or decorators.
/// Workspace mode only: entry points are a whole-workspace question.
pub(crate) fn entry_point_rules(
    option: Option<&Value>,
) -> Result<Vec<butterflow_core::jssg_runner::EntryPointRule>, String> {
    let Some(Value::Object(detail)) = option else {
        return Ok(Vec::new());
    };
    let Some(rules) = detail.get("entryPoints") else {
        return Ok(Vec::new());
    };
    if detail.get("mode").and_then(Value::as_str) != Some("workspace") {
        return Err("semanticAnalysis.entryPoints needs mode: 'workspace'".into());
    }
    let rules: Vec<butterflow_core::jssg_runner::EntryPointRule> =
        serde_json::from_value(rules.clone()).map_err(|e| {
            format!(
                "semanticAnalysis.entryPoints must be a list of {{ files?, exports?, decorators?, kind }}: {e}"
            )
        })?;
    if let Some(rule) = rules
        .iter()
        .find(|rule| rule.exports.is_empty() && rule.decorators.is_empty())
    {
        return Err(format!(
            "semanticAnalysis.entryPoints: the rule of kind '{}' names no exports or decorators",
            rule.kind
        ));
    }
    Ok(rules)
}

/// A name for an in-memory module that resolves relative imports against
/// the workflow's directory.
pub(crate) fn module_name(task: &TaskContext<'_>, id: &str) -> String {
    task.run
        .bundle_dir
        .join(format!("__{id}.js"))
        .to_string_lossy()
        .into_owned()
}

/// How long an isolate waits, once its code is done, for work the code left
/// running (an unawaited promise; timers are cleared) before it is freed;
/// see [`Worker::shutdown`].
pub(crate) const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(2);

/// Start one isolate, with `__dependencyHost` installed for
/// `codemod-internal:dependencies` (reading and editing manifests through
/// the worker's files), and `__assessHost` for `codemod/assess`
/// when the step may assess (`forEachFile` callbacks and function steps).
pub(crate) async fn start(
    options: WorkerOptions<OxcResolver>,
    registry: Option<Arc<dyn Registry>>,
    assess: Option<crate::assess::AssessHandle>,
) -> Result<Worker, String> {
    let cancel = Arc::clone(&options.cancel);
    let target = options.target_directory.clone();
    let worker = Worker::new(options)
        .await
        .map_err(|e| format!("could not start the step's runtime: {e}"))?;
    let pending = worker.pending_files().cloned();
    async_with!(worker.context => |ctx| {
        deps_host::install(&ctx, registry, cancel, target, pending).map_err(|e| e.to_string())?;
        match assess {
            Some(handle) => crate::assess::install(&ctx, handle.run, handle.position, handle.cancel)
                .map_err(|e| e.to_string()),
            None => Ok(()),
        }
    })
    .await?;
    Ok(worker)
}
