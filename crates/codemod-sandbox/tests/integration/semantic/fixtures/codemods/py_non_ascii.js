// Ranges after non-ASCII text (emoji, CJK, combining marks, full-width
// names): every node an analysis gives covers the name as the file spells
// it, also where Python normalizes it (`pkg.ａrea` is `pkg.area`).
import { callGraph, dataflow, symbols, types } from "codemod:semantic";
import { at, spelled } from "./ranges.js";
import { equal, includes, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const name = (root, text, nth = 0) => {
  const found = root.root().findAll({ rule: { kind: "identifier", regex: "^" + text + "$" } });
  if (!found[nth]) throw new Error(`${text} #${nth} not found`);
  return found[nth];
};
const def = (root, fn) =>
  root.root().find({
    rule: { kind: "function_definition", has: { field: "name", regex: "^" + fn + "$" } },
  });

onFile("pkg/core.py", () => {
  test("references of a name cover each spelling of it", (root) => {
    equal(
      symbols("python")
        .references.get(name(root, "area"))
        .map((e) => at(e.node))
        .sort(),
      ["core.py:area", "core.py:area", "main.py:area", "main.py:\uff41rea", "main.py:\uff41rea"],
    );
  });

  test("callers' sites and functions", (root) => {
    const edges = callGraph("python").callers.get(def(root, "area"));
    equal(edges.map((e) => spelled(e.site)).sort(), [
      "area(r)",
      "core.\uff41rea(1)",
      "pkg.area(size)",
      "pkg.\uff41rea(数据)",
    ]);
    for (const e of edges) spelled(e.node);
  });
});

onFile("app/main.py", () => {
  test("definition of a full-width attribute", (root) => {
    for (const nth of [0, 1]) {
      const found = symbols("python").definition.get(name(root, "\uff41rea", nth))[0];
      equal(at(found.nameNode ?? found.node), "core.py:area");
    }
  });

  test("definition of CJK and combining-mark names", (root) => {
    const data = symbols("python").definition.get(name(root, "数据", 2))[0];
    equal(at(data.nameNode ?? data.node), "main.py:数据");
    const cafe = symbols("python").definition.get(name(root, "cafe\u0301", 1))[0];
    equal(at(cafe.nameNode ?? cafe.node), "main.py:cafe\u0301");
  });

  test("callees", (root) => {
    const edges = callGraph("python").callees.get(def(root, "run"));
    for (const e of edges) {
      spelled(e.node);
      spelled(e.site);
    }
    includes(
      edges.map((e) => spelled(e.site)),
      "pkg.\uff41rea(数据)",
    );
  });

  test("dataflow steps", (root) => {
    const { uses, sources } = dataflow("python");
    const reached = uses.get(name(root, "数据", 0)).map((e) => spelled(e.node));
    includes(reached, "数据");
    const from = sources.get(name(root, "total", 0)).map((e) => spelled(e.node));
    includes(from, "pkg.\uff41rea(数据)");
  });

  test("typeOf after non-ASCII text", (root) => {
    equal(types("python").typeOf.get(name(root, "size", 0)), "int");
    equal(types("python").typeOf.get(name(root, "数据", 0)), "str");
  });

  test("imports' sites", (root) => {
    equal(
      symbols("python")
        .imports.get(root.root())
        .map((e) => spelled(e.site)),
      ["import pkg", "from pkg import core", "from pkg import core", "from pkg.core import 面积"],
    );
  });
});
