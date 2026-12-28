//! Run a JSSG transform over a target without the workflow engine.
//!
//! The runner never writes: it returns every change it would make, and the
//! caller decides whether and how to apply them.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_sandbox::sandbox::engine::{
    codemod_lang::CodemodLang, execution_engine::execute_codemod_with_quickjs,
    extract_selector_with_quickjs, CodemodOutput, ExecutionResult, JssgExecutionOptions,
    PendingFiles, SelectorEngineOptions,
};
use codemod_sandbox::sandbox::errors::{ExecutionError, RuntimeError};
use codemod_sandbox::sandbox::resolvers::OxcResolver;
use codemod_sandbox::sandbox::runtime_module::{
    RuntimeEvent, RuntimeEventCallback, RuntimeEventKind,
};
use codemod_sandbox::utils::project_discovery::find_tsconfig;
pub use language_core::EntryPointRule;
use language_core::SemanticProvider;
use semantic_factory::{LazySemanticProvider, SemanticConfig};
pub use semantic_factory::{SemanticTypes, SemanticWalk};

use crate::confined_semantic::ConfinedProvider;
use serde_json::Value;

use crate::execution::{CodemodExecutionConfig, ProgressCallback};

/// Semantic analysis available to the transform.
#[derive(Debug, Clone, Default)]
pub enum SemanticMode {
    #[default]
    None,
    File,
    /// Workspace-wide, rooted here, with types from the TypeScript 7
    /// checker when `types` is `SemanticTypes::Ts7`. `SemanticWalk::Selection`
    /// keeps whole-workspace lookups to the files handed over up front and
    /// those lookups resolve to (`forEachFile({ semanticScope: "selection" })`).
    Workspace(PathBuf, SemanticTypes, SemanticWalk),
}

pub struct JssgRunRequest {
    /// The transform file.
    pub script_path: PathBuf,
    pub target: PathBuf,
    /// Directory under `target` to restrict the run to.
    pub base_path: Option<PathBuf>,
    pub include: Option<Vec<String>>,
    pub exclude: Option<Vec<String>>,
    /// Process exactly these files instead of walking.
    pub explicit_files: Option<Vec<PathBuf>>,
    pub language: String,
    pub params: HashMap<String, Value>,
    pub matrix: Option<HashMap<String, Value>>,
    pub capabilities: Option<HashSet<LlrtSupportedModules>>,
    pub semantic: SemanticMode,
    pub threads: Option<usize>,
    /// Passed to the transform as `options.dryRun`.
    pub dry_run: bool,
    pub cancel: Option<Arc<AtomicBool>>,
    pub progress: Option<ProgressCallback>,
    /// Receives what the transform logged (`console`, `codemod/runtime`)
    /// for each file, once the file is done, so files never interleave.
    pub on_log: Option<JssgLogCallback>,
    /// Receives each file's `data` (the file relative to the target, and
    /// the value) as soon as the file is done, from whichever thread ran it.
    pub on_data: Option<JssgDataCallback>,
}

/// What a transform logged while processing one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JssgLog {
    /// `<file> :: <unit>`: the file relative to the target, and the unit the
    /// transform named with `setCurrentUnit` (the file itself until then).
    pub unit: String,
    /// The message: console output as written, or `[warn] …` / `[progress] …`
    /// with the event's metadata.
    pub line: String,
    pub warning: bool,
}

pub type JssgLogCallback = Arc<dyn Fn(Vec<JssgLog>) + Send + Sync>;

pub type JssgDataCallback = Arc<dyn Fn(&str, Value) + Send + Sync>;

/// One file the transform changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JssgFileChange {
    pub path: PathBuf,
    pub original: Option<String>,
    pub content: String,
    pub rename_to: Option<PathBuf>,
    /// The file is deleted (`content` is unused): a 1.x transform's
    /// `fs.unlinkSync` in a workflow.
    pub deleted: bool,
}

#[derive(Debug, Default)]
pub struct JssgRunOutcome {
    pub changes: Vec<JssgFileChange>,
    pub failures: Vec<(PathBuf, String)>,
    pub unmodified: usize,
    pub skipped: usize,
    /// Files the transform's selector matched.
    pub matched: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

thread_local! {
    static RUNTIME: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    RUNTIME.with(|runtime| tokio::task::LocalSet::new().block_on(runtime, future))
}

/// Drop the semantic analyses kept across steps (see
/// [`semantic_factory::release_kept_analyses`]), when a run ends in a host
/// that outlives it.
pub fn release_kept_analyses() {
    semantic_factory::release_kept_analyses();
}

/// The semantic analysis `mode` asks for, kept to `target`
/// ([`ConfinedProvider`]). In workspace mode it is told about `files` up
/// front, as `run_jssg` does with the files it runs on; others are read
/// when a lookup reaches them.
pub fn semantic_provider(
    mode: &SemanticMode,
    files: &[PathBuf],
    target: &Path,
) -> Option<Arc<dyn SemanticProvider>> {
    semantic_provider_for(mode, files, target, false)
}

/// [`semantic_provider`], resolving modules as codemod 2.1 did when
/// `resolution_2_1` (a run in 2.1 compatibility mode).
pub fn semantic_provider_for(
    mode: &SemanticMode,
    files: &[PathBuf],
    target: &Path,
    resolution_2_1: bool,
) -> Option<Arc<dyn SemanticProvider>> {
    let selection: Vec<(PathBuf, String)> = match mode {
        SemanticMode::Workspace(..) => {
            // Only files inside the target are read.
            let root = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
            files
                .iter()
                .filter(|file| ConfinedProvider::contains_path(&root, file))
                .filter_map(|file| Some((file.clone(), std::fs::read_to_string(file).ok()?)))
                .collect()
        }
        _ => Vec::new(),
    };
    semantic_provider_seeded(mode, &selection, &[], target, resolution_2_1)
}

/// [`semantic_provider_for`] with the texts given rather than read:
/// `selection`, a step's files with their current text, is told about up
/// front (in workspace mode), after `others`, texts a lookup reads if it
/// resolves into them (a dry run's pending edits; `None`: removed). With
/// `SemanticWalk::Selection`, `selection` is also the only set of files
/// whole-workspace lookups search: `others` are never searched.
pub fn semantic_provider_seeded(
    mode: &SemanticMode,
    selection: &[(PathBuf, String)],
    others: &[(PathBuf, Option<String>)],
    target: &Path,
    resolution_2_1: bool,
) -> Option<Arc<dyn SemanticProvider>> {
    let root = std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let selection: Vec<&(PathBuf, String)> = selection
        .iter()
        .filter(|(file, _)| ConfinedProvider::contains_path(&root, file))
        .collect();
    let inner: Arc<dyn SemanticProvider> = match mode {
        SemanticMode::None => return None,
        SemanticMode::File => Arc::new(LazySemanticProvider::file_scope()),
        SemanticMode::Workspace(root, types, walk) => {
            let universe = (*walk == SemanticWalk::Selection).then(|| {
                Arc::new(
                    selection
                        .iter()
                        .map(|(file, _)| file.clone())
                        .collect::<Vec<_>>(),
                )
            });
            Arc::new(LazySemanticProvider::new(
                SemanticConfig::workspace_scope(root.clone())
                    .with_types(*types)
                    .with_selection(universe)
                    .with_2_1_resolution(resolution_2_1),
            ))
        }
    };
    let provider = Arc::new(ConfinedProvider::new(inner, target));
    if matches!(mode, SemanticMode::Workspace(..)) {
        for (file, text) in others.iter().filter(|(file, _)| provider.contains(file)) {
            let _ = provider.notify_file_processed(file, text.as_deref().unwrap_or(""));
        }
        for (file, text) in selection {
            let _ = provider.notify_file_processed(file, text);
        }
    }
    Some(provider)
}

pub fn run_jssg(request: JssgRunRequest) -> Result<JssgRunOutcome, String> {
    if !request.script_path.is_file() {
        return Err(format!(
            "transform '{}' does not exist",
            request.script_path.display()
        ));
    }
    let language: CodemodLang = request
        .language
        .parse()
        .map_err(|e| format!("invalid language '{}': {e}", request.language))?;
    let script_dir = request
        .script_path
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let resolver = Arc::new(
        OxcResolver::new(script_dir.clone(), find_tsconfig(&script_dir))
            .map_err(|e| format!("cannot set up module resolution: {e}"))?,
    );
    let target = request.target.clone();

    let mut outcome = JssgRunOutcome::default();
    let mut selector_error = None;
    let selector = match block_on(extract_selector_with_quickjs(SelectorEngineOptions {
        script_path: &request.script_path,
        language,
        resolver: Arc::clone(&resolver),
        capabilities: request.capabilities.clone(),
        target_directory: Some(&target),
    })) {
        Ok(selector) => selector.map(Arc::from),
        Err(error) if is_initialization_failure(&error) => {
            return Err(format!("cannot initialize the transform: {error}"));
        }
        Err(error) => {
            selector_error = Some(error.to_string());
            None
        }
    };

    let config = CodemodExecutionConfig {
        pre_run_callback: None,
        progress_callback: Arc::new(request.progress.clone()),
        target_path: Some(target.clone()),
        base_path: request.base_path.clone(),
        include_globs: request.include.clone(),
        explicit_files: request.explicit_files.clone(),
        exclude_globs: request.exclude.clone(),
        dry_run: true,
        languages: Some(vec![request.language.clone()]),
        threads: request.threads,
        capabilities: request.capabilities.clone(),
    };

    let files = match &request.semantic {
        SemanticMode::Workspace(..) => config.collect_files(),
        _ => Vec::new(),
    };
    let semantic = semantic_provider(&request.semantic, &files, &target);

    // Every file's text goes through here, so a file changed more than once
    // (by its own transform, and by other files' `jssgTransform` calls) ends
    // up with all of the changes.
    let pending = PendingFiles::default();
    let renames = Mutex::new(BTreeMap::<PathBuf, PathBuf>::new());
    let failures = Mutex::new(Vec::<(PathBuf, String)>::new());
    let matched = Mutex::new(Vec::<PathBuf>::new());
    let unmodified = AtomicUsize::new(0);
    let skipped = AtomicUsize::new(0);
    let abort = AtomicBool::new(false);

    let recovered = AtomicUsize::new(0);
    let walk = config.execute(|file_path, _| {
        if !file_path.is_file() || abort.load(Ordering::SeqCst) {
            return;
        }
        if request
            .cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::SeqCst))
        {
            return;
        }
        let Ok((content, taken)) = pending.take(file_path) else {
            skipped.fetch_add(1, Ordering::SeqCst);
            return;
        };
        let relative = file_path
            .strip_prefix(&target)
            .unwrap_or(file_path)
            .to_string_lossy()
            .replace('\\', "/");
        let logs = Arc::new(Mutex::new(Vec::<JssgLog>::new()));
        let runtime_event_callback = request.on_log.as_ref().map(|_| {
            let logs = Arc::clone(&logs);
            let unit = Mutex::new(relative.clone());
            let relative = relative.clone();
            let callback: RuntimeEventCallback = Arc::new(move |event: RuntimeEvent| {
                if matches!(event.kind, RuntimeEventKind::Deprecated(_)) {
                    return;
                }
                if matches!(
                    event.kind,
                    RuntimeEventKind::SetCurrentUnit | RuntimeEventKind::Experimental(_)
                ) {
                    *unit.lock().unwrap() = format!("{relative} :: {}", event.message);
                    return;
                }
                let current = unit.lock().unwrap().clone();
                logs.lock().unwrap().push(JssgLog {
                    unit: current,
                    line: format_runtime_event(&event),
                    warning: event.kind == RuntimeEventKind::Warn,
                });
            });
            callback
        });
        let result = block_on(execute_codemod_with_quickjs(JssgExecutionOptions {
            script_path: &request.script_path,
            resolver: Arc::clone(&resolver),
            language,
            file_path,
            content: &content,
            selector_config: selector.clone(),
            params: Some(request.params.clone()),
            matrix_values: request.matrix.clone(),
            capabilities: request.capabilities.clone(),
            semantic_provider: semantic.clone(),
            llm_request_handler: None,
            runtime_event_callback,
            cancellation_flag: request.cancel.clone(),
            test_mode: false,
            dry_run: request.dry_run,
            target_directory: &target,
            pending_files: Some(pending.clone()),
        }));
        if let Some(on_log) = &request.on_log {
            let logs = std::mem::take(&mut *logs.lock().unwrap());
            if !logs.is_empty() {
                on_log(logs);
            }
        }
        match result {
            Ok(CodemodOutput {
                primary,
                secondary,
                data,
                recovered_syntax,
            }) => {
                if recovered_syntax {
                    recovered.fetch_add(1, Ordering::Relaxed);
                }
                if let (Some(on_data), Some(data)) = (&request.on_data, data) {
                    on_data(&relative, data);
                }
                match primary {
                    ExecutionResult::Modified(modified) => {
                        matched.lock().unwrap().push(file_path.to_path_buf());
                        taken.set(modified.content);
                        if let Some(to) = modified.rename_to {
                            renames
                                .lock()
                                .unwrap()
                                .insert(taken.path().to_path_buf(), to);
                        }
                    }
                    ExecutionResult::Unmodified => {
                        if selector.is_some() {
                            matched.lock().unwrap().push(file_path.to_path_buf());
                        }
                        unmodified.fetch_add(1, Ordering::SeqCst);
                    }
                    ExecutionResult::Skipped => {
                        skipped.fetch_add(1, Ordering::SeqCst);
                    }
                }
                // What `jssgTransform` made of other files is in `pending`;
                // only their renames are left to note.
                for change in secondary {
                    if let ExecutionResult::Modified(modified) = change.result {
                        if let Some(to) = modified.rename_to {
                            let path = change.path.canonicalize().unwrap_or(change.path);
                            renames.lock().unwrap().insert(path, to);
                        }
                    }
                }
            }
            Err(error) => {
                if is_initialization_failure(&error) {
                    abort.store(true, Ordering::SeqCst);
                }
                failures
                    .lock()
                    .unwrap()
                    .push((file_path.to_path_buf(), error.to_string()));
            }
        }
    });
    walk.map_err(|e| e.to_string())?;

    let mut renames = renames.into_inner().unwrap();
    for (path, original, content) in pending.changed() {
        outcome.changes.push(JssgFileChange {
            rename_to: renames.remove(&path),
            path,
            original: Some(original),
            content,
            deleted: false,
        });
    }
    // Files that were only renamed.
    for (path, to) in renames {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        outcome.changes.push(JssgFileChange {
            path,
            original: Some(text.clone()),
            content: text,
            rename_to: Some(to),
            deleted: false,
        });
    }
    outcome.changes.extend(
        pending
            .created()
            .into_iter()
            .map(|(path, content)| JssgFileChange {
                path,
                original: None,
                content,
                rename_to: None,
                deleted: false,
            }),
    );
    outcome.changes.sort_by(|a, b| a.path.cmp(&b.path));
    outcome.failures = failures.into_inner().unwrap();
    outcome.failures.sort();
    outcome.matched = matched.into_inner().unwrap();
    outcome.matched.sort();
    outcome.unmodified = unmodified.load(Ordering::SeqCst);
    outcome.skipped = skipped.load(Ordering::SeqCst);
    let recovered = recovered.load(Ordering::Relaxed);
    if recovered > 0 {
        outcome.warnings.push(format!(
            "{recovered} files had syntax errors; transformed with error recovery"
        ));
    }

    // Worth saying only when the transform then ran: with no file to run on
    // nothing was lost, and when it fails on the files their errors say why.
    if let Some(error) = selector_error {
        if !outcome.changes.is_empty() || outcome.unmodified > 0 {
            outcome
                .warnings
                .push(format!("cannot read the transform's selector: {error}"));
        }
    }

    if abort.load(Ordering::SeqCst) {
        let first = outcome
            .failures
            .first()
            .map(|(_, e)| e.clone())
            .unwrap_or_default();
        return Err(format!("the transform failed to start: {first}"));
    }
    Ok(outcome)
}

/// A runtime event as a log line: console output as written, otherwise
/// `[warn]` / `[progress]` with the event's metadata.
/// A `codemod/runtime` event or `console` line as a step log line.
pub fn format_runtime_event(event: &RuntimeEvent) -> String {
    match event.meta.as_deref() {
        Some("console") => return event.message.clone(),
        Some(codemod_sandbox::sandbox::runtime_module::NOTICE_META) => {
            return format!("[warn] {}", event.message)
        }
        _ => {}
    }
    let prefix = match event.kind {
        RuntimeEventKind::Warn => "[warn]",
        _ => "[progress]",
    };
    match &event.meta {
        Some(meta) => format!("{prefix} {} {meta}", event.message),
        None => format!("{prefix} {}", event.message),
    }
}

fn is_initialization_failure(error: &ExecutionError) -> bool {
    matches!(
        error,
        ExecutionError::Runtime {
            source: RuntimeError::InitializationFailed { .. }
        }
    )
}
