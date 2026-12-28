use crate::commands::TelemetrySenderExt;
use crate::{TelemetrySenderMutex, CLI_VERSION};
use butterflow_core::nested_codemod_run::{
    NestedCodemodRun, NestedCodemodRunEvent, NestedCodemodRunObserver, NestedCodemodRunOutcome,
};
use codemod_telemetry::send_event::BaseEvent;
use std::collections::HashMap;
use std::sync::Arc;

pub(super) struct CodemodRunTelemetry {
    codemod_name: String,
    package_version: String,
    execution_id: String,
    workflow_name: Option<String>,
    dry_run: Option<bool>,
    nested: Option<NestedRunProperties>,
}

#[derive(Clone, Copy)]
pub(super) struct CodemodRunStats {
    pub(super) files_modified: usize,
    pub(super) files_unmodified: usize,
    pub(super) files_with_errors: usize,
}

pub(super) enum CodemodRunOutcome {
    Succeeded {
        stats: Option<CodemodRunStats>,
    },
    /// Fixed-vocabulary failure summary (see [`failure_report`]): step
    /// identity and a sanitized reason, never raw error text.
    Failed {
        error_message: String,
        failed_step_kind: Option<String>,
        failed_step_position: Option<u64>,
    },
}

/// What telemetry says about a run that did not succeed: step identity and
/// a sanitized reason. Errors quote command output, HTTP responses, paths
/// and parameters, so their text is never sent.
pub(super) fn failure_report(
    result: &anyhow::Result<crate::workflow_exec::ExecOutcome>,
) -> codemod_workflow::FailureReport {
    let Ok(outcome) = result else {
        return codemod_workflow::FailureReport::plain("the run could not start");
    };
    codemod_workflow::failure_from_ending(&outcome.report.ending, &outcome.report.steps)
}

/// What telemetry calls a package: its registry name, or `local package`
/// for one run from a directory, whose path may name the person's
/// directories (and Scarf puts properties in a URL's query string).
pub(super) fn telemetry_package_name(name: &str) -> String {
    let path = std::path::Path::new(name);
    let local = butterflow_core::registry::is_local_source(name)
        || matches!(name, "." | "..")
        || name.starts_with('~')
        || name.contains('\\')
        || path.is_absolute()
        // `C:...` on Windows.
        || name.as_bytes().get(1) == Some(&b':');
    if local {
        crate::run_notices::LOCAL_PACKAGE.to_string()
    } else {
        name.to_string()
    }
}

struct NestedRunProperties {
    root_execution_id: String,
    root_codemod_name: String,
    dependency_path: Vec<String>,
}

impl CodemodRunTelemetry {
    pub(super) fn new(
        codemod_name: String,
        package_version: String,
        execution_id: String,
        workflow_name: Option<String>,
        dry_run: bool,
    ) -> Self {
        Self {
            codemod_name,
            package_version,
            execution_id,
            workflow_name,
            dry_run: Some(dry_run),
            nested: None,
        }
    }

    fn for_nested(
        run: &NestedCodemodRun,
        root_execution_id: String,
        root_codemod_name: String,
        dry_run: Option<bool>,
    ) -> Self {
        Self {
            codemod_name: run.codemod_name.clone(),
            package_version: run.package_version.clone(),
            execution_id: run.execution_id.clone(),
            workflow_name: None,
            dry_run,
            nested: Some(NestedRunProperties {
                root_execution_id,
                root_codemod_name,
                dependency_path: run.dependency_path.clone(),
            }),
        }
    }

    pub(super) fn nested_observer(
        &self,
        telemetry: TelemetrySenderMutex,
    ) -> Arc<dyn NestedCodemodRunObserver> {
        nested_codemod_run_observer(
            telemetry,
            self.execution_id.clone(),
            self.codemod_name.clone(),
            self.dry_run,
        )
    }

    fn common_properties(&self) -> HashMap<String, String> {
        let mut properties = HashMap::from([
            (
                "codemodName".to_string(),
                telemetry_package_name(&self.codemod_name),
            ),
            ("packageVersion".to_string(), self.package_version.clone()),
            ("executionId".to_string(), self.execution_id.clone()),
            ("cliVersion".to_string(), CLI_VERSION.to_string()),
            ("os".to_string(), std::env::consts::OS.to_string()),
            ("arch".to_string(), std::env::consts::ARCH.to_string()),
            ("isNested".to_string(), self.nested.is_some().to_string()),
        ]);
        if let Some(dry_run) = self.dry_run {
            properties.insert("dryRun".to_string(), dry_run.to_string());
        }
        if let Some(workflow_name) = &self.workflow_name {
            properties.insert("workflowName".to_string(), workflow_name.clone());
        }
        if let Some(nested) = &self.nested {
            properties.insert(
                "rootExecutionId".to_string(),
                nested.root_execution_id.clone(),
            );
            properties.insert(
                "rootCodemodName".to_string(),
                telemetry_package_name(&nested.root_codemod_name),
            );
            properties.insert(
                "dependencyDepth".to_string(),
                nested.dependency_path.len().to_string(),
            );
            properties.insert(
                "dependencyPath".to_string(),
                nested
                    .dependency_path
                    .iter()
                    .map(|name| telemetry_package_name(name))
                    .collect::<Vec<_>>()
                    .join(" > "),
            );
            let parent_codemod_name = nested
                .dependency_path
                .iter()
                .rev()
                .nth(1)
                .unwrap_or(&nested.root_codemod_name);
            properties.insert(
                "parentCodemodName".to_string(),
                telemetry_package_name(parent_codemod_name),
            );
        }
        properties
    }

    fn started_event(&self) -> BaseEvent {
        BaseEvent {
            kind: "codemodRunStarted".to_string(),
            properties: self.common_properties(),
        }
    }

    fn completed_event(&self, outcome: CodemodRunOutcome, duration_ms: u128) -> BaseEvent {
        let mut properties = self.common_properties();
        properties.insert("durationMs".to_string(), duration_ms.to_string());
        match outcome {
            CodemodRunOutcome::Succeeded { stats } => {
                properties.insert("outcome".to_string(), "succeeded".to_string());
                if let Some(stats) = stats {
                    properties.insert(
                        "filesModified".to_string(),
                        stats.files_modified.to_string(),
                    );
                    properties.insert(
                        "filesUnmodified".to_string(),
                        stats.files_unmodified.to_string(),
                    );
                    properties.insert(
                        "filesWithErrors".to_string(),
                        stats.files_with_errors.to_string(),
                    );
                }
            }
            CodemodRunOutcome::Failed {
                error_message,
                failed_step_kind,
                failed_step_position,
            } => {
                properties.insert("outcome".to_string(), "failed".to_string());
                properties.insert("errorMessage".to_string(), error_message);
                if let Some(kind) = failed_step_kind {
                    properties.insert("failedStepKind".to_string(), kind);
                }
                if let Some(position) = failed_step_position {
                    properties.insert("failedStepPosition".to_string(), position.to_string());
                }
            }
        }
        BaseEvent {
            kind: "codemodRunCompleted".to_string(),
            properties,
        }
    }

    /// One event per package the run ran in 2.1 compatibility mode
    /// (`codemodCompatMode`) and per deprecated API it used
    /// (`codemodDeprecatedApi`), with the run's package and version, so we
    /// can see which published codemods still need an upgrade.
    pub(super) fn notice_events(&self, notices: &crate::run_notices::Notices) -> Vec<BaseEvent> {
        let mut events = Vec::new();
        for package in &notices.compat {
            let mut properties = self.common_properties();
            properties.insert("compatPackage".to_string(), telemetry_package_name(package));
            events.push(BaseEvent {
                kind: "codemodCompatMode".to_string(),
                properties,
            });
        }
        for api in &notices.deprecated {
            let mut properties = self.common_properties();
            properties.insert("api".to_string(), api.clone());
            events.push(BaseEvent {
                kind: "codemodDeprecatedApi".to_string(),
                properties,
            });
        }
        events
    }

    fn legacy_executed_event(
        &self,
        stats: Option<CodemodRunStats>,
        duration_ms: u128,
    ) -> BaseEvent {
        let mut properties = self.common_properties();
        if let Some(stats) = stats {
            properties.insert("fileCount".to_string(), stats.files_modified.to_string());
        }
        properties.insert("durationMs".to_string(), duration_ms.to_string());
        BaseEvent {
            kind: "codemodExecuted".to_string(),
            properties,
        }
    }
}

pub(super) async fn send_event(telemetry: &TelemetrySenderMutex, event: BaseEvent) {
    telemetry.send_event_logged(event, None).await;
}

/// The run's compatibility-mode and deprecated-API events (see
/// [`CodemodRunTelemetry::notice_events`]), for the notices recorded since
/// the last call. With analytics off the sender drops them.
pub(super) async fn send_notice_events(
    telemetry: &TelemetrySenderMutex,
    run_telemetry: &CodemodRunTelemetry,
) {
    let notices = crate::run_notices::take();
    for event in run_telemetry.notice_events(&notices) {
        send_event(telemetry, event).await;
    }
}

pub(super) async fn send_started_event(
    telemetry: &TelemetrySenderMutex,
    run_telemetry: &CodemodRunTelemetry,
) {
    send_event(telemetry, run_telemetry.started_event()).await;
}

pub(super) async fn send_completed_event(
    telemetry: &TelemetrySenderMutex,
    run_telemetry: &CodemodRunTelemetry,
    outcome: CodemodRunOutcome,
    duration_ms: u128,
) {
    send_event(
        telemetry,
        run_telemetry.completed_event(outcome, duration_ms),
    )
    .await;
}

pub(super) async fn send_success_events(
    telemetry: &TelemetrySenderMutex,
    run_telemetry: &CodemodRunTelemetry,
    stats: Option<CodemodRunStats>,
    duration_ms: u128,
) {
    tokio::join!(
        send_event(
            telemetry,
            run_telemetry.legacy_executed_event(stats, duration_ms),
        ),
        send_completed_event(
            telemetry,
            run_telemetry,
            CodemodRunOutcome::Succeeded { stats },
            duration_ms,
        ),
    );
}

pub(crate) fn nested_codemod_run_observer(
    telemetry: TelemetrySenderMutex,
    root_execution_id: String,
    root_codemod_name: String,
    dry_run: impl Into<Option<bool>>,
) -> Arc<dyn NestedCodemodRunObserver> {
    Arc::new(NestedCodemodTelemetryObserver {
        telemetry,
        root_execution_id,
        root_codemod_name,
        dry_run: dry_run.into(),
    })
}

struct NestedCodemodTelemetryObserver {
    telemetry: TelemetrySenderMutex,
    root_execution_id: String,
    root_codemod_name: String,
    dry_run: Option<bool>,
}

impl NestedCodemodTelemetryObserver {
    fn run_telemetry(&self, run: &NestedCodemodRun) -> CodemodRunTelemetry {
        CodemodRunTelemetry::for_nested(
            run,
            self.root_execution_id.clone(),
            self.root_codemod_name.clone(),
            self.dry_run,
        )
    }
}

#[async_trait::async_trait]
impl NestedCodemodRunObserver for NestedCodemodTelemetryObserver {
    async fn record(&self, event: NestedCodemodRunEvent) {
        match event {
            NestedCodemodRunEvent::Started(run) => {
                send_started_event(&self.telemetry, &self.run_telemetry(&run)).await;
            }
            NestedCodemodRunEvent::Completed {
                run,
                outcome,
                duration_ms,
            } => {
                let run_telemetry = self.run_telemetry(&run);
                match outcome {
                    NestedCodemodRunOutcome::Succeeded => {
                        send_success_events(&self.telemetry, &run_telemetry, None, duration_ms)
                            .await;
                    }
                    NestedCodemodRunOutcome::Failed {
                        error_message,
                        failed_step_kind,
                        failed_step_position,
                    } => {
                        send_completed_event(
                            &self.telemetry,
                            &run_telemetry,
                            CodemodRunOutcome::Failed {
                                error_message,
                                failed_step_kind,
                                failed_step_position,
                            },
                            duration_ms,
                        )
                        .await;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codemod_telemetry::send_event::{PartialTelemetrySenderOptions, TelemetrySender};
    use std::sync::{Arc, Mutex};

    /// The notices are process-wide: tests that record and take them run
    /// one at a time.
    static NOTICES_TEST_LOCK: Mutex<()> = Mutex::new(());

    struct RecordingTelemetrySender {
        events: Arc<Mutex<Vec<String>>>,
    }

    #[async_trait::async_trait]
    impl TelemetrySender for RecordingTelemetrySender {
        async fn send_event(
            &self,
            event: BaseEvent,
            _options_override: Option<PartialTelemetrySenderOptions>,
        ) {
            self.events.lock().expect("events lock").push(event.kind);
        }

        async fn initialize_panic_telemetry(&self) {}
    }

    fn failed_outcome(
        ending: codemod_workflow::Ending,
        steps: Vec<butterflow_state::run_store::StepRecord>,
    ) -> crate::workflow_exec::ExecOutcome {
        use butterflow_state::run_store::{RunRecord, RunStatus};
        crate::workflow_exec::ExecOutcome {
            report: codemod_workflow::RunReport {
                run: RunRecord {
                    id: "run".into(),
                    name: None,
                    workflow_path: "workflow.ts".into(),
                    target: ".".into(),
                    params: serde_json::json!({}),
                    status: RunStatus::Failed,
                    started_at: chrono::Utc::now(),
                    ended_at: None,
                    awaiting: None,
                    question: None,
                    error: None,
                    output: None,
                    exit_code: None,
                    settings: Default::default(),
                    codemod_version: None,
                    redactions: None,
                },
                ending,
                steps,
                redactor: Default::default(),
            },
            summary: Default::default(),
            duration: std::time::Duration::ZERO,
            dry_run: false,
            format: butterflow_core::structured_log::OutputFormat::Text,
        }
    }

    /// A run that used compatibility mode or a deprecated API says which,
    /// with its package and version; a local package's path is not sent.
    #[test]
    fn compat_mode_and_deprecated_apis_are_sent_with_the_package() {
        let _guard = NOTICES_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        crate::run_notices::take();
        let events = [
            codemod_workflow::events::Event::Compat {
                package: "@nodejs/slow-buffer".into(),
                pinned: false,
                published: true,
            },
            codemod_workflow::events::Event::Compat {
                package: "/Users/me/private/pkg".into(),
                pinned: false,
                published: false,
            },
            codemod_workflow::events::Event::Deprecated {
                api: "SgNode#definition".into(),
                instead: "symbols(lang).definition".into(),
            },
        ];
        for event in &events {
            crate::run_notices::record(event);
        }
        let run = CodemodRunTelemetry::new(
            "@nodejs/slow-buffer".into(),
            "1.2.0".into(),
            "exec".into(),
            None,
            false,
        );

        let sent = run.notice_events(&crate::run_notices::take());

        let summary: Vec<(String, String, String, String)> = sent
            .iter()
            .map(|event| {
                let detail = event
                    .properties
                    .get("compatPackage")
                    .or_else(|| event.properties.get("api"))
                    .cloned()
                    .unwrap_or_default();
                (
                    event.kind.clone(),
                    event.properties["codemodName"].clone(),
                    event.properties["packageVersion"].clone(),
                    detail,
                )
            })
            .collect();
        let row = |kind: &str, detail: &str| {
            (
                kind.to_string(),
                "@nodejs/slow-buffer".to_string(),
                "1.2.0".to_string(),
                detail.to_string(),
            )
        };
        assert_eq!(
            summary,
            [
                row("codemodCompatMode", "@nodejs/slow-buffer"),
                row("codemodCompatMode", "local package"),
                row("codemodDeprecatedApi", "SgNode#definition"),
            ]
        );
        // Taken once.
        assert_eq!(crate::run_notices::take(), Default::default());
    }

    /// A local package's codemod.yaml name (`acme-internal-billing-migration`)
    /// is as private as its path: only a package from the registry is named.
    #[test]
    fn local_package_name_not_sent_in_compat_event() {
        let event = codemod_workflow::events::Event::Compat {
            package: "acme-internal-billing-migration".into(),
            pinned: false,
            published: false,
        };
        let _guard = NOTICES_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        crate::run_notices::take();
        crate::run_notices::record(&event);
        let run = CodemodRunTelemetry::new(
            "local package".into(),
            "local".into(),
            "exec".into(),
            None,
            false,
        );

        let sent = run.notice_events(&crate::run_notices::take());

        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].kind, "codemodCompatMode");
        assert_eq!(sent[0].properties["compatPackage"], "local package");
        assert!(!format!("{sent:?}").contains("acme-internal"));
    }

    #[test]
    fn a_failure_is_sent_as_its_kind_never_its_text() {
        use butterflow_state::run_store::{StepRecord, StepStatus};
        let sentinel = "SENTINEL-telemetry-0007";
        let step = StepRecord {
            position: 0,
            label: format!("deploy {sentinel}"),
            key: serde_json::json!([null, { "kind": "shell", "command": sentinel }]).to_string(),
            status: StepStatus::Failed,
            result: None,
            error: Some(format!("the command exited with code 1:\n{sentinel}")),
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts: None,
            files: None,
            duration_ms: None,
            redactions: None,
        };
        let outcome = failed_outcome(
            codemod_workflow::Ending::Failed(format!("step failed: {sentinel}")),
            vec![step],
        );
        let report = failure_report(&Ok(outcome));
        assert_eq!(report.message, "failed: shell step (pos 0): exit code 1");
        assert_eq!(report.failed_step_kind.as_deref(), Some("shell"));
        assert_eq!(report.failed_step_position, Some(0));
        assert!(!report.message.contains(sentinel));
        assert_eq!(
            failure_report(&Err(anyhow::anyhow!("cannot read {sentinel}"))).message,
            "the run could not start"
        );
    }

    #[test]
    fn a_failure_without_a_failed_step_keeps_the_ending_reason() {
        let outcome = failed_outcome(
            codemod_workflow::Ending::Failed("the workflow failed".into()),
            vec![],
        );
        assert_eq!(
            failure_report(&Ok(outcome)).message,
            "failed: the workflow failed"
        );
    }

    #[test]
    fn a_failure_without_a_parseable_kind_still_names_the_step() {
        use butterflow_state::run_store::{StepRecord, StepStatus};
        let step = StepRecord {
            position: 3,
            label: "build".into(),
            key: "not-json".into(),
            status: StepStatus::Failed,
            result: None,
            error: Some("TypeError: x is not a function".into()),
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts: None,
            files: None,
            duration_ms: None,
            redactions: None,
        };
        let outcome = failed_outcome(codemod_workflow::Ending::Failed("boom".into()), vec![step]);
        let report = failure_report(&Ok(outcome));
        assert_eq!(report.message, "failed: unknown step (pos 3): TypeError");
        assert_eq!(report.failed_step_kind.as_deref(), Some("unknown"));
    }

    #[test]
    fn failed_with_output_reports_the_exit_code() {
        let outcome = failed_outcome(
            codemod_workflow::Ending::FailedWithOutput {
                error: "nope".into(),
                output: serde_json::json!(null),
                exit_code: 7,
            },
            vec![],
        );
        assert_eq!(
            failure_report(&Ok(outcome)).message,
            "failed by the workflow (exit code 7)"
        );
    }

    /// Runs of a local directory never send its path: Scarf puts event
    /// properties in a URL's query string.
    #[test]
    fn a_local_package_is_named_without_its_path() {
        for local in [
            "./my-codemod",
            "../codemods/x",
            "/Users/someone/private/codemod",
            "~/codemod",
            ".",
            "C:\\Users\\someone\\codemod",
        ] {
            assert_eq!(telemetry_package_name(local), "local package", "{local}");
        }
        for registry in ["@codemod/react/19/migration-recipe", "my-codemod@1.2.3"] {
            assert_eq!(telemetry_package_name(registry), registry);
        }
        let telemetry = CodemodRunTelemetry::new(
            "/Users/someone/private/codemod".to_string(),
            "1.0.0".to_string(),
            "execution".to_string(),
            None,
            false,
        );
        let started = telemetry.started_event();
        assert_eq!(
            started.properties.get("codemodName").map(String::as_str),
            Some("local package")
        );
        assert!(started
            .properties
            .values()
            .all(|value| !value.contains("someone")));
    }

    #[test]
    fn run_events_share_stable_canonical_properties() {
        let telemetry = CodemodRunTelemetry::new(
            "@codemod/react/19/migration-recipe".to_string(),
            "1.2.3".to_string(),
            "execution-123".to_string(),
            Some("migration".to_string()),
            true,
        );

        let started = telemetry.started_event();
        let completed = telemetry.completed_event(
            CodemodRunOutcome::Succeeded {
                stats: Some(CodemodRunStats {
                    files_modified: 4,
                    files_unmodified: 2,
                    files_with_errors: 0,
                }),
            },
            1250,
        );

        for event in [&started, &completed] {
            assert_eq!(
                event.properties.get("codemodName").map(String::as_str),
                Some("@codemod/react/19/migration-recipe")
            );
            assert_eq!(
                event.properties.get("executionId").map(String::as_str),
                Some("execution-123")
            );
            assert_eq!(
                event.properties.get("packageVersion").map(String::as_str),
                Some("1.2.3")
            );
            assert_eq!(
                event.properties.get("workflowName").map(String::as_str),
                Some("migration")
            );
            assert_eq!(
                event.properties.get("dryRun").map(String::as_str),
                Some("true")
            );
            assert_eq!(
                event.properties.get("isNested").map(String::as_str),
                Some("false")
            );
        }
        assert_eq!(started.kind, "codemodRunStarted");
        assert_eq!(completed.kind, "codemodRunCompleted");
        assert_eq!(
            completed.properties.get("outcome").map(String::as_str),
            Some("succeeded")
        );
        assert_eq!(
            completed.properties.get("durationMs").map(String::as_str),
            Some("1250")
        );
        assert_eq!(
            completed
                .properties
                .get("filesModified")
                .map(String::as_str),
            Some("4")
        );

        let failed = telemetry.completed_event(
            CodemodRunOutcome::Failed {
                error_message: "failed: shell step (pos 0): exit code 1".to_string(),
                failed_step_kind: Some("shell".to_string()),
                failed_step_position: Some(0),
            },
            500,
        );
        assert_eq!(
            failed.properties.get("outcome").map(String::as_str),
            Some("failed")
        );
        assert_eq!(
            failed.properties.get("errorMessage").map(String::as_str),
            Some("failed: shell step (pos 0): exit code 1")
        );
        assert_eq!(
            failed.properties.get("failedStepKind").map(String::as_str),
            Some("shell")
        );
        assert!(!failed.properties.contains_key("failedStepLabel"));
        assert_eq!(
            failed
                .properties
                .get("failedStepPosition")
                .map(String::as_str),
            Some("0")
        );
    }

    #[tokio::test]
    async fn success_events_are_delivered_before_report_handling() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let sender: TelemetrySenderMutex = Arc::new(Box::new(RecordingTelemetrySender {
            events: Arc::clone(&events),
        }));
        let telemetry = CodemodRunTelemetry::new(
            "@codemod/react/19/migration-recipe".to_string(),
            "1.2.3".to_string(),
            "execution-123".to_string(),
            None,
            false,
        );

        send_success_events(
            &sender,
            &telemetry,
            Some(CodemodRunStats {
                files_modified: 1,
                files_unmodified: 0,
                files_with_errors: 0,
            }),
            10,
        )
        .await;
        events
            .lock()
            .expect("events lock")
            .push("reportHandlingStarted".to_string());

        let events = events.lock().expect("events lock");
        let report_position = events
            .iter()
            .position(|event| event == "reportHandlingStarted")
            .expect("report marker");
        for kind in ["codemodExecuted", "codemodRunCompleted"] {
            let position = events
                .iter()
                .position(|event| event == kind)
                .expect("telemetry event");
            assert!(position < report_position);
        }
    }

    struct RecordingEventSender {
        events: Arc<Mutex<Vec<BaseEvent>>>,
    }

    #[async_trait::async_trait]
    impl TelemetrySender for RecordingEventSender {
        async fn send_event(
            &self,
            event: BaseEvent,
            _options_override: Option<PartialTelemetrySenderOptions>,
        ) {
            self.events.lock().expect("events lock").push(event);
        }

        async fn initialize_panic_telemetry(&self) {}
    }

    fn nested_run() -> NestedCodemodRun {
        NestedCodemodRun {
            codemod_name: "@codemod/child-b".to_string(),
            package_version: "2.0.0".to_string(),
            execution_id: "child-execution".to_string(),
            dependency_path: vec![
                "@codemod/child-a".to_string(),
                "@codemod/child-b".to_string(),
            ],
        }
    }

    #[test]
    fn direct_child_uses_root_codemod_as_parent() {
        let mut run = nested_run();
        run.dependency_path = vec!["@codemod/child-b".to_string()];
        let event = CodemodRunTelemetry::for_nested(
            &run,
            "root-execution".to_string(),
            "@codemod/root".to_string(),
            Some(false),
        )
        .started_event();

        assert_eq!(
            event
                .properties
                .get("parentCodemodName")
                .map(String::as_str),
            Some("@codemod/root")
        );
        assert_eq!(
            event.properties.get("dependencyDepth").map(String::as_str),
            Some("1")
        );
    }

    #[tokio::test]
    async fn nested_run_omits_dry_run_when_attach_context_is_unknown() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let sender: TelemetrySenderMutex = Arc::new(Box::new(RecordingEventSender {
            events: Arc::clone(&events),
        }));
        let observer = nested_codemod_run_observer(
            sender,
            "root-execution".to_string(),
            "@codemod/root".to_string(),
            None,
        );

        observer
            .record(NestedCodemodRunEvent::Started(nested_run()))
            .await;
        observer
            .record(NestedCodemodRunEvent::Completed {
                run: nested_run(),
                outcome: NestedCodemodRunOutcome::Succeeded,
                duration_ms: 10,
            })
            .await;

        let events = events.lock().expect("events lock");
        assert_eq!(events.len(), 3);
        assert!(events
            .iter()
            .all(|event| !event.properties.contains_key("dryRun")));
    }

    #[tokio::test]
    async fn nested_success_emits_correlated_run_events_without_invented_file_counts() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let sender: TelemetrySenderMutex = Arc::new(Box::new(RecordingEventSender {
            events: Arc::clone(&events),
        }));
        let observer = nested_codemod_run_observer(
            sender,
            "root-execution".to_string(),
            "@codemod/root".to_string(),
            true,
        );
        let run = nested_run();

        observer
            .record(NestedCodemodRunEvent::Started(run.clone()))
            .await;
        observer
            .record(NestedCodemodRunEvent::Completed {
                run,
                outcome: NestedCodemodRunOutcome::Succeeded,
                duration_ms: 250,
            })
            .await;

        let events = events.lock().expect("events lock");
        assert_eq!(events.len(), 3);
        for kind in [
            "codemodRunStarted",
            "codemodExecuted",
            "codemodRunCompleted",
        ] {
            let event = events
                .iter()
                .find(|event| event.kind == kind)
                .expect("nested telemetry event");
            assert_eq!(
                event.properties.get("codemodName").map(String::as_str),
                Some("@codemod/child-b")
            );
            assert_eq!(
                event.properties.get("executionId").map(String::as_str),
                Some("child-execution")
            );
            assert_eq!(
                event.properties.get("isNested").map(String::as_str),
                Some("true")
            );
            assert_eq!(
                event.properties.get("rootExecutionId").map(String::as_str),
                Some("root-execution")
            );
            assert_eq!(
                event.properties.get("rootCodemodName").map(String::as_str),
                Some("@codemod/root")
            );
            assert_eq!(
                event
                    .properties
                    .get("parentCodemodName")
                    .map(String::as_str),
                Some("@codemod/child-a")
            );
            assert_eq!(
                event.properties.get("dependencyDepth").map(String::as_str),
                Some("2")
            );
            assert_eq!(
                event.properties.get("dependencyPath").map(String::as_str),
                Some("@codemod/child-a > @codemod/child-b")
            );
            assert_eq!(
                event.properties.get("dryRun").map(String::as_str),
                Some("true")
            );
        }

        let executed = events
            .iter()
            .find(|event| event.kind == "codemodExecuted")
            .expect("legacy nested event");
        assert!(!executed.properties.contains_key("fileCount"));

        let completed = events
            .iter()
            .find(|event| event.kind == "codemodRunCompleted")
            .expect("nested completion event");
        assert_eq!(
            completed.properties.get("outcome").map(String::as_str),
            Some("succeeded")
        );
        assert!(!completed.properties.contains_key("filesModified"));
    }

    #[tokio::test]
    async fn nested_failure_emits_failed_completion_without_legacy_success_event() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let sender: TelemetrySenderMutex = Arc::new(Box::new(RecordingEventSender {
            events: Arc::clone(&events),
        }));
        let observer = nested_codemod_run_observer(
            sender,
            "root-execution".to_string(),
            "@codemod/root".to_string(),
            false,
        );
        let run = nested_run();

        observer
            .record(NestedCodemodRunEvent::Started(run.clone()))
            .await;
        observer
            .record(NestedCodemodRunEvent::Completed {
                run,
                outcome: NestedCodemodRunOutcome::Failed {
                    error_message: "failed: shell step (pos 1): exit code 1".to_string(),
                    failed_step_kind: Some("shell".to_string()),
                    failed_step_position: Some(1),
                },
                duration_ms: 50,
            })
            .await;

        let events = events.lock().expect("events lock");
        assert_eq!(events.len(), 2);
        assert!(events.iter().all(|event| event.kind != "codemodExecuted"));
        let completed = events
            .iter()
            .find(|event| event.kind == "codemodRunCompleted")
            .expect("nested completion event");
        assert_eq!(
            completed.properties.get("outcome").map(String::as_str),
            Some("failed")
        );
        assert_eq!(
            completed.properties.get("errorMessage").map(String::as_str),
            Some("failed: shell step (pos 1): exit code 1")
        );
        assert_eq!(
            completed
                .properties
                .get("failedStepKind")
                .map(String::as_str),
            Some("shell")
        );
        assert!(!completed.properties.contains_key("failedStepLabel"));
        assert_eq!(
            completed
                .properties
                .get("failedStepPosition")
                .map(String::as_str),
            Some("1")
        );
    }
}
