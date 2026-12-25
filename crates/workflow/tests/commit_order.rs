//! `commitChanges()` from `forEachFile` callbacks with `concurrency`: what is
//! written doesn't depend on the order the callbacks finish in, and matches
//! a run without `concurrency` (file order). Ported from the tear property
//! tests (`dev/2.3-tear-engine-tests`, bug 1) as fixed cases.

mod common;

use common::{output, Harness};
use serde_json::json;

/// Both callbacks insert an import in front of `main();` in one shared file;
/// `src/a.js` first awaits `delay` times, so with `concurrency` it can finish
/// after `src/b.js`.
const IMPORTS: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { code, insertBefore } from "codemod/ast-edit";

export default async function main({ params }) {
  const delay = params.delay;
  await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
    const shared = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
    const name = file.path.endsWith("a.js") ? "a" : "b";
    if (name === "a") for (let i = 0; i < delay; i++) await null;
    commitChanges([insertBefore(shared.find("main()"), code(`import "${name}";\n`))]);
  }));
}
"#;

fn imports(concurrency: Option<usize>, delay: usize) -> String {
    let h = Harness::new();
    h.write("src/a.js", "a;\n");
    h.write("src/b.js", "b;\n");
    h.write("lib/shared.js", "main();\n");
    let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
    let report = h.start(
        &IMPORTS.replace("SELECTOR", &selector),
        json!({ "delay": delay }),
    );
    output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    h.read("lib/shared.js")
}

#[test]
fn insertions_at_one_place_land_in_file_order_whatever_finishes_first() {
    let expected = "import \"a\";\nimport \"b\";\nmain();\n";
    for delay in 0..=4 {
        assert_eq!(
            imports(None, delay),
            expected,
            "no concurrency, delay {delay}"
        );
        assert_eq!(
            imports(Some(2), delay),
            expected,
            "concurrency 2, delay {delay}"
        );
    }
}

/// tear's shrunk case: `lib/l0.js` is `x`; callback 0 inserts `q` at 1;
/// callback 1, in one commit, inserts `qq` then `q` at 1. The same edit from
/// two callbacks lands once only when the two sit together, so before the
/// fix the text depended on which callback committed first.
const SHRUNK: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";

export default async function main({ params }) {
  await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
    const mine = params.plan[file.path];
    for (let i = 0; i < mine.wait; i++) await null;
    const root = parse({ path: "lib/l0.js", text: files.read("lib/l0.js") }).root();
    commitChanges(
      mine.inserts.map((text) => {
        const edit = root.replace(text);
        edit.startPos = 1;
        edit.endPos = 1;
        return edit;
      }),
      { check: false },
    );
  }));
}
"#;

fn shrunk(concurrency: Option<usize>, waits: [usize; 2]) -> String {
    let h = Harness::new();
    h.write("src/c0.js", "x;\n");
    h.write("src/c1.js", "x;\n");
    h.write("lib/l0.js", "x");
    let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
    let plan = json!({
        "src/c0.js": { "wait": waits[0], "inserts": ["q"] },
        "src/c1.js": { "wait": waits[1], "inserts": ["qq", "q"] },
    });
    let report = h.start(
        &SHRUNK.replace("SELECTOR", &selector),
        json!({ "plan": plan }),
    );
    output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    h.read("lib/l0.js")
}

#[test]
fn the_same_insertion_from_two_callbacks_does_not_depend_on_finish_order() {
    let sequential = shrunk(None, [0, 0]);
    for waits in [[0, 0], [0, 3], [3, 0]] {
        assert_eq!(shrunk(Some(2), waits), sequential, "waits {waits:?}");
    }
}
