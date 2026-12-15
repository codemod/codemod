//! Python through the analyses: what `types("python")` turns on, module
//! lookups in `symbols("python")`, and the entry points Python code has.

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

#[test]
fn static_method_references_include_calls_through_self() {
    let h = Harness::new();
    h.write(
        "service.py",
        r#"class Service:
    @staticmethod
    def helper():
        return 1

    def run(self):
        return self.helper()

class Other:
    def helper(self):
        return 2

    def run(self):
        return self.helper()

Service.helper()
"#,
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "service.py" }, (file) => {
    const root = parse(file).root();
    const name = root.find({ rule: { kind: "function_definition", has: { field: "name", regex: "^helper$" } } }).field("name");
    const refs = symbols("python").references.get(name) ?? [];
    return refs.map(({ node }) => node.range().start.line + 1).sort((a, b) => a - b);
  }));
  return found.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([[3, 7, 16]]));
}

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

#[test]
fn a_crawl_follows_an_attribute_from_its_stores_to_its_reads() {
    let h = Harness::new();
    h.write("shop/__init__.py", "");
    h.write(
        "shop/store.py",
        "class Store:\n    def __init__(self, name):\n        self.label = name\n\n    def rename(self, value):\n        self.label = value\n\n    def read(self):\n        return self.label\n\n\nclass Other:\n    def __init__(self):\n        self.label = 'other'\n",
    );
    h.write(
        "shop/use.py",
        "from shop.store import Store, Other\n\ns = Store('initial')\ns.rename('renamed')\n\n\ndef show(store: Store, other: Other, anything):\n    return [store.label, other.label, anything.label]\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { crawl, dataflow } from "codemod/semantic";
export default async function main() {
  const result = await step(forEachFile({ include: "shop/*.py" }, async (file) => {
    const { sources, uses, calls, returns } = dataflow("python");
    const root = parse(file).root();
    const name = root.getRoot().filename();
    const texts = (reached, keep) =>
      [...new Set([...reached.keys()].filter(keep).map((n) => n.text()))].sort();
    if (name.endsWith("store.py")) {
      // Where is label set? One crawl back from the read, through calls.
      const read = root.find("return self.label").find("self.label");
      const origins = await crawl([sources, returns], read);
      return { from: texts(origins, (n) => n.kind() === "string") };
    }
    if (!name.endsWith("use.py")) return null;
    // Where does a stored value end up? Forward to every read of the attribute.
    const initial = root.find("'initial'");
    const reached = await crawl([uses, calls], initial);
    return { to: texts(reached, (n) => n.kind() === "attribute") };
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
    // The read in another file, through the annotated parameter...
    assert!(to.contains(&json!("store.label")), "{to:?}");
    // ...not Other's `label`, not an unannotated parameter's.
    assert!(!to.contains(&json!("other.label")), "{to:?}");
    assert!(!to.contains(&json!("anything.label")), "{to:?}");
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

#[test]
fn definition_and_references_of_an_attribute_or_method_call_are_the_attributes() {
    let h = Harness::new();
    h.write("app/__init__.py", "from .core import compute\n");
    h.write(
        "app/core.py",
        "def compute(x):\n    return x\n\nclass Service:\n    def run(self):\n        pass\n",
    );
    h.write(
        "app/main.py",
        "from app.core import Service\nfrom app import core\n\ns = Service()\ns.run()\nr = s.run\ncore.compute(1)\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
function where(n) {
  return `${n.getRoot().filename().split("/").pop()}:${n.range().start.line + 1}:${n.text()}`;
}
export default async function main() {
  const found = await step(forEachFile({ include: "app/main.py" }, (file) => {
    const { definition, references } = symbols("python");
    const root = parse(file).root();
    const def = (node) => (definition.get(node) ?? []).map((e) => where(e.node));
    return {
      attribute: def(root.find("r = s.run").field("right")),
      call: def(root.find("s.run()")),
      module: def(root.find("core.compute(1)")),
      name: def(root.find("s.run()").field("function").field("object")),
      refs: (references.get(root.find("s.run()")) ?? []).map((e) => where(e.node)).sort(),
    };
  }));
  return found.outputs[0];
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({
            "attribute": ["core.py:5:run"],
            "call": ["core.py:5:run"],
            "module": ["core.py:1:compute"],
            "name": ["main.py:4:s"],
            "refs": ["core.py:5:run", "main.py:5:run", "main.py:6:run"],
        })
    );
}

const SELF_USES: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, symbols } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "pkg/svc.py" }, (file) => {
    const at = (n) => `${n.range().start.line + 1}:${n.range().start.column + 1}`;
    const root = parse(file).root();
    const ids = root.findAll({ rule: { kind: "identifier", regex: "^compute$" } });
    const decl = ids.find((n) => n.range().start.line === 4);
    const { definition, references } = symbols("python");
    const refs = (n) => (references.get(n) ?? []).map((e) => at(e.node)).sort();
    return {
      ofDecl: refs(decl),
      callers: (callGraph("python").callers.get(decl.parent()) ?? []).map((e) => at(e.site)).sort(),
      uses: ids
        .filter((n) => n !== decl && n.range().start.line !== 13)
        .map((n) => ({ use: at(n), definition: (definition.get(n) ?? []).map((e) => at(e.node)), references: refs(n) })),
    };
  }));
  if (found.failures.length) throw new Error(found.failures[0].error);
  return found.outputs[0];
}
"#;

fn service() -> Harness {
    let h = Harness::new();
    h.write("pkg/__init__.py", "");
    h.write(
        "pkg/svc.py",
        "class Service:\n    def run(self, v):\n        return self.compute(v)\n\n    def compute(self, v):\n        return v + 1\n\n    @classmethod\n    def build(cls):\n        return cls.compute(None, 1)\n\n\nclass Child(Service):\n    def compute(self, v):\n        return super().compute(v) * 2\n\n\ndef entry(s: Service):\n    return s.compute(1)\n",
    );
    h
}

/// A rename built on `references` reaches every use `definition` resolves:
/// `self.compute`, `cls.compute` and `super().compute` too, from the
/// declaration and from each use.
#[test]
fn method_references_include_self_cls_and_super_uses() {
    let report = service().start(SELF_USES, Value::Null);
    let out = output(&report).unwrap_or_else(|e| panic!("{e}"));
    let all = json!(["19:14", "3:21", "5:9", "10:20", "15:24"]);
    let mut sorted: Vec<String> = serde_json::from_value(all).unwrap();
    sorted.sort();
    assert_eq!(out["ofDecl"], json!(sorted), "{out}");
    for found in out["uses"].as_array().unwrap() {
        assert_eq!(found["definition"], json!(["5:9"]), "{found}");
        assert_eq!(found["references"], json!(sorted), "{found}");
    }
    for site in ["3:16", "10:16", "15:16", "19:12"] {
        assert!(
            out["callers"].as_array().unwrap().iter().any(|s| s == site),
            "{site} missing from callers: {out}"
        );
    }
}

/// 2.1 compatibility mode answers `references` as 2.2.1 did: ty's own,
/// without the `self.`, `cls.` and `super()` uses.
#[test]
fn method_references_in_2_1_mode_stay_as_they_were() {
    let h = service();
    h.bundle_file("codemod.yaml", "name: \"@example/refs\"\n");
    let report = h.start(SELF_USES, Value::Null);
    let out = output(&report).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out["ofDecl"], json!(["19:14", "5:9"]), "{out}");
}
