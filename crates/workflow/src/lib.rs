//! Code-first workflow engine.
//!
//! A workflow is a TypeScript module whose default export runs steps:
//! `step(task)` marks durable work, `forEachFile` runs a callback per file,
//! and the other tasks (`shell`, `astGrep`, `codemod`, ...) wrap the existing
//! executors. Each step's outcome is recorded in a [`RunStore`]; resuming a
//! run replays finished steps. `workflow.yaml` runs through [`compat`], which
//! translates it into the same TypeScript.

use std::collections::HashSet;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use butterflow_core::config::InstallSkillExecutor;
use butterflow_core::diff::FileDiff;
use butterflow_core::execution_stats::ExecutionStats;
use butterflow_core::nested_codemod_run::NestedCodemodRunObserver;
use butterflow_core::registry::RegistryClient;
use codemod_llrt_capabilities::types::LlrtSupportedModules;

pub mod assess;
pub mod build;
mod callback_file;
pub mod compat;
mod deps_host;
mod engine;
pub mod events;
mod expr;
pub mod failure_telemetry;
mod hosted;
mod imported;
pub mod interaction;
mod js;
pub mod params;
pub mod redact;
mod run;
mod tasks;
mod write_gate;

pub use build::{
    build, inspect, rewrite_for_node, uses_ask, BuildError, Built, Inspection, InstalledSkill,
    StaticStep, FLOW_MODULE,
};
pub use butterflow_core::package_workflows::{
    declared_workflows, locate_workflow, DeclaredWorkflow,
};
pub use butterflow_state::run_store::{
    FileCount, LocalStore, MemoryStore, Resumable, RunRecord, RunSettings, RunStatus, RunStore,
    StepRecord, StepStatus, UnreadableRun,
};
pub use callback_file::{run_callback_file, CallbackFileRequest, CallbackFileRun};
pub use engine::{
    cancel_run, is_typescript, load_workflow, send_event, Canceled, Engine, EngineError,
    LoadedWorkflow, ResumeOptions, RunReport, StartRequest, StopHandle, StopMode, CODEMOD_VERSION,
};
pub use failure_telemetry::{failure_from_ending, sanitize_reason, FailureReport};
pub use hosted::{HostedRun, HostedSemantic, OpenRequest, SelectedFiles, SemanticRequest};
pub use js::orchestrator_version;
pub use run::{Ending, RunError, TestPlan};

/// Whether `code` imports `types` from `codemod/semantic`, which turns the
/// TypeScript 7 checker on for a `forEachFile` step. Tools that run a
/// callback outside a step (`codemod/testing`) use it to match.
pub fn imports_semantic_types(code: &str) -> bool {
    tasks::isolate::imported_analyses(code).contains(&"types")
}
pub mod api_compat;

/// Services tasks call into, supplied by the host application.
#[derive(Default)]
pub struct Services {
    /// The workflow a run starts is the person's own (a local file or
    /// directory), not a package from a registry: see
    /// [`interaction::Ask::trusted`]. `false` unless the host says so.
    pub trusted: bool,
    /// Runtime capabilities granted to transforms up front.
    pub capabilities: HashSet<LlrtSupportedModules>,
    /// Resolves `codemod(...)` packages from the registry.
    pub registry: Option<RegistryClient>,
    /// Runs workflow.yaml's `install-skill` steps.
    pub install_skill: Option<Arc<dyn InstallSkillExecutor>>,
    /// Whether `branch`, `commit` and `pullRequest` steps touch git.
    pub managed_git: bool,
    /// Preferred coding agent for `agent(...)` steps (`--agent`).
    pub agent: Option<String>,
    /// Skip `shard(...)` steps, returning no shards (pro dry runs).
    pub skip_shard_steps: bool,
    /// Release metadata for `registry.npm(...)` / `registry.cargo(...)`: one
    /// shared, cached client for the run, or a fake in tests.
    pub package_registry: Option<Arc<dyn codemod_deps::Registry>>,
    /// Told when a `codemod(...)` step runs a registry package.
    pub nested_observer: Option<Arc<dyn NestedCodemodRunObserver>>,
    /// Diffs and counters collected while the run progresses.
    pub summary: Arc<Summary>,
    /// Answers `ask()` calls from `codemod/ai`; `None` fails them. The CLI
    /// sets it up when the workflow may call `ask` ([`uses_ask`]).
    pub decision: Option<Arc<dyn assess::DecisionModel>>,
    /// `--compat`: run every package in 2.1 compatibility mode (`Some(true)`)
    /// or none (`Some(false)`). `None`: each package as it declares
    /// ([`api_compat::package_wants_compat`]).
    pub compat: Option<bool>,
}

/// What a run changed, for reports.
#[derive(Default)]
pub struct Summary {
    // In-memory only. Keep the original paths and text until the report
    // can use every secret the run learned, including in later steps.
    diffs: Mutex<Vec<(FileDiff, Arc<redact::Redactor>)>>,
    /// Paths that hold what was in a file that may hold secrets: moved
    /// from `.env` (or from a path moved from one) in an earlier step. A
    /// diff of one is never shared, whichever step makes it.
    sensitive_paths: Mutex<std::collections::HashSet<String>>,
    pub stats: ExecutionStats,
}

impl Summary {
    /// Records that `to` now holds `from`'s text: when `from` may hold
    /// secrets (by name, or moved from such a file), so does `to`.
    pub(crate) fn note_move(&self, from: &str, to: &str) {
        let mut sensitive = self
            .sensitive_paths
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if butterflow_core::report::is_sensitive_share_path(from) || sensitive.contains(from) {
            sensitive.insert(to.to_string());
        }
    }

    /// Whether `path` holds text moved from a file that may hold secrets.
    pub(crate) fn holds_moved_secrets(&self, path: &str) -> bool {
        self.sensitive_paths
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(path)
    }

    pub fn diffs(&self) -> Vec<FileDiff> {
        self.diffs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .map(|(diff, redactor)| {
                let mut diff = diff.clone();
                for text in [&mut diff.diff_text, &mut diff.path]
                    .into_iter()
                    .chain(&mut diff.step_name)
                    .chain(&mut diff.parent_step_name)
                {
                    if let std::borrow::Cow::Owned(redacted) = redactor.report_text(text) {
                        *text = redacted;
                    }
                }
                diff
            })
            .collect()
    }

    /// Build the local/remote report's diff payload. The caller must redact
    /// the resulting report with the run's redactor before showing or
    /// sharing it. Path normalization and grouping use the real names.
    pub fn report_diffs(&self, target: &str) -> butterflow_core::report::ReportDiffs {
        let diffs = self.diffs.lock().unwrap_or_else(|e| e.into_inner());
        butterflow_core::report::convert_diffs(diffs.iter().map(|(diff, _)| diff), target)
    }

    pub(crate) fn add_diff(&self, diff: FileDiff, redactor: Arc<redact::Redactor>) {
        self.diffs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((diff, redactor));
    }

    pub(crate) fn add_modified(&self, count: usize) {
        self.stats
            .files_modified
            .fetch_add(count, Ordering::Relaxed);
    }

    pub(crate) fn add_unmodified(&self, count: usize) {
        self.stats
            .files_unmodified
            .fetch_add(count, Ordering::Relaxed);
    }

    pub(crate) fn add_errors(&self, count: usize) {
        self.stats
            .files_with_errors
            .fetch_add(count, Ordering::Relaxed);
    }
}
