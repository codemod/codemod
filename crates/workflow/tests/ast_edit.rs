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
import {{ code, replace, remove, insertBefore, insertAfter, ensureImport, freshName }} from "codemod/ast-edit";
export default async function main() {{
  const result = await step(forEachFile({{ include: "{path}" }}, (file) => {{
    const sg = parse(file), root = sg.root();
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

/// `import type` is erased: the runtime use gets an import of its own, and
/// its name is not merged into the type-only braces.
#[test]
fn a_type_only_import_is_neither_reused_nor_merged_into() {
    let out = edit(
        "app.tsx",
        "import type { createRoot } from \"react-dom/client\";\nReactDOM.render(<App />, el);\n",
        REACT_DOM,
    );
    assert_eq!(
        out.unwrap(),
        "import type { createRoot } from \"react-dom/client\";\nimport { createRoot as createRoot2 } from \"react-dom/client\";\ncreateRoot2(el).render(<App />);\n"
    );
    let out = edit(
        "app.ts",
        "import type { Root } from \"react-dom/client\";\nrun();\n",
        r#"
const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "createRoot" });
return [edit, replace(root.find("run()"), `${name}()`)];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "import type { Root } from \"react-dom/client\";\nimport { createRoot } from \"react-dom/client\";\ncreateRoot();\n"
    );
}

/// Asking twice for a module's default (or namespace) import binds it once.
#[test]
fn a_default_import_asked_for_twice_is_one_binding() {
    let out = edit(
        "a.js",
        "one();\ntwo();\n",
        r#"
const a = ensureImport(root, { from: "pkg", default: "Widget" });
const b = ensureImport(root, { from: "pkg", default: "Widget" });
const n = ensureImport(root, { from: "ns", namespace: "ns" });
const m = ensureImport(root, { from: "ns", namespace: "ns" });
return [a.edit, b.edit, n.edit, m.edit,
  replace(root.find("one()"), `${a.name}(${n.name})`),
  replace(root.find("two()"), `${b.name}(${m.name})`)];
"#,
    );
    assert_eq!(
        out.unwrap(),
        "import Widget from \"pkg\";\nimport * as ns from \"ns\";\nWidget(ns);\nWidget(ns);\n"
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

/// Nodes come from `root.builder` (codemod/ast-grep); the edit helpers take
/// them wherever they take text: as the value, in a template hole, in a list.
#[test]
fn built_nodes_go_where_text_goes() {
    let call = r#"sg.builder.callExpression({ function: "f", arguments: sg.builder.arguments(["a", "b"]) })"#;
    let replaced = edit(
        "a.js",
        "old();\n",
        &format!(r#"return [replace(root.find("old()"), {call})];"#),
    );
    assert_eq!(replaced.unwrap(), "f(a, b);\n");

    let hole = edit(
        "a.js",
        "old();\n",
        &format!(r#"return [replace(root.find("old()"), code("await $X", {{ X: {call} }}))];"#),
    );
    assert_eq!(hole.unwrap(), "await f(a, b);\n");

    let inserted = edit(
        "a.js",
        "function g() {\n  old();\n}\n",
        &format!(
            r#"return [insertAfter(root.find("old()").parent(), sg.builder.expressionStatement([{call}]))];"#
        ),
    );
    assert_eq!(
        inserted.unwrap(),
        "function g() {\n  old();\n  f(a, b);\n}\n"
    );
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
fn unchecked_root_replacement_composes_with_insertions_at_both_ends() {
    let h = Harness::new();
    h.write("a.ts", "const n = 1;\n");
    let report = h.start(
        r#"
import { step, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { insertBefore, insertAfter } from "codemod/ast-edit";
export default async function main() {
  await step("Modify", () => {
    const root = parse({ path: "a.ts", text: files.read("a.ts") }).root();
    commitChanges([
      insertBefore(root, "// license"),
      root.replace("export const n = 2;"),
      insertAfter(root, "// end"),
    ], { check: false });
  });
}
"#,
        Value::Null,
    );
    output(&report).unwrap();
    assert_eq!(h.read("a.ts"), "// license\nexport const n = 2;\n// end");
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
