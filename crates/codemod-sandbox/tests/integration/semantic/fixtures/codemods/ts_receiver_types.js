// Member lookups through declared types: chained members (this.repo.find
// with repo: Repo, a getter's return type, svc.client.send), nullable
// types, aliases, generic fields, array elements and interfaces. A union of
// two classes and `any` give no answer.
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
// The property of the member expression `pattern` matches.
const use = (root, pattern) => root.root().find({ rule: { pattern } }).field("property");
const method = (root, name, body) =>
  root.root().find({
    rule: {
      kind: "property_identifier",
      regex: "^" + name + "$",
      inside: { kind: "method_definition", field: "name", has: { regex: body, stopBy: "end" } },
    },
  });

onFile("svc.ts", () => {
  test("definition follows chained members", (root) => {
    equal(definition(use(root, "this.repo.find")), ["find@repo.ts:2"]);
    equal(definition(use(root, "this.store.find")), ["find@repo.ts:2"]);
    equal(definition(use(root, "svc.client.send")), ["send@svc.ts:6"]);
  });

  test("definition follows nullable, alias, generic and array types", (root) => {
    equal(definition(use(root, "maybe?.find")), ["find@repo.ts:2"]);
    equal(definition(use(root, "alias.find")), ["find@repo.ts:2"]);
    equal(definition(use(root, "box.v.find")), ["find@repo.ts:2"]);
    equal(definition(use(root, "r.find")), ["find@repo.ts:2"]);
  });

  test("an interface receiver lands on the interface", (root) => {
    equal(definition(use(root, "iface.find")), ["find@repo.ts:8"]);
  });

  test("a union of two classes and any give no answer", (root) => {
    equal(definition(use(root, "either.find")), []);
    equal(definition(use(root, "loose.find")), []);
  });

  test("callees follow declared types", (root) => {
    const run = root
      .root()
      .find({ rule: { kind: "method_definition", has: { field: "name", regex: "^run$" } } });
    equal(
      callGraph("typescript")
        .callees.get(run)
        .map((e) => e.site.text() + " -> " + where(e.node.field("name")))
        .sort(),
      ['this.repo.find("a") -> find@repo.ts:2', 'this.store.find("b") -> find@repo.ts:2'],
    );
  });
});

onFile("repo.ts", () => {
  test("a method's references include typed receivers", (root) => {
    equal(refs(method(root, "find", '"repo"')), [
      "find@svc.ts:24",
      "find@svc.ts:25",
      "find@svc.ts:40",
      "find@svc.ts:41",
      "find@svc.ts:43",
      "find@svc.ts:44",
    ]);
  });

  test("an interface member and its one implementation answer for each other", (root) => {
    const declared = root.root().find({
      rule: {
        kind: "property_identifier",
        regex: "^find$",
        inside: { kind: "method_signature", field: "name" },
      },
    });
    equal(refs(declared), ["find@repo.ts:12", "find@svc.ts:42"]);
    equal(refs(method(root, "find", '"sql"')), ["find@repo.ts:8", "find@svc.ts:42"]);
  });
});
