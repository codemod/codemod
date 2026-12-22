//! The public entry point: start, resume and cancel runs.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use butterflow_state::run_store::{
    MemoryStore, RunLease, RunRecord, RunSettings, RunStatus, RunStore, StepRecord, StepStatus,
    StoreError, TargetHolder,
};
use chrono::Utc;
use serde_json::{json, Value};

use crate::build::{build, BuildError, Built};
use crate::events::{bounded, Event, EventSink, PartialStep, StepResult, OUTPUT_LIMIT};
use crate::interaction::{Approval, Ask, Decision, Interaction};
use crate::run::{
    execute, CancelWatch, Ending, RunContext, RunError, RunHalt, StopReason, TestPlan,
};
use crate::Services;
use butterflow_state::run_store::{NotResumable, WriteState};

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Build(#[from] BuildError),
    #[error("{0}")]
    Compat(String),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("Could not read the run's file-write evidence: {0}. Review the worktree and fix the run store, or resume with --allow-dirty.")]
    WriteState(StoreError),
    #[error(transparent)]
    Run(#[from] RunError),
    #[error("run '{0}' not found")]
    NotFound(String),
    #[error("run '{0}' already finished; start a new run instead")]
    AlreadyFinished(String),
    #[error("run '{run}' was {}: it is over. Resume it anyway with --force", status.as_str())]
    Ended { run: String, status: RunStatus },
    #[error("a run with id '{0}' already exists")]
    Exists(String),
    #[error("run '{0}' is being executed by another process; wait for it, or stop it with `codemod workflow cancel --id {0}`")]
    Busy(String),
    #[error("{}", target_busy(.0))]
    TargetBusy(TargetHolder),
    #[error("'{0}' cannot name an event: use 1 to 100 letters, digits, '.', '_' or '-'")]
    EventName(String),
    #[error("{}", other_version(run, made_by.as_deref(), stale))]
    OtherVersion {
        run: String,
        /// The version that made the run's steps; `None` for runs from
        /// before versions were recorded.
        made_by: Option<String>,
        /// The labels of the finished steps that would run again.
        stale: Vec<String>,
    },
    #[error("run '{run}' was started {started}, and can only be resumed there: {resuming} records steps differently")]
    OtherHost {
        run: String,
        started: &'static str,
        resuming: &'static str,
    },
    #[error("step {position} ({label}) may already have run before the interruption. Check its effects, then resume with --rerun-step {position} or --skip-step {position}")]
    InterruptedStep { position: u64, label: String },
    #[error("step {0} cannot be both rerun and skipped")]
    ConflictingStepChoice(u64),
    #[error("step {0} is not an interrupted side-effect step in this run")]
    InvalidStepChoice(u64),
    #[error("{}", missing_secrets(run, params, sources))]
    MissingSecrets {
        run: String,
        /// Secret parameters the run was started with, which are not stored.
        params: Vec<String>,
        /// Other sources (`env.NAME`) of values its recorded steps need.
        sources: Vec<String>,
    },
    #[error("run '{run}' keeps the parameters it was started with ({}): a resume can only give parameters marked secret again, which a run does not store", names.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(", "))]
    NotSecretParams { run: String, names: Vec<String> },
    /// A record of the run cannot be read back with certainty: nothing is
    /// guessed, filled in or run again.
    #[error(
        "run '{run}' cannot be resumed safely: {detail}. Nothing was changed; start a new run"
    )]
    UnverifiableRecord { run: String, detail: String },
    /// The workflow marks a parameter `@secret` where it cannot be told
    /// which: the run would store it as given, so it does not start.
    #[error("{0}")]
    UndetectedSecret(String),
}

/// Why a run that handled secrets cannot be resumed as it is.
fn missing_secrets(run: &str, params: &[String], sources: &[String]) -> String {
    let mut needs = Vec::new();
    if !params.is_empty() {
        needs.push(format!(
            "its secret parameters are not stored: pass them again ({})",
            params
                .iter()
                .map(|name| format!("--param {name}=..."))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    let vars: Vec<&str> = sources
        .iter()
        .filter_map(|source| source.strip_prefix("env."))
        .collect();
    if !vars.is_empty() {
        needs.push(format!(
            "its recorded steps used the value of {}, which is not set now: set it again",
            vars.join(", ")
        ));
    }
    let others: Vec<&str> = sources
        .iter()
        .filter(|source| !source.starts_with("env."))
        .map(String::as_str)
        .collect();
    if !others.is_empty() {
        needs.push(format!(
            "its recorded steps used {}, which it was not given: pass it again with --param",
            others.join(", ")
        ));
    }
    format!(
        "run '{run}' cannot be resumed yet: {}. Then: codemod workflow resume --id {run}",
        needs.join("; ")
    )
}

/// Why a run cannot start on a target another run holds.
fn target_busy(holder: &TargetHolder) -> String {
    let run = &holder.run_id;
    format!(
        "another run ({run}) is already running on {}: wait for it, follow it with `codemod workflow attach --id {run}`, or stop it with `codemod workflow cancel --id {run}`",
        holder.target.display()
    )
}

/// Why a run another codemod version made is not resumed.
fn other_version(run: &str, made_by: Option<&str>, stale: &[String]) -> String {
    let (steps, them) = match stale.len() {
        1 => ("step", "it"),
        _ => ("steps", "them"),
    };
    let made = match made_by {
        Some(version) => format!("codemod {version}"),
        None => "an earlier codemod (2.0.0-alpha.9 or before)".to_string(),
    };
    let same = match made_by {
        Some(version) => format!(
            "Resume it with that version (npx codemod@{version} workflow resume --id {run}), or pass"
        ),
        None => "Pass".to_string(),
    };
    format!(
        "run '{run}' was made by {made}, and codemod {CODEMOD_VERSION} builds the workflow's functions differently: {} finished {steps} ({}) would run again. {same} --force to run {them} again",
        stale.len(),
        stale.join(", ")
    )
}

/// The host a run's JavaScript runs in, as people know it.
fn host_name(host: &str) -> &'static str {
    match host {
        QUICKJS_HOST => "by the codemod CLI",
        _ => "with runWorkflow in Node.js",
    }
}

/// The codemod version, recorded on each run: its step keys depend on it.
pub const CODEMOD_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The callback ids (`cb_<16 hex digits>`) a step key names.
fn callback_ids(key: &str) -> impl Iterator<Item = &str> {
    key.match_indices("cb_").filter_map(|(at, _)| {
        let id = key.get(at..at + 19)?;
        id[3..].bytes().all(|b| b.is_ascii_hexdigit()).then_some(id)
    })
}

/// The engine's own JavaScript runtime, as recorded in a run's settings.
pub(crate) const QUICKJS_HOST: &str = "quickjs";

/// A workflow ready to run.
#[derive(Debug, Clone)]
pub struct LoadedWorkflow {
    pub path: PathBuf,
    pub built: Built,
}

/// Read and build a workflow file: TypeScript or JavaScript (`.ts`, `.mts`,
/// `.js`, `.mjs`), or `.yaml`/`.yml`/`.json` through the compatibility layer.
pub fn load_workflow(path: &Path) -> Result<LoadedWorkflow, EngineError> {
    let source = std::fs::read_to_string(path).map_err(|source| EngineError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let file = path.display().to_string();
    let typescript = if is_typescript(path) {
        source
    } else {
        crate::compat::translate_file(path)
            .map_err(EngineError::Compat)?
            .source
    };
    let built = build(&file, &typescript)?;
    crate::build::check_imports(path, &typescript, &built)?;
    Ok(LoadedWorkflow {
        path: path.to_path_buf(),
        built,
    })
}

/// Whether a workflow file is code (TypeScript or JavaScript), not YAML.
pub fn is_typescript(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("ts" | "mts" | "js" | "mjs")
    )
}

pub struct StartRequest {
    /// The new run's id; one is made up when `None`. A host that announces
    /// the run before it starts (the CLI's control channel) picks it.
    pub run_id: Option<String>,
    pub workflow: LoadedWorkflow,
    pub target: PathBuf,
    pub params: Value,
    pub name: Option<String>,
    /// Run every step but change nothing on disk and persist nothing.
    pub dry_run: bool,
    /// Run as a test: steps may be stopped at or stubbed, and nothing is
    /// persisted (changes on disk are made, in the target the test set up).
    pub test: Option<TestPlan>,
    /// Before a step changes the target, check it has no uncommitted
    /// changes (and is in a git repository), and ask the [`Interaction`]
    /// (`Approval::UncommittedChanges`) when it does. A run that never
    /// changes anything is never checked. Ignored for dry runs and tests.
    pub check_uncommitted: bool,
}

/// How to resume a run.
#[derive(Debug, Clone, Default)]
pub struct ResumeOptions {
    /// Skip the check for uncommitted changes (`--allow-dirty`).
    pub allow_dirty: bool,
    /// Continue a run that was canceled or rejected, or one another codemod
    /// version made whose finished function steps would run again (`--force`).
    pub force: bool,
    /// Explicit choices for steps whose outcome was not recorded.
    pub rerun_steps: Vec<u64>,
    pub skip_steps: Vec<u64>,
    /// Secret parameters given again (`--param`): a run records them as
    /// `[redacted:param.<name>]`, so resuming one needs them.
    pub params: serde_json::Map<String, Value>,
}

/// What a run ended as.
#[derive(Debug, Clone)]
pub struct RunReport {
    pub run: RunRecord,
    pub ending: Ending,
    /// Every recorded step, ordered by position.
    pub steps: Vec<StepRecord>,
    /// The live run's redactor, including secrets first learned during
    /// execution. It is never part of a serialized report or run record.
    pub redactor: Arc<crate::redact::Redactor>,
}

impl RunReport {
    /// How many files failed in the run's steps.
    pub fn failed_files(&self) -> usize {
        self.steps.iter().map(StepRecord::failed_files).sum()
    }

    /// The report as the `codemod/testing` helpers and the Node.js host
    /// return it.
    pub fn to_json(&self) -> Value {
        let (output, error, awaiting, stopped_at) = match &self.ending {
            Ending::Succeeded(output) => (output.clone(), None, None, None),
            Ending::Failed(error) => (Value::Null, Some(error), None, None),
            Ending::FailedWithOutput { error, output, .. } => {
                (output.clone(), Some(error), None, None)
            }
            Ending::Canceled => (Value::Null, None, None, None),
            // Paused at a question: the run still waits for it.
            Ending::Paused => (Value::Null, None, self.run.awaiting.as_ref(), None),
            Ending::Rejected(message) => (Value::Null, Some(message), None, None),
            Ending::AwaitingApproval(message) => (Value::Null, None, Some(message), None),
            Ending::Stopped(label) => (Value::Null, None, None, Some(label)),
        };
        let steps: Vec<Value> = self
            .steps
            .iter()
            .map(|step| {
                json!({
                    "position": step.position,
                    "label": step.label,
                    "status": step.status,
                    "result": step.result,
                    "error": step.error,
                    "given": step.given,
                })
            })
            .collect();
        json!({
            "runId": self.run.id,
            "status": self.ending.status(),
            "output": output,
            "error": error,
            "awaiting": awaiting,
            "stoppedAt": stopped_at,
            "exitCode": match &self.ending {
                Ending::FailedWithOutput { exit_code, .. } => Some(*exit_code),
                // Finished with files failed: as the CLI exits.
                Ending::Succeeded(_) => self.run.exit_code,
                _ => None,
            },
            "steps": steps,
        })
    }
}

/// How a run asked to stop ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopMode {
    /// Paused: resuming it continues where it stopped.
    Pause,
    /// Canceled: it is over (resuming it takes `--force`).
    Cancel,
}

impl StopMode {
    fn reason(self) -> StopReason {
        match self {
            StopMode::Pause => StopReason::Pause,
            StopMode::Cancel => StopReason::Cancel,
        }
    }
}

/// Stops the runs an engine executes: the ones in progress, and any it
/// starts afterwards (a Ctrl-C while a run is still being set up).
#[derive(Clone, Default)]
pub struct StopHandle {
    inner: Arc<StopState>,
}

#[derive(Default)]
struct StopState {
    /// The strongest stop asked for so far (`StopReason` as a number).
    requested: AtomicU8,
    runs: Mutex<Vec<Arc<RunHalt>>>,
}

impl StopHandle {
    /// Pause the runs (Ctrl-C).
    pub fn stop(&self) {
        self.stop_with(StopMode::Pause);
    }

    pub fn stop_with(&self, mode: StopMode) {
        let reason = mode.reason();
        self.inner
            .requested
            .fetch_max(reason as u8, Ordering::SeqCst);
        for run in self.runs().iter() {
            run.stop(reason);
        }
    }

    fn runs(&self) -> std::sync::MutexGuard<'_, Vec<Arc<RunHalt>>> {
        self.inner.runs.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The halt of a run that starts now, stopped already if a stop came.
    fn enroll(&self) -> Arc<RunHalt> {
        let halt = Arc::new(RunHalt::new(Arc::new(AtomicBool::new(false))));
        match self.inner.requested.load(Ordering::SeqCst) {
            0 => {}
            1 => halt.stop(StopReason::Pause),
            _ => halt.stop(StopReason::Cancel),
        }
        self.runs().push(Arc::clone(&halt));
        halt
    }

    fn release(&self, halt: &Arc<RunHalt>) {
        self.runs().retain(|run| !Arc::ptr_eq(run, halt));
    }
}

pub struct Engine {
    store: Arc<dyn RunStore>,
    events: Arc<dyn EventSink>,
    interaction: Arc<dyn Interaction>,
    services: Arc<Services>,
    stop: StopHandle,
}

/// A run being executed: its record, and the hold on it in the store.
pub(crate) struct Execution {
    pub record: RunRecord,
    pub context: Arc<RunContext>,
    stop: StopHandle,
    _lease: Box<dyn RunLease>,
    /// The hold on the run's target, so no other run changes it meanwhile;
    /// `None` for dry runs and tests.
    _target: Option<Box<dyn RunLease>>,
}

impl Execution {
    /// Record how the run ended, report it, and let go of the run.
    pub fn conclude(mut self, ending: Ending) -> Result<RunReport, EngineError> {
        let steps = self.save_ending(&ending)?;
        Ok(RunReport {
            run: crate::redact::shown_run(&self.record),
            // What the CLI prints of it is output too.
            ending: self.context.redactor.ending(&ending),
            steps,
            redactor: Arc::clone(&self.context.redactor),
        })
    }

    /// Save how the run ended and report it. The execution stays with the
    /// caller, so a save that fails can be tried again.
    pub fn save_ending(&mut self, ending: &Ending) -> Result<Vec<StepRecord>, EngineError> {
        let context = &self.context;
        let mut record = self.record.clone();
        record.conclude(ending.outcome());
        // A run that finished with files failed says so, as its process
        // does with its exit code: `workflow status` and `list` read it here.
        if matches!(ending, Ending::Succeeded(_)) {
            let failed = context
                .store
                .load_steps(&record.id)?
                .iter()
                .map(StepRecord::failed_files)
                .sum();
            record.note_failed_files(failed);
        }
        match ending {
            Ending::AwaitingApproval(_) => record.question = context.halt.question(),
            // Paused while a question was open: the run still waits for it,
            // and `workflow resume --approve <id>` gives it.
            Ending::Paused => {
                if let Some(question) = context.halt.question() {
                    record.awaiting = context.awaiting().or_else(|| {
                        context
                            .store
                            .load_steps(&record.id)
                            .ok()?
                            .into_iter()
                            .find(|step| step.status == StepStatus::AwaitingApproval)
                            .and_then(|step| step.error)
                    });
                    record.question = Some(question);
                }
            }
            _ => {}
        }
        // Still to check when the run never got past the check.
        record.settings.check_uncommitted = context
            .write_gate
            .as_ref()
            .is_some_and(|gate| !gate.passed());
        {
            let _state = context.store.lock_run_state(&record.id)?;
            context.store.put_run(&record)?;
        }
        // The report carries the record as stored.
        self.record = context.redactor.run(&record);
        self.stop.release(&context.halt);
        if let Some(overlay) = &context.overlay {
            for diff in overlay.diffs() {
                context.events.emit(Event::RunDiff {
                    path: diff.path,
                    diff: diff.diff_text,
                    additions: diff.additions,
                    deletions: diff.deletions,
                });
            }
        }
        // As shown: literal text the run produced as it was.
        let steps: Vec<StepRecord> = context
            .store
            .load_steps(&self.record.id)?
            .iter()
            .map(crate::redact::shown_step)
            .collect();
        let partial_steps = PartialStep::of(&steps);
        let (output, output_omitted) = bounded(ending.output(), OUTPUT_LIMIT);
        context.events.emit(Event::RunFinished {
            run_id: self.record.id.clone(),
            status: self.record.status,
            error: self.record.error.clone(),
            awaiting: self.record.awaiting.clone(),
            question: self.record.question.clone(),
            failed_files: steps.iter().map(StepRecord::failed_files).sum(),
            partial_steps,
            output,
            output_omitted,
            steps: StepResult::of(&steps),
        });
        Ok(steps)
    }
}

impl Engine {
    pub fn new(
        store: Arc<dyn RunStore>,
        events: Arc<dyn EventSink>,
        interaction: Arc<dyn Interaction>,
        services: Services,
    ) -> Self {
        Self {
            store,
            events,
            interaction,
            services: Arc::new(services),
            stop: StopHandle::default(),
        }
    }

    pub fn store(&self) -> &Arc<dyn RunStore> {
        &self.store
    }

    /// Stops this engine's runs (Ctrl-C).
    pub fn stop_handle(&self) -> StopHandle {
        self.stop.clone()
    }

    pub fn start(&self, request: StartRequest) -> Result<RunReport, EngineError> {
        let execution = self.begin_new(
            request.run_id,
            &request.workflow.path,
            &request.target,
            request.params,
            request.name,
            request.workflow.built.callbacks.clone(),
            request.dry_run,
            request.test,
            request.check_uncommitted,
            QUICKJS_HOST,
        )?;
        self.drive(execution, &request.workflow.built)
    }

    /// Continue a run that failed, was paused or interrupted, or waits for
    /// an approval.
    pub fn resume(&self, run_id: &str) -> Result<RunReport, EngineError> {
        self.resume_with(run_id, ResumeOptions::default())
    }

    /// [`Self::resume`], with options. A run that was started with the
    /// check for uncommitted changes checks again unless the person
    /// approved dirty writes or set `options.allow_dirty`. A run
    /// that was canceled or rejected is continued only with `options.force`.
    pub fn resume_with(
        &self,
        run_id: &str,
        options: ResumeOptions,
    ) -> Result<RunReport, EngineError> {
        // Load the workflow first: one that no longer builds leaves the run
        // as it was.
        let record = self
            .store
            .get_run(run_id)?
            .ok_or_else(|| EngineError::NotFound(run_id.to_string()))?;
        let workflow = load_workflow(&record.workflow_path)?;
        let execution = self.begin_resumed(
            record,
            workflow.built.callbacks.clone(),
            QUICKJS_HOST,
            options,
        )?;
        self.drive(execution, &workflow.built)
    }

    fn drive(&self, execution: Execution, built: &Built) -> Result<RunReport, EngineError> {
        let ending = execute(built, Arc::clone(&execution.context))
            // A run that could not execute still ends: as failed.
            .unwrap_or_else(|error| Ending::Failed(error.to_string()));
        execution.conclude(ending)
    }

    /// Create a run and take it for this engine.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn begin_new(
        &self,
        run_id: Option<String>,
        workflow_path: &Path,
        target: &Path,
        params: Value,
        name: Option<String>,
        callbacks: std::collections::BTreeMap<String, String>,
        dry_run: bool,
        test: Option<TestPlan>,
        check_uncommitted: bool,
        host: &str,
    ) -> Result<Execution, EngineError> {
        let check_uncommitted = check_uncommitted && !dry_run && test.is_none();
        let mut record = RunRecord {
            id: run_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            name,
            workflow_path: absolute(workflow_path),
            target: absolute(target),
            params,
            status: RunStatus::Running,
            started_at: Utc::now(),
            ended_at: None,
            awaiting: None,
            question: None,
            error: None,
            output: None,
            exit_code: None,
            settings: self.settings(host),
            codemod_version: Some(CODEMOD_VERSION.to_string()),
            redactions: None,
        };
        record.settings.check_uncommitted = check_uncommitted;
        // Dry runs and tests leave no run behind.
        let store: Arc<dyn RunStore> = if dry_run || test.is_some() {
            Arc::new(MemoryStore::default())
        } else {
            Arc::clone(&self.store)
        };
        let redactor = Arc::new(crate::redact::Redactor::with_env(
            crate::redact::environment(),
        ));
        redactor.set_key(store.local_key()?);
        // A parameter marked secret that cannot be told is refused, rather
        // than stored as given.
        let secret = crate::params::checked_secret_params(&record.workflow_path)
            .map_err(EngineError::UndetectedSecret)?;
        redactor.add_params(&secret, &record.params);
        let params = record.params.clone();
        let store: Arc<dyn RunStore> = Arc::new(crate::redact::RedactingStore {
            inner: store,
            redactor: Arc::clone(&redactor),
        });
        // Before the run is saved: a run refused here leaves nothing behind.
        let target_lease = if dry_run || test.is_some() {
            None
        } else {
            Some(lock_target(store.as_ref(), &record.target, &record.id)?)
        };
        let lease = {
            let _state = store.lock_run_state(&record.id)?;
            if store.get_run(&record.id)?.is_some() {
                return Err(EngineError::Exists(record.id));
            }
            store.put_run(&record)?;
            store
                .acquire(&record.id)?
                .ok_or_else(|| EngineError::Busy(record.id.clone()))?
        };
        if !check_uncommitted && host == QUICKJS_HOST && !dry_run && test.is_none() {
            self.store.put_write_state(
                &record.id,
                &WriteState {
                    allow_dirty: true,
                    ..WriteState::default()
                },
            )?;
        }
        let gate = if check_uncommitted {
            Some(Arc::new(crate::write_gate::WriteGate::new(
                &record.target,
                &record.id,
                Arc::clone(&self.store),
                false,
                None,
            )?))
        } else {
            None
        };
        let mut execution = self.begin(
            store, record, params, redactor, lease, callbacks, dry_run, test, false, gate,
        );
        execution._target = target_lease;
        Ok(execution)
    }

    /// Take a stored run to continue it, marked running again.
    pub(crate) fn begin_resumed(
        &self,
        mut record: RunRecord,
        callbacks: std::collections::BTreeMap<String, String>,
        host: &str,
        options: ResumeOptions,
    ) -> Result<Execution, EngineError> {
        // Match the start lock order and read the current record under
        // the run lease: cancel could have changed the original.
        let (target_lease, state, lease) = while_busy(|| {
            let target_lease = lock_target(self.store.as_ref(), &record.target, &record.id)
                .map_err(|error| match &error {
                    EngineError::TargetBusy(holder) if holder.run_id == record.id => {
                        EngineError::Busy(record.id.clone())
                    }
                    _ => error,
                })?;
            let state = self.store.lock_run_state(&record.id)?;
            let lease = self
                .store
                .acquire(&record.id)?
                .ok_or_else(|| EngineError::Busy(record.id.clone()))?;
            Ok((target_lease, state, lease))
        })?;
        record = self
            .store
            .get_run(&record.id)?
            .ok_or_else(|| EngineError::NotFound(record.id.clone()))?;
        // Step keys identify callbacks the way the host that ran them does.
        if let Some(started) = record.settings.host.as_deref().filter(|h| *h != host) {
            return Err(EngineError::OtherHost {
                run: record.id.clone(),
                started: host_name(started),
                resuming: if host == QUICKJS_HOST {
                    "the codemod CLI"
                } else {
                    "runWorkflow"
                },
            });
        }
        // Function steps are keyed by a hash of the code the build generates,
        // which another version may generate differently. Then finished
        // steps would silently run again: refused, unless forced.
        if host == QUICKJS_HOST
            && !options.force
            && record.codemod_version.as_deref() != Some(CODEMOD_VERSION)
        {
            let stale: Vec<String> = self
                .store
                .load_steps(&record.id)?
                .into_iter()
                .filter(|step| matches!(step.status, StepStatus::Succeeded | StepStatus::Partial))
                .filter(|step| callback_ids(&step.key).any(|id| !callbacks.contains_key(id)))
                .map(|step| step.label)
                .collect();
            if !stale.is_empty() {
                return Err(EngineError::OtherVersion {
                    run: record.id.clone(),
                    made_by: record.codemod_version.clone(),
                    stale,
                });
            }
        }
        // Secrets are not stored: what the run needs of them comes from
        // this resume (`--param`, the environment), checked before anything
        // changes.
        let (redactor, params) = self.secrets_for_resume(&record, &options)?;
        // In memory the run has its parameters as given; the store writes
        // them in stored form again (see `Redactions`).
        record.params = params.clone();
        record.redactions = None;
        record
            .reopen(options.force)
            .map_err(|refused| match refused {
                NotResumable::AlreadySucceeded => EngineError::AlreadyFinished(record.id.clone()),
                NotResumable::Ended(status) => EngineError::Ended {
                    run: record.id.clone(),
                    status,
                },
            })?;
        self.store.clear_cancel(&record.id)?;
        // Don't hold the state lock across a prompt. A cancel request
        // after this point belongs to this execution and won't be cleared.
        drop(state);
        if let Err(error) = self.resolve_interrupted_steps(&record.id, &options) {
            // A `workflow cancel` while the question was open found the run
            // held, so it only left a request. "Decide later" ends this
            // resume without executing the run: honor the request now, as
            // `cancel_run` would for a run nobody executes, rather than
            // leave it for the next resume to clear.
            if matches!(error, EngineError::InterruptedStep { .. })
                && self.store.cancel_requested(&record.id)?
            {
                let _state = self.store.lock_run_state(&record.id)?;
                if let Some(mut stored) = self.store.get_run(&record.id)? {
                    stored.conclude(butterflow_state::run_store::Outcome::Canceled);
                    self.store.put_run(&stored)?;
                }
                self.store.clear_cancel(&record.id)?;
                return Err(EngineError::Ended {
                    run: record.id.clone(),
                    status: RunStatus::Canceled,
                });
            }
            return Err(error);
        }
        // Steps recorded from here on are this version's.
        record.codemod_version = Some(CODEMOD_VERSION.to_string());
        // Older CLI records could disable the check after a clean write,
        // without asking. Only a recorded, explicit bypass survives resume.
        let write_state = if options.allow_dirty {
            self.store.put_write_state(
                &record.id,
                &WriteState {
                    allow_dirty: true,
                    ..WriteState::default()
                },
            )?;
            None
        } else if host == QUICKJS_HOST || record.settings.check_uncommitted {
            self.store
                .get_write_state(&record.id)
                .map_err(EngineError::WriteState)?
        } else {
            None
        };
        if options.allow_dirty {
            record.settings.check_uncommitted = false;
        } else if host == QUICKJS_HOST
            && !write_state.as_ref().is_some_and(|state| state.allow_dirty)
        {
            record.settings.check_uncommitted = true;
        }
        let gate = if record.settings.check_uncommitted {
            Some(Arc::new(
                crate::write_gate::WriteGate::new(
                    &record.target,
                    &record.id,
                    Arc::clone(&self.store),
                    true,
                    write_state,
                )
                .map_err(EngineError::WriteState)?,
            ))
        } else {
            None
        };
        let store: Arc<dyn RunStore> = Arc::new(crate::redact::RedactingStore {
            inner: Arc::clone(&self.store),
            redactor: Arc::clone(&redactor),
        });
        {
            let _state = store.lock_run_state(&record.id)?;
            store.put_run(&record)?;
        }
        let mut execution = self.begin(
            store, record, params, redactor, lease, callbacks, false, None, true, gate,
        );
        execution._target = Some(target_lease);
        Ok(execution)
    }

    /// The secrets a resumed run knows, and its parameters with the secret
    /// ones given again. Fails, saying what to give, when the run was
    /// started with secret parameters this resume does not give, or its
    /// recorded steps used a value it cannot get now.
    fn secrets_for_resume(
        &self,
        record: &RunRecord,
        options: &ResumeOptions,
    ) -> Result<(Arc<crate::redact::Redactor>, Value), EngineError> {
        use crate::redact::{marker, missing_for_resume, Redactor};
        let unverifiable = |detail: String| EngineError::UnverifiableRecord {
            run: record.id.clone(),
            detail,
        };
        let redactor = Arc::new(Redactor::with_env(crate::redact::environment()));
        redactor.set_key(self.store.local_key()?);
        // Only what the engine recorded replacing counts: a parameter whose
        // stored value merely looks like a marker is not taken for one.
        let replaced: Vec<String> = record
            .redactions
            .as_ref()
            .map(|r| r.params.clone())
            .unwrap_or_default();
        let mut secret = crate::params::secret_params(&record.workflow_path);
        for name in &replaced {
            if !secret.contains(name) {
                secret.push(name.clone());
            }
        }
        let given: serde_json::Map<String, Value> = replaced
            .iter()
            .filter_map(|name| Some((name.clone(), options.params.get(name)?.clone())))
            .collect();
        redactor.add_params(&secret, &Value::Object(given.clone()));
        // Nested codemods' steps too: they replay the same way.
        let mut steps = Vec::new();
        let mut runs = vec![record.id.clone()];
        while let Some(run) = runs.pop() {
            for step in self.store.load_steps(&run)? {
                if crate::events::step_kind(&step.key).as_deref() == Some("codemod") {
                    runs.push(format!("{run}~{}", step.position));
                }
                steps.push(step);
            }
        }
        // A value recorded as an environment variable's comes back from
        // that variable, whatever its name or length.
        redactor.add_env_sources(&crate::redact::recorded_sources(record, &steps));
        let (missing, sources) = missing_for_resume(&redactor, record, &given, &steps);
        if !missing.is_empty() || !sources.is_empty() {
            return Err(EngineError::MissingSecrets {
                run: record.id.clone(),
                params: missing,
                sources,
            });
        }
        let mut params = redactor
            .restore_params(record)
            .map_err(|e| unverifiable(format!("its parameters cannot be read back: {e}")))?;
        let mut not_secret = Vec::new();
        if let Value::Object(map) = &mut params {
            for (name, value) in map.iter_mut() {
                match options.params.get(name) {
                    Some(given) if replaced.contains(name) => *value = given.clone(),
                    // The same value again (a host passing its options
                    // again) changes nothing; another one would be ignored.
                    Some(given) if given != value => not_secret.push(name.clone()),
                    _ => {}
                }
            }
            for name in options.params.keys() {
                if !map.contains_key(name) && !not_secret.contains(name) {
                    not_secret.push(name.clone());
                }
            }
        }
        if !not_secret.is_empty() {
            return Err(EngineError::NotSecretParams {
                run: record.id.clone(),
                names: not_secret,
            });
        }
        // Every recorded step must read back as what it was, and a step the
        // body replays must be able to match its record: refuse rather than
        // guess, or let a finished step run again.
        for step in &steps {
            redactor.restore_step(step).map_err(|e| {
                unverifiable(format!(
                    "step {} ('{}') cannot be replayed: {e}",
                    step.position, step.label
                ))
            })?;
            let unkept = redactor.unkept_in_key(step);
            if step.status != StepStatus::Failed && !unkept.is_empty() {
                return Err(unverifiable(format!(
                    "step {} ('{}') was recorded with {} in place of a value that is not kept, so it cannot be matched to its record again without running it",
                    step.position,
                    step.label,
                    unkept.iter().map(|s| marker(s)).collect::<Vec<_>>().join(", ")
                )));
            }
        }
        Ok((redactor, params))
    }

    /// Decide about every in-doubt step before the body can issue new work.
    /// The original started marker stays for a rerun until its new outcome
    /// is saved: if this resume crashes too, it will ask again.
    fn resolve_interrupted_steps(
        &self,
        run_id: &str,
        options: &ResumeOptions,
    ) -> Result<(), EngineError> {
        let history = self.store.load_steps(run_id)?;
        let rerun: std::collections::BTreeSet<_> = options.rerun_steps.iter().copied().collect();
        let skip: std::collections::BTreeSet<_> = options.skip_steps.iter().copied().collect();
        if let Some(&position) = rerun.intersection(&skip).next() {
            return Err(EngineError::ConflictingStepChoice(position));
        }
        for &position in rerun.union(&skip) {
            if !history
                .iter()
                .any(|step| step.position == position && step.status == StepStatus::Started)
            {
                return Err(EngineError::InvalidStepChoice(position));
            }
        }
        let mut next_seq = history
            .iter()
            .filter_map(|step| step.seq)
            .max()
            .map_or(0, |s| s + 1);
        let mut skipped = Vec::new();
        for mut step in history
            .into_iter()
            .filter(|step| step.status == StepStatus::Started)
        {
            let position = step.position;
            let choice = if rerun.contains(&position) {
                Decision::Approved
            } else if skip.contains(&position) {
                Decision::Denied
            } else if self.interaction.is_interactive() {
                let question = Approval::InterruptedStep {
                    label: step.label.clone(),
                    position,
                };
                self.interaction.ask(
                    &Ask {
                        id: question.question_id(None),
                        step: Some(position.to_string()),
                        ..Ask::default()
                    },
                    &question,
                )
            } else {
                Decision::Deferred
            };
            match choice {
                Decision::Approved => {}
                Decision::Denied => {
                    step.status = StepStatus::Skipped;
                    step.seq = Some(next_seq);
                    next_seq += 1;
                    skipped.push(step);
                }
                Decision::Deferred => {
                    return Err(EngineError::InterruptedStep {
                        position,
                        label: step.label,
                    })
                }
            }
        }
        for step in skipped {
            self.store.put_step(run_id, &step)?;
        }
        Ok(())
    }

    /// Announce a run and set up what its steps share.
    #[allow(clippy::too_many_arguments)]
    fn begin(
        &self,
        store: Arc<dyn RunStore>,
        record: RunRecord,
        params: Value,
        redactor: Arc<crate::redact::Redactor>,
        lease: Box<dyn RunLease>,
        callbacks: std::collections::BTreeMap<String, String>,
        dry_run: bool,
        test: Option<TestPlan>,
        resumed: bool,
        write_gate: Option<Arc<crate::write_gate::WriteGate>>,
    ) -> Execution {
        // Every event of the run goes out through this.
        let events: Arc<dyn EventSink> = Arc::new(crate::redact::RedactingSink {
            inner: Arc::clone(&self.events),
            redactor: Arc::clone(&redactor),
        });
        events.emit(Event::RunStarted {
            run_id: record.id.clone(),
            workflow: record.workflow_path.clone(),
            resumed,
            target: record.target.clone(),
            params: params.clone(),
            dry_run,
            settings: (&record.settings).into(),
        });
        let bundle_dir = crate::run::workflow_dir(&record.workflow_path);
        let halt = self.stop.enroll();
        let cancel = Arc::clone(halt.cancel());
        let package_dir = crate::run::package_dir(&record.workflow_path);
        let experimental: Arc<Mutex<std::collections::HashSet<String>>> = Default::default();
        let compat = crate::api_compat::decide(
            self.services.compat,
            &record.workflow_path,
            &package_dir,
            self.services
                .registry
                .as_ref()
                .map(|registry| registry.config.cache_dir.as_path()),
            &events,
            &experimental,
        );
        let context = Arc::new(RunContext {
            compat,
            run_id: record.id.clone(),
            target: record.target.clone(),
            chain: vec![absolute(&bundle_dir).to_string_lossy().into_owned()],
            bundle_dir,
            workflow_path: record.workflow_path.clone(),
            package_dir,
            params,
            redactor,
            dry_run,
            started_at: record.started_at.timestamp_millis(),
            callbacks,
            _cancel_watch: Some(CancelWatch::start(
                Arc::clone(&store),
                record.id.clone(),
                Arc::clone(&halt),
            )),
            key_prefix: None,
            // As recorded when the run started, also on a resume.
            trusted: record.settings.trusted,
            halt,
            store,
            events,
            experimental,
            interaction: Arc::clone(&self.interaction),
            services: Arc::clone(&self.services),
            cancel,
            commit_lock: Arc::new(Mutex::new(())),
            overlay: dry_run.then(|| Arc::new(crate::tasks::overlay::Overlay::new(&record.target))),
            alongside: false,
            test,
            stopped: AtomicBool::new(false),
            interruption: Mutex::new(None),
            assess: Default::default(),
            staged: Default::default(),
            write_gate,
        });
        if record.settings.managed_git {
            context.experimental("--managed-git");
        }
        Execution {
            record,
            context,
            stop: self.stop.clone(),
            _lease: lease,
            _target: None,
        }
    }

    /// The settings a run's steps depend on, for its record.
    fn settings(&self, host: &str) -> RunSettings {
        let mut capabilities: Vec<String> = self
            .services
            .capabilities
            .iter()
            .map(|capability| capability.as_str().to_string())
            .collect();
        capabilities.sort();
        RunSettings {
            capabilities,
            managed_git: self.services.managed_git,
            agent: self.services.agent.clone(),
            host: Some(host.to_string()),
            check_uncommitted: false,
            trusted: self.services.trusted,
        }
    }
}

/// What asking a run to stop did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canceled {
    /// Something is executing the run: it was asked to stop, and stops after
    /// the step it is on.
    Requested,
    /// Nothing was executing it: it is marked canceled.
    Marked,
    /// It had already succeeded, or been canceled or rejected.
    AlreadyFinished(RunStatus),
}

/// Ask a run to stop, whichever process executes it.
pub fn cancel_run(store: &dyn RunStore, run_id: &str) -> Result<Canceled, EngineError> {
    let record = store
        .get_run(run_id)?
        .ok_or_else(|| EngineError::NotFound(run_id.to_string()))?;
    // Take the same repository lock as start/resume when it is idle. If
    // an executor owns it, cancel remains available through the marker;
    // the short state lock still serializes us with run transitions.
    let _target = match lock_target(store, &record.target, run_id) {
        Ok(lease) => Some(lease),
        Err(EngineError::TargetBusy(_)) => None,
        Err(error) => return Err(error),
    };
    let _state = store.lock_run_state(run_id)?;
    let mut record = store
        .get_run(run_id)?
        .ok_or_else(|| EngineError::NotFound(run_id.to_string()))?;
    if record.status != RunStatus::Succeeded && store.is_held(run_id)? {
        store.request_cancel(run_id)?;
        return Ok(Canceled::Requested);
    }
    if record.status.resumable() != butterflow_state::run_store::Resumable::Yes {
        return Ok(Canceled::AlreadyFinished(record.status));
    }
    // Failed, paused, waiting for an approval, or interrupted (its record
    // says running, but its process is gone).
    record.conclude(butterflow_state::run_store::Outcome::Canceled);
    store.put_run(&record)?;
    Ok(Canceled::Marked)
}

/// Leave an event for a run: a `waitForEvent(name)` step in it takes the
/// event, now if one is waiting, or when the run gets there or is resumed.
/// `data` is what that step resolves to.
pub fn send_event(
    store: &dyn RunStore,
    run_id: &str,
    name: &str,
    data: &serde_json::Value,
) -> Result<(), EngineError> {
    if !butterflow_state::run_store::valid_event_name(name) {
        return Err(EngineError::EventName(name.to_string()));
    }
    let record = store
        .get_run(run_id)?
        .ok_or_else(|| EngineError::NotFound(run_id.to_string()))?;
    match record.status.resumable() {
        butterflow_state::run_store::Resumable::Yes => {}
        butterflow_state::run_store::Resumable::No => {
            return Err(EngineError::AlreadyFinished(run_id.to_string()))
        }
        butterflow_state::run_store::Resumable::WithForce => {
            return Err(EngineError::Ended {
                run: run_id.to_string(),
                status: record.status,
            })
        }
    }
    Ok(store.send_event(run_id, name, data)?)
}

/// Run `take` until it does not find the run busy, for up to two seconds.
/// A run's locks are file locks: a process that just let go of them, or a
/// child process it was starting at that moment (which holds a copy of every
/// open file until it starts its program), can keep them a little longer.
fn while_busy<T>(mut take: impl FnMut() -> Result<T, EngineError>) -> Result<T, EngineError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match take() {
            Err(EngineError::Busy(_)) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

/// Hold the repository `target` is in (or `target` itself, outside one)
/// for run `run_id`: one run changes a repository at a time.
fn lock_target(
    store: &dyn RunStore,
    target: &Path,
    run_id: &str,
) -> Result<Box<dyn RunLease>, EngineError> {
    let target = absolute(target);
    let repository = target
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .unwrap_or(&target);
    store
        .lock_target(repository, run_id)?
        .map_err(EngineError::TargetBusy)
}

fn absolute(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
