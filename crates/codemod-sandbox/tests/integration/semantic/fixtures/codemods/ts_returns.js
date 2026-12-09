// The callees lookup follows a call's result to what the called function
// returns: tuples (const [s, setS] = createSignal()), objects, f.bind(…).
// Without types, a member of a call's result is also found through what
// the callee is declared to return (src/db_app.ts).
import { callGraph, symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

// A function's name: its own, or the name it is bound to.
function nameOf(fn) {
  const own = fn.field("name");
  if (own) return own.text();
  const parent = fn.parent();
  const bound = parent && (parent.field("name") || parent.field("key"));
  return bound ? bound.text() : "<anonymous>";
}
const callee = (root, pattern) =>
  (callGraph("typescript").callees.get(root.root().find({ rule: { pattern } })) ?? []).map(
    (e) => nameOf(e.node) + ":" + e.via,
  );

onFile("src/app.ts", () => {
  test("a bound function returned in a tuple is the function it binds", (root) => {
    equal(callee(root, "setCount($A)"), ["setSignal:direct"]);
  });

  test("a function returning f.bind(…) returns f", (root) => {
    equal(callee(root, "count()"), ["read:direct"]);
  });

  test("a method of a returned object resolves", (root) => {
    equal(callee(root, "store.set(2)"), ["set:method"]);
    equal(callee(root, "get()"), ["get:direct"], "destructured");
  });

  test("a getter's value is what it returns, not the getter", (root) => {
    equal(callee(root, "store.handler()"), ["onEvent:method"]);
    equal(callee(root, "log($A)"), [], "log(store.label)");
  });

  test("an element pushed at run time has no callee", (root) => {
    equal(callee(root, "first()"), []);
  });

  test("a function from a package outside the workspace has no callee", (root) => {
    equal(callee(root, 'getByRole("button")'), []);
  });
});

const file = (node) => node.getRoot().filename().split("/").pop();
const call = (root, pattern) => root.root().find({ rule: { pattern } });
const callees = (root, pattern) =>
  (callGraph("typescript").callees.get(call(root, pattern)) ?? []).map((e) => [
    e.node.field("name")?.text(),
    file(e.node),
    e.via,
  ]);
// The definition of the called member (the property of the callee).
const definition = (root, pattern) => {
  const property = call(root, pattern).field("function").field("property");
  return (symbols("typescript").definition.get(property) ?? []).map((e) => [
    e.nameNode?.text(),
    file(e.nameNode),
    e.nameNode?.parent().kind(),
  ]);
};

onFile("src/db_app.ts", () => {
  test("a member of a call's declared result is the package's .d.ts method", (root) => {
    const pattern = 'knex({})("users").whereRaw(sql)';
    equal(callees(root, pattern), [["whereRaw", "index.d.ts", "method"]]);
    equal(definition(root, pattern), [["whereRaw", "index.d.ts", "method_signature"]]);
  });

  test("a method returning this keeps the type through a chain", (root) => {
    const pattern = 'db("users").whereRaw(sql).whereRaw(sql)';
    equal(callees(root, pattern), [["whereRaw", "index.d.ts", "method"]]);
    equal(definition(root, pattern), [["whereRaw", "index.d.ts", "method_signature"]]);
  });

  test("a workspace function's declared return type that is callable", (root) => {
    const pattern = 'connect({})("users").whereRaw(sql)';
    equal(callees(root, pattern), [["whereRaw", "db.ts", "method"]]);
    equal(definition(root, pattern), [["whereRaw", "db.ts", "method_signature"]]);
  });

  test("new of a declared class lands on its method signature", (root) => {
    const pattern = "new Model(doc).save()";
    equal(callees(root, pattern), [["save", "models.d.ts", "method"]]);
    equal(definition(root, pattern), [["save", "models.d.ts", "method_signature"]]);
  });

  test("a declared class return type lands on the method", (root) => {
    const pattern = "make().save()";
    equal(callees(root, pattern), [["save", "repo.ts", "method"]]);
    equal(definition(root, pattern), [["save", "repo.ts", "method_definition"]]);
  });

  test("an any return type has no member, even with a save nearby", (root) => {
    const pattern = "makeAny().save()";
    equal(callees(root, pattern), []);
    equal(definition(root, pattern), []);
  });

  test("a builtin method on a declared array still has no callee", (root) => {
    equal(callees(root, 'list.push("user")'), []);
  });
});
