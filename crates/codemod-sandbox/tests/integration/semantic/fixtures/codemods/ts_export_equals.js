// TypeScript's `export =` and `import x = require()` resolve like ESM
// re-exports, and a chain that cannot name one declaration has none.
import { symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const describe = (def) =>
  def && [def.node.getRoot().filename().replace(/\\/g, "/").replace(/^.*\//, ""), def.node.text()];
const call = (root, text) =>
  root.root().find({
    rule: { kind: "identifier", regex: `^${text}$`, inside: { kind: "call_expression" } },
  });

onFile("consumer.ts", () => {
  test("import x = require() and a default import land on the export = declaration", (root) => {
    const { definition } = symbols("typescript");
    for (const name of ["origin", "originFrom"]) {
      const [def] = definition.get(call(root, name)) ?? [];
      equal(describe(def), ["impl.ts", "origin"], name);
    }
  });

  test("references of an export = declaration reach both import forms", (root) => {
    const [def] = symbols("typescript").definition.get(call(root, "origin"));
    const texts = symbols("typescript")
      .references.get(def.node)
      .filter((e) => e.node.getRoot().filename().endsWith("consumer.ts"))
      .map((e) => e.node.text())
      .sort();
    equal(texts.includes("origin"), true, "origin");
    equal(texts.includes("originFrom"), true, "originFrom");
  });

  test("two export * with two declarations have no definition", (root) => {
    equal(symbols("typescript").definition.get(call(root, "clashing")) ?? [], []);
  });

  test("export * does not forward default", (root) => {
    equal(symbols("typescript").definition.get(call(root, "star")) ?? [], []);
  });

  test("one export * still lands on the declaration", (root) => {
    const [def] = symbols("typescript").definition.get(call(root, "viaStar")) ?? [];
    equal(describe(def), ["a.ts", "origin"]);
  });
});
