//! Run a `forEachFile` callback kept in its own file (the file's default
//! export, `(file) => ...`) on one file, outside a workflow: what
//! `codemod jssg test --callback` tests. The callback runs as a
//! `forEachFile` step runs it, in an isolate with the same modules, the same
//! `file` object and the same `parse(file)`; what it did through `file`
//! (`write`, `rename`, `delete`) or committed to that file is returned, not
//! written. As in a
//! workflow, it has no network, processes or other writes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use codemod_sandbox::commit::{apply_resolved, Committed};
use codemod_sandbox::sandbox::engine::PendingFiles;
use codemod_sandbox::sandbox::resolvers::OxcResolver;
use codemod_sandbox::sandbox::runtime_module::RuntimeEventCallback;
use codemod_sandbox::{SemanticProvider, WorkerOptions};
use rquickjs::{async_with, CatchResultExt, Function, Module, Promise};
use serde_json::Value;

use crate::tasks::for_each_file::{Effect, FileOutcome};
use crate::tasks::{changes, isolate};

/// One file to run a callback file on.
pub struct CallbackFileRequest {
    /// The callback's file.
    pub callback: PathBuf,
    /// Resolves the callback file's imports.
    pub resolver: Arc<OxcResolver>,
    /// The directory the file's path is relative to (a run's target).
    pub target: PathBuf,
    /// The file's path from `target`, with `/`: what `file.path` is.
    pub path: String,
    pub text: String,
    /// `file.language`, and the language `parse(file)` uses.
    pub language: Option<String>,
    /// Semantic analysis for roots `parse(file)` makes.
    pub semantic_provider: Option<Arc<dyn SemanticProvider>>,
    /// Receives `console` output and `codemod/runtime` events.
    pub runtime_event_callback: Option<RuntimeEventCallback>,
}

/// What the callback did to the file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CallbackFileRun {
    /// The text the file was last written with.
    pub written: Option<String>,
    /// Where the file was renamed to, from the target.
    pub renamed: Option<String>,
    pub deleted: bool,
    /// What the callback returned; `None` when it returned nothing.
    pub output: Option<Value>,
}

/// Run the callback file's default export on one file. An error is a
/// callback that could not be loaded, threw, or failed the file with
/// `codemod/runtime`.
pub async fn run_callback_file(request: CallbackFileRequest) -> Result<CallbackFileRun, String> {
    let CallbackFileRequest {
        callback,
        resolver,
        target,
        path,
        text,
        language,
        semantic_provider,
        runtime_event_callback,
    } = request;
    // Imports resolve from the module's name: it must be absolute.
    let callback = dunce::canonicalize(&callback)
        .map_err(|e| format!("cannot read {}: {e}", callback.display()))?;
    let dir = callback.parent().unwrap_or(Path::new("."));
    let file_name = callback
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{} is not a file", callback.display()))?;
    let module = callback_module(&file_name)?;
    // Named after the callback file, so never the same module as it.
    let name = dir
        .join(format!("{file_name}.__codemod_callback.js"))
        .to_string_lossy()
        .into_owned();

    let options = WorkerOptions {
        capabilities: HashSet::new(),
        resolver,
        modules: isolate::isolate_modules(),
        codemod_modules: isolate::isolate_codemod_modules(false),
        llm_request_handler: None,
        runtime_event_callback,
        cancel: Arc::new(AtomicBool::new(false)),
        dry_run: false,
        target_directory: target.clone(),
        default_language: language.clone(),
        semantic_provider,
        // The file's text as the callback found it, for `commitChanges()`.
        // The file may not be on disk, so nothing canonicalizes the path a
        // commit asks for: match it under the target as given and as resolved
        // (`/var` is `/private/var` on macOS).
        pending_files: Some({
            let mut file = vec![target.join(&path), dunce::simplified(&target).join(&path)];
            if let Ok(resolved) = dunce::canonicalize(&target) {
                file.push(resolved.join(&path));
            }
            let base = text.clone();
            PendingFiles::with_base(move |asked| {
                file.iter()
                    .any(|file| file == asked)
                    .then(|| Ok(base.clone()))
            })
        }),
        legacy_fs: false,
        compat_entry: None,
        compat: None,
        heap_budget: None,
    };
    let worker = isolate::start(options, None, None).await?;
    let sandbox = &worker;
    let (path_in, text_in) = (path.clone(), text.clone());
    let outcome: Result<FileOutcome, String> = async_with!(sandbox.context => |ctx| {
        let setup = async {
            let declared = Module::declare(ctx.clone(), name.as_str(), module.as_str())?;
            crate::run::set_import_meta(&declared, &callback)?;
            let (evaluated, promise) = declared.eval()?;
            promise.into_future::<()>().await?;
            let init: Function = evaluated.get("__init")?;
            init.call::<_, ()>(("{}", language.as_deref()))?;
            evaluated.get::<_, Function>("__runBatch")
        };
        let run_batch = setup
            .await
            .catch(&ctx)
            .map_err(|e| format!("could not load the callback: {e}"))?;
        let settled = async {
            let promise: Promise = run_batch.call((vec![path_in.as_str()], vec![text_in.as_str()]))?;
            promise.into_future::<String>().await
        };
        let json = settled.await.catch(&ctx).map_err(|e| e.to_string())?;
        let outcomes: Vec<FileOutcome> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        outcomes
            .into_iter()
            .next()
            .ok_or_else(|| "the callback gave no outcome".to_string())
    })
    .await;
    let effects = worker.take_side_effects();
    worker.shutdown(SHUTDOWN_GRACE).await;

    let outcome = outcome?;
    if !outcome.ok {
        return Err(outcome
            .error
            .unwrap_or_else(|| "the callback failed".to_string()));
    }
    if let Some(failure) = effects.failure {
        return Err(failure.message);
    }
    if !effects.other_files.is_empty() {
        return Err("a 1.x transform changed other files with jssgTransform, which a callback test does not keep: test the transform itself with codemod jssg test".to_string());
    }
    let committed = own_commits(&path, &text, effects.committed)?;
    let mut run = CallbackFileRun {
        output: outcome.has_output.then_some(outcome.output),
        ..CallbackFileRun::default()
    };
    for effect in outcome.effects {
        match effect {
            Effect::Write { text } => run.written = Some(text),
            Effect::Rename { to } => {
                run.renamed = Some(changes::normalize(&to).ok_or_else(|| {
                    format!("cannot rename to '{to}': the path must be relative and stay inside the target")
                })?);
            }
            Effect::Delete => run.deleted = true,
        }
    }
    if let Some(committed) = committed {
        if run.written.is_some() {
            return Err(format!(
                "the callback both wrote {path} with file.write and committed edits to it; a workflow fails that callback"
            ));
        }
        run.written = Some(committed);
    }
    Ok(run)
}

/// The file's text with what `commitChanges()` kept for it applied: `None` when
/// nothing was committed. A callback test keeps no other file, so a commit
/// that touches one is an error.
fn own_commits(
    path: &str,
    text: &str,
    committed: Vec<Committed>,
) -> Result<Option<String>, String> {
    let mut edits = Vec::new();
    for change in committed {
        match change {
            Committed::Edits { path: file, edits: resolved, .. } if file == path => {
                edits.extend(resolved);
            }
            other => {
                return Err(format!(
                    "the callback committed a change to {} that a callback test does not keep: only edits to the file under test are kept; test the whole workflow with codemod workflow test",
                    other.path()
                ))
            }
        }
    }
    if edits.is_empty() {
        return Ok(None);
    }
    // Separate commitChanges() calls each checked their own edits; together they
    // must still not overlap, as the workflow's merge requires.
    edits.sort_by_key(|edit| (edit.start, edit.end));
    if let Some(pair) = edits.windows(2).find(|pair| pair[1].start < pair[0].end) {
        return Err(format!(
            "{path}: two commitChanges() calls edit overlapping text, at {}..{} and {}..{}",
            pair[0].start, pair[0].end, pair[1].start, pair[1].end
        ));
    }
    Ok(Some(apply_resolved(text, &edits).text))
}

/// How long the worker waits, once the callback is done, for work it left
/// running.
const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(2);

/// The module the build extracts for an imported callback, importing
/// `file_name` from its own directory, with a clear error when the file's
/// default export is not a function.
fn callback_module(file_name: &str) -> Result<String, String> {
    let specifier = format!("./{file_name}");
    let module = format!(
        "import __imported from {specifier:?};\n\
         const __make = ({{  }}) => {{\n\
         \x20 if (typeof __imported !== \"function\") {{\n\
         \x20   throw new TypeError({message:?} + typeof __imported);\n\
         \x20 }}\n\
         \x20 return __imported;\n\
         }};\n{prelude}",
        message = format!(
            "{file_name} must default-export a forEachFile callback, (file) => ...; its default export is a "
        ),
        prelude = crate::js::CALLBACK_PRELUDE_TS,
    );
    crate::build::strip_types("callback.ts", &module, true)
}

#[cfg(test)]
mod tests {
    use super::callback_module;

    #[test]
    fn the_module_imports_the_callback_from_its_directory() {
        let module = callback_module("migrate.ts").unwrap();
        assert!(module.contains("from \"./migrate.ts\""), "{module}");
        assert!(module.contains("export function __runBatch"), "{module}");
    }
}
