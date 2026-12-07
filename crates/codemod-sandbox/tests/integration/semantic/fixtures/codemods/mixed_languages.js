// A Python package and TypeScript files under one provider, as a workflow
// step has: symbols, dataflow and types for both languages, each file
// answered by its own language's provider, whichever language the run
// reaches first.
import { crawl, dataflow, symbols, types } from "codemod:semantic";
import { equal, onFile, test, throws } from "./spec.js";
export { run as default } from "./spec.js";

const where = (node) => `${node.getRoot().filename().split("/").pop()}:${node.range().start.line}`;
// The name bound at module level (`left`) and the value bound to it.
const binding = (root, lang, name) => {
  const [kind, left, right] =
    lang === "python" ? ["assignment", "left", "right"] : ["variable_declarator", "name", "value"];
  const node = root.root().find({ rule: { kind, has: { field: left, regex: `^${name}$` } } });
  return { name: node.field(left), value: node.field(right) };
};
const connectCall = (root) => root.root().find({ rule: { pattern: "connect($$$)" } });

const EXPECTED = {
  python: {
    file: "shop/orders.py",
    other: "typescript",
    definition: "db.py:0",
    // ty counts the declaration among the references; OXC does not.
    references: ["db.py:0", "orders.py:0", "orders.py:2"],
    imports: ["db.py"],
    type: "str",
  },
  typescript: {
    file: "web/orders.ts",
    other: "python",
    definition: "db.ts:0",
    references: ["orders.ts:0", "orders.ts:2"],
    imports: ["db.ts"],
    type: "string",
  },
};

for (const [lang, expected] of Object.entries(EXPECTED)) {
  onFile(expected.file, () => {
    test(`${lang}: the other language's lookups refuse this file's nodes`, async (root) => {
      const node = connectCall(root);
      const other = expected.other;
      await throws(() => symbols(other).definition.get(node), "this lookup is for");
      await throws(() => dataflow(other).sources.get(node), "this lookup is for");
      await throws(() => types(other).typeOf.get(node), "this lookup is for");
    });

    test(`${lang}: definition of the imported call lands in db`, (root) => {
      const [def] = symbols(lang).definition.get(connectCall(root).field("function"));
      equal(where(def.nameNode ?? def.node), expected.definition);
    });

    test(`${lang}: references of connect are its import and call`, (root) => {
      const [def] = symbols(lang).definition.get(connectCall(root).field("function"));
      const refs = symbols(lang)
        .references.get(def.nameNode ?? def.node)
        .map((e) => where(e.node))
        .sort();
      equal(refs, expected.references);
    });

    test(`${lang}: the file imports db`, (root) => {
      equal(
        symbols(lang)
          .imports.get(root.root())
          .map((e) => e.node.getRoot().filename().split("/").pop()),
        expected.imports,
      );
    });

    test(`${lang}: handle flows into label`, (root) => {
      const { uses } = dataflow(lang);
      equal(
        uses.get(binding(root, lang, "handle").name).map((e) => [e.node.text(), where(e.node)]),
        [["handle", `${expected.file.split("/").pop()}:3`]],
      );
    });

    test(`${lang}: label's value comes from the call to connect`, async (root) => {
      const reached = await crawl(dataflow(lang).sources, [binding(root, lang, "label").value]);
      equal([...reached.keys()].map((n) => n.text()).sort(), [
        '"x"',
        'connect("x")',
        "handle",
        "handle",
      ]);
    });

    test(`${lang}: typeOf label`, (root, options) => {
      // TypeScript types need the TypeScript 7 checker.
      if (lang === "typescript" && !options?.params?.ts7) return;
      equal(types(lang).typeOf.get(binding(root, lang, "label").name), expected.type);
    });
  });
}
