use anyhow::{anyhow, Result};
use butterflow_state::run_store::{RunRecord, StepRecord};
use clap::Args;
use serde_json::{json, Value};
use tabled::{Table, Tabled};

use crate::workflow_exec::{status_label, store};
use codemod_workflow::redact::{shown_run, shown_step};

/// How `workflow status` and `workflow list` print.
#[derive(clap::ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListFormat {
    #[default]
    Text,
    /// One JSON document on stdout
    Json,
}

#[derive(Args, Debug)]
pub struct Command {
    /// Workflow run ID
    #[arg(short, long)]
    id: String,

    /// Output format: "text" (default), or "json" with the steps' results and the run's output
    #[arg(long, value_enum, default_value_t = ListFormat::Text)]
    format: ListFormat,
}

/// A run as `--format json` prints it, counting the files that failed in
/// `steps`; the steps themselves only `with_steps` (`workflow list` leaves
/// them out). Records are shown as they read, not in their stored form.
pub(crate) fn run_json(
    store: &dyn butterflow_state::run_store::RunStore,
    run: &RunRecord,
    steps: &[StepRecord],
    with_steps: bool,
) -> Value {
    let run = &shown_run(run);
    let steps: &[StepRecord] = &steps.iter().map(shown_step).collect::<Vec<_>>();
    let failed_files: usize = steps.iter().map(StepRecord::failed_files).sum();
    let mut value = json!({
        "id": run.id,
        "name": run.name,
        "workflow": run.workflow_path,
        "target": run.target,
        "params": run.params,
        "status": status_label(store, run, failed_files),
        "startedAt": run.started_at.to_rfc3339(),
        "endedAt": run.ended_at.map(|ended| ended.to_rfc3339()),
        "durationMs": run.ended_at.map(|ended| (ended - run.started_at).num_milliseconds().max(0)),
        "awaiting": run.awaiting,
        "question": run.question,
        "error": run.error,
        "output": run.output,
        "exitCode": exit_code(run, failed_files),
        "codemodVersion": run.codemod_version,
    });
    value["failedFiles"] = failed_files.into();
    if with_steps {
        value["steps"] = steps
            .iter()
            .map(|step| {
                json!({
                    "position": step.position,
                    "label": step.label,
                    "kind": codemod_workflow::events::step_kind(&step.key),
                    "status": step.status,
                    "error": step.error,
                    "result": step.result,
                    "finishedAt": step.finished_at.and_then(chrono::DateTime::from_timestamp_millis).map(|at| at.to_rfc3339()),
                    "durationMs": step.duration_ms,
                    // Recorded only past 1, when the step was retried.
                    "attempts": step.attempts.unwrap_or(1),
                    // Steps that work on files; for steps recorded before
                    // alpha.9, only partial ones.
                    "files": step.files,
                })
            })
            .collect();
    }
    value
}

/// The exit code the run's process ended with, when not 0 or 1: the one
/// the record keeps, or for a partial run from before records kept it, the
/// one its process exited with.
fn exit_code(run: &RunRecord, failed_files: usize) -> Option<i32> {
    run.exit_code.or(run
        .is_partial(failed_files)
        .then_some(crate::workflow_exec::EXIT_FAILED_FILES))
}

#[derive(Tabled)]
struct StepRow {
    #[tabled(rename = "#")]
    position: u64,
    #[tabled(rename = "Step")]
    label: String,
    #[tabled(rename = "Status")]
    status: String,
    #[tabled(rename = "Error")]
    error: String,
}

/// Show a workflow run and its steps
pub async fn handler(args: &Command) -> Result<()> {
    let store = store();
    let run = crate::workflow_exec::get_run(store.as_ref(), &args.id)?
        .ok_or_else(|| anyhow!("run '{}' not found", args.id))?;
    let run = shown_run(&run);
    let steps: Vec<StepRecord> = store.load_steps(&args.id)?.iter().map(shown_step).collect();
    if args.format == ListFormat::Json {
        println!("{}", run_json(store.as_ref(), &run, &steps, true));
        return Ok(());
    }

    println!("Run:       {}", run.id);
    if let Some(name) = &run.name {
        println!("Name:      {name}");
    }
    println!("Workflow:  {}", run.workflow_path.display());
    println!("Target:    {}", run.target.display());
    let failed_files: usize = steps.iter().map(StepRecord::failed_files).sum();
    let status = status_label(store.as_ref(), &run, failed_files);
    if run.is_partial(failed_files) {
        let files = if failed_files == 1 { "file" } else { "files" };
        println!("Status:    {status} ({failed_files} {files} failed)");
    } else {
        println!("Status:    {status}");
    }
    println!("Started:   {}", run.started_at.format("%Y-%m-%d %H:%M:%S"));
    if let Some(ended) = run.ended_at {
        println!(
            "Ended:     {} ({})",
            ended.format("%Y-%m-%d %H:%M:%S"),
            humantime(ended - run.started_at)
        );
    }
    if let Some(awaiting) = &run.awaiting {
        println!("Waiting:   {awaiting}");
    }
    if let Some(question) = &run.question {
        println!(
            "Question:  {question} (codemod workflow resume --id {} --approve {question})",
            run.id
        );
    }
    if let Some(error) = &run.error {
        println!("Error:     {error}");
    }
    if let Some(code) = exit_code(&run, failed_files) {
        println!("Exit code: {code}");
    }
    if let Some(output) = run.output.as_ref().filter(|output| !output.is_null()) {
        let json = output.to_string();
        if json.chars().count() > 200 {
            let cut: String = json.chars().take(200).collect();
            println!("Output:    {cut}… (all of it: --format json)");
        } else {
            println!("Output:    {json}");
        }
    }

    if steps.is_empty() {
        println!("\nNo steps recorded yet.");
        return Ok(());
    }
    let rows: Vec<StepRow> = steps
        .iter()
        .map(|step| StepRow {
            position: step.position,
            label: step.label.clone(),
            status: step.status.as_str().to_string(),
            error: step
                .error
                .as_deref()
                .map(|e| e.lines().next().unwrap_or_default().to_string())
                .unwrap_or_default(),
        })
        .collect();
    println!("\n{}", Table::new(rows));
    Ok(())
}

fn humantime(duration: chrono::TimeDelta) -> String {
    let seconds = duration.num_milliseconds() as f64 / 1000.0;
    if seconds < 60.0 {
        format!("{seconds:.1}s")
    } else {
        format!("{}m {}s", (seconds / 60.0) as u64, (seconds % 60.0) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use butterflow_state::run_store::{
        FileCount, MemoryStore, RunSettings, RunStatus, RunStore, StepStatus,
    };

    fn step(position: u64, attempts: Option<u32>, files: Option<FileCount>) -> StepRecord {
        StepRecord {
            position,
            label: format!("step {position}"),
            key: r#"[null,{"kind":"forEachFile"}]"#.into(),
            status: StepStatus::Succeeded,
            result: None,
            error: None,
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts,
            files,
            duration_ms: None,
            redactions: None,
        }
    }

    #[test]
    fn steps_show_their_attempts_and_files() {
        let store = MemoryStore::default();
        let run = RunRecord {
            id: "a".into(),
            name: None,
            workflow_path: "workflow.ts".into(),
            target: ".".into(),
            params: Value::Null,
            status: RunStatus::Succeeded,
            started_at: chrono::Utc::now(),
            ended_at: None,
            awaiting: None,
            question: None,
            error: None,
            output: None,
            exit_code: None,
            settings: RunSettings::default(),
            codemod_version: None,
            redactions: None,
        };
        store.put_run(&run).unwrap();
        let steps = [
            step(
                0,
                None,
                Some(FileCount {
                    failed: 0,
                    total: 3,
                }),
            ),
            step(1, Some(3), None),
        ];
        let shown = run_json(&store, &run, &steps, true);
        assert_eq!(shown["steps"][0]["attempts"], 1);
        assert_eq!(
            shown["steps"][0]["files"],
            json!({ "failed": 0, "total": 3 })
        );
        assert_eq!(shown["steps"][0]["kind"], "forEachFile");
        assert_eq!(shown["steps"][1]["attempts"], 3);
        assert_eq!(shown["steps"][1]["files"], Value::Null);
        let listed = run_json(&store, &run, &steps, false);
        assert_eq!(listed["failedFiles"], 0);
        assert!(listed.get("steps").is_none());
        assert_eq!(listed["status"], "succeeded");
        assert_eq!(listed["exitCode"], Value::Null);

        // Finished with files failed: partial, with the exit code its
        // process ended with. A record from before the code was kept shows
        // the same, from its steps.
        let mut partial = step(2, None, None);
        partial.status = StepStatus::Partial;
        partial.files = Some(FileCount {
            failed: 2,
            total: 3,
        });
        let steps = [partial];
        for exit_code in [None, Some(2)] {
            let run = RunRecord {
                exit_code,
                ..run.clone()
            };
            let listed = run_json(&store, &run, &steps, false);
            assert_eq!(listed["status"], "partial", "{exit_code:?}");
            assert_eq!(listed["exitCode"], 2, "{exit_code:?}");
            assert_eq!(listed["failedFiles"], 2, "{exit_code:?}");
        }
        // Not for a run that ended another way with files failed.
        let failed = RunRecord {
            status: RunStatus::Failed,
            ..run.clone()
        };
        let listed = run_json(&store, &failed, &steps, false);
        assert_eq!(listed["status"], "failed");
        assert_eq!(listed["exitCode"], Value::Null);
    }

    /// Text that looks like a marker is stored escaped (`[redacted!`), and
    /// shown as the run produced it; markers stay markers.
    #[test]
    fn stored_form_is_shown_as_the_run_produced_it() {
        use butterflow_state::run_store::{Redactions, REDACTIONS_FORMAT};
        let store = MemoryStore::default();
        let redactions = || {
            Some(Redactions {
                format: REDACTIONS_FORMAT,
                sources: vec!["param.token".into()],
                params: Vec::new(),
                shared: Vec::new(),
            })
        };
        let run = RunRecord {
            id: "a".into(),
            name: None,
            workflow_path: "workflow.ts".into(),
            target: ".".into(),
            params: json!({ "note": "[redacted!:x]", "token": "[redacted:param.token]" }),
            status: RunStatus::Succeeded,
            started_at: chrono::Utc::now(),
            ended_at: None,
            awaiting: None,
            question: None,
            error: None,
            output: None,
            exit_code: None,
            settings: RunSettings::default(),
            codemod_version: None,
            redactions: redactions(),
        };
        let mut stored = step(0, None, None);
        stored.label = "print [redacted!:x]".into();
        stored.result = Some(json!({ "stdout": "[redacted:param.token] [redacted!!" }));
        stored.error = Some("[redacted!".into());
        stored.redactions = redactions();
        let shown = run_json(&store, &run, &[stored], true);
        assert_eq!(shown["params"]["note"], "[redacted:x]");
        assert_eq!(shown["params"]["token"], "[redacted:param.token]");
        assert_eq!(shown["steps"][0]["label"], "print [redacted:x]");
        assert_eq!(
            shown["steps"][0]["result"]["stdout"],
            "[redacted:param.token] [redacted!"
        );
        assert_eq!(shown["steps"][0]["error"], "[redacted");
    }
}
