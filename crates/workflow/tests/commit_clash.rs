//! `commitChanges()` from parallel `forEachFile` callbacks: a change that
//! clashes with another callback's fails both, even when a third callback
//! clashed first, so what lands doesn't depend on file order. Ported from
//! the tear property tests (`dev/2.3-tear-engine-tests`, bug 2) as fixed
//! cases.

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

/// Each callback (`src/c{i}.js`) commits the actions `params.plan` gives
/// its file, unchecked, without `concurrency` (`commit_fileops_clash.rs`
/// and `commit.rs` cover clashes with it).
const WORKFLOW: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, deleteFile } from "codemod/files";

export default async function main({ params }) {
  let result;
  try {
    result = await step(forEachFile({ include: "src/*.js" }, async (file) => {
      const mine = params.plan[file.path] ?? [];
      const root = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
      commitChanges(
        mine.map((a) => {
          if (a.kind === "delete") return deleteFile("lib/shared.js");
          const edit = root.replace(a.text);
          edit.startPos = a.start;
          edit.endPos = a.end;
          return edit;
        }),
        { check: false },
      );
    }));
  } catch (error) {
    return { stepError: String(error) };
  }
  return result.failures.map((f) => [f.path, f.error ?? f.message]);
}
"#;

fn edit(start: usize, end: usize, text: &str) -> Value {
    json!({ "kind": "edit", "start": start, "end": end, "text": text })
}

fn delete() -> Value {
    json!({ "kind": "delete" })
}

/// Run three callbacks over `lib/shared.js` = `shared`, and a fourth that
/// commits nothing (so the step doesn't fail when all three do); gives the
/// shared file afterwards (`None` when deleted) and each callback's error.
fn run(shared: &str, plan: [Vec<Value>; 3]) -> (Option<String>, Vec<Option<String>>) {
    let h = Harness::new();
    h.write("lib/shared.js", shared);
    let mut params = serde_json::Map::new();
    for (i, actions) in plan.into_iter().enumerate() {
        h.write(&format!("src/c{i}.js"), "x;\n");
        params.insert(format!("src/c{i}.js"), Value::Array(actions));
    }
    h.write("src/c3.js", "x;\n");
    let report = h.start(WORKFLOW, json!({ "plan": Value::Object(params) }));
    let value = output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    let mut errors = vec![None; 3];
    match value.get("stepError") {
        Some(error) => panic!("the step failed: {error}"),
        None => {
            for failure in value.as_array().unwrap() {
                let path = failure[0].as_str().unwrap();
                let i: usize = path["src/c".len()..path.len() - ".js".len()]
                    .parse()
                    .unwrap();
                errors[i] = Some(failure[1].to_string());
            }
        }
    }
    let after = h.exists("lib/shared.js").then(|| h.read("lib/shared.js"));
    (after, errors)
}

#[track_caller]
fn all_failed(errors: &[Option<String>]) {
    assert!(errors.iter().all(Option::is_some), "{errors:?}");
}

#[test]
fn the_same_edit_from_two_callbacks_and_a_clashing_third_fails_all_three() {
    // c0 and c2 remove `x;`; c1 replaces it with `q;`. Before the fix c0 and
    // c1 failed and c2 went through.
    let plan = [
        vec![edit(0, 2, "")],
        vec![edit(0, 2, "q;")],
        vec![edit(0, 2, "")],
    ];
    let (after, errors) = run("x;\ny;\n", plan);
    assert_eq!(after.as_deref(), Some("x;\ny;\n"));
    all_failed(&errors);
    let c1 = errors[1].as_deref().unwrap();
    assert!(
        c1.contains("lib/shared.js: edits overlap at 0..2 (line 1) and 0..2 (line 1)")
            && c1.contains("with the callback for src/c0.js")
            && c1.contains("with the callback for src/c2.js"),
        "{c1}"
    );
}

#[test]
fn a_file_two_callbacks_delete_and_a_third_edits_stays() {
    // tear's shrunk case: c0 and c1 delete the file, c2 inserts at 0.
    // Before the fix c0 and c2 failed and c1 deleted the file.
    let plan = [vec![delete()], vec![delete()], vec![edit(0, 0, "q")]];
    let (after, errors) = run("x", plan);
    assert_eq!(after.as_deref(), Some("x"));
    all_failed(&errors);
    let c2 = errors[2].as_deref().unwrap();
    assert!(
        c2.contains("lib/shared.js: the file is deleted and changed")
            && c2.contains("src/c0.js")
            && c2.contains("src/c1.js"),
        "{c2}"
    );
}

#[test]
fn an_insertion_inside_another_callbacks_removal_fails_even_after_a_clash() {
    // tear's chain: c0 removes byte 0, c1 inserts at byte 1, c2 removes
    // bytes 0..2. Before the fix c1's insertion was kept.
    let plan = [
        vec![edit(0, 1, "")],
        vec![edit(1, 1, "q")],
        vec![edit(0, 2, "")],
    ];
    let (after, errors) = run("xyz", plan);
    assert_eq!(after.as_deref(), Some("xyz"));
    all_failed(&errors);
}

#[test]
fn which_callback_fails_does_not_depend_on_file_order() {
    let a = || vec![edit(0, 2, "")];
    let b = || vec![edit(0, 2, "q;")];
    for plan in [[a(), b(), a()], [b(), a(), a()], [a(), a(), b()]] {
        let (after, errors) = run("x;\ny;\n", plan);
        assert_eq!(after.as_deref(), Some("x;\ny;\n"));
        all_failed(&errors);
    }
}

#[test]
fn callbacks_in_no_clash_still_land() {
    let plan = [
        vec![edit(0, 2, "")],
        vec![edit(0, 2, "")],
        vec![edit(3, 5, "z;")],
    ];
    let (after, errors) = run("x;\ny;\n", plan);
    assert_eq!(after.as_deref(), Some("\nz;\n"));
    assert_eq!(errors, [None, None, None]);
}
