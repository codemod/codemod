//! Analyses as values in workflows: every lookup sees the whole target.

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

fn harness() -> Harness {
    let h = Harness::new();
    h.write("src/lib.ts", "export function helper() {}\n");
    h.write(
        "src/a.ts",
        "import { helper } from \"./lib\";\nexport function run() {\n  helper();\n}\n",
    );
    h
}

#[test]
fn importing_an_analysis_turns_on_workspace_analysis() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/lib.ts" }, (file) => {
    const { callers } = callGraph("typescript");
    const helper = parse(file).root().find("function helper() {}");
    return callers.get(helper).map((edge) => edge.site.text());
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["helper()"]));
}

#[test]
fn semantic_scope_selection_keeps_references_to_the_selected_files() {
    let h = harness();
    h.write(
        "other/b.ts",
        "import { helper } from \"../src/lib\";\nhelper();\n",
    );
    let code = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: ["src/lib.ts", "src/a.ts"] SCOPE }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const { references } = symbols("typescript");
    const name = parse(file).root().find("function helper() {}").field("name");
    return [...new Set((references.get(name) ?? []).map((edge) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return found.outputs.flat();
}
"#;
    let run = |scope: &str| output(&h.start(&code.replace("SCOPE", scope), Value::Null)).unwrap();
    // The default and "workspace" see b.ts, outside the selection.
    assert_eq!(run(""), json!(["a.ts", "b.ts"]));
    assert_eq!(
        run(r#", semanticScope: "workspace""#),
        json!(["a.ts", "b.ts"])
    );
    // "selection": only the selected files.
    assert_eq!(run(r#", semanticScope: "selection""#), json!(["a.ts"]));
}

/// Step 1 makes other/b.ts call `helper`; steps 2 and 3 ask for its
/// references from a selection without other/b.ts.
const REFERENCES_AFTER_AN_EDIT_OUTSIDE_THE_SELECTION: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  await step("Add a caller", forEachFile({ include: "other/b.ts" }, (file) => {
    file.write("import { helper } from \"../src/lib\";\nhelper();\n");
  }));
  const selection = await step("Selection", forEachFile({ include: ["src/lib.ts", "src/a.ts"], semanticScope: "selection" }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const name = parse(file).root().find("function helper() {}").field("name");
    return [...new Set((symbols("typescript").references.get(name) ?? []).map((edge) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  const workspace = await step("Workspace", forEachFile({ include: ["src/lib.ts", "src/a.ts"] }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const name = parse(file).root().find("function helper() {}").field("name");
    return [...new Set((symbols("typescript").references.get(name) ?? []).map((edge) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return { selection: selection.outputs.flat(), workspace: workspace.outputs.flat() };
}
"#;

#[test]
fn semantic_scope_selection_leaves_out_an_earlier_edit_outside_it_in_a_dry_run_and_a_real_run() {
    let expected = json!({ "selection": ["a.ts"], "workspace": ["a.ts", "b.ts"] });
    let h = harness();
    h.write("other/b.ts", "export {};\n");
    let dry = h.dry_run(REFERENCES_AFTER_AN_EDIT_OUTSIDE_THE_SELECTION);
    assert_eq!(output(&dry).unwrap(), expected);
    let h = harness();
    h.write("other/b.ts", "export {};\n");
    let real = h.start(REFERENCES_AFTER_AN_EDIT_OUTSIDE_THE_SELECTION, Value::Null);
    assert_eq!(output(&real).unwrap(), expected);
}

#[test]
fn semantic_scope_selection_leaves_out_files_without_the_containing_text() {
    let h = harness();
    h.write("src/lib.ts", "// picked\nexport function helper() {}\n");
    h.write(
        "src/a.ts",
        "// picked\nimport { helper } from \"./lib\";\nexport function run() {\n  helper();\n}\n",
    );
    // Matches the include, not `containing`: not one of the step's files.
    h.write("src/c.ts", "import { helper } from \"./lib\";\nhelper();\n");
    let code = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/*.ts", containing: "// picked" SCOPE }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const name = parse(file).root().find("function helper() {}").field("name");
    return [...new Set((symbols("typescript").references.get(name) ?? []).map((edge) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return found.outputs.flat();
}
"#;
    let run = |scope: &str| output(&h.start(&code.replace("SCOPE", scope), Value::Null)).unwrap();
    assert_eq!(run(""), json!(["a.ts", "c.ts"]));
    assert_eq!(run(r#", semanticScope: "selection""#), json!(["a.ts"]));
}

#[test]
fn an_unknown_semantic_scope_fails_the_step() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step(forEachFile({ include: "src/lib.ts", semanticScope: "files" }, () => 1));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("semanticScope"), "{error}");
}

#[test]
fn symbols_see_the_workspace_and_a_root_narrows_them() {
    let h = harness();
    h.write(
        "other/b.ts",
        "import { helper } from \"../src/lib\";\nhelper();\n",
    );
    let code = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/lib.ts" }, (file) => {
    const { references } = symbols("typescript", OPTIONS);
    const name = parse(file).root().find("function helper() {}").field("name");
    return [...new Set((references.get(name) ?? []).map((edge) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return found.outputs.flat();
}
"#;
    let all = h.start(&code.replace("OPTIONS", "undefined"), Value::Null);
    assert_eq!(output(&all).unwrap(), json!(["a.ts", "b.ts"]));
    let src = h.start(&code.replace("OPTIONS", r#"{ root: "src" }"#), Value::Null);
    assert_eq!(output(&src).unwrap(), json!(["a.ts"]));
}

#[test]
fn references_follow_class_members_on_this_and_known_instances() {
    let h = Harness::new();
    h.write(
        "src/base.ts",
        "export class Base {\n\
           static value = 0;\n\
           value: number = 1;\n\
           method() { this.value++; }\n\
           caller() { return () => this.method(); }\n\
           static other() { return this.value; }\n\
         }\n",
    );
    h.write(
        "src/use.ts",
        "import { Base } from './base';\n\
         class Child extends Base { read() { return this.value + this.method(); } }\n\
         class Override extends Base { value = 2; read() { return this.value; } }\n\
         function plain(obj: Base, unknown: any) { obj.value; obj.method(); unknown.value; }\n\
         new Child().value;\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const result = await step(forEachFile({ include: "src/base.ts" }, (file) => {
    const { references } = symbols("typescript");
    const root = parse(file).root();
    return [
      root.find({ rule: { kind: "public_field_definition", regex: "^value:" } }).field("name"),
      root.find({ rule: { kind: "method_definition", regex: "^method\\(" } }).field("name"),
    ].map((name) => (references.get(name) ?? []).map((edge) => edge.node.parent().text()).sort());
  }));
  return result.outputs[0];
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            ["new Child().value", "obj.value", "this.value", "this.value"],
            ["obj.method", "this.method", "this.method"]
        ])
    );
}

#[test]
fn references_follow_private_overloaded_and_parameter_property_members() {
    let h = Harness::new();
    h.write(
        "src/counter.ts",
        "export class Counter {\n\
           #secret = 1;\n\
           constructor(private start: number) { this.start; }\n\
           get total() { return this.#secret + this.start; }\n\
           set total(v: number) { this.#secret = v; }\n\
           log(a: string): void;\n\
           log(a: unknown) { this.total = 3; }\n\
           run() { return () => this.log('x') + this.total; }\n\
         }\n\
         function other(o: any) { o.total; o.log(1); o.start; }\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const result = await step(forEachFile({ include: "src/counter.ts" }, (file) => {
    const { references } = symbols("typescript");
    const root = parse(file).root();
    const names = [
      root.find({ rule: { kind: "private_property_identifier", regex: "^#secret$" } }),
      root.find({ rule: { kind: "identifier", regex: "^start$" } }),
      ...root.findAll({ rule: { kind: "method_definition", regex: "^(get|set) total" } }).map((m) => m.field("name")),
      root.find({ rule: { kind: "method_signature", regex: "^log" } })?.field("name")
        ?? root.find({ rule: { kind: "property_identifier", regex: "^log$" } }),
    ];
    return names.map((name) => [
      name.text(),
      (references.get(name) ?? []).map((edge) => edge.node.parent().text()).sort(),
    ]);
  }));
  return result.outputs[0];
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            ["#secret", ["this.#secret", "this.#secret"]],
            ["start", ["this.start", "this.start"]],
            ["total", ["this.total", "this.total"]],
            ["total", ["this.total", "this.total"]],
            ["log", ["this.log"]]
        ])
    );
}

#[test]
fn definition_follows_member_access_with_a_known_receiver() {
    let h = Harness::new();
    h.write(
        "src/query.ts",
        "class Query { value = 0; whereRaw() { return this.value; } }\n\
         export function knex() { return new Query(); }\n\
         export function x() { return { m() {} }; }\n\
         export function typed(): Query { throw new Error(); }\n",
    );
    h.write(
        "src/use.ts",
        "import { knex, typed, x } from './query';\n\
         const q = knex(); q.whereRaw(); x().m(); typed().whereRaw();\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const result = await step(forEachFile({ include: "src/*.ts" }, (file) => {
    const { definition } = symbols("typescript");
    return parse(file).root().findAll({ rule: { kind: "member_expression" } }).map((member) => {
      // Both a property token and the full member expression are valid inputs.
      const input = member.text().includes("whereRaw") ? member.field("property") : member;
      const [edge] = definition.get(input) ?? [];
      return [member.text(), edge?.nameNode?.text(), edge?.nameNode?.parent().kind(), edge?.kind];
    });
  }));
  return result.outputs.flat().sort((a, b) => a[0].localeCompare(b[0]));
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            ["q.whereRaw", "whereRaw", "method_definition", "external"],
            ["this.value", "value", "public_field_definition", "local"],
            [
                "typed().whereRaw",
                "whereRaw",
                "method_definition",
                "external"
            ],
            ["x().m", "m", "method_definition", "external"]
        ])
    );
}

#[test]
fn a_crawl_follows_a_property_from_its_stores_to_its_reads() {
    let h = Harness::new();
    h.write(
        "src/store.ts",
        "export class Store {\n\
           label: string;\n\
           constructor(name: string) { this.label = name; }\n\
           rename(next: string) { this.label = next; }\n\
           read() { return this.label; }\n\
         }\n\
         export class Other { label = 'other'; }\n",
    );
    h.write(
        "src/use.ts",
        "import { Store, Other } from './store';\n\
         const s = new Store('initial');\n\
         s.rename('renamed');\n\
         export function show(store: Store, other: Other, any: any) {\n\
           return [store.label, other.label, any.label];\n\
         }\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { crawl, dataflow } from "codemod/semantic";
export default async function main() {
  const result = await step(forEachFile({ include: "src/*.ts" }, async (file) => {
    const { sources, uses, calls, returns } = dataflow("typescript");
    const root = parse(file).root();
    const texts = (reached, keep) =>
      [...reached.keys()].filter(keep).map((n) => n.text()).sort();
    if (root.getRoot().filename().endsWith("store.ts")) {
      // Where is label set? One crawl back from the read, through calls.
      const read = root.find("return this.label").find("this.label");
      const origins = await crawl([sources, returns], read);
      return { from: texts(origins, (n) => n.kind() === "string") };
    }
    // Where does a stored value end up? Forward to every read of the member.
    const initial = root.find("'initial'");
    const reached = await crawl([uses, calls], initial);
    return { to: texts(reached, (n) => n.kind() === "member_expression") };
  }));
  return result.outputs;
}
"#,
        Value::Null,
    );
    let outputs = output(&report).unwrap();
    let outputs = outputs.as_array().unwrap();
    assert!(
        outputs.contains(&json!({ "from": ["'initial'", "'renamed'"] })),
        "{outputs:?}"
    );
    let to = outputs
        .iter()
        .find_map(|o| o.get("to"))
        .and_then(Value::as_array)
        .unwrap();
    // The read in another file, through the typed parameter...
    assert!(to.contains(&json!("store.label")), "{to:?}");
    // ...not Other's `label`, not an `any`'s.
    assert!(!to.contains(&json!("other.label")), "{to:?}");
    assert!(!to.contains(&json!("any.label")), "{to:?}");
}

#[test]
fn a_plain_step_can_join_and_crawl_the_workspace() {
    let h = harness();
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { callGraph, crawl, join } from "codemod/semantic";
export default async function main() {
  return await step(async () => {
    const exported = join({
      language: "typescript",
      from: { find: "export function $F() { $$$ }", on: "$F" },
      to: { find: "function $F() { $$$ }", on: "$F" },
    });
    const { callees } = callGraph("typescript");
    const starts = [...exported.values()].flat().map((edge) => edge.node);
    const reached = await crawl(callees, starts);
    return [...reached.keys()].map((node) => node.text().match(/function (\w+)/)[1]).sort();
  });
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["helper", "run"]));
}

#[test]
fn crawling_from_the_entry_points_leaves_out_dead_code() {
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
        "export function Button() { return helper(); }\nfunction helper() { return 1; }\nfunction unused() { return helper(); }\n",
    );
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { callGraph, crawl, entryPoints } from "codemod/semantic";
export default async function main() {
  return await step(async () => {
    const live = await crawl(callGraph("typescript").callees, entryPoints("typescript"));
    return [...live.keys()].map((node) => node.text().match(/function (\w+)/)[1]);
  });
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["Button", "helper"]));
}

#[test]
fn entry_points_say_why_each_function_is_called_from_outside() {
    let h = Harness::new();
    h.write(
        "packages/ui/package.json",
        r#"{ "name": "@acme/ui", "exports": { ".": "./src/index.ts" } }"#,
    );
    h.write(
        "packages/ui/src/index.ts",
        "export function Button() { return 1; }\nfunction helper() { return 2; }\n",
    );
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { entryPoints } from "codemod/semantic";
export default async function main() {
  return await step(() => {
    const outside = entryPoints("typescript");
    return [...outside].map(([fn, why]) => [fn.field("name").text(), why]);
  });
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([["Button", [{ "kind": "export", "label": "@acme/ui#Button" }]]])
    );
}

#[test]
fn join_links_python_routes_to_their_views() {
    let h = Harness::new();
    h.write(
        "shop/urls.py",
        "from django.urls import path\nfrom . import views\n\nurlpatterns = [\n    path(\"orders/\", views.order_list),\n]\n",
    );
    h.write(
        "shop/views.py",
        "def order_list(request):\n    return load_orders()\n\n\ndef load_orders():\n    return []\n\n\ndef unrouted(request):\n    return None\n",
    );
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { join } from "codemod/semantic";
export default async function main() {
  return await step(() => {
    const routes = join({
      language: "python",
      from: { find: "path($ROUTE, views.$VIEW)", on: "$VIEW" },
      to: { find: { rule: { kind: "function_definition", has: { field: "name", pattern: "$VIEW" } } }, on: "$VIEW" },
      meta: { via: "django-url" },
    });
    return [...routes].map(([route, [edge]]) => `${route.text()} -> ${edge.name} (${edge.via})`);
  });
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!(["path(\"orders/\", views.order_list) -> order_list (django-url)"])
    );
}

#[test]
fn a_node_a_step_returns_is_its_key_and_a_later_step_asks_about_it() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) =>
    parse(file).root().find("function run() { $$$ }"),
  ));
  const run = found.outputs[0];
  return await step(() => ({
    isKey: typeof run === "string" && run.endsWith(":function_declaration"),
    callees: callGraph("typescript").callees.get(run).map((edge) => edge.site.text()),
  }));
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "isKey": true, "callees": ["helper()"] })
    );
}

#[test]
fn a_lookup_a_step_returns_is_a_lookup_again_in_a_later_step() {
    let h = harness();
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { join, lookup } from "codemod/semantic";
export default async function main() {
  const exports = await step(() =>
    join({
      language: "typescript",
      from: { find: "export function $F() { $$$ }", on: "$F" },
      to: { find: "function $F() { $$$ }", on: "$F" },
      meta: { via: "export" },
    }),
  );
  return await step(() =>
    [...lookup(exports)].map(([from, [edge]]) =>
      [from.kind(), edge.node.kind(), edge.site.kind(), edge.name, edge.via].join(" "),
    ).sort(),
  );
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "export_statement function_declaration export_statement helper export",
            "export_statement function_declaration export_statement run export",
        ])
    );
}

#[test]
fn a_crawl_result_a_step_returns_keeps_where_each_node_came_from() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, crawl, lookup } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) =>
    parse(file).root().find("function run() { $$$ }"),
  ));
  const reached = await step(() => crawl(callGraph("typescript").callees, found.outputs[0]));
  return await step(() => {
    const name = (node) => node.text().match(/function (\w+)/)[1];
    return [...lookup(reached)].map(([node, edge]) =>
      edge ? `${name(edge.from)} -> ${name(node)} at ${edge.site.text()}` : `start ${name(node)}`,
    );
  });
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!(["start run", "run -> helper at helper()"])
    );
}

#[test]
fn a_key_from_before_its_file_changed_fails_and_says_so() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { lookup } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) =>
    parse(file).root().find("function run() { $$$ }"),
  ));
  await step(forEachFile({ include: "src/a.ts" }, (file) => {
    file.write(`// moved\n${file.text}`);
  }));
  const run = found.outputs[0];
  return await step(() => lookup([[run, run]]).size);
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("no node for")
            && error.contains("the file changed after the step that made the key"),
        "{error}"
    );
}

#[test]
fn in_a_dry_run_keys_name_nodes_as_earlier_steps_left_the_files() {
    let h = harness();
    let report = h.dry_run(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { lookup } from "codemod/semantic";
export default async function main() {
  await step(forEachFile({ include: "src/a.ts" }, (file) => {
    file.write(`// moved\n${file.text}`);
  }));
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) =>
    parse(file).root().find("function run() { $$$ }"),
  ));
  const run = found.outputs[0];
  return await step(() => [...lookup([[run, run]]).keys()].map((node) => node.text().split("\n")[0]));
}
"#,
    );
    assert_eq!(output(&report).unwrap(), json!(["function run() {"]));
    assert!(h.read("src/a.ts").starts_with("import"));
}

/// In a dry run, join() answers for the files as earlier steps left them (a
/// file a step created is joined), and an entry point in a file a step
/// edited is the function itself, parsed from the text its range came from.
#[test]
fn in_a_dry_run_join_and_entry_points_see_files_as_earlier_steps_left_them() {
    let h = Harness::new();
    h.write(
        "packages/ui/package.json",
        r#"{ "name": "@acme/ui", "exports": { ".": "./src/index.ts" } }"#,
    );
    h.write(
        "packages/ui/src/index.ts",
        "export function Button() { return 1; }\n",
    );
    let report = h.dry_run(
        r#"
import { commitChanges, step, forEachFile } from "codemod/workflow";
import { createFile } from "codemod/files";
import { entryPoints, join } from "codemod/semantic";
export default async function main() {
  await step(forEachFile({ include: "packages/ui/src/index.ts" }, (file) => {
    file.write(`// a comment that moves every range\n${file.text}`);
  }));
  await step(() => commitChanges([createFile("packages/ui/src/extra.ts", "export function Extra() { return 2; }\n")]));
  return await step(() => {
    const exported = join({
      language: "typescript",
      from: { find: "export function $F() { $$$ }", on: "$F" },
      to: { find: "function $F() { $$$ }", on: "$F" },
      by: "text",
    });
    const joined = [...exported.keys()].map((node) => node.text().match(/function (\w+)/)[1]).sort();
    const entries = [...entryPoints("typescript").keys()].map((node) => node.text().split("{")[0].trim());
    return { joined, entries };
  });
}
"#,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "joined": ["Button", "Extra"], "entries": ["function Button()"] })
    );
}

#[test]
fn crawling_importers_finds_every_file_that_depends_on_a_module() {
    let h = harness();
    h.write("src/b.ts", "import { run } from \"./a\";\nrun();\n");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/lib.ts" }, async (file) => {
    const reached = await crawl(symbols("typescript").importers, [parse(file).root()]);
    return [...reached.keys()].map((root) => root.getRoot().filename().split("/").pop()).sort();
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["a.ts", "b.ts", "lib.ts"]));
}

#[test]
fn imports_land_on_the_modules_a_file_names_with_the_statement_as_site() {
    let report = harness().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) => {
    const edges = symbols("typescript").imports.get(parse(file).root()) ?? [];
    return edges.map((e) => `${e.site.text()} -> ${e.node.getRoot().filename().split("/").pop()}`);
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!(["import { helper } from \"./lib\"; -> lib.ts"])
    );
}

#[test]
fn references_follow_an_import_alias() {
    let h = harness();
    h.write(
        "src/c.ts",
        "import { helper as assist } from \"./lib\";\nassist();\nexport const f = assist;\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
function where(n) {
  return `${n.getRoot().filename().split("/").pop()}:${n.range().start.line}:${n.text()}`;
}
export default async function main() {
  const fromDef = await step(forEachFile({ include: "src/lib.ts" }, (file) => {
    const { references } = symbols("typescript");
    const name = parse(file).root().find("function helper() {}").field("name");
    return (references.get(name) ?? []).map((e) => where(e.node)).sort();
  }));
  const fromAlias = await step(forEachFile({ include: "src/c.ts" }, (file) => {
    const { references, definition } = symbols("typescript");
    const use = parse(file).root().find("assist()").field("function");
    return {
      def: (definition.get(use) ?? []).map((e) => where(e.nameNode ?? e.node)),
      refs: (references.get(use) ?? []).map((e) => where(e.node)).sort(),
    };
  }));
  return { fromDef: fromDef.outputs.flat(), fromAlias: fromAlias.outputs[0] };
}
"#,
        Value::Null,
    );
    let out = output(&report).unwrap();
    let from_def: Vec<String> = serde_json::from_value(out["fromDef"].clone()).unwrap();
    for want in ["c.ts:1:assist", "c.ts:2:assist", "a.ts:2:helper"] {
        assert!(
            from_def.iter().any(|r| r == want),
            "{want} missing from {from_def:?}"
        );
    }
    assert_eq!(out["fromAlias"]["def"], json!(["lib.ts:0:helper"]));
    let refs: Vec<String> = serde_json::from_value(out["fromAlias"]["refs"].clone()).unwrap();
    assert!(
        refs.iter().any(|r| r == "a.ts:2:helper"),
        "references of the alias should include the other importers: {refs:?}"
    );
}

/// `knex(t).whereRaw(sql)` and `new Model(d).save()`: the method on what a
/// call or `new` returns, in workspace code, without types.
#[test]
fn callees_follow_a_member_of_a_calls_result() {
    let h = Harness::new();
    h.write(
        "src/db.ts",
        "class Query {\n  whereRaw(sql: string) { return this; }\n}\nexport default function knex(table: string) {\n  return new Query();\n}\nexport class Model {\n  constructor(d: object) {}\n  save() { return 1; }\n}\nexport function model(name: string) {\n  return Model;\n}\n",
    );
    h.write(
        "src/use.ts",
        "import knex, { Model, model } from \"./db\";\nexport function run(sql: string) {\n  knex(\"t\").whereRaw(sql);\n  new Model({}).save();\n  const User = model(\"User\");\n  new User({}).save();\n  const q = knex(\"u\");\n  q.whereRaw(sql);\n}\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/use.ts" }, (file) => {
    const { callees } = callGraph("typescript");
    const fn = parse(file).root().find({ rule: { kind: "function_declaration" } });
    return (callees.get(fn) ?? [])
      .filter((e) => e.via === "method")
      .map((e) => `${e.site?.text()} -> ${e.node.text().split("(")[0]}`);
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "knex(\"t\").whereRaw(sql) -> whereRaw",
            "new Model({}).save() -> save",
            "new User({}).save() -> save",
            "q.whereRaw(sql) -> whereRaw"
        ])
    );
}

#[test]
fn crawling_imports_walks_past_a_css_module_without_failing() {
    let h = harness();
    h.write("src/a.module.css", ".box { color: red; }\n");
    h.write("src/data.json", "{}\n");
    h.write(
        "src/page.tsx",
        "import styles from \"./a.module.css\";\nimport data from \"./data.json\";\nimport { run } from \"./a\";\nexport const P = () => <div className={styles.box}>{run()}{data}</div>;\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/page.tsx" }, async (file) => {
    const { imports } = symbols("typescript");
    const reached = await crawl(imports, [parse(file).root()]);
    return [...reached.keys()].map((root) => root.getRoot().filename().split("/").pop()).sort();
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    let names = output(&report).unwrap();
    let names: Vec<&str> = names
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for want in ["page.tsx", "a.ts", "lib.ts"] {
        assert!(names.contains(&want), "{want} missing from {names:?}");
    }
}

#[test]
fn a_css_module_imports_nothing_and_its_importers_are_found() {
    let h = harness();
    h.write("src/a.module.css", ".box { color: red; }\n");
    h.write(
        "src/page.ts",
        "import styles from \"./a.module.css\";\nexport const box = styles.box;\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/a.module.css" }, (file) => {
    const { imports, importers } = symbols("typescript");
    const root = parse(file).root();
    return [(imports.get(root) ?? []).length, (importers.get(root) ?? []).length];
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([0, 1]));
}

#[test]
fn an_analysis_imported_by_a_helper_file_counts_for_the_step() {
    let h = harness();
    h.bundle_file(
        "lib/callers.ts",
        r#"import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export function callersOf(file: string): string[] {
  const { callers } = callGraph("typescript");
  const helper = parse(file).root().find("function helper() {}");
  return callers.get(helper).map((edge) => edge.site.text());
}
"#,
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { callersOf } from "./lib/callers.ts";
export default async function main() {
  const found = await step(forEachFile({ include: "src/lib.ts" }, (file) => callersOf(file)));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["helper()"]));
}

#[test]
fn a_lookup_a_callback_captures_arrives_as_edges_and_is_a_lookup_again() {
    let report = harness().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { join, lookup } from "codemod/semantic";
export default async function main() {
  const exports = lookup(await step(() =>
    join({
      language: "typescript",
      from: { find: "export function $F() { $$$ }", on: "$F" },
      to: { find: "function $F() { $$$ }", on: "$F" },
    }),
  ));
  const found = await step(forEachFile({ include: "src/a.ts" }, (file) => {
    const run = parse(file).root().find("export function run() { $$$ }");
    return lookup(exports).has(run);
  }));
  return found.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([true]));
}

#[test]
fn capturing_a_built_in_lookup_fails_and_says_to_ask_for_it_in_the_callback() {
    let report = harness().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const { callers } = callGraph("typescript");
  await step(forEachFile({ include: "src/lib.ts" }, (file) => callers.get(parse(file).root())));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("captures.callers: callers: a built-in lookup answers node by node")
            && error.contains("`callGraph(lang)` in the later step or inside the callback"),
        "{error}"
    );
}

/// Crawl `callees` from `f1` in a chain f1 → f2 → f3 → f4, with `options`.
fn crawl_chain(options: &str) -> Result<Value, String> {
    let h = Harness::new();
    h.write(
        "src/chain.ts",
        "function f1() { f2(); }\nfunction f2() { f3(); }\nfunction f3() { f4(); }\nfunction f4() {}\n",
    );
    let report = h.start(
        &r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/chain.ts" }, async (file) => {
    const f1 = parse(file).root().find("function f1() { $$$ }");
    const reached = await crawl(callGraph("typescript").callees, [f1], OPTIONS);
    return [...reached.keys()].map((node) => node.text().slice(9, 11));
  }));
  if (found.failures.length) throw new Error(found.failures[0].error);
  return found.outputs.flat();
}
"#
        .replace("OPTIONS", options),
        Value::Null,
    );
    output(&report)
}

#[test]
fn a_crawl_that_passes_its_step_limit_fails_naming_the_limit_and_the_start() {
    let error = crawl_chain("{ maxSteps: 2 }").unwrap_err();
    assert!(
        error.contains("limit of 2 steps")
            && error.contains("`function f1() { f2(); }` at src/chain.ts:1:1"),
        "{error}"
    );
    assert_eq!(
        crawl_chain("{ maxSteps: 4 }").unwrap(),
        json!(["f1", "f2", "f3", "f4"])
    );
}

#[test]
fn max_depth_stops_a_crawl_early_and_returns_what_it_reached() {
    assert_eq!(crawl_chain("{ maxDepth: 1 }").unwrap(), json!(["f1", "f2"]));
}
