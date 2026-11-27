//! Keeping known credentials out of what a run records and reports.
//!
//! A run knows some of the secrets it handles: parameters the workflow marks
//! secret (`@secret` in `workflow.ts`, `secret: true` in workflow.yaml),
//! the values of environment variables whose names say they hold one
//! (`GITHUB_TOKEN`, `*_API_KEY`, ...), header values an `http()` step reads
//! from the environment, and an `agent()` step's `apiKey`. The run's
//! [`Redactor`] holds them, and everything the run writes down or reports
//! goes through it first: run and step records (`RedactingStore`), events
//! (and so the journal, `--format jsonl` and the TUI: `RedactingSink`), and
//! the questions it asks. Each value is replaced by a marker naming where it
//! came from, `[redacted:param.token]`, `[redacted:env.GITHUB_TOKEN]`, never
//! by anything derived from the value.
//!
//! The workflow itself still gets the real values. A resumed run gets them
//! back too: markers for a parameter or an environment variable are filled
//! in again from what the resumed run was given (the parameter passed
//! again, the variable set again) in the step history the body replays, so
//! finished steps still match and are not run again. A run that cannot fill
//! one in refuses to resume and says what it needs.
//!
//! This is not a secret scanner. Only values the run knows are replaced:
//! a credential in a parameter that is not marked secret, in a file, or
//! printed by a command in another form (encoded, split, quoted) is not
//! detected. Values shorter than [`MIN_SECRET_LEN`] (environment variables:
//! [`MIN_ENV_SECRET_LEN`]) are not searched for in text, where they would
//! match too much; a secret parameter's own value is replaced whatever its
//! length.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{Arc, RwLock};

use butterflow_state::run_store::{
    RunLease, RunRecord, RunStore, StepRecord, StoreResult, TargetHolder, UnreadableRun,
};
use serde_json::Value;

use crate::events::{Event, EventSink, StepResult};
use crate::interaction::Approval;

/// The shortest secret value searched for in text.
pub const MIN_SECRET_LEN: usize = 4;
/// The shortest value of a credential-like environment variable searched
/// for in text: shorter ones are flags and ids rather than credentials.
pub const MIN_ENV_SECRET_LEN: usize = 8;

const MARKER_OPEN: &str = "[redacted:";

/// What replaces a secret from `source` (`param.token`, `env.NPM_TOKEN`).
pub fn marker(source: &str) -> String {
    format!("{MARKER_OPEN}{source}]")
}

/// The sources of the markers in `text`.
pub fn sources_in(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find(MARKER_OPEN) {
        rest = &rest[start + MARKER_OPEN.len()..];
        let Some(end) = rest.find(']') else { break };
        let source = &rest[..end];
        if !source.is_empty()
            && source
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        {
            found.insert(source.to_string());
        }
        rest = &rest[end..];
    }
    found
}

/// Whether a marker's value comes back on resume: a parameter (given
/// again) or an environment variable (set again). Others (`agent.apiKey`,
/// `http.header`, `http.set-cookie`) are left as they are, also in step
/// keys, which leave those values out in the first place.
pub fn is_restorable(source: &str) -> bool {
    source.starts_with("param.") || source.starts_with("env.")
}

/// Whether an environment variable's name says it holds a credential:
/// one of its `_`-separated words is `TOKEN`, `SECRET`, `PASSWORD`,
/// `PASSWD`, `APIKEY`, `CREDENTIAL(S)`, `COOKIE` or `AUTH`, or it has
/// `API_KEY`, `ACCESS_KEY` or `PRIVATE_KEY` in it. Names that hold paths
/// or sockets (`*_FILE`, `*_PATH`, `*_DIR`, `*_SOCK`) do not.
pub fn is_secret_env(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let words: Vec<&str> = upper.split('_').filter(|w| !w.is_empty()).collect();
    if matches!(
        words.last().copied(),
        Some("FILE" | "PATH" | "DIR" | "SOCK" | "SOCKET")
    ) {
        return false;
    }
    words.iter().any(|word| {
        matches!(
            *word,
            "TOKEN"
                | "SECRET"
                | "PASSWORD"
                | "PASSWD"
                | "APIKEY"
                | "CREDENTIAL"
                | "CREDENTIALS"
                | "COOKIE"
                | "AUTH"
        )
    }) || words
        .windows(2)
        .any(|pair| matches!(pair, ["API" | "ACCESS" | "PRIVATE", "KEY"]))
}

#[derive(Clone)]
struct Secret {
    source: String,
    value: String,
    /// The value as it appears inside a JSON string.
    escaped: String,
    /// Searched for in text (long enough).
    searched: bool,
}

/// The secrets a run knows, and what replaces them. Shared by a run and the
/// codemods nested in it; secrets met while the run goes on are added.
#[derive(Default)]
pub struct Redactor {
    inner: RwLock<Inner>,
}

#[derive(Default)]
struct Inner {
    /// Longest value first, so a secret containing another is replaced
    /// whole.
    secrets: Vec<Secret>,
    /// Parameters the workflow marks secret: replaced in the run's
    /// recorded parameters by name, whatever their value.
    params: BTreeSet<String>,
}

impl Redactor {
    pub fn new() -> Self {
        Self::default()
    }

    /// A redactor knowing the credential-like variables of `vars` (see
    /// [`is_secret_env`]).
    pub fn with_env(vars: impl IntoIterator<Item = (String, String)>) -> Self {
        let redactor = Self::new();
        for (name, value) in vars {
            if is_secret_env(&name) && value.len() >= MIN_ENV_SECRET_LEN {
                redactor.add(&format!("env.{name}"), &value);
            }
        }
        redactor
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, Inner> {
        self.inner.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self) -> std::sync::RwLockWriteGuard<'_, Inner> {
        self.inner.write().unwrap_or_else(|e| e.into_inner())
    }

    /// Know `value` as a secret from `source`. A value already known keeps
    /// its first source, so markers stay the same across resumes.
    pub fn add(&self, source: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        let mut inner = self.write();
        if inner.secrets.iter().any(|secret| secret.value == value) {
            return;
        }
        let escaped = serde_json::to_string(value)
            .map(|quoted| quoted[1..quoted.len() - 1].to_string())
            .unwrap_or_else(|_| value.to_string());
        inner.secrets.push(Secret {
            source: source.to_string(),
            value: value.to_string(),
            escaped,
            searched: value.len() >= MIN_SECRET_LEN,
        });
        inner
            .secrets
            .sort_by_key(|secret| std::cmp::Reverse(secret.value.len()));
    }

    /// Know the parameters `names` of `params` as secret.
    pub fn add_params(&self, names: &[String], params: &Value) {
        for name in names {
            self.write().params.insert(name.clone());
            match params.get(name) {
                Some(Value::String(value)) => self.add(&format!("param.{name}"), value),
                Some(Value::Null) | None => {}
                Some(other) => self.add(&format!("param.{name}"), &other.to_string()),
            }
        }
    }

    /// The parameters known as secret.
    pub fn secret_params(&self) -> BTreeSet<String> {
        self.read().params.clone()
    }

    /// The value known from `source`, if any.
    pub fn value_of(&self, source: &str) -> Option<String> {
        self.read()
            .secrets
            .iter()
            .find(|secret| secret.source == source)
            .map(|secret| secret.value.clone())
    }

    pub fn is_empty(&self) -> bool {
        let inner = self.read();
        inner.secrets.is_empty() && inner.params.is_empty()
    }

    /// `text` with every known secret replaced by its marker.
    pub fn text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        self.replace(text, |secret| &secret.value)
    }

    /// Like [`Self::text`], for JSON text (a step's key): secrets are
    /// matched as they are written inside a JSON string.
    pub fn json_text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        self.replace(text, |secret| &secret.escaped)
    }

    fn replace<'t>(&self, text: &'t str, form: impl Fn(&Secret) -> &String) -> Cow<'t, str> {
        let inner = self.read();
        let mut out = Cow::Borrowed(text);
        for secret in inner.secrets.iter().filter(|secret| secret.searched) {
            let needle = form(secret);
            if out.contains(needle.as_str()) {
                out = Cow::Owned(out.replace(needle.as_str(), &marker(&secret.source)));
            }
        }
        out
    }

    /// `value` with every known secret in its strings (and object keys)
    /// replaced.
    pub fn value(&self, value: &Value) -> Value {
        if self.is_empty() {
            return value.clone();
        }
        self.map_strings(value, &|text| self.text(text).into_owned())
    }

    fn map_strings(&self, value: &Value, f: &dyn Fn(&str) -> String) -> Value {
        match value {
            Value::String(text) => Value::String(f(text)),
            Value::Array(items) => {
                Value::Array(items.iter().map(|v| self.map_strings(v, f)).collect())
            }
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, v)| (f(key), self.map_strings(v, f)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    /// `text` with markers of known sources replaced by their values again;
    /// markers of unknown sources stay.
    pub fn restore_text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        self.restore(text, |secret| &secret.value)
    }

    fn restore<'t>(&self, text: &'t str, form: impl Fn(&Secret) -> &String) -> Cow<'t, str> {
        if !text.contains(MARKER_OPEN) {
            return Cow::Borrowed(text);
        }
        let inner = self.read();
        let mut out = text.to_string();
        // Only values a resumed run gets again from where they came from;
        // the others were never kept (see `is_restorable`).
        for source in sources_in(text).into_iter().filter(|s| is_restorable(s)) {
            if let Some(secret) = inner.secrets.iter().find(|s| s.source == source) {
                out = out.replace(&marker(&source), form(secret));
            }
        }
        Cow::Owned(out)
    }

    /// A recorded step as the workflow body replays it: secrets it knows
    /// filled in again (see the module documentation).
    pub fn restore_step(&self, step: &StepRecord) -> StepRecord {
        let mut step = step.clone();
        step.label = self.restore_text(&step.label).into_owned();
        step.key = self
            .restore(&step.key, |secret| &secret.escaped)
            .into_owned();
        step.result = step
            .result
            .as_ref()
            .map(|value| self.map_strings(value, &|text| self.restore_text(text).into_owned()));
        step.error = step.error.map(|e| self.restore_text(&e).into_owned());
        step
    }

    /// A step as it is recorded.
    pub fn step(&self, step: &StepRecord) -> StepRecord {
        let mut step = step.clone();
        if self.is_empty() {
            return step;
        }
        step.label = self.text(&step.label).into_owned();
        step.key = self.json_text(&step.key).into_owned();
        step.result = step.result.as_ref().map(|value| self.value(value));
        step.error = step.error.map(|e| self.text(&e).into_owned());
        step
    }

    /// A run as it is recorded: its secret parameters replaced by name.
    pub fn run(&self, run: &RunRecord) -> RunRecord {
        let mut run = run.clone();
        if self.is_empty() {
            return run;
        }
        run.params = self.params(&run.params);
        run.name = run.name.map(|n| self.text(&n).into_owned());
        run.error = run.error.map(|e| self.text(&e).into_owned());
        run.awaiting = run.awaiting.map(|a| self.text(&a).into_owned());
        run.output = run.output.as_ref().map(|o| self.value(o));
        run
    }

    /// A run's parameters as an event reports them.
    /// A run's parameters as they are recorded and reported: secret ones
    /// replaced by name, known secrets in the others replaced.
    pub fn params(&self, params: &Value) -> Value {
        if self.is_empty() {
            return params.clone();
        }
        let secret = self.secret_params();
        let mut params = params.clone();
        if let Value::Object(map) = &mut params {
            for (name, value) in map.iter_mut() {
                if secret.contains(name) && !value.is_null() {
                    *value = Value::String(marker(&format!("param.{name}")));
                }
            }
        }
        self.value(&params)
    }

    /// A question as it is asked: the person sees, and the journal keeps,
    /// markers in place of secrets.
    pub fn approval(&self, approval: &Approval) -> Approval {
        if self.is_empty() {
            return approval.clone();
        }
        let t = |text: &String| self.text(text).into_owned();
        match approval {
            Approval::Manual { message } => Approval::Manual {
                message: t(message),
            },
            Approval::ShellCommand { command } => Approval::ShellCommand {
                command: t(command),
            },
            Approval::Capabilities { modules } => Approval::Capabilities {
                modules: modules.clone(),
            },
            Approval::PullRequest { title, branch } => Approval::PullRequest {
                title: t(title),
                branch: t(branch),
            },
            Approval::InterruptedStep { label, position } => Approval::InterruptedStep {
                label: t(label),
                position: *position,
            },
            Approval::Agent {
                agent,
                prompt,
                autonomy,
                endpoint,
            } => Approval::Agent {
                agent: agent.clone(),
                prompt: t(prompt),
                autonomy: autonomy.clone(),
                endpoint: endpoint.as_ref().map(t),
            },
            Approval::HttpRequest { method, url, env } => Approval::HttpRequest {
                method: method.clone(),
                url: t(url),
                env: env.clone(),
            },
            Approval::UncommittedChanges {
                path,
                not_a_repository,
            } => Approval::UncommittedChanges {
                path: path.clone(),
                not_a_repository: *not_a_repository,
            },
        }
    }

    /// An event as it is reported.
    pub fn event(&self, event: Event) -> Event {
        if self.is_empty() {
            return event;
        }
        let t = |text: String| match self.text(&text) {
            Cow::Borrowed(_) => text,
            Cow::Owned(redacted) => redacted,
        };
        let o = |text: Option<String>| text.map(t);
        match event {
            Event::RunStarted {
                run_id,
                workflow,
                resumed,
                target,
                params,
                dry_run,
                settings,
            } => Event::RunStarted {
                run_id,
                workflow,
                resumed,
                target,
                params: self.params(&params),
                dry_run,
                settings,
            },
            Event::StepStarted { at, label, kind } => Event::StepStarted {
                at,
                label: t(label),
                kind,
            },
            Event::StepReplayed { at, label, kind } => Event::StepReplayed {
                at,
                label: t(label),
                kind,
            },
            Event::StepLog { at, line } => Event::StepLog { at, line: t(line) },
            Event::RunLog { line, step } => Event::RunLog {
                line: t(line),
                step,
            },
            Event::StepAgent {
                at,
                agent,
                activity,
            } => {
                let activity = serde_json::to_value(&activity)
                    .ok()
                    .map(|value| self.value(&value))
                    .and_then(|value| serde_json::from_value(value).ok())
                    .unwrap_or(activity);
                Event::StepAgent {
                    at,
                    agent,
                    activity,
                }
            }
            Event::StepRetrying {
                at,
                label,
                attempt,
                attempts,
                error,
            } => Event::StepRetrying {
                at,
                label: t(label),
                attempt,
                attempts,
                error: t(error),
            },
            Event::StepFinished {
                at,
                label,
                kind,
                status,
                error,
                duration_ms,
            } => Event::StepFinished {
                at,
                label: t(label),
                kind,
                status,
                error: o(error),
                duration_ms,
            },
            Event::StepDiff {
                at,
                path,
                diff,
                additions,
                deletions,
                diff_omitted,
            } => Event::StepDiff {
                at,
                path: t(path),
                diff: t(diff),
                additions,
                deletions,
                diff_omitted,
            },
            Event::Question {
                id,
                kind,
                step,
                message,
                approval,
                choices,
            } => Event::Question {
                id,
                kind,
                step,
                message: t(message),
                approval: approval.as_ref().map(|a| self.approval(a)),
                choices,
            },
            Event::ControlError { message, line } => Event::ControlError {
                message: t(message),
                line: t(line),
            },
            Event::RunDiff {
                path,
                diff,
                additions,
                deletions,
            } => Event::RunDiff {
                path: t(path),
                diff: t(diff),
                additions,
                deletions,
            },
            Event::RunFinished {
                run_id,
                status,
                error,
                awaiting,
                question,
                failed_files,
                partial_steps,
                output,
                output_omitted,
                steps,
            } => Event::RunFinished {
                run_id,
                status,
                error: o(error),
                awaiting: o(awaiting),
                question,
                failed_files,
                partial_steps: partial_steps
                    .into_iter()
                    .map(|mut step| {
                        step.label = t(step.label);
                        step
                    })
                    .collect(),
                output: self.value(&output),
                output_omitted,
                steps: steps
                    .into_iter()
                    .map(|step| StepResult {
                        label: t(step.label),
                        result: self.value(&step.result),
                        ..step
                    })
                    .collect(),
            },
            event @ (Event::Experimental { .. }
            | Event::StepProgress { .. }
            | Event::QuestionClosed { .. }) => event,
        }
    }

    /// How a run ended, as it is reported.
    pub fn ending(&self, ending: &crate::run::Ending) -> crate::run::Ending {
        use crate::run::Ending;
        if self.is_empty() {
            return ending.clone();
        }
        let t = |text: &String| self.text(text).into_owned();
        match ending {
            Ending::Succeeded(output) => Ending::Succeeded(self.value(output)),
            Ending::Failed(error) => Ending::Failed(t(error)),
            Ending::FailedWithOutput {
                error,
                output,
                exit_code,
            } => Ending::FailedWithOutput {
                error: t(error),
                output: self.value(output),
                exit_code: *exit_code,
            },
            Ending::Rejected(message) => Ending::Rejected(t(message)),
            Ending::AwaitingApproval(message) => Ending::AwaitingApproval(t(message)),
            Ending::Stopped(label) => Ending::Stopped(t(label)),
            other => other.clone(),
        }
    }
}

/// Reports events with known secrets replaced: the one way a run's events
/// reach the CLI (text, TUI, JSONL, the journal) or a host.
pub(crate) struct RedactingSink {
    pub inner: Arc<dyn EventSink>,
    pub redactor: Arc<Redactor>,
}

impl EventSink for RedactingSink {
    fn emit(&self, event: Event) {
        self.inner.emit(self.redactor.event(event));
    }
}

/// Records runs and steps with known secrets replaced; reads as stored.
pub(crate) struct RedactingStore {
    pub inner: Arc<dyn RunStore>,
    pub redactor: Arc<Redactor>,
}

impl RunStore for RedactingStore {
    fn put_run(&self, run: &RunRecord) -> StoreResult<()> {
        self.inner.put_run(&self.redactor.run(run))
    }
    fn get_run(&self, run_id: &str) -> StoreResult<Option<RunRecord>> {
        self.inner.get_run(run_id)
    }
    fn list_runs(&self, limit: usize) -> StoreResult<Vec<RunRecord>> {
        self.inner.list_runs(limit)
    }
    fn list_unreadable(&self) -> StoreResult<Vec<UnreadableRun>> {
        self.inner.list_unreadable()
    }
    fn put_step(&self, run_id: &str, step: &StepRecord) -> StoreResult<()> {
        self.inner.put_step(run_id, &self.redactor.step(step))
    }
    fn load_steps(&self, run_id: &str) -> StoreResult<Vec<StepRecord>> {
        self.inner.load_steps(run_id)
    }
    fn acquire(&self, run_id: &str) -> StoreResult<Option<Box<dyn RunLease>>> {
        self.inner.acquire(run_id)
    }
    fn is_held(&self, run_id: &str) -> StoreResult<bool> {
        self.inner.is_held(run_id)
    }
    fn lock_run_state(&self, run_id: &str) -> StoreResult<Box<dyn RunLease>> {
        self.inner.lock_run_state(run_id)
    }
    fn lock_target(
        &self,
        target: &std::path::Path,
        run_id: &str,
    ) -> StoreResult<Result<Box<dyn RunLease>, TargetHolder>> {
        self.inner.lock_target(target, run_id)
    }
    fn request_cancel(&self, run_id: &str) -> StoreResult<()> {
        self.inner.request_cancel(run_id)
    }
    fn cancel_requested(&self, run_id: &str) -> StoreResult<bool> {
        self.inner.cancel_requested(run_id)
    }
    fn clear_cancel(&self, run_id: &str) -> StoreResult<()> {
        self.inner.clear_cancel(run_id)
    }
    fn send_event(&self, run_id: &str, name: &str, data: &Value) -> StoreResult<()> {
        self.inner.send_event(run_id, name, data)
    }
    fn take_event(&self, run_id: &str, name: &str) -> StoreResult<Option<Value>> {
        self.inner.take_event(run_id, name)
    }
    fn append_journal(&self, run_id: &str, line: &str) -> StoreResult<()> {
        self.inner
            .append_journal(run_id, &self.redactor.json_text(line))
    }
    fn read_journal(&self, run_id: &str, cursor: u64) -> StoreResult<(Vec<String>, u64)> {
        self.inner.read_journal(run_id, cursor)
    }
}

/// What a resumed run needs given again before it can go on: secret
/// parameters it was started with, and the sources of markers in its
/// recorded steps it does not know now.
pub(crate) fn missing_for_resume(
    redactor: &Redactor,
    params: &Value,
    steps: &[StepRecord],
) -> (Vec<String>, Vec<String>) {
    let mut missing_params = Vec::new();
    if let Value::Object(map) = params {
        for (name, value) in map {
            if value.as_str() == Some(marker(&format!("param.{name}")).as_str()) {
                missing_params.push(name.clone());
            }
        }
    }
    let mut sources = BTreeSet::new();
    for step in steps {
        sources.extend(sources_in(&step.key));
        sources.extend(sources_in(&step.label));
        if let Some(result) = &step.result {
            sources.extend(sources_in(&result.to_string()));
        }
    }
    let missing_env = sources
        .into_iter()
        .filter(|source| source.starts_with("env.") || source.starts_with("param."))
        .filter(|source| redactor.value_of(source).is_none())
        .filter(|source| {
            // A parameter asked for above is named once.
            !source
                .strip_prefix("param.")
                .is_some_and(|name| missing_params.iter().any(|p| p == name))
        })
        .collect();
    (missing_params, missing_env)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENTINEL: &str = "SENTINEL-not-a-real-token-1234";

    #[test]
    fn known_values_become_markers_and_come_back() {
        let redactor = Redactor::new();
        redactor.add("param.token", SENTINEL);
        let text = format!("curl -H 'Authorization: Bearer {SENTINEL}' https://example.test");
        let redacted = redactor.text(&text);
        assert!(!redacted.contains(SENTINEL));
        assert!(redacted.contains("[redacted:param.token]"));
        assert_eq!(redactor.restore_text(&redacted), text);
    }

    #[test]
    fn values_with_json_escapes_are_found_in_keys() {
        let redactor = Redactor::new();
        let secret = "quote\"and\\slash-SENTINEL";
        redactor.add("param.token", secret);
        let key =
            serde_json::to_string(&serde_json::json!([null, {"command": format!("x {secret}")}]))
                .unwrap();
        let redacted = redactor.json_text(&key);
        assert!(!redacted.contains("SENTINEL"), "{redacted}");
        serde_json::from_str::<Value>(&redacted).expect("still JSON");
        let step = StepRecord {
            position: 0,
            label: "l".into(),
            key: redacted.into_owned(),
            status: butterflow_state::run_store::StepStatus::Succeeded,
            result: None,
            error: None,
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts: None,
            files: None,
            duration_ms: None,
        };
        assert_eq!(redactor.restore_step(&step).key, key);
    }

    #[test]
    fn credential_like_variables_are_known_and_others_are_not() {
        let redactor = Redactor::with_env([
            ("GITHUB_TOKEN".to_string(), SENTINEL.to_string()),
            (
                "MY_SERVICE_API_KEY".to_string(),
                "key-SENTINEL-5678".to_string(),
            ),
            (
                "GIT_AUTHOR_NAME".to_string(),
                "Some Author Name".to_string(),
            ),
            (
                "SSH_AUTH_SOCK".to_string(),
                "/tmp/agent.sock.123".to_string(),
            ),
            ("SHORT_TOKEN".to_string(), "1".to_string()),
        ]);
        assert_eq!(
            redactor.value_of("env.GITHUB_TOKEN").as_deref(),
            Some(SENTINEL)
        );
        assert!(redactor.value_of("env.MY_SERVICE_API_KEY").is_some());
        assert!(redactor.value_of("env.GIT_AUTHOR_NAME").is_none());
        assert!(redactor.value_of("env.SSH_AUTH_SOCK").is_none());
        assert!(redactor.value_of("env.SHORT_TOKEN").is_none());
        assert_eq!(redactor.text("Some Author Name"), "Some Author Name");
    }

    #[test]
    fn a_secret_param_is_replaced_by_name_and_others_stay() {
        let redactor = Redactor::new();
        let params = serde_json::json!({ "token": "ab", "name": "api" });
        redactor.add_params(&["token".to_string()], &params);
        let shown = redactor.params(&params);
        assert_eq!(
            shown,
            serde_json::json!({ "token": "[redacted:param.token]", "name": "api" })
        );
        // Too short to search for in text, where it would match too much.
        assert_eq!(redactor.text("about"), "about");
    }

    #[test]
    fn nothing_known_changes_nothing() {
        let redactor = Redactor::new();
        assert!(redactor.is_empty());
        assert!(matches!(redactor.text("hello"), Cow::Borrowed(_)));
        assert_eq!(
            redactor.restore_text("[redacted:env.X]"),
            "[redacted:env.X]"
        );
    }

    #[test]
    fn markers_name_their_sources() {
        let sources =
            sources_in("a [redacted:param.token] b [redacted:env.NPM_TOKEN] [redacted:bad source]");
        assert_eq!(
            sources.into_iter().collect::<Vec<_>>(),
            ["env.NPM_TOKEN", "param.token"]
        );
    }
}
