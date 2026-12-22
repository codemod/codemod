//! `forEachFile` executor: selects files, runs the extracted callback on a
//! pool of threads, each with one sandbox worker (the JSSG runtime), and
//! commits the recorded file effects in one go.
//!
//! Callbacks may be async. Each worker keeps up to `concurrency` files in
//! flight, so callbacks that wait on the network overlap.
//!
//! Selecting only walks the target: each worker reads its files as it gets
//! to them, and keeps a file's text only when the callback changed the file
//! (the commit needs it to check the file did not change on disk meanwhile,
//! and for the diff).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use butterflow_core::execution::{self, language_globs};
use butterflow_core::jssg_runner::{JssgFileChange, SemanticMode, SemanticWalk};
use butterflow_state::run_store::FileCount;
use codemod_deps::Registry;
use codemod_sandbox::commit::Committed;
use codemod_sandbox::sandbox::engine::{
    ExecutionResult, FileChange, JssgTransformGate, ModifiedResult, PendingFiles, TakenFile,
};
use codemod_sandbox::sandbox::resolvers::OxcResolver;
use codemod_sandbox::WorkerOptions;
use rquickjs::{async_with, CatchResultExt, Ctx, Exception, Function, Module, Object, Promise};
use serde::Deserialize;
use serde_json::{json, Value};

use super::changes::{self, Change, PlannedChange};
use super::isolate::{self, module_name, StepIsolates};
use super::merge;
use super::overlay::Overlay;
use super::reduce::{self, FinishOnDrop, Fold, InOrder, Reduce, Reduction};
use super::v1_host::{self, V1Host};
use super::{block_on, parallel_map, TaskContext, TaskError, TaskOutcome, TaskResult};
use crate::run::RunContext;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Selector {
    /// The globs to pick files by. `None`: the language's files; an empty
    /// list picks none.
    #[serde(default)]
    pub include: Option<Vec<String>>,
    #[serde(default)]
    pub exclude: Vec<String>,
    pub language: Option<String>,
    pub containing: Option<String>,
    /// Files each worker keeps in flight; more than one only helps callbacks
    /// that wait (network, `codemod/llm`).
    pub concurrency: Option<usize>,
    /// Gone in 2.1: lookups always see the workspace. Accepted, ignored,
    /// and warned about with where each setting moved.
    #[serde(rename = "semanticAnalysis")]
    pub semantic_analysis: Option<Value>,
    /// Which files a lookup that needs the whole workspace (references of
    /// an export, callers, importers) reads: `"workspace"` (the default)
    /// or `"selection"`, the step's files and what lookups resolve to.
    #[serde(rename = "semanticScope")]
    pub semantic_scope: Option<String>,
    /// Capabilities the callback needs besides the run's (`fs`, `fetch`,
    /// `child_process`).
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub(crate) enum Effect {
    Write { text: String },
    Rename { to: String },
    Delete,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FileOutcome {
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub output: Value,
    #[serde(default)]
    pub has_output: bool,
    #[serde(default)]
    pub recovered_syntax: bool,
    /// What `commitChanges()` kept while the callback ran (with `batch`, while
    /// its batch ran).
    #[serde(skip)]
    pub committed: Vec<Committed>,
    /// With `concurrency`, the batch whose callbacks share one `committed`:
    /// they merge, and fail, together.
    #[serde(skip)]
    pub batch: Option<usize>,
    /// The files `files.create()` staged while the callback ran (with
    /// `created_batch`, while its batch ran).
    #[serde(skip)]
    pub created: Vec<PathBuf>,
    /// With `concurrency`, the batch whose callbacks share one `created`:
    /// they are kept, and fail, together.
    #[serde(skip)]
    pub created_batch: Option<usize>,
}

/// One file's outcome in a batch (`__runBatch` in js/callback_prelude.ts).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchOutcome {
    #[serde(flatten)]
    outcome: FileOutcome,
    /// The entries of the batch's commits this callback made before its
    /// first `await`, when no other callback can have.
    #[serde(default)]
    commit_ranges: Vec<(usize, usize)>,
}

#[derive(Deserialize)]
struct Request {
    #[serde(default)]
    selector: Selector,
    callback: String,
    captures: Value,
    /// `forEachFile(selector, callback, reducer, initial)`: fold the
    /// outputs into one value instead of listing them.
    #[serde(default)]
    reduce: Option<Reduce>,
}

pub(crate) fn run(task: &TaskContext<'_>, request: Value) -> TaskResult {
    let request: Request =
        serde_json::from_value(request).map_err(|e| format!("bad forEachFile task: {e}"))?;
    let run = task.run;
    let (selector, files) = select_paths(run, request.selector)?;
    let Ran {
        outcomes,
        mut other_changes,
        reduced,
        v1,
        mut syntax_errors,
    } = run_callback(
        task,
        &request.callback,
        &request.captures,
        &selector,
        &files,
        request.reduce.as_ref(),
        true,
    )
    .map_err(|message| hard_file_failure(message, files.len()))?;
    let assessed = run.assess.take(task.position);
    run.assess.finish_step(task.position);
    if let Some(usage) = &assessed {
        task.log(usage.describe());
    }

    let mut total = 0;
    // Files the callback ran on, for the run summary's unmodified count.
    let mut ran: Vec<String> = Vec::new();
    let mut not_text = Vec::new();
    let mut failures: Vec<(String, String)> = Vec::new();
    let mut planned = Vec::new();
    // What each callback (or batch) committed, merged below; and its files,
    // with their outputs.
    let mut units: Vec<merge::Unit> = Vec::new();
    // Each callback's change to its own file, by unit. Only those that a
    // commit also touches go through the merge: the rest would come out as
    // they went in, after holding a second copy of every rewritten file.
    let mut own: Vec<(usize, PlannedChange)> = Vec::new();
    let mut unit_files: Vec<Vec<usize>> = Vec::new();
    let mut batches: std::collections::HashMap<usize, usize> = Default::default();
    // The files each unit created, which go when it fails.
    let mut created_by: Vec<(usize, PathBuf)> = Vec::new();
    let mut sharing_created: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut rejected: BTreeMap<usize, String> = BTreeMap::new();
    let mut entries: Vec<(String, Option<Value>)> = Vec::new();
    // Where `file.rename` moves each file: two to one path fail the whole
    // step, as they did before `commitChanges()`.
    let mut renamed_to: std::collections::HashMap<String, String> = Default::default();
    for (Selected { path, .. }, outcome) in files.into_iter().zip(outcomes) {
        let outcome = outcome.unwrap_or_else(|| Err("the file was not processed".to_string()));
        if matches!(outcome, Ok(Done::Skipped)) {
            continue;
        }
        if let Ok(Done::NotText(error)) = outcome {
            not_text.push((path, error));
            continue;
        }
        total += 1;
        match outcome {
            Ok(Done::Skipped | Done::NotText(_)) => {}
            Err(error) => failures.push((path, error)),
            Ok(Done::Ran { outcome, original }) => {
                let outcome = *outcome;
                if outcome.recovered_syntax {
                    syntax_errors.insert(path.clone());
                }
                // A file the callback left alone is not part of the commit, so
                // steps over other files may change it meanwhile.
                ran.push(path.clone());
                let mut new_unit = |label: String| {
                    units.push(merge::Unit {
                        label,
                        changes: Vec::new(),
                    });
                    unit_files.push(Vec::new());
                    units.len() - 1
                };
                let unit = match outcome.batch {
                    Some(batch) => *batches
                        .entry(batch)
                        .or_insert_with(|| new_unit(format!("the batch of callbacks with {path}"))),
                    None => new_unit(format!("the callback for {path}")),
                };
                let creates = !outcome.created.is_empty() || outcome.created_batch.is_some();
                created_by.extend(outcome.created.into_iter().map(|file| (unit, file)));
                if let Some(batch) = outcome.created_batch {
                    sharing_created.entry(batch).or_default().push(unit);
                }
                let plan = match original {
                    None => None,
                    Some(original) => match fold(path.clone(), original, outcome.effects) {
                        Ok(Some(plan)) => {
                            if let Change::Move { to, .. } = &plan.change {
                                if let Some(other) = renamed_to.insert(to.clone(), path.clone()) {
                                    return Err(format!(
                                        "conflicting changes: '{other}' and '{path}' are both renamed to '{to}'"
                                    )
                                    .into());
                                }
                            }
                            Some(plan)
                        }
                        Ok(None) => None,
                        Err(error) => {
                            failures.push((path, error));
                            if creates {
                                rejected
                                    .entry(unit)
                                    .or_insert_with(|| BATCH_CREATE.to_string());
                            }
                            continue;
                        }
                    },
                };
                units[unit].changes.extend(outcome.committed);
                own.extend(plan.map(|plan| (unit, plan)));
                unit_files[unit].push(entries.len());
                entries.push((path, outcome.has_output.then_some(outcome.output)));
            }
        }
    }

    if task.canceled() {
        return Err(TaskError::Canceled);
    }
    // A reducer that failed fails the step before anything is written; the
    // files left when it stopped are not failures of their own.
    let reduced = reduced.transpose()?;
    let reducer = reduced.as_ref().map(|_| units.len());
    let reduced = if let Some((value, created, committed)) = reduced {
        planned.extend(changes::plan(task, &created)?);
        units.push(merge::Unit {
            label: "the reducer".to_string(),
            changes: committed,
        });
        Some(value)
    } else {
        None
    };
    let links = merge::Links {
        failed: rejected,
        together: sharing_created.into_values().collect(),
        because: BATCH_CREATE,
    };
    let merged = merge_own_files(task, &mut units, own, &links);
    // A callback that failed creates none of its files.
    let not_created: std::collections::HashSet<PathBuf> = created_by
        .into_iter()
        .filter(|(unit, _)| merged.failed.contains_key(unit))
        .map(|(_, file)| file)
        .collect();
    other_changes.retain(|change| change.original.is_some() || !not_created.contains(&change.path));
    let mut failed_entries = std::collections::HashSet::new();
    for (&unit, error) in &merged.failed {
        if Some(unit) == reducer {
            return Err(format!("the reducer's commit failed: {error}").into());
        }
        for &entry in &unit_files[unit] {
            failed_entries.insert(entry);
            failures.push((entries[entry].0.clone(), error.clone()));
        }
    }
    planned.extend(merged.planned);
    let outputs: Vec<Value> = entries
        .into_iter()
        .enumerate()
        .filter(|(entry, _)| !failed_entries.contains(entry))
        .filter_map(|(_, (_, output))| output)
        .collect();
    let syntax_errors: Vec<String> = syntax_errors.into_iter().collect();
    if let Some(line) = isolate::syntax_errors_line(&syntax_errors) {
        task.log(line);
    }
    if !not_text.is_empty() {
        const NAMED: usize = 5;
        let more = not_text.len().saturating_sub(NAMED);
        task.log(format!(
            "left out {} {} that {} not UTF-8 text: {}{}",
            not_text.len(),
            if not_text.len() == 1 { "file" } else { "files" },
            if not_text.len() == 1 { "is" } else { "are" },
            not_text[..not_text.len().min(NAMED)]
                .iter()
                .map(|(path, _)| path.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            }
        ));
    }
    task.log_failures(&failures);
    if let Some((path, error)) = failures.first().filter(|_| failures.len() == total) {
        return Err(hard_file_failure(
            format!("the callback failed on every file; first error: {path}: {error}"),
            total,
        ));
    }
    planned.extend(changes::plan(task, &other_changes)?);
    let changes = changes::commit(task, &planned, run.dry_run)?;
    // A file can change through the callback or, for 1.x transforms, through
    // the step's other changes: unmodified are those the commit left alone.
    let changed: std::collections::HashSet<&str> = ["written", "deleted"]
        .iter()
        .filter_map(|kind| changes[*kind].as_array())
        .flatten()
        .filter_map(Value::as_str)
        .chain(
            changes["renamed"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|rename| rename["from"].as_str()),
        )
        .collect();
    let failed_paths: std::collections::HashSet<&str> =
        failures.iter().map(|(path, _)| path.as_str()).collect();
    run.services.summary.add_unmodified(
        ran.iter()
            .filter(|path| {
                !changed.contains(path.as_str()) && !failed_paths.contains(path.as_str())
            })
            .count(),
    );
    let failed = failures.len();
    let failures: Vec<Value> = failures
        .into_iter()
        .map(|(path, error)| json!({ "path": path, "error": error }))
        .collect();
    let mut result = match reduced {
        Some(reduced) => json!({
            "reduced": reduced,
            "changes": changes,
            "failures": failures,
        }),
        None => json!({
            "outputs": outputs,
            "changes": changes,
            "failures": failures,
        }),
    };
    if !not_text.is_empty() {
        result["unreadable"] = Value::Array(
            not_text
                .into_iter()
                .map(|(path, error)| json!({ "path": path, "error": error }))
                .collect(),
        );
    }
    if let Some(usage) = assessed {
        result["assessed"] = json!(usage);
    }
    // Codemod 1.x compatibility: the state the step's transforms set and
    // what they counted, which the translated workflow takes from here.
    if let Some(v1) = v1 {
        result["v1"] = v1;
    }
    Ok(TaskOutcome::new(result).with_failures(failed, total))
}

/// The end of a `forEachFile` step, for every host: what the callbacks
/// committed (`units`, by callback or batch) merged with each callback's
/// change to its own file (`own`, by unit). Gives one change per file and
/// the units that failed (`links` has more reasons to), with why; a failed
/// unit's own-file change is left out with its commits.
///
/// Only the own-file changes that can meet another unit's go through the
/// merge: the rest would come out as they went in, after holding a second
/// copy of every rewritten file.
pub(crate) fn merge_own_files(
    task: &TaskContext<'_>,
    units: &mut [merge::Unit],
    own: Vec<(usize, PlannedChange)>,
    links: &merge::Links,
) -> merge::Merged {
    let committed_paths: std::collections::HashSet<String> = units
        .iter()
        .flat_map(|unit| &unit.changes)
        .flat_map(|change| {
            let to = match change {
                Committed::Move { to, .. } => Some(to.clone()),
                _ => None,
            };
            std::iter::once(change.path().to_string()).chain(to)
        })
        .collect();
    // `file.delete()` in one callback and `file.rename()` onto that path in
    // another go through the merge too, where they clash as a `deleteFile()`
    // and a replacement do: alone, the commit below took the delete as
    // making room for the rename, and the deleted file's text was replaced
    // by the renamed one's, with no failure.
    let direct_deletes: std::collections::HashSet<&str> = own
        .iter()
        .filter(|(_, plan)| matches!(plan.change, Change::Delete))
        .map(|(_, plan)| plan.path.as_str())
        .collect();
    let replaced: std::collections::HashSet<String> = own
        .iter()
        .filter_map(|(_, plan)| match &plan.change {
            Change::Move { to, .. } if direct_deletes.contains(to.as_str()) => Some(to.clone()),
            _ => None,
        })
        .collect();
    let mut alone = Vec::new();
    for (unit, plan) in own {
        let moved_to = match &plan.change {
            Change::Move { to, .. } => Some(to.as_str()),
            _ => None,
        };
        if committed_paths.contains(&plan.path)
            || moved_to.is_some_and(|to| committed_paths.contains(to))
            || (matches!(plan.change, Change::Delete) && replaced.contains(&plan.path))
            || moved_to.is_some_and(|to| replaced.contains(to))
        {
            units[unit].changes.extend(merge::own_file(plan));
        } else {
            alone.push((unit, plan));
        }
    }
    let mut merged = merge::merge_linked(units, &merge::step_start(task), links);
    let alone: Vec<PlannedChange> = alone
        .into_iter()
        .filter(|(unit, _)| !merged.failed.contains_key(unit))
        .map(|(_, plan)| plan)
        .collect();
    merged.planned.extend(alone);
    merged
}

/// Give a batch's callbacks what they committed: one callback gets its
/// own. Several (with `concurrency`) can't be told apart, so they share it,
/// and a callback of theirs that failed keeps any of it from the others.
fn attach_commits(
    outcomes: &mut [Result<FileOutcome, String>],
    committed: Vec<Committed>,
    batch: usize,
) {
    if committed.is_empty() {
        return;
    }
    match outcomes {
        [Ok(outcome)] => outcome.committed = committed,
        [Err(_)] => {}
        batch_outcomes if batch_outcomes.iter().any(Result::is_err) => {
            for outcome in batch_outcomes.iter_mut().filter(|o| o.is_ok()) {
                *outcome = Err(BATCH_COMMIT.to_string());
            }
        }
        batch_outcomes => {
            for outcome in batch_outcomes.iter_mut().flatten() {
                outcome.batch = Some(batch);
            }
            if let Some(Ok(first)) = batch_outcomes.first_mut() {
                first.committed = committed;
            }
        }
    }
}

/// Give a batch's callbacks the files they created: each its own when they
/// ran one at a time (`each`), else they share them. (When one of a batch
/// that created files failed, all of them have already.)
fn attach_created(
    outcomes: &mut [Result<FileOutcome, String>],
    created: Vec<PathBuf>,
    each: Option<Vec<Vec<PathBuf>>>,
    batch: usize,
) {
    if created.is_empty() {
        return;
    }
    if let Some(each) = each {
        for (outcome, own) in outcomes.iter_mut().zip(each) {
            if let Ok(outcome) = outcome {
                outcome.created = own;
            }
        }
        return;
    }
    if outcomes.len() > 1 {
        for outcome in outcomes.iter_mut().flatten() {
            outcome.created_batch = Some(batch);
        }
    }
    if let Some(Ok(first)) = outcomes.first_mut() {
        first.created = created;
    }
}

/// A batch's commits split by the callback that made each, from the ranges
/// of them each callback made before its first `await`; or all of them
/// back when one isn't any callback's (made after an `await`, while the
/// others may have been running too).
fn split_commits(
    ranges: &[Vec<(usize, usize)>],
    committed: Vec<Committed>,
) -> Result<Vec<Vec<Committed>>, Vec<Committed>> {
    let mut owners: Vec<Option<usize>> = vec![None; committed.len()];
    for (callback, ranges) in ranges.iter().enumerate() {
        for &(start, end) in ranges {
            if start > end || end > committed.len() {
                return Err(committed);
            }
            for owner in &mut owners[start..end] {
                if owner.replace(callback).is_some() {
                    return Err(committed);
                }
            }
        }
    }
    if owners.iter().any(Option::is_none) {
        return Err(committed);
    }
    let mut each: Vec<Vec<Committed>> = ranges.iter().map(|_| Vec::new()).collect();
    for (owner, change) in owners.into_iter().zip(committed) {
        each[owner.expect("checked above")].push(change);
    }
    Ok(each)
}

/// Whether `committed` deletes a file and puts one at its path (creates it,
/// or moves another file onto it). From one callback that replaces the
/// file; from two, one of them is lost, which the merge can tell only when
/// each callback's commits are its own.
fn replaces_a_file(committed: &[Committed]) -> bool {
    let deleted: std::collections::HashSet<&str> = committed
        .iter()
        .filter_map(|change| match change {
            Committed::Delete { path, .. } => Some(path.as_str()),
            _ => None,
        })
        .collect();
    committed.iter().any(|change| match change {
        Committed::Create { path, .. } => deleted.contains(path.as_str()),
        Committed::Move { to, .. } => deleted.contains(to.as_str()),
        _ => false,
    })
}

/// [`replaces_a_file`] for the callbacks' own files: whether one of a
/// batch's callbacks deletes its file (`file.delete()`) and another renames
/// its file onto that path (`file.rename()`).
fn renames_onto_a_deleted_file(paths: &[&str], outcomes: &[Result<FileOutcome, String>]) -> bool {
    let mut deleted = std::collections::HashSet::new();
    let mut renamed_to = Vec::new();
    for (path, outcome) in paths.iter().zip(outcomes) {
        let Ok(outcome) = outcome else { continue };
        // As `fold` reads them: a delete wins, else the last rename counts.
        if outcome
            .effects
            .iter()
            .any(|effect| matches!(effect, Effect::Delete))
        {
            deleted.insert(path.to_string());
        } else if let Some(Effect::Rename { to }) = outcome
            .effects
            .iter()
            .rev()
            .find(|effect| matches!(effect, Effect::Rename { .. }))
        {
            renamed_to.extend(changes::normalize(to));
        }
    }
    renamed_to.iter().any(|to| deleted.contains(to))
}

/// Whether the order of `committed` (one `commitChanges()` call's changes
/// to one file per entry) could change what the merge writes: two entries
/// edit one file at the same place, both inserting or both replacing. The
/// merge keeps those in the order given.
fn order_matters(committed: &[Committed]) -> bool {
    let mut seen: std::collections::HashMap<(&str, usize, bool), usize> = Default::default();
    for (entry, change) in committed.iter().enumerate() {
        let Committed::Edits { path, edits, .. } = change else {
            continue;
        };
        for edit in edits {
            let key = (path.as_str(), edit.start, edit.end > edit.start);
            if *seen.entry(key).or_insert(entry) != entry {
                return true;
            }
        }
    }
    false
}

const BATCH_COMMIT: &str = "a callback in the batch failed; with `concurrency`, the batch's commitChanges() calls are kept together or not at all, so none were kept";

const BATCH_CREATE: &str = "a callback in the batch failed; no files.create() changes were kept";

fn hard_file_failure(message: String, total: usize) -> TaskError {
    TaskError::FailedFiles {
        message: if total > 0 {
            format!("{}: {message}", super::failed_files(total, total))
        } else {
            message
        },
        files: FileCount {
            failed: total,
            total,
        },
    }
}

/// What became of one selected file.
enum Done {
    /// Without the selector's `containing` text: not one of the step's files.
    Skipped,
    /// Not UTF-8 text (or unreadable): left out, and named in the step's log.
    NotText(String),
    /// The callback ran. `original` is the text it was given, kept only when
    /// it asked for changes. With a reducer, its output went to the fold.
    Ran {
        outcome: Box<FileOutcome>,
        original: Option<String>,
    },
}

/// What a step's callbacks did.
struct Ran {
    /// What became of each of the step's files, in their order (`None` for
    /// a file the callback did not get to).
    outcomes: Vec<Option<Result<Done, String>>>,
    /// The files jssg transforms changed through the step's unwritten files
    /// (see [`OtherFiles`]).
    other_changes: Vec<JssgFileChange>,
    /// With a reducer: the folded outputs, or why the fold failed.
    reduced: Option<Result<Reduction, String>>,
    /// In a run of a workflow.yaml: what its 1.x transforms set and counted
    /// (see [`V1Host::finish`]).
    v1: Option<Value>,
    /// The files parsed with syntax errors (see [`OtherFiles::syntax_errors`]).
    syntax_errors: BTreeSet<String>,
}

/// The semantic analysis of a `forEachFile` step over `files` (as the walk
/// found them). With `up_front` (code that asks about the workspace), a
/// workspace analysis gets the step's files at once; otherwise it reads
/// them only if a lookup asks. `resolution_2_1`: resolve modules as 2.1
/// did (see [`crate::api_compat::resolves_modules_as_2_1`]).
///
/// With `semanticScope: "selection"`, whole-workspace lookups search the
/// step's final selection and nothing else: `files` less those without
/// `containing`, each with its current text (in a dry run, what earlier
/// steps left). Both hosts call this with the files the walk found, so they
/// answer alike. A dry run's other pending edits are told about too, for a
/// lookup that resolves into them, as their text is on disk in a real run;
/// they are never searched.
pub(crate) fn step_provider(
    task: &TaskContext<'_>,
    mode: &SemanticMode,
    files: &[PathBuf],
    containing: Option<&str>,
    up_front: bool,
    resolution_2_1: bool,
) -> Option<Arc<dyn codemod_sandbox::SemanticProvider>> {
    let canonical = |file: &PathBuf| file.canonicalize().unwrap_or_else(|_| file.clone());
    if let SemanticMode::Workspace(_, _, SemanticWalk::Selection) = mode {
        let pending: std::collections::HashMap<PathBuf, Option<String>> = task
            .run
            .overlay
            .iter()
            .flat_map(|overlay| overlay.snapshot())
            .map(|(path, text)| (canonical(&path), text))
            .collect();
        let texts = parallel_map(files, |file| {
            let file = canonical(file);
            let text = match pending.get(&file) {
                Some(written) => written.clone()?,
                None => fs::read_to_string(&file).ok()?,
            };
            containing
                .is_none_or(|needle| text.contains(needle))
                .then_some((file, text))
        });
        let selection: Vec<(PathBuf, String)> = texts.into_iter().flatten().collect();
        let others: Vec<(PathBuf, Option<String>)> = pending.into_iter().collect();
        return butterflow_core::jssg_runner::semantic_provider_seeded(
            mode,
            &selection,
            &others,
            &task.run.target,
            resolution_2_1,
        );
    }
    let paths: Vec<_> = match mode {
        SemanticMode::Workspace(..) if up_front => files.iter().map(canonical).collect(),
        _ => Vec::new(),
    };
    let provider = butterflow_core::jssg_runner::semantic_provider_for(
        mode,
        &paths,
        &task.run.target,
        resolution_2_1,
    );
    // A dry run: answers describe what earlier steps left, not the disk (a
    // removed file has no references left in it). The workspace index takes
    // every changed file; a file-scope provider only reads the files this
    // call visits.
    if let (Some(provider), Some(overlay)) = (&provider, &task.run.overlay) {
        let visited: std::collections::HashSet<_> = match mode {
            SemanticMode::File => files.iter().map(canonical).collect(),
            _ => Default::default(),
        };
        for (path, text) in overlay.snapshot() {
            let seed = match mode {
                SemanticMode::Workspace(..) => true,
                SemanticMode::File => {
                    visited.contains(&path.canonicalize().unwrap_or_else(|_| path.clone()))
                }
                SemanticMode::None => false,
            };
            if seed {
                let _ = provider.notify_file_processed(&path, text.as_deref().unwrap_or(""));
            }
        }
    }
    provider
}

/// Run the extracted callback `callback` on the selected `files`, in
/// workers, as the selector says (language, concurrency, semantic analysis,
/// capabilities, `containing`). Each worker reads its files. Gives each
/// file's outcome, in the order of `files`; nothing is committed. With
/// `assess`, the callback may call `ask()` from `codemod/ai`.
fn run_callback(
    task: &TaskContext<'_>,
    callback: &str,
    captures: &Value,
    selector: &Selector,
    files: &[Selected],
    reduce: Option<&Reduce>,
    assess: bool,
) -> Result<Ran, String> {
    let run = task.run;
    let module = run
        .callbacks
        .get(callback)
        .ok_or_else(|| format!("unknown callback '{callback}'"))?;
    let captures = serde_json::to_string(captures).map_err(|e| e.to_string())?;
    let total = files.len();
    let processed = AtomicUsize::new(0);
    let report_every = (total / 100).max(1);
    let progress = || {
        let done = processed.fetch_add(1, Ordering::SeqCst) + 1;
        if done == total || done.is_multiple_of(report_every) {
            task.progress(done, total);
        }
    };

    let mut isolates = StepIsolates::new(task)?;
    if let Some(compat) = &mut isolates.compat {
        // 2.1 saw the workspace when the step asked, or when its code
        // imported an analysis.
        compat.workspace = isolate::workspace_scope(selector.semantic_analysis.as_ref())
            || !isolate::imported_analyses(module).is_empty();
        compat.root = isolate::semantic_root(selector.semantic_analysis.as_ref())
            .map(|root| task.run.target.join(root))
            .map(|root| std::fs::canonicalize(&root).unwrap_or(root));
    }
    isolate::ignore_capabilities(task, &selector.capabilities)?;
    isolate::warn_semantic_analysis(task, selector.semantic_analysis.as_ref());
    let walk = isolate::semantic_walk(selector.semantic_scope.as_deref())?;
    let mode = isolate::with_walk(isolate::semantic_mode_for(task, module)?, walk);
    // In 2.1 compatibility mode a workspace step had its files indexed up
    // front, so references() found uses in files not yet visited. A step
    // whose lookups see only its selection hands the selection over.
    let up_front = !isolate::imported_analyses(module).is_empty()
        || walk == SemanticWalk::Selection
        || isolates
            .compat
            .as_ref()
            .is_some_and(|compat| compat.workspace);
    let selected: Vec<PathBuf> = files.iter().map(|selected| selected.file.clone()).collect();
    // 2.1 compatibility mode resolves modules as 2.1 did, unless the code
    // uses codemod/semantic (2.2's).
    let resolution_2_1 = crate::api_compat::resolves_modules_as_2_1(run.compat, module);
    isolates.semantic_provider = step_provider(
        task,
        &mode,
        &selected,
        selector.containing.as_deref(),
        up_front,
        resolution_2_1,
    );
    let name = module_name(task, callback);
    let v1_host = isolates.v1.then(V1Host::new);
    let next = AtomicUsize::new(0);
    let concurrency = selector.concurrency.unwrap_or(1).max(1);
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(files.len().div_ceil(concurrency))
        .max(1);
    let mut outcomes: Vec<Option<Result<Done, String>>> = (0..files.len()).map(|_| None).collect();
    let other_files = OtherFiles {
        pending: run
            .overlay
            .as_ref()
            .map(Overlay::pending_files)
            .unwrap_or_default(),
        renames: Mutex::default(),
        syntax_errors: Mutex::default(),
    };

    // With a reducer, outputs are folded in their own isolate as files
    // finish, in the files' order; a slow reducer holds the workers back
    // rather than letting outputs pile up.
    let fold = reduce
        .map(|reduce| Fold::new(task, reduce, &isolates))
        .transpose()?;
    let (sender, entries) = std::sync::mpsc::sync_channel::<reduce::Entry>(64);
    let in_order = fold
        .is_some()
        .then(|| InOrder::new(sender, reduce::window(workers, concurrency)));
    let in_order = in_order.as_ref();

    let (worker_results, reduced): (Vec<WorkerResult>, _) = std::thread::scope(|scope| {
        let cancel = &*task.cancel;
        let folding = fold.map(|fold| scope.spawn(move || fold.run(entries, cancel)));
        let worker_results = {
            let handles: Vec<_> = (0..workers)
                .map(|_| {
                    let mut options = isolates.worker_options(task, selector.language.clone());
                    options.pending_files = Some(other_files.pending.clone());
                    let job = Job {
                        options,
                        registry: isolates.registry.clone(),
                        assess: assess.then(|| crate::assess::AssessHandle::new(task)),
                        name: &name,
                        module,
                        captures: &captures,
                        language: selector.language.as_deref(),
                        files,
                        containing: selector.containing.as_deref(),
                        next: &next,
                        concurrency,
                        cancel: &task.cancel,
                        workflow_path: &run.workflow_path,
                        target: &run.target,
                        other_files: &other_files,
                        overlay: run.overlay.as_deref(),
                        in_order,
                        v1: v1_host.clone(),
                    };
                    let progress = &progress;
                    scope.spawn(move || {
                        let stop = FinishOnDrop(in_order);
                        let result = worker(job, progress);
                        if result.is_ok() {
                            stop.disarm();
                        }
                        result
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    handle
                        .join()
                        .unwrap_or_else(|_| Err("a forEachFile worker panicked".to_string()))
                })
                .collect()
        };
        // Every file is done: the fold ends with what it was given.
        if let Some(in_order) = in_order {
            in_order.finish();
        }
        let reduced = folding.map(|folding| {
            folding
                .join()
                .unwrap_or_else(|_| Err("the reducer panicked".to_string()))
        });
        (worker_results, reduced)
    });
    for result in worker_results {
        for (index, outcome) in result? {
            outcomes[index] = Some(outcome);
        }
    }
    let syntax_errors = std::mem::take(
        &mut *other_files
            .syntax_errors
            .lock()
            .unwrap_or_else(|e| e.into_inner()),
    );
    Ok(Ran {
        outcomes,
        other_changes: other_files.into_changes(run.overlay.as_deref()),
        reduced,
        v1: v1_host.and_then(|host| host.finish()),
        syntax_errors,
    })
}

/// A file's path, and what the callback returned for it or why it failed.
pub(crate) type FileOutput = (String, Result<Value, String>);

/// What the callback returned for each of the selected `files` (`null` for
/// nothing), without committing what it did to them; files it failed on are
/// errors, files that are not UTF-8 are left out. For `shard`'s filter.
pub(crate) fn callback_outputs(
    task: &TaskContext<'_>,
    callback: &str,
    captures: &Value,
    selector: &Selector,
    files: &[Selected],
) -> Result<Vec<FileOutput>, String> {
    // A filter changes nothing: what transforms changed is dropped.
    let Ran { outcomes, .. } =
        run_callback(task, callback, captures, selector, files, None, false)?;
    Ok(files
        .iter()
        .zip(outcomes)
        .filter_map(|(Selected { path, .. }, outcome)| {
            let output =
                match outcome.unwrap_or_else(|| Err("the file was not processed".to_string())) {
                    Ok(Done::Skipped | Done::NotText(_)) => return None,
                    Ok(Done::Ran { outcome, .. }) => match outcome.error {
                        Some(error) if !outcome.ok => Err(error),
                        _ => Ok(outcome.output),
                    },
                    Err(error) => Err(error),
                };
            Some((path.clone(), output))
        })
        .collect())
}

/// The files a selector picks in the run's target, with their text, and the
/// selector as completed from the package's languages when it names none.
pub(crate) fn select_files(
    run: &RunContext,
    selector: Selector,
) -> Result<(Selector, Vec<(String, String)>), String> {
    let (selector, selected) = select_paths(run, selector)?;
    let files = read_selected(
        selected,
        selector.containing.as_deref(),
        run.overlay.as_deref(),
    );
    Ok((selector, files))
}

/// The files the globs of a selector pick in the run's target, unread, with
/// the selector as completed from the package's languages when it names
/// none. Its `containing` filter is left for when the files are read.
pub(crate) fn select_paths(
    run: &RunContext,
    mut selector: Selector,
) -> Result<(Selector, Vec<Selected>), String> {
    // `include: []` (often a list an earlier step worked out, and empty)
    // picks no file, not every file of the language.
    if selector.include.as_ref().is_some_and(Vec::is_empty) {
        return Ok((selector, Vec::new()));
    }
    let default_languages = if selector.include.is_none() && selector.language.is_none() {
        let languages = package_languages(&run.package_dir)?;
        if languages.is_empty() {
            return Err("forEachFile needs a selector here: give it one (a glob, or { language }), or list the package's languages under `targets.languages` in codemod.yaml".to_string());
        }
        languages
    } else {
        Vec::new()
    };
    if selector.language.is_none() && default_languages.len() == 1 {
        selector.language = default_languages.first().cloned();
    }
    let mut paths = select(&run.target, &selector, &default_languages)?;
    // In a dry run, the files earlier steps would have removed are gone, and
    // the ones they would have renamed into place are there.
    if let Some(overlay) = &run.overlay {
        paths.retain(|selected| !overlay.is_gone(&selected.path));
        let include = literal_paths(
            &run.target,
            Some(overlay),
            include_globs(&selector, &default_languages)?,
        );
        for path in overlay.created(&include, &selector.exclude)? {
            paths.push(Selected {
                file: changes::under(&run.target, &path),
                path,
            });
        }
        paths.sort_by(|a, b| path_order(&a.path, &b.path));
    }
    Ok((selector, paths))
}

/// New files, by path, with their text.
type NewFiles = Vec<(String, String)>;

/// One file a callback ran on, and what it did to it.
#[derive(Debug, Deserialize)]
pub(crate) struct FileEffects {
    pub path: String,
    pub original: String,
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// The files it created (`files.create()`), with their text.
    #[serde(default)]
    pub created: NewFiles,
}

/// Fold each file's effects into planned changes and commit them, for a
/// host that runs the callbacks itself (Node.js). The changes take the
/// CLI's way ([`merge_own_files`]), each file's callback a unit of its
/// own, so callbacks whose changes can't both land fail as they do there.
/// Files whose effects are invalid, or whose callback clashed with
/// another, become failures instead, and what their callbacks created is
/// left out. `created` is what the step created otherwise (its reducer, or
/// a function step).
pub(crate) fn commit_effects(
    task: &TaskContext<'_>,
    files: Vec<FileEffects>,
    created: NewFiles,
) -> Result<(Value, Vec<Value>), String> {
    // By unit, or `None` for a callback that did nothing else.
    let mut created_by: Vec<(Option<usize>, NewFiles)> = Vec::new();
    let mut failures = Vec::new();
    let mut units: Vec<merge::Unit> = Vec::new();
    let mut paths: Vec<String> = Vec::new();
    let mut own: Vec<(usize, PlannedChange)> = Vec::new();
    for file in files {
        let path = file.path.clone();
        match fold(file.path, file.original, file.effects) {
            Ok(Some(plan)) => {
                own.push((units.len(), plan));
                created_by.push((Some(units.len()), file.created));
                units.push(merge::Unit {
                    label: format!("the callback for {path}"),
                    changes: Vec::new(),
                });
                paths.push(path);
            }
            Ok(None) => created_by.push((None, file.created)),
            Err(error) => failures.push(json!({ "path": path, "error": error })),
        }
    }
    let merged = merge_own_files(task, &mut units, own, &merge::Links::default());
    for (unit, error) in &merged.failed {
        failures.push(json!({ "path": paths[*unit], "error": error }));
    }
    let mut planned: Vec<PlannedChange> = created_by
        .into_iter()
        .filter(|(unit, _)| unit.is_none_or(|unit| !merged.failed.contains_key(&unit)))
        .flat_map(|(_, created)| created)
        .chain(created)
        .map(|(path, text)| PlannedChange::create(path, text))
        .collect();
    planned.extend(merged.planned);
    let changes = changes::commit(task, &planned, task.run.dry_run)?;
    Ok((changes, failures))
}

/// The package's `targets.languages` from `codemod.yaml`: the default for a
/// `forEachFile` call that names no files or language. Empty without a
/// manifest, or when it lists none.
pub(crate) fn package_languages(bundle_dir: &Path) -> Result<Vec<String>, String> {
    let manifest = bundle_dir.join("codemod.yaml");
    let Ok(text) = fs::read_to_string(&manifest) else {
        return Ok(Vec::new());
    };
    let manifest: serde_yaml::Value =
        serde_yaml::from_str(&text).map_err(|e| format!("{}: {e}", manifest.display()))?;
    Ok(manifest
        .get("targets")
        .and_then(|targets| targets.get("languages"))
        .and_then(|languages| languages.as_sequence())
        .map(|languages| {
            languages
                .iter()
                .filter_map(|language| language.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default())
}

/// A selected file, not read yet.
#[derive(Debug, Clone)]
pub(crate) struct Selected {
    /// Relative to the target, with `/`: what the callback gets.
    pub path: String,
    /// The file as the walk found it, to read it by: `path` may not lead
    /// back to it (a `\` in a name on Unix, a name that is not UTF-8).
    pub file: PathBuf,
}

/// Select files by globs and `.gitignore` (as `astGrep` selects its),
/// without reading them. Sorted by path. The selector's text filter is
/// [`read_selected`]'s.
pub(crate) fn select(
    target: &Path,
    selector: &Selector,
    default_languages: &[String],
) -> Result<Vec<Selected>, String> {
    let include = literal_paths(target, None, include_globs(selector, default_languages)?);
    execution::select_files(target, &include, &selector.exclude)?
        .into_iter()
        .map(|file| {
            let path = file
                .strip_prefix(target)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            Ok(Selected { path, file })
        })
        .collect()
}

/// An include pattern that names an existing file as written (Next.js
/// `app/[id]/route.ts`) selects that file: its glob characters are escaped.
fn literal_paths(target: &Path, overlay: Option<&Overlay>, globs: Vec<String>) -> Vec<String> {
    globs
        .into_iter()
        .map(|glob| {
            let special = glob.contains(['[', ']', '{', '}', '*', '?']);
            let exists = match overlay {
                Some(overlay) => overlay.exists(&glob),
                None => target.join(&glob).is_file(),
            };
            if !special || !exists {
                return glob;
            }
            glob.chars()
                .map(|c| match c {
                    '[' | ']' | '{' | '}' | '*' | '?' => format!("[{c}]"),
                    c => c.to_string(),
                })
                .collect()
        })
        .collect()
}

/// The order files are processed and folded in, on both hosts and in dry
/// runs: by path, a component at a time, as the walk sorts them
/// ([`execution::select_files`]), so `a/x` comes before `a-b/x`.
pub(crate) fn path_order(a: &str, b: &str) -> std::cmp::Ordering {
    Path::new(a).cmp(Path::new(b))
}

/// The globs a selector picks files by: its own, or its language's files.
pub(crate) fn include_globs(
    selector: &Selector,
    default_languages: &[String],
) -> Result<Vec<String>, String> {
    if let Some(include) = selector
        .include
        .as_ref()
        .filter(|include| !include.is_empty())
    {
        return Ok(include.clone());
    }
    let languages: Vec<&str> = match selector.language.as_deref() {
        Some(language) => vec![language],
        None => default_languages.iter().map(String::as_str).collect(),
    };
    let mut globs = Vec::new();
    for language in languages {
        globs.extend(language_globs(language)?);
    }
    Ok(globs)
}

/// A selected file's text: the dry run's view of it when there is one, else
/// what is on disk. An error when it is not UTF-8 or cannot be read.
fn read_text(selected: &Selected, overlay: Option<&Overlay>) -> std::io::Result<String> {
    match overlay {
        Some(overlay) => overlay.read(&selected.path, &selected.file),
        None => fs::read_to_string(&selected.file),
    }
}

/// The text of a selected file, or `None` when it is not one of the step's
/// files: unreadable, not UTF-8, or without the `containing` text. In a dry
/// run, the text earlier steps would have left.
fn read_selected_file(
    selected: &Selected,
    containing: Option<&str>,
    overlay: Option<&Overlay>,
) -> Option<String> {
    let text = read_text(selected, overlay).ok()?;
    match containing {
        Some(needle) if !text.contains(needle) => None,
        _ => Some(text),
    }
}

/// The paths of the selected files that look like text, without reading
/// them through: a file whose first bytes have no NUL and are UTF-8 (in a
/// dry run, any file earlier steps wrote). A file that is not UTF-8 further
/// in is kept, and left out later, when it is read.
pub(crate) fn text_paths(selected: Vec<Selected>, overlay: Option<&Overlay>) -> Vec<String> {
    let text = parallel_map(&selected, |selected| {
        match overlay.and_then(|overlay| overlay.get(&selected.path)) {
            Some(written) => written.is_some(),
            None => starts_as_text(&selected.file),
        }
    });
    selected
        .into_iter()
        .zip(text)
        .filter_map(|(selected, text)| text.then_some(selected.path))
        .collect()
}

/// Whether `file`'s first bytes have no NUL and are UTF-8, allowing for a
/// character the prefix cuts off.
fn starts_as_text(file: &Path) -> bool {
    use std::io::Read;
    const PREFIX: u64 = 8 * 1024;
    let mut start = Vec::new();
    let read = fs::File::open(file).and_then(|opened| opened.take(PREFIX).read_to_end(&mut start));
    if read.is_err() || start.contains(&0) {
        return false;
    }
    match std::str::from_utf8(&start) {
        Ok(_) => true,
        // Cut off at the end of the prefix, not invalid.
        Err(error) => error.error_len().is_none() && start.len() as u64 == PREFIX,
    }
}

/// The selected files with their text (by their paths relative to the
/// target), read in parallel; those [`read_selected_file`] leaves out are
/// dropped.
pub(crate) fn read_selected(
    selected: Vec<Selected>,
    containing: Option<&str>,
    overlay: Option<&Overlay>,
) -> Vec<(String, String)> {
    let texts = parallel_map(&selected, |selected| {
        read_selected_file(selected, containing, overlay)
    });
    selected
        .into_iter()
        .zip(texts)
        .filter_map(|(selected, text)| Some((selected.path, text?)))
        .collect()
}

type WorkerResult = Result<Vec<(usize, Result<Done, String>)>, String>;

struct Job<'a> {
    options: WorkerOptions<OxcResolver>,
    registry: Option<Arc<dyn Registry>>,
    assess: Option<crate::assess::AssessHandle>,
    name: &'a str,
    module: &'a str,
    captures: &'a str,
    language: Option<&'a str>,
    files: &'a [Selected],
    containing: Option<&'a str>,
    next: &'a AtomicUsize,
    concurrency: usize,
    cancel: &'a Arc<AtomicBool>,
    workflow_path: &'a Path,
    target: &'a Path,
    other_files: &'a OtherFiles,
    overlay: Option<&'a Overlay>,
    /// With a reducer: where each file's output goes.
    in_order: Option<&'a InOrder>,
    /// In a run of a workflow.yaml: the 1.x state and metrics the step's
    /// workers share.
    v1: Option<Arc<V1Host>>,
}

fn worker(job: Job<'_>, progress: &(dyn Fn() + Sync)) -> WorkerResult {
    let Job {
        options,
        registry,
        assess,
        name,
        module,
        captures,
        language,
        files,
        containing,
        next,
        concurrency,
        cancel,
        workflow_path,
        target,
        other_files,
        overlay,
        in_order,
        v1,
    } = job;
    block_on(async move {
        let worker = isolate::start(options, registry, assess).await?;
        let sandbox = &worker;
        let results = async_with!(sandbox.context => |ctx| {
            if let Some(v1) = v1 {
                v1_host::install(&ctx, v1, Arc::clone(cancel))
                    .map_err(|e| format!("could not start the step's runtime: {e}"))?;
            }
            let setup = async {
                let declared = Module::declare(ctx.clone(), name, module)?;
                crate::run::set_import_meta(&declared, workflow_path)?;
                let (evaluated, promise) = declared.eval()?;
                isolate::unless_stopped(&ctx, cancel, promise.into_future::<()>()).await?;
                let init: Function = evaluated.get("__init")?;
                init.call::<_, ()>((captures, language))?;
                evaluated.get::<_, Function>("__runBatch")
            };
            let run_batch = setup
                .await
                .catch(&ctx)
                .map_err(|e| format!("could not load the callback: {e}"))?;

            // One file at a time per worker: a jssg transform the YAML
            // translation runs may change other files with `jssgTransform`.
            let slot: CompatSlot = Arc::default();
            let installed = if concurrency == 1 {
                install_compat_host(&ctx, other_files.pending.clone(), Arc::clone(&slot))
            } else {
                // Several files in flight: no transform may take others.
                isolate::refuse_jssg_transform(&ctx, CONCURRENT)
            };
            installed.map_err(|e| format!("could not start the step's runtime: {e}"))?;

            let mut results = Vec::new();
            loop {
                if cancel.load(Ordering::SeqCst) {
                    break;
                }
                let start = next.fetch_add(concurrency, Ordering::SeqCst);
                let range = start..(start + concurrency).min(files.len());
                if range.is_empty() {
                    break;
                }
                // Not too far ahead of the reducer.
                if in_order.is_some_and(|in_order| !in_order.wait_turn(start, cancel)) {
                    break;
                }
                // Read this batch's files; the ones that are not the step's
                // are done.
                let mut indices = Vec::with_capacity(range.len());
                let mut texts = Vec::with_capacity(range.len());
                for index in range {
                    let read = read_text(&files[index], overlay);
                    let done = match read {
                        Err(error) => Done::NotText(error.to_string()),
                        Ok(text) if containing.is_none_or(|needle| text.contains(needle)) => {
                            indices.push(index);
                            texts.push(text);
                            continue;
                        }
                        Ok(_) => Done::Skipped,
                    };
                    if let Some(in_order) = in_order {
                        in_order.put(index, None);
                    }
                    results.push((index, Ok(done)));
                    progress();
                }
                if indices.is_empty() {
                    continue;
                }
                let mut attempts = 0;
                // With `concurrency`, a batch's commits are kept in the order
                // its callbacks made them, which is the order they finished
                // in. When that order could change what is written, the
                // batch runs again one callback at a time, so its commits
                // are in file order, as without `concurrency`.
                let mut one_at_a_time = false;
                let outcomes = loop {
                    let transaction = other_files.pending.begin();
                    let mut in_file_order: Option<Vec<Vec<Committed>>> = None;
                    let mut created_in_order: Option<Vec<Vec<PathBuf>>> = None;
                    if concurrency == 1 {
                        // The one file the adapter may take for this callback.
                        let selected = &files[indices[0]];
                        slot.lock().unwrap_or_else(|e| e.into_inner()).current =
                            Some((selected.path.clone(), selected.file.clone()));
                    }
                    let settled = async {
                        if one_at_a_time {
                            let mut each = Vec::with_capacity(indices.len());
                            let mut kept = Vec::new();
                            let mut created: Vec<Vec<PathBuf>> = Vec::new();
                            let mut so_far = 0;
                            for (&index, text) in indices.iter().zip(&texts) {
                                let promise: Promise = run_batch
                                    .call((vec![files[index].path.as_str()], vec![text.as_str()]))?;
                                let json = isolate::unless_stopped(&ctx, cancel, promise.into_future::<String>()).await?;
                                kept.push(sandbox.take_committed());
                                let staged = transaction.created();
                                created.push(staged[so_far..].to_vec());
                                so_far = staged.len();
                                // `[outcome]`: one file's.
                                each.push(json.trim().trim_start_matches('[').trim_end_matches(']').to_string());
                            }
                            in_file_order = Some(kept);
                            created_in_order = Some(created);
                            return Ok(format!("[{}]", each.join(",")));
                        }
                        let paths: Vec<&str> = indices.iter().map(|&index| files[index].path.as_str()).collect();
                        let batch: Vec<&str> = texts.iter().map(String::as_str).collect();
                        let promise: Promise = run_batch.call((paths, batch))?;
                        // A callback awaiting a promise nothing settles
                        // stops at the step's timeout or a cancel; the
                        // worker then takes no more files.
                        isolate::unless_stopped(&ctx, cancel, promise.into_future::<String>()).await
                    };
                    let outcomes: Result<Vec<BatchOutcome>, String> = settled
                        .await
                        .catch(&ctx)
                        .map_err(|e| e.to_string())
                        .and_then(|json| serde_json::from_str(&json).map_err(|e| e.to_string()));
                    let ranges: Option<Vec<Vec<(usize, usize)>>> = outcomes.as_ref().ok().map(|outcomes| {
                        outcomes.iter().map(|outcome| outcome.commit_ranges.clone()).collect()
                    });
                    let outcomes: Result<Vec<FileOutcome>, String> =
                        outcomes.map(|outcomes| outcomes.into_iter().map(|outcome| outcome.outcome).collect());
                    let effects = sandbox.take_side_effects();
                    // Each callback's own commits, when they can be told
                    // apart: then each merges, and fails, on its own.
                    let mut per_callback: Option<Vec<Vec<Committed>>> = None;
                    let mut committed = match in_file_order.take() {
                        Some(each) if effects.committed.is_empty() => {
                            per_callback = Some(each);
                            Vec::new()
                        }
                        Some(each) => {
                            let mut kept: Vec<Committed> = each.into_iter().flatten().collect();
                            kept.extend(effects.committed);
                            kept
                        }
                        None => effects.committed,
                    };
                    let compat = {
                        let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
                        slot.current = None;
                        slot.running = false;
                        slot.taken.take()
                    };
                    // It gave way to another file's transform that was waiting
                    // for a file it held, so what it did is incomplete: drop it
                    // and run it again once that one is done.
                    if transaction.aborted() {
                        drop(compat);
                        transaction.give_way();
                        attempts += 1;
                        if attempts < RETRIES {
                            continue;
                        }
                        let error = "other files' transforms kept waiting for the files this one changes with jssgTransform; run the step again".to_string();
                        break indices.iter().map(|_| Err(error.clone())).collect::<Vec<_>>();
                    }
                    let reported = effects.failure.map(|failure| failure.message);
                    let mut outcomes: Vec<Result<FileOutcome, String>> = match outcomes {
                        Ok(outcomes) => outcomes
                            .into_iter()
                            .map(|outcome| {
                                if !outcome.ok {
                                    Err(outcome.error.unwrap_or_else(|| "the callback failed".into()))
                                } else if let Some(message) = reported.as_ref().filter(|_| indices.len() == 1) {
                                    Err(message.clone())
                                } else {
                                    Ok(outcome)
                                }
                            })
                            .collect(),
                        Err(error) => indices.iter().map(|_| Err(error.clone())).collect(),
                    };
                    if per_callback.is_none() && outcomes.len() > 1 {
                        if let Some(ranges) = ranges.filter(|ranges| ranges.len() == outcomes.len()) {
                            match split_commits(&ranges, committed) {
                                Ok(each) => {
                                    per_callback = Some(each);
                                    committed = Vec::new();
                                }
                                Err(all) => committed = all,
                            }
                        }
                    }
                    // Commits told apart merge in file order, a callback at
                    // a time, whatever order they were made in.
                    if !one_at_a_time
                        && per_callback.is_none()
                        && outcomes.len() > 1
                        && outcomes.iter().all(Result::is_ok)
                        && effects.other_files.is_empty()
                        && (order_matters(&committed)
                            || replaces_a_file(&committed)
                            || renames_onto_a_deleted_file(
                                &indices
                                    .iter()
                                    .map(|&index| files[index].path.as_str())
                                    .collect::<Vec<_>>(),
                                &outcomes,
                            ))
                    {
                        drop(compat);
                        transaction.finish(false);
                        one_at_a_time = true;
                        continue;
                    }
                    let created = transaction.created();
                    match outcomes.as_mut_slice() {
                        // One file, in its own transaction.
                        [outcome] => {
                            let (keep, renames) = match (outcome.as_mut(), compat) {
                                (Err(_), _) => (false, Vec::new()),
                                (Ok(file), Some(compat)) => {
                                    match keep_changes(target, file, compat, effects.other_files) {
                                        Ok(Some(renames)) => (true, renames),
                                        Ok(None) => (false, Vec::new()),
                                        Err(error) => {
                                            *outcome = Err(error);
                                            (false, Vec::new())
                                        }
                                    }
                                }
                                (Ok(_), None) if !effects.other_files.is_empty() => {
                                    *outcome = Err(NOT_SUPPORTED.to_string());
                                    (false, Vec::new())
                                }
                                (Ok(_), None) => (true, Vec::new()),
                            };
                            // A transform still running would change files after
                            // they are given back: refuse what the callback did.
                            let keep = if keep && transaction.unsettled() {
                                *outcome = Err(UNSETTLED.to_string());
                                false
                            } else {
                                keep
                            };
                            // Its renames count only when its changes do.
                            if keep {
                                other_files
                                    .renames
                                    .lock()
                                    .unwrap_or_else(|e| e.into_inner())
                                    .extend(renames);
                            }
                            transaction.finish(keep);
                        }
                        batch => {
                            let error = if !effects.other_files.is_empty() || transaction.unsettled() {
                                Some(NOT_SUPPORTED)
                            } else if transaction.created_files() && batch.iter().any(Result::is_err) {
                                Some(BATCH_CREATE)
                            } else {
                                None
                            };
                            if let Some(error) = error {
                                for outcome in batch.iter_mut().filter(|outcome| outcome.is_ok()) {
                                    *outcome = Err(error.to_string());
                                }
                            }
                            transaction.finish(error.is_none());
                        }
                    }
                    attach_created(&mut outcomes, created, created_in_order, indices[0]);
                    match per_callback {
                        // A callback that failed keeps none of its own.
                        Some(each) => {
                            for (outcome, own) in outcomes.iter_mut().zip(each) {
                                if let Ok(outcome) = outcome {
                                    outcome.committed = own;
                                }
                            }
                        }
                        None => attach_commits(&mut outcomes, committed, indices[0]),
                    }
                    break outcomes;
                };
                for ((index, outcome), text) in indices.iter().zip(outcomes).zip(texts) {
                    // The text is only needed to commit changes: a jssg
                    // transform's are in the step's unwritten files already.
                    let outcome = outcome.map(|mut outcome| {
                        // With a reducer the output goes to the fold, not
                        // into the step's result.
                        if let Some(in_order) = in_order {
                            let entry = outcome.has_output.then(|| {
                                let output = std::mem::take(&mut outcome.output);
                                (files[*index].path.clone(), output.to_string())
                            });
                            outcome.has_output = false;
                            in_order.put(*index, entry);
                        }
                        let original = (!outcome.effects.is_empty()).then_some(text);
                        Done::Ran {
                            outcome: Box::new(outcome),
                            original,
                        }
                    });
                    if let (Some(in_order), Err(_)) = (in_order, &outcome) {
                        in_order.put(*index, None);
                    }
                    results.push((*index, outcome));
                    progress();
                }
            }
            Ok(results)
        })
        .await;
        other_files
            .syntax_errors
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .extend(worker.take_syntax_errors());
        worker.shutdown(isolate::SHUTDOWN_GRACE).await;
        results
    })
}

/// Why `jssgTransform` calls on other files fail outside a 1.x transform
/// `jssgFile` runs one file at a time per worker. (In TypeScript workflows
/// it throws anywhere else before it changes anything: js/ast_grep.ts.)
const NOT_SUPPORTED: &str = "jssgTransform() changed other files, which only a 1.x transform run with jssgFile from codemod/compat may do, one file at a time: remove `concurrency` from the step's selector";

/// Why `jssgTransform` refuses, before it reads anything, in a step with
/// several files in flight per worker.
const CONCURRENT: &str = "jssgTransform() changes other files, which a 1.x transform run with jssgFile from codemod/compat may do only one file at a time: remove `concurrency` from the step's selector";

/// Why a callback that left a `jssgTransform` call running fails.
const UNSETTLED: &str =
    "a jssgTransform() call was still running when the transform finished; await it";

/// How many times one file's transform may give way to others (see
/// [`codemod_sandbox::sandbox::engine::Transaction::aborted`]) before it fails.
const RETRIES: usize = 50;

/// What a step's workers share so jssg transforms (run by the YAML
/// translation's `codemod-internal:jssg-compat` adapter) can change other
/// files with `jssgTransform`, as workflow.yaml's `js-ast-grep` step let
/// them: the step's unwritten files, so every change to a file adds up
/// whichever file's transform made it, and the renames among them.
struct OtherFiles {
    pending: PendingFiles,
    /// By the renamed file's canonical path: where it goes, absolute.
    renames: Mutex<BTreeMap<PathBuf, PathBuf>>,
    /// The files `parse(file)` gave a syntax tree with errors, in any
    /// worker; with the files 1.x transforms recovered from.
    syntax_errors: Mutex<BTreeSet<String>>,
}

impl OtherFiles {
    /// Every file the step's transforms changed this way, renames included.
    fn into_changes(self, overlay: Option<&Overlay>) -> Vec<JssgFileChange> {
        let mut renames = self.renames.into_inner().unwrap_or_else(|e| e.into_inner());
        let mut changes = Vec::new();
        for (path, original, content) in self.pending.changed() {
            changes.push(JssgFileChange {
                rename_to: renames.remove(&path),
                path,
                original: Some(original),
                content,
                deleted: false,
            });
        }
        // Files a 1.x transform deleted with `fs.unlinkSync`.
        for (path, original) in self.pending.deleted() {
            renames.remove(&path);
            changes.push(JssgFileChange {
                path,
                original: Some(original),
                content: String::new(),
                rename_to: None,
                deleted: true,
            });
        }
        // Files only renamed.
        for (path, to) in renames {
            let text = match overlay {
                Some(overlay) => overlay.read_file(&path),
                None => fs::read_to_string(&path),
            };
            if let Ok(text) = text {
                changes.push(JssgFileChange {
                    path,
                    original: Some(text.clone()),
                    content: text,
                    rename_to: Some(to),
                    deleted: false,
                });
            }
        }
        changes.extend(
            self.pending
                .created()
                .into_iter()
                .map(|(path, content)| JssgFileChange {
                    rename_to: None,
                    path,
                    original: None,
                    content,
                    deleted: false,
                }),
        );
        changes
    }
}

/// The callback's file, taken by the adapter's `begin` for the transform.
struct CompatFile {
    taken: TakenFile,
    /// Drop what the transform changed (a step `dry_run`, a shard filter).
    discard: bool,
}

/// The worker's current callback: the file it runs on (its path as the
/// callback has it, and as the walk found it), and that file once the
/// adapter took it.
#[derive(Default)]
struct CompatState {
    current: Option<(String, PathBuf)>,
    taken: Option<CompatFile>,
    /// The adapter's transform is running: from `begin` until `end`, or
    /// until the callback is done.
    running: bool,
}

type CompatSlot = Arc<Mutex<CompatState>>;

/// `__jssgCompatHost` for `jssg_compat.ts`: `begin(path, discard)` takes
/// the callback's own file from the step's unwritten files and gives its
/// text. Any other path is refused: the file is one the step selected, so
/// what is read and written through it stays the step's own file.
///
/// `end()` says the transform is done. `jssgTransform` runs only while the
/// adapter's transform runs on the callback's file (from `begin` until
/// `end`, or the end of the callback): at any other time it refuses before
/// it reads anything. Only code loaded for a transform `jssgFile` runs
/// reaches it (the build's compat imports, js/ast_grep.ts).
fn install_compat_host<'js>(
    ctx: &Ctx<'js>,
    pending: PendingFiles,
    slot: CompatSlot,
) -> rquickjs::Result<()> {
    let held = Arc::clone(&slot);
    let ended = Arc::clone(&slot);
    isolate::set_jssg_transform_gate(
        ctx,
        JssgTransformGate(Arc::new(move || {
            let state = held.lock().unwrap_or_else(|e| e.into_inner());
            match (&state.current, &state.taken, state.running) {
                (Some(_), Some(_), true) => Ok(()),
                _ => Err(isolate::JSSG_TRANSFORM_OUTSIDE.to_string()),
            }
        })),
    )?;
    let host = Object::new(ctx.clone())?;
    host.set(
        "begin",
        Function::new(
            ctx.clone(),
            move |ctx: Ctx<'js>, path: String, discard: bool| -> rquickjs::Result<String> {
                let mut state = slot.lock().unwrap_or_else(|e| e.into_inner());
                let file = match &state.current {
                    Some((current, file)) if *current == path => file.clone(),
                    _ => {
                        return Err(Exception::throw_message(
                            &ctx,
                            &format!("'{path}' is not the file this callback runs on"),
                        ))
                    }
                };
                if state.taken.is_some() {
                    return Err(Exception::throw_message(
                        &ctx,
                        &format!("'{path}' is being transformed already"),
                    ));
                }
                let (text, taken) = pending
                    .take(&file)
                    .map_err(|e| Exception::throw_message(&ctx, &e.to_string()))?;
                state.taken = Some(CompatFile { taken, discard });
                state.running = true;
                Ok(text)
            },
        )?,
    )?;
    host.set(
        "end",
        Function::new(ctx.clone(), move || {
            ended.lock().unwrap_or_else(|e| e.into_inner()).running = false;
        })?,
    )?;
    ctx.globals().set("__jssgCompatHost", host)
}

/// Put what a jssg transform did to its file into the step's unwritten
/// files, with the renames it and its `jssgTransform` calls made. Its
/// effects are then committed from there. Gives the renames to keep, or
/// `None` when the transaction's changes are dropped.
fn keep_changes(
    target: &Path,
    outcome: &mut FileOutcome,
    compat: CompatFile,
    changed: Vec<FileChange>,
) -> Result<Option<Vec<(PathBuf, PathBuf)>>, String> {
    if compat.discard {
        return Ok(None);
    }
    let mut renames = Vec::new();
    for effect in std::mem::take(&mut outcome.effects) {
        match effect {
            Effect::Write { text } => {
                if !compat.taken.set(text) {
                    return Err(UNSETTLED.to_string());
                }
            }
            Effect::Rename { to } => {
                let to = changes::normalize(&to).ok_or_else(|| {
                    format!("cannot rename to '{to}': the path must be relative and stay inside the target")
                })?;
                renames.push((
                    compat.taken.path().to_path_buf(),
                    changes::under(target, &to),
                ));
            }
            Effect::Delete => return Err("a jssg transform cannot delete its file".to_string()),
        }
    }
    for change in changed {
        if let ExecutionResult::Modified(ModifiedResult {
            rename_to: Some(to),
            ..
        }) = change.result
        {
            let path = change.path.canonicalize().unwrap_or(change.path);
            renames.push((path, to));
        }
    }
    Ok(Some(renames))
}

/// What a callback's effects leave of one file. `delete()` wins over
/// whatever else the callback did; the last `write()` and `rename()` count.
/// `None` when they leave it as it was (it was written its own text).
fn fold(
    path: String,
    original: String,
    effects: Vec<Effect>,
) -> Result<Option<PlannedChange>, String> {
    let mut text = None;
    let mut rename_to = None;
    let mut deleted = false;
    for effect in effects {
        match effect {
            Effect::Write { text: next } => text = Some(next),
            Effect::Rename { to } => {
                rename_to = Some(changes::normalize(&to).ok_or_else(|| {
                    format!(
                        "cannot rename to '{to}': the path must be relative and stay inside the target"
                    )
                })?);
            }
            Effect::Delete => deleted = true,
        }
    }
    if deleted {
        return Ok(Some(PlannedChange {
            path,
            original: original.into_bytes(),
            change: Change::Delete,
        }));
    }
    let text = text.unwrap_or_else(|| original.clone());
    let plan = PlannedChange::moved(path, original, text, rename_to);
    Ok(match &plan.change {
        Change::Edit(text) if text.as_bytes() == plan.original => None,
        _ => Some(plan),
    })
}
