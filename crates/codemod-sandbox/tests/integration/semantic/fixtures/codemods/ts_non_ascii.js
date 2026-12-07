// Ranges after non-ASCII text (emoji, CJK, combining marks, full-width
// names) and names spelled with unicode escapes: every node an analysis
// gives covers the name as the file spells it.
import { callGraph, dataflow, symbols } from "codemod:semantic";
import { at, spelled } from "./ranges.js";
import { equal, includes, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const ids = (root, text) =>
  root.root().findAll({
    rule: {
      any: [{ kind: "identifier" }, { kind: "property_identifier" }],
      regex: "^" + text + "$",
    },
  });
const name = (root, text, nth = 0) => {
  const found = ids(root, text)[nth];
  if (!found) throw new Error(`${text} #${nth} not found`);
  return found;
};
const fn = (root, text) =>
  root.root().find({
    rule: { kind: "function_declaration", has: { field: "name", regex: "^" + text + "$" } },
  });

onFile("lib.ts", () => {
  test("references of a name cover each spelling of it", (root) => {
    equal(
      symbols("typescript")
        .references.get(name(root, "área"))
        .map((e) => at(e.node))
        .sort(),
      ["lib.ts:área", "main.ts:\\u{e1}rea", "main.ts:área", "main.ts:área", "main.ts:área"],
    );
  });

  test("callers' sites and functions", (root) => {
    const edges = callGraph("typescript").callers.get(fn(root, "área"));
    equal(edges.map((e) => spelled(e.site)).sort(), [
      "lib.\\u{e1}rea(ｗide)",
      "lib.área(size)",
      "área(r)",
      "área(数据.length)",
    ]);
    for (const e of edges) spelled(e.node);
  });
});

onFile("main.ts", () => {
  test("definition of an escaped namespace member", (root) => {
    const member = root
      .root()
      .find({ rule: { pattern: "lib.\\u{e1}rea" } })
      .field("property");
    const found = symbols("typescript").definition.get(member)[0];
    equal(at(found.nameNode ?? found.node), "lib.ts:área");
  });

  test("definition of CJK, full-width and combining-mark names", (root) => {
    const def = (node) => {
      const found = symbols("typescript").definition.get(node)[0];
      return at(found.nameNode ?? found.node);
    };
    equal(def(name(root, "面积", 1)), "lib.ts:面积");
    equal(def(name(root, "ｗide", 1)), "lib.ts:ｗide");
    equal(def(name(root, "数据", 1)), "main.ts:数据");
    equal(def(name(root, "cafe\u0301", 1)), "main.ts:cafe\u0301");
  });

  test("callees", (root) => {
    const edges = callGraph("typescript").callees.get(fn(root, "run"));
    for (const e of edges) {
      spelled(e.node);
      spelled(e.site);
    }
    equal(edges.map((e) => spelled(e.site)).sort(), [
      "lib.\\u{e1}rea(ｗide)",
      "lib.área(size)",
      "área(数据.length)",
      "面积(total)",
    ]);
  });

  test("dataflow steps", (root) => {
    const { uses, sources } = dataflow("typescript");
    includes(
      uses.get(name(root, "数据", 0)).map((e) => spelled(e.node)),
      "数据",
    );
    includes(
      sources.get(name(root, "total", 0)).map((e) => spelled(e.node)),
      "área(数据.length)",
    );
  });

  test("imports' sites", (root) => {
    equal(
      symbols("typescript")
        .imports.get(root.root())
        .map((e) => spelled(e.site)),
      ['import { área, 面积, ｗide } from "./lib";', 'import * as lib from "./lib";'],
    );
  });
});
