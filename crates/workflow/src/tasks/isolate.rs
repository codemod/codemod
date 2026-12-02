//! What steps that run JavaScript in their own isolates share: `forEachFile`
//! callbacks and function steps both run in sandbox [`Worker`]s with every
//! `codemod:*` module, the safe LLRT modules, and relative or package
//! imports resolved from the workflow's directory, plus
//! `codemod-internal:dependencies` (`registry`, `semver`, the dependency
//! graph) backed by the run's package registry.
//!
//! Callbacks change the target through the `file` and `files` APIs;
//! the network, processes,
//! other writes, environment changes and timers fail with the declared step
//! to use instead (`http()`, `shell()`, `sleep()`). Capabilities granted to
//! the run (`--allow-*`, codemod.yaml) no longer reach them.

use std::collections::HashSet;
use std::path::Path;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use butterflow_core::jssg_runner::{SemanticMode, SemanticTypes};
use codemod_deps::Registry;
use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_sandbox::sandbox::engine::JssgTransformGate;
use codemod_sandbox::sandbox::resolvers::OxcResolver;
use codemod_sandbox::sandbox::runtime_module::{RuntimeEvent, RuntimeEventKind};
use codemod_sandbox::SemanticProvider;
use codemod_sandbox::{Worker, WorkerOptions};
use rquickjs::{async_with, CatchResultExt};
use serde_json::Value;

use super::TaskContext;
use crate::deps_host::{self, DEPENDENCIES_MODULE};
use crate::events::Event;

/// `codemod/workflow` in isolates.
const ISOLATE_WORKFLOW_MODULE: &str = "codemod-internal:isolate-workflow";
const ISOLATE_GIT_MODULE: &str = "codemod-internal:isolate-git";
/// `ask` and the question builders, re-exported by `codemod/ai` in
/// isolates and the workflow body.
pub(crate) const ASK_MODULE: &str = "codemod-internal:ask";
/// `codemod/ai` in isolates.
const ISOLATE_AI_MODULE: &str = "codemod-internal:isolate-ai";
/// The globals of steps' and callbacks' isolates (`js/callback_globals.ts`).
const CALLBACK_GLOBALS_MODULE: &str = "codemod-internal:callback-globals";

/// `codemod/compat`: what the YAML translation's callbacks run 1.x jssg
/// transforms with. Also importable by this name, which workflows
/// `codemod workflow upgrade` wrote before `codemod/compat` existed use.
pub(crate) const JSSG_COMPAT_MODULE: &str = "codemod-internal:jssg-compat";

/// Codemod 1.x compatibility (js/v1.ts): `codemod:metrics` in runs of a
/// workflow.yaml.
const V1_MODULE: &str = "codemod-internal:v1";
/// `codemod:workflow` in runs of a workflow.yaml: the isolates' module and
/// 1.x's state functions.
const V1_WORKFLOW_MODULE: &str = "codemod-internal:v1-workflow";
const V1_WORKFLOW_SOURCE: &str = "export * from \"codemod-internal:isolate-workflow\";\nexport { getState, setState, unsetState, acquireLock, setStepOutput, getStepOutput, getOrSetStepOutput } from \"codemod-internal:v1\";\n";

/// Shared by every worker of one step.
pub(crate) struct StepIsolates {
    pub resolver: Arc<OxcResolver>,
    pub registry: Option<Arc<dyn Registry>>,
    /// Semantic analysis for roots `parse(file)` makes.
    pub semantic_provider: Option<Arc<dyn SemanticProvider>>,
    /// The run is of a workflow.yaml: its code gets the codemod 1.x
    /// modules (see [`isolate_codemod_modules`]).
    pub v1: bool,
    /// Transforms may import a read-only, target-local `fs`: the run is of
    /// a workflow.yaml, or of a workflow.ts `codemod workflow upgrade`
    /// wrote (see [`crate::compat::is_upgraded`]).
    pub legacy_fs: bool,
}

impl StepIsolates {
    pub fn new(task: &TaskContext<'_>) -> Result<Self, String> {
        let resolver = OxcResolver::new(task.run.bundle_dir.clone(), None)
            .and_then(|resolver| resolver.data_within(&task.run.package_dir))
            .map_err(|e| format!("cannot resolve imports from the workflow directory: {e}"))?;
        Ok(Self {
            resolver: Arc::new(resolver),
            registry: task.run.services.package_registry.clone(),
            semantic_provider: None,
            v1: task.run.v1_compat(),
            legacy_fs: task.run.v1_compat() || crate::compat::is_upgraded(&task.run.workflow_path),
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
        let notices = Arc::clone(run);
        let at = task.at();
        WorkerOptions {
            // Callbacks get no unsafe LLRT module, whatever the run grants.
            capabilities: HashSet::new(),
            resolver: Arc::clone(&self.resolver),
            modules: isolate_modules(),
            codemod_modules: isolate_codemod_modules(self.v1),
            llm_request_handler: None,
            runtime_event_callback: Some(Arc::new(move |event: RuntimeEvent| match event.kind {
                RuntimeEventKind::Experimental(api) => notices.experimental(api),
                RuntimeEventKind::SetCurrentUnit => {}
                _ => notices.events.emit(Event::StepLog {
                    at: at.clone(),
                    line: butterflow_core::jssg_runner::format_runtime_event(&event),
                }),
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
            legacy_fs: self.legacy_fs,
            // How the build's callback modules import the 1.x transforms
            // `jssgFile` runs (build.rs).
            compat_entry: Some(crate::build::compat_entry().to_string()),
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
            crate::run::AST_GREP_MODULE.to_string(),
            crate::js::ast_grep_module().to_string(),
        ),
        (
            JSSG_COMPAT_MODULE.to_string(),
            crate::js::jssg_compat_module().to_string(),
        ),
        (ASK_MODULE.to_string(), crate::js::ask_module().to_string()),
        (
            ISOLATE_AI_MODULE.to_string(),
            crate::js::isolate_ai_module().to_string(),
        ),
        (
            CALLBACK_GLOBALS_MODULE.to_string(),
            crate::js::callback_globals_module().to_string(),
        ),
        (
            "child_process".to_string(),
            crate::js::child_process_module().to_string(),
        ),
        (
            "node:child_process".to_string(),
            crate::js::child_process_module().to_string(),
        ),
        (V1_MODULE.to_string(), crate::js::v1_module().to_string()),
        (
            V1_WORKFLOW_MODULE.to_string(),
            V1_WORKFLOW_SOURCE.to_string(),
        ),
    ]
}

/// Steps, callbacks and the files they import may import `codemod/deps`
/// and `codemod/ai` (`ask`; `agent` only from the body), and `codemod/workflow` and `codemod/git` for
/// helpers they share with the body, and `codemod/compat` for 1.x jssg
/// transforms. In TypeScript workflows `codemod/ast-grep` also has
/// `astGrep`, as in the body, and its `jssgTransform` only runs inside a
/// transform `codemod/compat` runs. With `v1` (a run of a workflow.yaml,
/// a codemod 1.x package), also what 1.x transforms imported that 2.0
/// removed: `codemod:metrics`, and the state functions of
/// `codemod:workflow`. TypeScript workflows never get them.
pub(crate) fn isolate_codemod_modules(v1: bool) -> Vec<(&'static str, String)> {
    let workflow = if v1 {
        V1_WORKFLOW_MODULE
    } else {
        ISOLATE_WORKFLOW_MODULE
    };
    let mut modules = vec![
        ("workflow", workflow.to_string()),
        ("git", ISOLATE_GIT_MODULE.to_string()),
        ("deps", DEPENDENCIES_MODULE.to_string()),
        ("ai", ISOLATE_AI_MODULE.to_string()),
        ("compat", JSSG_COMPAT_MODULE.to_string()),
    ];
    if v1 {
        modules.push(("metrics", V1_MODULE.to_string()));
    } else {
        modules.push(("ast-grep", crate::run::AST_GREP_MODULE.to_string()));
    }
    modules
}

/// Capabilities a `forEachFile` selector (or a translated workflow.yaml
/// step) asks for: callbacks no longer get them, which the step's log says.
/// An unknown name is still an error.
pub(crate) fn ignore_capabilities(
    task: &TaskContext<'_>,
    requested: &[String],
) -> Result<(), String> {
    for name in requested {
        LlrtSupportedModules::from_str(name).map_err(|_| {
            format!("unknown capability '{name}': use \"fs\", \"fetch\" or \"child_process\"")
        })?;
    }
    if !requested.is_empty() {
        task.log(format!(
            "capabilities ({}) are no longer given to callbacks: use codemod/files for the target, step(http(...)) for the network and step(shell(...)) for commands",
            requested.join(", ")
        ));
    }
    Ok(())
}

/// The semantic analysis a `semanticAnalysis` option asks for: `"file"`
/// (the default), `"workspace"` (the whole target, or `{ mode, root,
/// types }`), or `"none"`. `types: "ts7"` turns on the TypeScript 7
/// checker (workspace mode only). A workspace's `root` must be a directory
/// inside the target, links resolved; what the analysis reads is kept to
/// the target too (`butterflow_core::confined_semantic`).
pub(crate) fn semantic_mode(
    task: &TaskContext<'_>,
    option: Option<&Value>,
) -> Result<SemanticMode, String> {
    workspace_mode(&task.run.target, option)
}

fn workspace_mode(target: &Path, option: Option<&Value>) -> Result<SemanticMode, String> {
    let workspace = |root: Option<&str>, types: SemanticTypes| -> Result<SemanticMode, String> {
        let canonical_target = std::fs::canonicalize(target)
            .map_err(|e| format!("cannot resolve the target '{}': {e}", target.display()))?;
        let Some(root) = root else {
            return Ok(SemanticMode::Workspace(canonical_target, types));
        };
        let resolved = std::fs::canonicalize(target.join(root)).map_err(|e| {
            format!("semanticAnalysis.root '{root}' is not a directory in the target: {e}")
        })?;
        if !resolved.starts_with(&canonical_target) || !resolved.is_dir() {
            return Err(format!(
                "semanticAnalysis.root '{root}' resolves to '{}', which is not a directory inside the target '{}'; semantic analysis reads only the target",
                resolved.display(),
                canonical_target.display()
            ));
        }
        Ok(SemanticMode::Workspace(resolved, types))
    };
    Ok(match option {
        None => SemanticMode::File,
        Some(Value::String(mode)) if mode == "none" => SemanticMode::None,
        Some(Value::String(mode)) if mode == "file" => SemanticMode::File,
        Some(Value::String(mode)) if mode == "workspace" => workspace(None, SemanticTypes::Off)?,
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
                Some("workspace") => workspace(detail.get("root").and_then(Value::as_str), types)?,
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
        None if !imported.is_empty() => Ok(
            match workspace_mode(&task.run.target, Some(&Value::String("workspace".into())))? {
                SemanticMode::Workspace(root, _) => SemanticMode::Workspace(root, types),
                mode => mode,
            },
        ),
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

/// Why `jssgTransform` refuses where no 1.x transform may change other
/// files: anywhere but in a transform `jssgFile` runs on a `forEachFile`
/// callback's file, one file at a time per worker (tasks/for_each_file.rs).
pub(crate) const JSSG_TRANSFORM_OUTSIDE: &str = "jssgTransform() runs only while jssgFile from codemod/compat runs a 1.x transform on a forEachFile callback's file";

/// Make `jssgTransform` refuse every call with `message`, before it looks
/// at its arguments. Every isolate starts this way; a `forEachFile` worker
/// lets it run while `jssgFile` runs a transform (tasks/for_each_file.rs).
pub(crate) fn refuse_jssg_transform(
    ctx: &rquickjs::Ctx<'_>,
    message: &str,
) -> rquickjs::Result<()> {
    set_jssg_transform_gate(ctx, JssgTransformGate::refusing(message))
}

pub(crate) fn set_jssg_transform_gate(
    ctx: &rquickjs::Ctx<'_>,
    gate: JssgTransformGate,
) -> rquickjs::Result<()> {
    ctx.store_userdata(gate)
        .map(|_| ())
        .map_err(|e| rquickjs::Error::new_from_js_message("userdata", "gate", format!("{e:?}")))
}

/// How long an isolate waits, once its code is done, for work the code left
/// running (an unawaited promise; timers are cleared) before it is freed;
/// see [`Worker::shutdown`].
pub(crate) const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(2);

/// What a step's isolate fails with when the step's flag stops it: the run
/// was canceled, or the step ran out of time. The task's caller tells the
/// two apart (`run_host_task`).
pub(crate) const STEP_STOPPED: &str = "the step was canceled";

/// Resolves once `cancel` is set.
pub(crate) async fn canceled(cancel: &AtomicBool) {
    while !cancel.load(Ordering::SeqCst) {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

/// `future` (an isolate's promise), unless the step's `cancel` flag is set
/// first, which fails it with [`STEP_STOPPED`]. The interrupt handler stops
/// JavaScript only while it runs, so code awaiting a promise nothing
/// settles would otherwise hold the step, and the run, past its timeout and
/// any cancel. A worker stopped this way is not used again: its code is
/// still waiting.
pub(crate) async fn unless_stopped<'js, T>(
    ctx: &rquickjs::Ctx<'js>,
    cancel: &AtomicBool,
    future: impl std::future::Future<Output = rquickjs::Result<T>>,
) -> rquickjs::Result<T> {
    tokio::select! {
        settled = future => settled,
        () = canceled(cancel) => Err(rquickjs::Exception::throw_message(ctx, STEP_STOPPED)),
    }
}

/// Start one isolate, with `__dependencyHost` installed for
/// `codemod-internal:dependencies`, and `__assessHost` for `ask()` of
/// `codemod/ai` when the step may ask (`forEachFile` callbacks and function steps).
pub(crate) async fn start<R: codemod_sandbox::sandbox::resolvers::ModuleResolver + 'static>(
    options: WorkerOptions<R>,
    registry: Option<Arc<dyn Registry>>,
    assess: Option<crate::assess::AssessHandle>,
) -> Result<Worker, String> {
    let cancel = Arc::clone(&options.cancel);
    let target = options.target_directory.clone();
    let worker = Worker::new(options)
        .await
        .map_err(|e| format!("could not start the step's runtime: {e}"))?;
    // `dependencies()` reads and edits manifests through the worker's files.
    let pending = worker.pending_files().cloned();
    async_with!(worker.context => |ctx| {
        refuse_jssg_transform(&ctx, JSSG_TRANSFORM_OUTSIDE).map_err(|e| e.to_string())?;
        crate::compat::host::install(&ctx, target.clone(), pending.clone())
            .map_err(|e| e.to_string())?;
        deps_host::install(&ctx, registry, cancel, target, pending).map_err(|e| e.to_string())?;
        crate::assess::install_notice(&ctx).map_err(|e| e.to_string())?;
        install_write_check(&ctx).map_err(|e| e.to_string())?;
        if let Some(handle) = assess {
            crate::assess::install(&ctx, handle.run, handle.position, handle.cancel)
                .map_err(|e| e.to_string())?;
        }
        // Before any of the step's code: what it may not use fails.
        let pure = async {
            let promise = rquickjs::Module::import(&ctx, CALLBACK_GLOBALS_MODULE)?;
            promise.into_future::<rquickjs::Value>().await.map(|_| ())
        };
        pure.await
            .catch(&ctx)
            .map_err(|e| format!("could not start the step's runtime: {e}"))
    })
    .await?;
    Ok(worker)
}

/// `__codemodCheckWrite(language, path, before, after)` for `file.write`:
/// why `after` can't replace `before`, as a message, or null.
fn install_write_check(ctx: &rquickjs::Ctx<'_>) -> rquickjs::Result<()> {
    let check = rquickjs::Function::new(
        ctx.clone(),
        |language: Option<String>, path: String, before: String, after: String| {
            codemod_sandbox::new_syntax_error(language.as_deref(), &path, &before, &after)
        },
    )?;
    ctx.globals().set("__codemodCheckWrite", check)
}

#[cfg(all(test, unix))]
mod tests {
    use serde_json::json;

    use super::*;

    /// A workspace root must be a directory inside the target, links
    /// resolved.
    #[test]
    fn a_workspace_root_outside_the_target_is_refused() {
        let target = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir(target.path().join("packages")).unwrap();
        std::os::unix::fs::symlink(outside.path(), target.path().join("linked")).unwrap();
        let mode = |root: &str| {
            workspace_mode(
                target.path(),
                Some(&json!({ "mode": "workspace", "root": root })),
            )
        };
        for root in [
            "..",
            "linked",
            "packages/../..",
            outside.path().to_str().unwrap(),
        ] {
            let error = mode(root).unwrap_err();
            assert!(
                error.contains("not a directory inside the target"),
                "{root}: {error}"
            );
        }
        assert!(mode("missing")
            .unwrap_err()
            .contains("not a directory in the target"));
        let canonical = target.path().canonicalize().unwrap();
        assert!(matches!(
            mode("packages").unwrap(),
            SemanticMode::Workspace(root, _) if root == canonical.join("packages")
        ));
        assert!(matches!(
            workspace_mode(target.path(), Some(&json!("workspace"))).unwrap(),
            SemanticMode::Workspace(root, _) if root == canonical
        ));
    }
}
