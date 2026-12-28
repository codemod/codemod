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
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use butterflow_core::jssg_runner::{SemanticMode, SemanticTypes, SemanticWalk};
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
    /// The run's package is in 2.1 compatibility mode; set `workspace` for
    /// a `forEachFile` that asked for workspace analysis.
    pub compat: Option<codemod_sandbox::ApiCompat>,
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
            compat: task.run.compat.then(Default::default),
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
                RuntimeEventKind::Deprecated(api) => notices.deprecated(api),
                RuntimeEventKind::SetCurrentUnit => {}
                // Once per run, not per file.
                RuntimeEventKind::Warn
                    if event.meta.as_deref()
                        == Some(codemod_sandbox::sandbox::runtime_module::NOTICE_META)
                        && !notices.first_notice(&event.message) => {}
                _ => notices.events.emit(Event::StepLog {
                    at: at.clone(),
                    line: butterflow_core::jssg_runner::format_runtime_event(&event),
                    stdout: event.kind == RuntimeEventKind::Progress
                        && event.meta.as_deref() == Some("console"),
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
            compat: self.compat.clone(),
        }
    }
}

/// The step's log line naming the files whose syntax tree had errors
/// (`paths` sorted, without repeats), or `None` when there are none. The
/// parser recovers, but code it could not read is in error nodes, where
/// patterns and lookups do not see it: such a file can drop out of a step
/// with no other sign. Node.js host: `syntaxErrorsLine` in
/// `crates/cli/npm/src/runtime/host.mts`.
pub(crate) fn syntax_errors_line(paths: &[String]) -> Option<String> {
    const NAMED: usize = 10;
    if paths.is_empty() {
        return None;
    }
    let more = paths.len().saturating_sub(NAMED);
    Some(format!(
        "{} {} syntax errors; patterns and lookups may miss code in {}: {}{}",
        paths.len(),
        if paths.len() == 1 {
            "file has"
        } else {
            "files have"
        },
        if paths.len() == 1 { "it" } else { "them" },
        paths[..paths.len().min(NAMED)].join(", "),
        if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        }
    ))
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

/// The analyses whose import makes a `forEachFile` step hand the analysis
/// its files up front. Lookups answer without it too, lazily.
const ANALYSES: &[&str] = &[
    "callGraph",
    "crawl",
    "dataflow",
    "entryPoints",
    "join",
    "symbols",
    "types",
];

/// The semantic analysis code gets: always the whole target, read only when
/// a lookup asks. Importing `types` turns the TypeScript 7 checker on.
pub(crate) fn semantic_mode_for(
    task: &TaskContext<'_>,
    code: &str,
) -> Result<SemanticMode, String> {
    workspace_mode(task, imported_analyses(code).contains(&"types"))
}

/// The whole target, read only when a lookup asks; `types` turns the
/// TypeScript 7 checker on.
pub(crate) fn workspace_mode(task: &TaskContext<'_>, types: bool) -> Result<SemanticMode, String> {
    let types = if types {
        SemanticTypes::Ts7
    } else {
        SemanticTypes::Off
    };
    let target = &task.run.target;
    let canonical = std::fs::canonicalize(target)
        .map_err(|e| format!("cannot resolve the target '{}': {e}", target.display()))?;
    Ok(SemanticMode::Workspace(
        canonical,
        types,
        SemanticWalk::Workspace,
    ))
}

/// A `forEachFile` step's `semanticScope`: which files its whole-workspace
/// lookups read. Absent is `"workspace"`, as before the option existed.
pub(crate) fn semantic_walk(scope: Option<&str>) -> Result<SemanticWalk, String> {
    match scope {
        None | Some("workspace") => Ok(SemanticWalk::Workspace),
        Some("selection") => Ok(SemanticWalk::Selection),
        Some(other) => Err(format!(
            "forEachFile: semanticScope must be \"workspace\" or \"selection\", not {other:?}"
        )),
    }
}

/// `mode` with its whole-workspace lookups reading `walk`'s files.
pub(crate) fn with_walk(mode: SemanticMode, walk: SemanticWalk) -> SemanticMode {
    match mode {
        SemanticMode::Workspace(root, types, _) => SemanticMode::Workspace(root, types, walk),
        other => other,
    }
}

/// `semanticAnalysis` is gone from `forEachFile`: lookups always see the
/// workspace. Say where each setting it holds moved; nothing else.
pub(crate) fn warn_semantic_analysis(task: &TaskContext<'_>, option: Option<&Value>) {
    let Some(option) = option else {
        return;
    };
    // 2.1 compatibility mode keeps 2.1's scope (see [`workspace_scope`]).
    if task.run.compat {
        return;
    }
    let mut moved = vec!["lookups always see the workspace".to_string()];
    if let Value::Object(detail) = option {
        if detail.get("root").is_some_and(|v| !v.is_null()) {
            moved.push("`root` is now `symbols(lang, { root })`".into());
        }
        if detail.get("entryPoints").is_some_and(|v| !v.is_null()) {
            moved.push("`entryPoints` is now `entryPoints(lang, { rules })`".into());
        }
        if detail
            .get("types")
            .is_some_and(|v| v.as_str() == Some("ts7"))
        {
            moved.push("`types: \"ts7\"` is now importing `types` from codemod/semantic".into());
        }
    }
    task.log(format!(
        "warning: forEachFile's `semanticAnalysis` is ignored: {}",
        moved.join("; ")
    ));
}

/// Whether a selector's `semanticAnalysis` asked for the workspace
/// (`"workspace"`, `{ mode: "workspace" }`): what 2.1 compatibility mode's
/// `references()` keeps to; otherwise the node's own file.
pub(crate) fn workspace_scope(option: Option<&Value>) -> bool {
    match option {
        Some(Value::String(mode)) => mode == "workspace",
        Some(Value::Object(detail)) => {
            detail.get("mode").and_then(Value::as_str) == Some("workspace")
        }
        _ => false,
    }
}

/// `semanticAnalysis: { root }`: the directory, from the target, that 2.1
/// analyzed instead of the whole target.
pub(crate) fn semantic_root(option: Option<&Value>) -> Option<String> {
    match option {
        Some(Value::Object(detail)) => detail
            .get("root")
            .and_then(Value::as_str)
            .map(|root| root.trim_start_matches("./").to_string())
            .filter(|root| !root.is_empty() && root != "."),
        _ => None,
    }
}

/// The analyses `code` imports from `codemod/semantic`, by name or through
/// a namespace (`semantic.callGraph(...)`).
pub(crate) fn imported_analyses(code: &str) -> Vec<&'static str> {
    static IMPORT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"import\s+(?:type\s+)?([^;]*?)\s*from\s*["']codemod[/:]semantic["']"#)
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
                let read = [
                    format!("{namespace}.{analysis}("),
                    format!("{namespace}?.{analysis}("),
                    format!("{namespace}[\"{analysis}\"]"),
                    format!("{namespace}['{analysis}']"),
                ];
                if read.iter().any(|read| code.contains(read.as_str())) {
                    found.push(*analysis);
                }
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Whether `callback`, a function from `module`'s source, calls `types`
/// from `codemod/semantic`: by its name (`types(` or what `module` imported
/// it as) or through a namespace (`semantic.types(`). For a host that runs
/// callbacks in place, where no build extracted the callback with its
/// imports for [`imported_analyses`] to read.
pub(crate) fn calls_types(module: &str, callback: &str) -> bool {
    static IMPORT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"import\s+(?:type\s+)?([^;]*?)\s*from\s*["']codemod[/:]semantic["']"#)
            .expect("a valid pattern")
    });
    let calls = |name: &str| {
        let Ok(call) = regex::Regex::new(&format!(r"(?:^|[^\w$.]){}\s*\(", regex::escape(name)))
        else {
            return false;
        };
        call.is_match(callback)
    };
    for clause in IMPORT
        .captures_iter(module)
        .map(|c| c.get(1).map_or("", |m| m.as_str()))
    {
        if let Some((named, _)) = clause
            .split_once('{')
            .and_then(|(_, rest)| rest.split_once('}'))
        {
            for name in named.split(',') {
                let name = name.trim().trim_start_matches("type ").trim();
                let mut parts = name.split_whitespace();
                if parts.next() != Some("types") {
                    continue;
                }
                let local = match (parts.next(), parts.next()) {
                    (Some("as"), Some(local)) => local,
                    _ => "types",
                };
                if calls(local) {
                    return true;
                }
            }
        }
        let namespace = clause
            .split_once("* as ")
            .map(|(_, rest)| rest.trim())
            .or_else(|| (!clause.contains('{')).then(|| clause.trim()))
            .or_else(|| clause.split_once(',').map(|(default, _)| default.trim()))
            .filter(|n| !n.is_empty() && !n.contains('{'));
        if namespace.is_some_and(|namespace| callback.contains(&format!("{namespace}.types("))) {
            return true;
        }
    }
    false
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
        let compat = codemod_sandbox::api_compat::of(&ctx).is_some();
        install_write_check(&ctx, compat).map_err(|e| e.to_string())?;
        codemod_sandbox::commit::install(&ctx).map_err(|e| e.to_string())?;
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
/// why `after` can't replace `before`, as a message, or null. Always null in
/// 2.1 compatibility mode (`compat`), as 2.1 didn't check.
fn install_write_check(ctx: &rquickjs::Ctx<'_>, compat: bool) -> rquickjs::Result<()> {
    let check = rquickjs::Function::new(
        ctx.clone(),
        move |language: Option<String>, path: String, before: String, after: String| {
            if compat {
                return None;
            }
            codemod_sandbox::new_syntax_error(language.as_deref(), &path, &before, &after)
        },
    )?;
    ctx.globals().set("__codemodCheckWrite", check)
}

#[cfg(test)]
mod tests {
    use super::calls_types;

    #[test]
    fn a_callback_calls_types_by_its_name_an_alias_or_a_namespace() {
        let named = "import { symbols, types } from \"codemod/semantic\";";
        assert!(calls_types(named, "(file) => types(\"typescript\")"));
        assert!(!calls_types(named, "(file) => symbols(\"typescript\")"));
        assert!(!calls_types(named, "(file) => file.types(1)"));

        let aliased = "import { types as t } from 'codemod:semantic';";
        assert!(calls_types(aliased, "(file) => t (\"python\").typeOf"));
        assert!(!calls_types(aliased, "(file) => types(\"python\")"));

        let namespace = "import * as semantic from \"codemod/semantic\";";
        assert!(calls_types(namespace, "() => semantic.types(\"tsx\")"));
        assert!(!calls_types(namespace, "() => semantic.symbols(\"tsx\")"));

        assert!(!calls_types(
            "import { types } from \"other\";",
            "() => types()"
        ));
    }

    /// `codemod/testing`'s callback cases turn the checker on as a step does.
    #[test]
    fn importing_types_turns_the_checker_on_for_a_callback_case() {
        assert!(crate::imports_semantic_types(
            "import { symbols, types } from \"codemod/semantic\";"
        ));
        assert!(!crate::imports_semantic_types(
            "import { symbols } from \"codemod/semantic\";"
        ));
        assert!(!crate::imports_semantic_types(
            "import { types } from \"other\";"
        ));
    }
}
