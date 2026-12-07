// A member of a call's result: callees and definition follow the call to
// what it returns or constructs, then look the member up there.
import { callGraph, symbols } from "codemod:semantic";
import { equal, test } from "./spec.js";
export { run as default } from "./spec.js";

// A function's name: its own, or the name it is bound to.
function nameOf(fn) {
  const own = fn.field("name");
  if (own) return own.text();
  const parent = fn.parent();
  const bound = parent && (parent.field("name") || parent.field("key"));
  return bound ? bound.text() : "<anonymous>";
}
const call = (root, pattern) =>
  root.root().find({ rule: { pattern, inside: { kind: "expression_statement" } } });
const callees = (root, pattern) =>
  (callGraph("typescript").callees.get(call(root, pattern)) ?? []).map(
    (e) => nameOf(e.node) + ":" + e.via,
  );
const definition = (root, pattern) => {
  const property = call(root, pattern).field("function").field("property");
  return (symbols("typescript").definition.get(property) ?? []).map(
    (d) =>
      d.node.getRoot().filename().split("/").pop() +
      " " +
      d.node.text().split("(")[0] +
      " " +
      d.kind,
  );
};

test("a method of an object literal a local factory returns", (root) => {
  equal(callees(root, 'store().get("a")'), ["get:method"]);
  equal(callees(root, 'store().put("b")'), ["put:method"]);
  equal(definition(root, 'store().get("a")'), ["app.ts get local"]);
});

test("a factory returning a function: f()()", (root) => {
  equal(callees(root, "curry(1)(2)"), ["add:direct"]);
});

test("new Class(x).method() is the class method", (root) => {
  equal(callees(root, "new Model({}).save()"), ["save:method"]);
  equal(definition(root, "new Model({}).save()"), ["app.ts save local"]);
});

test("a default-imported factory from another file", (root) => {
  equal(callees(root, 'knex("t").whereRaw(sql)'), ["whereRaw:method"]);
  equal(definition(root, 'knex("t").whereRaw(sql)'), ["knexish.ts whereRaw external"]);
  equal(
    definition(root, "q.whereRaw(sql)"),
    ["knexish.ts whereRaw external"],
    "through a variable",
  );
});

test("a return that cannot be determined stays unresolved", (root) => {
  equal(callees(root, "opaque(ext).query()"), []);
  equal(definition(root, "opaque(ext).query()"), []);
});
