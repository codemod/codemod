// definition goes all the way through re-export and alias chains: barrels
// over several hops, module namespaces (`ns.x`, `ns.sub.x`), default
// re-exports, `import { x as y }` and `const y = x`. A name two `export *`
// forward differently, and a re-export cycle, give no declaration.
// references from the declaration reach the uses through every hop.
import { symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const file = (node) =>
  node
    .getRoot()
    .filename()
    .replace(/\\/g, "/")
    .replace(/^.*\/src\//, "");
// The definition of the last identifier of the call `callee` in run().
const definitionOf = (root, callee) => {
  const call = root
    .root()
    .find({
      rule: { kind: "call_expression", regex: "^" + callee.replace(/[.[\]]/g, "\\$&") + "\\(" },
    });
  const name = call.field("function");
  const last = name.kind() === "member_expression" ? name.field("property") : name;
  const [def] = symbols("typescript").definition.get(last) ?? [];
  return def ? [def.kind, file(def.node), def.nameNode?.text() ?? def.node.text()] : null;
};

onFile("src/app.ts", () => {
  const cases = {
    "a barrel over two hops, renamed": ["thing", "lib/impl.ts", "impl"],
    "export * as ns imported by name": ["ns.x", "lib/impl.ts", "x"],
    "a nested namespace re-export": ["nested.inner.y", "lib/impl.ts", "y"],
    "import * as of a barrel's namespace": ["lib.ns.y", "lib/impl.ts", "y"],
    "export { default } from": ["Default", "lib/widget.ts", "Widget"],
    "export { default as Widget } from": ["Widget", "lib/widget.ts", "Widget"],
    "import { x as y }": ["renamed", "lib/impl.ts", "x"],
    "const y = x": ["alias", "lib/impl.ts", "x"],
  };
  for (const [form, [callee, where, declared]] of Object.entries(cases)) {
    test(`definition through ${form} lands on the declaration`, (root) => {
      equal(definitionOf(root, callee), ["external", where, declared]);
    });
  }

  test("an ambiguous export * gives no declaration", (root) => {
    equal(definitionOf(root, "dup")?.[0], "import");
  });

  test("a re-export cycle gives no declaration", (root) => {
    equal(definitionOf(root, "missing")?.[0], "import");
  });
});

onFile("src/lib/impl.ts", () => {
  const uses = (root, fn) => {
    const name = root
      .root()
      .find({
        rule: { kind: "function_declaration", has: { field: "name", regex: "^" + fn + "$" } },
      })
      .field("name");
    return (symbols("typescript").references.get(name) ?? [])
      .filter((e) => file(e.node) === "app.ts")
      .map((e) =>
        (e.node.parent().kind() === "member_expression" ? e.node.parent() : e.node).text(),
      )
      .sort();
  };

  test("references reach uses through namespaces and renames", (root) => {
    equal(uses(root, "x"), ["ns.x", "renamed", "renamed", "x as renamed"]);
    equal(uses(root, "y"), ["lib.ns.y", "nested.inner.y"]);
  });
});
