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
use crate::compat::{names_posix_state, state_command, StateCommand, STATE_MARKER};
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
/// in cmd, which reads that quoting differently, runs no `#!` scripts and
/// would lose state written to `$STATE_OUTPUTS`.
/// `windows`: whether commands run in cmd here.
fn refused(request: &Request, windows: bool) -> Option<String> {
    if windows {
        match state_command(&request.command) {
            Some(StateCommand::Script) => return Some("this step is a script that names its interpreter (`#!`), which cannot run on Windows. Run the workflow on macOS or Linux, or have the step call the interpreter with a script file".to_string()),
            Some(StateCommand::Command(command)) if names_posix_state(command) => return Some("this step writes to `$STATE_OUTPUTS`, which commands on Windows cannot read, so its state would be lost. Run the workflow on macOS or Linux, or write to \"%STATE_OUTPUTS%\"".to_string()),
            _ => {}
        }
    }
    (request.interpolated && windows).then(|| {
        "shell`…${value}`: substitutions in a shell template are quoted for a POSIX shell, and in codemod 2.0 commands on Windows run in cmd, so this command is refused rather than run with the wrong quoting. Build the command yourself and pass it as a string, shell(command), which runs on Windows as written".to_string()
    })
}

/// The file a translated workflow.yaml step writes its state to on Windows,
/// where cmd cannot run the wrapper that makes it elsewhere.
struct StateFile(tempfile::TempPath);

impl StateFile {
    fn create() -> std::io::Result<Self> {
        // Closed, so the command can open or replace it.
        Ok(Self(tempfile::NamedTempFile::new()?.into_temp_path()))
    }

    /// What the step wrote, with the line endings a POSIX step has.
    fn read(&self) -> Result<String, String> {
        let unreadable = |e: &dyn std::fmt::Display| {
            format!(
                "cannot read what the step wrote to STATE_OUTPUTS, which must be UTF-8 text: {e}"
            )
        };
        if std::fs::metadata(&self.0)
            .map_err(|e| unreadable(&e))?
            .len()
            > KEPT_OUTPUT as u64
        {
            return Err("the step wrote more than 1 MiB to STATE_OUTPUTS".to_string());
        }
        let text = std::fs::read_to_string(&self.0).map_err(|e| unreadable(&e))?;
        // UTF-16 that Windows PowerShell appended to existing text has no byte
        // order mark, so its ASCII characters are valid UTF-8 with NULs between.
        if text.contains('\0') {
            return Err(unreadable(&"it contains NUL characters, as UTF-16 does"));
        }
        // PowerShell starts a UTF-8 file with a byte order mark.
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        Ok(text.replace("\r\n", "\n"))
    }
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
    let (command, state_file) = match state_command(&request.command) {
        Some(StateCommand::Command(command)) if cfg!(windows) => {
            let file = StateFile::create().map_err(|e| {
                TaskError::Failed(format!("cannot create a file for STATE_OUTPUTS: {e}"))
            })?;
            (command, Some(file))
        }
        _ => (request.command.as_str(), None),
    };
    match task.approve(&Approval::ShellCommand {
        command: command.to_string(),
    }) {
        Decision::Approved => {}
        Decision::Denied => return Err(TaskError::Failed(not_approved(task, "the shell command"))),
        Decision::Deferred => {
            return Err(TaskError::AwaitingApproval(format!(
                "approve running: {command}"
            )))
        }
    }

    run.services.summary.mark_partial();
    let mut env = child_env(task);
    env.extend(request.env.clone());
    if let Some(file) = &state_file {
        env.insert(
            "STATE_OUTPUTS".into(),
            file.0.to_string_lossy().into_owned(),
        );
    }

    let target_dir = if run.target.is_file() {
        run.target.parent().unwrap_or(&run.target)
    } else {
        &run.target
    };
    // cmd cannot start in the `\\?\` form canonical paths have on Windows: it
    // runs the command in the Windows directory instead.
    let cwd = dunce::simplified(target_dir).join(request.cwd.as_deref().unwrap_or(""));

    let events = Arc::clone(&run.events);
    let at = task.at();
    let on_line: butterflow_runners::OutputCallback = Arc::new(move |line: String| {
        // The runner tags each line with its stream; stdout needs no tag in step logs.
        let line = line
            .strip_prefix("[stdout] ")
            .map(str::to_string)
            .unwrap_or(line);
        events.emit(crate::events::Event::StepLog {
            at: at.clone(),
            line,
        });
    });
    let runner = DirectRunner::with_quiet(true)
        .with_cancel(Arc::clone(&task.cancel))
        .with_cwd(cwd);
    let output =
        block_on(runner.run_command(command, &env, Some(on_line))).map_err(|e| match e {
            butterflow_models::Error::Canceled => TaskError::Canceled,
            other => TaskError::Failed(other.to_string()),
        })?;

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
    // The end of stdout is where the workflow reads the state from.
    let with_state;
    if let Some(file) = &state_file {
        let state = file.read().map_err(TaskError::Failed)?;
        for line in state.lines() {
            task.log(line);
        }
        with_state = format!("{stdout}\n{STATE_MARKER}\n{state}");
        stdout = &with_state;
    }
    Ok(TaskOutcome::new(json!({
        "stdout": stdout,
        "stderr": stderr,
        "exitCode": output.exit_code,
    })))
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
    use crate::compat::with_state_outputs;

    fn request(content: serde_json::Value) -> Request {
        serde_json::from_value(content).unwrap()
    }

    #[test]
    fn state_a_windows_command_wrote_reads_like_a_posix_commands() {
        let file = StateFile::create().unwrap();
        assert_eq!(file.read().unwrap(), "");

        std::fs::write(&file.0, "\u{feff}seen=true\r\nname=é\r\n").unwrap();
        assert_eq!(file.read().unwrap(), "seen=true\nname=é\n");
    }

    #[test]
    fn state_a_windows_command_wrote_is_not_dropped_when_it_cannot_be_read() {
        let file = StateFile::create().unwrap();
        // What `>>` writes in Windows PowerShell: UTF-16, with a byte order
        // mark only when it starts the file.
        for written in [
            b"\xff\xfea\0=\x001\0".as_slice(),
            b"first=1\r\na\0=\x001\0\r\0\n\0",
        ] {
            std::fs::write(&file.0, written).unwrap();
            assert!(file.read().unwrap_err().contains("UTF-8"), "{written:?}");
        }

        std::fs::write(&file.0, "a".repeat(KEPT_OUTPUT + 1)).unwrap();
        assert!(file.read().unwrap_err().contains("more than 1 MiB"));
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

    #[test]
    fn a_state_command_that_only_posix_reads_is_refused_in_cmd() {
        let wrapped = |command| request(json!({ "command": with_state_outputs(command) }));
        let posix = wrapped("echo seen=true >> \"$STATE_OUTPUTS\"");
        assert!(refused(&posix, true)
            .unwrap()
            .contains("its state would be lost"));
        assert!(refused(&posix, false).is_none());
        assert!(refused(&wrapped(">>\"%STATE_OUTPUTS%\" echo seen=true"), true).is_none());
    }
}
