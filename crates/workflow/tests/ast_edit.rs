//! `codemod/ast-edit`: edits written as templates or built from a grammar,
//! which compose and keep the file's layout.

mod common;

use common::{output, Harness};
use serde_json::Value;

/// Run `body` on `path` and return the file afterwards. `body` sees `root`
/// and the module's exports, and returns the edits to commit.
fn edit(path: &str, source: &str, body: &str) -> Result<String, String> {
    let h = Harness::new();
    h.write(path, source);
    let report = h.start(
        &format!(
            r#"
import {{ step, forEachFile }} from "codemod/workflow";
import {{ parse }} from "codemod/ast-grep";
import {{ code, builders, replace, remove, insertBefore, insertAfter, ensureImport, freshName }} from "codemod/ast-edit";
export default async function main() {{
  const result = await step(forEachFile({{ include: "{path}" }}, (file) => {{
    const root = parse(file).root();
    const edits = (() => {{ {body} }})().filter(Boolean);
    file.write(root.commitEdits(edits));
  }}));
  if (result.failures?.length) throw new Error(JSON.stringify(result.failures));
}}
"#
        ),
        Value::Null,
    );
    output(&report)?;
    Ok(h.read(path))
}

const REACT_DOM: &str = r#"
const call = root.find("ReactDOM.render($APP, $EL)");
const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "createRoot" });
return [edit, replace(call, code(`${name}($EL).render($APP)`))];
"#;

#[test]
fn a_template_moves_the_matched_nodes_and_imports_what_it_names() {
    let out = edit(
        "app.jsx",
        "import ReactDOM from \"react-dom\";\nReactDOM.render(<App />, document.getElementById(\"root\"));\n",
        REACT_DOM,
    );
    assert_eq!(
        out.unwrap(),
        "import ReactDOM from \"react-dom\";\nimport { createRoot } from \"react-dom/client\";\ncreateRoot(document.getElementById(\"root\")).render(<App />);\n"
    );
}

#[test]
fn an_import_takes_a_fresh_name_when_the_file_uses_the_name() {
    let out = edit(
        "app.jsx",
        "import ReactDOM from \"react-dom\";\nconst createRoot = 1;\nReactDOM.render(<App />, el);\n",
        REACT_DOM,
    );
    assert_eq!(
        out.unwrap(),
        "import ReactDOM from \"react-dom\";\nimport { createRoot as createRoot2 } from \"react-dom/client\";\nconst createRoot = 1;\ncreateRoot2(el).render(<App />);\n"
    );
}

#[test]
fn an_existing_import_is_reused() {
    let out = edit(
        "app.jsx",
        "import { createRoot } from 'react-dom/client';\nReactDOM.render(<App />, el);\n",
        REACT_DOM,
    );
    assert_eq!(
        out.unwrap(),
        "import { createRoot } from 'react-dom/client';\ncreateRoot(el).render(<App />);\n"
    );
}

#[test]
fn an_edit_inside_a_moved_node_lands_where_the_node_went() {
    let out = edit(
        "app.js",
        "render(app(x), el);\n",
        r#"
const call = root.find("render($A, $B)");
return [replace(call, code("createRoot($B).render($A)")), replace(root.find("x"), "y")];
"#,
    );
    assert_eq!(out.unwrap(), "createRoot(el).render(app(y));\n");
}

#[test]
fn a_value_that_would_come_apart_gets_parentheses() {
    let out = edit(
        "a.js",
        "const n = double(a + b);\n",
        r#"return [replace(root.find("double($X)"), code("$X * 2"))];"#,
    );
    assert_eq!(out.unwrap(), "const n = (a + b) * 2;\n");
}

#[test]
fn statements_replacing_one_in_a_single_statement_slot_get_a_block() {
    let out = edit(
        "a.js",
        "function f() {\n  if (a) log(x);\n}\n",
        r#"return [replace(root.find("log(x);"), code("track(x);\nlog(x);"))];"#,
    );
    assert_eq!(
        out.unwrap(),
        "function f() {\n  if (a) {\n    track(x);\n    log(x);\n  }\n}\n"
    );
}

#[test]
fn removing_an_argument_keeps_the_list_s_layout() {
    let out = edit(
        "a.js",
        "call(\n  one,\n  two,\n  three,\n);\n",
        r#"return [remove(root.find("two"))];"#,
    );
    assert_eq!(out.unwrap(), "call(\n  one,\n  three,\n);\n");
}

#[test]
fn removing_the_last_statement_of_a_python_block_leaves_pass() {
    let out = edit(
        "a.py",
        "def f():\n    print(1)\n",
        r#"return [remove(root.find({ rule: { kind: "expression_statement" } }))];"#,
    );
    assert_eq!(out.unwrap(), "def f():\n    pass\n");
}

#[test]
fn rust_imports_from_one_module_merge() {
    let out = edit(
        "a.rs",
        "use std::fmt;\n\nfn main() {}\n",
        r#"
const a = ensureImport(root, { from: "std::collections", name: "HashMap" });
const b = ensureImport(root, { from: "std::collections", name: "HashSet" });
return [a.edit, b.edit];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "use std::fmt;\nuse std::collections::{HashMap, HashSet};\n\nfn main() {}\n"
    );
}

#[test]
fn an_import_removed_first_frees_its_name_for_the_new_import() {
    let out = edit(
        "app.jsx",
        "import { a, render } from \"react-dom\";\nrender(<App />, el);\n",
        r#"
const old = root.findAll({ rule: { kind: "import_specifier" } }).find((s) => s.text() === "render");
const gone = remove(old);
const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "render" });
return [gone, edit, replace(root.find("render($APP, $EL)"), code(`${name}($EL, $APP)`))];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "import { a } from \"react-dom\";\nimport { render } from \"react-dom/client\";\nrender(el, <App />);\n"
    );
}

#[test]
fn an_import_removed_first_is_not_reused() {
    let out = edit(
        "app.jsx",
        "import ReactDOM from \"react-dom\";\nReactDOM.render(<App />, el);\n",
        r#"
const gone = remove(root.find({ rule: { kind: "import_statement" } }));
const { name, edit } = ensureImport(root, { from: "react-dom", default: "ReactDOM" });
if (name !== "ReactDOM" || !edit) throw new Error(`got ${name}, ${edit}`);
return [gone, edit];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "import ReactDOM from \"react-dom\";\nReactDOM.render(<App />, el);\n"
    );
}

#[test]
fn a_name_another_import_still_binds_stays_taken() {
    let out = edit(
        "a.js",
        "import { x } from \"old\";\nimport { y } from \"other\";\nx(); y();\n",
        r#"
const gone = remove(root.find({ rule: { kind: "import_statement" } }));
return [gone, ensureImport(root, { from: "new", name: "x" }).edit, ensureImport(root, { from: "new", name: "y" }).edit];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "import { y } from \"other\";\nimport { x, y as y2 } from \"new\";\nx(); y();\n"
    );
}

#[test]
fn python_and_rust_imports_removed_first_free_their_names() {
    let python = edit(
        "a.py",
        "import os\nfrom old import thing\n\nthing()\n",
        r#"
const gone = remove(root.find({ rule: { kind: "import_from_statement" } }));
return [gone, ensureImport(root, { from: "new", name: "thing" }).edit];
"#,
    );
    assert_eq!(
        python.unwrap(),
        "import os\nfrom new import thing\n\nthing()\n"
    );
    let rust = edit(
        "a.rs",
        "use old::Thing;\n\nfn main() {\n    Thing::new();\n}\n",
        r#"
const gone = remove(root.find({ rule: { kind: "use_declaration" } }));
return [gone, ensureImport(root, { from: "new", name: "Thing" }).edit];
"#,
    );
    assert_eq!(
        rust.unwrap(),
        "use new::Thing;\n\nfn main() {\n    Thing::new();\n}\n"
    );
}

#[test]
fn a_hole_filled_with_the_wrong_kind_throws_with_the_script_line() {
    let error = edit(
        "a.js",
        "if (a) go();\nconst b = 1;\n",
        r#"return [replace(root.find("1"), code("$X", { X: root.find("if (a) go();") }))];"#,
    )
    .unwrap_err();
    // Line 8 of the workflow file is the one with `body`.
    assert!(
        error.contains("not if_statement")
            && error.contains("template at ")
            && error.contains("workflow.ts:8"),
        "{error}"
    );
}

#[test]
fn builders_write_nodes_from_the_grammar() {
    let out = edit(
        "a.js",
        "old();\n",
        r#"
const b = builders("javascript");
return [replace(root.find("old()"), b.call_expression({ function: "f", arguments: b.arguments({ children: ["a", "b"] }) }))];
"#,
    );
    assert_eq!(out.unwrap(), "f(a, b);\n");
}

/// `forEachFile` over `src/*.js` with `body`, which sees `file` and `root`.
/// Gives the step's failures, or its error when every file failed.
fn each_file(files: &[(&str, &str)], body: &str) -> (Harness, String) {
    let h = Harness::new();
    for (path, text) in files {
        h.write(path, text);
    }
    let report = h.start(
        &format!(
            r#"
import {{ step, forEachFile }} from "codemod/workflow";
import {{ parse }} from "codemod/ast-grep";
export default async function main() {{
  const result = await step(forEachFile({{ include: "src/*.js" }}, (file) => {{
    const root = parse(file).root();
    {body}
  }}));
  return result.failures.map((failure) => failure.error ?? failure.message ?? failure);
}}
"#
        ),
        Value::Null,
    );
    let failures = output(&report).map_or_else(|error| error, |failures| failures.to_string());
    (h, failures)
}

#[test]
fn a_write_that_adds_a_syntax_error_fails_that_file_only() {
    let (h, failures) = each_file(
        &[("src/a.js", "f(a);\n"), ("src/b.js", "g(b);\n")],
        r#"file.write(root.commitEdits([root.find("$F($X)").replace("$F(")]).replace("$F(", file.path.endsWith("a.js") ? "f(" : "h(b)"));"#,
    );
    assert_eq!(h.read("src/a.js"), "f(a);\n");
    assert_eq!(h.read("src/b.js"), "h(b);\n");
    assert!(
        failures.contains("src/a.js: edit produced a syntax error at 1:3"),
        "{failures}"
    );
}

#[test]
fn check_false_writes_text_the_grammar_rejects() {
    let (h, _) = each_file(
        &[("src/a.js", "f(a);\n")],
        r#"file.write("f(;\n", { check: false });"#,
    );
    assert_eq!(h.read("src/a.js"), "f(;\n");
}

#[test]
fn edits_that_overlap_fail_the_file_unless_the_first_may_win() {
    let nested = r#"const calls = root.findAll("moment($X)").map((call) => call.replace(`dayjs(${call.getMatch("X").text()})`));"#;
    let source = [("src/a.js", "moment(moment(x));\n")];
    let (h, failures) = each_file(
        &source,
        &format!("{nested} file.write(root.commitEdits(calls));"),
    );
    assert_eq!(h.read("src/a.js"), "moment(moment(x));\n");
    assert!(failures.contains("edits overlap at 0..17"), "{failures}");

    let (h, _) = each_file(
        &source,
        &format!(r#"{nested} file.write(root.commitEdits(calls, {{ overlaps: "first-wins" }}));"#),
    );
    assert_eq!(h.read("src/a.js"), "dayjs(moment(x));\n");
}

#[test]
fn edited_parses_the_edited_file_and_root_stays_as_it_was() {
    let out = edit(
        "a.js",
        "f(a);\n",
        r#"
const next = root.edited([root.find("a").replace("b")]);
return [root.find("a").replace(next.find("f($X)").getMatch("X").text() + "2")];
"#,
    );
    assert_eq!(out.unwrap(), "f(b2);\n");
}

#[test]
fn an_edit_made_from_the_edited_tree_cannot_be_committed_on_root() {
    let error = edit(
        "a.js",
        "f(a);\n",
        r#"return [root.edited([root.find("a").replace("bb")]).find("bb").replace("c")];"#,
    )
    .unwrap_err();
    assert!(error.contains("made on other text"), "{error}");
}
