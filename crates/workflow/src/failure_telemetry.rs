//! Privacy-safe failure summaries for CLI / nested-codemod telemetry.
//!
//! Errors quote command output, HTTP responses, paths and parameters, so
//! their raw text is never sent. This module always keeps step identity and
//! a fixed-vocabulary reason so failures are not opaque.

use butterflow_state::run_store::{StepRecord, StepStatus};
use regex::Regex;
use std::sync::OnceLock;

use crate::events::step_kind;
use crate::run::Ending;

const LABEL_LIMIT: usize = 40;

/// What telemetry reports about a run that did not succeed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureReport {
    /// Fixed-vocabulary message for `errorMessage`.
    pub message: String,
    pub failed_step_kind: Option<String>,
    pub failed_step_label: Option<String>,
    pub failed_step_position: Option<u64>,
}

impl FailureReport {
    pub fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            failed_step_kind: None,
            failed_step_label: None,
            failed_step_position: None,
        }
    }
}

/// Summarize how a run ended for telemetry, never sending raw error text.
pub fn failure_from_ending(ending: &Ending, steps: &[StepRecord]) -> FailureReport {
    match ending {
        Ending::Failed(ending_message) => failed_step_report(steps, ending_message.as_str()),
        Ending::FailedWithOutput { exit_code, .. } => {
            FailureReport::plain(format!("failed by the workflow (exit code {exit_code})"))
        }
        Ending::Canceled => FailureReport::plain("canceled"),
        Ending::Paused => FailureReport::plain("paused"),
        Ending::Rejected(_) => FailureReport::plain("rejected"),
        Ending::AwaitingApproval(_) => FailureReport::plain("waiting for approval"),
        Ending::Succeeded(_) | Ending::Stopped(_) => FailureReport::plain("failed"),
    }
}

fn failed_step_report(steps: &[StepRecord], ending_message: &str) -> FailureReport {
    let failed = steps.iter().find(|step| step.status == StepStatus::Failed);
    let Some(step) = failed else {
        return FailureReport::plain(format!("failed: {}", sanitize_reason(ending_message)));
    };
    let kind = step_kind(&step.key).unwrap_or_else(|| "unknown".to_string());
    let label = safe_step_label(&step.label, &kind);
    let reason = sanitize_reason(step.error.as_deref().unwrap_or(ending_message));
    let message = match &label {
        Some(label) => {
            format!(
                "failed: {kind} step '{label}' (pos {}): {reason}",
                step.position
            )
        }
        None => format!("failed: {kind} step (pos {}): {reason}", step.position),
    };
    FailureReport {
        message,
        failed_step_kind: Some(kind),
        failed_step_label: label,
        failed_step_position: Some(step.position),
    }
}

/// Classify an underlying failure into a fixed telemetry reason. Never
/// returns free-form error text (paths, command output, URLs, prompts).
pub fn sanitize_reason(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "unknown".to_string();
    }
    for known in [
        "the workflow failed",
        "the workflow runtime did not load",
        "a host task disappeared",
        "the workflow is waiting on a promise that no step will settle",
    ] {
        if trimmed == known {
            return known.to_string();
        }
    }
    if let Some(code) = extract_exit_code(trimmed) {
        return format!("exit code {code}");
    }
    if let Some(name) = error_class_name(trimmed) {
        return name.to_string();
    }
    "error".to_string()
}

/// Author-chosen labels only. Default labels embed commands, URLs and
/// prompts (`shell …`, `http …`, `agent: …`, …) and must not be sent.
fn safe_step_label(label: &str, kind: &str) -> Option<String> {
    let label = label.trim();
    if label.is_empty() || label == kind {
        return None;
    }
    for prefix in [
        "shell ",
        "http ",
        "agent:",
        "approval:",
        "codemod ",
        "forEachFile ",
        "astGrep ",
        "dependencyGraph ",
        "wait for ",
        "sleep ",
        "step #",
    ] {
        if label.starts_with(prefix) {
            return None;
        }
    }
    if label.contains("://")
        || label.contains('/')
        || label.contains('\\')
        || label.contains('@')
        || label.contains('~')
    {
        return None;
    }
    Some(truncate_chars(label, LABEL_LIMIT))
}

fn error_class_name(text: &str) -> Option<&str> {
    let first = text.lines().next()?.trim();
    let name = first.split_once(':').map(|(name, _)| name.trim())?;
    let mut chars = name.chars();
    let first = chars.next()?;
    if !first.is_ascii_uppercase() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(name)
}

fn extract_exit_code(text: &str) -> Option<i32> {
    static EXITED: OnceLock<Regex> = OnceLock::new();
    static EXIT_CODE: OnceLock<Regex> = OnceLock::new();
    let exited = EXITED
        .get_or_init(|| Regex::new(r"(?i)exited with code\s+(-?\d+)").expect("exit code regex"));
    let exit_code = EXIT_CODE
        .get_or_init(|| Regex::new(r"(?i)\bexit code\s+(-?\d+)").expect("exit code regex"));
    exited
        .captures(text)
        .or_else(|| exit_code.captures(text))
        .and_then(|caps| caps.get(1)?.as_str().parse().ok())
}

fn truncate_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn step(label: &str, kind: Option<&str>, error: Option<&str>) -> StepRecord {
        let key = match kind {
            Some(kind) => json!([null, { "kind": kind, "command": "secret" }]).to_string(),
            None => "not-json".to_string(),
        };
        StepRecord {
            position: 2,
            label: label.into(),
            key,
            status: StepStatus::Failed,
            result: None,
            error: error.map(str::to_string),
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts: None,
            files: None,
            duration_ms: None,
            redactions: None,
        }
    }

    #[test]
    fn a_failed_step_keeps_identity_and_drops_command_output() {
        let report = failure_from_ending(
            &Ending::Failed("step failed: SECRET".into()),
            &[step(
                "install",
                Some("shell"),
                Some("the command exited with code 1:\nSECRET-output"),
            )],
        );
        assert_eq!(
            report.message,
            "failed: shell step 'install' (pos 2): exit code 1"
        );
        assert_eq!(report.failed_step_kind.as_deref(), Some("shell"));
        assert_eq!(report.failed_step_label.as_deref(), Some("install"));
        assert_eq!(report.failed_step_position, Some(2));
        assert!(!report.message.contains("SECRET"));
    }

    #[test]
    fn default_shell_labels_are_not_sent() {
        let report = failure_from_ending(
            &Ending::Failed("boom".into()),
            &[step(
                "shell curl -H 'Authorization: token ghp_secret'",
                Some("shell"),
                Some("the command exited with code 1"),
            )],
        );
        assert_eq!(report.message, "failed: shell step (pos 2): exit code 1");
        assert!(report.failed_step_label.is_none());
        assert!(!report.message.contains("ghp_"));
    }

    #[test]
    fn missing_step_kind_still_names_the_step() {
        let report = failure_from_ending(
            &Ending::Failed("boom".into()),
            &[step("build", None, Some("TypeError: x is not a function"))],
        );
        assert_eq!(
            report.message,
            "failed: unknown step 'build' (pos 2): TypeError"
        );
        assert_eq!(report.failed_step_kind.as_deref(), Some("unknown"));
    }

    #[test]
    fn ending_without_a_failed_step_is_not_opaque() {
        let report = failure_from_ending(&Ending::Failed("the workflow failed".into()), &[]);
        assert_eq!(report.message, "failed: the workflow failed");
        assert!(report.failed_step_kind.is_none());
    }

    #[test]
    fn free_text_reasons_collapse_to_fixed_vocabulary() {
        assert_eq!(
            sanitize_reason("failed to read /Users/someone/private/repo/src/a.ts"),
            "error"
        );
        assert_eq!(
            sanitize_reason("HTTP 401 from https://api.example/token=secret"),
            "error"
        );
        assert_eq!(
            sanitize_reason("TypeError: cannot read /root/secret"),
            "TypeError"
        );
    }

    #[test]
    fn failed_with_output_keeps_the_exit_code() {
        let report = failure_from_ending(
            &Ending::FailedWithOutput {
                error: "nope".into(),
                output: json!(null),
                exit_code: 7,
            },
            &[],
        );
        assert_eq!(report.message, "failed by the workflow (exit code 7)");
    }
}
