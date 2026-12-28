//! Runs whose workflow body runs outside the engine: another JavaScript host
//! (Node.js or Bun, through the `codemod` npm package) runs the body, function
//! steps and `forEachFile` callbacks with the shared orchestrator
//! (`js/orchestrator.ts`), and calls back here for what the engine owns: the
//! run store, events, host tasks, and selecting and committing files.
//!
//! There is no capability sandbox in such a host: the code it runs has
//! whatever the host gives it. Host tasks (`shard`, `codemod`, ...) still run
//! in the engine as usual.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use butterflow_state::run_store::StepRecord;
use serde_json::{json, Value};

use crate::engine::{Engine, EngineError, Execution, RunReport};
use crate::events::Event;
use crate::run::{run_host_task, Ending, RunContext, TestPlan};
use crate::tasks::for_each_file::{self, FileEffects, Selector};
use crate::tasks::TaskContext;
use codemod_sandbox::sandbox::engine::target_files::TargetFiles;

/// The language a `forEachFile` step's files are in, when known, and the
/// files as `(path, text)` pairs.
pub type SelectedFiles = (Option<String>, Vec<(String, String)>);

pub struct OpenRequest {
    /// The workflow file; relative task paths resolve against its directory.
    pub workflow: PathBuf,
    pub target: PathBuf,
    pub params: Value,
    pub name: Option<String>,
    pub dry_run: bool,
    pub test: Option<TestPlan>,
    /// The functions the build extracted for the engine to run in isolates
    /// (`shard`'s function and filter), by id; see [`crate::Built::callbacks`].
    pub callbacks: std::collections::BTreeMap<String, String>,
}

/// The host of runs opened here, as recorded in a run's settings.
const NODE_HOST: &str = "node";

/// A run in progress whose body another host runs. Every method may be
/// called from any thread.
pub struct HostedRun {
    context: Arc<RunContext>,
    /// The execution while the run is open; `None` once it has finished.
    execution: Mutex<Option<Execution>>,
    history: Vec<StepRecord>,
}

impl Engine {
    /// Start a run whose body the caller runs.
    pub fn open(&self, request: OpenRequest) -> Result<HostedRun, EngineError> {
        let execution = self.begin_new(
            None,
            &request.workflow,
            &request.target,
            request.params,
            request.name,
            request.callbacks,
            request.dry_run,
            request.test,
            // `runWorkflow` runs on a target the test or script chose.
            false,
            NODE_HOST,
        )?;
        note_deprecated_imports(&execution.context, &request.workflow);
        Ok(HostedRun::new(execution, Vec::new()))
    }

    /// Continue a run whose body the caller runs again.
    pub fn open_resumed(&self, run_id: &str) -> Result<HostedRun, EngineError> {
        self.open_resumed_with(run_id, crate::ResumeOptions::default())
    }

    /// Continue a hosted run with explicit interrupted-step choices.
    pub fn open_resumed_with(
        &self,
        run_id: &str,
        options: crate::ResumeOptions,
    ) -> Result<HostedRun, EngineError> {
        let record = self
            .store()
            .get_run(run_id)?
            .ok_or_else(|| EngineError::NotFound(run_id.to_string()))?;
        // The workflow is built again, for the functions the engine runs.
        let callbacks = crate::engine::load_workflow(&record.workflow_path)
            .map(|loaded| loaded.built.callbacks)
            .unwrap_or_default();
        // Runs opened here never check for uncommitted changes, and do not
        // continue canceled or rejected runs.
        let execution = self.begin_resumed(record, callbacks, NODE_HOST, options)?;
        note_deprecated_imports(&execution.context, &execution.context.workflow_path);
        let history = crate::run::replay_history(
            &execution.context,
            execution.context.store.load_steps(run_id)?,
        )?;
        Ok(HostedRun::new(execution, history))
    }
}

/// The deprecated modules the workflow file imports, noted once, as the
/// CLI notes them when it builds the file.
fn note_deprecated_imports(context: &RunContext, workflow: &Path) {
    if !crate::engine::is_typescript(workflow) {
        return;
    }
    if let Ok(source) = std::fs::read_to_string(workflow) {
        for api in crate::build::deprecated_imports(&source) {
            context.deprecated(api);
        }
    }
}

impl HostedRun {
    fn new(execution: Execution, history: Vec<StepRecord>) -> Self {
        Self {
            context: Arc::clone(&execution.context),
            execution: Mutex::new(Some(execution)),
            history,
        }
    }

    /// Record how the run ended, given how its body ended; `None` when the
    /// body cannot end any more, because the steps it waits for will never
    /// start. A step that was canceled or waits for an approval decides the
    /// ending whatever the body did. A run finishes once; if its record
    /// cannot be saved it stays open, so finishing can be tried again.
    pub fn finish(&self, body: Option<Ending>) -> Result<RunReport, EngineError> {
        let mut slot = self.execution.lock().unwrap_or_else(|e| e.into_inner());
        let mut execution = slot.take().ok_or_else(|| self.finished())?;
        let body = body.unwrap_or_else(|| crate::run::stalled(&self.context));
        let ending = self.context.ending(body);
        // The host (a Node.js process) outlives the run: don't keep its
        // Rust workspace loaded for a run that may never come.
        butterflow_core::jssg_runner::release_kept_analyses();
        match execution.save_ending(&ending) {
            Ok(steps) => Ok(RunReport {
                run: crate::redact::shown_run(&execution.record),
                ending: self.context.redactor.ending(&ending),
                steps,
                redactor: Arc::clone(&self.context.redactor),
            }),
            Err(error) => {
                *slot = Some(execution);
                Err(error)
            }
        }
    }

    fn finished(&self) -> EngineError {
        EngineError::AlreadyFinished(self.context.run_id.clone())
    }

    /// Fails once the run has finished: nothing more can be done in it.
    fn open(&self) -> Result<(), EngineError> {
        let open = self
            .execution
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_some();
        if open {
            Ok(())
        } else {
            Err(self.finished())
        }
    }

    pub fn run_id(&self) -> &str {
        &self.context.run_id
    }

    pub fn target(&self) -> &Path {
        &self.context.target
    }

    pub fn workflow_dir(&self) -> &Path {
        &self.context.bundle_dir
    }

    pub fn params(&self) -> &Value {
        &self.context.params
    }

    pub fn dry_run(&self) -> bool {
        self.context.dry_run
    }

    /// Whether the run is in 2.1 compatibility mode (see `api_compat`): its
    /// code gets 2.1's behavior, such as first-wins overlapping edits.
    pub fn compat(&self) -> bool {
        self.context.compat
    }

    /// When the run started, in milliseconds since the epoch.
    pub fn started_at(&self) -> i64 {
        self.context.started_at
    }

    /// Steps recorded by earlier executions of this run.
    pub fn history(&self) -> &[StepRecord] {
        &self.history
    }

    pub fn test_plan(&self) -> Option<&TestPlan> {
        self.context.test.as_ref()
    }

    /// Persist one step's outcome and report it.
    pub fn record(&self, step: &StepRecord, duration_ms: u64) -> Result<(), EngineError> {
        self.open()?;
        Ok(self.context.record_step(step, duration_ms)?)
    }

    /// Report a step started or replayed: `{ type, position, label }`.
    pub fn event(&self, event: &str) -> Result<(), String> {
        self.context.host_event(event)
    }

    /// Report the first use of an experimental API in this run.
    pub fn experimental(&self, api: &str) {
        self.context.experimental(api);
    }

    /// Report the first use of a deprecated API in this run.
    pub fn deprecated(&self, api: &str) {
        self.context.deprecated(api);
    }

    /// A line the body or a step wrote; `position` is the step's. `stdout`:
    /// `console.log`, `info` or `debug`, not a warning.
    pub fn log(&self, position: Option<u64>, line: String, stdout: bool) {
        self.context.events.emit(match position {
            Some(position) => Event::StepLog {
                at: self.context.at(position),
                line,
                stdout,
            },
            None => Event::RunLog {
                line,
                step: None,
                stdout,
            },
        });
    }

    pub fn canceled(&self) -> bool {
        self.context.canceled()
    }

    /// Whether a step about to start must not, because the run was canceled.
    pub fn refuses_steps(&self) -> bool {
        self.context.refuses_steps()
    }

    /// Cancel this run.
    pub fn cancel(&self) {
        self.context.halt.stop(crate::run::StopReason::Cancel);
    }

    /// The test plan's `until` step has started.
    pub fn stop(&self) {
        self.context.stopped.store(true, Ordering::SeqCst);
    }

    /// A keyed fingerprint of `text` (see [`crate::redact::fingerprint`]).
    pub fn fingerprint(&self, text: &str) -> Result<String, String> {
        self.context.fingerprint(text)
    }

    /// Evaluate a workflow.yaml `${{ }}` expression; returns JSON.
    pub fn evaluate(&self, kind: &str, expression: &str, scope: &str) -> Result<String, String> {
        crate::expr::evaluate(&self.context, kind, expression, scope)
    }

    /// Run a host task (`{ position, label, task }`, as the
    /// orchestrator sends it). Blocks until it finishes. Returns the outcome
    /// as JSON, or the error payload (`{ name, message }`) as JSON.
    pub fn run_task(&self, request: &str) -> Result<String, String> {
        self.open().map_err(|e| e.to_string())?;
        // A task that panics still settles its step, as a failure.
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_host_task(&self.context, request)
        }))
        .unwrap_or_else(|panic| Err(crate::run::panic_payload(panic)))
    }

    /// The files a `forEachFile` selector picks, as `[path, text]` pairs, and
    /// the language the callback's files are in when the selector or the
    /// package names exactly one.
    pub fn select_files(&self, selector: Value) -> Result<SelectedFiles, String> {
        let selector: Selector =
            serde_json::from_value(selector).map_err(|e| format!("bad selector: {e}"))?;
        let (selector, files) = for_each_file::select_files(&self.context, selector)?;
        Ok((selector.language, files))
    }

    /// The target view for one hosted callback. Its creates are staged.
    pub fn target_files(&self) -> TargetFiles {
        TargetFiles::new(
            self.context.target.clone(),
            self.context
                .overlay
                .as_ref()
                .map(crate::tasks::overlay::Overlay::pending_files)
                .unwrap_or_default(),
        )
    }

    /// Commit what a `forEachFile` step's callbacks did to its files:
    /// `[{ path, original, effects: [{ op: "write", text } | { op: "rename", to } | { op: "delete" }] }]`.
    /// Returns `{ changes, failures }`; files whose effects are invalid are
    /// failures.
    pub fn commit_files(
        &self,
        position: u64,
        label: String,
        files: Value,
        created: Vec<(String, String)>,
    ) -> Result<Value, String> {
        self.open().map_err(|e| e.to_string())?;
        let files: Vec<FileEffects> =
            serde_json::from_value(files).map_err(|e| format!("bad file effects: {e}"))?;
        let task = TaskContext {
            run: &self.context,
            position,
            label,
            cancel: Arc::clone(&self.context.cancel),
            since: None,
            alongside: false,
        };
        let (changes, failures) = for_each_file::commit_effects(&task, files, created)?;
        let mut committed = json!({ "changes": changes, "failures": failures });
        // What the step's `ask()` calls used, as the CLI reports it.
        if let Some(usage) = self.context.assess.take(position) {
            task.log(usage.describe());
            committed["assessed"] = json!(usage);
        }
        self.context.assess.finish_step(position);
        Ok(committed)
    }

    /// Commit what the step at `position` staged (an `astGrep` step run with
    /// `stage`, once the host's reducer is done), with the files its reducer
    /// created, through the same checks as every commit. Returns the
    /// `changes`.
    pub fn commit_staged(
        &self,
        position: u64,
        label: String,
        created: Vec<(String, String)>,
    ) -> Result<Value, String> {
        self.open().map_err(|e| e.to_string())?;
        let mut planned = self
            .context
            .staged
            .take(position)
            .ok_or_else(|| format!("step {position} has no staged changes"))?;
        planned.extend(
            created
                .into_iter()
                .map(|(path, text)| crate::tasks::changes::PlannedChange::create(path, text)),
        );
        let task = TaskContext {
            run: &self.context,
            position,
            label,
            cancel: Arc::clone(&self.context.cancel),
            since: None,
            alongside: false,
        };
        crate::tasks::changes::commit(&task, &planned, self.context.dry_run)
    }

    /// Drop what the step at `position` staged: its reducer failed, or the
    /// step ran out of time, so nothing it planned is written.
    pub fn discard_staged(&self, position: u64) {
        self.context.staged.take(position);
    }

    /// Answer an `ask()` call of the step at `position` (the request as
    /// `ask` of `codemod/ai` sends it). Blocks until the model answers. Returns
    /// `{ ok: true, value }` or `{ ok: false, error }` as JSON.
    pub fn assess(&self, position: u64, request: &str) -> String {
        if let Err(error) = self.open() {
            return json!({ "ok": false, "error": error.to_string() }).to_string();
        }
        match crate::assess::ask(&self.context, position, &self.context.cancel, request) {
            Ok(value) => format!(r#"{{"ok":true,"value":{value}}}"#),
            Err(error) => json!({ "ok": false, "error": error }).to_string(),
        }
    }

    /// Report a step's progress through its files.
    pub fn progress(&self, position: u64, processed: usize, total: usize) {
        self.context.events.emit(Event::StepProgress {
            at: self.context.at(position),
            processed,
            total,
        });
    }

    /// The semantic analysis of a step whose code runs in the host, as the
    /// engine gives a step it runs: the same provider (the whole target,
    /// read when a lookup asks; in a dry run, as earlier steps left it) and
    /// the same `codemod/semantic`, answering in a runtime of its own.
    pub fn semantic(&self, request: SemanticRequest) -> Result<HostedSemantic, String> {
        self.open().map_err(|e| e.to_string())?;
        let task = TaskContext {
            run: &self.context,
            position: request.position,
            label: request.label,
            cancel: Arc::clone(&self.context.cancel),
            since: None,
            alongside: false,
        };
        let mut isolates = crate::tasks::isolate::StepIsolates::new(&task)?;
        if let Some(compat) = &mut isolates.compat {
            // The step's code uses an analysis, or it would not ask.
            compat.workspace = true;
        }
        let built = request
            .callback_id
            .as_deref()
            .and_then(|id| self.context.callbacks.get(id));
        let types = match built {
            // A callback the build gave a module (one imported from its
            // file): the checker follows what the module imports, helpers
            // included, as it does when the engine runs the step. Decided
            // here, before the first lookup, since a checker cannot join
            // an analysis that has answered.
            // A callback that asks `types` first still gets it, as before.
            Some(module) => {
                request.types || crate::tasks::isolate::imported_analyses(module).contains(&"types")
            }
            None => {
                request.types
                    || std::fs::read_to_string(&self.context.workflow_path).is_ok_and(|module| {
                        crate::tasks::isolate::calls_types(&module, &request.callback)
                    })
            }
        };
        let walk = crate::tasks::isolate::semantic_walk(request.scope.as_deref())?;
        let mode = crate::tasks::isolate::with_walk(
            crate::tasks::isolate::workspace_mode(&task, types)?,
            walk,
        );
        isolates.semantic_provider = match &request.files {
            Some(files) => {
                let files: Vec<PathBuf> = files
                    .iter()
                    .map(|path| self.context.target.join(path))
                    .collect();
                // Asked for by code that uses codemod/semantic: 2.2's resolution.
                // The files the step's callbacks get: `containing` is applied.
                for_each_file::step_provider(&task, &mode, &files, None, true, false)
            }
            // A function step's analysis reads files only when a lookup asks.
            None => {
                butterflow_core::jssg_runner::semantic_provider(&mode, &[], &self.context.target)
            }
        };
        let options = isolates.worker_options(&task, request.language);
        HostedSemantic::start(options)
    }
}

/// What a step that runs in the host needs semantic analysis for.
pub struct SemanticRequest {
    pub position: u64,
    pub label: String,
    /// A `forEachFile` step's files, relative to the target; `None` for a
    /// function step.
    pub files: Option<Vec<String>>,
    /// The step's language: what `join()` matches in when it names none.
    pub language: Option<String>,
    /// The id of the step's callback. When the build gave it a module (a
    /// callback imported from its file), what that module imports decides
    /// whether the TypeScript 7 checker runs, as for the engine's steps,
    /// and `callback` and `types` are not read.
    pub callback_id: Option<String>,
    /// The step's callback, as source: whether it calls `types` decides
    /// whether the TypeScript 7 checker runs, as an import of `types` does
    /// for the engine's steps.
    pub callback: String,
    /// Run the checker whatever the callback reads like (it called `types`).
    pub types: bool,
    /// A `forEachFile` step's `semanticScope` (`"workspace"` when absent).
    pub scope: Option<String>,
}

type SemanticCall = (String, std::sync::mpsc::Sender<String>);

/// A step's semantic analysis, answering `codemod/semantic` requests (see
/// `codemod_sandbox::SemanticBridge`) on a thread of its own, one at a
/// time. Dropping it ends the thread.
pub struct HostedSemantic {
    sender: Mutex<Option<std::sync::mpsc::Sender<SemanticCall>>>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl HostedSemantic {
    fn start(
        options: codemod_sandbox::WorkerOptions<codemod_sandbox::sandbox::resolvers::OxcResolver>,
    ) -> Result<Self, String> {
        let (sender, calls) = std::sync::mpsc::channel::<SemanticCall>();
        let (ready, started) = std::sync::mpsc::channel::<Result<(), String>>();
        let thread = std::thread::Builder::new()
            .name("codemod-semantic".into())
            .spawn(move || {
                crate::tasks::block_on(async move {
                    let worker = match crate::tasks::isolate::start(options, None, None).await {
                        Ok(worker) => worker,
                        Err(error) => {
                            let _ = ready.send(Err(error));
                            return;
                        }
                    };
                    let _ = ready.send(Ok(()));
                    let mut bridge = codemod_sandbox::SemanticBridge::new();
                    while let Ok((request, reply)) = calls.recv() {
                        let bridge = &mut bridge;
                        let request = &request;
                        let answer = rquickjs::async_with!(worker.context => |ctx| {
                            bridge.call(&ctx, request).await
                        })
                        .await;
                        let _ = reply.send(answer);
                    }
                    worker.shutdown(crate::tasks::isolate::SHUTDOWN_GRACE).await;
                });
            })
            .map_err(|e| format!("could not start semantic analysis: {e}"))?;
        started
            .recv()
            .map_err(|_| "semantic analysis stopped as it started".to_string())??;
        Ok(Self {
            sender: Mutex::new(Some(sender)),
            thread: Mutex::new(Some(thread)),
        })
    }

    /// Answer one request (JSON): `{ ok, roots }` or `{ error }`, as JSON.
    pub fn call(&self, request: String) -> String {
        let closed = || {
            json!({ "error": { "name": "Error", "message": "this step's semantic analysis has ended" } }).to_string()
        };
        let (reply, answer) = std::sync::mpsc::channel();
        let sent = {
            let sender = self.sender.lock().unwrap_or_else(|e| e.into_inner());
            match sender.as_ref() {
                Some(sender) => sender.send((request, reply)).is_ok(),
                None => false,
            }
        };
        if !sent {
            return closed();
        }
        answer.recv().unwrap_or_else(|_| closed())
    }

    /// End the analysis and wait for its thread.
    pub fn close(&self) {
        self.sender.lock().unwrap_or_else(|e| e.into_inner()).take();
        let thread = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(thread) = thread {
            let _ = thread.join();
        }
    }
}

impl Drop for HostedSemantic {
    fn drop(&mut self) {
        self.close();
    }
}
