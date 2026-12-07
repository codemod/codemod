// Python member lookups through the receiver's type where ty has none:
// `self.repo`, a @property's return type, Optional, typing.cast, an
// un-annotated factory, a classmethod returning cls(), await of an
// `async def -> Repo`, generic fields (`Box[Repo]`, `RepoBox(Box[Repo])`),
// a Protocol with one subclass and an ORM result. `Any` and returns of two
// classes give no answer.
import { callGraph, dataflow, symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const where = (node) =>
  node.text() +
  "@" +
  node.getRoot().filename().split("/").pop() +
  ":" +
  (node.range().start.line + 1);
const definition = (node) =>
  (symbols("python").definition.get(node) ?? []).map((d) => where(d.nameNode ?? d.node));
const refs = (node) =>
  (symbols("python").references.get(node) ?? []).map((e) => where(e.node)).sort();
const fn = (root, name) =>
  root.root().find({
    rule: { kind: "function_definition", has: { field: "name", regex: `^${name}$` } },
  });
// The identifier `name` in the function `inside`.
const named = (root, inside, name) => {
  const found = fn(root, inside).find({ rule: { kind: "identifier", regex: `^${name}$` } });
  if (!found) throw new Error(`${name} in ${inside} not found`);
  return found;
};

const SHAPES = [
  "chained",
  "through_property",
  "optional",
  "casted",
  "factory",
  "classmethod_factory",
  "awaited",
  "generic",
  "subclass",
];

onFile("svc.py", () => {
  test("definition of find through each receiver shape", (root) => {
    for (const shape of SHAPES) {
      equal(definition(named(root, shape, "find")), ["find@repo.py:8"], shape);
    }
  });

  test("a protocol's member is its definition", (root) => {
    equal(definition(named(root, "protocol", "load")), ["load@repo.py:36"]);
  });

  test("Any and returns of two classes give no answer", (root) => {
    equal(definition(named(root, "any_value", "find")), []);
    equal(definition(named(root, "two_classes", "find")), []);
  });

  test("callees follow each receiver shape", (root) => {
    for (const shape of SHAPES) {
      const found = callGraph("python")
        .callees.get(fn(root, shape))
        .map((e) => where(e.node.field("name")));
      equal(found.includes("find@repo.py:8"), true, shape + ": " + found.join(", "));
    }
  });
});

onFile("repo.py", () => {
  test("references of find include each receiver shape, not the open ones", (root) => {
    const find = fn(root, "find").field("name");
    equal(
      refs(find).filter((r) => r.includes("svc.py")),
      [
        "find@svc.py:30",
        "find@svc.py:33",
        "find@svc.py:37",
        "find@svc.py:41",
        "find@svc.py:45",
        "find@svc.py:49",
        "find@svc.py:53",
        "find@svc.py:57",
        "find@svc.py:61",
      ],
    );
  });

  test("a protocol's one implementation answers for it", (root) => {
    const load = fn(root, "load").field("name");
    const found = refs(load);
    equal(found.includes("load@repo.py:41"), true, found.join(", "));
    equal(found.includes("load@svc.py:65"), true, found.join(", "));
  });
});

onFile("task.py", () => {
  test("an ORM result's members resolve on the model", (root) => {
    const name = root.root().find({ rule: { kind: "attribute", regex: "^conversation\\.name$" } });
    equal(definition(name.field("attribute")), ["name@models.py:5"]);
    const rename = root
      .root()
      .find({ rule: { kind: "attribute", regex: "^conversation\\.rename$" } });
    equal(definition(rename.field("attribute")), ["rename@models.py:7"]);
    const fields = (dataflow("python").sources.get(name) ?? [])
      .filter((e) => e.via === "field")
      .map((e) => where(e.node));
    equal(fields.includes("self.name@models.py:8"), true, fields.join(", "));
  });
});
