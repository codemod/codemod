//! Runs workflows on the code-first engine (`codemod-workflow`) and renders
//! its events. Every command that runs or resumes a workflow goes through
//! here.

use std::collections::{HashMap, HashSet};
use std::io::{IsTerminal as _, Write as _};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::user_settings::DecisionModel;
use anyhow::{anyhow, Result};
use butterflow_core::config::InstallSkillExecutor;
use butterflow_core::registry::RegistryClient;
use butterflow_core::structured_log::OutputFormat;
use butterflow_state::run_store::{store_from_env, RunRecord, RunStore};
use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_workflow::events::{Event, EventSink};
use codemod_workflow::interaction::{
    AgentChoice, Approval, Ask, Decision, Interaction, NonInteractive,
};
use codemod_workflow::{
    load_workflow, Ending, Engine, RunReport, RunStatus, Services, StartRequest, StepStatus,
    Summary,
};
use console::style;
use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle, TermLike};
use serde_json::Value;

/// The flags every command that runs or resumes a workflow takes.
#[derive(clap::Args, Debug, Clone, Default)]
pub struct RunFlags {
    /// Deprecated, does nothing: workflow callbacks read the target without it
    #[arg(long, hide = true)]
    pub allow_fs: bool,

    /// Deprecated, does nothing: declare requests as steps with http()
    #[arg(long, hide = true)]
    pub allow_fetch: bool,

    /// Deprecated, does nothing: run commands as steps with shell()
    #[arg(long, hide = true)]
    pub allow_child_process: bool,

    /// Allow ask() of codemod/ai to send files to the decision model (System One
    /// by default): asked for interactively, required without a terminal (experimental)
    #[arg(long)]
    pub allow_ai: bool,

    /// No interactive mode
    #[arg(long)]
    pub no_interactive: bool,

    /// Coding agent to use for AI steps (e.g. claude, codex, aider); defaults to the one saved
    /// in the launcher (experimental)
    #[arg(long)]
    pub agent: Option<String>,

    /// Decision model for decision and assessment calls, as <provider>/<model> (default:
    /// the one saved in the launcher, else systemone/jev-latest) (experimental)
    #[arg(long, value_name = "PROVIDER/MODEL", value_parser = parse_decision_model)]
    pub model: Option<DecisionModel>,

    /// Execute install-skill steps when running in non-interactive mode (experimental)
    #[arg(long)]
    pub install_skill: bool,

    /// Output format: "text" (default) or "jsonl" for structured logging
    #[arg(long, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    /// Let another program drive the run: "stdio" reads JSON commands on stdin (answer, approve,
    /// reject, stop) and waits at questions instead of exiting. Needs --format jsonl
    #[arg(long, value_enum, value_name = "CHANNEL")]
    pub control: Option<crate::control::ControlMode>,
}

fn parse_decision_model(text: &str) -> Result<DecisionModel> {
    DecisionModel::parse(text)
}

/// Flags for starting a run that `workflow run` and `run` (registry
/// packages) share; `workflow resume` has its own `--approve`.
#[derive(clap::Args, Debug, Default, Clone)]
pub struct StartFlags {
    /// Give the approvals the workflow asks for: all of them, or only some kinds
    /// (--approve=shell,http: shell, agent, http, pull-request, approval). A package
    /// from the registry needs it for what it runs and sends in an unattended run
    #[arg(
        long,
        value_name = "KINDS",
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = APPROVE_ALL,
        value_delimiter = ',',
        action = clap::ArgAction::Append
    )]
    pub approve: Vec<String>,

    /// Let branch, commit and pull request steps change the git repository (experimental)
    #[arg(long)]
    pub managed_git: bool,

    /// Run in 2.1 compatibility mode (`2.1`) or not (`off`). By default a
    /// package runs in it when its codemod.yaml doesn't declare
    /// `engine: "2.2"`, and a workflow.yaml always does
    #[arg(long, value_name = "MODE", value_parser = ["2.1", "off"])]
    pub compat: Option<String>,
}

/// What `--approve` alone stands for: every approval.
pub const APPROVE_ALL: &str = "*";

impl StartFlags {
    /// `--approve` without kinds.
    pub fn approve_all(&self) -> bool {
        self.approve.iter().any(|kind| kind == APPROVE_ALL)
    }

    /// The kinds `--approve=<kinds>` names; unknown ones are an error.
    pub fn approve_kinds(&self) -> Result<Vec<String>> {
        const KINDS: [&str; 5] = ["shell", "agent", "http", "pull-request", "approval"];
        let kinds: Vec<String> = self
            .approve
            .iter()
            .filter(|kind| *kind != APPROVE_ALL)
            .cloned()
            .collect();
        if let Some(unknown) = kinds.iter().find(|kind| !KINDS.contains(&kind.as_str())) {
            return Err(anyhow!(
                "--approve={unknown}: unknown kind of approval; use {} (or --approve alone for all)",
                KINDS.join(", ")
            ));
        }
        Ok(kinds)
    }
}

impl RunFlags {
    /// The `--allow-*` flags no longer give workflows anything: callbacks
    /// are pure, and reach the network and run commands through declared
    /// steps. Says so for each one given; they are accepted until 2.0.
    pub fn warn_deprecated_capabilities(&self) {
        let given = [
            (
                self.allow_fetch,
                "--allow-fetch",
                "callbacks have no network; declare requests as steps: await step(\"label\", http(url))",
            ),
            (
                self.allow_child_process,
                "--allow-child-process",
                "callbacks cannot run commands; run them as steps: await step(\"label\", shell(command))",
            ),
            (
                self.allow_fs,
                "--allow-fs",
                "callbacks read the target without it and change files with file.write(), file.rename() and file.delete()",
            ),
        ];
        for (_, flag, instead) in given.iter().filter(|(set, _, _)| *set) {
            eprintln!(
                "{} {flag} is deprecated and does nothing now: {instead}",
                style("warning:").yellow().bold()
            );
        }
    }

    /// The capabilities a run's callbacks get: none. The deprecated
    /// `--allow-*` flags are warned about, and capabilities the package asks
    /// for (in its codemod.yaml, given or found in `workflow_dir`) noted.
    pub fn capabilities(
        &self,
        manifest: Option<crate::utils::manifest::CodemodManifest>,
        workflow_dir: Option<PathBuf>,
        _dry_run: bool,
    ) -> HashSet<LlrtSupportedModules> {
        use crate::utils::resolve_capabilities::{resolve_capabilities, ResolveCapabilitiesArgs};
        self.warn_deprecated_capabilities();
        let keeps_v1_fs = keeps_v1_fs(manifest.as_ref(), workflow_dir.as_deref());
        let mut requested: Vec<&str> = resolve_capabilities(
            ResolveCapabilitiesArgs {
                allow_fs: false,
                allow_fetch: false,
                allow_child_process: false,
            },
            manifest,
            workflow_dir,
        )
        .into_iter()
        .filter(|module| codemod_llrt_capabilities::module_builder::UNSAFE_MODULES.contains(module))
        .map(LlrtSupportedModules::as_str)
        // workflow.yaml transforms, and those of an upgraded workflow, keep
        // 1.x's target-local fs: not worth a note.
        .filter(|module| !(keeps_v1_fs && *module == "fs"))
        .collect();
        requested.sort();
        if !requested.is_empty() && self.format == OutputFormat::Text {
            eprintln!(
                "{} codemod.yaml asks for {}, which workflow callbacks no longer get: steps that need the network or commands use http() and shell()",
                style("note:").cyan().bold(),
                requested.join(", ")
            );
        }
        HashSet::new()
    }

    /// Settings for a run with these flags and nothing else special.
    pub fn settings(
        &self,
        capabilities: HashSet<LlrtSupportedModules>,
        registry: RegistryClient,
        telemetry: &crate::TelemetrySenderMutex,
    ) -> ExecSettings {
        ExecSettings {
            no_interactive: self.no_interactive,
            format: self.format,
            capabilities,
            allow_ai: self.allow_ai,
            agent: self.agent.clone(),
            decision_model: self.model.clone(),
            decision: None,
            consent: None,
            registry: Some(registry),
            // Unattended runs install skills only when asked to.
            install_skill: (!self.no_interactive || self.install_skill).then(|| {
                crate::commands::package_skill::create_install_skill_executor(telemetry.clone())
            }),
            approve_all: false,
            approve_ids: Vec::new(),
            trusted: false,
            managed_git: false,
            compat: None,
            skip_shard_steps: false,
            nested_observer: None,
            launcher: crate::launcher::enabled(self),
            allow_dirty: false,
            control: self.control,
            force: false,
            rerun_steps: Vec::new(),
            skip_steps: Vec::new(),
            secret_params: serde_json::Map::new(),
            show_output: true,
        }
    }
}

/// Settings shared by starting and resuming a run.
pub struct ExecSettings {
    pub no_interactive: bool,
    pub format: OutputFormat,
    pub capabilities: HashSet<LlrtSupportedModules>,
    /// `--allow-ai`: ask() of codemod/ai may send files to the decision model.
    pub allow_ai: bool,
    pub agent: Option<String>,
    /// The decision model `--model` asked for; filled in from the saved
    /// settings when the run starts.
    pub decision_model: Option<DecisionModel>,
    /// What answers `ask` of `codemod/ai`: set up before the run starts,
    /// `None` when the workflow does not use it.
    pub decision: Option<Arc<dyn codemod_workflow::assess::DecisionModel>>,
    /// `decision` when it checks each call's destination: the terminal's
    /// prompts are given to it once the run's output is set up.
    pub consent: Option<Arc<codemod_workflow::assess::Consenting>>,
    pub registry: Option<RegistryClient>,
    pub install_skill: Option<Arc<dyn InstallSkillExecutor>>,
    /// Treat every approval as given.
    pub approve_all: bool,
    /// Treat these questions as approved (`workflow resume --approve <id>`),
    /// or these kinds (`--approve=shell,http`).
    pub approve_ids: Vec<String>,
    /// The workflow is the person's own (a local file or directory), not a
    /// package from a registry: unattended, its steps run without `--approve`.
    pub trusted: bool,
    /// Let `branch`, `commit` and `pullRequest` steps touch git.
    pub managed_git: bool,
    /// `--compat`: 2.1 compatibility mode for every package (`Some(true)`),
    /// none (`Some(false)`), or as each package declares.
    pub compat: Option<bool>,
    pub skip_shard_steps: bool,
    pub nested_observer:
        Option<Arc<dyn butterflow_core::nested_codemod_run::NestedCodemodRunObserver>>,
    /// Show the run in the interactive launcher instead of printing it.
    pub launcher: bool,
    /// Applying a dry run for real from the launcher skips the check for
    /// uncommitted changes.
    pub allow_dirty: bool,
    /// `--control`: another program drives the run.
    pub control: Option<crate::control::ControlMode>,
    /// `workflow resume --force`: continue a canceled or rejected run.
    pub force: bool,
    pub rerun_steps: Vec<u64>,
    pub skip_steps: Vec<u64>,
    /// `workflow resume --param`: the secret parameters a run does not store.
    pub secret_params: serde_json::Map<String, Value>,
    /// Print the run's `Output:` after it ends (text format). A command
    /// that reports the output its own way (`workflow upgrade`) turns it off.
    pub show_output: bool,
}

impl ExecSettings {
    /// Answer `ask` of `codemod/ai` with `consent`.
    fn set_decision(&mut self, consent: Option<Arc<codemod_workflow::assess::Consenting>>) {
        self.decision = consent
            .clone()
            .map(|consent| consent as Arc<dyn codemod_workflow::assess::DecisionModel>);
        self.consent = consent;
    }

    pub fn resume_options(&self) -> codemod_workflow::ResumeOptions {
        codemod_workflow::ResumeOptions {
            allow_dirty: self.allow_dirty,
            force: self.force,
            rerun_steps: self.rerun_steps.clone(),
            skip_steps: self.skip_steps.clone(),
            params: self.secret_params.clone(),
        }
    }

    pub fn approvals(&self) -> crate::control::Approvals {
        crate::control::Approvals {
            all: self.approve_all,
            ids: self.approve_ids.clone(),
        }
    }

    /// A control channel speaks JSONL.
    fn check_control(&self) -> Result<()> {
        if self.control.is_some() && self.format != OutputFormat::Jsonl {
            return Err(anyhow!(
                "--control stdio needs --format jsonl: events go to stdout as JSON lines"
            ));
        }
        Ok(())
    }

    fn hello_settings(&self) -> crate::control::HelloSettings {
        let mut capabilities: Vec<String> = self
            .capabilities
            .iter()
            .map(|capability| capability.as_str().to_string())
            .collect();
        capabilities.sort();
        crate::control::HelloSettings {
            capabilities,
            managed_git: self.managed_git,
            agent: self.agent.clone(),
            decision_model: self.decision_model.as_ref().map(DecisionModel::id),
            approve_all: self.approve_all,
            approved: self.approve_ids.clone(),
        }
    }

    /// Fill in what the person saved (coding agent, decision model) where
    /// the flags say nothing. `recorded_agent` is the one a resumed run was
    /// started with, which comes before the saved one.
    fn with_saved(mut self, recorded_agent: Option<String>) -> Self {
        let saved = crate::user_settings::load();
        self.agent = self.agent.or(recorded_agent).or_else(|| saved.agent(None));
        self.decision_model = Some(saved.decision_model(self.decision_model.as_ref()));
        self
    }
}

pub struct ExecRequest {
    pub workflow: PathBuf,
    pub target: PathBuf,
    pub params: HashMap<String, Value>,
    pub name: Option<String>,
    pub dry_run: bool,
    pub settings: ExecSettings,
}

pub struct ExecOutcome {
    pub report: RunReport,
    pub summary: Arc<Summary>,
    pub duration: Duration,
    /// Whether the run was a dry run: a launcher's dry run may have been
    /// applied for real since the command started.
    pub dry_run: bool,
    pub format: OutputFormat,
}

impl ExecOutcome {
    pub fn files_modified(&self) -> usize {
        self.summary.stats.files_modified.load(Ordering::Relaxed)
    }

    pub fn files_unmodified(&self) -> usize {
        self.summary.stats.files_unmodified.load(Ordering::Relaxed)
    }

    /// Files that failed: in the run's partial steps, or as counted while
    /// the run progressed, whichever is more.
    pub fn files_with_errors(&self) -> usize {
        self.summary
            .stats
            .files_with_errors
            .load(Ordering::Relaxed)
            .max(self.failed_files())
    }

    /// How many files failed in the run's partial steps.
    pub fn failed_files(&self) -> usize {
        self.report.failed_files()
    }

    /// `Ok` when the run finished or is waiting for an approval, even if
    /// some files failed. Failures were already shown while the run
    /// progressed. A dry run that stopped at an approval is not `Ok`: it
    /// is not saved, so it cannot wait to be resumed.
    pub fn ended(&self) -> Result<()> {
        match &self.report.ending {
            Ending::AwaitingApproval(_) if self.dry_run => {
                Err(WorkflowFailureAlreadyReported.into())
            }
            Ending::Succeeded(_) | Ending::AwaitingApproval(_) | Ending::Stopped(_) => Ok(()),
            Ending::Failed(_) | Ending::Canceled | Ending::Paused | Ending::Rejected(_) => {
                Err(WorkflowFailureAlreadyReported.into())
            }
            Ending::FailedWithOutput { exit_code, .. } => Err(FailedByWorkflow {
                exit_code: *exit_code,
            }
            .into()),
        }
    }

    /// Like [`Self::ended`], but a run that waits for an approval is an
    /// error too ([`WaitingForInput`], exit code 3), and so is one that
    /// finished with failed files ([`FinishedWithFailedFiles`], exit code 2).
    pub fn result(&self) -> Result<()> {
        self.ended()?;
        if matches!(self.report.ending, Ending::AwaitingApproval(_)) {
            let run = &self.report.run;
            return Err(WaitingForInput {
                run_id: run.id.clone(),
                question: run.question.clone(),
                quiet: self.format == OutputFormat::Jsonl,
            }
            .into());
        }
        match self.failed_files() {
            0 => Ok(()),
            failed => Err(FinishedWithFailedFiles {
                failed,
                dry_run: self.dry_run,
                quiet: self.format == OutputFormat::Jsonl,
            }
            .into()),
        }
    }
}

/// The exit code of a run that finished, but with some files failed. A run
/// that failed outright exits with 1.
pub const EXIT_FAILED_FILES: i32 = butterflow_state::run_store::EXIT_FAILED_FILES;

/// The exit code of a run that stopped to wait for input (an approval):
/// it is saved, and `workflow resume` continues it. Not 0, so a CI job does
/// not pass with half a migration done; not 1, which is a failure.
pub const EXIT_WAITING: i32 = 3;

/// A run stopped to wait for an approval. The CLI exits with
/// [`EXIT_WAITING`]; the text output already said how to go on.
#[derive(Debug)]
pub struct WaitingForInput {
    pub run_id: String,
    /// The question it waits for (`approval:3`).
    pub question: Option<String>,
    /// The output is JSONL, where `run_finished` already says it.
    pub quiet: bool,
}

impl WaitingForInput {
    /// The command that gives the approval and continues the run.
    pub fn resume_command(&self) -> String {
        match &self.question {
            Some(question) => format!(
                "codemod workflow resume --id {} --approve {question}",
                self.run_id
            ),
            None => format!("codemod workflow resume --id {} --approve", self.run_id),
        }
    }
}

impl std::fmt::Display for WaitingForInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "waiting for input (exit code {EXIT_WAITING}); continue with: {}",
            self.resume_command()
        )
    }
}

impl std::error::Error for WaitingForInput {}

/// A run finished, but some of its files failed. The CLI ends its output
/// with this and exits with [`EXIT_FAILED_FILES`].
#[derive(Debug)]
pub struct FinishedWithFailedFiles {
    pub failed: usize,
    pub dry_run: bool,
    /// The output is JSONL, where `run_finished` already says it.
    pub quiet: bool,
}

impl std::fmt::Display for FinishedWithFailedFiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let files = if self.failed == 1 { "file" } else { "files" };
        let rest = if self.dry_run {
            "dry run: nothing was written"
        } else {
            "changes to the other files were written"
        };
        write!(f, "{} {files} failed; {rest}.", self.failed)
    }
}

impl std::error::Error for FinishedWithFailedFiles {}

/// The workflow called `fail()`: the run failed with an output, and the CLI
/// exits with the code it gave (2 unless it said otherwise). The run's output
/// already described it.
#[derive(Debug)]
pub struct FailedByWorkflow {
    pub exit_code: i32,
}

impl std::fmt::Display for FailedByWorkflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the workflow failed (exit code {})", self.exit_code)
    }
}

impl std::error::Error for FailedByWorkflow {}

/// A workflow failure the run's output already described.
#[derive(Debug)]
pub struct WorkflowFailureAlreadyReported;

impl std::fmt::Display for WorkflowFailureAlreadyReported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("workflow failed")
    }
}

impl std::error::Error for WorkflowFailureAlreadyReported {}

/// The run store selected by `CODEMOD_RUN_STORE`.
pub fn store() -> Arc<dyn RunStore> {
    Arc::from(store_from_env())
}

/// A run's record; for a run this version cannot read, an error that says
/// which version made it.
pub fn get_run(store: &dyn RunStore, run_id: &str) -> Result<Option<RunRecord>> {
    match store.get_run(run_id) {
        Ok(record) => Ok(record),
        Err(error) => {
            let unreadable = store.list_unreadable().unwrap_or_default();
            match unreadable.iter().find(|run| run.id == run_id) {
                Some(run) => Err(anyhow!(
                    "run '{run_id}' is {}, and codemod {} cannot read it: {error}",
                    unreadable_label(run),
                    codemod_workflow::CODEMOD_VERSION
                )),
                None => Err(error.into()),
            }
        }
    }
}

/// How `workflow list` shows a run this version cannot read.
pub fn unreadable_label(run: &codemod_workflow::UnreadableRun) -> String {
    match &run.codemod_version {
        Some(version) => format!("unreadable (made by codemod {version})"),
        None => "unreadable (made by another codemod version)".to_string(),
    }
}

/// A run's status for display. A run whose record says running while
/// nothing executes it was interrupted: its process was killed.
///
/// A run that finished with files failed (`failed_files` of them, in its
/// steps) is `partial`, as its steps are, not `succeeded`: its process
/// exited with [`EXIT_FAILED_FILES`].
pub fn status_label(store: &dyn RunStore, run: &RunRecord, failed_files: usize) -> String {
    let interrupted = run.status == RunStatus::Running && !store.is_held(&run.id).unwrap_or(true);
    if interrupted {
        "interrupted".to_string()
    } else if run.is_partial(failed_files) {
        "partial".to_string()
    } else {
        run.status.as_str().to_string()
    }
}

pub async fn start(mut request: ExecRequest) -> Result<ExecOutcome> {
    request.settings.check_control()?;
    // `--model` (or the launcher's choice), before the saved one fills it in.
    let chosen = request.settings.decision_model.clone();
    request.settings = request.settings.with_saved(None);
    let workflow = load_workflow(&request.workflow).map_err(|e| anyhow!("{e}"))?;
    // Nothing is asked here: each ask() call that runs is checked.
    request
        .settings
        .set_decision(crate::assess_preflight::decision_model(
            &workflow.path,
            chosen.as_ref(),
            request.settings.allow_ai,
        )?);
    if request.settings.launcher {
        return crate::launcher::run_start(request).await;
    }
    let format = request.settings.format;
    let dry_run = request.dry_run;
    let allow_dirty = request.settings.allow_dirty;
    let show_output = request.settings.show_output;
    // Picked here, so `hello` can name the run before it starts.
    let run_id = uuid::Uuid::new_v4().to_string();
    if request.settings.control.is_some() {
        crate::control::Hello {
            event: "hello",
            protocol: crate::control::PROTOCOL,
            cli: crate::CLI_VERSION,
            run_id: run_id.clone(),
            mode: "run",
            dry_run,
            workflow: workflow.path.clone(),
            target: request.target.clone(),
            settings: request.settings.hello_settings(),
            commands: crate::control::COMMANDS.to_vec(),
        }
        .print();
    }
    // Dry runs are not saved, so they keep no journal.
    let (engine, renderer, summary) =
        engine(&request.settings, (!dry_run).then(|| run_id.clone()))?;
    let started = Instant::now();
    let no_interactive = request.settings.no_interactive;
    let report = run_off_thread(engine, no_interactive, move |engine| {
        engine.start(StartRequest {
            run_id: Some(run_id),
            workflow,
            target: request.target,
            params: Value::Object(request.params.into_iter().collect()),
            name: request.name,
            dry_run: request.dry_run,
            test: None,
            // Before the first write, not now: a run that only reads is
            // never stopped by uncommitted changes.
            check_uncommitted: !allow_dirty,
        })
    })
    .await?;
    renderer.finish();
    let outcome = ExecOutcome {
        report,
        summary,
        duration: started.elapsed(),
        dry_run,
        format,
    };
    // A dry run is not saved, so there is nothing to resume.
    print_ending(&outcome, format, !dry_run, show_output);
    Ok(outcome)
}

/// Continue a run with the settings it was started with, plus what
/// `settings` adds: capabilities granted and git use carry over, so the rest
/// of the run behaves like its start.
pub async fn resume(run_id: &str, mut settings: ExecSettings) -> Result<ExecOutcome> {
    settings.check_control()?;
    let record =
        get_run(store().as_ref(), run_id)?.ok_or_else(|| anyhow!("run '{run_id}' not found"))?;
    // Before asking anything: a run that is over stays over.
    match record.status.resumable() {
        codemod_workflow::Resumable::Yes => {}
        codemod_workflow::Resumable::WithForce if settings.force => {}
        codemod_workflow::Resumable::WithForce => {
            return Err(codemod_workflow::EngineError::Ended {
                run: run_id.to_string(),
                status: record.status,
            }
            .into())
        }
        codemod_workflow::Resumable::No => {
            return Err(codemod_workflow::EngineError::AlreadyFinished(run_id.to_string()).into())
        }
    }
    settings.capabilities.extend(
        record
            .settings
            .capabilities
            .iter()
            .filter_map(|name| name.parse::<LlrtSupportedModules>().ok()),
    );
    settings.managed_git |= record.settings.managed_git;
    let chosen = settings.decision_model.clone();
    let mut settings = settings.with_saved(record.settings.agent.clone());
    // Asked again when a call runs: a key given for the start is not kept.
    settings.set_decision(crate::assess_preflight::decision_model(
        &record.workflow_path,
        chosen.as_ref(),
        settings.allow_ai,
    )?);
    if settings.launcher {
        let title = record.name.clone().unwrap_or_else(|| {
            record
                .workflow_path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| run_id.to_string())
        });
        return crate::launcher::run_resume(run_id, title, settings).await;
    }

    let format = settings.format;
    if settings.control.is_some() {
        crate::control::Hello {
            event: "hello",
            protocol: crate::control::PROTOCOL,
            cli: crate::CLI_VERSION,
            run_id: run_id.to_string(),
            mode: "resume",
            dry_run: false,
            workflow: record.workflow_path.clone(),
            target: record.target.clone(),
            settings: settings.hello_settings(),
            commands: crate::control::COMMANDS.to_vec(),
        }
        .print();
    }
    let (engine, renderer, summary) = engine(&settings, Some(run_id.to_string()))?;
    let started = Instant::now();
    let run_id = run_id.to_string();
    let options = settings.resume_options();
    let report = run_off_thread(engine, settings.no_interactive, move |engine| {
        engine.resume_with(&run_id, options)
    })
    .await?;
    renderer.finish();
    let outcome = ExecOutcome {
        report,
        summary,
        duration: started.elapsed(),
        // A dry run is not saved, so it is never resumed.
        dry_run: false,
        format,
    };
    print_ending(&outcome, format, true, true);
    Ok(outcome)
}

/// An engine whose events are numbered, kept in the journal of `journal`
/// (the run's id; `None` for a dry run) and rendered; it asks over the
/// control channel when there is one, else in the terminal.
fn engine(
    settings: &ExecSettings,
    journal: Option<String>,
) -> Result<(Engine, Arc<Renderer>, Arc<Summary>)> {
    let renderer = Arc::new(Renderer::new(settings.format, settings.trusted));
    let events = Arc::new(crate::journal::Recorder::new(
        store(),
        journal,
        renderer.clone(),
    ));
    let control = settings.control.map(|_| {
        Arc::new(crate::control::Control::new(
            events.clone(),
            settings.approvals(),
        ))
    });
    let interactive = crate::utils::interactive::is_interactive(settings.no_interactive);
    // Steps running at the same time, and ask() calls, take turns to prompt.
    let prompt_lock = Arc::new(Mutex::new(()));
    let interaction: Arc<dyn Interaction> = match &control {
        Some(control) => control.clone(),
        None => Arc::new(TerminalInteraction {
            interactive,
            approvals: settings.approvals(),
            renderer: Arc::clone(&renderer),
            prompt_lock: Arc::clone(&prompt_lock),
        }),
    };
    // Whether an ask() call may send files where it would is asked in the
    // terminal; over a control channel, or with nobody there, it needs
    // --allow-ai.
    if let (Some(consent), None, true) = (&settings.consent, &control, interactive) {
        consent.set_prompts(Arc::new(crate::assess_preflight::TerminalPrompts {
            renderer: Arc::clone(&renderer),
            lock: prompt_lock,
        }));
    }
    let (engine, summary) = engine_with(settings, events, interaction);
    if let Some(control) = control {
        control.listen(engine.stop_handle());
    }
    Ok((engine, renderer, summary))
}

/// An engine for these settings that reports to `events` and asks
/// `interaction`.
pub(crate) fn engine_with(
    settings: &ExecSettings,
    events: Arc<dyn EventSink>,
    interaction: Arc<dyn Interaction>,
) -> (Engine, Arc<Summary>) {
    let summary = Arc::new(Summary::default());
    let services = Services {
        trusted: settings.trusted,
        capabilities: settings.capabilities.clone(),
        registry: settings.registry.clone(),
        install_skill: settings.install_skill.clone(),
        managed_git: settings.managed_git,
        compat: settings.compat,
        agent: settings.agent.clone(),
        skip_shard_steps: settings.skip_shard_steps,
        nested_observer: settings.nested_observer.clone(),
        package_registry: Some(Arc::new(codemod_deps::HttpRegistry::new())),
        summary: Arc::clone(&summary),
        decision: settings.decision.clone(),
    };
    (Engine::new(store(), events, interaction, services), summary)
}

/// Run the engine on its own thread (its tasks start their own async
/// runtimes), stopping its run when this process is asked to stop.
async fn run_off_thread<F>(engine: Engine, no_interactive: bool, run: F) -> Result<RunReport>
where
    F: FnOnce(&Engine) -> Result<RunReport, codemod_workflow::EngineError> + Send + 'static,
{
    let stop = engine.stop_handle();
    let _prompt_scope = crate::utils::prompt::WorkflowPromptScope::new(stop.clone());
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(run(&engine));
    });
    // Not once it stops: a terminal that was closed no longer says it is one.
    let interactive = crate::utils::interactive::is_interactive(no_interactive);
    let interrupt = tokio::spawn(async move {
        let by_ctrl_c = stop_requested().await;
        mark_interrupted();
        // After Ctrl-C someone is there who can say whether to open the
        // report. A supervisor or a closed terminal can't answer.
        if !by_ctrl_c && interactive {
            crate::utils::prompt::cancel_session(false);
        }
        stop.stop();
        let terminal = std::io::stderr().is_terminal();
        if terminal {
            tell!(
                "\n{}",
                style("Stopping the run... press Ctrl-C again to quit now.").yellow()
            );
        }
        // Code in a long native call (a file walk, semantic indexing) sees
        // the stop only when it returns. A second Ctrl-C quits at once:
        // with a signal handler installed, nothing else would.
        second_stop_request().await;
        if terminal {
            tell!(
                "{}",
                style("Quit without waiting for the run to stop.")
                    .yellow()
                    .bold()
            );
        }
        quit_now();
    });
    let result = receiver
        .await
        .map_err(|_| anyhow!("the workflow engine stopped unexpectedly"));
    interrupt.abort();
    result?.map_err(Into::into)
}

/// The exit code of a run a signal stopped (128 + SIGINT, as shells report).
pub(crate) const EXIT_INTERRUPTED: i32 = 130;

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// Whether a signal (or, in the launcher, the user) stopped this
/// process's run.
pub(crate) fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::SeqCst)
}

/// The run is being stopped by Ctrl-C (or a signal): it exits with
/// [`EXIT_INTERRUPTED`] once stopped, and analyses in progress stop too.
pub(crate) fn mark_interrupted() {
    INTERRUPTED.store(true, Ordering::SeqCst);
    language_core::stop_analyses();
}

/// Quit without waiting for the run to stop: its child processes are
/// killed, and it shows as interrupted, to resume. The caller restored the
/// terminal.
pub(crate) fn quit_now() -> ! {
    butterflow_runners::direct_runner::kill_descendants();
    let _ = std::io::stderr().flush();
    std::process::exit(EXIT_INTERRUPTED);
}

/// How long after the first stop request further ones are taken as the
/// same: one Ctrl-C under `npx` arrives from the terminal and again from
/// each wrapper that forwards it.
pub(crate) const SAME_STOP_REQUEST: std::time::Duration = std::time::Duration::from_millis(750);

/// Resolves on a stop request after the first: one that comes at least
/// [`SAME_STOP_REQUEST`] after it.
async fn second_stop_request() {
    let quiet_until = tokio::time::Instant::now() + SAME_STOP_REQUEST;
    loop {
        stop_requested().await;
        if tokio::time::Instant::now() >= quiet_until {
            return;
        }
    }
}

/// Resolves when the process is asked to stop: Ctrl-C, or being terminated
/// or hung up on (a supervisor, a closed terminal). The run then ends as
/// canceled and can be resumed, instead of being left marked as running.
/// The result is as for [`stop_listener`].
pub(crate) async fn stop_requested() -> bool {
    match stop_listener() {
        Ok(listener) => listener.await,
        Err(_) => {
            let _ = tokio::signal::ctrl_c().await;
            true
        }
    }
}

/// Register synchronously, so a prompt can subscribe before changing
/// terminal modes. All CLI stop listeners use the same Tokio handlers.
/// Resolves to whether it was the signal of Ctrl-C, so perhaps a person.
pub(crate) fn stop_listener() -> std::io::Result<impl std::future::Future<Output = bool>> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut interrupt = signal(SignalKind::interrupt())?;
        let mut terminate = signal(SignalKind::terminate())?;
        let mut hangup = signal(SignalKind::hangup())?;
        Ok(async move {
            tokio::select! {
                _ = interrupt.recv() => true,
                _ = terminate.recv() => false,
                _ = hangup.recv() => false,
            }
        })
    }
    #[cfg(windows)]
    {
        let mut interrupt = tokio::signal::windows::ctrl_c()?;
        let mut ctrl_break = tokio::signal::windows::ctrl_break()?;
        Ok(async move {
            tokio::select! {
                _ = interrupt.recv() => true,
                _ = ctrl_break.recv() => true,
            }
        })
    }
}

pub(crate) fn print_ending(
    outcome: &ExecOutcome,
    format: OutputFormat,
    resumable: bool,
    show_output: bool,
) {
    if format == OutputFormat::Jsonl || crate::utils::prompt::lost() {
        return;
    }
    let run = &outcome.report.run;
    let hint = |command: String| {
        if resumable {
            format!("\n  {command}")
        } else {
            String::new()
        }
    };
    match &outcome.report.ending {
        Ending::Succeeded(_) | Ending::Stopped(_) => {}
        Ending::FailedWithOutput { error, .. } => {
            tell!("\n{} {error}", style("The run failed:").red().bold());
        }
        Ending::AwaitingApproval(message) if outcome.dry_run => {
            tell!(
                "\n{} {message}\n  A dry run is not saved, so it cannot wait to be resumed. Run it again with --approve to go past approvals.",
                style("The dry run stopped at an approval:").yellow().bold(),
            );
        }
        Ending::AwaitingApproval(message) => {
            let approve = match &run.question {
                Some(question) => format!("--approve {question}"),
                None => "--approve".to_string(),
            };
            tell!(
                "\n{} {message}{}",
                style("Waiting for approval:").yellow().bold(),
                hint(format!(
                    "Approve it and go on with: codemod workflow resume --id {} {approve}",
                    run.id
                ))
            );
        }
        Ending::Rejected(message) => {
            tell!(
                "\n{} {message}\n  The run ended; what earlier steps changed was kept.",
                style("Rejected:").red().bold(),
            );
        }
        Ending::Paused if run.question.is_some() => {
            let question = run.question.as_deref().unwrap_or_default();
            tell!(
                "\n{} {}{}",
                style("The run was paused at an approval:").yellow().bold(),
                run.awaiting.as_deref().unwrap_or(question),
                hint(format!(
                    "Approve it and go on with: codemod workflow resume --id {} --approve {question}",
                    run.id
                ))
            );
        }
        Ending::Paused => {
            tell!(
                "\n{}{}",
                style("The run was paused.").yellow().bold(),
                hint(format!(
                    "Resume with: codemod workflow resume --id {}",
                    run.id
                ))
            );
        }
        Ending::Failed(error) => {
            // A failed step's error is already on its `✗` line.
            let error = match failed_step(error) {
                Some(label) => format!("step '{label}' failed (see above)"),
                None => error.clone(),
            };
            tell!(
                "\n{} {error}{}",
                style("The run failed:").red().bold(),
                hint(format!(
                    "Resume after fixing it with: codemod workflow resume --id {}",
                    run.id
                ))
            );
        }
        Ending::Canceled => {
            tell!("\n{}", style("The run was canceled.").yellow().bold());
        }
    }
    if !show_output {
        return;
    }
    if let Some(line) = output_summary(outcome.report.ending.output(), &run.id, resumable) {
        tell!("{line}");
    }
}

/// The label of the step a run's error says failed (`StepError: step 'x'
/// failed: …`, as the engine reports a failed step), whose own line already
/// showed the error.
fn failed_step(error: &str) -> Option<&str> {
    let rest = error.strip_prefix("StepError: step '")?;
    rest.find("' failed: ").map(|end| &rest[..end])
}

/// How much of a run's output the text format shows.
const OUTPUT_SUMMARY_CHARS: usize = 200;

/// `Output: <JSON>` for a run that returned something, cut short when long,
/// with where to read all of it. `saved`: the run is in the run store.
fn output_summary(output: &Value, run_id: &str, saved: bool) -> Option<String> {
    if output.is_null() {
        return None;
    }
    let json = output.to_string();
    if json.chars().count() <= OUTPUT_SUMMARY_CHARS {
        return Some(format!("{} {json}", style("Output:").bold()));
    }
    let cut: String = json.chars().take(OUTPUT_SUMMARY_CHARS).collect();
    let full = if saved {
        format!("codemod workflow status --id {run_id} --format json, or ")
    } else {
        String::new()
    };
    Some(format!(
        "{} {cut}…\n  {}",
        style("Output:").bold(),
        style(format!(
            "The whole output: {full}`run_finished.output` with --format jsonl"
        ))
        .dim()
    ))
}

// ----------------------------------------------------------- rendering ---

/// The terminal the progress bars are drawn on, ignoring failed writes:
/// `MultiProgress::suspend` panics on them, and then again while unwinding,
/// which aborts the process instead of stopping the run.
#[derive(Debug)]
struct BestEffortTerm(console::Term);

impl TermLike for BestEffortTerm {
    fn width(&self) -> u16 {
        self.0.size().1
    }
    fn height(&self) -> u16 {
        self.0.size().0
    }
    fn move_cursor_up(&self, n: usize) -> std::io::Result<()> {
        self.0.move_cursor_up(n).or(Ok(()))
    }
    fn move_cursor_down(&self, n: usize) -> std::io::Result<()> {
        self.0.move_cursor_down(n).or(Ok(()))
    }
    fn move_cursor_right(&self, n: usize) -> std::io::Result<()> {
        self.0.move_cursor_right(n).or(Ok(()))
    }
    fn move_cursor_left(&self, n: usize) -> std::io::Result<()> {
        self.0.move_cursor_left(n).or(Ok(()))
    }
    fn write_line(&self, s: &str) -> std::io::Result<()> {
        self.0.write_line(s).or(Ok(()))
    }
    fn write_str(&self, s: &str) -> std::io::Result<()> {
        self.0.write_str(s).or(Ok(()))
    }
    fn clear_line(&self) -> std::io::Result<()> {
        self.0.clear_line().or(Ok(()))
    }
    fn flush(&self) -> std::io::Result<()> {
        self.0.flush().or(Ok(()))
    }
}

/// Renders engine events: step lines and progress bars for text, one JSON
/// object per line for JSONL.
pub struct Renderer {
    format: OutputFormat,
    multi: MultiProgress,
    bars: Mutex<HashMap<u64, ProgressBar>>,
    /// Streamed agent message text not yet followed by a full line.
    agent_text: Mutex<HashMap<u64, String>>,
    /// A dry run's diff has begun.
    diffs_shown: AtomicBool,
    /// The workflow is the person's own (`ExecSettings::trusted`): only then
    /// is the compatibility notice's `workflow upgrade` hint theirs to act on.
    own_workflow: bool,
}

impl Renderer {
    fn new(format: OutputFormat, own_workflow: bool) -> Self {
        let multi = MultiProgress::new();
        if format == OutputFormat::Jsonl {
            multi.set_draw_target(ProgressDrawTarget::hidden());
        } else if std::io::stderr().is_terminal() {
            multi.set_draw_target(ProgressDrawTarget::term_like_with_hz(
                Box::new(BestEffortTerm(console::Term::buffered_stderr())),
                20,
            ));
        }
        Self {
            format,
            multi,
            bars: Mutex::new(HashMap::new()),
            agent_text: Mutex::new(HashMap::new()),
            diffs_shown: AtomicBool::new(false),
            own_workflow,
        }
    }

    fn line(&self, text: String) {
        if self.multi.is_hidden() {
            // No terminal to draw on (piped or redirected): plain lines.
            tell!("{text}");
        } else {
            let _ = self.multi.println(text);
        }
    }

    /// The run's output, not its progress: the codemod's `console.log` and
    /// a dry run's diff go to stdout, so they can be piped or redirected.
    fn out(&self, text: String) {
        if self.multi.is_hidden() {
            crate::utils::output::out(format_args!("{text}"));
        } else {
            self.multi
                .suspend(|| crate::utils::output::out(format_args!("{text}")));
        }
    }

    fn flush_agent_text(&self, position: u64) {
        let text = self.agent_text.lock().unwrap().remove(&position);
        // Fragments carry their own line prefixes.
        if let Some(text) = text.filter(|t| !t.trim().is_empty()) {
            self.line(text.trim_end().to_string());
        }
    }

    fn finish(&self) {
        for (_, bar) in self.bars.lock().unwrap().drain() {
            bar.finish_and_clear();
        }
    }

    pub(crate) fn suspend<T>(&self, f: impl FnOnce() -> T) -> T {
        self.multi.suspend(f)
    }

    fn bar(&self, position: u64, total: usize) -> ProgressBar {
        let mut bars = self.bars.lock().unwrap();
        bars.entry(position)
            .or_insert_with(|| {
                let bar = self.multi.add(ProgressBar::new(total as u64));
                bar.set_style(
                    ProgressStyle::with_template("  {bar:30.cyan/blue} {pos}/{len} files")
                        .unwrap_or_else(|_| ProgressStyle::default_bar()),
                );
                bar
            })
            .clone()
    }
}

impl crate::journal::Stamped for Renderer {
    fn emit(&self, event: Event, record: &Value) {
        if self.format == OutputFormat::Jsonl {
            let mut stdout = std::io::stdout().lock();
            let _ = writeln!(stdout, "{record}");
            let _ = stdout.flush();
            return;
        }
        // A nested codemod's steps show as their parent step's.
        let Some(event) = event.top_level() else {
            return;
        };
        match event {
            Event::Experimental { api } => self.line(crate::experimental_notice(&api)),
            Event::Deprecated { api, instead } => {
                self.line(crate::deprecated_notice(&api, &instead))
            }
            // Someone else's package (from a registry): they can't upgrade
            // it, so the hint is left out; `--format jsonl` still has the event.
            Event::Compat {
                package, pinned, ..
            } if self.own_workflow => self.line(crate::compat_notice(&package, pinned)),
            Event::Compat { .. } => {}
            // A dry run is not saved, so its id names nothing to look up.
            Event::RunStarted { dry_run: true, .. } => self.line(format!(
                "{} {}",
                style("Dry run").bold(),
                style("(not saved)").dim()
            )),
            Event::RunStarted {
                run_id, resumed, ..
            } => self.line(format!(
                "{} {}",
                style(if resumed { "Resuming run" } else { "Run" }).bold(),
                style(run_id).dim()
            )),
            Event::StepStarted { label, .. } => self.line(format!("{} {label}", style("▸").cyan())),
            Event::StepReplayed { label, .. } => self.line(format!(
                "{} {label} {}",
                style("↺").dim(),
                style("(done earlier)").dim()
            )),
            Event::StepRetrying {
                label,
                attempt,
                attempts,
                error,
                ..
            } => self.line(format!(
                "{} {label}: attempt {attempt} of {attempts} failed: {error}",
                style("↻").yellow()
            )),
            Event::StepProgress {
                at,
                processed,
                total,
            } => {
                let bar = self.bar(at.position, total);
                bar.set_length(total as u64);
                bar.set_position(processed as u64);
            }
            Event::StepLog {
                line, stdout: true, ..
            }
            | Event::RunLog {
                line, stdout: true, ..
            } => self.out(line),
            Event::StepLog { line, .. } => self.line(format!("  {}", style(line).dim())),
            Event::RunLog { line, .. } => self.line(style(line).dim().to_string()),
            Event::StepAgent { at, activity, .. } => {
                let position = at.position;
                let line_open = self
                    .agent_text
                    .lock()
                    .unwrap()
                    .get(&position)
                    .is_some_and(|text| !text.is_empty() && !text.ends_with('\n'));
                match crate::agent_log_renderer::render_agent_activity(&activity, line_open) {
                    Some(crate::agent_log_renderer::RenderedAgentEvent::Line(line)) => {
                        self.flush_agent_text(position);
                        self.line(line);
                    }
                    Some(crate::agent_log_renderer::RenderedAgentEvent::Fragment(fragment)) => {
                        self.agent_text
                            .lock()
                            .unwrap()
                            .entry(position)
                            .or_default()
                            .push_str(&fragment);
                    }
                    None => {}
                }
            }
            Event::StepFinished {
                at,
                label,
                status,
                error,
                duration_ms,
                ..
            } => {
                let position = at.position;
                if let Some(bar) = self.bars.lock().unwrap().remove(&position) {
                    bar.finish_and_clear();
                }
                self.flush_agent_text(position);
                let elapsed = format!("({:.1}s)", duration_ms as f64 / 1000.0);
                match status {
                    StepStatus::Skipped => self.line(format!("↷ {label}: skipped")),
                    StepStatus::Succeeded => self.line(format!(
                        "{} {label} {}",
                        style("✓").green(),
                        style(elapsed).dim()
                    )),
                    StepStatus::Partial => self.line(format!(
                        "{} {label}: {} {}",
                        style("◐").yellow(),
                        error.unwrap_or_default(),
                        style(elapsed).dim()
                    )),
                    StepStatus::Failed => self.line(format!(
                        "{} {label}: {}",
                        style("✗").red(),
                        error.unwrap_or_default()
                    )),
                    StepStatus::Canceled => {
                        self.line(format!("{} {label}: canceled", style("■").yellow()))
                    }
                    StepStatus::AwaitingApproval => self.line(format!(
                        "{} {label}: waiting for approval",
                        style("‖").yellow()
                    )),
                    StepStatus::Rejected => {
                        self.line(format!("{} {label}: rejected", style("✗").red()))
                    }
                    // Never reported: a step that began to wait has not finished.
                    StepStatus::Waiting | StepStatus::Started => {}
                }
            }
            // Real runs' diffs are for JSONL and the launcher; questions are
            // only asked over a control channel, which speaks JSONL.
            Event::StepDiff { .. }
            | Event::Question { .. }
            | Event::QuestionClosed { .. }
            | Event::ControlError { .. } => {}
            Event::RunDiff { diff, .. } => {
                if !self.diffs_shown.swap(true, Ordering::SeqCst) {
                    self.line(format!(
                        "\n{}",
                        style("Dry run: these changes were not written").bold()
                    ));
                }
                self.out(color_diff(&diff));
            }
            Event::RunFinished {
                status,
                failed_files,
                partial_steps,
                ..
            } => {
                if status == RunStatus::Succeeded {
                    match (failed_files, partial_steps.len()) {
                        (0, _) => self.line(format!("{}", style("Done").green().bold())),
                        (files, steps) => self.line(format!(
                            "{} {}",
                            style("Done").yellow().bold(),
                            style(format!(
                                "({files} {} failed in {steps} {})",
                                if files == 1 { "file" } else { "files" },
                                if steps == 1 { "step" } else { "steps" }
                            ))
                            .yellow()
                        )),
                    }
                }
            }
        }
    }
}

/// A unified diff with its headers, hunks, additions and removals styled.
fn color_diff(diff: &str) -> String {
    // Only the line breaks: trailing spaces on the last line are part of it.
    diff.trim_end_matches(['\n', '\r'])
        .lines()
        .map(|line| {
            if line.starts_with("+++") || line.starts_with("---") {
                style(line).bold().to_string()
            } else if line.starts_with('+') {
                style(line).green().to_string()
            } else if line.starts_with('-') {
                style(line).red().to_string()
            } else if line.starts_with("@@") {
                style(line).cyan().to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// --------------------------------------------------------- interaction ---

struct TerminalInteraction {
    interactive: bool,
    approvals: crate::control::Approvals,
    renderer: Arc<Renderer>,
    /// Steps running at the same time must not prompt at the same time.
    prompt_lock: Arc<Mutex<()>>,
}

impl TerminalInteraction {
    /// Ask `approval` in the terminal. With `ask`, stop waiting once its
    /// step is stopped (`workflow cancel` in another terminal, or the step's
    /// timeout), as an unanswered question.
    fn prompt(&self, approval: &Approval, ask: Option<&Ask>) -> Decision {
        if crate::utils::prompt::cancelled() {
            return approval.unanswered();
        }
        let approve_all = self.approvals.all;
        if !self.interactive || (approve_all && approval.given_by_approve_all()) {
            return NonInteractive { approve_all }.approve(approval);
        }
        let _guard = self.prompt_lock.lock().unwrap_or_else(|e| e.into_inner());
        let question = approval.prompt();
        if matches!(approval, Approval::InterruptedStep { .. }) {
            let picked = self.until_stopped(ask, move || {
                inquire::Select::new(&question, vec!["Decide later", "Rerun", "Skip"]).prompt()
            });
            return match picked {
                Some(Ok("Rerun")) => Decision::Approved,
                Some(Ok("Skip")) => Decision::Denied,
                _ => Decision::Deferred,
            };
        }
        // As in the launcher (`y`, `n`, `l`): rejecting ends the run,
        // deciding later stops it there to resume. Enter decides later.
        if matches!(approval, Approval::Manual { .. }) {
            let picked = self.until_stopped(ask, move || {
                inquire::Select::new(&question, vec!["Decide later", "Approve", "Reject"]).prompt()
            });
            return match picked {
                Some(Ok("Approve")) => Decision::Approved,
                Some(Ok("Reject")) => Decision::Denied,
                _ => Decision::Deferred,
            };
        }
        // Enter never approves: every one of these runs or publishes something.
        let answer = self.until_stopped(ask, move || {
            inquire::Confirm::new(&question)
                .with_default(false)
                .prompt()
        });
        match answer {
            Some(Ok(true)) => Decision::Approved,
            Some(_) => Decision::Denied,
            None => approval.unanswered(),
        }
    }

    /// Give up on the prompt once `ask`'s step is stopped.
    fn until_stopped<T: Send + 'static>(
        &self,
        ask: Option<&Ask>,
        prompt: impl FnOnce() -> inquire::error::InquireResult<T> + Send + 'static,
    ) -> Option<inquire::error::InquireResult<T>> {
        self.renderer.suspend(|| {
            let answer = crate::utils::prompt::ask_until(prompt, || ask.is_some_and(Ask::stopped));
            if answer.is_none() {
                tell!("\nThe step was stopped; the question is closed.");
            }
            answer
        })
    }
}

impl Interaction for TerminalInteraction {
    fn is_interactive(&self) -> bool {
        self.interactive
    }

    fn ask(&self, ask: &Ask, approval: &Approval) -> Decision {
        if crate::utils::prompt::cancelled() {
            return approval.unanswered();
        }
        if self.approvals.gives(&ask.id, approval) {
            return Decision::Approved;
        }
        // One's own workflow, with nobody to ask: its steps run.
        if !self.interactive && ask.trusted && approval.runs_or_sends() {
            return Decision::Approved;
        }
        self.prompt(approval, Some(ask))
    }

    fn approve(&self, approval: &Approval) -> Decision {
        self.prompt(approval, None)
    }

    fn choose(
        &self,
        ask: &Ask,
        message: &str,
        options: &[String],
        default: &str,
    ) -> Option<String> {
        if !self.interactive {
            return None;
        }
        let _guard = self.prompt_lock.lock().unwrap_or_else(|e| e.into_inner());
        let message = message.to_owned();
        let options = options.to_vec();
        let cursor = options.iter().position(|o| o == default).unwrap_or(0);
        // The prompt's own result is kept apart from "cannot ask any more".
        let answer = self.until_stopped(Some(ask), move || {
            Ok(inquire::Select::new(&message, options)
                .with_starting_cursor(cursor)
                .prompt())
        });
        match answer {
            Some(Ok(Ok(answer))) => Some(answer),
            // Ctrl-C, or Ctrl-D and Esc: the person left without an answer.
            // As Ctrl-C does elsewhere in a run, that pauses it.
            Some(Ok(Err(
                inquire::InquireError::OperationInterrupted
                | inquire::InquireError::OperationCanceled,
            ))) => {
                crate::utils::prompt::stop_run();
                None
            }
            _ => None,
        }
    }

    fn choose_agent(&self, choices: &[AgentChoice]) -> Option<String> {
        if !self.interactive {
            return None;
        }
        let _guard = self.prompt_lock.lock().unwrap_or_else(|e| e.into_inner());
        let available: Vec<&AgentChoice> = choices.iter().filter(|c| c.available).collect();
        if available.is_empty() {
            return None;
        }
        let built_in = "Built-in agent".to_string();
        let mut options: Vec<String> = available.iter().map(|c| c.label.clone()).collect();
        options.push(built_in.clone());
        let picked = self.until_stopped(None, move || {
            inquire::Select::new("Which coding agent should run this step?", options).prompt()
        });
        match picked {
            Some(Ok(label)) if label != built_in => available
                .iter()
                .find(|c| c.label == label)
                .map(|c| c.name.clone()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod color_diff_tests {
    use super::color_diff;

    #[test]
    fn trailing_spaces_on_the_last_line_are_kept() {
        let shown = color_diff("-a\n+a \n");
        assert_eq!(console::strip_ansi_codes(&shown), "-a\n+a ");
    }
}

/// Whether every workflow the package declares is a workflow.yaml, or a
/// workflow.ts `codemod workflow upgrade` wrote: their transforms get 1.x's
/// target-local `fs`.
fn keeps_v1_fs(
    manifest: Option<&crate::utils::manifest::CodemodManifest>,
    workflow_dir: Option<&std::path::Path>,
) -> bool {
    let read;
    let manifest = match manifest {
        Some(manifest) => manifest,
        None => {
            let Some(found) = workflow_dir
                .and_then(|dir| std::fs::read_to_string(dir.join("codemod.yaml")).ok())
                .and_then(|text| {
                    serde_yaml::from_str::<crate::utils::manifest::CodemodManifest>(&text).ok()
                })
            else {
                return false;
            };
            read = found;
            &read
        }
    };
    let Ok(workflows) = manifest.resolved_workflows() else {
        return false;
    };
    let dir = workflow_dir.unwrap_or_else(|| std::path::Path::new("."));
    !workflows.is_empty()
        && workflows.iter().all(|entry| {
            let path = dir.join(&entry.path);
            matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("yaml" | "yml")
            ) || codemod_workflow::compat::is_upgraded(&path)
        })
}

#[cfg(test)]
mod keeps_v1_fs_tests {
    use super::keeps_v1_fs;

    fn package(workflow: &str, file: &str, text: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("codemod.yaml"),
            format!("schema_version: \"1.0\"\nname: p\nversion: 1.0.0\ndescription: d\nauthor: a\nworkflow: {workflow}\n"),
        )
        .unwrap();
        std::fs::write(dir.path().join(file), text).unwrap();
        dir
    }

    #[test]
    fn yaml_and_upgraded_workflows_keep_1x_fs_and_hand_written_ones_do_not() {
        let yaml = package(
            "workflow.yaml",
            "workflow.yaml",
            "version: \"1\"\nnodes: []\n",
        );
        assert!(keeps_v1_fs(None, Some(yaml.path())));
        let upgraded = package(
            "workflow.ts",
            "workflow.ts",
            &format!(
                "{}\nexport default async function main() {{}}\n",
                codemod_workflow::compat::GENERATED_HEADER
            ),
        );
        assert!(keeps_v1_fs(None, Some(upgraded.path())));
        let written = package(
            "workflow.ts",
            "workflow.ts",
            "export default async function main() {}\n",
        );
        assert!(!keeps_v1_fs(None, Some(written.path())));
    }
}
