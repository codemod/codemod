//! Whose workflow a run is decides what an unattended run does without
//! `--approve`: one's own workflow runs its steps, a package's does not, and
//! says why.

mod common;

use std::sync::Arc;

use codemod_workflow::interaction::NonInteractive;
use codemod_workflow::{MemoryStore, Services};
use common::{output, Harness};
use serde_json::{json, Value};

/// An unattended run without `--approve`, of one's own workflow or of a
/// package's.
fn unattended(trusted: bool) -> Harness {
    Harness::with_services(
        Arc::new(MemoryStore::default()),
        Arc::new(NonInteractive { approve_all: false }),
        Services {
            trusted,
            ..Services::default()
        },
    )
}

const SHELL: &str = r#"
import { step, shell } from "codemod/workflow";
export default async function main() {
  const said = await step("Say", shell("echo hi"));
  return said.stdout.trim();
}
"#;

#[test]
fn ones_own_workflow_runs_its_shell_steps_unattended() {
    let report = unattended(true).start(SHELL, Value::Null);
    assert_eq!(output(&report).unwrap(), json!("hi"));
    assert!(report.run.settings.trusted, "recorded, for a resume");
}

#[test]
fn a_packages_shell_step_needs_approval_unattended() {
    let report = unattended(false).start(SHELL, Value::Null);
    let error = output(&report).unwrap_err();
    // What was refused, the step, and the flag that allows it.
    assert!(error.contains("approval required (shell)"), "{error}");
    assert!(error.contains("step 'Say'"), "{error}");
    assert!(error.contains("--approve=shell"), "{error}");
    // Telemetry tells it from a command that ran and failed.
    let failure = codemod_workflow::failure_from_ending(&report.ending, &report.steps);
    assert_eq!(failure.failure_kind, Some("approval_not_given"));
    assert!(!report.run.settings.trusted);
}

const PARENT: &str = r#"
import { step, codemod } from "codemod/workflow";
export default async function main() {
  const child = await step("Child", codemod("./child"));
  return child.output;
}
"#;

const CHILD: &str = r#"
import { step, shell } from "codemod/workflow";
export default async function main() {
  const said = await step("Say", shell("echo nested"));
  return said.stdout.trim();
}
"#;

/// A local codemod nested in one's own workflow is one's own too; nested in
/// a package's, it is the package's.
#[test]
fn a_local_nested_codemod_has_its_parents_trust() {
    let own = unattended(true);
    own.bundle_file("child/workflow.ts", CHILD);
    assert_eq!(
        output(&own.start(PARENT, Value::Null)).unwrap(),
        json!("nested")
    );

    let package = unattended(false);
    package.bundle_file("child/workflow.ts", CHILD);
    let report = package.start(PARENT, Value::Null);
    let error = output(&report).unwrap_err();
    assert!(error.contains("approval required (shell)"), "{error}");
    let failure = codemod_workflow::failure_from_ending(&report.ending, &report.steps);
    assert_eq!(failure.failure_kind, Some("approval_not_given"));
}

/// Trust answers what a step runs or sends, not a manual approval.
#[test]
fn ones_own_workflow_still_waits_at_a_manual_approval() {
    let report = unattended(true).start(
        r#"
import { step, approval } from "codemod/workflow";
export default async function main() { await step(approval("Ship it?")); }
"#,
        Value::Null,
    );
    assert_eq!(
        report.ending,
        codemod_workflow::Ending::AwaitingApproval("Ship it?".into())
    );
}

/// The kinds a workflow asks approval for are read without running it, so
/// an unattended run can refuse before its first step. A step in a branch
/// may not run: it may ask, but is not always asked.
#[test]
fn the_approvals_a_workflow_needs_are_read_without_running_it() {
    let dir = tempfile::tempdir().unwrap();
    let typescript = dir.path().join("workflow.ts");
    std::fs::write(
        &typescript,
        r#"
import { step, shell, http } from "codemod/workflow";
import { pullRequest } from "codemod/git";
export default async function main(params: { notify: boolean }) {
  await step(shell`echo hi`);
  if (params.notify) {
    await step(http("https://example.com"));
  }
  await step(pullRequest({ title: "x" }));
}
"#,
    )
    .unwrap();

    let yaml = dir.path().join("workflow.yaml");
    std::fs::write(
        &yaml,
        "version: \"1\"\nnodes:\n  - id: say\n    name: Say\n    steps:\n      - name: Say\n        run: echo hi\n      - name: Maybe\n        if: params.install\n        ai:\n          prompt: hi\n",
    )
    .unwrap();

    assert_eq!(
        [
            codemod_workflow::approval_scopes(&typescript).unwrap(),
            codemod_workflow::approval_scopes(&yaml).unwrap(),
        ],
        [
            codemod_workflow::ApprovalScopes {
                asked: vec!["shell", "http", "pull-request"],
                always_asked: vec!["shell", "pull-request"],
            },
            codemod_workflow::ApprovalScopes {
                asked: vec!["shell", "agent"],
                always_asked: vec!["shell"],
            },
        ]
    );
}
