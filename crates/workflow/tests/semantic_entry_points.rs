//! `callGraph(lang).callers` holds call sites only. Whether a function
//! nothing in the workspace calls is still called from outside is its own
//! question: `entryPoints(lang)` (its package exports it, or a rule on the
//! selector declares it).

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

/// `@acme/ui` exports `Button` through a barrel; `helper` is only called by
/// `Button`, and `unused` by nothing.
fn package() -> Harness {
    let h = Harness::new();
    h.write(
        "packages/ui/package.json",
        r#"{ "name": "@acme/ui", "exports": { ".": "./src/index.ts" } }"#,
    );
    h.write(
        "packages/ui/src/index.ts",
        "export { Button } from \"./button\";\n",
    );
    h.write(
        "packages/ui/src/button.ts",
        "export function Button() { return helper(); }\nfunction helper() { return 1; }\nexport function unused() {}\n",
    );
    h
}

/// Runs `query(fn)` on the function named `name` in `file`.
fn ask(h: &Harness, file: &str, name: &str, query: &str) -> Value {
    let function = if file.ends_with(".py") {
        "function_definition"
    } else {
        "function_declaration"
    };
    let workflow = format!(
        r#"
import {{ step, forEachFile }} from "codemod/workflow";
import {{ parse }} from "codemod/ast-grep";
import {{ callGraph, entryPoints }} from "codemod/semantic";
export default async function main() {{
  const found = await step(forEachFile({{ include: "{file}" }}, (file) => {{
    const lang = file.path.endsWith(".py") ? "python" : "typescript";
    const fn = parse(file).root().find({{ rule: {{ kind: "identifier", regex: "^{name}$", inside: {{ kind: "{function}" }} }} }});
    return ({query})(fn, lang);
  }}));
  return found.outputs[0];
}}
"#
    );
    output(&h.start(&workflow, Value::Null)).unwrap()
}

#[test]
fn callers_never_returns_an_entry_point() {
    let h = package();
    let callers = ask(
        &h,
        "packages/ui/src/button.ts",
        "Button",
        "(fn, lang) => callGraph(lang).callers.get(fn)?.length ?? 0",
    );
    assert_eq!(callers, json!(0));
}

#[test]
fn an_export_from_a_public_specifier_is_an_entry_point() {
    let h = package();
    let entry_points = |name| {
        ask(
            &h,
            "packages/ui/src/button.ts",
            name,
            "(fn, lang) => entryPoints(lang).has(fn.parent())",
        )
    };
    assert_eq!(entry_points("Button"), json!(true));
    assert_eq!(entry_points("helper"), json!(false));
    assert_eq!(
        entry_points("unused"),
        json!(false),
        "exported from a file the package doesn't"
    );
}

#[test]
fn a_declared_route_export_is_an_entry_point() {
    let h = Harness::new();
    h.write(
        "app/api/users/[id]/route.ts",
        "export function GET() {}\nexport function helper() {}\n",
    );
    let query = r#"(fn, lang) => entryPoints(lang, { rules: [{ files: "app/**/route.ts", exports: ["GET", "POST"], kind: "http" }] }).has(fn.parent())"#;
    let entry_points = |name| ask(&h, "app/api/users/[id]/route.ts", name, query);
    assert_eq!(entry_points("GET"), json!(true));
    assert_eq!(entry_points("helper"), json!(false));
}

#[test]
fn a_declared_decorator_is_an_entry_point() {
    let h = Harness::new();
    h.write(
        "api/views.py",
        "@app.route(\"/users\")\ndef users():\n    return []\n\ndef plain():\n    return []\n",
    );
    let query = r#"(fn, lang) => entryPoints(lang, { rules: [{ decorators: ["*.route"], kind: "http" }] }).has(fn.parent())"#;
    let entry_points = |name| ask(&h, "api/views.py", name, query);
    assert_eq!(entry_points("users"), json!(true));
    assert_eq!(entry_points("plain"), json!(false));
}
