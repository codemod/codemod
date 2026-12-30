use std::path::PathBuf;

use anyhow::Result;
use clap::Args;

use crate::commands::run_telemetry::ResumedRunTelemetry;
use crate::engine::create_registry_client;
use crate::workflow_exec::{self, ExecSettings, RunFlags};
use crate::TelemetrySenderMutex;

/// What `--approve` alone stands for: every approval.
const ALL: &str = "*";

#[derive(Args, Debug)]
pub struct Command {
    /// Workflow run ID
    #[arg(short, long)]
    id: String,

    /// Give an approval: the one with this question id (e.g. approval:3, as `workflow status`
    /// shows it). Without an id, give the one the run is waiting for and every later one.
    /// Repeat it to give several
    #[arg(
        long,
        value_name = "QUESTION_ID",
        num_args = 0..=1,
        default_missing_value = ALL,
        action = clap::ArgAction::Append
    )]
    approve: Vec<String>,

    /// Same as --approve (kept for existing scripts)
    #[arg(long, hide = true)]
    trigger_all: bool,

    /// Continue a run that was canceled or rejected, or one another codemod version made whose
    /// finished function steps would run again
    #[arg(long)]
    force: bool,

    /// Repeat an interrupted side-effect step, even if it already took effect. Repeat for more steps
    #[arg(long, value_name = "STEP_ID")]
    rerun_step: Vec<u64>,

    /// Continue without repeating an interrupted step (its result will be null). Repeat for more steps
    #[arg(long, value_name = "STEP_ID")]
    skip_step: Vec<u64>,

    /// Give a secret parameter again (key=value): a run does not store parameters marked
    /// secret, so resuming one that has them needs them. Repeat for more
    #[arg(long = "param", value_name = "KEY=VALUE", action = clap::ArgAction::Append)]
    params: Vec<String>,

    /// Let branch, commit and pull request steps change the git repository (experimental)
    #[arg(long)]
    managed_git: bool,

    #[command(flatten)]
    flags: RunFlags,

    /// Ignored: the run remembers its workflow
    #[arg(short, long, hide = true)]
    workflow: Option<String>,

    /// Ignored: the run remembers its target
    #[arg(long = "target", short = 't', hide = true)]
    target_path: Option<PathBuf>,

    /// Write even if the target has uncommitted changes, for a run that stopped before it first
    /// wrote (a run that already wrote is not checked again)
    #[arg(long)]
    allow_dirty: bool,

    /// Removed in 2.0 (refused with what replaced it): approvals have question ids
    #[arg(long = "tasks_ids", value_name = "TASK", hide = true, action = clap::ArgAction::Append)]
    tasks_ids: Vec<String>,

    /// Removed in 2.0 (refused with what replaced it): dry runs are not saved
    #[arg(long, hide = true)]
    dry_run: bool,
}

/// Why a 1.x flag `resume` no longer takes is refused, and what to use.
fn removed_flag(args: &Command) -> Option<String> {
    if !args.tasks_ids.is_empty() {
        return Some(format!(
            "--tasks_ids was removed in codemod 2.0. Approvals now have question ids: see them with `codemod workflow status --id {id}`, then resume with `--approve <question-id>` (or `--approve` to give every approval).",
            id = args.id
        ));
    }
    if args.dry_run {
        return Some(
            "--dry-run was removed from resume in codemod 2.0: a dry run is not saved, so there is nothing to resume. Start a new one with `codemod workflow run --dry-run`."
                .to_string(),
        );
    }
    None
}

/// Resume a failed, paused or waiting workflow run
pub async fn handler(args: &Command, telemetry: TelemetrySenderMutex) -> Result<()> {
    if let Some(message) = removed_flag(args) {
        anyhow::bail!(message);
    }
    let approve_all = args.trigger_all || args.approve.iter().any(|id| id == ALL);
    let approve_ids = args
        .approve
        .iter()
        .filter(|id| *id != ALL)
        .cloned()
        .collect();
    args.flags.warn_deprecated_capabilities();
    // Secret parameters are text: kept as given.
    let secret_params = butterflow_core::utils::parse_params_keeping_text(&args.params, |_| true)
        .map_err(|e| anyhow::anyhow!("Failed to parse parameters: {e}"))?
        .into_iter()
        .collect();
    // A run that is not there, or cannot be read, is refused by the resume.
    let run_telemetry = workflow_exec::get_run(workflow_exec::store().as_ref(), &args.id)
        .ok()
        .flatten()
        .map(|record| ResumedRunTelemetry::new(telemetry.clone(), &record));
    let outcome = workflow_exec::resume(
        &args.id,
        ExecSettings {
            approve_all,
            approve_ids,
            managed_git: args.managed_git,
            force: args.force,
            rerun_steps: args.rerun_step.clone(),
            skip_steps: args.skip_step.clone(),
            allow_dirty: args.allow_dirty,
            secret_params,
            nested_observer: run_telemetry.as_ref().map(|run| run.nested_observer()),
            ..args.flags.settings(
                std::collections::HashSet::new(),
                create_registry_client(None)?,
                &telemetry,
            )
        },
    )
    .await?;
    if let Some(run) = &run_telemetry {
        run.ended(&outcome).await;
    }
    outcome.result()
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use clap::Parser;
    use codemod_telemetry::send_event::{
        BaseEvent, PartialTelemetrySenderOptions, TelemetrySender,
    };

    use super::*;

    #[derive(Parser)]
    struct Run {
        #[command(flatten)]
        args: crate::commands::run::Command,
    }

    #[derive(Parser)]
    struct Resume {
        #[command(flatten)]
        args: Command,
    }

    #[derive(Clone, Default)]
    struct Sent(Arc<Mutex<Vec<BaseEvent>>>);

    #[async_trait::async_trait]
    impl TelemetrySender for Sent {
        async fn send_event(&self, event: BaseEvent, _: Option<PartialTelemetrySenderOptions>) {
            self.0.lock().unwrap().push(event);
        }

        async fn initialize_panic_telemetry(&self) {}
    }

    /// A package run and resumed with the CLI's own handlers.
    struct Fixture {
        package: tempfile::TempDir,
        target: tempfile::TempDir,
        sent: Sent,
    }

    impl Fixture {
        fn new(after_approval: &str) -> Self {
            Self::with_steps("", after_approval)
        }

        fn with_steps(before_approval: &str, after_approval: &str) -> Self {
            // Only these tests of this binary use the run store.
            static STORE: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
            STORE.get_or_init(|| {
                let store = tempfile::tempdir().unwrap();
                std::env::set_var("CODEMOD_RUN_STORE_DIR", store.path());
                store
            });
            let package = tempfile::tempdir().unwrap();
            std::fs::write(
                package.path().join("codemod.yaml"),
                "schema_version: \"1.0\"\nname: example\nversion: 1.0.0\ndescription: x\nauthor: x\nengine: \"2.2\"\nworkflow: workflow.ts\n",
            )
            .unwrap();
            std::fs::write(
                package.path().join("workflow.ts"),
                format!(
                    r#"import {{ step, approval, fail, shell }} from "codemod/workflow";
export default async function main() {{
  {before_approval}
  await step(approval("Ship it?"));
  {after_approval}
}}
"#
                ),
            )
            .unwrap();
            Self {
                package,
                target: tempfile::tempdir().unwrap(),
                sent: Sent::default(),
            }
        }

        fn telemetry(&self) -> TelemetrySenderMutex {
            Arc::new(Box::new(self.sent.clone()))
        }

        /// Runs the package, which stops at its approval; the run's id.
        async fn run(&self) -> String {
            let run = Run::parse_from([
                "run",
                self.package.path().to_str().unwrap(),
                "--target",
                self.target.path().to_str().unwrap(),
                "--no-interactive",
                "--allow-dirty",
            ]);
            let error = crate::commands::run::handler(&run.args, self.telemetry(), true)
                .await
                .unwrap_err();
            error
                .downcast::<workflow_exec::WaitingForInput>()
                .expect("waits for its approval")
                .run_id
        }

        async fn resume(&self, id: &str, flags: &[&str]) -> Result<()> {
            let mut args = vec!["resume", "--id", id, "--no-interactive"];
            args.extend(flags);
            handler(&Resume::parse_from(args).args, self.telemetry()).await
        }

        /// Each event sent: its kind, `outcome` and `resumed`.
        fn events(&self) -> Vec<[String; 3]> {
            let events = self.sent.0.lock().unwrap();
            events
                .iter()
                .map(|event| {
                    let property = |name| event.properties.get(name).cloned().unwrap_or_default();
                    [event.kind.clone(), property("outcome"), property("resumed")]
                })
                .collect()
        }
    }

    const WAITING: [[&str; 3]; 2] = [
        ["codemodRunStarted", "", ""],
        ["codemodRunCompleted", "awaiting_approval", ""],
    ];

    #[tokio::test]
    async fn a_run_that_waited_counts_once_when_it_is_approved_and_finishes() {
        let fixture = Fixture::new("return 1;");
        let id = fixture.run().await;
        fixture.resume(&id, &[]).await.unwrap_err();
        fixture.resume(&id, &["--approve"]).await.unwrap();
        // It is over: refused, and not reported again.
        fixture.resume(&id, &["--approve"]).await.unwrap_err();

        let mut expected = WAITING.to_vec();
        expected.extend([
            ["codemodRunCompleted", "awaiting_approval", "true"],
            ["codemodExecuted", "", "true"],
            ["codemodRunCompleted", "succeeded", "true"],
        ]);
        assert_eq!(fixture.events(), expected);
        let events = fixture.sent.0.lock().unwrap();
        let ids: std::collections::HashSet<_> = events
            .iter()
            .map(|event| &event.properties["executionId"])
            .collect();
        assert_eq!(ids.len(), 1, "one run");
    }

    #[tokio::test]
    async fn a_run_of_a_shell_command_says_its_file_count_is_partial_and_names_the_run() {
        let fixture = Fixture::new(r#"await step("Go", shell("echo changed > file.txt"));"#);
        let id = fixture.run().await;
        fixture.resume(&id, &["--approve"]).await.unwrap();

        let events = fixture.sent.0.lock().unwrap();
        let executed = events
            .iter()
            .find(|event| event.kind == "codemodExecuted")
            .unwrap();
        assert_eq!(executed.properties["fileCount"], "0");
        assert_eq!(executed.properties["fileCountPartial"], "true");
        assert_eq!(executed.properties["runId"], id);
    }

    #[tokio::test]
    async fn a_file_count_is_partial_when_a_step_ran_before_the_resume() {
        for (before, partial) in [
            (
                r#"await step("Go", shell("echo changed > file.txt"));"#,
                "true",
            ),
            ("", "false"),
        ] {
            let fixture = Fixture::with_steps(before, "return 1;");
            let id = fixture.run().await;
            fixture.resume(&id, &["--approve"]).await.unwrap();

            let events = fixture.sent.0.lock().unwrap();
            let executed = events
                .iter()
                .find(|event| event.kind == "codemodExecuted")
                .unwrap();
            assert_eq!(executed.properties["fileCountPartial"], partial, "{before}");
        }
    }

    #[tokio::test]
    async fn a_resumed_run_that_fails_does_not_count() {
        let fixture = Fixture::new(r#"fail("no");"#);
        let id = fixture.run().await;
        fixture.resume(&id, &["--approve"]).await.unwrap_err();

        let mut expected = WAITING.to_vec();
        expected.push(["codemodRunCompleted", "failed", "true"]);
        assert_eq!(fixture.events(), expected);
    }

    #[tokio::test]
    async fn a_run_recorded_without_its_package_still_resumes() {
        let fixture = Fixture::new("return 1;");
        let id = fixture.run().await;
        let path = PathBuf::from(std::env::var_os("CODEMOD_RUN_STORE_DIR").unwrap())
            .join(&id)
            .join("run.json");
        let mut record: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let settings = record["settings"].as_object_mut().unwrap();
        settings.remove("package").expect("recorded");
        std::fs::write(&path, record.to_string()).unwrap();

        fixture.resume(&id, &["--approve"]).await.unwrap();

        assert_eq!(fixture.events(), WAITING);
    }
}
