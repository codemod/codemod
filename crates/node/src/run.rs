//! A run whose body Node runs: a thin binding over [`HostedRun`].

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use butterflow_state::run_store::{LocalStore, MemoryStore, RunStore, StepRecord};
use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_workflow::events::CollectEvents;
use codemod_workflow::interaction::NonInteractive;
use codemod_workflow::{Ending, Engine, HostedRun, OpenRequest, Services, Summary, TestPlan};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::Deserialize;
use serde_json::{json, Map, Value};

/// `run.semantic(options)`: the step, and what its analysis needs.
#[napi(object)]
pub struct SemanticOptions {
    pub position: u32,
    pub label: String,
    /// A `forEachFile` step's files, relative to the target; none for a
    /// function step.
    pub files: Option<Vec<String>>,
    /// The step's language, for `join()` without one.
    pub language: Option<String>,
    /// The step's callback's id: for a callback imported from its file,
    /// what its module imports decides whether the checker runs.
    pub callback_id: Option<String>,
    /// The step's callback, as source: calling `types` turns the
    /// TypeScript 7 checker on.
    pub callback: String,
    /// Turn the checker on whatever the callback reads like.
    pub types: Option<bool>,
    /// A `forEachFile` step's `semanticScope`: `"workspace"` (absent) or
    /// `"selection"`.
    pub scope: Option<String>,
}

/// A step's semantic analysis: `call(request)` answers one
/// `codemod/semantic` request (JSON in, JSON out); `close()` ends it.
#[napi]
pub struct SemanticSession {
    inner: codemod_workflow::HostedSemantic,
}

#[napi]
impl SemanticSession {
    #[napi]
    pub fn call(&self, request: String) -> String {
        self.inner.call(request)
    }

    #[napi]
    pub fn close(&self) {
        self.inner.close();
    }
}

#[napi(object)]
pub struct OpenOptions {
    /// The workflow file; relative task paths resolve against its directory.
    pub workflow: String,
    pub target: String,
    pub params: Option<Value>,
    pub name: Option<String>,
    pub dry_run: Option<bool>,
    /// Stop after the step with this label (a test run).
    pub until: Option<String>,
    /// Results for steps that should not run, by label (a test run).
    pub given: Option<Map<String, Value>>,
    /// Give every approval the workflow asks for.
    pub approve: Option<bool>,
    /// Give these questions only, by id (`http:0`, `shell:2`), as
    /// `codemod workflow resume --approve <id>` does.
    pub approved: Option<Vec<String>>,
    /// Capabilities for host tasks' transforms, on top of codemod.yaml's.
    pub capabilities: Option<Vec<String>>,
    /// `"memory"` (the default for tests and dry runs) or `"local"`.
    pub store: Option<String>,
    /// Continue this run instead of starting one (`store: "local"`).
    pub resume: Option<String>,
    pub rerun_steps: Option<Vec<u32>>,
    pub skip_steps: Option<Vec<u32>>,
    /// The decision model `ask` of `codemod/ai` asks, over what the workflow's
    /// codemod.yaml, the user config and the environment choose. Its
    /// `api_key` and `base_url` are for the provider it names, else the one
    /// the run's calls resolve to, and no other.
    pub decision_model: Option<DecisionModelOptions>,
}

#[napi(object)]
pub struct DecisionModelOptions {
    /// `"systemone"` or `"openai"`.
    pub provider: Option<String>,
    pub model: Option<String>,
    pub api_key: Option<String>,
    /// The API root, for a proxy or a fake in tests.
    pub base_url: Option<String>,
}

struct Inner {
    run: HostedRun,
    events: Arc<CollectEvents>,
    summary: Arc<Summary>,
}

#[napi]
pub struct Run {
    inner: Arc<Inner>,
}

#[napi]
impl Run {
    #[napi(factory)]
    pub fn open(options: OpenOptions) -> Result<Self> {
        let workflow = PathBuf::from(&options.workflow);
        let workflow_dir = workflow
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        // The CLI builds a workflow before running it, and refuses what
        // cannot run in its isolates (a callback that changes an outer
        // variable, `fs` in the body, ...). The same rules hold here, so a
        // workflow that passes its tests also runs with the CLI.
        let callbacks = if workflow.is_file() && codemod_workflow::is_typescript(&workflow) {
            codemod_workflow::load_workflow(&workflow)
                .map_err(to_napi)?
                .built
                .callbacks
        } else {
            Default::default()
        };
        let test = if options.until.is_some() || options.given.is_some() {
            Some(TestPlan {
                until: options.until,
                given: options.given.unwrap_or_default(),
            })
        } else {
            None
        };
        let store: Arc<dyn RunStore> = match options.store.as_deref() {
            None | Some("memory") => Arc::new(MemoryStore::default()),
            // `CODEMOD_RUN_STORE_DIR` moves it, as for the CLI.
            Some("local") => Arc::new(match std::env::var_os("CODEMOD_RUN_STORE_DIR") {
                Some(dir) => LocalStore::new(dir),
                None => LocalStore::default_location(),
            }),
            Some(other) => {
                return Err(Error::from_reason(format!(
                    "unknown store '{other}'; use \"memory\" or \"local\""
                )))
            }
        };
        let mut capabilities = manifest_capabilities(&workflow_dir);
        for name in options.capabilities.unwrap_or_default() {
            let module = name
                .parse::<LlrtSupportedModules>()
                .map_err(|_| Error::from_reason(format!("unknown capability '{name}'")))?;
            capabilities.insert(module);
        }
        let decision = decision_model(&workflow, options.decision_model)?;
        let events = Arc::new(CollectEvents::default());
        let summary = Arc::new(Summary::default());
        let engine = Engine::new(
            store,
            events.clone(),
            Arc::new(Approvals {
                all: NonInteractive {
                    approve_all: options.approve.unwrap_or(true),
                },
                ids: options.approved.unwrap_or_default(),
            }),
            Services {
                capabilities,
                summary: Arc::clone(&summary),
                decision,
                ..Services::default()
            },
        );
        let run = match options.resume {
            Some(run_id) => engine.open_resumed_with(
                &run_id,
                codemod_workflow::ResumeOptions {
                    rerun_steps: options
                        .rerun_steps
                        .unwrap_or_default()
                        .into_iter()
                        .map(u64::from)
                        .collect(),
                    skip_steps: options
                        .skip_steps
                        .unwrap_or_default()
                        .into_iter()
                        .map(u64::from)
                        .collect(),
                    // Secret parameters, which the run does not store.
                    params: options
                        .params
                        .as_ref()
                        .and_then(Value::as_object)
                        .cloned()
                        .unwrap_or_default(),
                    ..Default::default()
                },
            ),
            None => engine.open(OpenRequest {
                workflow,
                target: PathBuf::from(&options.target),
                params: options.params.unwrap_or_else(|| json!({})),
                name: options.name,
                dry_run: options.dry_run.unwrap_or(false),
                test,
                callbacks,
            }),
        }
        .map_err(to_napi)?;
        Ok(Self {
            inner: Arc::new(Inner {
                run,
                events,
                summary,
            }),
        })
    }

    #[napi(getter)]
    pub fn target(&self) -> String {
        self.inner.run.target().to_string_lossy().into_owned()
    }

    #[napi(getter)]
    pub fn params(&self) -> Value {
        self.inner.run.params().clone()
    }

    #[napi(getter)]
    pub fn dry_run(&self) -> bool {
        self.inner.run.dry_run()
    }

    /// The run is in 2.1 compatibility mode: `commitEdits` keeps the first of
    /// two overlapping edits, as the CLI does.
    #[napi(getter)]
    pub fn compat(&self) -> bool {
        self.inner.run.compat()
    }

    /// The run's id: the workflow body's random numbers are seeded by it.
    #[napi(getter)]
    pub fn run_id(&self) -> String {
        self.inner.run.run_id().to_string()
    }

    /// When the run started (ms since the epoch), also on a resume: where
    /// the workflow body's clock starts.
    #[napi(getter)]
    pub fn started_at(&self) -> f64 {
        self.inner.run.started_at() as f64
    }

    /// Steps recorded by earlier executions of this run.
    #[napi]
    pub fn history(&self) -> Result<Value> {
        serde_json::to_value(self.inner.run.history()).map_err(to_napi)
    }

    /// `{ until, given }` when the run is a test, else `null`.
    #[napi]
    pub fn test_plan(&self) -> Result<Value> {
        serde_json::to_value(self.inner.run.test_plan()).map_err(to_napi)
    }

    // Values with integers cross as JSON text: napi turns every JS number
    // into a float.

    #[napi]
    pub fn record(&self, entry: String, duration_ms: f64) -> Result<()> {
        let step: StepRecord = serde_json::from_str(&entry).map_err(to_napi)?;
        self.inner
            .run
            .record(&step, duration_ms.max(0.0) as u64)
            .map_err(to_napi)
    }

    #[napi]
    pub fn event(&self, event: String) -> Result<()> {
        self.inner.run.event(&event).map_err(Error::from_reason)
    }

    #[napi]
    pub fn experimental(&self, api: String) {
        self.inner.run.experimental(&api);
    }

    /// The first use of a deprecated API in the run (`files.create`, ...).
    #[napi]
    pub fn deprecated(&self, api: String) {
        self.inner.run.deprecated(&api);
    }

    #[napi]
    pub fn log(&self, position: Option<u32>, line: String, stdout: Option<bool>) {
        self.inner
            .run
            .log(position.map(u64::from), line, stdout.unwrap_or(false));
    }

    #[napi]
    pub fn progress(&self, position: u32, processed: u32, total: u32) {
        self.inner
            .run
            .progress(position.into(), processed as usize, total as usize);
    }

    #[napi]
    pub fn canceled(&self) -> bool {
        self.inner.run.canceled()
    }

    /// Whether a step about to start must not, because the run was canceled.
    #[napi]
    pub fn refuses_steps(&self) -> bool {
        self.inner.run.refuses_steps()
    }

    #[napi]
    pub fn cancel(&self) {
        self.inner.run.cancel();
    }

    /// The test plan's `until` step has started.
    #[napi]
    pub fn stop(&self) {
        self.inner.run.stop();
    }

    /// A fingerprint of `text`, keyed by the run store's local key.
    #[napi]
    pub fn fingerprint(&self, text: String) -> Result<String> {
        self.inner
            .run
            .fingerprint(&text)
            .map_err(Error::from_reason)
    }

    /// Evaluate a workflow.yaml `${{ }}` expression.
    #[napi]
    pub fn evaluate(&self, kind: String, expression: String, scope: String) -> Result<Value> {
        let json = self
            .inner
            .run
            .evaluate(&kind, &expression, &scope)
            .map_err(Error::from_reason)?;
        serde_json::from_str(&json).map_err(to_napi)
    }

    /// Run a host task. Resolves to its outcome; rejects with an error whose
    /// message is the payload JSON (`{ name, message }`).
    #[napi]
    pub async fn run_task(&self, request: String) -> Result<Value> {
        let inner = Arc::clone(&self.inner);
        let json = off_thread(move || inner.run.run_task(&request))
            .await?
            .map_err(Error::from_reason)?;
        serde_json::from_str(&json).map_err(to_napi)
    }

    /// Answer an `ask()` call of the step at `position`. Resolves to
    /// `{ ok: true, value }` or `{ ok: false, error }` as JSON.
    #[napi]
    pub async fn assess(&self, position: u32, request: String) -> Result<String> {
        let inner = Arc::clone(&self.inner);
        off_thread(move || inner.run.assess(position.into(), &request)).await
    }

    /// The files a `forEachFile` selector picks: `{ language, files: [[path, text]] }`.
    #[napi]
    pub async fn select_files(&self, selector: String) -> Result<Value> {
        let inner = Arc::clone(&self.inner);
        let selector: Value = serde_json::from_str(&selector).map_err(to_napi)?;
        let (language, files) = off_thread(move || inner.run.select_files(selector))
            .await?
            .map_err(Error::from_reason)?;
        Ok(json!({ "language": language, "files": files }))
    }

    /// The semantic analysis of the step at `position`, for its code's
    /// `codemod/semantic` calls (`runtime/semantic.mts`). Synchronous, as
    /// lookups are.
    #[napi]
    pub fn semantic(&self, options: SemanticOptions) -> Result<SemanticSession> {
        let session = self
            .inner
            .run
            .semantic(codemod_workflow::SemanticRequest {
                position: options.position.into(),
                label: options.label,
                files: options.files,
                language: options.language,
                callback_id: options.callback_id,
                callback: options.callback,
                types: options.types.unwrap_or(false),
                scope: options.scope,
            })
            .map_err(Error::from_reason)?;
        Ok(SemanticSession { inner: session })
    }

    /// Commit what a step's callbacks did to its files. Resolves to `{ changes, failures }`.
    #[napi]
    pub async fn commit_files(
        &self,
        position: u32,
        label: String,
        files: String,
        created: String,
    ) -> Result<Value> {
        let inner = Arc::clone(&self.inner);
        let files: Value = serde_json::from_str(&files).map_err(to_napi)?;
        let created = serde_json::from_str(&created).map_err(to_napi)?;
        off_thread(move || {
            inner
                .run
                .commit_files(position.into(), label, files, created)
        })
        .await?
        .map_err(Error::from_reason)
    }

    /// Commit what an `astGrep` step run with `stage` planned, with the
    /// files its reducer created. Resolves to its `changes`.
    #[napi]
    pub async fn commit_staged(
        &self,
        position: u32,
        label: String,
        created: String,
    ) -> Result<Value> {
        let inner = Arc::clone(&self.inner);
        let created = serde_json::from_str(&created).map_err(to_napi)?;
        off_thread(move || inner.run.commit_staged(position.into(), label, created))
            .await?
            .map_err(Error::from_reason)
    }

    /// Drop what an `astGrep` step run with `stage` planned.
    #[napi]
    pub fn discard_staged(&self, position: u32) {
        self.inner.run.discard_staged(position.into());
    }

    #[napi]
    pub fn target_files(&self) -> NativeFiles {
        NativeFiles(self.inner.run.target_files())
    }

    /// Events since the last call, as the engine reports them.
    #[napi]
    pub fn take_events(&self) -> Result<Value> {
        serde_json::to_value(self.inner.events.take()).map_err(to_napi)
    }

    /// Record how the run ended, given how its body ended:
    /// `{ status: "succeeded", detail: output }`, `{ status: "failed", detail: error }`,
    /// `{ status: "canceled" }`, or `null` when the body cannot end any more
    /// (the steps it waits for will never start). A step that was canceled or
    /// waits for an approval decides the ending whatever the body did.
    /// Returns the report.
    #[napi]
    pub fn finish(&self, body: String) -> Result<Value> {
        let body: Option<Ending> = serde_json::from_str(&body).map_err(to_napi)?;
        let mut report = self.inner.run.finish(body).map_err(to_napi)?.to_json();
        let stats = &self.inner.summary.stats;
        let count = |counter: &std::sync::atomic::AtomicUsize| {
            counter.load(std::sync::atomic::Ordering::Relaxed)
        };
        report["stats"] = json!({
            "filesModified": count(&stats.files_modified),
            "filesUnmodified": count(&stats.files_unmodified),
            "filesWithErrors": count(&stats.files_with_errors),
        });
        Ok(report)
    }
}

#[napi]
pub struct NativeFiles(codemod_sandbox::sandbox::engine::target_files::TargetFiles);

#[napi]
impl NativeFiles {
    #[napi]
    pub fn read(&self, path: String) -> Result<String> {
        self.0.read(&path).map_err(Error::from_reason)
    }

    #[napi]
    pub fn exists(&self, path: String) -> Result<bool> {
        self.0.exists(&path).map_err(Error::from_reason)
    }

    #[napi]
    pub fn list(&self, glob: String, include_ignored: Option<bool>) -> Result<Vec<String>> {
        self.0
            .list_with(&glob, include_ignored.unwrap_or(false))
            .map_err(Error::from_reason)
    }

    #[napi]
    pub fn create(&self, path: String, text: String) -> Result<()> {
        self.0.create(&path, text).map_err(Error::from_reason)
    }

    #[napi]
    pub fn created(&self) -> Vec<Vec<String>> {
        self.0
            .created()
            .into_iter()
            .map(|(path, text)| vec![path, text])
            .collect()
    }
}

/// `approve` for every question, or `approved` for some, by id.
struct Approvals {
    all: NonInteractive,
    ids: Vec<String>,
}

impl codemod_workflow::interaction::Interaction for Approvals {
    fn is_interactive(&self) -> bool {
        false
    }

    fn approve(
        &self,
        approval: &codemod_workflow::interaction::Approval,
    ) -> codemod_workflow::interaction::Decision {
        self.all.approve(approval)
    }

    fn ask(
        &self,
        ask: &codemod_workflow::interaction::Ask,
        approval: &codemod_workflow::interaction::Approval,
    ) -> codemod_workflow::interaction::Decision {
        if approval.given_by_approve_all()
            && self
                .ids
                .iter()
                .any(|given| *given == ask.id || Some(given.as_str()) == approval.scope())
        {
            return codemod_workflow::interaction::Decision::Approved;
        }
        self.all.approve(approval)
    }
}

/// Run blocking engine work on its own thread: tasks start their own async
/// runtimes, which they cannot do on one of Node's.
async fn off_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    receiver
        .await
        .map_err(|_| Error::from_reason("the workflow engine stopped unexpectedly"))
}

/// The capabilities `codemod.yaml` in the workflow's directory declares.
fn manifest_capabilities(workflow_dir: &Path) -> HashSet<LlrtSupportedModules> {
    #[derive(Deserialize)]
    struct Manifest {
        #[serde(default)]
        capabilities: Vec<String>,
    }
    let Ok(text) = std::fs::read_to_string(workflow_dir.join("codemod.yaml")) else {
        return HashSet::new();
    };
    let Ok(manifest) = serde_yaml::from_str::<Manifest>(&text) else {
        return HashSet::new();
    };
    manifest
        .capabilities
        .iter()
        .filter_map(|name| name.parse().ok())
        .collect()
}

fn to_napi(error: impl std::fmt::Display) -> Error {
    Error::from_reason(error.to_string())
}

/// The decision model `ask` of `codemod/ai` asks: chosen as the CLI chooses
/// it, with `options` over the environment. Every run gets one, for a nested
/// codemod may ask though the workflow does not; settings that cannot be
/// read fail the run only when `options` are given or the workflow may ask.
/// Nobody is asked: a call without a key fails, naming what to set.
fn decision_model(
    workflow: &Path,
    options: Option<DecisionModelOptions>,
) -> Result<Option<Arc<dyn codemod_workflow::assess::DecisionModel>>> {
    let strict = options.is_some() || (workflow.is_file() && codemod_workflow::uses_ask(workflow));
    match http_decision_models(workflow, options) {
        Ok(models) => Ok(Some(Arc::new(models))),
        Err(error) if strict => Err(Error::from_reason(error)),
        Err(_) => Ok(None),
    }
}

fn http_decision_models(
    workflow: &Path,
    options: Option<DecisionModelOptions>,
) -> std::result::Result<codemod_workflow::assess::HttpDecisionModels, String> {
    use codemod_workflow::assess::config::{self, Layers};
    use codemod_workflow::assess::{HttpDecisionModels, ModelPreference};

    let mut env: std::collections::HashMap<String, String> =
        codemod_workflow::redact::environment().collect();
    let mut layers = Layers::for_workflow(workflow)?;
    if let Some(options) = options {
        if options.provider.is_some() || options.model.is_some() {
            // Over the workflow's choice, as a call's would be.
            layers.workflow = ModelPreference {
                provider: options.provider.clone(),
                model: options.model,
            };
        }
        if let Some(provider) = options.provider {
            env.insert("DECISION_PROVIDER".into(), provider);
        }
        // `apiKey` and `baseUrl` are for the provider named here, else the
        // one the run's calls resolve to: a call (or a nested codemod) that
        // picks another provider needs that provider's own key, and never
        // gets this one.
        if options.api_key.is_some() || options.base_url.is_some() {
            let provider = config::resolve(&ModelPreference::default(), &layers, &env)?.provider;
            if let Some(key) = options.api_key {
                env.insert(provider.key_var().into(), key);
            }
            if let Some(url) = options.base_url {
                env.insert(provider.base_url_var().into(), url);
            }
        }
    }
    HttpDecisionModels::new(layers, env)
}
