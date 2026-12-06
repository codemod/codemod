//! `apiDiff(from, to?, options?)` of `codemod/semantic`: the public API
//! changes of the target's TypeScript package between two git refs
//! (`language_javascript::api_diff`). Read-only: the refs are read from git
//! objects, the working tree only when `to` is null, and nothing is
//! written, so it runs in a dry run too.

use language_javascript::api_diff::{api_diff, ApiDiffOptions};
use serde::Deserialize;

use super::{TaskContext, TaskError, TaskOutcome, TaskResult};

#[derive(Deserialize)]
pub(crate) struct Request {
    language: String,
    from: String,
    to: Option<String>,
    include: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
    package: Option<String>,
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    if !matches!(request.language.as_str(), "typescript" | "ts") {
        return Err(TaskError::Failed(format!(
            "apiDiff: language \"{}\" isn't supported yet: TypeScript only (Python is planned)",
            request.language
        )));
    }
    let root = if task.run.target.is_file() {
        task.run.target.parent().unwrap_or(&task.run.target)
    } else {
        &task.run.target
    };
    let package = request.package.or_else(|| {
        root.join("package.json")
            .is_file()
            .then(|| "package.json".to_string())
    });
    let options = ApiDiffOptions {
        include: request.include.unwrap_or_default(),
        exclude: request.exclude.unwrap_or_default(),
        package,
    };
    let diff = api_diff(root, &request.from, request.to.as_deref(), &options)
        .map_err(|error| TaskError::Failed(format!("apiDiff: {error}")))?;
    task.log(format!(
        "{} → {}: {} changes, {} breaking",
        diff.from.reference, diff.to.reference, diff.summary.total, diff.summary.breaking
    ));
    let value =
        serde_json::to_value(&diff).map_err(|error| TaskError::Failed(error.to_string()))?;
    Ok(TaskOutcome::new(value))
}
