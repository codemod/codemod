//! Runs whose body another host (Node.js) runs: the engine side of it.

mod common;

use std::sync::Arc;

use codemod_workflow::interaction::NonInteractive;
use codemod_workflow::{
    Ending, MemoryStore, OpenRequest, RunStatus, RunStore, StepRecord, StepStatus, TestPlan,
};
use common::Harness;
use serde_json::{json, Value};

fn open(h: &Harness, test: Option<TestPlan>) -> codemod_workflow::HostedRun {
    h.bundle_file("workflow.ts", "export default async function main() {}\n");
    h.engine
        .open(OpenRequest {
            workflow: h.bundle.path().join("workflow.ts"),
            target: h.target.path().to_path_buf(),
            params: json!({ "to": "new" }),
            name: None,
            dry_run: false,
            test,
            callbacks: Default::default(),
        })
        .unwrap()
}

fn succeeded(position: u64, label: &str, result: Value) -> StepRecord {
    serde_json::from_value(json!({
        "position": position,
        "label": label,
        "key": "{}",
        "status": "succeeded",
        "result": result,
    }))
    .unwrap()
}

#[test]
fn a_hosted_run_selects_commits_and_records_steps() {
    let h = Harness::new();
    h.write("src/a.ts", "old\n");
    h.write("src/b.js", "old\n");
    let run = open(&h, None);
    assert_eq!(run.params(), &json!({ "to": "new" }));

    let (language, files) = run
        .select_files(json!({ "include": ["**/*.ts"], "exclude": [] }))
        .unwrap();
    assert_eq!(language, None);
    assert_eq!(files, vec![("src/a.ts".to_string(), "old\n".to_string())]);

    let committed = run
        .commit_files(
            0,
            "Rewrite".into(),
            json!([
                { "path": "src/a.ts", "original": "old\n", "effects": [
                    { "op": "write", "text": "new\n" },
                    { "op": "rename", "to": "src/a.mts" },
                ] },
                { "path": "src/b.js", "original": "old\n", "effects": [{ "op": "rename", "to": "../escape.js" }] },
            ]),
            vec![],
        )
        .unwrap();
    assert_eq!(
        committed["changes"]["renamed"],
        json!([{ "from": "src/a.ts", "to": "src/a.mts" }])
    );
    assert_eq!(committed["failures"][0]["path"], json!("src/b.js"));
    assert_eq!(h.read("src/a.mts"), "new\n");
    assert!(!h.exists("src/a.ts"));

    run.record(&succeeded(0, "Rewrite", committed.clone()), 5)
        .unwrap();
    let report = run
        .finish(Some(Ending::Succeeded(json!({ "done": true }))))
        .unwrap();
    assert_eq!(report.run.status, RunStatus::Succeeded);
    assert_eq!(report.steps.len(), 1);
    assert_eq!(report.steps[0].status, StepStatus::Succeeded);
    assert!(run.finish(Some(Ending::Canceled)).is_err());
    // Nothing more happens in a finished run.
    assert!(run.record(&succeeded(1, "Late", json!(null)), 0).is_err());
    assert!(run
        .run_task(&json!({ "position": 1, "label": "Late", "task": { "kind": "shell", "command": "true" } }).to_string())
        .is_err());
}

#[test]
fn a_hosted_run_runs_host_tasks() {
    let h = Harness::new();
    let run = open(&h, None);
    let outcome = run
        .run_task(
            &json!({
                "position": 0,
                "label": "Echo",
                "task": { "kind": "shell", "command": "echo hosted" },
            })
            .to_string(),
        )
        .unwrap();
    let outcome: Value = serde_json::from_str(&outcome).unwrap();
    assert_eq!(
        outcome["result"]["stdout"].as_str().unwrap().trim(),
        "hosted"
    );

    let error = run
        .run_task(
            &json!({ "position": 1, "label": "Nope", "task": { "kind": "nope" } }).to_string(),
        )
        .unwrap_err();
    assert!(error.contains("unknown task kind 'nope'"), "{error}");
}

#[test]
fn a_hosted_test_run_that_reached_its_until_step_ends_as_stopped() {
    let h = Harness::new();
    let run = open(
        &h,
        Some(TestPlan {
            until: Some("First".into()),
            given: Default::default(),
        }),
    );
    assert_eq!(run.test_plan().unwrap().until.as_deref(), Some("First"));
    run.stop();
    let report = run.finish(None).unwrap();
    assert_eq!(report.ending, Ending::Stopped("First".into()));
    assert_eq!(report.run.status, RunStatus::Succeeded);
}

/// A Node.js process outlives its runs: when a run finishes, the Rust
/// workspace kept across its steps is let go, and a provider still alive
/// then doesn't keep its workspace when it is dropped.
#[test]
fn a_finished_hosted_run_keeps_no_rust_workspace() {
    use language_core::SemanticProvider;
    let h = Harness::new();
    h.write(
        "Cargo.toml",
        "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    h.write("src/lib.rs", "pub fn vat(net: u32) -> u32 { net / 5 }\n");
    let root = h.target.path().canonicalize().unwrap();
    let provider = language_rust::RaSemanticProvider::workspace_scope(root.clone());
    provider
        .find_references(
            &root.join("src/lib.rs"),
            language_core::ByteRange::new(7, 10),
        )
        .unwrap();
    let run = open(&h, None);
    run.finish(Some(Ending::Succeeded(Value::Null))).unwrap();
    drop(provider);
    assert_eq!(language_rust::kept_workspaces(), 0);
}

#[test]
fn resuming_a_hosted_run_returns_its_history() {
    let h = Harness::new();
    let run = open(&h, None);
    run.record(&succeeded(0, "One", json!(1)), 0).unwrap();
    let report = run
        .finish(Some(Ending::Failed("later step failed".into())))
        .unwrap();
    assert_eq!(report.run.status, RunStatus::Failed);

    let resumed = h.engine.open_resumed(&report.run.id).unwrap();
    assert_eq!(resumed.history().len(), 1);
    assert_eq!(resumed.history()[0].label, "One");
}

#[test]
fn a_file_changed_since_it_was_read_is_not_overwritten() {
    let h = Harness::new();
    h.write("a.txt", "two\n");
    let run = open(&h, None);
    // The callback saw "one": another step has rewritten the file since.
    let error = run
        .commit_files(
            0,
            "Edit".into(),
            json!([{ "path": "a.txt", "original": "one\n", "effects": [{ "op": "write", "text": "three\n" }] }]),
            vec![],
        )
        .unwrap_err();
    assert!(
        error.contains("changed on disk while this step ran"),
        "{error}"
    );
    assert_eq!(h.read("a.txt"), "two\n");
}

#[test]
fn a_dry_run_conflict_names_the_other_step_not_the_disk() {
    let h = Harness::new();
    h.write("a.js", "console.log(\"a\")\n");
    h.bundle_file("workflow.ts", "export default async function main() {}\n");
    let run = h
        .engine
        .open(OpenRequest {
            workflow: h.bundle.path().join("workflow.ts"),
            target: h.target.path().to_path_buf(),
            params: json!({}),
            name: None,
            dry_run: true,
            test: None,
            callbacks: Default::default(),
        })
        .unwrap();
    let edit = |position: u64, label: &str, text: &str| {
        run.commit_files(
            position,
            label.into(),
            json!([{ "path": "a.js", "original": "console.log(\"a\")\n", "effects": [{ "op": "write", "text": text }] }]),
            vec![],
        )
    };
    // Both steps read the file as on disk; "Warn" commits first.
    edit(1, "Warn", "console.warn(\"a\")\n").unwrap();
    let error = edit(0, "Info", "console.info(\"a\")\n").unwrap_err();
    assert!(error.contains("'a.js'"), "{error}");
    assert!(error.contains("dry-run overlay"), "{error}");
    assert!(
        error.contains("step 'Info' read it, then step 'Warn'"),
        "{error}"
    );
    assert!(!error.contains("changed on disk"), "{error}");
    assert_eq!(h.read("a.js"), "console.log(\"a\")\n");

    // Two callbacks of one step.
    let error = edit(1, "Warn", "console.error(\"a\")\n").unwrap_err();
    assert!(
        error.contains("a callback of step 'Warn' read it, then another callback of that step"),
        "{error}"
    );
}

// Two steps that share a label (one `step("Format", ...)` per package under
// `Promise.all`) are two steps: told apart by position, named with it.
#[test]
fn two_steps_with_the_same_label_are_two_steps() {
    let h = Harness::new();
    h.write("a.js", "console.log(\"a\")\n");
    h.bundle_file("workflow.ts", "export default async function main() {}\n");
    let run = h
        .engine
        .open(OpenRequest {
            workflow: h.bundle.path().join("workflow.ts"),
            target: h.target.path().to_path_buf(),
            params: json!({}),
            name: None,
            dry_run: true,
            test: None,
            callbacks: Default::default(),
        })
        .unwrap();
    let edit = |position: u64, text: &str| {
        run.commit_files(
            position,
            "Format".into(),
            json!([{ "path": "a.js", "original": "console.log(\"a\")\n", "effects": [{ "op": "write", "text": text }] }]),
            vec![],
        )
    };
    edit(1, "console.warn(\"a\")\n").unwrap();
    let error = edit(0, "console.info(\"a\")\n").unwrap_err();
    assert!(!error.contains("another callback"), "{error}");
    assert!(error.contains("make one depend on the other"), "{error}");
    assert!(
        error.contains("step 'Format' (step 0) read it, then step 'Format' (step 1)"),
        "{error}"
    );
}

#[test]
fn a_commit_that_fails_part_way_is_undone() {
    let h = Harness::new();
    h.write("a.txt", "a\n");
    h.write("b.txt", "b\n");
    h.write("blocked", "a file where a directory is needed\n");
    let run = open(&h, None);
    let error = run
        .commit_files(
            0,
            "Move".into(),
            json!([
                { "path": "a.txt", "original": "a\n", "effects": [{ "op": "write", "text": "A\n" }] },
                { "path": "b.txt", "original": "b\n", "effects": [{ "op": "rename", "to": "blocked/b.txt" }] },
            ]),
            vec![],
        )
        .unwrap_err();
    assert!(error.contains("blocked"), "{error}");
    assert_eq!(h.read("a.txt"), "a\n", "the first write was taken back");
    assert_eq!(h.read("b.txt"), "b\n");
}

#[test]
fn a_run_is_resumed_by_the_host_that_started_it() {
    // Each host identifies callbacks its own way, so step records do not
    // carry over.
    let store: Arc<dyn RunStore> = Arc::new(MemoryStore::default());
    let h = Harness::with(
        Arc::clone(&store),
        Arc::new(NonInteractive { approve_all: false }),
    );
    let started = h.start(
        "import { step, shell } from \"codemod/workflow\";\nexport default async function main() { await step(shell(\"exit 1\")); }\n",
        Value::Null,
    );
    let error = match h.engine.open_resumed(&started.run.id) {
        Err(error) => error.to_string(),
        Ok(_) => panic!("a run the CLI started was opened by another host"),
    };
    assert!(error.contains("started by the codemod CLI"), "{error}");

    let hosted = open(&h, None);
    let id = hosted.run_id().to_string();
    hosted.finish(Some(Ending::Failed("x".into()))).unwrap();
    let error = h.engine.resume(&id).unwrap_err().to_string();
    assert!(
        error.contains("started with runWorkflow in Node.js"),
        "{error}"
    );
}

fn open_for(h: &Harness, dry_run: bool) -> codemod_workflow::HostedRun {
    h.bundle_file("workflow.ts", "export default async function main() {}\n");
    h.engine
        .open(OpenRequest {
            workflow: h.bundle.path().join("workflow.ts"),
            target: h.target.path().to_path_buf(),
            params: json!({}),
            name: None,
            dry_run,
            test: None,
            callbacks: Default::default(),
        })
        .unwrap()
}

/// A hosted step's file changes take the CLI's way: `file.delete()` in one
/// callback and `file.rename()` onto that path in another fail both, each
/// naming the other, and the other callbacks' changes are written. The
/// commit used to take the delete as making room for the rename, and the
/// deleted file's text was replaced by the renamed one's with no failure.
/// (The CLI's: `a_direct_delete_and_another_callbacks_rename_onto_the_file_fail_both`
/// in commit_fileops_clash.rs.)
#[test]
fn a_hosted_delete_and_another_callbacks_rename_onto_the_file_fail_both() {
    for dry_run in [false, true] {
        for write_first in [false, true] {
            let at = format!("dry run {dry_run}, write first {write_first}");
            let h = Harness::new();
            h.write("src/a.js", "a;\n");
            h.write("src/b.js", "b;\n");
            h.write("src/d.js", "d;\n");
            let run = open_for(&h, dry_run);
            let mut renames = vec![json!({ "op": "rename", "to": "src/a.js" })];
            if write_first {
                renames.insert(0, json!({ "op": "write", "text": "written;\n" }));
            }
            let committed = run
                .commit_files(
                    0,
                    "Move".into(),
                    json!([
                        { "path": "src/a.js", "original": "a;\n", "effects": [{ "op": "delete" }] },
                        { "path": "src/b.js", "original": "b;\n", "effects": renames },
                        { "path": "src/d.js", "original": "d;\n", "effects": [{ "op": "write", "text": "d2;\n" }] },
                    ]),
                    vec![],
                )
                .unwrap();
            let failures: std::collections::BTreeMap<String, String> = committed["failures"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| {
                    (
                        f["path"].as_str().unwrap().to_string(),
                        f["error"].as_str().unwrap().to_string(),
                    )
                })
                .collect();
            assert_eq!(
                failures.keys().collect::<Vec<_>>(),
                ["src/a.js", "src/b.js"],
                "{at}: {committed}"
            );
            assert!(
                failures["src/a.js"].contains(
                    "src/a.js: the file is deleted and replaced, with the callback for src/b.js"
                ),
                "{at}: {failures:?}"
            );
            assert!(
                failures["src/b.js"].contains(
                    "src/a.js: the file is deleted and replaced, with the callback for src/a.js"
                ),
                "{at}: {failures:?}"
            );
            assert_eq!(
                committed["changes"],
                json!({ "written": ["src/d.js"], "renamed": [], "deleted": [] }),
                "{at}"
            );
            assert_eq!(h.read("src/a.js"), "a;\n", "{at}");
            assert_eq!(h.read("src/b.js"), "b;\n", "{at}");
            assert_eq!(
                h.read("src/d.js"),
                if dry_run { "d;\n" } else { "d2;\n" },
                "{at}"
            );
        }
    }
}

/// What a hosted step's commit did before it took the CLI's way, it still
/// does when no callbacks clash: the same changes in the same order, a
/// rename onto a path another callback renames its file away from, a swap,
/// an invalid rename failing only its file, and two files renamed to one
/// path failing the whole commit with nothing written.
#[test]
fn a_hosted_commit_without_a_clash_is_as_it_was() {
    let h = Harness::new();
    for name in ["a", "b", "c", "d", "e", "f"] {
        h.write(&format!("src/{name}.js"), &format!("{name};\n"));
    }
    let run = open_for(&h, false);
    let committed = run
        .commit_files(
            0,
            "Shuffle".into(),
            json!([
                // A chain: a moves away, b moves onto its path.
                { "path": "src/a.js", "original": "a;\n", "effects": [{ "op": "rename", "to": "src/x.js" }] },
                { "path": "src/b.js", "original": "b;\n", "effects": [
                    { "op": "write", "text": "b2;\n" },
                    { "op": "rename", "to": "src/a.js" },
                ] },
                { "path": "src/c.js", "original": "c;\n", "effects": [{ "op": "delete" }] },
                { "path": "src/d.js", "original": "d;\n", "effects": [{ "op": "write", "text": "d2;\n" }] },
                { "path": "src/e.js", "original": "e;\n", "effects": [{ "op": "rename", "to": "../escape.js" }] },
                { "path": "src/f.js", "original": "f;\n", "effects": [{ "op": "write", "text": "f;\n" }] },
            ]),
            vec![("new/made.js".to_string(), "made;\n".to_string())],
        )
        .unwrap();
    // Byte for byte what the commit gave for this plan before (df53ce4c5).
    assert_eq!(
        committed.to_string(),
        r#"{"changes":{"written":["new/made.js","src/a.js","src/d.js"],"renamed":[{"from":"src/a.js","to":"src/x.js"},{"from":"src/b.js","to":"src/a.js"}],"deleted":["src/c.js"]},"failures":[{"path":"src/e.js","error":"cannot rename to '../escape.js': the path must be relative and stay inside the target"}]}"#
    );
    assert_eq!(h.read("src/x.js"), "a;\n");
    assert_eq!(h.read("src/a.js"), "b2;\n");
    assert!(!h.exists("src/b.js") && !h.exists("src/c.js"));
    assert_eq!(h.read("src/d.js"), "d2;\n");
    assert_eq!(h.read("src/e.js"), "e;\n");
    assert_eq!(h.read("new/made.js"), "made;\n");

    // A swap.
    let committed = run
        .commit_files(
            1,
            "Swap".into(),
            json!([
                { "path": "src/a.js", "original": "b2;\n", "effects": [{ "op": "rename", "to": "src/x.js" }] },
                { "path": "src/x.js", "original": "a;\n", "effects": [{ "op": "rename", "to": "src/a.js" }] },
            ]),
            vec![],
        )
        .unwrap();
    assert_eq!(committed["failures"], json!([]));
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert_eq!(h.read("src/x.js"), "b2;\n");

    // Two files renamed to one path: the commit fails, as in the CLI.
    let error = run
        .commit_files(
            2,
            "Collide".into(),
            json!([
                { "path": "src/a.js", "original": "a;\n", "effects": [{ "op": "rename", "to": "src/y.js" }] },
                { "path": "src/d.js", "original": "d2;\n", "effects": [{ "op": "rename", "to": "src/y.js" }] },
            ]),
            vec![],
        )
        .unwrap_err();
    assert!(error.contains("are both renamed to 'src/y.js'"), "{error}");
    assert!(h.exists("src/a.js") && h.exists("src/d.js") && !h.exists("src/y.js"));
}

/// What a callback created goes with its changes: refused (it clashed, or
/// renamed outside the target), it creates nothing. What other callbacks
/// and the reducer created is kept.
#[test]
fn a_hosted_callback_whose_changes_are_refused_creates_nothing() {
    for dry_run in [false, true] {
        let h = Harness::new();
        for name in ["a", "b", "c", "d", "e"] {
            h.write(&format!("src/{name}.js"), &format!("{name};\n"));
        }
        let file = |name: &str, effects: serde_json::Value| {
            json!({
                "path": format!("src/{name}.js"),
                "original": format!("{name};\n"),
                "effects": effects,
                "created": [[format!("made/{name}.js"), "made;\n"]],
            })
        };
        let committed = open_for(&h, dry_run)
            .commit_files(
                0,
                "Move".into(),
                json!([
                    file("a", json!([{ "op": "delete" }])),
                    file("b", json!([{ "op": "rename", "to": "src/a.js" }])),
                    file("c", json!([{ "op": "rename", "to": "../escape.js" }])),
                    file("d", json!([{ "op": "write", "text": "d2;\n" }])),
                    file("e", json!([])),
                ]),
                vec![("made/reducer.js".to_string(), "made;\n".to_string())],
            )
            .unwrap();
        assert_eq!(committed["failures"].as_array().unwrap().len(), 3);
        assert_eq!(
            committed["changes"],
            json!({
                "written": ["made/d.js", "made/e.js", "made/reducer.js", "src/d.js"],
                "renamed": [],
                "deleted": [],
            }),
            "dry run {dry_run}"
        );
        for name in ["a", "b", "c", "d", "e", "reducer"] {
            assert_eq!(
                h.exists(&format!("made/{name}.js")),
                !dry_run && ["d", "e", "reducer"].contains(&name),
                "dry run {dry_run}: {name}"
            );
        }
    }
}
