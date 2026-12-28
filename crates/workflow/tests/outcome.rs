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

#[cfg(unix)]
#[test]
fn later_commands_and_callbacks_can_write_the_runs_own_outputs() {
    for concurrency in [1, 2, 8] {
        let h = Harness::new();
        let root = h.target.path();
        h.write("a.txt", "initial");
        for i in 0..16 {
            h.write(&format!("file-{i}.txt"), "initial");
        }
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        let source = r#"
import { step, shell, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Shell 1", shell("printf shell > a.txt"));
  await step("Shell 2", shell("printf second >> a.txt"));
  await step("Edit", forEachFile({ include: "*.txt", concurrency: JOBS }, f => f.write(f.text + "-last")));
}
"#;
        let report = checked_start(&h, &source.replace("JOBS", &concurrency.to_string()));
        assert!(
            matches!(report.ending, Ending::Succeeded(_)),
            "{:?}",
            report.ending
        );
        assert_eq!(h.read("a.txt"), "shellsecond-last");
        assert_eq!(h.read("file-15.txt"), "initial-last");
    }
}

#[test]
fn a_clean_snapshot_survives_reopening_the_run_store_twice() {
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
    assert_eq!(report.run.settings.dirty_paths, Some(Default::default()));
}

#[test]
fn a_legacy_record_with_a_passed_check_can_resume() {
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
    old.settings.check_uncommitted = false;
    old.settings.dirty_paths = None;
    h.store.put_run(&old).unwrap();
    let resumed = h.resume(
        &report,
        Some(&source.replace("throw new Error(\"pause\");", "return 1;")),
    );
    assert!(matches!(resumed.ending, Ending::Succeeded(_)));
    assert_eq!(h.read("a.ts"), "last");
}

#[cfg(unix)]
#[test]
fn a_later_write_refuses_initial_dirty_paths_until_they_are_saved_or_stashed() {
    for stash in [false, true] {
        let h = Harness::new();
        let root = h.target.path();
        h.write("a.txt", "initial");
        h.write("b.txt", "initial");
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        h.write("a.txt", "user work");
        let report = checked_start(
            &h,
            r#"
import { step, forEachFile, shell } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("b.txt", f => f.write("first")));
  await step("Last", forEachFile("a.txt", f => f.write("last")));
  await step("Shell", shell("printf shell >> a.txt"));
}
"#,
        );
        assert_eq!(h.read("b.txt"), "first");
        assert_eq!(h.read("a.txt"), "user work");
        assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("a.txt")));
        assert_eq!(
            report.run.settings.dirty_paths,
            Some(["a.txt".to_owned()].into())
        );
        if stash {
            git(root, &["stash", "push", "--", "a.txt"]);
        } else {
            git(root, &["commit", "-qm", "save user work", "--", "a.txt"]);
        }
        let report = h.resume(&report, None);
        assert!(
            matches!(report.ending, Ending::Succeeded(_)),
            "{:?}",
            report.ending
        );
        assert_eq!(h.read("a.txt"), "lastshell");
        assert_eq!(report.run.settings.dirty_paths, Some(Default::default()));
    }
}

#[cfg(unix)]
#[test]
fn a_scoped_write_does_not_clear_the_snapshot_for_a_later_shell() {
    let h = Harness::new();
    dirty(&h);
    git(h.target.path(), &["add", "b.ts"]);
    git(h.target.path(), &["commit", "-qm", "add b", "--", "b.ts"]);
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile, shell } from "codemod/workflow";
export default async function main() {
  await step("First", forEachFile("b.ts", f => f.write("first")));
  await step("Shell", shell("printf unwanted > a.ts"));
}
"#,
    );
    assert_eq!(h.read("b.ts"), "first");
    assert_eq!(h.read("a.ts"), "var a = 1;\n");
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("a.ts")));
}

#[test]
fn a_pause_before_the_first_write_does_not_save_a_snapshot() {
    let h = Harness::new();
    let root = h.target.path();
    h.write("a.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile, approval } from "codemod/workflow";
export default async function main() {
  await step(approval("Continue?"));
  await step("Write", forEachFile("a.ts", f => f.write("last")));
}
"#,
    );
    assert!(matches!(report.ending, Ending::AwaitingApproval(_)));
    assert!(report.run.settings.dirty_paths.is_none());
    h.write("a.ts", "editor");
    let approver = Harness::with(
        h.store.clone(),
        Arc::new(NonInteractive { approve_all: true }),
    );
    let resumed = approver.engine.resume(&report.run.id).unwrap();
    assert!(matches!(resumed.ending, Ending::Failed(ref e) if e.contains("a.ts")));
    assert_eq!(h.read("a.ts"), "editor");
    assert!(resumed.run.settings.dirty_paths.is_none());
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

fn nested_checkout(h: &Harness, kind: &str) {
    let upstream = tempfile::tempdir().unwrap();
    common::write(upstream.path(), "a.ts", "initial");
    common::write(upstream.path(), "b.ts", "initial");
    git(upstream.path(), &["init", "-q"]);
    git(upstream.path(), &["add", "."]);
    git(upstream.path(), &["commit", "-qm", "initial"]);

    let root = h.target.path();
    h.write("outer.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    let source = upstream.path().to_str().unwrap();
    match kind {
        "clone" => git(root, &["clone", "-q", source, "lib"]),
        // Keep the main worktree alive for as long as its linked checkout.
        "linked" => {
            git(root, &["clone", "-q", source, ".backing"]);
            common::write(root, ".git/info/exclude", "/.backing/\n");
            git(
                &root.join(".backing"),
                &["worktree", "add", "--detach", "../lib"],
            );
        }
        "submodule" => {
            git(
                root,
                &[
                    "-c",
                    "protocol.file.allow=always",
                    "submodule",
                    "add",
                    "-q",
                    source,
                    "lib",
                ],
            );
            git(root, &["commit", "-qm", "add lib"]);
        }
        _ => unreachable!(),
    }
}

#[test]
fn saving_or_stashing_nested_work_allows_the_refused_step_to_resume() {
    for kind in ["clone", "linked", "submodule"] {
        for stash in [true, false] {
            let h = Harness::unattended();
            nested_checkout(&h, kind);
            h.write("lib/a.ts", "user work");
            let report = checked_start(
                &h,
                r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { deleteFile } from "codemod/files";
export default async function main() {
  await step("Outer", forEachFile("outer.ts", f => f.write("first")));
  await step("Inner", () => { commitChanges([deleteFile("lib/a.ts")]); });
}
"#,
            );
            assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/a.ts")));
            assert_eq!(h.read("outer.ts"), "first");
            assert_eq!(h.read("lib/a.ts"), "user work");
            let lib = h.target.path().join("lib");
            if stash {
                git(&lib, &["stash", "push", "--", "a.ts"]);
            } else {
                git(&lib, &["commit", "-qm", "save user work", "--", "a.ts"]);
            }
            let resumed = h.resume(&report, None);
            assert!(
                matches!(resumed.ending, Ending::Succeeded(_)),
                "{kind}, stash={stash}: {:?}",
                resumed.ending
            );
            assert!(!h.exists("lib/a.ts"));
            assert_eq!(resumed.run.settings.dirty_paths, Some(Default::default()));
        }
    }
}

#[test]
fn partially_cleaning_a_nested_checkout_only_unblocks_the_saved_file() {
    let h = Harness::unattended();
    nested_checkout(&h, "clone");
    h.write("lib/a.ts", "user a");
    h.write("lib/b.ts", "user b");
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Outer", forEachFile("outer.ts", f => f.write("first")));
  await step("A", forEachFile("lib/a.ts", f => f.write("new a")));
  await step("B", forEachFile("lib/b.ts", f => f.write("new b")));
}
"#,
    );
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/a.ts")));
    let lib = h.target.path().join("lib");
    git(&lib, &["stash", "push", "--", "a.ts"]);
    let report = h.resume(&report, None);
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/b.ts")));
    assert_eq!(h.read("lib/a.ts"), "new a");
    assert_eq!(h.read("lib/b.ts"), "user b");
    assert_eq!(
        report.run.settings.dirty_paths,
        Some(["lib/b.ts".to_owned()].into())
    );

    git(&lib, &["commit", "-qm", "save b", "--", "b.ts"]);
    let report = h.resume(&report, None);
    assert!(
        matches!(report.ending, Ending::Succeeded(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("lib/a.ts"), "new a");
    assert_eq!(h.read("lib/b.ts"), "new b");
    assert_eq!(report.run.settings.dirty_paths, Some(Default::default()));
}

#[cfg(unix)]
#[test]
fn a_clean_nested_clone_allows_a_file_edit_but_blocks_a_whole_target_step() {
    let h = Harness::new();
    nested_checkout(&h, "clone");
    let root = h.target.path();
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile, shell } from "codemod/workflow";
export default async function main() {
  await step("Edit", forEachFile("lib/a.ts", f => f.write("new")));
  await step("Shell", shell("mv lib replaced"));
}
"#,
    );
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("(lib/)")));
    assert_eq!(h.read("lib/a.ts"), "new");
    assert!(root.join("lib/.git").is_dir());
    assert!(!root.join("replaced").exists());
    assert_eq!(
        report.run.settings.dirty_paths,
        Some(["lib/".to_owned()].into())
    );
}

#[test]
fn a_nested_status_never_hides_an_explicit_outer_dirty_file() {
    for staged in [false, true] {
        let h = Harness::unattended();
        let root = h.target.path();
        h.write("lib/a.ts", "initial outer");
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        let lib = root.join("lib");
        git(&lib, &["init", "-q"]);
        h.write("lib/a.ts", "user work");
        git(&lib, &["add", "."]);
        git(&lib, &["commit", "-qm", "saved only inside"]);
        h.write("lib/b.ts", "dirty inside");
        if staged {
            git(root, &["add", "lib/a.ts"]);
        }
        let report = checked_start(
            &h,
            r#"
import { step, commitChanges } from "codemod/workflow";
import { deleteFile } from "codemod/files";
export default async function main() {
  await step("Delete", () => { commitChanges([deleteFile("lib/a.ts")]); });
}
"#,
        );
        assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/a.ts")));
        assert_eq!(h.read("lib/a.ts"), "user work");
    }
}

#[test]
fn an_unreadable_nested_repository_blocks_its_whole_directory_only() {
    let h = Harness::unattended();
    let root = h.target.path();
    h.write("clean.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    h.write("lib/old.ts", "user work");
    git(&root.join("lib"), &["init", "-q"]);
    std::fs::remove_file(root.join("lib/.git/HEAD")).unwrap();
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  await step("Outer", forEachFile("clean.ts", f => f.write("first")));
  await step("Nested", () => { commitChanges([createFile("lib/new.ts", "new")]); });
}
"#,
    );
    assert_eq!(h.read("clean.ts"), "first");
    assert_eq!(h.read("lib/old.ts"), "user work");
    assert!(!h.exists("lib/new.ts"));
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("lib/new.ts")));
    assert_eq!(
        report.run.settings.dirty_paths,
        Some(["lib".to_owned(), "lib/old.ts".to_owned()].into())
    );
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
fn a_resume_keeps_initial_user_work_hidden_by_a_new_ignore_rule() {
    let h = Harness::new();
    let root = h.target.path();
    h.write(".gitignore", "other\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);
    h.write("new.txt", "user work");
    let report = checked_start(
        &h,
        r#"
import { step, approval, forEachFile, commitChanges } from "codemod/workflow";
import { deleteFile } from "codemod/files";
export default async function main() {
  await step("Ignore", forEachFile(".gitignore", f => f.write("new.txt\n")));
  await step(approval("Continue?"));
  await step("Delete", () => { commitChanges([deleteFile("new.txt")]); });
}
"#,
    );
    assert!(matches!(report.ending, Ending::AwaitingApproval(_)));
    assert_eq!(
        report.run.settings.dirty_paths,
        Some(["new.txt".to_owned()].into())
    );
    let approver = Harness::with(
        h.store.clone(),
        Arc::new(NonInteractive { approve_all: true }),
    );
    let resumed = approver.engine.resume(&report.run.id).unwrap();
    assert!(matches!(resumed.ending, Ending::Failed(ref e) if e.contains("new.txt")));
    assert_eq!(h.read("new.txt"), "user work");
}

#[test]
fn a_resume_drops_a_stashed_new_file_or_a_committed_change() {
    for cleanup in ["stash-new", "commit-new", "commit-delete"] {
        let h = Harness::unattended();
        let root = h.target.path();
        h.write("outer.ts", "initial");
        if cleanup == "commit-delete" {
            h.write("a.ts", "initial");
        }
        git(root, &["init", "-q"]);
        git(root, &["add", "."]);
        git(root, &["commit", "-qm", "initial"]);
        if cleanup == "commit-delete" {
            git(root, &["rm", "--", "a.ts"]);
        } else {
            h.write("a.ts", "user work");
        }
        let report = checked_start(
            &h,
            r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { files, createFile, deleteFile } from "codemod/files";
export default async function main() {
  await step("Outer", forEachFile("outer.ts", f => f.write("first")));
  await step("Edit", () => { commitChanges([files.exists("a.ts") ? deleteFile("a.ts") : createFile("a.ts", "new")]); });
}
"#,
        );
        assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("a.ts")));
        if cleanup == "stash-new" {
            git(
                root,
                &["stash", "push", "--include-untracked", "--", "a.ts"],
            );
        } else {
            if cleanup == "commit-new" {
                git(root, &["add", "--", "a.ts"]);
            }
            git(root, &["commit", "-qm", "save user change", "--", "a.ts"]);
        }
        let resumed = h.resume(&report, None);
        assert!(
            matches!(resumed.ending, Ending::Succeeded(_)),
            "{cleanup}: {:?}",
            resumed.ending
        );
        assert_eq!(resumed.run.settings.dirty_paths, Some(Default::default()));
        if cleanup == "commit-new" {
            assert!(!h.exists("a.ts"));
        } else {
            assert_eq!(h.read("a.ts"), "new");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_large_saved_snapshot_does_not_exceed_the_git_argument_limit_on_resume() {
    let h = Harness::unattended();
    let root = h.target.path();
    h.write("outer.ts", "initial");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "initial"]);

    const COUNT: usize = 20_000;
    let suffix = "long".repeat(30);
    std::fs::create_dir(root.join("items")).unwrap();
    for i in 0..COUNT {
        // Over 2 MB of pathspecs, above the usual Linux ARG_MAX.
        std::fs::write(root.join(format!("items/{i:05}-{suffix}.ts")), "user work").unwrap();
    }
    let report = checked_start(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Outer", forEachFile("outer.ts", f => f.write("first")));
  await step("Edit", forEachFile("items/00000-*.ts", f => f.write("new")));
}
"#,
    );
    assert!(matches!(report.ending, Ending::Failed(ref e) if e.contains("items/00000-")));
    assert_eq!(
        report
            .run
            .settings
            .dirty_paths
            .as_ref()
            .map(|paths| paths.len()),
        Some(COUNT)
    );

    git(root, &["add", "--", "items"]);
    git(root, &["commit", "-qm", "save items", "--", "items"]);
    let resumed = h.resume(&report, None);
    assert!(
        matches!(resumed.ending, Ending::Succeeded(_)),
        "{:?}",
        resumed.ending
    );
    assert_eq!(h.read(&format!("items/00000-{suffix}.ts")), "new");
    assert_eq!(resumed.run.settings.dirty_paths, Some(Default::default()));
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
