//! `commitChanges()` file changes (delete, create, move) from different
//! `forEachFile` callbacks to one path, with and without `concurrency`:
//! callbacks whose changes can't both land fail, each naming the other, and
//! the file stays as it was. Each callback `src/c{i}.js` commits the actions
//! `params.plan` gives it to `lib/shared.js` (moving `lib/other.js` onto it
//! for `moveOnto`); `src/c3.js` commits nothing, so the step doesn't fail
//! outright. Reported by the testability cross-review (Duet, Dot).

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

const WORKFLOW: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, createFile, deleteFile, moveFile } from "codemod/files";

export default async function main({ params }) {
  const result = await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
    const mine = params.plan[file.path] ?? [];
    if (params.wait && file.path === "src/c0.js") for (let i = 0; i < params.wait; i++) await null;
    const root = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
    commitChanges(mine.map((a) => {
      if (a.kind === "delete") return deleteFile("lib/shared.js");
      if (a.kind === "create") return createFile("lib/shared.js", a.text);
      if (a.kind === "moveOnto") return moveFile("lib/other.js", "lib/shared.js");
      const edit = root.replace(a.text);
      edit.startPos = a.start;
      edit.endPos = a.end;
      return edit;
    }), { check: false });
  }));
  return result.failures.map((f) => [f.path, f.error ?? f.message]);
}
"#;

fn act(kind: &str) -> Value {
    json!({ "kind": kind })
}
fn create(text: &str) -> Value {
    json!({ "kind": "create", "text": text })
}
fn insert(at: usize, text: &str) -> Value {
    json!({ "kind": "edit", "start": at, "end": at, "text": text })
}

/// Gives `lib/shared.js` afterwards (None when gone) and each callback's error.
fn run(
    concurrency: Option<usize>,
    wait: usize,
    plan: [Vec<Value>; 3],
) -> (Option<String>, Vec<Option<String>>) {
    let h = Harness::new();
    h.write("lib/shared.js", "x;\n");
    h.write("lib/other.js", "other;\n");
    let mut params = serde_json::Map::new();
    for (i, actions) in plan.into_iter().enumerate() {
        h.write(&format!("src/c{i}.js"), "x;\n");
        params.insert(format!("src/c{i}.js"), Value::Array(actions));
    }
    h.write("src/c3.js", "x;\n");
    let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
    let report = h.start(
        &WORKFLOW.replace("SELECTOR", &selector),
        json!({ "plan": Value::Object(params), "wait": wait }),
    );
    let value = output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    let mut errors = vec![None; 3];
    for failure in value.as_array().unwrap() {
        let path = failure[0].as_str().unwrap();
        let i: usize = path["src/c".len()..path.len() - 3].parse().unwrap();
        errors[i] = Some(failure[1].to_string());
    }
    (
        h.exists("lib/shared.js").then(|| h.read("lib/shared.js")),
        errors,
    )
}

const MODES: [(Option<usize>, usize); 4] = [(None, 0), (Some(2), 0), (Some(4), 0), (Some(2), 3)];

/// c0 and c1 delete the file, c2 edits it: all three fail, the file stays.
#[test]
fn two_deletes_and_an_edit_fail_all_three() {
    for (concurrency, wait) in MODES {
        let (after, errors) = run(
            concurrency,
            wait,
            [
                vec![act("delete")],
                vec![act("delete")],
                vec![insert(0, "q")],
            ],
        );
        assert_eq!(after.as_deref(), Some("x;\n"), "{concurrency:?}/{wait}");
        assert!(
            errors.iter().all(Option::is_some),
            "{concurrency:?}/{wait}: {errors:?}"
        );
    }
}

/// c0 deletes the file; c1 replaces it (deletes and creates it in one
/// commit). Before the fix c1's replacement won and c0's delete was lost,
/// with no failure.
#[test]
fn a_delete_and_another_callbacks_replace_fail_both() {
    for (concurrency, wait) in MODES {
        let (after, errors) = run(
            concurrency,
            wait,
            [
                vec![act("delete")],
                vec![act("delete"), create("new;\n")],
                vec![],
            ],
        );
        assert_eq!(
            after.as_deref(),
            Some("x;\n"),
            "{concurrency:?}/{wait}: {errors:?}"
        );
        assert!(
            errors[0].is_some() && errors[1].is_some(),
            "{concurrency:?}/{wait}: {errors:?}"
        );
        if wait == 0 {
            assert!(
                errors[0]
                    .as_deref()
                    .unwrap()
                    .contains("the file is deleted and replaced, with the callback for src/c1.js"),
                "{concurrency:?}: {errors:?}"
            );
        }
    }
}

/// c0 deletes the file; c1 only creates it, without deleting it in the
/// same commit: c1's commit throws "the file exists" on its own.
#[test]
fn a_create_of_a_file_another_callback_deletes_throws_on_its_own() {
    for (concurrency, wait) in MODES {
        let (_, errors) = run(
            concurrency,
            wait,
            [vec![act("delete")], vec![create("new;\n")], vec![]],
        );
        assert!(
            errors[1]
                .as_deref()
                .is_some_and(|e| e.contains("the file exists")),
            "{concurrency:?}/{wait}: {errors:?}"
        );
    }
}

/// c0 moves lib/other.js onto lib/shared.js (deleting it in the same
/// commit); c1 edits lib/shared.js. Expected: both fail, both files stay.
#[test]
fn a_move_onto_a_file_another_callback_edits_fails_both() {
    for (concurrency, wait) in MODES {
        let (after, errors) = run(
            concurrency,
            wait,
            [
                vec![act("delete"), act("moveOnto")],
                vec![insert(0, "q")],
                vec![],
            ],
        );
        assert_eq!(
            after.as_deref(),
            Some("x;\n"),
            "{concurrency:?}/{wait}: {errors:?}"
        );
        assert!(
            errors[0].is_some() && errors[1].is_some(),
            "{concurrency:?}/{wait}: {errors:?}"
        );
    }
}

/// c0 moves lib/other.js onto lib/shared.js (deleting it in the same
/// commit); c1 deletes lib/shared.js. Before the fix the move won and c1's
/// delete was lost, with no failure.
#[test]
fn a_move_onto_a_file_another_callback_deletes_fails_both() {
    for (concurrency, wait) in MODES {
        let (after, errors) = run(
            concurrency,
            wait,
            [
                vec![act("delete"), act("moveOnto")],
                vec![act("delete")],
                vec![],
            ],
        );
        assert_eq!(
            after.as_deref(),
            Some("x;\n"),
            "{concurrency:?}/{wait}: {errors:?}"
        );
        assert!(
            errors[0].is_some() && errors[1].is_some(),
            "{concurrency:?}/{wait}: {errors:?}"
        );
    }
}

/// Two callbacks insert before `main();` in one file; c0 commits in a
/// `.then` continuation a few turns later, so it finishes after c1.
/// Expected: file order (c0's import first), as without `concurrency`.
#[test]
fn insertions_committed_in_a_then_continuation_land_in_file_order() {
    const THEN: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { code, insertBefore } from "codemod/ast-edit";
export default async function main() {
  await step(forEachFile({ include: "src/*.js" SELECTOR }, (file) => {
    const name = file.path.endsWith("c0.js") ? "a" : "b";
    const commit = () => {
      const shared = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
      commitChanges([insertBefore(shared.find("main()"), code(`import "${name}";\n`))]);
    };
    if (name === "b") return commit();
    return Promise.resolve().then(() => null).then(() => null).then(commit);
  }));
}
"#;
    for concurrency in [None, Some(2)] {
        let h = Harness::new();
        h.write("src/c0.js", "a;\n");
        h.write("src/c1.js", "b;\n");
        h.write("lib/shared.js", "main();\n");
        let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
        let report = h.start(&THEN.replace("SELECTOR", &selector), json!({}));
        output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
        assert_eq!(
            h.read("lib/shared.js"),
            "import \"a\";\nimport \"b\";\nmain();\n",
            "{concurrency:?}"
        );
    }
}

/// The callbacks' own files, through `file.delete()`, `file.rename()` and
/// `file.write()`: `src/a.js` and `src/b.js` do what `params` says,
/// `src/d.js` is rewritten, and with `params.wait` commits an edit to
/// `lib/shared.js` after an `await`, so the batch's commits are shared.
const DIRECT: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, deleteFile, createFile } from "codemod/files";

export default async function main({ params }) {
  const result = await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
    if (file.path === "src/d.js") {
      file.write("d2;\n");
      if (params.wait) {
        for (let i = 0; i < params.wait; i++) await null;
        const root = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
        commitChanges([root.find("x").replace("y")]);
      }
      return;
    }
    for (const action of params[file.path] ?? []) {
      if (action === "delete") file.delete();
      else if (action === "write") file.write("written;\n");
      else if (action === "commitReplace") commitChanges([deleteFile("src/a.js"), createFile("src/a.js", "new;\n")]);
      else file.rename(action);
    }
  }));
  return {
    failures: result.failures.map((f) => [f.path, f.error ?? f.message]),
    changes: result.changes,
  };
}
"#;

/// What [`DIRECT`] left: `src/a.js`, `src/b.js`, `src/d.js`, `src/x.js` and
/// `lib/shared.js` (`None` when gone), the failures by path, and the step's
/// changes.
type Direct = (
    Vec<Option<String>>,
    std::collections::BTreeMap<String, String>,
    Value,
);

fn run_direct(
    (concurrency, wait): (Option<usize>, usize),
    dry_run: bool,
    a: &[&str],
    b: &[&str],
) -> Direct {
    let h = Harness::new();
    h.write("src/a.js", "a;\n");
    h.write("src/b.js", "b;\n");
    h.write("src/d.js", "d;\n");
    h.write("lib/shared.js", "x;\n");
    let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
    let report = h.start_loaded(
        h.workflow(&DIRECT.replace("SELECTOR", &selector)),
        json!({ "src/a.js": a, "src/b.js": b, "wait": wait }),
        dry_run,
    );
    let value = output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    let failures = value["failures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f[0].as_str().unwrap().to_string(), f[1].to_string()))
        .collect();
    let after = [
        "src/a.js",
        "src/b.js",
        "src/d.js",
        "src/x.js",
        "lib/shared.js",
    ]
    .map(|path| h.exists(path).then(|| h.read(path)))
    .to_vec();
    (after, failures, value["changes"].clone())
}

fn text(text: &str) -> Option<String> {
    Some(text.to_string())
}

const REPLACE: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { deleteFile } from "codemod/files";
export default async function main({ params }) {
  const result = await step(forEachFile({ include: "*.txt", concurrency: JOBS }, async (file) => {
    console.log("entered " + file.path);
    await Promise.resolve();
    if (file.path === params.to) {
      if (params.direct) file.delete();
      else commitChanges([deleteFile(file.path)]);
      if (params.fail === "reject-delete") file.rename("../escape.txt");
      if (params.fail === "delete") throw new Error("delete failed");
    } else if (file.path === params.from) {
      file.rename(params.to);
      if (params.fail === "rename") throw new Error("rename failed");
    } else if (params.chain) {
      file.rename(params.from);
    }
  }));
  return result.changes;
}
"#;

/// An incoming rename fills the slot another callback vacates. The
/// destination and the source can be visited in either order, and the
/// delete can come from either API, after an await.
#[test]
fn a_delete_leaves_room_for_another_callbacks_rename() {
    use codemod_workflow::events::Event;

    for jobs in [1, 2, 8] {
        for (to, from) in [("a.txt", "b.txt"), ("b.txt", "a.txt")] {
            for (direct, chain) in [(false, false), (true, false), (false, true), (true, true)] {
                let at = format!("{jobs} jobs, {from} -> {to}, direct={direct}, chain={chain}");
                let mut diffs = Vec::new();
                for dry_run in [false, true] {
                    let h = Harness::new();
                    h.write(to, "old\n");
                    h.write(from, "incoming\n");
                    if chain {
                        h.write("c.txt", "last\n");
                    }
                    let report = h.start_loaded(
                        h.workflow(&REPLACE.replace("JOBS", &jobs.to_string())),
                        json!({ "to": to, "from": from, "direct": direct, "chain": chain }),
                        dry_run,
                    );
                    let changes = output(&report).unwrap_or_else(|err| panic!("{at}: {err}"));
                    assert_eq!(changes["deleted"], json!([to]), "{at}: {changes}");
                    let mut renamed = vec![json!({ "from": from, "to": to })];
                    if chain {
                        renamed.push(json!({ "from": "c.txt", "to": from }));
                    }
                    assert_eq!(changes["renamed"], json!(renamed), "{at}: {changes}");
                    let events = h.events.take();
                    let mut visited: Vec<_> = events
                        .iter()
                        .filter_map(|event| match event {
                            Event::StepLog { line, .. } => line.strip_prefix("entered "),
                            _ => None,
                        })
                        .collect();
                    visited.sort_unstable();
                    let expected = if chain {
                        &["a.txt", "b.txt", "c.txt"][..]
                    } else {
                        &["a.txt", "b.txt"][..]
                    };
                    assert_eq!(visited, expected, "{at}: callback replay");
                    if dry_run {
                        assert_eq!(h.read(to), "old\n", "{at}");
                        assert_eq!(h.read(from), "incoming\n", "{at}");
                        let preview: Vec<_> = events
                            .into_iter()
                            .filter_map(|event| match event {
                                Event::RunDiff { path, diff, .. } => Some((path, diff)),
                                _ => None,
                            })
                            .collect();
                        for (path, before, after) in diffs.drain(..) {
                            let (_, diff) = preview.iter().find(|(p, _)| p == path).unwrap();
                            assert!(diff.contains(before), "{at}: {preview:?}");
                            assert!(diff.contains(after), "{at}: {preview:?}");
                        }
                    } else {
                        assert_eq!(h.read(to), "incoming\n", "{at}");
                        diffs.push((to, "-old", "+incoming"));
                        if chain {
                            assert_eq!(h.read(from), "last\n", "{at}");
                            assert!(!h.exists("c.txt"), "{at}");
                            diffs.push((from, "-incoming", "+last"));
                            diffs.push(("c.txt", "-last", ""));
                        } else {
                            assert!(!h.exists(from), "{at}");
                            diffs.push((from, "-incoming", ""));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_rename_cannot_overwrite_a_file_if_the_delete_callback_fails() {
    for jobs in [1, 2, 8] {
        for (to, from) in [("a.txt", "b.txt"), ("b.txt", "a.txt")] {
            for dry_run in [false, true] {
                for fail in ["delete", "reject-delete"] {
                    let h = Harness::new();
                    h.write(to, "old\n");
                    h.write(from, "incoming\n");
                    let report = h.start_loaded(
                        h.workflow(&REPLACE.replace("JOBS", &jobs.to_string())),
                        json!({ "to": to, "from": from, "fail": fail }),
                        dry_run,
                    );
                    assert!(output(&report).is_err(), "{jobs}/{to}/{dry_run}/{fail}");
                    assert_eq!(h.read(to), "old\n");
                    assert_eq!(h.read(from), "incoming\n");
                    assert!(h.summary.diffs().is_empty());
                }
            }
        }
    }
}

#[test]
fn a_failed_rename_callback_keeps_an_independent_own_file_delete() {
    for jobs in [1, 2, 8] {
        for (to, from) in [("a.txt", "b.txt"), ("b.txt", "a.txt")] {
            for dry_run in [false, true] {
                let h = Harness::new();
                h.write(to, "old\n");
                h.write(from, "incoming\n");
                let report = h.start_loaded(
                    h.workflow(&REPLACE.replace("JOBS", &jobs.to_string())),
                    json!({ "to": to, "from": from, "direct": true, "fail": "rename" }),
                    dry_run,
                );
                let changes =
                    output(&report).unwrap_or_else(|err| panic!("{jobs}/{to}/{dry_run}: {err}"));
                assert_eq!(changes["deleted"], json!([to]));
                assert_eq!(changes["renamed"], json!([]));
                assert_eq!(h.exists(to), dry_run);
                assert_eq!(h.read(from), "incoming\n");
            }
        }
    }
}

/// The two own-file operations also compose when the renamed file has an
/// edit, or an unrelated callback in their batch commits after an await.
#[test]
fn a_direct_delete_and_another_callbacks_rename_onto_the_file_both_land() {
    for mode in MODES.into_iter().chain([(Some(4), 3)]) {
        for dry_run in [false, true] {
            for b in [&["src/a.js"][..], &["write", "src/a.js"]] {
                let at = format!("{mode:?}, dry run {dry_run}, {b:?}");
                let (after, failures, changes) = run_direct(mode, dry_run, &["delete"], b);
                assert!(failures.is_empty(), "{at}: {failures:?}");
                let edited = b.contains(&"write");
                let d = if dry_run { "d;\n" } else { "d2;\n" };
                let a = if dry_run {
                    "a;\n"
                } else if edited {
                    "written;\n"
                } else {
                    "b;\n"
                };
                assert_eq!(
                    after[..4],
                    [text(a), dry_run.then(|| "b;\n".into()), text(d), None],
                    "{at}"
                );
                let written = changes["written"].as_array().unwrap();
                assert!(written.contains(&json!("src/d.js")), "{at}: {changes}");
                assert_eq!(written.contains(&json!("src/a.js")), edited, "{at}");
                // d's commit after an `await` is kept too.
                let committed = mode.1 > 0;
                assert_eq!(
                    written.contains(&json!("lib/shared.js")),
                    committed,
                    "{at}: {changes}"
                );
                assert_eq!(
                    written.len(),
                    1 + usize::from(committed) + usize::from(edited),
                    "{at}"
                );
                let shared = if committed && !dry_run {
                    "y;\n"
                } else {
                    "x;\n"
                };
                assert_eq!(after[4], text(shared), "{at}");
                assert_eq!(
                    changes["renamed"],
                    json!([{ "from": "src/b.js", "to": "src/a.js" }]),
                    "{at}"
                );
                assert_eq!(changes["deleted"], json!(["src/a.js"]), "{at}");
            }
        }
    }
}

/// `file.delete()` against another callback's `commitChanges()` replacement
/// of that file: the same clash as between two commits.
#[test]
fn a_direct_delete_and_another_callbacks_committed_replace_fail_both() {
    for mode in MODES {
        let (after, failures, _) = run_direct(mode, false, &["delete"], &["commitReplace"]);
        assert_eq!(failures.len(), 2, "{mode:?}: {failures:?}");
        assert!(
            failures["src/a.js"].contains("the file is deleted and replaced"),
            "{mode:?}: {failures:?}"
        );
        assert_eq!(after[0], text("a;\n"), "{mode:?}");
    }
}

/// Renames that lose no file still land: onto a path another callback
/// renames its own file away from, and a swap.
#[test]
fn direct_renames_onto_a_path_another_callback_vacates_still_land() {
    for mode in MODES {
        let (after, failures, _) = run_direct(mode, false, &["src/x.js"], &["src/a.js"]);
        assert!(failures.is_empty(), "{mode:?}: {failures:?}");
        assert_eq!(
            after[..4],
            [text("b;\n"), None, text("d2;\n"), text("a;\n")],
            "{mode:?}"
        );
        let (after, failures, _) = run_direct(mode, false, &["src/b.js"], &["src/a.js"]);
        assert!(failures.is_empty(), "{mode:?}: {failures:?}");
        assert_eq!(after[..2], [text("b;\n"), text("a;\n")], "{mode:?}");
    }
}

/// Each callback creates `made/<name>` with `files.create()`; then, by
/// `params.how`, `src/a.js` and `src/b.js` clash on a creation, or
/// `src/a.js` renames outside the target.
const CREATES: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { files, createFile } from "codemod/files";

export default async function main({ params }) {
  const result = await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
    if (params.wait) await null;
    const name = file.path.slice("src/".length);
    files.create("made/" + name, "made;\n");
    if (params.how === "commit") {
      if (name === "a.js") commitChanges([createFile("lib/x.js", "a;\n")]);
      if (name === "b.js") commitChanges([createFile("lib/x.js", "b;\n")]);
    } else if (name === "a.js") file.rename("../escape.js");
    return name;
  }));
  return { outputs: result.outputs, failures: result.failures.map((f) => f.path), written: result.changes.written };
}
"#;

const CREATORS: [&str; 6] = ["a.js", "b.js", "c.js", "d.js", "e.js", "f.js"];

/// Gives what the step reported, after checking that the files it says it
/// wrote are the ones that are there.
fn run_creates(selector: &str, wait: bool, how: &str) -> Value {
    let h = Harness::new();
    for name in CREATORS {
        h.write(&format!("src/{name}"), &format!("{name};\n"));
    }
    let report = h.start(
        &CREATES.replace("SELECTOR", selector),
        json!({ "how": how, "wait": wait }),
    );
    let value = output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    let written = value["written"].as_array().unwrap();
    for name in CREATORS {
        let made = format!("made/{name}");
        assert_eq!(
            h.exists(&made),
            written.contains(&json!(made)),
            "{made}: {value}"
        );
        assert_eq!(h.read(&format!("src/{name}")), format!("{name};\n"));
    }
    assert!(!h.exists("lib/x.js"), "{value}");
    value
}

/// A callback whose changes are refused keeps none of the files it created.
#[test]
fn a_refused_callback_creates_no_files() {
    let paths = |from: &str, names: &[&str]| -> Vec<String> {
        names.iter().map(|name| format!("{from}{name}")).collect()
    };
    for (how, refused) in [("commit", 2), ("escape", 1)] {
        assert_eq!(
            run_creates("", false, how),
            json!({
                "outputs": CREATORS[refused..],
                "failures": paths("src/", &CREATORS[..refused]),
                "written": paths("made/", &CREATORS[refused..]),
            }),
            "{how}"
        );
    }
}

/// With `concurrency`, a batch's new files can't always be told apart: then
/// they are kept together or not at all, as when a callback of the batch
/// throws. Either way a file is there exactly when its callback did not
/// fail, and the other batch's are kept.
#[test]
fn a_refused_callback_creates_no_files_with_concurrency() {
    for (how, refused) in [("commit", 2), ("escape", 1)] {
        for wait in [false, true] {
            let value = run_creates(", concurrency: 3", wait, how);
            let failures = value["failures"].as_array().unwrap();
            let written = value["written"].as_array().unwrap();
            for (i, name) in CREATORS.iter().enumerate() {
                let failed = failures.contains(&json!(format!("src/{name}")));
                let made = written.contains(&json!(format!("made/{name}")));
                assert_ne!(failed, made, "{how}/{wait}, {name}: {value}");
                assert!(failed || i >= refused, "{how}/{wait}, {name}: {value}");
                assert!(made || i < 3, "{how}/{wait}, {name}: {value}");
            }
        }
    }
}
