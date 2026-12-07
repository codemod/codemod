//! Python through the analyses: what `types("python")` turns on, module
//! lookups in `symbols("python")`, and the entry points Python code has.

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

fn shop() -> Harness {
    let h = Harness::new();
    h.write(
        "shop/repo.py",
        "class Repo:\n    def save(self, order):\n        pass\n",
    );
    h.write(
        "shop/checkout.py",
        "from shop.repo import Repo\n\ndef save_all(repos: list[Repo], order):\n    for repo in repos:\n        repo.save(order)\n        first = repos[0]\n",
    );
    h
}

#[test]
fn type_of_is_what_ty_infers() {
    let h = shop();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { types } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "shop/checkout.py" }, (file) => {
    const { typeOf } = types("python");
    return typeOf.get(parse(file).root().find("first"));
  }));
  return found.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["Repo"]));
}

const SAVE_CALLEES: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, types } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "shop/checkout.py" }, (file) => {
    TYPES
    const { callees } = callGraph("python");
    const def = parse(file).root().find({ rule: { kind: "function_definition" } });
    return (callees.get(def) ?? []).map((edge) => `${edge.node.find({ rule: { kind: "identifier" } }).text()} (${edge.via})`);
  }));
  return found.outputs.flat();
}
"#;

#[test]
fn with_types_the_call_graph_resolves_calls_by_the_receivers_type() {
    let report = shop().start(
        &SAVE_CALLEES.replace("TYPES", "types(\"python\");"),
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["save (type)"]));
}

#[test]
fn without_types_a_call_only_the_type_explains_is_left_out() {
    let report = shop().start(&SAVE_CALLEES.replace("TYPES", ""), Value::Null);
    assert_eq!(output(&report).unwrap(), json!([]));
}

/// One step over Python and TypeScript files: each file is analyzed by its
/// own language's provider, whichever file the step reaches first.
#[test]
fn one_step_analyzes_python_and_typescript_each_with_its_own_provider() {
    let h = Harness::new();
    h.write("app/__init__.py", "");
    h.write("app/db.py", "def connect():\n    pass\n");
    h.write("app/orders.py", "from app.db import connect\n\nconnect()\n");
    h.write("web/db.ts", "export function connect() {}\n");
    h.write(
        "web/orders.ts",
        "import { connect } from \"./db\";\n\nconnect();\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: ["app/db.py", "web/db.ts"] }, (file) => {
    const py = symbols("python");
    const ts = symbols("typescript");
    const lang = file.path.endsWith(".py") ? "python" : "typescript";
    const { references } = lang === "python" ? py : ts;
    const def = parse(file).root().find({ rule: { kind: "identifier", regex: "^connect$" } });
    const refs = (references.get(def) ?? []).map((e) => `${e.node.getRoot().filename().split("/").pop()}:${e.node.range().start.line}`);
    return `${lang}: ${refs.sort().join(", ")}`;
  }));
  return found.outputs.sort();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "python: db.py:0, orders.py:0, orders.py:2",
            "typescript: orders.ts:0, orders.ts:2"
        ])
    );
}

/// A Python package and TypeScript files under `py` and `ts`; the workspace
/// index opens them in path order, so the names pick which language the
/// step's provider meets first.
fn mixed(py: &str, ts: &str) -> Harness {
    let h = Harness::new();
    h.write(&format!("{py}/__init__.py"), "");
    h.write(
        &format!("{py}/db.py"),
        "def connect(url: str) -> str:\n    return url\n",
    );
    h.write(
        &format!("{py}/orders.py"),
        &format!("from {py}.db import connect\n\nhandle = connect(\"x\")\nlabel = handle\n"),
    );
    h.write(
        &format!("{ts}/db.ts"),
        "export function connect(url: string): string {\n  return url;\n}\n",
    );
    h.write(
        &format!("{ts}/orders.ts"),
        "import { connect } from \"./db\";\n\nconst handle = connect(\"x\");\nconst label = handle;\n",
    );
    h
}

/// Every analysis for both languages in one step: each file's lookups go
/// to its own language's provider.
const MIXED: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols, dataflow, types, crawl } from "codemod/semantic";
const where = (n) => `${n.getRoot().filename().split("/").pop()}:${n.range().start.line}`;
export default async function main() {
  const found = await step(forEachFile({ include: ["*/orders.py", "*/orders.ts"] }, async (file) => {
    const analyses = {
      python: { ...symbols("python"), ...dataflow("python"), ...types("python") },
      typescript: { ...symbols("typescript"), ...dataflow("typescript"), ...types("typescript") },
    };
    const lang = file.path.endsWith(".py") ? "python" : "typescript";
    const { definition, references, imports, uses, sources, typeOf } = analyses[lang];
    const root = parse(file).root();
    const call = root.find("connect($$$)");
    const [def] = definition.get(call.field("function")) ?? [];
    const refs = (references.get(def.nameNode ?? def.node) ?? []).map((e) => where(e.node)).sort();
    const imported = (imports.get(root) ?? []).map((e) => e.node.getRoot().filename().split("/").pop());
    const [kind, left, right] = lang === "python" ? ["assignment", "left", "right"] : ["variable_declarator", "name", "value"];
    const bound = (name) => root.find({ rule: { kind, has: { field: left, regex: `^${name}$` } } });
    const handle = bound("handle").field(left);
    const used = (uses.get(handle) ?? []).map((e) => e.node.text());
    const reached = [...(await crawl(sources, [bound("label").field(right)])).keys()].map((n) => n.text());
    const label = bound("label").field(left);
    return {
      lang,
      definition: `${where(def.node)} ${def.kind}`,
      references: refs,
      imports: imported,
      uses: used,
      reaches: reached.sort(),
      type: typeOf.get(label) ?? null,
    };
  }));
  return [...found.outputs].sort((a, b) => a.lang.localeCompare(b.lang));
}
"#;

fn check_mixed(h: Harness) {
    let report = h.start(MIXED, Value::Null);
    let out = output(&report).unwrap();
    let checker = std::env::var("CODEMOD_TS_API").is_ok_and(|v| !v.is_empty() && v != "off");
    let mut expected = json!([
        {
            "lang": "python",
            "definition": "db.py:0 external",
            "references": ["db.py:0", "orders.py:0", "orders.py:2"],
            "imports": ["db.py"],
            "uses": ["handle"],
            "reaches": ["\"x\"", "connect(\"x\")", "handle", "handle"],
            "type": "str",
        },
        {
            "lang": "typescript",
            "definition": "db.ts:0 external",
            "references": ["orders.ts:0", "orders.ts:2"],
            "imports": ["db.ts"],
            "uses": ["handle"],
            "reaches": ["\"x\"", "connect(\"x\")", "handle", "handle"],
            "type": "string",
        }
    ]);
    if !checker {
        // TypeScript types need the TypeScript 7 checker.
        expected[1]["type"] = out[1]["type"].clone();
    }
    assert_eq!(out, expected);
}

#[test]
fn one_step_with_every_analysis_for_python_then_typescript() {
    check_mixed(mixed("shop", "web"));
}

#[test]
fn one_step_with_every_analysis_for_typescript_then_python() {
    check_mixed(mixed("shop", "client"));
}

fn layers() -> Harness {
    let h = Harness::new();
    h.write("app/__init__.py", "");
    h.write("app/db.py", "def connect():\n    pass\n");
    h.write("app/orders.py", "from app.db import connect\n");
    h.write("app/views.py", "from . import orders\n");
    h.write("app/settings.py", "DEBUG = True\n");
    h
}

#[test]
fn crawling_importers_finds_every_file_that_depends_on_a_module() {
    let report = layers().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "app/db.py" }, async (file) => {
    const reached = await crawl(symbols("python").importers, [parse(file).root()]);
    return [...reached.keys()].map((root) => root.getRoot().filename().split("/").pop()).sort();
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!(["db.py", "orders.py", "views.py"])
    );
}

#[test]
fn imports_land_on_the_modules_a_file_names_with_the_statement_as_site() {
    let report = layers().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "app/views.py" }, (file) => {
    const edges = symbols("python").imports.get(parse(file).root()) ?? [];
    return edges.map((e) => `${e.site.text()} -> ${e.node.getRoot().filename().split("/").pop()}`);
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "from . import orders -> __init__.py",
            "from . import orders -> orders.py"
        ])
    );
}

#[test]
fn crawling_from_python_entry_points_reaches_what_routes_call_and_not_dead_code() {
    let h = Harness::new();
    h.write(
        "api/main.py",
        "from fastapi import FastAPI\n\napp = FastAPI()\n\n\n@app.get(\"/orders\")\ndef list_orders():\n    return load_orders()\n\n\ndef load_orders():\n    return []\n\n\ndef unused():\n    return load_orders()\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { callGraph, crawl, entryPoints } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "api/main.py" }, async () => {
    const live = await crawl(callGraph("python").callees, entryPoints("python"));
    return [...live.keys()].map((node) => node.text().match(/def (\w+)/)[1]);
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!(["list_orders", "load_orders"])
    );
}

#[test]
fn crawling_sources_stops_at_a_sanitizer_the_value_was_reassigned_through() {
    let h = Harness::new();
    h.write(
        "shop/search.py",
        "def search(request, cursor):\n    q = request.GET[\"q\"]\n    q = clean(q)\n    cursor.execute(q)\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { dataflow, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "shop/search.py" }, async (file) => {
    const root = parse(file).root();
    const sink = root.find("cursor.execute($Q)").getMatch("Q");
    const cleaned = root.findAll("clean($$$)");
    const reached = await crawl(dataflow("python").sources, [sink], { stopAt: cleaned });
    return [...reached.keys()].map((node) => node.text());
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    let reached = output(&report).unwrap();
    assert!(reached.as_array().unwrap().contains(&json!("clean(q)")));
    assert!(!reached
        .as_array()
        .unwrap()
        .contains(&json!("request.GET[\"q\"]")));
}

/// A signal sent in one module, received in another, both importing it.
fn signals() -> Harness {
    let h = Harness::new();
    h.write("pkg/__init__.py", "");
    h.write(
        "pkg/signals.py",
        "from x import Signal\nplaced = Signal()\n",
    );
    h.write(
        "pkg/checkout.py",
        "from pkg.signals import placed\n\ndef place():\n    placed.send()\n",
    );
    h.write(
        "pkg/receivers.py",
        "from x import receiver\nfrom pkg.signals import placed\n\n@receiver(placed)\ndef on_placed():\n    pass\n",
    );
    h
}

#[test]
fn definition_of_an_imported_name_lands_in_the_module_that_declares_it() {
    let report = signals().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "pkg/checkout.py" }, (file) => {
    const [def] = symbols("python").definition.get(parse(file).root().find("placed.send()").field("function").field("object")) ?? [];
    return `${def.node.getRoot().filename().split("/").pop()}:${def.node.range().start.line + 1} ${def.kind}`;
  }));
  return found.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["signals.py:2 external"]));
}

#[test]
fn join_by_default_joins_a_send_to_the_receiver_of_the_same_imported_signal() {
    let report = signals().start(
        r#"
import { step } from "codemod/workflow";
import { join } from "codemod/semantic";
export default async function main() {
  return await step("join", () => {
    const sent = join({
      language: "python",
      from: { find: "$S.send($$$)", anchor: "function", on: "$S" },
      to: { find: { rule: { kind: "function_definition", inside: { kind: "decorated_definition", has: { kind: "decorator", has: { pattern: "receiver($S)" } } } } }, on: "$S" },
    });
    return [...sent].flatMap(([from, edges]) => edges.map((e) => `${from.field("name").text()} -> ${e.node.field("name").text()}`));
  });
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["place -> on_placed"]));
}

#[test]
fn crawling_callers_goes_past_a_module_level_decorator_which_has_no_callers() {
    let h = Harness::new();
    h.write(
        "app.py",
        "from x import task\n\n@task\ndef send():\n    pass\n\ndef place():\n    send()\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, crawl } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "app.py" }, async (file) => {
    const send = parse(file).root().find({ rule: { kind: "function_definition", has: { field: "name", regex: "^send$" } } });
    const reached = await crawl(callGraph("python").callers, [send]);
    return [...reached].map(([node, edge]) => `${node.kind()} ${edge ? edge.via : "start"}`).sort();
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "decorator callback",
            "function_definition direct",
            "function_definition start"
        ])
    );
}

const KEYWORD_CALL: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { ANALYSIS } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "app.py" }, (file) => {
    const name = parse(file).root().find({ rule: { kind: "keyword_argument" } }).field("name");
    return [name.text(), ANSWER];
  }));
  return found.outputs;
}
"#;

fn keyword_call() -> Harness {
    let h = Harness::new();
    h.write(
        "app.py",
        "def make(limit) -> int:\n    return limit\n\ntotal = make(limit=1)\n",
    );
    h
}

#[test]
fn a_keyword_arguments_name_has_no_data_flow() {
    let report = keyword_call().start(
        &KEYWORD_CALL
            .replace("ANALYSIS", "dataflow")
            .replace("ANSWER", "dataflow(\"python\").uses.get(name) ?? null"),
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([["limit", null]]));
}

#[test]
fn a_keyword_arguments_name_has_no_type() {
    let report = keyword_call().start(
        &KEYWORD_CALL
            .replace("ANALYSIS", "types")
            .replace("ANSWER", "types(\"python\").typeOf.get(name) ?? null"),
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([["limit", null]]));
}

#[test]
fn a_type_with_an_unknown_part_is_no_type_unless_partial_is_asked() {
    let h = Harness::new();
    h.write(
        "app.py",
        "from typing import Any\n\ndef handle(order: Any):\n    if order is not None:\n        print(order)\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { types } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "app.py" }, (file) => {
    const { typeOf } = types("python");
    const use = parse(file).root().find("print($X)").getMatch("X");
    return [typeOf.get(use) ?? null, typeOf.get(use, { partial: true }) ?? null];
  }));
  return found.outputs.flat();
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([null, "Any & ~None"]));
}

fn aliased() -> Harness {
    let h = Harness::new();
    h.write("app/__init__.py", "");
    h.write("app/db.py", "def connect():\n    pass\n");
    h.write(
        "app/orders.py",
        "from app.db import connect as open_db\n\ndef load():\n    open_db()\n    return open_db\n",
    );
    h.write("app/plain.py", "from app.db import connect\n\nconnect()\n");
    h
}

const ALIAS_QUERY: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
function where(n) {
  return `${n.getRoot().filename().split("/").pop()}:${n.range().start.line}:${n.text()}`;
}
export default async function main() {
  const fromDef = await step(forEachFile({ include: "app/db.py" }, (file) => {
    const { references } = symbols("python");
    const name = parse(file).root().find({ rule: { kind: "identifier", regex: "^connect$" } });
    return (references.get(name) ?? []).map((e) => where(e.node)).sort();
  }));
  const fromAlias = await step(forEachFile({ include: "app/orders.py" }, (file) => {
    const { references, definition } = symbols("python");
    const use = parse(file).root().find({ rule: { kind: "identifier", regex: "^open_db$", inside: { kind: "call" } } });
    return {
      def: (definition.get(use) ?? []).map((e) => where(e.node)),
      refs: (references.get(use) ?? []).map((e) => where(e.node)).sort(),
    };
  }));
  return { fromDef: fromDef.outputs.flat(), fromAlias: fromAlias.outputs[0] };
}
"#;

#[test]
fn references_follow_an_import_alias() {
    let report = aliased().start(ALIAS_QUERY, Value::Null);
    let out = output(&report).unwrap();
    let from_def: Vec<String> = serde_json::from_value(out["fromDef"].clone()).unwrap();
    for want in [
        "orders.py:3:open_db",
        "orders.py:4:open_db",
        "plain.py:2:connect",
    ] {
        assert!(
            from_def.iter().any(|r| r == want),
            "{want} missing from {from_def:?}"
        );
    }
    let def = out["fromAlias"]["def"].as_array().unwrap();
    assert!(
        def.iter()
            .any(|d| d.as_str().unwrap().starts_with("db.py:")),
        "alias definition should reach db.py: {def:?}"
    );
    let refs: Vec<String> = serde_json::from_value(out["fromAlias"]["refs"].clone()).unwrap();
    assert!(
        refs.iter().any(|r| r == "plain.py:2:connect"),
        "references of the alias should include the other importers: {refs:?}"
    );
}

/// An app whose packages sit under `api/`, not the workspace root, as when
/// the app runs from `api/`: a blueprint assigned in a package
/// `__init__.py`, and a module-level dict another package imports.
fn api_app() -> Harness {
    let h = Harness::new();
    h.write("api/controllers/__init__.py", "");
    h.write(
        "api/controllers/console/__init__.py",
        "from flask import Blueprint\n\nbp = Blueprint(\"console\", __name__)\n\nfrom . import leads\n",
    );
    h.write(
        "api/controllers/console/leads.py",
        "from controllers.console import bp\nfrom fields.conversation_fields import conversation_fields as fields\n\n@bp.route(\"/leads\")\ndef leads(conversation):\n    return marshal(conversation, fields)\n",
    );
    h.write("api/fields/__init__.py", "");
    h.write(
        "api/fields/conversation_fields.py",
        "conversation_fields = {\n    \"id\": str,\n}\n",
    );
    h
}

#[test]
fn definition_and_references_resolve_packages_under_a_subdirectory() {
    let report = api_app().start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
function where(n) {
  return `${n.getRoot().filename().split("/api/").pop()}:${n.range().start.line + 1}:${n.text()}`;
}
export default async function main() {
  const defs = await step(forEachFile({ include: "api/controllers/console/leads.py" }, (file) => {
    const { definition } = symbols("python");
    const root = parse(file).root();
    const use = root.find("bp.route").field("object");
    const imported = root.find({ rule: { kind: "identifier", regex: "^bp$", inside: { kind: "import_from_statement", stopBy: "end" } } });
    return [use, imported].map((n) => (definition.get(n) ?? []).map((e) => where(e.node)));
  }));
  const refs = await step(forEachFile({ include: "api/fields/conversation_fields.py" }, (file) => {
    const { references } = symbols("python");
    const name = parse(file).root().find({ rule: { kind: "identifier", regex: "^conversation_fields$" } });
    return (references.get(name) ?? []).map((e) => where(e.node)).sort();
  }));
  return { defs: defs.outputs[0], refs: refs.outputs[0] };
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({
            "defs": [
                ["controllers/console/__init__.py:3:bp"],
                ["controllers/console/__init__.py:3:bp"],
            ],
            "refs": [
                "controllers/console/leads.py:2:conversation_fields",
                "controllers/console/leads.py:2:fields",
                "controllers/console/leads.py:6:fields",
                "fields/conversation_fields.py:1:conversation_fields",
            ],
        })
    );
}
