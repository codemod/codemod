//! `shell(command, { env, cwd, allowFailure })`.
//!
//! The step's result is what the command printed and how it exited:
//! `{ stdout, stderr, exitCode }`. The workflow parses what it needs, such
//! as JSON on stdout's last line.

use std::collections::BTreeMap;
use std::sync::Arc;

use butterflow_runners::direct_runner::{DirectRunner, KEPT_OUTPUT};
use butterflow_runners::Runner;
use serde::Deserialize;
use serde_json::json;

use super::{block_on, child_env, not_approved, TaskContext, TaskError, TaskOutcome, TaskResult};
use crate::interaction::{Approval, Decision};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    command: String,
    #[serde(default)]
    env: BTreeMap<String, String>,
    /// Directory to run in, relative to the target.
    cwd: Option<String>,
    /// Return a failing command's result instead of failing the step.
    #[serde(default)]
    allow_failure: bool,
    /// A tagged `shell\`…\`` with substitutions, which are quoted for a POSIX
    /// shell (not part of the step's key).
    #[serde(default)]
    interpolated: bool,
}

/// Why a command cannot run where it would: substitutions in a tagged
/// `shell\`…\`` are quoted for a POSIX shell, and on Windows commands run
/// in cmd, which reads that quoting differently. `windows`: whether commands
/// run in cmd here.
fn refused(request: &Request, windows: bool) -> Option<String> {
    (request.interpolated && windows).then(|| {
        "shell`…${value}`: substitutions in a shell template are quoted for a POSIX shell, and in codemod 2.0 commands on Windows run in cmd, so this command is refused rather than run with the wrong quoting. Build the command yourself and pass it as a string, shell(command), which runs on Windows as written".to_string()
    })
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    let run = task.run;
    if run.dry_run {
        task.log("skipped: shell commands do not run in a dry run");
        return Ok(TaskOutcome::new(json!({ "skipped": true })));
    }
    if let Some(reason) = refused(&request, cfg!(windows)) {
        return Err(TaskError::Failed(reason));
    }
    match task.approve(&Approval::ShellCommand {
        command: request.command.clone(),
    }) {
        Decision::Approved => {}
        Decision::Denied => return Err(TaskError::Failed(not_approved(task, "the shell command"))),
        Decision::Deferred => {
            return Err(TaskError::AwaitingApproval(format!(
                "approve running: {}",
                request.command
            )))
        }
    }

    let mut env = child_env(task);
    env.extend(request.env.clone());

    let target_dir = if run.target.is_file() {
        run.target.parent().unwrap_or(&run.target)
    } else {
        &run.target
    };
    let cwd = target_dir.join(request.cwd.as_deref().unwrap_or(""));

    let on_line = step_log(task);
    let runner = DirectRunner::with_quiet(true)
        .with_cancel(Arc::clone(&task.cancel))
        .with_cwd(cwd);
    let output = block_on(runner.run_command(&request.command, &env, Some(on_line))).map_err(
        |e| match e {
            butterflow_models::Error::Canceled => TaskError::Canceled,
            other => TaskError::Failed(other.to_string()),
        },
    )?;

    let (mut stdout, mut stderr) = (output.stdout.as_str(), output.stderr.as_str());
    if output.cut {
        task.log(format!(
            "the command printed more than {} MiB; the result keeps the end of it",
            KEPT_OUTPUT / (1024 * 1024)
        ));
        // Whole lines are kept, except a line longer than the limit, which
        // keeps its end: a secret it was cut inside is not kept in part.
        stdout = without_cut_secret(task, stdout);
        stderr = without_cut_secret(task, stderr);
    }
    if output.exit_code != 0 && !request.allow_failure {
        let printed = if stderr.trim().is_empty() {
            stdout
        } else {
            stderr
        };
        // Secrets replaced before the end is taken, which could start
        // inside one.
        return Err(TaskError::Failed(format!(
            "the command exited with code {}{}",
            output.exit_code,
            last_lines(&run.redactor.text(printed), 20)
        )));
    }
    Ok(TaskOutcome::new(json!({
        "stdout": stdout,
        "stderr": stderr,
        "exitCode": output.exit_code,
    })))
}

/// Each line a command prints, as a line of the step's log.
pub(super) fn step_log(task: &TaskContext<'_>) -> butterflow_runners::OutputCallback {
    let events = Arc::clone(&task.run.events);
    let at = task.at();
    Arc::new(move |line: String| {
        // The runner tags each line with its stream; stdout needs no tag in step logs.
        let line = line
            .strip_prefix("[stdout] ")
            .map(str::to_string)
            .unwrap_or(line);
        events.emit(crate::events::Event::StepLog {
            at: at.clone(),
            line,
        });
    })
}

/// Why a command that exited with an error failed: its exit code and the
/// last lines it printed (stderr, or stdout when stderr is empty), with
/// known secrets replaced.
pub(super) fn failure(
    task: &TaskContext<'_>,
    output: &butterflow_runners::direct_runner::CommandOutput,
) -> String {
    let printed = if output.stderr.trim().is_empty() {
        &output.stdout
    } else {
        &output.stderr
    };
    format!(
        "exited with code {}{}",
        output.exit_code,
        last_lines(&task.run.redactor.text(printed), 20)
    )
}

/// Kept output `text` without the end of a secret it starts with, when its
/// first line is the end of a line cut at the limit.
fn without_cut_secret<'t>(task: &TaskContext<'_>, text: &'t str) -> &'t str {
    let first_line = text.find('\n').map_or(text.len(), |end| end + 1);
    // A cut line keeps the limit's worth of bytes, less up to 3 to end on a
    // character boundary.
    if first_line + 4 > KEPT_OUTPUT {
        task.run.redactor.without_cut_secret(text)
    } else {
        text
    }
}

/// The last `count` lines of `text`, on lines of their own after a colon.
fn last_lines(text: &str, count: usize) -> String {
    let lines: Vec<&str> = text.trim_end().lines().collect();
    if lines.is_empty() {
        return String::new();
    }
    format!(
        ":\n{}",
        lines[lines.len().saturating_sub(count)..].join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(content: serde_json::Value) -> Request {
        serde_json::from_value(content).unwrap()
    }

    /// The request as the orchestrator sends it for a tagged template with a
    /// substitution, and for a plain string; `windows` stands for where
    /// commands run in cmd.
    #[test]
    fn substitutions_are_refused_where_commands_run_in_cmd() {
        let tagged = request(json!({ "command": "ls 'my dir'", "interpolated": true }));
        let plain = request(json!({ "command": "ls \"my dir\"" }));
        let reason = refused(&tagged, true).unwrap();
        assert!(
            reason.contains("POSIX")
                && reason.contains("Windows")
                && reason.contains("shell(command)"),
            "{reason}"
        );
        assert!(
            refused(&plain, true).is_none(),
            "a plain string runs on Windows"
        );
        assert!(refused(&tagged, false).is_none(), "POSIX shells run it");
        assert!(refused(&plain, false).is_none());
    }
}
