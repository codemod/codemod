use async_trait::async_trait;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedCodemodRun {
    pub codemod_name: String,
    pub package_version: String,
    pub execution_id: String,
    pub dependency_path: Vec<String>,
    /// See [`crate::registry::ResolvedPackage::cache_hit`].
    pub cache_hit: Option<bool>,
    pub dry_run: bool,
}

/// What telemetry reports about a run that did not succeed. Every field is
/// from a fixed vocabulary or a number, never an error's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureReport {
    /// `errorMessage`: a summary in fixed words.
    pub message: String,
    /// `outcome`: `failed`, or how the run ended without failing (`paused`,
    /// `canceled`, `rejected`, `awaiting_approval`).
    pub outcome: &'static str,
    /// `failureKind`, for a run that failed.
    pub failure_kind: Option<&'static str>,
    /// The exit code a workflow gave `fail()`.
    pub exit_code: Option<i32>,
    pub failed_step_kind: Option<String>,
    pub failed_step_position: Option<u64>,
}

impl FailureReport {
    pub fn failed(kind: &'static str, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            outcome: "failed",
            failure_kind: Some(kind),
            exit_code: None,
            failed_step_kind: None,
            failed_step_position: None,
        }
    }

    /// A run that ended without succeeding or failing.
    pub fn ended(outcome: &'static str, message: impl Into<String>) -> Self {
        Self {
            outcome,
            failure_kind: None,
            ..Self::failed("", message)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NestedCodemodRunOutcome {
    Succeeded,
    Failed(FailureReport),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NestedCodemodRunEvent {
    Started(NestedCodemodRun),
    Completed {
        run: NestedCodemodRun,
        outcome: NestedCodemodRunOutcome,
        duration_ms: u128,
    },
}

#[async_trait]
pub trait NestedCodemodRunObserver: Send + Sync {
    async fn record(&self, event: NestedCodemodRunEvent);
}
