//! `repo` of `codemod/workflow`: lookups from the workflow body, each one
//! step, through the built-in callbacks the build adds (src/repo.rs).

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

fn harness() -> Harness {
    let h = Harness::new();
    h.write(
        "src/lib.ts",
        "export function helper() {}\nexport class Box {\n  open() {}\n}\n",
    );
    h.write(
        "src/a.ts",
        "import { helper as h } from \"./lib\";\nexport function run() {\n  h();\n}\n// TODO: more\n",
    );
    h.write(
        "src/b.ts",
        "import { helper } from \"./lib\";\nexport const value = helper;\n",
    );
    h.write("node_modules/x/index.ts", "// TODO: ignored\n");
    h
}

fn run(h: &Harness, body: &str) -> Value {
    let code = format!(
        "import {{ repo }} from \"codemod/workflow\";\nexport default async function main() {{\n{body}\n}}\n"
    );
    output(&h.start(&code, Value::Null)).unwrap()
}

#[test]
fn grep_finds_lines_and_leaves_node_modules_out() {
    let h = harness();
    let found = run(
        &h,
        r#"const hits = await repo.grep("TODO");
  return { hits, total: hits.total };"#,
    );
    assert_eq!(
        found,
        json!({ "hits": [{ "path": "src/a.ts", "line": 5, "text": "// TODO: more" }], "total": 1 })
    );
}

#[test]
fn def_by_name_lists_declarations() {
    let h = harness();
    let found = run(
        &h,
        r#"const rows = await repo.def("helper");
  return rows.map((r) => [r.path, r.line, r.kind]);"#,
    );
    assert_eq!(found, json!([["src/lib.ts", 1, "function_declaration"]]));
}

#[test]
fn refs_follow_imports_and_aliases() {
    let h = harness();
    let found = run(
        &h,
        r#"const rows = await repo.refs("helper");
  return { places: rows.map((r) => [r.path, r.line, r.kind]), scope: rows.meta.scope };"#,
    );
    let places = found["places"].as_array().unwrap();
    for expected in [
        json!(["src/lib.ts", 1, "definition"]),
        json!(["src/a.ts", 3, "call"]),
        json!(["src/b.ts", 2, "ref"]),
    ] {
        assert!(places.contains(&expected), "{expected} in {found}");
    }
    assert_eq!(found["scope"], json!("cross-file (semantic)"));
}

#[test]
fn callers_name_the_calling_function() {
    let h = harness();
    let found = run(
        &h,
        r#"const rows = await repo.callers("helper");
  return rows.map((r) => [r.path, r.line, r.caller]);"#,
    );
    assert_eq!(found, json!([["src/a.ts", 3, "run"]]));
}

#[test]
fn outline_lists_classes_with_their_members() {
    let h = harness();
    let found = run(
        &h,
        r#"const rows = await repo.outline("src/lib.ts");
  return rows.map((r) => [r.line, r.depth, r.name]);"#,
    );
    assert_eq!(
        found,
        json!([[1, 0, "helper"], [2, 0, "Box"], [3, 1, "open"]])
    );
}

#[test]
fn a_missing_file_is_an_error() {
    let h = harness();
    let report = h.start(
        "import { repo } from \"codemod/workflow\";\nexport default async function main() {\n  return await repo.outline(\"src/missing.ts\");\n}\n",
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("no such file src/missing.ts"), "{error}");
}
