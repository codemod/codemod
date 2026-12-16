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
