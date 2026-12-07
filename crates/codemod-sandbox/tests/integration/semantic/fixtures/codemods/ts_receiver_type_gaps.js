// Member lookups through declared types, past receiver_types: generic
// arguments given through extends (two levels), Readonly/Pick wrappers, a
// method's declared return type, await of a Promise<Repo>, and a static
// factory. A generic with no argument and returns of two classes give no
// answer.
import { callGraph, symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const where = (node) =>
  node.text() +
  "@" +
  node.getRoot().filename().split("/").pop() +
  ":" +
  (node.range().start.line + 1);
const refs = (node) =>
  (symbols("typescript").references.get(node) ?? []).map((e) => where(e.node)).sort();
const definition = (node) =>
  (symbols("typescript").definition.get(node) ?? []).map((d) => where(d.nameNode ?? d.node));
// The `find` called with this string.
const findCall = (root, label) =>
  root
    .root()
    .find({
      rule: {
        kind: "call_expression",
        has: { field: "arguments", has: { kind: "string", regex: '^"' + label + '"$' } },
      },
    })
    .field("function")
    .field("property");

onFile("svc.ts", () => {
  test("definition follows extends, wrappers, returns, await and statics", (root) => {
    for (const label of ["extends", "readonly", "pick", "method", "await", "static"]) {
      equal(definition(findCall(root, label)), ["find@repo.ts:3"], label);
    }
  });

  test("a generic with no argument and returns of two classes give no answer", (root) => {
    equal(definition(findCall(root, "raw")), []);
    equal(definition(findCall(root, "either")), []);
  });

  test("callees follow the new shapes", (root) => {
    const run = root
      .root()
      .find({ rule: { kind: "method_definition", has: { field: "name", regex: "^run$" } } });
    const found = callGraph("typescript")
      .callees.get(run)
      .map((e) => e.site.text() + " -> " + where(e.node.field("name")))
      .filter((line) => line.includes(".find("))
      .sort();
    equal(found, [
      '(await loadRepo()).find("await") -> find@repo.ts:3',
      'Repo.create().find("static") -> find@repo.ts:3',
      'picked.find("pick") -> find@repo.ts:3',
      'rb.v.find("extends") -> find@repo.ts:3',
      'ro.find("readonly") -> find@repo.ts:3',
      'this.getRepo().find("method") -> find@repo.ts:3',
    ]);
  });
});

onFile("repo.ts", () => {
  test("a method's references include the new shapes", (root) => {
    const find = root.root().find({
      rule: {
        kind: "property_identifier",
        regex: "^find$",
        inside: {
          kind: "method_definition",
          field: "name",
          has: { regex: '"repo"', stopBy: "end" },
        },
      },
    });
    equal(refs(find), [
      "find@svc.ts:10",
      "find@svc.ts:11",
      "find@svc.ts:12",
      "find@svc.ts:13",
      "find@svc.ts:14",
      "find@svc.ts:15",
    ]);
  });
});
