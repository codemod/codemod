//! What a run reports when it ends: its output in `RunFinished` (also for
//! runs that `fail()`), and the check for uncommitted changes before the
//! first write.

mod common;

use std::process::Command;
use std::sync::{Arc, Mutex};

use codemod_workflow::events::Event;
use codemod_workflow::interaction::{Approval, Decision, Interaction, NonInteractive};
use codemod_workflow::{Ending, MemoryStore, RunStatus, StartRequest};
use common::Harness;
use serde_json::{json, Value};

fn finished(harness: &Harness) -> Event {
    harness
        .events
        .take()
        .into_iter()
        .rfind(|event| matches!(event, Event::RunFinished { .. }))
        .expect("no RunFinished")
}

const CHECK: &str = r#"
import { fail, step } from "codemod/workflow";
export default async function main() {
  const found = await step("Find", () => ["a.ts"]);
  const report = { checks: [{ id: "no-var", status: "fail", files: found }] };
  fail("1 check failed", { output: report });
}
"#;

#[test]
fn run_finished_has_the_output_and_the_step_results() {
    let harness = Harness::new();
    let report = harness.start(
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  const n = await step("Count", () => 2);
  return { n };
}
"#,
        Value::Null,
    );
    assert_eq!(report.ending, Ending::Succeeded(json!({ "n": 2 })));
    let Event::RunFinished {
        output,
        output_omitted,
        steps,
        ..
    } = finished(&harness)
    else {
        unreachable!()
    };
    assert_eq!(output, json!({ "n": 2 }));
    assert_eq!(output_omitted, None);
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].label, "Count");
    assert_eq!(steps[0].result, json!(2));
}

#[test]
fn a_dry_run_reports_its_output_too() {
    let harness = Harness::new();
    harness.dry_run("export default async function main() { return [1, 2]; }\n");
    let Event::RunFinished { output, .. } = finished(&harness) else {
        unreachable!()
    };
    assert_eq!(output, json!([1, 2]));
}

#[test]
fn fail_ends_the_run_failed_with_its_output() {
    let harness = Harness::new();
    let report = harness.start(CHECK, Value::Null);
    let expected = json!({ "checks": [{ "id": "no-var", "status": "fail", "files": ["a.ts"] }] });
    assert_eq!(
        report.ending,
        Ending::FailedWithOutput {
            error: "1 check failed".into(),
            output: expected.clone(),
            exit_code: 2,
        }
    );
    assert_eq!(report.run.status, RunStatus::Failed);
    assert_eq!(report.run.error.as_deref(), Some("1 check failed"));
    assert_eq!(report.run.output, Some(expected.clone()));
    assert_eq!(report.run.exit_code, Some(2));
    assert_eq!(report.to_json()["output"], expected);
    assert_eq!(report.to_json()["exitCode"], 2);

    let Event::RunFinished {
        status,
        error,
        output,
        ..
    } = finished(&harness)
    else {
        unreachable!()
    };
    assert_eq!(status, RunStatus::Failed);
    assert_eq!(error.as_deref(), Some("1 check failed"));
    assert_eq!(output, expected);
}

#[test]
fn fail_takes_an_exit_code_from_1_to_125() {
    let harness = Harness::new();
    let report = harness.start(
        r#"
import { fail } from "codemod/workflow";
export default async function main() { fail("no", { exitCode: 7 }); }
"#,
        Value::Null,
    );
    assert_eq!(
        report.ending,
        Ending::FailedWithOutput {
            error: "no".into(),
            output: Value::Null,
            exit_code: 7,
        }
    );

    for bad in ["0", "126", "1.5", "\"2\""] {
        let report = harness.start(
            &format!(
                "import {{ fail }} from \"codemod/workflow\";\nexport default async function main() {{ fail(\"no\", {{ exitCode: {bad} }}); }}\n"
            ),
            Value::Null,
        );
        let Ending::Failed(error) = &report.ending else {
            panic!("{bad}: {:?}", report.ending)
        };
        assert!(error.contains("exitCode"), "{bad}: {error}");
    }
}

#[test]
fn fail_inside_a_step_is_a_build_error() {
    let error = codemod_workflow::build(
        "workflow.ts",
        r#"
import { fail, step } from "codemod/workflow";
export default async function main() {
  await step("Inner", () => fail("inner", { output: 1 }));
}
"#,
    )
    .expect_err("expected a build error")
    .to_string();
    assert!(
        error.contains("uses 'fail' inside a function step"),
        "{error}"
    );
}

#[test]
fn a_failed_run_resumed_to_success_forgets_the_exit_code() {
    let harness = Harness::with(
        Arc::new(MemoryStore::default()),
        Arc::new(NonInteractive { approve_all: false }),
    );
    let report = harness.start(CHECK, Value::Null);
    assert_eq!(report.run.exit_code, Some(2));
    let resumed = harness.resume(
        &report,
        Some(&CHECK.replace(
            "fail(\"1 check failed\", { output: report });",
            "return report;",
        )),
    );
    assert_eq!(resumed.run.status, RunStatus::Succeeded);
    assert_eq!(resumed.run.exit_code, None);
}

// ------------------------------------------------- uncommitted changes ---

/// Says yes or no to the uncommitted-changes question and notes it was asked.
struct Answer {
    yes: bool,
    asked: Mutex<Vec<Approval>>,
}

impl Interaction for Answer {
    fn is_interactive(&self) -> bool {
        true
    }

    fn approve(&self, approval: &Approval) -> Decision {
        self.asked.lock().unwrap().push(approval.clone());
        match approval {
            Approval::UncommittedChanges { .. } if !self.yes => Decision::Denied,
            _ => Decision::Approved,
        }
    }
}

fn git(dir: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.email=t@t", "-c", "user.name=t"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}");
}

/// A repository with uncommitted changes to `a.ts`, the file `WRITES`
/// writes (changes to other files don't stop a step that only writes its
/// own), and an untracked file it doesn't.
fn dirty(harness: &Harness) {
    harness.write("a.ts", "var a = 0;\n");
    git(harness.target.path(), &["init", "-q"]);
    git(harness.target.path(), &["add", "."]);
    git(harness.target.path(), &["commit", "-qm", "init"]);
    harness.write("a.ts", "var a = 1;\n");
    harness.write("b.ts", "uncommitted\n");
}

fn checked_start(harness: &Harness, source: &str) -> codemod_workflow::RunReport {
    harness
        .engine
        .start(StartRequest {
            run_id: None,
            workflow: harness.workflow(source),
            target: harness.target.path().to_path_buf(),
            params: Value::Null,
            name: None,
            dry_run: false,
            test: None,
            check_uncommitted: true,
        })
        .unwrap()
}

const READS: &str = r#"
import { forEachFile, step } from "codemod/workflow";
export default async function main() {
  return await step("Read", forEachFile("*.ts", (file) => file.text.length));
}
"#;

const WRITES: &str = r#"
import { forEachFile, step } from "codemod/workflow";
export default async function main() {
  await step("Read", forEachFile("*.ts", (file) => file.text.length));
  await step("Write", forEachFile("a.ts", (file) => file.write("let a = 1;\n")));
}
"#;

/// Observe the persisted record before save_ending, as a process killed after
/// its first write would leave it. A normal failure rewrites that record.
#[test]
fn an_interrupted_clean_write_does_not_approve_a_dirty_file_on_resume() {
    use codemod_workflow::{Engine, RunRecord, RunStore};
    struct Snapshot {
        store: Arc<dyn RunStore>,
        record: Mutex<Option<RunRecord>>,
    }
    impl codemod_workflow::events::EventSink for Snapshot {
        fn emit(&self, event: Event) {
            if matches!(event, Event::StepStarted { ref label, .. } if label == "Wait") {
                *self.record.lock().unwrap() = self.store.get_run("interrupted").unwrap();
            }
        }
    }
    let h = Harness::unattended();
    h.write("clean.ts", "initial");
    dirty(&h);
    let events = Arc::new(Snapshot {
        store: h.store.clone(),
        record: Mutex::default(),
    });
    let engine = Engine::new(
        h.store.clone(),
        events.clone(),
        Arc::new(NonInteractive { approve_all: false }),
        Default::default(),
    );
    let source = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("clean.ts", file => file.write("first")));
  await step("Wait", () => { throw new Error("interrupt"); });
  await step("Last", forEachFile("a.ts", file => file.write("last")));
}
"#;
    let report = engine
        .start(StartRequest {
            run_id: Some("interrupted".into()),
            workflow: h.workflow(source),
            target: h.target.path().into(),
            params: Value::Null,
            name: None,
            dry_run: false,
            test: None,
            check_uncommitted: true,
        })
        .unwrap();
    assert_eq!(h.read("clean.ts"), "first");
    h.store
        .put_run(&events.record.lock().unwrap().take().unwrap())
        .unwrap();
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"interrupt\");", "return 1;")),
    );
    assert_eq!(h.read("a.ts"), "var a = 1;\n");
    assert!(
        matches!(resumed.ending, Ending::Failed(ref e) if e.contains("uncommitted changes")),
        "{:?}",
        resumed.ending
    );
}

#[test]
fn resumed_writes_use_the_last_committed_batch_from_the_run_store() {
    // Reopen the disk store between attempts, as the CLI does. Neither
    // checks nor an empty batch may discard another step's write record.
    let state = tempfile::tempdir().unwrap();
    let new_store = || Arc::new(butterflow_state::run_store::LocalStore::new(state.path()));
    let mut h = Harness::with(new_store(), Arc::new(NonInteractive { approve_all: false }));
    let root = h.target.path();
    h.write("a.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("a.ts", f => f.write("first")));
  await step("Wait 1", () => { throw new Error("pause 1"); });
  await step("Second", forEachFile("a.ts", f => f.write("second")));
  await step("Wait 2", () => { throw new Error("pause 2"); });
  await step("Third", forEachFile("a.ts", f => f.write("third")));
}
"#;
    let report = checked_start(&h, source);
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("pause 1")));
    assert_eq!(h.read("a.ts"), "first");
    let reopen = || {
        codemod_workflow::Engine::new(
            new_store(),
            Arc::new(codemod_workflow::events::CollectEvents::default()),
            Arc::new(NonInteractive { approve_all: false }),
            Default::default(),
        )
    };
    h.engine = reopen();
    let first_resume = source.replace("throw new Error(\"pause 1\");", "return 1;");
    let report = h.resume(&report, Some(&first_resume));
    assert!(
        matches!(report.ending, Ending::Failed(ref e) if e.contains("pause 2")),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("a.ts"), "second");
    h.engine = reopen();
    let second_resume = first_resume.replace("throw new Error(\"pause 2\");", "return 2;");
    let report = h.resume(&report, Some(&second_resume));
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("a.ts"), "third");
    assert!(report.run.settings.check_uncommitted);
}

#[cfg(unix)]
#[test]
fn a_resumed_write_does_not_accept_an_executable_bit_changed_by_the_user() {
    use std::os::unix::fs::PermissionsExt;
    let h = Harness::unattended();
    let root = h.target.path();
    h.write("a.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("a.ts", f => f.write("first")));
  await step("Wait", () => { throw new Error("pause"); });
  await step("Last", forEachFile("a.ts", f => f.write("last")));
}
"#;
    let report = checked_start(&h, source);
    let file = root.join("a.ts");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"pause\");", "return 1;")),
    );
    assert!(matches!(resumed.ending, Ending::Failed(ref e) if e.contains("a.ts")));
    assert_eq!(h.read("a.ts"), "first");
    assert_ne!(file.metadata().unwrap().permissions().mode() & 0o100, 0);
}

#[test]
fn a_legacy_clean_check_is_not_permission_to_overwrite_on_resume() {
    let state = tempfile::tempdir().unwrap();
    let h = Harness::with(
        Arc::new(butterflow_state::run_store::LocalStore::new(state.path())),
        Arc::new(NonInteractive { approve_all: false }),
    );
    let root = h.target.path();
    h.write("a.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("a.ts", f => f.write("first")));
  await step("Wait", () => { throw new Error("pause"); });
  await step("Last", forEachFile("a.ts", f => f.write("last")));
}
"#;
    let report = checked_start(&h, source);
    let mut old = h.store.get_run(&report.run.id).unwrap().unwrap();
    old.settings.check_uncommitted = false; // Saved by the old clean check.
    h.store.put_run(&old).unwrap();
    let evidence = state.path().join(&report.run.id).join("writes.json");
    let text = std::fs::read_to_string(&evidence).unwrap();
    assert!(!text.contains("a.ts") && !text.contains("first"));
    std::fs::remove_file(evidence).unwrap();
    h.write("a.ts", "user work");
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"pause\");", "return 1;")),
    );
    assert!(matches!(resumed.ending, Ending::Failed(ref e)
        if e.contains("a.ts") && e.contains("no saved file-write evidence")));
    assert_eq!(h.read("a.ts"), "user work");
    let resumed = h
        .engine
        .resume_with(
            &report.run.id,
            codemod_workflow::ResumeOptions {
                allow_dirty: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(matches!(resumed.ending, Ending::Succeeded(_)));
    assert_eq!(h.read("a.ts"), "last");
}

#[test]
fn a_batch_interrupted_before_its_final_record_fails_closed() {
    let h = Harness::unattended();
    let root = h.target.path();
    h.write(".gitignore", "a.ts\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  await step("First", () => { commitChanges([createFile("a.ts", "first")]); });
  await step("Wait", () => { throw new Error("pause"); });
  await step("Last", forEachFile("a.ts", f => f.write("last")));
}
"#;
    let report = checked_start(&h, source);
    // The disk change landed, but the process died before saving its proof.
    h.store
        .put_write_state(
            &report.run.id,
            &butterflow_state::run_store::WriteState {
                pending: true,
                ..Default::default()
            },
        )
        .unwrap();
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"pause\");", "return 1;")),
    );
    assert!(matches!(resumed.ending, Ending::Failed(ref e)
        if e.contains("did not finish recording") && e.contains("--allow-dirty")));
    assert_eq!(h.read("a.ts"), "first");
}

#[test]
fn a_run_that_only_reads_never_asks_about_uncommitted_changes() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let report = checked_start(&harness, READS);
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert!(answer.asked.lock().unwrap().is_empty());
}

#[test]
fn the_first_write_asks_about_uncommitted_changes_once() {
    let answer = Arc::new(Answer {
        yes: true,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let twice = WRITES.replace(
        "\n}\n",
        "\n  await step(\"Again\", forEachFile(\"b.ts\", (file) => file.write(\"x\\n\")));\n}\n",
    );
    let report = checked_start(&harness, &twice);
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(harness.read("a.ts"), "let a = 1;\n");
    let asked = answer.asked.lock().unwrap();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(matches!(
        &asked[0],
        Approval::UncommittedChanges {
            not_a_repository: false,
            ..
        }
    ));
}

#[test]
fn a_no_stops_the_run_before_it_writes() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer);
    dirty(&harness);
    let report = checked_start(&harness, WRITES);
    let Ending::Failed(error) = &report.ending else {
        panic!("{:?}", report.ending)
    };
    assert!(error.contains("uncommitted changes"), "{error}");
    assert!(error.contains("--allow-dirty"), "{error}");
    assert_eq!(harness.read("a.ts"), "var a = 1;\n");
}

#[test]
fn an_editor_save_during_approval_is_not_overwritten() {
    struct Save(std::path::PathBuf);
    impl Interaction for Save {
        fn is_interactive(&self) -> bool {
            true
        }
        fn approve(&self, approval: &Approval) -> Decision {
            assert!(matches!(approval, Approval::UncommittedChanges { .. }));
            std::fs::write(&self.0, "saved while asking").unwrap();
            Decision::Approved
        }
    }
    let mut h = Harness::new();
    dirty(&h);
    h.engine = codemod_workflow::Engine::new(
        h.store.clone(),
        h.events.clone(),
        Arc::new(Save(h.target.path().join("a.ts"))),
        Default::default(),
    );
    let report = checked_start(&h, WRITES);
    assert_eq!(h.read("a.ts"), "saved while asking");
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("changed on disk")));
}

#[test]
fn unattended_runs_never_write_over_uncommitted_changes() {
    let harness = Harness::with(
        Arc::new(MemoryStore::default()),
        Arc::new(NonInteractive { approve_all: true }),
    );
    dirty(&harness);
    let report = checked_start(&harness, WRITES);
    assert!(
        matches!(report.ending, Ending::Failed(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(harness.read("a.ts"), "var a = 1;\n");
}

#[test]
fn unknown_git_status_keeps_the_check_pending() {
    let harness = Harness::new();
    dirty(&harness);
    let index = harness.target.path().join(".git/index");
    let original = std::fs::read(&index).unwrap();
    std::fs::write(&index, b"invalid index").unwrap();

    let reads = checked_start(&harness, READS);
    assert!(matches!(reads.ending, Ending::Succeeded(_)));
    let report = checked_start(&harness, WRITES);
    let Ending::Failed(error) = &report.ending else {
        panic!("{:?}", report.ending);
    };
    assert!(error.contains("Could not determine Git status"), "{error}");
    assert!(report.run.settings.check_uncommitted);
    assert_eq!(harness.read("a.ts"), "var a = 1;\n");

    std::fs::write(&index, original).unwrap();
    git(harness.target.path(), &["add", "."]);
    git(harness.target.path(), &["commit", "-qm", "repair"]);
    let resumed = harness.resume(&report, None);
    assert!(matches!(resumed.ending, Ending::Succeeded(_)));
    assert_eq!(harness.read("a.ts"), "let a = 1;\n");
}

#[test]
fn a_clean_tree_is_written_without_asking() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    std::fs::remove_file(harness.target.path().join("b.ts")).unwrap();
    harness.write("a.ts", "var a = 0;\n");
    let report = checked_start(&harness, WRITES);
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert!(answer.asked.lock().unwrap().is_empty());
}

#[test]
fn a_git_step_without_managed_git_is_not_a_write() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let report = checked_start(
        &harness,
        r#"
import { step } from "codemod/workflow";
import { branch, commit } from "codemod/git";
export default async function main() {
  await step(branch("codemod/x"));
  await step(commit("nothing"));
  return "read only";
}
"#,
    );
    assert_eq!(report.ending, Ending::Succeeded(json!("read only")));
    assert!(answer.asked.lock().unwrap().is_empty());
}

#[test]
fn a_resumed_run_that_never_wrote_checks_again() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let report = checked_start(&harness, WRITES);
    assert!(matches!(report.ending, Ending::Failed(_)));
    assert!(report.run.settings.check_uncommitted);

    // Still dirty: the resume stops at the same place, and writes nothing.
    let resumed = harness.resume(&report, None);
    let Ending::Failed(error) = &resumed.ending else {
        panic!("{:?}", resumed.ending)
    };
    assert!(error.contains("uncommitted changes"), "{error}");
    assert_eq!(harness.read("a.ts"), "var a = 1;\n");
    assert_eq!(answer.asked.lock().unwrap().len(), 2);

    // Committed: this write is safe, but nobody approved future dirty writes.
    git(harness.target.path(), &["add", "."]);
    git(harness.target.path(), &["commit", "-qm", "b"]);
    let resumed = harness.resume(&report, None);
    assert!(
        matches!(resumed.ending, Ending::Succeeded(_)),
        "{:?}",
        resumed.ending
    );
    assert_eq!(harness.read("a.ts"), "let a = 1;\n");
    assert!(resumed.run.settings.check_uncommitted);
}

#[test]
fn a_resumed_run_with_explicit_approval_is_not_checked_again() {
    let answer = Arc::new(Answer {
        yes: true,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let failing = WRITES.replace(
        "\n}\n",
        "\n  await step(\"Check\", () => { throw new Error(\"not yet\"); });\n}\n",
    );
    let report = checked_start(&harness, &failing);
    assert!(matches!(report.ending, Ending::Failed(_)));
    assert_eq!(harness.read("a.ts"), "let a = 1;\n");
    assert!(!report.run.settings.check_uncommitted);

    let resumed = harness.resume(
        &report,
        Some(&failing.replace("throw new Error(\"not yet\");", "return 1;")),
    );
    assert!(
        matches!(resumed.ending, Ending::Succeeded(_)),
        "{:?}",
        resumed.ending
    );
    assert_eq!(answer.asked.lock().unwrap().len(), 1);
}

#[test]
fn resuming_with_allow_dirty_skips_the_check() {
    let answer = Arc::new(Answer {
        yes: false,
        asked: Mutex::default(),
    });
    let harness = Harness::with(Arc::new(MemoryStore::default()), answer.clone());
    dirty(&harness);
    let report = checked_start(&harness, WRITES);
    assert!(matches!(report.ending, Ending::Failed(_)));
    let resumed = harness
        .engine
        .resume_with(
            &report.run.id,
            codemod_workflow::ResumeOptions {
                allow_dirty: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(
        matches!(resumed.ending, Ending::Succeeded(_)),
        "{:?}",
        resumed.ending
    );
    assert_eq!(answer.asked.lock().unwrap().len(), 1);
    assert!(!resumed.run.settings.check_uncommitted);
}

/// A run that finished with files failed is stored as its process exits:
/// succeeded (every version reads that), with exit code 2. One whose files
/// all went through, or that stopped early in a test, has none.
#[test]
fn a_run_that_finished_with_failed_files_is_stored_with_exit_code_2() {
    const PICKY: &str = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main({ params }) {
  await step("Picky", forEachFile("src/*.ts", (file) => {
    if (params.picky && file.path.endsWith("b.ts")) throw new Error("no");
    file.write("done\n");
  }));
  return "over";
}
"#;
    for picky in [true, false] {
        let harness = Harness::new();
        harness.write("src/a.ts", "a\n");
        harness.write("src/b.ts", "b\n");
        let report = harness.start(PICKY, json!({ "picky": picky }));
        assert!(matches!(report.ending, Ending::Succeeded(_)), "{picky}");
        assert_eq!(report.failed_files(), usize::from(picky));
        let expected = picky.then_some(2);
        assert_eq!(report.run.status, RunStatus::Succeeded);
        assert_eq!(report.run.exit_code, expected, "{picky}");
        assert_eq!(report.to_json()["exitCode"], json!(expected), "{picky}");
        assert_eq!(report.to_json()["status"], "succeeded");
        let stored = harness
            .engine
            .store()
            .get_run(&report.run.id)
            .unwrap()
            .unwrap();
        assert_eq!(stored.status, RunStatus::Succeeded);
        assert_eq!(stored.exit_code, expected, "{picky}");
        assert_eq!(stored.is_partial(0), picky);
        let Event::RunFinished {
            status,
            failed_files,
            ..
        } = finished(&harness)
        else {
            unreachable!()
        };
        assert_eq!(status, RunStatus::Succeeded);
        assert_eq!(failed_files, usize::from(picky));
        // Finished either way: there is nothing to resume.
        assert!(matches!(
            harness.engine.resume(&report.run.id),
            Err(codemod_workflow::EngineError::AlreadyFinished(_))
        ));
    }
}

#[test]
fn later_steps_accept_only_the_bytes_the_run_itself_wrote() {
    struct Editor(std::path::PathBuf);
    impl codemod_workflow::events::EventSink for Editor {
        fn emit(&self, event: Event) {
            if matches!(event, Event::StepStarted { ref label, .. } if label == "Save") {
                std::fs::write(&self.0, "user work").unwrap();
            }
        }
    }
    for saved in ["a.ts", "b.ts", "generated.ts"] {
        let mut h = Harness::unattended();
        let root = h.target.path();
        h.write("a.ts", "initial");
        h.write("b.ts", "initial");
        h.write(".gitignore", "generated.ts\n");
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        if saved != "generated.ts" {
            h.write("unrelated", "untracked");
        }
        h.engine = codemod_workflow::Engine::new(
            h.store.clone(),
            Arc::new(Editor(root.join(saved))),
            Arc::new(NonInteractive { approve_all: false }),
            Default::default(),
        );
        let source = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  await step("Create", () => { commitChanges([createFile("generated.ts", "generated")]); });
  await step("First", forEachFile("a.ts", f => f.write("first")));
  await step("Again", forEachFile("a.ts", f => f.write("second")));
  await step("Save", () => 1);
  await step("Last", forEachFile("saved.ts", f => f.write("last")));
}
"#;
        let report = checked_start(&h, &source.replace("saved.ts", saved));
        assert_eq!(h.read(saved), "user work", "{:?}", report.ending);
        assert!(
            matches!(report.ending, Ending::Failed(ref e) if e.contains("uncommitted changes"))
        );
    }
}

#[test]
fn a_dirty_file_inside_a_gitlink_or_untracked_repository_is_protected() {
    for tracked in [true, false] {
        let h = Harness::unattended();
        let root = h.target.path();
        let lib = root.join("lib");
        git(root, &["init", "-q"]);
        h.write("lib/a.ts", "initial");
        git(&lib, &["init", "-q"]);
        git(&lib, &["add", "."]);
        git(&lib, &["commit", "-qm", "initial"]);
        if tracked {
            git(root, &["add", "lib"]);
            git(root, &["commit", "-qm", "gitlink"]);
        }
        h.write("lib/a.ts", "user work");
        let report = checked_start(&h, &WRITES.replace("\"a.ts\"", "\"lib/a.ts\""));
        assert_eq!(h.read("lib/a.ts"), "user work", "tracked: {tracked}");
        assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/a.ts")));
    }
}

#[test]
fn one_batch_checks_each_worktree_even_above_the_repo_root() {
    let h = Harness::unattended();
    let root = h.target.path();
    h.write("first/a.ts", "initial");
    let repo = root.join("first");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-qm", "initial"]);
    git(&repo, &["worktree", "add", "-q", "--detach", "../linked"]);
    h.write("linked/a.ts", "user work");
    let source = WRITES.replace("\"a.ts\"", "\"*/a.ts\"");
    let report = checked_start(&h, &source);
    assert!(
        matches!(report.ending, Ending::Failed(ref e) if e.contains("(linked/a.ts)")),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("first/a.ts"), "initial");
    assert_eq!(h.read("linked/a.ts"), "user work");
    h.write("linked/a.ts", "initial");
    let report = checked_start(&h, &source);
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("linked/a.ts"), "let a = 1;\n");
}

#[test]
fn only_ignored_files_in_otherwise_clean_repos_keep_the_generated_file_exception() {
    for (ignored, unrelated) in [(true, false), (true, true), (false, false), (false, true)] {
        let h = Harness::unattended();
        let root = h.target.path();
        git(root, &["init", "-q"]);
        let name = "å file.ts";
        h.write(".gitignore", if ignored { name } else { "other" });
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        h.write(name, "user work");
        if unrelated {
            h.write("unrelated", "extra");
        }
        let report = checked_start(&h, &WRITES.replace("a.ts", name));
        if ignored && !unrelated {
            assert_eq!(h.read(name), "let a = 1;\n", "{:?}", report.ending);
            assert!(matches!(report.ending, Ending::Succeeded(_)));
        } else {
            assert_eq!(h.read(name), "user work");
            assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains(name)));
        }
    }
}

#[test]
fn changing_gitignore_cannot_turn_untracked_work_into_a_generated_input() {
    let h = Harness::unattended();
    let root = h.target.path();
    git(root, &["init", "-q"]);
    h.write(".gitignore", "other\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    h.write("generated.txt", "user work");
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Ignore", forEachFile(".gitignore", f => f.write("generated.txt\n")));
  await step("Rewrite", forEachFile("generated.txt", f => f.write("new")));
}
"#,
    );
    assert_eq!(h.read("generated.txt"), "user work");
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("generated.txt")));
}

#[test]
fn creating_a_self_ignored_gitignore_cannot_hide_untracked_work() {
    let h = Harness::unattended();
    let root = h.target.path();
    git(root, &["init", "-q"]);
    h.write("tracked.txt", "initial");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    h.write("generated.txt", "user work");
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  await step("Ignore", () => { commitChanges([createFile(".gitignore", ".gitignore\ngenerated.txt\n")]); });
  await step("Rewrite", forEachFile("generated.txt", f => f.write("new")));
}
"#,
    );
    assert_eq!(h.read("generated.txt"), "user work");
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("generated.txt")));
}

#[test]
fn resume_cannot_assume_an_ignored_output_is_still_ours() {
    let h = Harness::unattended();
    let root = h.target.path();
    git(root, &["init", "-q"]);
    h.write(".gitignore", "generated.txt\n");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  await step("Generate", () => { commitChanges([createFile("generated.txt", "first")]); });
  await step("Wait", () => { throw new Error("pause"); });
  await step("Rewrite", forEachFile("generated.txt", f => f.write("last")));
}
"#;
    let report = checked_start(&h, source);
    assert_eq!(h.read("generated.txt"), "first");
    h.write("generated.txt", "user work");
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"pause\");", "return 1;")),
    );
    assert_eq!(h.read("generated.txt"), "user work");
    assert!(matches!(resumed.ending, Ending::Failed(ref e) if e.contains("generated.txt")));
}

#[test]
fn staged_and_assume_unchanged_files_are_protected() {
    for kind in ["staged", "assume-unchanged"] {
        let h = Harness::unattended();
        let root = h.target.path();
        git(root, &["init", "-q"]);
        let name = "å file.ts";
        if kind == "assume-unchanged" {
            h.write(name, "initial");
            git(root, &["add", "."]);
            git(root, &["commit", "-qm", "initial"]);
            git(root, &["update-index", "--assume-unchanged", name]);
        }
        h.write(name, "user work");
        if kind == "staged" {
            git(root, &["add", name]);
        }
        let report = checked_start(&h, &WRITES.replace("a.ts", name));
        assert_eq!(h.read(name), "user work", "{kind}");
        assert!(
            matches!(report.ending, Ending::Failed(ref e) if e.contains(name)),
            "{kind}: {:?}",
            report.ending
        );
    }
}
