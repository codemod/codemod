//! workflow.yaml's `install-skill` step, which the translation makes
//! `installSkill({ package, path, harness, scope, force })` from
//! `codemod-internal:yaml-steps`. workflow.ts has no public function for it.

use butterflow_core::config::InstallSkillExecutionRequest;
use butterflow_core::structured_log::OutputFormat;
use butterflow_models::step::UseInstallSkill;
use serde_json::{json, Value};

use super::{block_on, child_env, TaskContext, TaskError, TaskOutcome, TaskResult};

pub(crate) fn run(task: &TaskContext<'_>, content: Value) -> TaskResult {
    let run = task.run;
    let install_skill: UseInstallSkill = serde_json::from_value(content)
        .map_err(|e| TaskError::Failed(format!("invalid installSkill options: {e}")))?;
    if run.dry_run {
        task.log("skipped: skills are not installed in a dry run");
        return Ok(TaskOutcome::new(json!({ "skipped": true })));
    }
    // A test runs the workflow on fixtures; it must not install skills into
    // the coding agents on the machine.
    if run.test.is_some() {
        task.log("skipped: skills are not installed in a test run");
        return Ok(TaskOutcome::new(json!({ "skipped": true })));
    }
    let Some(executor) = run.services.install_skill.clone() else {
        // Codemod 1.x skipped install-skill steps in unattended runs, and
        // 1.x packages count on that.
        if run.v1_compat() && !run.interaction.is_interactive() {
            task.log(format!(
                "skipped: skills are not installed in non-interactive runs; run again with --install-skill to install {}",
                install_skill.package
            ));
            return Ok(TaskOutcome::new(json!({ "skipped": true })));
        }
        return Err(TaskError::Failed(
            "installing skills is not available in this environment".into(),
        ));
    };
    run.before_write(None)?;
    let output = block_on(executor.execute(InstallSkillExecutionRequest {
        install_skill,
        no_interactive: !run.interaction.is_interactive(),
        quiet: true,
        bundle_path: Some(run.package_dir.clone()),
        target_path: run.target.clone(),
        env: child_env(task),
        output_format: OutputFormat::Text,
        selection_prompt_callback: None,
    }))
    .map_err(|e| TaskError::Failed(e.to_string()))?;
    for line in output.lines().filter(|line| !line.trim().is_empty()) {
        task.log(line.to_string());
    }
    Ok(TaskOutcome::new(json!({ "output": output })))
}
