//! Privacy-safe failure summaries for CLI / nested-codemod telemetry.
//!
//! Errors quote command output, HTTP responses, paths and parameters, so
//! their raw text is never sent. This module always keeps step identity and
//! a fixed-vocabulary reason so failures are not opaque.

pub use butterflow_core::nested_codemod_run::FailureReport;
use butterflow_state::run_store::{StepRecord, StepStatus};
use regex::Regex;
use std::sync::OnceLock;

use crate::events::step_kind;
use crate::run::Ending;
use crate::tasks::is_not_approved;

/// Error class names that may appear in telemetry reasons. Anything else
/// before a colon collapses to `error` so private identifiers cannot leak.
const ALLOWED_ERROR_CLASSES: &[&str] = &[
    "Error",
    "TypeError",
    "ReferenceError",
    "SyntaxError",
    "RangeError",
    "URIError",
    "EvalError",
    "AggregateError",
    "WorkflowFailure",
    "StepError",
    "CanceledError",
    "AwaitingApprovalError",
    "RejectedError",
];

/// Summarize how a run ended for telemetry, never sending raw error text.
pub fn failure_from_ending(ending: &Ending, steps: &[StepRecord]) -> FailureReport {
    match ending {
        Ending::Failed(ending_message) => failed_step_report(steps, ending_message.as_str()),
        Ending::FailedWithOutput { exit_code, .. } => {
            let mut report = FailureReport {
                exit_code: Some(*exit_code),
                ..FailureReport::failed(
                    "workflow_fail",
                    format!("failed by the workflow (exit code {exit_code})"),
                )
            };
            // A workflow can recover from a failed step before calling fail().
            // Keep recorded evidence without claiming it caused the ending.
            if let Some(step) = steps
                .iter()
                .filter(|step| step.status == StepStatus::Failed)
                .max_by_key(|step| step.position)
            {
                let kind = step_kind(&step.key).unwrap_or_default();
                let kind = match kind.as_str() {
                    "forEachFile" | "function" | "dependencyGraph" | "shell" | "http"
                    | "astGrep" | "shard" | "codemod" | "agent" | "installSkill" | "approval"
                    | "choose" | "sleep" | "waitForEvent" | "branch" | "commit" | "pullRequest" => {
                        kind.as_str()
                    }
                    _ => "unknown",
                };
                let error = step.error.as_deref().unwrap_or_default();
                let reason = crate::write_gate::failure_kind(error)
                    .map(str::to_string)
                    .unwrap_or_else(|| sanitize_reason(error));
                report.message.push_str(&format!(
                    "; last recorded failed step: {kind} (pos {}): {reason}; may have been handled by the workflow",
                    step.position
                ));
                report.failed_step_kind = Some(kind.to_string());
                report.failed_step_position = Some(step.position);
            }
            report
        }
        Ending::Canceled => FailureReport::ended("canceled", "canceled"),
        Ending::Paused => FailureReport::ended("paused", "paused"),
        Ending::Rejected(_) => FailureReport::ended("rejected", "rejected"),
        Ending::AwaitingApproval(_) => {
            FailureReport::ended("awaiting_approval", "waiting for approval")
        }
        Ending::Succeeded(_) | Ending::Stopped(_) => {
            FailureReport::failed("workflow_error", "failed")
        }
    }
}

fn failed_step_report(steps: &[StepRecord], ending_message: &str) -> FailureReport {
    let failed = steps.iter().find(|step| step.status == StepStatus::Failed);
    let Some(step) = failed else {
        return FailureReport::failed(
            "workflow_error",
            format!("failed: {}", sanitize_reason(ending_message)),
        );
    };
    let kind = step_kind(&step.key).unwrap_or_else(|| "unknown".to_string());
    let error = step.error.as_deref().unwrap_or(ending_message);
    let reason = sanitize_reason(error);
    let failure_kind = if is_not_approved(&kind, error) {
        "approval_not_given"
    } else {
        // A command's error begins with its exit code, never these words.
        crate::write_gate::failure_kind(error).unwrap_or("step_failed")
    };
    FailureReport {
        // Step labels are free-form runtime strings (and default labels embed
        // commands/URLs/prompts), so they are never sent — only kind + position.
        failed_step_kind: Some(kind.clone()),
        failed_step_position: Some(step.position),
        ..FailureReport::failed(
            failure_kind,
            format!("failed: {kind} step (pos {}): {reason}", step.position),
        )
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
    // A refusal names a fixed scope, never the step or what it would run.
    match crate::tasks::refused_scope(trimmed) {
        Some("") => return "approval required".to_string(),
        Some(scope) => return format!("approval required ({scope})"),
        None => {}
    }
    if let Some(code) = extract_exit_code(trimmed) {
        return format!("exit code {code}");
    }
    if let Some(name) = allowed_error_class(trimmed) {
        return name.to_string();
    }
    "error".to_string()
}

fn allowed_error_class(text: &str) -> Option<&'static str> {
    let first = text.lines().next()?.trim();
    let name = first.split_once(':').map(|(name, _)| name.trim())?;
    ALLOWED_ERROR_CLASSES
        .iter()
        .copied()
        .find(|&allowed| allowed == name)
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
    fn a_failed_step_keeps_kind_and_drops_command_output() {
        let sentinel = "SENTINEL-telemetry-0007";
        let report = failure_from_ending(
            &Ending::Failed(format!("step failed: {sentinel}")),
            &[step(
                &format!("deploy {sentinel}"),
                Some("shell"),
                Some(&format!("the command exited with code 1:\n{sentinel}")),
            )],
        );
        assert_eq!(report.message, "failed: shell step (pos 2): exit code 1");
        assert_eq!(report.failed_step_kind.as_deref(), Some("shell"));
        assert_eq!(report.failed_step_position, Some(2));
        assert!(!report.message.contains(sentinel));
    }

    #[test]
    fn only_a_refused_approval_counts_as_one() {
        for (task, error, expected) in [
            (
                "shell",
                "Error: the shell command was not approved",
                "approval_not_given",
            ),
            (
                "shell",
                "Error: approval required (shell): step 'Say' needs your permission to run a shell command",
                "approval_not_given",
            ),
            (
                "codemod",
                "codemod './child' failed: StepError: step 'Go' failed: approval required (http): step 'Go' needs your permission",
                "approval_not_given",
            ),
            (
                "shell",
                "the command exited with code 1:\nthe request was not approved",
                "step_failed",
            ),
            (
                "shell",
                "the command exited with code 1:\napproval required (shell): step 'x'",
                "step_failed",
            ),
            // A function's own words.
            (
                "function",
                "Error: running deployment was not approved",
                "step_failed",
            ),
            (
                "codemod",
                "codemod './child' failed: StepError: step 'Go' failed: Error: running it was not approved",
                "step_failed",
            ),
        ] {
            let report = failure_from_ending(
                &Ending::Failed("step failed".into()),
                &[step("Say", Some(task), Some(error))],
            );
            assert_eq!(report.failure_kind, Some(expected), "{task}: {error}");
        }
    }

    #[test]
    fn a_step_stopped_by_the_git_check_says_so_without_the_path() {
        for (kind, error, expected) in [
            (
                "shell",
                "Error: You have uncommitted changes in /private/repo, and this step would change files there; nothing was written. Commit",
                "uncommitted_changes",
            ),
            (
                "forEachFile",
                "The target path '/private/repo' is not tracked by Git, and this step would change it; nothing was written. Use",
                "target_not_in_git",
            ),
            (
                "codemod",
                "codemod './child' failed: StepError: step 'Go' failed: Error: You have uncommitted changes in /private/repo, and this step would change files there; nothing was written. Commit",
                "uncommitted_changes",
            ),
            (
                "shell",
                "the command exited with code 1:\nYou have uncommitted changes in /private/repo; nothing was written. ",
                "step_failed",
            ),
        ] {
            let report = failure_from_ending(
                &Ending::Failed("step failed".into()),
                &[step("Go", Some(kind), Some(error))],
            );
            assert_eq!(report.failure_kind, Some(expected), "{error}");
            assert!(!report.message.contains("private"), "{}", report.message);
        }
    }

    #[test]
    fn custom_labels_are_never_sent() {
        let report = failure_from_ending(
            &Ending::Failed("boom".into()),
            &[step(
                "migrate private-customer.ts",
                Some("function"),
                Some("TypeError: x is not a function"),
            )],
        );
        assert_eq!(report.message, "failed: function step (pos 2): TypeError");
        assert!(!report.message.contains("private-customer"));
    }

    #[test]
    fn missing_step_kind_still_reports_position() {
        let report = failure_from_ending(
            &Ending::Failed("boom".into()),
            &[step("build", None, Some("TypeError: x is not a function"))],
        );
        assert_eq!(report.message, "failed: unknown step (pos 2): TypeError");
        assert_eq!(report.failed_step_kind.as_deref(), Some("unknown"));
    }

    #[test]
    fn ending_without_a_failed_step_is_not_opaque() {
        let report = failure_from_ending(&Ending::Failed("the workflow failed".into()), &[]);
        assert_eq!(report.message, "failed: the workflow failed");
        assert!(report.failed_step_kind.is_none());
    }

    #[test]
    fn an_unattended_refusal_reports_its_scope_and_not_the_step() {
        let report = failure_from_ending(
            &Ending::Failed("boom".into()),
            &[step(
                "deploy private-customer",
                Some("shell"),
                Some("Error: approval required (shell): step 'deploy private-customer' needs your permission to run a shell command. Pass --approve=shell to allow it"),
            )],
        );
        assert_eq!(
            report.message,
            "failed: shell step (pos 2): approval required (shell)"
        );
        assert!(!report.message.contains("private-customer"));
    }

    #[test]
    fn a_refusal_naming_an_unknown_scope_keeps_only_the_fixed_phrase() {
        assert_eq!(
            sanitize_reason("Error: approval required (rm -rf ~): step 'x'"),
            "Error"
        );
        assert_eq!(
            sanitize_reason("Error: approval required: step 'x' needs your permission"),
            "approval required"
        );
    }

    #[test]
    fn refusal_words_in_a_commands_output_are_not_a_refusal() {
        for error in [
            "the command exited with code 1:\napproval required (http): step 'x'",
            "StepError: step 'Deploy' failed: the command exited with code 1:\napproval required (http): authentication failed",
        ] {
            assert_eq!(crate::tasks::refused_scope(error), None, "{error}");
            assert_eq!(sanitize_reason(error), "exit code 1", "{error}");
        }
        assert_eq!(
            crate::tasks::refused_scope(
                "StepError: step 'Go' failed: codemod './child' failed: StepError: step 'Say' failed: approval required (shell): step 'Say' needs your permission"
            ),
            Some("shell")
        );
    }

    #[test]
    fn free_text_and_unknown_classes_collapse_to_fixed_vocabulary() {
        assert_eq!(
            sanitize_reason("failed to read /Users/someone/private/repo/src/a.ts"),
            "error"
        );
        assert_eq!(
            sanitize_reason("PrivateCustomer123: access denied"),
            "error"
        );
        assert_eq!(sanitize_reason("ghp_secretToken: leaked"), "error");
        assert_eq!(
            sanitize_reason("TypeError: cannot read /root/secret"),
            "TypeError"
        );
        // Bare messages (legacy function-step recording) have no class.
        assert_eq!(sanitize_reason("x is not a function"), "error");
    }

    #[test]
    fn workflow_fail_keeps_only_safe_recorded_evidence_without_assigning_a_cause() {
        let cases = [
            ("approval", Some("shell"), Some("Error: approval required (shell): step 'PRIVATE' needs permission"), "shell", "approval required (shell)"),
            ("command", Some("shell"), Some("the command exited with code 1:\nPRIVATE"), "shell", "exit code 1"),
            ("git guard", Some("shell"), Some("Error: You have uncommitted changes in /PRIVATE, and this step would change files there; nothing was written. Commit"), "shell", "uncommitted_changes"),
            ("unknown kind", Some("PRIVATE"), Some("PRIVATE: /PRIVATE"), "unknown", "error"),
            ("missing kind and error", None, None, "unknown", "unknown"),
        ];
        let actual: Vec<_> = cases
            .iter()
            .map(|(name, kind, error, _, _)| {
                let report = failure_from_ending(
                    &Ending::FailedWithOutput {
                        error: "PRIVATE".into(),
                        output: json!({"PRIVATE": "PRIVATE"}),
                        exit_code: 2,
                    },
                    &[step("PRIVATE", *kind, *error)],
                );
                (*name, report)
            })
            .collect();

        assert_eq!(actual, cases.iter().map(|(name, _, _, kind, reason)| (*name, FailureReport {
            message: format!("failed by the workflow (exit code 2); last recorded failed step: {kind} (pos 2): {reason}; may have been handled by the workflow"),
            outcome: "failed",
            failure_kind: Some("workflow_fail"),
            exit_code: Some(2),
            failed_step_kind: Some((*kind).into()),
            failed_step_position: Some(2),
        })).collect::<Vec<_>>());
    }

    #[test]
    fn workflow_fail_uses_the_last_failed_position_even_after_successful_checks() {
        let mut earlier = step("PRIVATE", Some("function"), Some("PRIVATE"));
        earlier.position = 1;
        let mut check = step("PRIVATE", Some("http"), None);
        check.position = 3;
        check.status = StepStatus::Succeeded;
        let ending = Ending::FailedWithOutput {
            error: "PRIVATE".into(),
            output: json!(null),
            exit_code: 7,
        };

        let report = failure_from_ending(
            &ending,
            &[
                check,
                step(
                    "PRIVATE",
                    Some("shell"),
                    Some("the command exited with code 1: PRIVATE"),
                ),
                earlier,
            ],
        );

        assert_eq!(report, FailureReport {
            message: "failed by the workflow (exit code 7); last recorded failed step: shell (pos 2): exit code 1; may have been handled by the workflow".into(),
            outcome: "failed", failure_kind: Some("workflow_fail"), exit_code: Some(7),
            failed_step_kind: Some("shell".into()), failed_step_position: Some(2),
        });
    }

    #[test]
    fn workflow_fail_without_failed_steps_does_not_use_successful_step_errors() {
        let mut completed = step("PRIVATE", Some("shell"), Some("PRIVATE"));
        completed.status = StepStatus::Succeeded;

        let report = failure_from_ending(
            &Ending::FailedWithOutput {
                error: "PRIVATE".into(),
                output: json!({"PRIVATE": "PRIVATE"}),
                exit_code: 2,
            },
            &[completed],
        );

        assert_eq!(
            report,
            FailureReport {
                exit_code: Some(2),
                ..FailureReport::failed("workflow_fail", "failed by the workflow (exit code 2)")
            }
        );
    }

    #[test]
    fn non_failure_endings_ignore_recorded_failed_steps() {
        let actual: Vec<_> = [
            Ending::Paused,
            Ending::Canceled,
            Ending::Rejected("PRIVATE".into()),
            Ending::AwaitingApproval("PRIVATE".into()),
        ]
        .iter()
        .map(|ending| {
            failure_from_ending(ending, &[step("PRIVATE", Some("shell"), Some("PRIVATE"))])
        })
        .collect();

        assert_eq!(
            actual,
            vec![
                FailureReport::ended("paused", "paused"),
                FailureReport::ended("canceled", "canceled"),
                FailureReport::ended("rejected", "rejected"),
                FailureReport::ended("awaiting_approval", "waiting for approval"),
            ]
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
