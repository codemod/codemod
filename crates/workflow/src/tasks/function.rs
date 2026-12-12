//! Function steps: `step(() => ...)` and `step(label, () => ...)`.
//!
//! The build extracts the function like a `forEachFile` callback. It runs
//! once, in its own isolate, where the clock and randomness are real and the
//! target can be read but nothing else reached (see `isolate`); its result
//! is recorded and replayed on resume.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use butterflow_core::jssg_runner::JssgFileChange;
use codemod_sandbox::sandbox::engine::ExecutionResult;
use codemod_sandbox::Worker;
use rquickjs::{async_with, CatchResultExt, Function, Module, Promise};
use serde::Deserialize;
use serde_json::Value;

use super::isolate::{self, module_name, StepIsolates};
use codemod_sandbox::commit::Committed;

use super::{block_on, changes, TaskContext, TaskOutcome};

#[derive(Deserialize)]
struct Request {
    callback: String,
    captures: Value,
}

#[derive(Deserialize)]
struct Outcome {
    ok: bool,
    #[serde(default)]
    result: Value,
    #[serde(default)]
    error: Option<String>,
}

pub(crate) fn run(task: &TaskContext<'_>, request: Value) -> Result<TaskOutcome, String> {
    let request: Request =
        serde_json::from_value(request).map_err(|e| format!("bad function step: {e}"))?;
    let called = call_with(task, &request.callback, &request.captures, None, true);
    if let Some(usage) = task.run.assess.take(task.position) {
        task.log(usage.describe());
    }
    task.run.assess.finish_step(task.position);
    let (result, changes, committed) = called?;
    let mut planned = changes::plan(task, &changes)?;
    planned.extend(super::merge::alone(
        "the step",
        committed,
        &super::merge::step_start(task),
    )?);
    changes::commit(task, &planned, task.run.dry_run)?;
    Ok(TaskOutcome::new(result))
}

/// Run an extracted function once, in its own isolate: with no arguments
/// (a function step), or with `args`, a JSON array (a shard function).
/// Gives its JSON result and the files it changed with `jssgTransform`.
pub(crate) fn call(
    task: &TaskContext<'_>,
    callback: &str,
    captures: &Value,
    args: Option<&Value>,
) -> Result<(Value, Vec<JssgFileChange>), String> {
    let (result, changes, committed) = call_with(task, callback, captures, args, false)?;
    if !committed.is_empty() {
        return Err(NO_COMMIT.to_string());
    }
    Ok((result, changes))
}

/// Where `commitChanges()` is not kept: shard functions and `dependencyGraph`
/// callbacks.
pub(crate) const NO_COMMIT: &str =
    "commitChanges() works in function steps, forEachFile callbacks and reducers, not in shard functions or dependencyGraph callbacks";

/// [`call`], where a function step (`assess`) may call `ask()`.
fn call_with(
    task: &TaskContext<'_>,
    callback: &str,
    captures: &Value,
    args: Option<&Value>,
    assess: bool,
) -> Result<(Value, Vec<JssgFileChange>, Vec<Committed>), String> {
    let module = task
        .run
        .callbacks
        .get(callback)
        .ok_or_else(|| format!("unknown function '{callback}'"))?;
    let captures = serde_json::to_string(captures).map_err(|e| e.to_string())?;
    let args = args.map(Value::to_string);
    let mut isolates = StepIsolates::new(task)?;
    if let Some(compat) = &mut isolates.compat {
        compat.workspace = !isolate::imported_analyses(module).is_empty();
    }
    // Lookups see the whole workspace, read when they ask.
    let mode = isolate::semantic_mode_for(task, module)?;
    isolates.semantic_provider = butterflow_core::jssg_runner::semantic_provider_for(
        &mode,
        &[],
        &task.run.target,
        crate::api_compat::resolves_modules_as_2_1(task.run.compat, module),
    );
    let options = isolates.worker_options(task, None);
    let name = module_name(task, callback);
    let workflow_path = task.run.workflow_path.clone();
    let registry = isolates.registry.clone();
    let assess = assess.then(|| crate::assess::AssessHandle::new(task));
    let cancel = Arc::clone(&task.cancel);

    let (json, failure, changes, committed, syntax_errors) = block_on(async move {
        let worker = isolate::start(options, registry, assess).await?;
        let sandbox = &worker;
        let json: Result<String, String> = async_with!(sandbox.context => |ctx| {
            let run = async {
                let declared = Module::declare(ctx.clone(), name.as_str(), module.as_str())?;
                crate::run::set_import_meta(&declared, &workflow_path)?;
                let (evaluated, promise) = declared.eval()?;
                isolate::unless_stopped(&ctx, &cancel, promise.into_future::<()>()).await?;
                let init: Function = evaluated.get("__init")?;
                init.call::<_, ()>((captures.as_str(), None::<&str>))?;
                let promise: Promise = match &args {
                    None => evaluated.get::<_, Function>("__runStep")?.call(())?,
                    Some(args) => evaluated.get::<_, Function>("__runCall")?.call((args.as_str(),))?,
                };
                // A promise nothing settles stops at the step's timeout or a cancel.
                isolate::unless_stopped(&ctx, &cancel, promise.into_future::<String>()).await
            };
            run.await.catch(&ctx).map_err(|e| e.to_string())
        })
        .await;
        let (failure, changes, committed) = side_effects(sandbox);
        let syntax_errors = worker.take_syntax_errors();
        // Clears timers the code left running, so the runtime can be freed.
        worker.shutdown(isolate::SHUTDOWN_GRACE).await;
        Ok::<_, String>((json?, failure, changes, committed, syntax_errors))
    })?;
    if let Some(line) = isolate::syntax_errors_line(&syntax_errors) {
        task.log(line);
    }
    // Out of memory, or the analysis failed part-way, even if the code
    // caught it: nothing it did is kept.
    if let Some(reason) = isolates.resource_failure() {
        return Err(format!("{reason}; nothing was written"));
    }

    let outcome: Outcome = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    if let Some(message) = failure {
        return Err(message);
    }
    if !outcome.ok {
        return Err(outcome
            .error
            .unwrap_or_else(|| "the function failed".to_string()));
    }
    Ok((outcome.result, changes, committed))
}

/// What a step's isolate did besides returning: a failure it reported with
/// `failStep`, the files it changed with `jssgTransform`, renames
/// included, and what it committed. Shared by function steps and
/// `dependencyGraph` callbacks.
pub(crate) fn side_effects(
    sandbox: &Worker,
) -> (Option<String>, Vec<JssgFileChange>, Vec<Committed>) {
    let effects = sandbox.take_side_effects();
    let committed = effects.committed;
    let failure = effects.failure.map(|failure| failure.message);
    let mut renames: HashMap<PathBuf, PathBuf> = effects
        .other_files
        .into_iter()
        .filter_map(|change| match change.result {
            ExecutionResult::Modified(modified) => {
                let path = change.path.canonicalize().unwrap_or(change.path);
                modified.rename_to.map(|to| (path, to))
            }
            _ => None,
        })
        .collect();
    let mut changes: Vec<JssgFileChange> = sandbox
        .changed_files()
        .into_iter()
        .map(|(path, original, content)| JssgFileChange {
            rename_to: renames.remove(&path),
            path,
            original: Some(original),
            content,
            deleted: false,
        })
        .collect();
    // Files a 1.x transform deleted with `fs.unlinkSync`.
    for (path, original) in sandbox
        .pending_files()
        .map(|pending| pending.deleted())
        .unwrap_or_default()
    {
        renames.remove(&path);
        changes.push(JssgFileChange {
            path,
            original: Some(original),
            content: String::new(),
            rename_to: None,
            deleted: true,
        });
    }
    // Files only renamed: their text as the step found it (in a dry run,
    // as earlier steps left it).
    for (path, to) in renames {
        let text = match sandbox.pending_files() {
            Some(pending) => pending.take(&path).map(|(text, _)| text).ok(),
            None => std::fs::read_to_string(&path).ok(),
        };
        if let Some(text) = text {
            changes.push(JssgFileChange {
                path,
                original: Some(text.clone()),
                content: text,
                rename_to: Some(to),
                deleted: false,
            });
        }
    }
    changes.extend(created_files(sandbox));
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    (failure, changes, committed)
}

pub(crate) fn created_files(sandbox: &Worker) -> Vec<JssgFileChange> {
    sandbox
        .pending_files()
        .into_iter()
        .flat_map(|pending| pending.created())
        .map(|(path, content)| JssgFileChange {
            path,
            original: None,
            content,
            rename_to: None,
            deleted: false,
        })
        .collect()
}
