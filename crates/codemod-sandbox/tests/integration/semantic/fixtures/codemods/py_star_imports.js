// `from m import *`: definition, references, callers and callees follow the
// names a star import brings in (`__all__` when the module lists it),
// through a package `__init__` that star-imports its modules. Also in two
// services with a top-level package `app` each, which ty does not resolve.
import { callGraph, symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

// The path from the fixture root: its last `parts` parts.
const tail = (node, parts) => node.getRoot().filename().split("/").slice(-parts).join("/");
const def = (root, name) =>
  root.root().find({
    rule: { kind: "function_definition", has: { field: "name", regex: "^" + name + "$" } },
  });
const fn = (node) => node.field("name").text() + "@" + tail(node, 1);
const call = (root, pattern) => root.root().find({ rule: { pattern } }).field("function");

onFile("main.py", () => {
  test("a star-imported name lands where its module declares it", (root) => {
    const found = symbols("python").definition.get(call(root, "area(2)"))[0];
    equal(tail(found.node, 1) + ":" + (found.nameNode ?? found.node).text(), "circle.py:area");
  });

  test("callees follow star imports through the package", (root) => {
    equal(
      callGraph("python")
        .callees.get(def(root, "run"))
        .map((e) => fn(e.node))
        .sort(),
      ["area@circle.py", "side@square.py"],
    );
  });
});

onFile("shapes/circle.py", () => {
  test("references reach the module that star-imports the package", (root) => {
    equal(
      symbols("python")
        .references.get(def(root, "area").field("name"))
        .map((e) => tail(e.node, 1) + ":" + e.node.text())
        .sort(),
      ["circle.py:area", "main.py:area"],
    );
  });

  test("callers come through the star import", (root) => {
    equal(
      callGraph("python")
        .callers.get(def(root, "area"))
        .map((e) => fn(e.node)),
      ["run@main.py"],
    );
  });

  test("a name left out of __all__ has no callers through the star import", (root) => {
    equal(callGraph("python").callers.get(def(root, "perimeter")) ?? [], []);
  });
});

onFile("services/b/app/views.py", () => {
  test("a star import ty does not resolve lands in the same service", (root) => {
    const found = symbols("python").definition.get(call(root, "connect()"))[0];
    equal(tail(found.node, 4), "services/b/app/db.py");
  });
});

onFile("services/b/app/db.py", () => {
  test("references of a name ty does not resolve stay in its service", (root) => {
    equal(
      symbols("python")
        .references.get(def(root, "connect").field("name"))
        .map((e) => tail(e.node, 4) + ":" + e.node.text())
        .sort(),
      ["services/b/app/db.py:connect", "services/b/app/views.py:connect"],
    );
  });
});
