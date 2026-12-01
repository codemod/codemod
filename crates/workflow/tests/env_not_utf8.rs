//! An environment variable whose value is not UTF-8 does not stop a run:
//! the run leaves it out of what it reads (alone in this binary, as it
//! changes the process environment).

#![cfg(unix)]

mod common;

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::sync::Arc;

use codemod_workflow::events::CollectEvents;
use codemod_workflow::interaction::NonInteractive;
use codemod_workflow::{Engine, LocalStore, RunStore, Services};
use common::{output, FixtureInteraction, Harness};
use serde_json::{json, Value};

#[test]
fn a_variable_that_is_not_utf8_does_not_stop_a_run_or_its_resume() {
    std::env::set_var(
        "CODEMOD_TEST_NOT_UTF8_TOKEN",
        OsStr::from_bytes(b"\xff\xfeSENTINEL"),
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(
        r#"
import { step, shell, approval } from "codemod/workflow";
export default async function main() {
  const said = await step("Say", shell("echo hi"));
  await step(approval("go on"));
  return said.stdout.trim();
}
"#,
        Value::Null,
    );
    assert!(
        matches!(report.ending, codemod_workflow::Ending::AwaitingApproval(_)),
        "{:?}",
        report.ending
    );
    let resumed = Engine::new(
        Arc::clone(&store),
        Arc::new(CollectEvents::default()),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    )
    .resume(&report.run.id)
    .unwrap();
    std::env::remove_var("CODEMOD_TEST_NOT_UTF8_TOKEN");
    assert_eq!(output(&resumed).unwrap(), json!("hi"));
}
