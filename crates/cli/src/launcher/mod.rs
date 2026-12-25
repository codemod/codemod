//! The interactive launcher: a terminal UI shown when a workflow runs in an
//! interactive terminal. A setup screen chooses the target, params, dry run,
//! coding agent and decision model; a run screen shows the
//! steps live, their logs and diffs, and answers approvals in place.
//!
//! Experimental and opt-in: only `CODEMOD_LAUNCHER=1` turns it on. Only
//! `workflow_exec` and the run commands call in here, and only when
//! [`enabled`] says so: without the opt-in, and with `--no-interactive`,
//! `--format jsonl`, a pipe or `CI`, runs keep the plain output and prompts.

mod render;
mod setup;
mod view;

use std::collections::HashMap;
use std::io::{IsTerminal, Stdout};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use butterflow_core::structured_log::OutputFormat;
use codemod_workflow::events::Event;
use codemod_workflow::interaction::{
    AgentChoice, Approval, Ask, Decision, Interaction, NonInteractive,
};
use codemod_workflow::{load_workflow, RunReport, RunStatus, StartRequest, Summary};
use console::style;
use crossterm::event::{Event as TermEvent, EventStream, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use futures::StreamExt;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use serde_json::Value;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

use crate::user_settings::{self, DecisionModel, SettingsFile, UserSettings};
use crate::workflow_exec::{ExecOutcome, ExecRequest, ExecSettings, RunFlags};

pub use setup::SetupChoices;
use setup::{SetupAction, SetupInput, SetupState};
use view::{Action, RunView, StepState};

pub(crate) const HELP: &str =
    "Set CODEMOD_LAUNCHER=1 for the full-screen workflow launcher (experimental).";

/// Whether runs with these flags show the launcher.
pub fn enabled(flags: &RunFlags) -> bool {
    opted_in(std::env::var("CODEMOD_LAUNCHER").ok().as_deref())
        && flags.format == OutputFormat::Text
        && flags.control.is_none()
        && crate::utils::interactive::is_interactive(flags.no_interactive)
        && std::io::stdout().is_terminal()
}

/// Whether `CODEMOD_LAUNCHER` asks for the launcher: it is off by default.
fn opted_in(value: Option<&str>) -> bool {
    value.is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "on" | "yes"
        )
    })
}

// ------------------------------------------------------------ terminal ---

/// The terminal in raw mode on the alternate screen, restored when dropped.
struct Screen {
    /// Not dropped: its own drop prints, and so panics, when the terminal is
    /// gone. [`Screen`]'s does what it would.
    terminal: ManuallyDrop<Terminal<CrosstermBackend<Stdout>>>,
}

impl Screen {
    fn enter() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = std::io::stdout();
        if let Err(error) = crossterm::execute!(stdout, EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error.into());
        }
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
        terminal.hide_cursor()?;
        terminal.clear()?;
        Ok(Self {
            terminal: ManuallyDrop::new(terminal),
        })
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.terminal.show_cursor();
        let _ = disable_raw_mode();
        let _ = crossterm::execute!(std::io::stdout(), LeaveAlternateScreen);
    }
}

// --------------------------------------------------------------- setup ---

/// What a run command knows before the setup screen.
pub struct Plan<'a> {
    pub title: String,
    pub workflow: &'a Path,
    pub target: PathBuf,
    pub params: HashMap<String, Value>,
    pub dry_run: bool,
    /// The run must be a dry run (a pro codemod).
    pub dry_run_locked: bool,
    pub flags: &'a RunFlags,
}

impl SetupChoices {
    /// Put the agent and model choices into the flags.
    pub fn apply_to(&self, flags: &mut RunFlags) {
        flags.agent = self.agent.clone();
        flags.model = Some(self.decision_model.clone());
    }
}

/// Show the setup screen. `None` when the person quits; their agent and
/// model choices are saved when they start.
pub async fn setup(plan: Plan<'_>) -> Result<Option<SetupChoices>> {
    let _exit = crate::utils::prompt::ExitWithTerminal::new();
    let saved = user_settings::load();
    let declared = if codemod_workflow::is_typescript(plan.workflow) {
        std::fs::read_to_string(plan.workflow)
            .map(|source| codemod_workflow::params::declared_params(&source))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let decision_model = saved.decision_model(plan.flags.model.as_ref());
    let known_models = user_settings::known_models(&decision_model.provider);
    let mut state = SetupState::new(SetupInput {
        title: plan.title,
        // Shown relative to where the command runs, when it is under it.
        workflow: std::env::current_dir()
            .ok()
            .and_then(|cwd| plan.workflow.strip_prefix(cwd).ok().map(Path::to_path_buf))
            .unwrap_or_else(|| plan.workflow.to_path_buf()),
        target: plan.target,
        params: plan.params,
        declared,
        dry_run: plan.dry_run,
        dry_run_locked: plan.dry_run_locked,
        installed_agents: codemod_agents::installed()
            .into_iter()
            .map(|(agent, _)| (agent.id().to_string(), agent.label().to_string()))
            .collect(),
        agent: saved.agent(plan.flags.agent.as_deref()),
        decision_model: decision_model.clone(),
        known_models: known_models.clone(),
    });

    // The person's choice (`--model`, or saved): only its provider's key is
    // sent, to its API.
    let chosen = decision_model.clone();
    let mut fetch = Some(tokio::spawn(async move {
        user_settings::fetch_models(&chosen).await
    }));
    state.fetching_models = true;

    tell!("{}", crate::experimental_notice("workflow launcher"));
    let mut screen = Screen::enter()?;
    let mut keys = EventStream::new();
    let mut key_error = None;
    let choices = loop {
        screen.terminal.draw(|frame| render::setup(frame, &state))?;
        tokio::select! {
            event = keys.next() => match event {
                Some(Ok(TermEvent::Key(key))) if key.kind != KeyEventKind::Release => {
                    match state.key(key) {
                        SetupAction::Start => break state.choices().ok(),
                        SetupAction::Quit => break None,
                        SetupAction::None => {}
                    }
                }
                Some(Ok(_)) => {}
                Some(Err(error)) => {
                    key_error = Some(error.to_string());
                    break None;
                }
                None => break None,
            },
            fetched = async { fetch.as_mut().expect("guarded").await }, if fetch.is_some() => {
                fetch = None;
                state.fetching_models = false;
                if let Ok(Some(models)) = fetched {
                    if state.provider == decision_model.provider {
                        let current = state.model_name().to_string();
                        let mut all = models;
                        for known in &known_models {
                            if !all.contains(known) {
                                all.push(known.clone());
                            }
                        }
                        state.set_models(all, &current);
                    }
                }
            }
        }
    };
    drop(keys);
    drop(screen);
    if let Some(fetch) = fetch {
        fetch.abort();
    }

    if let Some(choices) = &choices {
        if let Some(file) = SettingsFile::default_location() {
            let settings = UserSettings {
                agent: choices.agent.clone(),
                decision_model: Some(choices.decision_model.clone()),
            };
            if settings != saved {
                if let Err(error) = file.save(&settings) {
                    tell!(
                        "{} could not save your agent and model choice: {error}",
                        style("warning:").yellow()
                    );
                }
            }
        }
    } else if let Some(error) = key_error {
        return Err(anyhow!("could not read the keyboard: {error}"));
    } else {
        tell!("Nothing ran.");
    }
    Ok(choices)
}

// ---------------------------------------------------------- the bridge ---

/// What the engine's thread tells the screen.
enum Message {
    Event(Event),
    Approval(Approval, Sender<Decision>),
    Agent(Vec<AgentChoice>, Sender<Option<String>>),
    /// The question, its options, and which one to start on.
    Choice(String, Vec<String>, usize, Sender<Option<String>>),
    /// The approval asked last is no longer waited for: its step was
    /// stopped from elsewhere (`workflow cancel` in another terminal).
    Withdrawn,
}

struct ChannelEvents(UnboundedSender<Message>);

impl crate::journal::Stamped for ChannelEvents {
    fn emit(&self, event: Event, _record: &Value) {
        let _ = self.0.send(Message::Event(event));
    }
}

/// Asks through the screen, waiting on the engine's thread for the answer.
struct ScreenInteraction {
    messages: UnboundedSender<Message>,
    approvals: crate::control::Approvals,
    /// Steps running at the same time must not ask at the same time.
    asking: Mutex<()>,
}

impl Interaction for ScreenInteraction {
    fn is_interactive(&self) -> bool {
        true
    }

    /// Like an approval, a choice stops waiting once its step is stopped
    /// (its timeout, or `workflow cancel` from another terminal): unanswered,
    /// and taken off the screen.
    fn choose(
        &self,
        ask: &Ask,
        message: &str,
        options: &[String],
        default: &str,
    ) -> Option<String> {
        let _guard = self.asking.lock().unwrap_or_else(|e| e.into_inner());
        let (reply, answer) = std::sync::mpsc::channel();
        self.messages
            .send(Message::Choice(
                message.to_string(),
                options.to_vec(),
                options.iter().position(|o| o == default).unwrap_or(0),
                reply,
            ))
            .ok()?;
        loop {
            match answer.recv_timeout(std::time::Duration::from_millis(200)) {
                Ok(choice) => return choice,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !ask.stopped() => {}
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    let _ = self.messages.send(Message::Withdrawn);
                    return None;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    fn ask(&self, ask: &Ask, approval: &Approval) -> Decision {
        if self.approvals.gives(&ask.id, approval) {
            return Decision::Approved;
        }
        self.ask_on_screen(approval, Some(ask))
    }

    fn approve(&self, approval: &Approval) -> Decision {
        self.ask_on_screen(approval, None)
    }

    fn choose_agent(&self, choices: &[AgentChoice]) -> Option<String> {
        if !choices.iter().any(|choice| choice.available) {
            return None;
        }
        let _guard = self.asking.lock().unwrap_or_else(|e| e.into_inner());
        let (reply, answer) = std::sync::mpsc::channel();
        self.messages
            .send(Message::Agent(choices.to_vec(), reply))
            .ok()?;
        answer.recv().ok().flatten()
    }
}

impl ScreenInteraction {
    /// Ask `approval` on the screen. With `ask`, stop waiting once its step
    /// is stopped (`workflow cancel` in another terminal, or the step's
    /// timeout), as an unanswered question, and take it off the screen.
    fn ask_on_screen(&self, approval: &Approval, ask: Option<&Ask>) -> Decision {
        if self.approvals.all && approval.given_by_approve_all() {
            return NonInteractive { approve_all: true }.approve(approval);
        }
        let _guard = self.asking.lock().unwrap_or_else(|e| e.into_inner());
        let (reply, answer) = std::sync::mpsc::channel();
        if self
            .messages
            .send(Message::Approval(approval.clone(), reply))
            .is_err()
        {
            return view::unanswered(approval);
        }
        loop {
            match answer.recv_timeout(std::time::Duration::from_millis(200)) {
                Ok(decision) => return decision,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    if !ask.is_some_and(Ask::stopped) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    let _ = self.messages.send(Message::Withdrawn);
                    return view::unanswered(approval);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    return view::unanswered(approval)
                }
            }
        }
    }
}

/// Asks on the run screen whether `ask()` of `codemod/ai` may send files
/// where it would: once per destination, as the terminal does. Only `y`
/// allows it; `--approve` never does (that takes `--allow-ai`). A key cannot
/// be typed on the screen: a provider without one in the environment fails
/// the call, naming the variable.
struct ScreenConsent(Arc<ScreenInteraction>);

impl ScreenConsent {
    /// The question as the screen shows it.
    fn approval(settings: &codemod_workflow::assess::Settings) -> Approval {
        Approval::Manual {
            message: format!(
                "{} Allow it for this run? (--allow-ai allows it without asking)",
                crate::assess_preflight::consent_question(settings)
            ),
        }
    }
}

impl codemod_workflow::assess::ConsentPrompts for ScreenConsent {
    fn allow(&self, settings: &codemod_workflow::assess::Settings) -> bool {
        let approval = Self::approval(settings);
        let _guard = self.0.asking.lock().unwrap_or_else(|e| e.into_inner());
        let (reply, answer) = std::sync::mpsc::channel();
        if self
            .0
            .messages
            .send(Message::Approval(approval, reply))
            .is_err()
        {
            return false;
        }
        answer.recv() == Ok(Decision::Approved)
    }

    fn key(&self, _: &codemod_workflow::assess::Settings) -> Option<String> {
        None
    }
}

// ----------------------------------------------------------------- run ---

enum Kind {
    Start {
        workflow: PathBuf,
        target: PathBuf,
        params: HashMap<String, Value>,
        name: Option<String>,
        dry_run: bool,
    },
    Resume(String),
}

/// Start a run on the run screen. A dry run can then be applied for real,
/// as a new run, from the same screen.
pub(crate) async fn run_start(request: ExecRequest) -> Result<ExecOutcome> {
    let title = request
        .name
        .clone()
        .unwrap_or_else(|| request.workflow.display().to_string());
    let dry_run_locked = request.settings.skip_shard_steps;
    let mut dry_run = request.dry_run;
    loop {
        let kind = Kind::Start {
            workflow: request.workflow.clone(),
            target: request.target.clone(),
            params: request.params.clone(),
            name: request.name.clone(),
            dry_run,
        };
        let (outcome, action) =
            run_on_screen(&title, kind, &request.settings, dry_run_locked).await?;
        if action != Action::Apply {
            return Ok(outcome);
        }
        // Applying is a run like any other: it asks about uncommitted
        // changes before its first write.
        dry_run = false;
    }
}

pub(crate) async fn run_resume(
    run_id: &str,
    title: String,
    settings: ExecSettings,
) -> Result<ExecOutcome> {
    tell!("{}", crate::experimental_notice("workflow launcher"));
    let (outcome, _) =
        run_on_screen(&title, Kind::Resume(run_id.to_string()), &settings, true).await?;
    Ok(outcome)
}

fn agent_label(agent: &str) -> String {
    codemod_agents::find(agent)
        .map(|adapter| adapter.label().to_string())
        .unwrap_or_else(|| agent.to_string())
}

async fn run_on_screen(
    title: &str,
    kind: Kind,
    settings: &ExecSettings,
    dry_run_locked: bool,
) -> Result<(ExecOutcome, Action)> {
    let dry_run = matches!(kind, Kind::Start { dry_run: true, .. });
    let (sender, mut messages) = unbounded_channel();
    let interaction = Arc::new(ScreenInteraction {
        messages: sender.clone(),
        approvals: settings.approvals(),
        asking: Mutex::new(()),
    });
    let run_id = match &kind {
        Kind::Start { .. } => uuid::Uuid::new_v4().to_string(),
        Kind::Resume(run_id) => run_id.clone(),
    };
    // Dry runs are not saved, so they keep no journal.
    let events = Arc::new(crate::journal::Recorder::new(
        crate::workflow_exec::store(),
        (!dry_run).then(|| run_id.clone()),
        Arc::new(ChannelEvents(sender)),
    ));
    // Whether ask() may send files where it would is asked on this screen.
    if let Some(consent) = &settings.consent {
        consent.set_prompts(Arc::new(ScreenConsent(Arc::clone(&interaction))));
    }
    let (engine, summary) = crate::workflow_exec::engine_with(settings, events, interaction);
    let engine_stop = engine.stop_handle();
    // Tests of a run that doesn't stop (a long native call) in debug
    // builds only: the stop is never passed on.
    let ignore_stop =
        cfg!(debug_assertions) && std::env::var_os("CODEMOD_TEST_IGNORE_STOP").is_some();
    let stop = move || {
        if !ignore_stop {
            engine_stop.stop();
        }
    };
    let options = settings.resume_options();
    let allow_dirty = options.allow_dirty;

    let workflow = match &kind {
        Kind::Start { workflow, .. } => {
            Some(load_workflow(workflow).map_err(|error| anyhow!("{error}"))?)
        }
        Kind::Resume(_) => None,
    };
    let (done_sender, mut done) = tokio::sync::oneshot::channel();
    let started = Instant::now();
    std::thread::spawn(move || {
        let report = match kind {
            Kind::Start {
                target,
                params,
                name,
                dry_run,
                ..
            } => engine.start(StartRequest {
                run_id: Some(run_id),
                workflow: workflow.expect("loaded above"),
                target,
                params: Value::Object(params.into_iter().collect()),
                name,
                dry_run,
                test: None,
                check_uncommitted: !allow_dirty,
            }),
            Kind::Resume(run_id) => engine.resume_with(&run_id, options),
        };
        let _ = done_sender.send(report);
    });

    let mut view = RunView::new(title, dry_run);
    view.can_apply = dry_run && !dry_run_locked;
    view.own_workflow = settings.trusted;
    view.agent = settings.agent.as_deref().map(agent_label);
    view.model = settings.decision_model.as_ref().map(DecisionModel::id);

    let mut screen = Screen::enter()?;
    let mut keys = EventStream::new();
    let mut tick = tokio::time::interval(Duration::from_millis(120));
    let mut signal = Box::pin(crate::workflow_exec::stop_requested());
    let mut signaled = false;
    // When Ctrl-C (or a signal) asked the run to stop: another one at
    // least `SAME_STOP_REQUEST` later quits without waiting, as in a text run.
    let mut interrupted_at: Option<Instant> = None;
    let escalates = |at: Option<Instant>| {
        at.is_some_and(|at| at.elapsed() >= crate::workflow_exec::SAME_STOP_REQUEST)
    };
    let mut report: Option<Result<RunReport>> = None;
    let mut messages_open = true;
    let mut gone = false;

    let action = loop {
        let drawn = screen.terminal.draw(|frame| render::run(frame, &view));
        if drawn.is_err() && !gone {
            // The terminal went away: stop, and wait for the end.
            gone = true;
            crate::utils::prompt::cancel_session(true);
            if report.is_some() {
                break Action::Exit;
            }
            stop();
            view.stopping = true;
            view.abandon_questions();
            crate::workflow_exec::mark_interrupted();
        }
        tokio::select! {
            message = messages.recv(), if messages_open => match message {
                Some(message) => {
                    receive(&mut view, &summary, message);
                    while let Ok(message) = messages.try_recv() {
                        receive(&mut view, &summary, message);
                    }
                }
                // The engine is gone; its end comes through `done`.
                None => messages_open = false,
            },
            result = &mut done, if report.is_none() => {
                // Everything the engine said before it ended comes first.
                while let Ok(message) = messages.try_recv() {
                    receive(&mut view, &summary, message);
                }
                let result = result
                    .map_err(|_| anyhow!("the workflow engine stopped unexpectedly"))
                    .and_then(|r| r.map_err(Into::into));
                if let Err(error) = &result {
                    view.phase = view::Phase::Finished {
                        status: RunStatus::Failed,
                        error: Some(error.to_string()),
                    };
                    view.can_apply = false;
                }
                if !dry_run {
                    view.add_recorded_diffs(&summary.diffs());
                }
                report = Some(result);
                if view.stopping || signaled {
                    break Action::Exit;
                }
            }
            event = keys.next(), if !gone => match event {
                Some(Ok(TermEvent::Key(key))) if key.kind != KeyEventKind::Release => {
                    match view.key(key) {
                        Action::Stop => {
                            stop();
                            view.abandon_questions();
                            crate::workflow_exec::mark_interrupted();
                            interrupted_at = Some(Instant::now());
                        }
                        Action::ForceQuit if escalates(interrupted_at) => {
                            break Action::ForceQuit;
                        }
                        Action::Exit if report.is_some() => break Action::Exit,
                        Action::Apply if report.is_some() => break Action::Apply,
                        _ => {}
                    }
                }
                Some(Ok(_)) => {}
                None | Some(Err(_)) => {
                    // The terminal went away: stop, and wait for the end.
                    gone = true;
                    crate::utils::prompt::cancel_session(true);
                    stop();
                    view.stopping = true;
                    view.abandon_questions();
                    if report.is_some() {
                        break Action::Exit;
                    }
                    crate::workflow_exec::mark_interrupted();
                }
            },
            _ = &mut signal => {
                signal = Box::pin(crate::workflow_exec::stop_requested());
                // Not a key: Ctrl-C arrives as one while this screen is
                // open. So nobody answers what comes after it either.
                crate::utils::prompt::cancel_session(false);
                if report.is_some() {
                    break Action::Exit;
                }
                if signaled && escalates(interrupted_at) {
                    break Action::ForceQuit;
                }
                if !signaled {
                    signaled = true;
                    stop();
                    view.stopping = true;
                    view.abandon_questions();
                    crate::workflow_exec::mark_interrupted();
                    interrupted_at.get_or_insert_with(Instant::now);
                }
            }
            _ = tick.tick() => view.tick = view.tick.wrapping_add(1),
        }
    };
    drop(keys);
    drop(screen);
    for notice in &view.experimental_notices {
        tell!("{notice}");
    }
    if action == Action::ForceQuit {
        // The screen is closed: the terminal is the user's again.
        tell!(
            "{}",
            console::style("Quit without waiting for the run to stop.")
                .yellow()
                .bold()
        );
        crate::workflow_exec::quit_now();
    }

    // Wait for the engine if the screen closed first.
    let result = match report {
        Some(result) => result,
        None => done
            .await
            .map_err(|_| anyhow!("the workflow engine stopped unexpectedly"))
            .and_then(|r| r.map_err(Into::into)),
    };
    let report = result?;
    let outcome = ExecOutcome {
        report,
        summary,
        duration: started.elapsed(),
        dry_run,
        format: settings.format,
    };
    print_record(&view);
    crate::workflow_exec::print_ending(&outcome, settings.format, !dry_run, settings.show_output);
    Ok((outcome, action))
}

fn receive(view: &mut RunView, summary: &Summary, message: Message) {
    match message {
        Message::Event(event) => {
            let step_finished = matches!(event, Event::StepFinished { .. });
            view.apply(event);
            if step_finished && !view.dry_run {
                view.add_recorded_diffs(&summary.diffs());
            }
        }
        Message::Approval(approval, reply) => {
            if view.stopping {
                let _ = reply.send(view::unanswered(&approval));
            } else {
                view.ask_approval(approval, reply);
            }
        }
        Message::Agent(choices, reply) => {
            if view.stopping {
                let _ = reply.send(None);
            } else {
                view.ask_agent(choices, reply);
            }
        }
        Message::Choice(question, options, selected, reply) => {
            if view.stopping {
                let _ = reply.send(None);
            } else {
                view.ask_choice(question, options, selected, reply);
            }
        }
        Message::Withdrawn => view.withdraw_approval(),
    }
}

/// What the run did, printed after the screen closes so it stays in the
/// terminal's scrollback.
fn print_record(view: &RunView) {
    let mut lines = vec![format!(
        "{} {}{}",
        style(if view.resumed { "Resumed run" } else { "Run" }).bold(),
        style(view.run_id.as_deref().unwrap_or("-")).dim(),
        if view.dry_run {
            style(" (dry run)").yellow().to_string()
        } else {
            String::new()
        }
    )];
    for step in &view.steps {
        let symbol = match step.state {
            StepState::Succeeded => style("✓").green(),
            StepState::Replayed => style("↺").dim(),
            StepState::Skipped => style("↷").dim(),
            StepState::Partial => style("◐").yellow(),
            StepState::Failed => style("✗").red(),
            StepState::Canceled => style("■").yellow(),
            StepState::AwaitingApproval => style("‖").yellow(),
            StepState::Waiting | StepState::Running => style("…").dim(),
        };
        let mut line = format!("{symbol} {}", step.label);
        if let Some(error) = step
            .error
            .as_ref()
            .filter(|_| matches!(step.state, StepState::Failed | StepState::Partial))
        {
            line.push_str(&format!(": {error}"));
        }
        lines.push(line);
    }
    if !view.diffs.is_empty() {
        let (additions, deletions) = view.diffs.iter().fold((0, 0), |(a, d), diff| {
            (a + diff.additions, d + diff.deletions)
        });
        lines.push(format!(
            "{} file{} {} ({}, {})",
            view.diffs.len(),
            if view.diffs.len() == 1 { "" } else { "s" },
            if view.dry_run {
                "would change"
            } else {
                "changed"
            },
            style(format!("+{additions}")).green(),
            style(format!("-{deletions}")).red()
        ));
    }
    if matches!(
        view.phase,
        view::Phase::Finished {
            status: RunStatus::Succeeded,
            ..
        }
    ) {
        lines.push(style("Done").green().bold().to_string());
    }
    tell!("{}", lines.join("\n"));
}

#[cfg(test)]
mod opt_in_tests {
    use super::opted_in;

    #[test]
    fn the_launcher_is_off_unless_asked_for() {
        for value in ["1", "true", "ON", " yes "] {
            assert!(opted_in(Some(value)), "{value}");
        }
        for value in [None, Some(""), Some("0"), Some("false"), Some("off")] {
            assert!(!opted_in(value), "{value:?}");
        }
    }
}

#[cfg(test)]
mod consent_tests {
    use super::*;
    use codemod_workflow::assess::ConsentPrompts;

    fn settings() -> codemod_workflow::assess::Settings {
        let layers = codemod_workflow::assess::config::Layers::default();
        let env = [("TYPESAFE_API_KEY".to_string(), "secret".to_string())]
            .into_iter()
            .collect();
        codemod_workflow::assess::config::resolve(
            &codemod_workflow::assess::ModelPreference::default(),
            &layers,
            &env,
        )
        .unwrap()
    }

    /// The launcher asks on its screen, naming the destination and the key,
    /// and only a yes allows it; `--approve` does not answer it.
    #[test]
    fn the_run_screen_asks_whether_ask_may_send_files() {
        let (sender, mut messages) = unbounded_channel();
        let interaction = Arc::new(ScreenInteraction {
            messages: sender,
            approvals: crate::control::Approvals {
                all: true,
                ids: Vec::new(),
            },
            asking: Mutex::new(()),
        });
        let consent = ScreenConsent(interaction);
        for (answer, allowed) in [
            (Decision::Approved, true),
            (Decision::Denied, false),
            (Decision::Deferred, false),
        ] {
            let screen = std::thread::spawn(move || match messages.blocking_recv() {
                Some(Message::Approval(Approval::Manual { message }, reply)) => {
                    reply.send(answer).unwrap();
                    (message, messages)
                }
                _ => panic!("no question reached the screen"),
            });
            assert_eq!(consent.allow(&settings()), allowed, "{answer:?}");
            let (message, back) = screen.join().unwrap();
            messages = back;
            assert!(
                message.contains("System One (api.typesafe.ai, model jev-latest)")
                    && message.contains("TYPESAFE_API_KEY")
                    && !message.contains("secret"),
                "{message}"
            );
        }
        assert_eq!(consent.key(&settings()), None);
    }
}

#[cfg(test)]
mod withdraw_tests {
    use super::*;

    /// An approval on the screen stops waiting when its step is stopped from
    /// elsewhere (`workflow cancel` in another terminal), unanswered, and
    /// the screen is told to take it off.
    #[test]
    fn an_approval_stops_waiting_when_its_step_is_stopped() {
        let (sender, mut messages) = unbounded_channel();
        let interaction = ScreenInteraction {
            messages: sender,
            approvals: crate::control::Approvals::default(),
            asking: Mutex::new(()),
        };
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let screen = std::thread::spawn(move || {
            // Shown, never answered.
            let shown = messages.blocking_recv();
            assert!(matches!(shown, Some(Message::Approval(..))));
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            let next = messages.blocking_recv();
            (shown, next)
        });
        let decision = interaction.ask(
            &Ask {
                id: "approval:1".into(),
                step: Some("1".into()),
                stop: Some(stop),
                trusted: false,
            },
            &Approval::Manual {
                message: "Ship it?".into(),
            },
        );
        assert_eq!(decision, Decision::Deferred);
        let (_shown, next) = screen.join().unwrap();
        assert!(matches!(next, Some(Message::Withdrawn)));
    }

    /// A choice stops waiting the same way: no answer, taken off the screen.
    #[test]
    fn a_choice_stops_waiting_when_its_step_is_stopped() {
        let (sender, mut messages) = unbounded_channel();
        let interaction = ScreenInteraction {
            messages: sender,
            approvals: crate::control::Approvals::default(),
            asking: Mutex::new(()),
        };
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let screen = std::thread::spawn(move || {
            let shown = messages.blocking_recv();
            assert!(matches!(shown, Some(Message::Choice(..))));
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            messages.blocking_recv()
        });
        let choice = interaction.choose(
            &Ask {
                id: "choice:1".into(),
                step: Some("1".into()),
                stop: Some(stop),
                trusted: false,
            },
            "Which one?",
            &["a".into(), "b".into()],
            "a",
        );
        assert_eq!(choice, None);
        assert!(matches!(screen.join().unwrap(), Some(Message::Withdrawn)));
    }
}
