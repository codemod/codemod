//! Read-only TypeScript declaration history for the workflow target.

use language_javascript::api_diff::timeline::{timeline, TimelineOptions};
use serde::Deserialize;

use super::{TaskContext, TaskError, TaskOutcome, TaskResult};

#[derive(Deserialize)]
pub(crate) struct Request {
    target: String,
    from: Option<String>,
    to: Option<String>,
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    let root = if task.run.target.is_file() {
        task.run.target.parent().unwrap_or(&task.run.target)
    } else {
        &task.run.target
    };
    let history = timeline(
        root,
        &request.target,
        &TimelineOptions {
            from: request.from,
            to: request.to,
        },
    )
    .map_err(|error| TaskError::Failed(format!("timeline: {error}")))?;
    task.log(format!(
        "{}: {} events across {} path commits",
        request.target,
        history.events.len(),
        history.commits_examined
    ));
    let value =
        serde_json::to_value(history).map_err(|error| TaskError::Failed(error.to_string()))?;
    Ok(TaskOutcome::new(value))
}
